//! This module tests admission capacity, internal health, liveness, and shutdown ordering.

mod support;

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

use host_runtime::{HostError, HostHandler};

use support::raw_client::{
    self, FLAGS_INTERACTIVE, FLAGS_PURE_HEADER, TY_GOODBYE, TY_PING, TY_PONG, TY_REQUEST,
    TY_RESPONSE,
};
use support::{BindPolicy, Event, LINKED_MODULE_ID, TestHandler, TestHost, mode_body};

const BUDGET: Duration = Duration::from_secs(5);
const ROOT: &str = "/workspace/project";

/// The `route_gone` callback blocks until the test releases it, so task abort cannot take effect.
struct DelayedRouteGoneHandler {
    inner: TestHandler,
    route_gone_started: Arc<AtomicBool>,
    route_gone_release: Arc<(Mutex<bool>, Condvar)>,
    shutdown_calls: Arc<AtomicUsize>,
}

/// Lets the `route_gone` callback go, at the latest where the test ends: the drop of its runtime waits for the callback, so a failed assertion would not end the test.
struct RouteGoneRelease(Arc<(Mutex<bool>, Condvar)>);

impl RouteGoneRelease {
    fn open(&self) {
        let (released, ready) = &*self.0;
        *released.lock().unwrap_or_else(PoisonError::into_inner) = true;
        ready.notify_all();
    }
}

impl Drop for RouteGoneRelease {
    fn drop(&mut self) {
        self.open();
    }
}

impl HostHandler for DelayedRouteGoneHandler {
    fn manifests(&self) -> Vec<host_runtime::ManifestSnapshot> {
        self.inner.manifests()
    }

    async fn initialize(
        &self,
        init: host_runtime::HostInit,
    ) -> Result<(), host_runtime::InitError> {
        self.inner.initialize(init).await
    }

    async fn bind(
        &self,
        route: host_runtime::RouteHandle,
        target: host_runtime::RouteTarget,
        identity: host_runtime::RouteIdentity,
    ) -> host_runtime::BindOutcome {
        self.inner.bind(route, target, identity).await
    }

    async fn handle(&self, ctx: host_runtime::RequestCtx) -> host_runtime::RequestOutcome {
        self.inner.handle(ctx).await
    }

    async fn route_gone(&self, route: host_runtime::RouteHandle) {
        self.route_gone_started.store(true, Ordering::SeqCst);
        {
            let (lock, ready) = &*self.route_gone_release;
            let mut released = lock.lock().expect("route-gone release lock");
            while !*released {
                released = ready.wait(released).expect("route-gone release wait");
            }
        }
        self.inner.route_gone(route).await;
    }

    async fn health(&self) -> host_runtime::HealthReport {
        self.inner.health().await
    }

    async fn shutdown(&self) {
        self.shutdown_calls.fetch_add(1, Ordering::SeqCst);
        self.inner.shutdown().await;
    }
}

#[tokio::test]
async fn publication_waits_for_initialization_to_return() {
    let data_root = tempfile::tempdir().expect("temp root");
    let handler = TestHandler::new();
    handler.block_init();
    let shutdown = host_runtime::CancellationToken::new();
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        ..Default::default()
    };
    let run_handler = handler.clone();
    let run_shutdown = shutdown.clone();
    let task =
        tokio::spawn(async move { host_runtime::run(run_handler, config, run_shutdown).await });
    let publication = support::connection_file(data_root.path());

    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(
        !publication.exists(),
        "publication must remain absent while initialization is blocked"
    );
    handler.release_init();
    let deadline = tokio::time::Instant::now() + BUDGET;
    while !publication.exists() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "publication missing"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    shutdown.cancel();
    task.await
        .expect("run task")
        .expect("shutdown after initialization");
}

#[tokio::test]
async fn initialization_timeout_aborts_and_joins_the_callback() {
    let data_root = tempfile::tempdir().expect("temp root");
    let handler = TestHandler::new();
    handler.block_init();
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        timing: host_runtime::HostTiming {
            lifecycle_callback_deadline: Duration::from_millis(50),
            ..Default::default()
        },
        ..Default::default()
    };
    let result = host_runtime::run(
        handler.clone(),
        config,
        host_runtime::CancellationToken::new(),
    )
    .await;
    assert!(matches!(
        result,
        Err(host_runtime::HostError::InitFailed(_))
    ));
    handler.release_init();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(
        !handler.events().contains(&Event::Initialized),
        "a timed-out initialization task must not continue detached"
    );
}

#[tokio::test]
async fn transport_serves_while_the_handler_reports_degraded_storage() {
    let host = TestHost::start_with(|config| {
        config.timing.health_interval = Duration::from_millis(50);
    })
    .await;
    host.handler
        .set_health(host_runtime::HealthStatus::Degraded, Some("store opening"));

    // Discovery, authentication, catalog, and bind succeed before the lease expires.
    let mut client = host.client().await;
    let corr = client
        .control(&serde_json::json!({"op": "catalog.list"}))
        .await
        .expect("catalog");
    let frame = client.frame_within(BUDGET).await.expect("catalog reply");
    assert_eq!(frame.corr, corr);
    assert_eq!(frame.ty, TY_RESPONSE);

    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "degraded")
        .await
        .expect("bind still works while storage opens");

    // transport disconnect.
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({
                "mode": "error",
                "code": "store_unavailable",
                "message": "still opening"
            })),
        )
        .await
        .expect("send");
    let frame = client.frame_within(BUDGET).await.expect("terminal");
    assert_eq!(frame.error_code(), "store_unavailable");

    // Health ran internally and never appeared as a client operation.
    let deadline = tokio::time::Instant::now() + BUDGET;
    while !host.handler.events().contains(&Event::Health) {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the internal health task must run"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let frame = {
        let corr = client
            .control(&serde_json::json!({"op": "health"}))
            .await
            .expect("health op");
        let (_, frame) = client
            .frames_until_corr(corr, BUDGET)
            .await
            .expect("terminal");
        frame
    };
    assert_eq!(
        frame.error_code(),
        "unsupported_operation",
        "handler health must not be reachable as a client JSON operation"
    );

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn saturated_handshake_capacity_closes_without_reading_client_bytes() {
    let host = TestHost::start_with(|config| {
        config.limits.max_handshakes = 1;
    })
    .await;

    // The test occupies the only handshake slot with a socket that never speaks.
    let squatter = raw_client::connect_unauthenticated(&host.info)
        .await
        .expect("squatter connects");

    // The test waits until the host accepts the socket and charges its handshake slot.
    tokio::time::sleep(Duration::from_millis(100)).await;

    // EOF proves the host enforced capacity before reading the second peer's handshake.
    let mut rejected = raw_client::connect_unauthenticated(&host.info)
        .await
        .expect("second connects");
    use tokio::io::AsyncReadExt;
    let mut buf = [0u8; 1];
    let read = tokio::time::timeout(Duration::from_secs(3), rejected.read(&mut buf)).await;
    assert!(
        matches!(read, Ok(Ok(0)) | Ok(Err(_))),
        "an over-capacity accept must be closed without a reply"
    );

    // Releasing the squatter frees its slot, and a fresh client authenticates.
    drop(squatter);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        if raw_client::RawClient::connect(&host.info).await.is_ok() {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the handshake slot must be released"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn saturated_connection_capacity_closes_after_authentication() {
    let host = TestHost::start_with(|config| {
        config.limits.max_connections = 1;
    })
    .await;

    let mut first = host.client().await;
    // The first generation stays live and usable.
    let corr = first
        .control(&serde_json::json!({"op": "catalog.list"}))
        .await
        .expect("catalog");
    let frame = first.frame_within(BUDGET).await.expect("reply");
    assert_eq!(frame.corr, corr);

    // ServerProof must arrive before the post-authentication capacity close;
    // An accept-time capacity check would close the second connection before `ServerProof` arrives.
    let mut second = raw_client::RawClient::connect_setup_only(&host.info)
        .await
        .expect("the proof exchange completes before promotion is refused");
    let said = second.bytes_until_close(Duration::from_secs(3)).await;
    assert_eq!(
        said.expect("a connection beyond capacity must be closed"),
        b"\x0f\0\0\0{\"type\":\"full\"}",
        "the host says why, in one setup message"
    );

    // Releasing the first connection frees its capacity class.
    drop(first);
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(mut client) = raw_client::RawClient::connect(&host.info).await {
            let corr = client
                .control(&serde_json::json!({"op": "catalog.list"}))
                .await
                .expect("catalog");
            if client
                .frames_until_corr(corr, Duration::from_secs(2))
                .await
                .is_ok()
            {
                break;
            }
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "authenticated capacity must be released"
        );
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    host.shutdown_gracefully().await;
}

/// A sustained unauthenticated flood may exhaust only its own class; existing work and shutdown must still make progress.
#[tokio::test]
async fn an_unauthenticated_flood_cannot_starve_established_work() {
    let host = TestHost::start_with(|config| {
        config.limits.max_handshakes = 4;
    })
    .await;

    let mut established = host.client().await;
    let (channel, epoch) = established
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "established")
        .await
        .expect("route");

    let flooding = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(true));
    let info = host.info.clone();
    let flag = flooding.clone();
    let flood = tokio::spawn(async move {
        let mut held = Vec::new();
        while flag.load(std::sync::atomic::Ordering::Relaxed) {
            if let Ok(socket) = raw_client::connect_unauthenticated(&info).await {
                // Each silent socket occupies a handshake slot until the absolute authentication deadline expires.
                held.push(socket);
            }
            if held.len() > 64 {
                held.clear();
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    });

    // Established routed work still completes under the flood.
    for index in 0..5 {
        let corr = established.next_corr();
        established
            .send_frame(
                TY_REQUEST,
                FLAGS_INTERACTIVE,
                channel,
                epoch,
                corr,
                &support::echo_body(&format!("under-flood-{index}")),
            )
            .await
            .expect("send");
        let (_, frame) = established
            .frames_until_corr(corr, Duration::from_secs(10))
            .await
            .expect("established work must still complete");
        assert_eq!(frame.ty, TY_RESPONSE);
    }

    // Shutdown still reaches its deadline while the flood continues.
    let handler = host.handler.clone();
    host.shutdown().await.expect("shutdown under flood");
    assert!(handler.handler_dropped());

    flooding.store(false, std::sync::atomic::Ordering::Relaxed);
    let _ = flood.await;
}

/// Host-owned ping correlations prevent a numerically equal consumer correlation from cross-settling.
#[tokio::test]
async fn ping_and_consumer_correlations_do_not_cross_settle() {
    let host = TestHost::start_with(|config| {
        config.liveness = Some(host_runtime::LivenessPolicy {
            ping_interval: Duration::from_millis(50),
            pong_deadline: Duration::from_secs(30),
            invalidate_on_missed: false,
        });
    })
    .await;

    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "ping")
        .await
        .expect("route");

    let corr = client.next_corr();
    assert_eq!(corr, 2);
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &mode_body(serde_json::json!({"mode": "hang"})),
        )
        .await
        .expect("send pending request");

    let equal_ping = loop {
        let frame = client.frame_within(BUDGET).await.expect("frame");
        if frame.ty != TY_PING {
            continue;
        }
        client
            .send_frame(TY_PONG, frame.flags, 0, 0, frame.corr, &[])
            .await
            .expect("pong echo");
        if frame.corr == corr {
            break frame;
        }
    };
    assert_eq!(equal_ping.channel, 0);
    assert_eq!(equal_ping.epoch, 0);
    assert_eq!(equal_ping.corr, corr);

    client
        .send_frame(
            support::raw_client::TY_CANCEL,
            FLAGS_PURE_HEADER,
            channel,
            epoch,
            corr,
            &[],
        )
        .await
        .expect("cancel equal-correlation request");
    let (_, frame) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("consumer terminal");
    assert_eq!(
        frame.ty,
        support::raw_client::TY_ERROR,
        "unexpected consumer frame: {frame:?}"
    );
    assert_eq!(frame.error_code(), "cancelled");

    // An unmatched Pong is dropped without disturbing the generation.
    client
        .send_frame(TY_PONG, FLAGS_PURE_HEADER, 0, 0, 999_999, &[])
        .await
        .expect("unmatched pong");
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &support::echo_body("after-unmatched-pong"),
        )
        .await
        .expect("send");
    let (_, frame) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("still serving");
    assert_eq!(frame.ty, TY_RESPONSE);

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn liveness_is_disabled_by_default() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "no-ping")
        .await
        .expect("route");

    // With no configured policy the host must not probe at all.
    assert!(
        tokio::time::timeout(Duration::from_millis(500), client.expect_frame())
            .await
            .is_err(),
        "a default host must not send Ping"
    );

    host.shutdown_gracefully().await;
}

#[tokio::test]
async fn shutdown_drains_admitted_work_then_says_goodbye() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "drain")
        .await
        .expect("route");

    // The drain cancels in-flight work.
    let hanging = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            hanging,
            &mode_body(serde_json::json!({"mode": "hang"})),
        )
        .await
        .expect("send hanging");
    let deadline = tokio::time::Instant::now() + BUDGET;
    while host.handler.dispatch_count() == 0 {
        assert!(tokio::time::Instant::now() < deadline, "handler never ran");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let handler = host.handler.clone();
    let shutdown_task = tokio::spawn(async move { host.shutdown().await });

    // The drain terminal arrives while the writer is still live, then the connection sends `Goodbye`.
    let frames = client.drain_until_close(Duration::from_secs(15)).await;
    let cancelled = frames
        .iter()
        .position(|frame| frame.corr == hanging)
        .expect("the drain must settle admitted work");
    assert_eq!(frames[cancelled].error_code(), "cancelled");
    let goodbye = frames
        .iter()
        .position(|frame| frame.ty == TY_GOODBYE && frame.channel == 0 && frame.corr == 0);
    if let Some(goodbye) = goodbye {
        assert!(
            cancelled < goodbye,
            "Goodbye must follow drain terminals, or they arrive on a retired generation"
        );
    }

    shutdown_task
        .await
        .expect("shutdown task joins")
        .expect("graceful shutdown");
    assert!(handler.handler_dropped());
    assert_eq!(
        handler.route_gones().len(),
        1,
        "every handler-visible route is cleaned exactly once"
    );
}

#[tokio::test]
async fn shutdown_refuses_new_routes_and_new_routed_work() {
    let host = TestHost::start_with(|config| {
        config.timing.lifecycle_callback_deadline = Duration::from_secs(10);
    })
    .await;
    host.handler.block_route_gone();
    let mut client = host.client().await;
    let (channel, epoch) = client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "freeze")
        .await
        .expect("route");

    // The test holds the drain open so the frozen-admission window is observable.
    let hanging = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            hanging,
            &mode_body(serde_json::json!({"mode": "hang"})),
        )
        .await
        .expect("send hanging");
    let deadline = tokio::time::Instant::now() + BUDGET;
    while host.handler.dispatch_count() == 0 {
        assert!(tokio::time::Instant::now() < deadline, "handler never ran");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    let publication = host.publication_path();
    let handler = host.handler.clone();
    let info = host.info.clone();
    let shutdown_task = tokio::spawn(async move { host.shutdown().await });

    // The drain unlinks the fenced publication before it completes.
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while publication.exists() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the publication must be removed during shutdown"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // A new client can no longer discover the host.
    assert!(raw_client::discover(&publication).is_err());
    let _ = info;

    let open_corr = client
        .control(&serde_json::json!({
            "op": "route.open",
            "target": {"kind": "tool_provider", "module_id": LINKED_MODULE_ID},
            "identity": {"project_root": ROOT, "harness": "opencode", "session": "late"}
        }))
        .await
        .expect("post-freeze route open");
    let (mut seen, open_error) = client
        .frames_until_corr(open_corr, BUDGET)
        .await
        .expect("route-open refusal");
    assert_eq!(open_error.error_code(), "target_unavailable");

    let request_corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE,
            channel,
            epoch,
            request_corr,
            &support::echo_body("late"),
        )
        .await
        .expect("post-freeze request");
    let (more, request_error) = client
        .frames_until_corr(request_corr, BUDGET)
        .await
        .expect("routed refusal");
    seen.extend(more);
    assert_eq!(request_error.error_code(), "server_busy");

    handler.release_route_gone();
    seen.extend(client.drain_until_close(Duration::from_secs(15)).await);
    assert!(
        seen.iter().any(|frame| frame.corr == hanging),
        "admitted work must receive a terminal"
    );

    shutdown_task
        .await
        .expect("shutdown joins")
        .expect("graceful shutdown");
    assert!(handler.handler_dropped());
}

/// A panicking lifecycle callback is host-fatal: shutdown must not report success.
#[tokio::test]
async fn a_panicking_bind_is_cleaned_before_fatal_shutdown() {
    let host = TestHost::start_with(|config| {
        config.timing.lifecycle_callback_deadline = Duration::from_millis(300);
    })
    .await;
    host.handler.set_bind_policy(BindPolicy::Panic);
    let mut client = host.client().await;
    let _ = client
        .control(&serde_json::json!({
            "op": "route.open",
            "target": {"kind": "tool_provider", "module_id": LINKED_MODULE_ID},
            "identity": {"project_root": ROOT, "harness": "opencode", "session": "panic-bind"}
        }))
        .await
        .expect("route open");

    let handler = host.handler.clone();
    let deadline = tokio::time::Instant::now() + BUDGET;
    while handler.binds().is_empty() {
        assert!(tokio::time::Instant::now() < deadline, "bind never started");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let result = host.shutdown().await;
    assert!(
        matches!(result, Err(host_runtime::HostError::LifecycleFatal(_))),
        "expected lifecycle fatal, got {result:?}"
    );
    assert_eq!(handler.binds().len(), 1);
    assert_eq!(
        handler.route_gones(),
        handler.binds(),
        "a bind that observed its handle is still owed route-gone"
    );
}

/// A bind that never resolves expires its lifecycle deadline; the host is fatal and the
/// handler still receives route-gone for the handle it observed.
#[tokio::test]
async fn a_hung_bind_is_cleaned_before_fatal_shutdown() {
    let host = TestHost::start_with(|config| {
        config.timing.lifecycle_callback_deadline = Duration::from_millis(300);
    })
    .await;
    host.handler.set_bind_policy(BindPolicy::Hang);
    let mut client = host.client().await;
    let _ = client
        .control(&serde_json::json!({
            "op": "route.open",
            "target": {"kind": "tool_provider", "module_id": LINKED_MODULE_ID},
            "identity": {"project_root": ROOT, "harness": "opencode", "session": "hung-bind"}
        }))
        .await
        .expect("route open");

    let handler = host.handler.clone();
    let deadline = tokio::time::Instant::now() + BUDGET;
    while handler.binds().is_empty() {
        assert!(tokio::time::Instant::now() < deadline, "bind never started");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let deadline = tokio::time::Instant::now() + BUDGET;
    while handler.route_gones().is_empty() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the expired bind must still produce route-gone"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let result = host.shutdown().await;
    assert!(
        matches!(result, Err(host_runtime::HostError::LifecycleFatal(_))),
        "expected lifecycle fatal, got {result:?}"
    );
    assert_eq!(handler.binds().len(), 1);
    assert_eq!(
        handler.route_gones(),
        handler.binds(),
        "a bind that observed its handle is still owed route-gone"
    );
}

/// A blocking bind cannot be interrupted; route-gone waits for it to return, preventing concurrent callbacks for one handle.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_thread_blocking_bind_receives_route_gone_only_after_it_returns() {
    let host = TestHost::start_with(|config| {
        config.timing.lifecycle_callback_deadline = Duration::from_millis(200);
    })
    .await;
    host.handler
        .set_bind_policy(BindPolicy::BlockThread(Duration::from_millis(700)));
    let mut client = host.client().await;
    let _ = client
        .control(&serde_json::json!({
            "op": "route.open",
            "target": {"kind": "tool_provider", "module_id": LINKED_MODULE_ID},
            "identity": {"project_root": ROOT, "harness": "opencode", "session": "blocking-bind"}
        }))
        .await
        .expect("route open");

    let handler = host.handler.clone();
    let deadline = tokio::time::Instant::now() + BUDGET;
    while handler.route_gones().is_empty() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the expired bind must still produce route-gone"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(
        !handler.route_gone_overlapped_bind(),
        "route-gone ran while the bind callback was still executing"
    );
    let result = host.shutdown().await;
    assert!(
        matches!(result, Err(host_runtime::HostError::LifecycleFatal(_))),
        "expected lifecycle fatal, got {result:?}"
    );
    assert_eq!(handler.route_gones(), handler.binds());
}

#[tokio::test]
async fn a_hung_route_gone_callback_is_fatal_rather_than_falsely_graceful() {
    let host = TestHost::start_with(|config| {
        config.timing.lifecycle_callback_deadline = Duration::from_millis(300);
        config.timing.shutdown_deadline = Duration::from_secs(3);
    })
    .await;
    let mut client = host.client().await;
    client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "hang-gone")
        .await
        .expect("route");
    host.handler.hang_route_gone();

    let handler = host.handler.clone();
    let result = host.shutdown().await;
    let err = match result {
        Ok(()) => panic!("a hung route-gone callback must not report graceful shutdown"),
        Err(err) => err,
    };
    assert!(
        matches!(
            err,
            host_runtime::HostError::LifecycleFatal(_)
                | host_runtime::HostError::ShutdownDeadlineExpired
        ),
        "expected a fatal shutdown result, got {err}"
    );
    // The handler is released even when route-gone does not complete.
    assert!(handler.handler_dropped());
}

#[tokio::test]
async fn a_panicking_route_gone_callback_is_fatal() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "panic-gone")
        .await
        .expect("route");
    host.handler.panic_route_gone();

    let result = host.shutdown().await;
    assert!(
        matches!(
            result,
            Err(host_runtime::HostError::LifecycleFatal(_))
                | Err(host_runtime::HostError::ShutdownDeadlineExpired)
        ),
        "a panicking lifecycle callback must be fatal, got {result:?}"
    );
}

#[tokio::test]
async fn a_close_racing_an_in_flight_bind_never_publishes_the_route() {
    let host = TestHost::start().await;
    host.handler.set_bind_policy(BindPolicy::BlockUntilReleased);
    let mut client = host.client().await;

    let corr = client
        .control(&serde_json::json!({
            "op": "route.open",
            "target": {"kind": "tool_provider", "module_id": LINKED_MODULE_ID},
            "identity": {"project_root": ROOT, "harness": "opencode", "session": "racing"}
        }))
        .await
        .expect("send route.open");
    let _ = corr;

    // `route_gone` must observe a generation whose `bind` callback started.
    let deadline = tokio::time::Instant::now() + BUDGET;
    while host.handler.binds().is_empty() {
        assert!(tokio::time::Instant::now() < deadline, "bind never started");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    drop(client);
    host.handler.release_bind();

    // Close wins: route-gone still runs exactly once for the observed handle.
    let deadline = tokio::time::Instant::now() + BUDGET;
    loop {
        let gones = host.handler.route_gones();
        if gones.len() == 1 {
            assert_eq!(gones, host.handler.binds());
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "route-gone must run once for a bind the close raced, saw {gones:?}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    host.shutdown_gracefully().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lock_release_follows_route_gone_and_handler_drop() {
    let data_root = tempfile::tempdir().expect("temp root");
    let host = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| {
            config.data_dir = Some(path);
            config.timing.lifecycle_callback_deadline = Duration::from_secs(10);
        }
    })
    .await
    .expect("host publishes");
    let mut client = host.client().await;
    client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "ordered-shutdown")
        .await
        .expect("route");
    host.handler.block_route_gone();
    host.handler.block_handler_drop();
    let handler = host.handler.clone();
    let shutdown = tokio::spawn(async move { host.shutdown().await });
    tokio::time::sleep(Duration::from_millis(100)).await;

    let blocked = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await;
    assert!(
        matches!(blocked, Err(host_runtime::HostError::Instance(_))),
        "the lock must remain held while route-gone is blocked"
    );

    handler.release_route_gone();
    let deadline = tokio::time::Instant::now() + BUDGET;
    while !handler.handler_drop_started() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "handler drop never started"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let blocked_during_drop = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await;
    assert!(
        matches!(
            blocked_during_drop,
            Err(host_runtime::HostError::Instance(_))
        ),
        "the lock must remain held until handler drop completes"
    );
    handler.release_handler_drop();
    shutdown
        .await
        .expect("shutdown task")
        .expect("graceful shutdown");
    let events = handler.events();
    let route_gone = events
        .iter()
        .position(|event| matches!(event, Event::RouteGone(_)))
        .expect("route-gone event");
    let handler_drop = events
        .iter()
        .position(|event| *event == Event::HandlerDropped)
        .expect("handler-drop event");
    assert!(route_gone < handler_drop);

    let successor = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await
    .expect("successor starts after ordered cleanup");
    successor.shutdown_gracefully().await;
}

#[tokio::test]
async fn a_successor_starts_only_after_the_predecessor_releases_its_lock() {
    let data_root = tempfile::tempdir().expect("temp root");
    let first = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await
    .expect("first host publishes");
    let first_info = first.info.clone();

    let blocked = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await;
    assert!(
        matches!(blocked, Err(host_runtime::HostError::Instance(_))),
        "a second instance must be refused while the lock is held"
    );

    first.shutdown_gracefully().await;

    let second = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await
    .expect("successor publishes after the lock is released");
    assert_ne!(
        second.info.key, first_info.key,
        "each incarnation mints a fresh key"
    );
    assert_ne!(
        second.info.daemon_id, first_info.daemon_id,
        "each incarnation mints a fresh daemon ID"
    );

    assert!(
        raw_client::RawClient::connect(&first_info).await.is_err(),
        "mixed-generation credentials must fail closed"
    );

    second.shutdown_gracefully().await;
}

#[tokio::test]
async fn shutdown_callback_deadline_expiry_retains_the_handler_until_it_stops() {
    let host = TestHost::start().await;
    host.handler.block_shutdown();
    let handler = host.handler.clone();

    let result = host.shutdown().await;
    assert!(
        matches!(result, Err(HostError::LifecycleFatal(ref message))
            if message.contains("shutdown callback")),
        "an overrunning shutdown callback must be reported as lifecycle-fatal, got {result:?}"
    );
    // The callback is still executing: the handler must stay owned.
    assert!(
        !handler.handler_dropped(),
        "the handler must not drop while its shutdown callback runs"
    );
    assert!(
        handler
            .events()
            .iter()
            .all(|event| *event != Event::Shutdown),
        "the blocked callback has not completed yet"
    );

    handler.release_shutdown();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    while !handler.handler_dropped() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the handler must drop once the shutdown callback stops"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert!(handler.events().contains(&Event::Shutdown));
}

/// Before and during runtime drop, `probe_lifecycle` reports the instance lock as held while each blocking job runs.
#[test]
fn a_runtime_dropped_under_a_blocking_job_keeps_the_instance_lock() {
    const LATE_JOB: &str = "a job that starts once run has returned";
    const CALLBACK: &str = "the shutdown callback";
    const PANICKED: &str = "a job beside a shutdown callback that panicked";
    const ABANDONED: &str = "a job beside an abandoned run whose shutdown callback panicked";
    const STARTUP: &str = "a job beside an initialization that missed its deadline";
    const MISSED_START: &str = "a job beside a missed start whose shutdown callback panicked";
    const FAILED_START: &str = "a job beside a failed start whose shutdown callback panicked";
    const DROPPED_RUN: &str = "a job under a run that the runtime drops";
    const DROPPED_OUTSIDE: &str = "a job under a run dropped outside a runtime";
    const DROPPED_STARTING: &str = "a job under a starting run dropped outside a runtime";
    for case in [
        LATE_JOB,
        CALLBACK,
        PANICKED,
        ABANDONED,
        STARTUP,
        MISSED_START,
        FAILED_START,
        DROPPED_RUN,
        DROPPED_OUTSIDE,
        DROPPED_STARTING,
    ] {
        let data_root = tempfile::tempdir().expect("temp root");
        let state = || {
            host_runtime::probe_lifecycle(
                Some(data_root.path()),
                &host_runtime::ProbeFreshness::default(),
            )
            .expect("probe")
            .state
        };
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("runtime");
        let (entered, running) = std::sync::mpsc::channel();
        let (release, held) = std::sync::mpsc::channel::<()>();
        let mut job = Some(move || {
            entered.send(()).expect("the test waits for the job");
            let _ = held.recv();
        });
        let handler = TestHandler::new();
        handler.block_shutdown();
        let (panicking, panicked) = std::sync::mpsc::channel();
        match case {
            CALLBACK => handler.hold_shutdown(job.take().expect("the job")),
            PANICKED | ABANDONED | MISSED_START | FAILED_START => {
                handler.hold_shutdown(move || {
                    let _ = panicking.send(());
                    panic!("the callback fails");
                });
            }
            _ => {}
        }
        match case {
            STARTUP | MISSED_START | DROPPED_STARTING => handler.block_init(),
            FAILED_START => handler.fail_init("the start fails"),
            _ => {}
        }
        let config = host_runtime::HostConfig {
            data_dir: Some(data_root.path().to_path_buf()),
            timing: host_runtime::HostTiming {
                lifecycle_callback_deadline: Duration::from_millis(500),
                ..Default::default()
            },
            ..Default::default()
        };
        let shutdown = host_runtime::CancellationToken::new();
        let mut host = Box::pin(host_runtime::run(handler, config, shutdown.clone()));
        // The state that the run is polled to ahead of its end; a start that fails reaches none.
        let polled_to = match case {
            STARTUP | MISSED_START | FAILED_START => None,
            DROPPED_STARTING => Some(host_runtime::LifecycleState::Starting),
            _ => Some(host_runtime::LifecycleState::Running),
        };
        if let Some(polled_to) = polled_to {
            runtime.block_on(async {
                let runs = tokio::time::timeout(BUDGET, async {
                    while state() != polled_to {
                        tokio::time::sleep(Duration::from_millis(10)).await;
                    }
                });
                tokio::select! {
                    result = &mut host => panic!("{case}: the host ended with {result:?}"),
                    runs = runs => runs.expect(case),
                }
            });
        }
        let failure = match case {
            ABANDONED | DROPPED_RUN | DROPPED_OUTSIDE | DROPPED_STARTING => None,
            PANICKED => Some("shutdown callback panicked"),
            STARTUP | MISSED_START => Some("initialize deadline expired"),
            FAILED_START => Some("bytes of detail redacted"),
            _ => Some("shutdown callback deadline expired"),
        };
        if let Some(failure) = failure {
            if polled_to.is_some() {
                shutdown.cancel();
            }
            let result = runtime.block_on(&mut host).expect_err(case).to_string();
            assert!(result.contains(failure), "{case}: {result}");
        }
        if let Some(job) = job {
            runtime.spawn_blocking(job);
        }
        running.recv_timeout(BUDGET).expect(case);
        if case == DROPPED_RUN || case == ABANDONED {
            let run = runtime.spawn(host);
            if case == ABANDONED {
                run.abort();
            }
        } else {
            drop(host);
        }
        if case == MISSED_START {
            // The cleanup task runs the callback behind the end of `run`; the watches follow its panic.
            panicked.recv_timeout(BUDGET).expect(case);
        }

        let watch = |when: &str| {
            let watched = std::time::Instant::now();
            while watched.elapsed() < Duration::from_millis(500) {
                assert_ne!(
                    state(),
                    host_runtime::LifecycleState::Stopped,
                    "{case} is still held {when}"
                );
                std::thread::sleep(Duration::from_millis(10));
            }
        };
        watch("ahead of the runtime drop");
        let dropping = std::thread::spawn(move || drop(runtime));
        watch("during the runtime drop");
        release.send(()).expect(case);
        dropping.join().expect("the runtime's drop ends");
        assert_eq!(state(), host_runtime::LifecycleState::Stopping, "{case}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn delayed_lifecycle_callback_runs_shutdown_once_before_successor_starts() {
    let data_root = tempfile::tempdir().expect("temp root");
    let handler = TestHandler::new();
    handler.block_shutdown();
    let route_gone_started = Arc::new(AtomicBool::new(false));
    let route_gone_release = RouteGoneRelease(Arc::new((Mutex::new(false), Condvar::new())));
    let shutdown_calls = Arc::new(AtomicUsize::new(0));
    let runtime_handler = DelayedRouteGoneHandler {
        inner: handler.clone(),
        route_gone_started: Arc::clone(&route_gone_started),
        route_gone_release: Arc::clone(&route_gone_release.0),
        shutdown_calls: Arc::clone(&shutdown_calls),
    };
    let shutdown = host_runtime::CancellationToken::new();
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        timing: host_runtime::HostTiming {
            shutdown_deadline: Duration::from_millis(100),
            lifecycle_callback_deadline: Duration::from_millis(50),
            ..Default::default()
        },
        ..Default::default()
    };
    let run_shutdown = shutdown.clone();
    let task =
        tokio::spawn(async move { host_runtime::run(runtime_handler, config, run_shutdown).await });
    let publication = support::connection_file(data_root.path());
    let deadline = tokio::time::Instant::now() + BUDGET;
    while !publication.exists() {
        assert!(!task.is_finished(), "host exited before publishing");
        assert!(
            tokio::time::Instant::now() < deadline,
            "host did not publish"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let info = raw_client::discover(&publication).expect("publication validates");
    let mut client = raw_client::RawClient::connect(&info)
        .await
        .expect("client authenticates");
    client
        .route_open(LINKED_MODULE_ID, ROOT, "opencode", "delayed-route-gone")
        .await
        .expect("route");

    shutdown.cancel();
    let deadline = tokio::time::Instant::now() + BUDGET;
    while !route_gone_started.load(Ordering::SeqCst) {
        assert!(
            tokio::time::Instant::now() < deadline,
            "route-gone callback did not start"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let result = tokio::time::timeout(BUDGET, task)
        .await
        .expect("run returns after the lifecycle-chain wait")
        .expect("run task joins");
    // Two watches end at about the same time, that of the callback and that of the shutdown, which waits for it. Under load either is the first, and its words stand.
    assert!(
        matches!(result, Err(HostError::LifecycleFatal(ref message))
            if message.contains("route_gone callback deadline expired")
                || message.contains("lifecycle callback did not stop before handler shutdown")),
        "the delayed callback must fail shutdown, got {result:?}"
    );
    assert!(
        handler.route_gones().is_empty(),
        "the callback must still be blocked after both lifecycle waits"
    );
    assert_eq!(
        shutdown_calls.load(Ordering::SeqCst),
        0,
        "handler shutdown must not overlap the lifecycle callback"
    );

    let blocked = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await;
    assert!(
        matches!(blocked, Err(HostError::Instance(_))),
        "the reaper must retain the lock after run returns"
    );

    route_gone_release.open();
    let deadline = tokio::time::Instant::now() + BUDGET;
    while shutdown_calls.load(Ordering::SeqCst) == 0 {
        assert!(
            tokio::time::Instant::now() < deadline,
            "handler shutdown did not start after route-gone drained"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(
        shutdown_calls.load(Ordering::SeqCst),
        1,
        "handler shutdown must start exactly once"
    );

    let successor =
        assert_lock_released_only_after_shutdown_callback(&handler, data_root.path()).await;
    assert_eq!(
        shutdown_calls.load(Ordering::SeqCst),
        1,
        "handler shutdown must run exactly once"
    );
    assert_eq!(
        handler
            .events()
            .iter()
            .filter(|event| **event == Event::Shutdown)
            .count(),
        1,
        "handler shutdown must complete exactly once"
    );
    successor.shutdown_gracefully().await;
}

/// The instance lock remains held until the blocked shutdown callback completes.
/// The instance lock refuses a successor until the blocked shutdown callback completes.
async fn assert_lock_released_only_after_shutdown_callback(
    handler: &TestHandler,
    data_root: &std::path::Path,
) -> TestHost {
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(
        !handler.events().contains(&Event::Shutdown),
        "the blocked shutdown callback has not completed"
    );
    let blocked = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await;
    assert!(
        matches!(blocked, Err(HostError::Instance(_))),
        "the lock must stay held while the shutdown callback runs"
    );

    handler.release_shutdown();
    let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
    loop {
        let attempt = TestHost::try_start_with(TestHandler::new(), {
            let path = data_root.to_path_buf();
            move |config| config.data_dir = Some(path)
        })
        .await;
        if let Ok(successor) = attempt {
            assert!(
                handler.events().contains(&Event::Shutdown),
                "the shutdown callback completes before the lock releases"
            );
            return successor;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the lock must release once the shutdown callback stops"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

/// Only `shutdown` stops and drains component-owned work.
/// The instance lock must remain held until `shutdown` drains component-owned work.
/// beside it.
#[tokio::test]
async fn an_abandoned_run_future_runs_the_shutdown_callback_before_lock_release() {
    let data_root = tempfile::tempdir().expect("temp root");
    let handler = TestHandler::new();
    handler.block_shutdown();
    let shutdown = host_runtime::CancellationToken::new();
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        ..Default::default()
    };
    let run_handler = handler.clone();
    let run_shutdown = shutdown.clone();
    let task =
        tokio::spawn(async move { host_runtime::run(run_handler, config, run_shutdown).await });
    let publication = support::connection_file(data_root.path());
    let deadline = tokio::time::Instant::now() + BUDGET;
    while !publication.exists() {
        assert!(!task.is_finished(), "host exited before publishing");
        assert!(
            tokio::time::Instant::now() < deadline,
            "host did not publish"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    // After `run` is abandoned, forced cleanup owns the instance guard.
    task.abort();
    assert!(
        task.await.is_err(),
        "the aborted run future cannot complete"
    );

    let successor =
        assert_lock_released_only_after_shutdown_callback(&handler, data_root.path()).await;
    assert_eq!(
        handler
            .events()
            .iter()
            .filter(|event| **event == Event::Shutdown)
            .count(),
        1,
        "the abandoned incarnation runs its shutdown callback exactly once"
    );
    successor.shutdown_gracefully().await;
}

/// A shutdown request during initialization aborts initialization and reaps the handler before releasing the instance lock.
/// The detached reaper invokes the handler shutdown callback before releasing the instance lock.
/// Interrupted initialization can hand work to component-owned trackers.
/// Only `shutdown` drains work held by component-owned trackers.
#[tokio::test]
async fn shutdown_during_initialization_runs_the_shutdown_callback_before_lock_release() {
    let data_root = tempfile::tempdir().expect("temp root");
    let handler = TestHandler::new();
    handler.block_init();
    handler.block_shutdown();
    let shutdown = host_runtime::CancellationToken::new();
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        ..Default::default()
    };
    let run_handler = handler.clone();
    let run_shutdown = shutdown.clone();
    let task =
        tokio::spawn(async move { host_runtime::run(run_handler, config, run_shutdown).await });
    tokio::time::sleep(Duration::from_millis(100)).await;
    shutdown.cancel();
    let result = task.await.expect("run task joins");
    assert!(
        matches!(result, Err(HostError::InitFailed(_))),
        "shutdown during initialization fails startup, got {result:?}"
    );

    let successor =
        assert_lock_released_only_after_shutdown_callback(&handler, data_root.path()).await;
    assert!(
        !handler.events().contains(&Event::Initialized),
        "the aborted initialize must not complete detached"
    );
    successor.shutdown_gracefully().await;
}

/// Dropping the `run` future must not release the instance lock while initialization may still run.
#[tokio::test]
async fn an_abandoned_run_future_during_initialization_runs_the_shutdown_callback_before_lock_release()
 {
    let data_root = tempfile::tempdir().expect("temp root");
    let handler = TestHandler::new();
    handler.block_init();
    handler.block_shutdown();
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        ..Default::default()
    };
    let run_handler = handler.clone();
    let task = tokio::spawn(async move {
        host_runtime::run(run_handler, config, host_runtime::CancellationToken::new()).await
    });
    tokio::time::sleep(Duration::from_millis(100)).await;
    assert!(
        !task.is_finished(),
        "host exited before initialization blocked"
    );
    task.abort();
    assert!(
        task.await.is_err(),
        "the aborted run future cannot complete"
    );

    let successor =
        assert_lock_released_only_after_shutdown_callback(&handler, data_root.path()).await;
    assert!(
        !handler.events().contains(&Event::Initialized),
        "the aborted initialize must not complete detached"
    );
    successor.shutdown_gracefully().await;
}

/// The initialize-deadline path uses the shutdown-during-init reaper.
/// The initialize-deadline reaper invokes the shutdown callback before releasing the instance lock.
#[tokio::test]
async fn initialization_deadline_expiry_runs_the_shutdown_callback_before_lock_release() {
    let data_root = tempfile::tempdir().expect("temp root");
    let handler = TestHandler::new();
    handler.block_init();
    handler.block_shutdown();
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        timing: host_runtime::HostTiming {
            lifecycle_callback_deadline: Duration::from_millis(50),
            ..Default::default()
        },
        ..Default::default()
    };
    let result = host_runtime::run(
        handler.clone(),
        config,
        host_runtime::CancellationToken::new(),
    )
    .await;
    assert!(
        matches!(result, Err(HostError::InitFailed(_))),
        "an initialize deadline expiry fails startup, got {result:?}"
    );

    let successor =
        assert_lock_released_only_after_shutdown_callback(&handler, data_root.path()).await;
    assert!(
        !handler.events().contains(&Event::Initialized),
        "the aborted initialize must not complete detached"
    );
    successor.shutdown_gracefully().await;
}

/// An initialization failure still invokes the handler shutdown callback.
/// If a composite's secondary initialization fails, its primary may already have initialized.
/// Only the shutdown callback stops work initialized by the composite's primary.
/// `run` awaits the shutdown callback, so returning from `run` cannot release the instance lock while handler-owned work remains live.
#[tokio::test]
async fn a_failed_initialization_runs_the_shutdown_callback_before_lock_release() {
    let data_root = tempfile::tempdir().expect("temp root");
    let handler = TestHandler::new();
    handler.fail_init("secondary component failed to initialize");
    handler.block_shutdown();
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        ..Default::default()
    };
    let run_handler = handler.clone();
    let mut task = tokio::spawn(async move {
        host_runtime::run(run_handler, config, host_runtime::CancellationToken::new()).await
    });

    // The instance lock remains held while the shutdown callback is blocked.
    // The instance lock remains held against a successor.
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(
        tokio::time::timeout(Duration::from_millis(50), &mut task)
            .await
            .is_err(),
        "startup must not return while the shutdown callback runs"
    );
    let blocked = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await;
    assert!(
        matches!(blocked, Err(HostError::Instance(_))),
        "the lock must stay held while the shutdown callback runs"
    );

    handler.release_shutdown();
    let result = task.await.expect("run task joins");
    assert!(
        matches!(result, Err(HostError::InitFailed(_))),
        "a failed initialize fails startup, got {result:?}"
    );
    assert!(
        handler.events().contains(&Event::Shutdown),
        "the shutdown callback drains the handler on the init-failure path"
    );
    assert!(
        !handler.events().contains(&Event::Initialized),
        "the failing initialize never reports success"
    );

    let successor = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await
    .expect("the lock releases once startup returns");
    successor.shutdown_gracefully().await;
}

#[tokio::test]
async fn aborting_failed_initialization_cleanup_retains_lock_until_shutdown_stops() {
    let data_root = tempfile::tempdir().expect("temp root");
    let handler = TestHandler::new();
    handler.fail_init("secondary component failed to initialize");
    handler.block_shutdown();
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        ..Default::default()
    };
    let run_handler = handler.clone();
    let mut task = tokio::spawn(async move {
        host_runtime::run(run_handler, config, host_runtime::CancellationToken::new()).await
    });

    // A pending startup waits for the blocked shutdown callback before returning its initialization error.
    assert!(
        tokio::time::timeout(Duration::from_millis(200), &mut task)
            .await
            .is_err(),
        "startup must wait for the shutdown callback"
    );
    task.abort();
    assert!(task.await.is_err(), "the run task was aborted");

    let successor =
        assert_lock_released_only_after_shutdown_callback(&handler, data_root.path()).await;
    assert_eq!(
        handler
            .events()
            .iter()
            .filter(|event| **event == Event::Shutdown)
            .count(),
        1,
        "aborting cleanup must not invoke shutdown twice"
    );
    successor.shutdown_gracefully().await;
}

/// A run dropped while its failed start waits for the shutdown callback hands that wait to the startup cleanup's task.
/// The instance lock stands once that callback panics.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_abandoned_failed_start_keeps_the_lock_behind_a_shutdown_callback_that_panics() {
    let data_root = tempfile::tempdir().expect("temp root");
    let handler = TestHandler::new();
    handler.fail_init("secondary component failed to initialize");
    let (entered, running) = std::sync::mpsc::channel();
    let (release, held) = std::sync::mpsc::channel::<()>();
    handler.hold_shutdown(move || {
        let _ = entered.send(());
        let _ = held.recv();
        panic!("the callback fails");
    });
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        ..Default::default()
    };
    let task = tokio::spawn(host_runtime::run(
        handler,
        config,
        host_runtime::CancellationToken::new(),
    ));

    // The failed start waits for the callback, so the abort hands that wait over.
    running
        .recv_timeout(BUDGET)
        .expect("the failed start runs the shutdown callback");
    task.abort();
    assert!(task.await.is_err(), "the run task was aborted");

    drop(release);
    let watched = tokio::time::Instant::now();
    while watched.elapsed() < Duration::from_millis(500) {
        let state = host_runtime::probe_lifecycle(
            Some(data_root.path()),
            &host_runtime::ProbeFreshness::default(),
        )
        .expect("probe")
        .state;
        assert_eq!(state, host_runtime::LifecycleState::Stopping);
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
}

/// A run dropped while it waits to write the running record again hands its initialized handler to the startup cleanup's task.
/// That task runs the shutdown callback once and then releases the lock, so a successor starts on the same root.
#[tokio::test]
async fn a_run_dropped_at_the_running_records_retry_runs_the_shutdown_callback_and_frees_the_lock()
{
    let data_root = tempfile::tempdir().expect("temp root");
    let handler = TestHandler::new();
    let record = data_root
        .path()
        .join("eidnara/run")
        .join(host_runtime::LIFECYCLE_RECORD_NAME);
    // The starting record stands before the initialization starts. A directory under its name then fails each write of the running record.
    let record_in_init = record.clone();
    handler.hold_init(move || {
        std::fs::remove_file(&record_in_init).expect("remove the starting record");
        std::fs::create_dir(&record_in_init).expect("a directory at the record's name");
    });
    handler.block_shutdown();
    let (entered, running) = tokio::sync::oneshot::channel();
    handler.hold_shutdown(move || entered.send(()).expect("the test waits for the callback"));
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        ..Default::default()
    };
    let shutdown_calls = Arc::new(AtomicUsize::new(0));
    let runtime_handler = DelayedRouteGoneHandler {
        inner: handler.clone(),
        route_gone_started: Arc::default(),
        route_gone_release: Arc::default(),
        shutdown_calls: Arc::clone(&shutdown_calls),
    };
    let task = tokio::spawn(host_runtime::run(
        runtime_handler,
        config,
        host_runtime::CancellationToken::new(),
    ));
    let publication = support::connection_file(data_root.path());
    let deadline = tokio::time::Instant::now() + BUDGET;
    while !publication.exists() {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the run publishes ahead of the running record"
        );
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    task.abort();
    assert!(
        task.await.is_err_and(|end| end.is_cancelled()),
        "the run was dropped while it waited to write the running record"
    );
    std::fs::remove_dir(&record).expect("remove the directory");

    assert!(
        tokio::time::timeout(BUDGET, running).await.is_ok(),
        "the cleanup of the dropped run never ran the shutdown callback: {:?}",
        handler.events()
    );
    let successor =
        assert_lock_released_only_after_shutdown_callback(&handler, data_root.path()).await;
    let events = handler.events();
    let shutdowns = events.iter().filter(|event| **event == Event::Shutdown);
    assert_eq!(shutdowns.count(), 1, "the callback completes once");
    assert_eq!(
        shutdown_calls.load(Ordering::SeqCst),
        1,
        "the callback is entered once"
    );
    successor.shutdown_gracefully().await;
}

/// The startup's cleanup joins an initialization that missed its deadline ahead of the shutdown callback.
/// The instance lock stands while that initialization is still in a poll, though the callback returns at once.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missed_start_keeps_the_lock_until_its_initialization_has_ended() {
    let data_root = tempfile::tempdir().expect("temp root");
    let state = || {
        host_runtime::probe_lifecycle(
            Some(data_root.path()),
            &host_runtime::ProbeFreshness::default(),
        )
        .expect("probe")
        .state
    };
    let handler = TestHandler::new();
    let (entered, running) = std::sync::mpsc::channel();
    let (release, held) = std::sync::mpsc::channel::<()>();
    handler.hold_init(move || {
        let _ = entered.send(());
        let _ = held.recv();
    });
    // The deadline is also the time the initialization has to enter its poll ahead of the cleanup's abort.
    let init_deadline = Duration::from_millis(250);
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        timing: host_runtime::HostTiming {
            lifecycle_callback_deadline: init_deadline,
            ..Default::default()
        },
        ..Default::default()
    };
    let run = host_runtime::run(
        handler.clone(),
        config,
        host_runtime::CancellationToken::new(),
    );
    let result = tokio::time::timeout(BUDGET, run)
        .await
        .expect("run returns at the initialization's deadline");
    assert!(
        matches!(result, Err(HostError::InitFailed(ref message))
            if message.contains("initialize deadline expired")),
        "the held initialization must miss its deadline, got {result:?}"
    );
    running
        .recv_timeout(BUDGET)
        .expect("the initialization is in its poll");

    // The watch outlasts the deadline and its double, the host's two bounds on a lifecycle callback, so a join that
    // gives up at either one fails here.
    let watched = tokio::time::Instant::now();
    while watched.elapsed() < init_deadline * 3 {
        assert_eq!(
            state(),
            host_runtime::LifecycleState::Stopping,
            "the lock must stand while the initialization still runs"
        );
        assert!(
            !handler.events().contains(&Event::Shutdown),
            "the shutdown callback must not run beside the initialization"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    // Behind the initialization's end the callback returns at once, and the cleanup frees the lock.
    release.send(()).expect("the initialization still runs");
    let deadline = tokio::time::Instant::now() + BUDGET;
    while state() != host_runtime::LifecycleState::Stopped {
        assert!(
            tokio::time::Instant::now() < deadline,
            "the lock must release once the initialization and the callback have ended"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert!(
        handler.events().contains(&Event::Shutdown),
        "the shutdown callback runs behind the initialization's end"
    );
}

/// A setup failure after successful initialization invokes the handler shutdown callback.
/// After publication succeeds, later setup failures invoke the handler shutdown callback.
/// An initialized handler can hold stores or background work that only its shutdown callback stops.
/// Only the shutdown callback stops the initialized handler's stores and background work.
#[tokio::test]
async fn a_publication_failure_runs_the_shutdown_callback_before_lock_release() {
    let data_root = tempfile::tempdir().expect("temp root");
    let handler = TestHandler::new();
    // Initialize blocks until the instance lock exists, allowing the runtime directory to be removed before publication writes the connection file.
    handler.block_init();
    let config = host_runtime::HostConfig {
        data_dir: Some(data_root.path().to_path_buf()),
        ..Default::default()
    };
    let run_handler = handler.clone();
    let task = tokio::spawn(async move {
        host_runtime::run(run_handler, config, host_runtime::CancellationToken::new()).await
    });

    tokio::time::sleep(Duration::from_millis(150)).await;
    let host_dir = data_root.path().join("eidnara").join("run");
    // The runtime directory contains the starting lifecycle record, and removing it makes publication fail.
    std::fs::remove_dir_all(&host_dir).expect("remove runtime directory");
    handler.release_init();

    let result = task.await.expect("run task joins");

    assert!(
        matches!(result, Err(HostError::Io(ref error)) if error.kind() == std::io::ErrorKind::NotFound),
        "a removed runtime directory fails setup before publication, got {result:?}"
    );
    assert!(
        handler.events().contains(&Event::Initialized),
        "initialization completed before publication was attempted"
    );
    assert!(
        handler.events().contains(&Event::Shutdown),
        "the shutdown callback drains the handler on a post-initialize setup failure"
    );
}

/// An authenticated `host.shutdown` fully observes its correlated success response before Goodbye/EOF.
/// The host stops gracefully after sending the shutdown response.
/// runtime directory holds neither publication nor lifecycle record.
#[tokio::test]
async fn host_shutdown_commits_after_the_full_response_and_stops_gracefully() {
    let host = TestHost::start().await;
    let publication = host.publication_path();
    let record = host.runtime_dir().join(host_runtime::LIFECYCLE_RECORD_NAME);
    assert!(record.exists(), "a running host keeps a lifecycle record");

    let mut client = host.client().await;
    let corr = client
        .control(&serde_json::json!({"op": "host.shutdown"}))
        .await
        .expect("send shutdown");
    let (skipped, response) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("shutdown response");
    assert!(
        skipped
            .iter()
            .all(|frame| frame.ty == TY_PING || frame.ty == TY_GOODBYE),
        "no other terminal may precede the shutdown response: {skipped:?}"
    );
    assert_eq!(response.ty, TY_RESPONSE);
    assert_eq!(response.json()["op"], "host.shutdown");

    let trailing = client.drain_until_close(BUDGET).await;
    assert!(
        trailing.iter().any(|frame| frame.ty == TY_GOODBYE),
        "the drain still sends a connection Goodbye after the response: {trailing:?}"
    );

    let handler = host.handler.clone();
    host.shutdown().await.expect("graceful shutdown");
    assert!(handler.events().contains(&Event::Shutdown));
    assert!(!publication.exists(), "publication removed by its owner");
    assert!(!record.exists(), "lifecycle record removed under the lock");
}

/// Two racing `host.shutdown` connections receive one parseable response per correlation.
/// Each racing request receives one parseable response, and the host cancels once.
#[tokio::test]
async fn concurrent_shutdown_requests_each_settle_exactly_once() {
    // Hold the winning response between ring publication and its completion
    // hook so both requests reach the shutdown latch before it commits.
    let response_release = Arc::new((Mutex::new(false), Condvar::new()));
    let hook_release = Arc::clone(&response_release);
    let host = TestHost::start_with_publish_hook(Arc::new(move |ty, channel, _, _| {
        if ty as u8 == TY_RESPONSE && channel == 0 {
            let (released, changed) = &*hook_release;
            let mut released = released.lock().expect("response gate lock");
            while !*released {
                released = changed.wait(released).expect("response gate wait");
            }
        }
    }))
    .await;
    let mut first = host.client().await;
    let mut second = host.client().await;

    let shutdown_request = serde_json::json!({"op": "host.shutdown"});
    let first_corr = first
        .control(&shutdown_request)
        .await
        .expect("first shutdown");
    let second_corr = second
        .control(&shutdown_request)
        .await
        .expect("second shutdown");
    {
        let (released, changed) = &*response_release;
        *released.lock().expect("response gate lock") = true;
        changed.notify_all();
    }

    // Each request correlation must receive exactly one non-ping terminal.
    for (requester, client, corr) in [
        ("first", &mut first, first_corr),
        ("second", &mut second, second_corr),
    ] {
        let (skipped, response) = client
            .frames_until_corr(corr, BUDGET)
            .await
            .unwrap_or_else(|error| panic!("{requester} requester settles: {error}"));
        assert_eq!(response.ty, TY_RESPONSE);
        assert_eq!(response.json()["op"], "host.shutdown");
        let trailing = client.drain_until_close(BUDGET).await;
        let duplicates = skipped
            .iter()
            .chain(trailing.iter())
            .filter(|frame| frame.corr == corr && frame.ty != TY_PING)
            .count();
        assert_eq!(
            duplicates, 0,
            "duplicate settlement: {skipped:?} {trailing:?}"
        );
    }

    let handler = host.handler.clone();
    host.shutdown().await.expect("graceful shutdown");
    assert_eq!(
        handler
            .events()
            .iter()
            .filter(|event| **event == Event::Shutdown)
            .count(),
        1,
        "cancellation and handler shutdown fire once per incarnation"
    );
}

/// A requester that disconnects after sending `host.shutdown` cannot prevent a later authenticated requester from completing the stop.
/// An already-stopping host or a later authenticated requester completes the stop.
#[tokio::test]
async fn a_dying_requester_cannot_strand_the_stop() {
    let host = TestHost::start().await;
    let mut first = host.client().await;
    first
        .control(&serde_json::json!({"op": "host.shutdown"}))
        .await
        .expect("send shutdown");
    // An abrupt-close response write either commits the stop or reopens the latch.
    // reopen ownership.
    drop(first);
    tokio::time::sleep(Duration::from_millis(50)).await;

    if let Ok(mut second) = raw_client::RawClient::connect(&host.info).await
        && let Ok(corr) = second
            .control(&serde_json::json!({"op": "host.shutdown"}))
            .await
    {
        // A reopened latch lets a subsequent requester commit; a committed latch returns success.
        // A generation retired mid-drain may close without its response frame after a completed wire-initiated stop.
        let _ = second.frames_until_corr(corr, BUDGET).await;
    }

    // A failed second request is allowed only when the first committed request is already stopping the host.
    // The handler must observe shutdown before direct cancellation, proving that the wire request initiated the stop.
    let deadline = tokio::time::Instant::now() + BUDGET;
    while !host.handler.events().contains(&Event::Shutdown) {
        assert!(
            tokio::time::Instant::now() < deadline,
            "wire-initiated shutdown never happened: the dying requester's \
             attempt did not commit and no successor completed the stop"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }

    host.shutdown().await.expect("graceful shutdown");
}

#[tokio::test]
async fn pipelined_shutdown_requests_on_one_connection_both_settle() {
    let host = TestHost::start().await;
    let mut client = host.client().await;
    let body = br#"{"op":"host.shutdown"}"#;
    let first = client.next_corr();
    let second = client.next_corr();
    let mut wire = raw_client::header(
        body.len() as u32,
        TY_REQUEST,
        FLAGS_INTERACTIVE,
        0,
        0,
        first,
    );
    wire.extend_from_slice(body);
    wire.extend_from_slice(&raw_client::header(
        body.len() as u32,
        TY_REQUEST,
        FLAGS_INTERACTIVE,
        0,
        0,
        second,
    ));
    wire.extend_from_slice(body);
    client.send_raw(&wire).await.expect("pipeline shutdowns");

    // Responses may arrive in either order, and `frames_until_corr` returns consumed frames without buffering them.
    // A later lookup for a response already consumed by `frames_until_corr` waits for the full budget.
    let (consumed, first_response) = client
        .frames_until_corr(first, BUDGET)
        .await
        .expect("shutdown response");
    let second_response = match consumed
        .into_iter()
        .find(|frame| frame.corr == second && frame.ty != TY_PING)
    {
        Some(frame) => frame,
        None => {
            client
                .frames_until_corr(second, BUDGET)
                .await
                .expect("shutdown response")
                .1
        }
    };
    for response in [first_response, second_response] {
        assert_eq!(response.ty, TY_RESPONSE);
        assert_eq!(response.json()["op"], "host.shutdown");
    }
    host.shutdown().await.expect("graceful shutdown");
}

/// The bearer key authorizes shutdown regardless of role.
#[tokio::test]
async fn any_role_with_the_bearer_key_can_shut_down() {
    for role in ["client", "diagnostic-readonly"] {
        let host = TestHost::start().await;
        let mut client = raw_client::RawClient::connect_with_role(&host.info, role)
            .await
            .expect("authenticated connection");
        let corr = client
            .control(&serde_json::json!({"op": "host.shutdown"}))
            .await
            .expect("send shutdown");
        let (_skipped, response) = client
            .frames_until_corr(corr, BUDGET)
            .await
            .expect("shutdown response");
        assert_eq!(response.ty, TY_RESPONSE, "role {role} must be stop-capable");
        host.shutdown().await.expect("graceful shutdown");
    }
}

/// Without the bearer key, shutdown requests fail; malformed shutdown requests are rejected without stopping the host.
#[tokio::test]
async fn shutdown_requires_authentication_and_a_valid_shape() {
    let host = TestHost::start().await;

    let mut raw = raw_client::connect_unauthenticated(&host.info)
        .await
        .expect("setup socket connect");
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let frame = {
        let body = br#"{"op":"host.shutdown"}"#;
        let mut wire = raw_client::header(
            body.len() as u32,
            raw_client::TY_REQUEST,
            raw_client::FLAGS_INTERACTIVE,
            0,
            0,
            1,
        );
        wire.extend_from_slice(body);
        wire
    };
    let _ = raw.write_all(&frame).await;
    let mut byte = [0u8; 1];
    let read = tokio::time::timeout(BUDGET, raw.read(&mut byte))
        .await
        .expect("the failed handshake closes within its deadline");
    assert!(
        matches!(read, Ok(0))
            || matches!(read, Err(ref error) if error.kind() == std::io::ErrorKind::ConnectionReset),
        "no byte may reach an unauthenticated socket: {read:?}"
    );
    drop(raw);

    let mut client = host.client().await;
    let corr = client.next_corr();
    client
        .send_frame(
            TY_REQUEST,
            FLAGS_INTERACTIVE | 0b0000_0001,
            0,
            0,
            corr,
            br#"{"op":"host.shutdown"}"#,
        )
        .await
        .expect("send binary control");
    let (_skipped, rejection) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("rejection");
    assert_eq!(rejection.error_code(), "invalid_control_request");

    let catalog_corr = client
        .control(&serde_json::json!({"op": "catalog.list"}))
        .await
        .expect("catalog");
    let (_skipped, catalog) = client
        .frames_until_corr(catalog_corr, BUDGET)
        .await
        .expect("catalog response");
    assert_eq!(catalog.ty, TY_RESPONSE);

    host.shutdown_gracefully().await;
}

/// The native probe reports `running` until this incarnation exits, then `stopped`, without relying on its PID.
#[tokio::test]
async fn probe_observes_running_then_stopped_across_an_incarnation() {
    let host = TestHost::start().await;
    let data_root = host.data_root.path().to_path_buf();

    let observed =
        host_runtime::probe_lifecycle(Some(&data_root), &host_runtime::ProbeFreshness::default())
            .expect("probe while running");
    assert_eq!(observed.state, host_runtime::LifecycleState::Running);
    assert!(!observed.instance_lock_free);
    let summary = observed.publication.expect("publication summary");
    assert!(std::path::Path::new(&summary.setup_socket).is_absolute());

    let mut client = host.client().await;
    let corr = client
        .control(&serde_json::json!({"op": "host.shutdown"}))
        .await
        .expect("send shutdown");
    let (_skipped, response) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("shutdown response");
    assert_eq!(response.ty, TY_RESPONSE);
    host.shutdown().await.expect("graceful shutdown");

    let observed =
        host_runtime::probe_lifecycle(Some(&data_root), &host_runtime::ProbeFreshness::default())
            .expect("probe after stop");
    assert_eq!(observed.state, host_runtime::LifecycleState::Stopped);
    assert!(observed.instance_lock_free);
    assert!(
        observed.publication.is_none(),
        "no stale publication remains"
    );
}

// --- stable coordination fences (plan U1) ---

/// Replacing the whole managed `eidnara` subtree while a host serves leaves
/// its descriptor-owned evidence isolated, but the stable lifetime fence still
/// names the live incarnation: probes report `wedged`, never `stopped`, and a
/// successor cannot start until the first daemon fully tears down.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_replaced_eidnara_subtree_cannot_admit_an_overlapping_incarnation() {
    let data_root = tempfile::tempdir().expect("temp root");
    let host = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await
    .expect("host publishes");

    let eidnara = data_root.path().join("eidnara");
    std::fs::rename(&eidnara, data_root.path().join("eidnara-old"))
        .expect("replace the managed subtree");

    let root = data_root.path().to_path_buf();
    let observed = tokio::task::spawn_blocking({
        let root = root.clone();
        move || host_runtime::probe_lifecycle(Some(&root), &host_runtime::ProbeFreshness::default())
    })
    .await
    .expect("probe task")
    .expect("probe");
    assert_eq!(
        observed.state,
        host_runtime::LifecycleState::Wedged,
        "a displaced live incarnation must not read as stopped: {}",
        observed.reason
    );
    assert!(!observed.lifetime_lock_free);

    let blocked = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await;
    assert!(
        matches!(
            blocked,
            Err(HostError::Instance(
                host_runtime::InstanceError::AlreadyRunning
            ))
        ),
        "the lifetime fence must refuse a successor while the first host lives, \
         and must do so because the fence is held"
    );

    host.shutdown().await.expect("graceful shutdown");

    // After teardown releases the instance and lifetime fences, a successor can start in the same root.
    let successor = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await
    .expect("successor starts after the displaced host tears down");
    successor.shutdown_gracefully().await;
}

/// Successive incarnations contend on the same lifetime lock inode.
#[tokio::test]
async fn successive_incarnations_lock_the_same_coordination_inodes() {
    use std::os::unix::fs::MetadataExt;

    let data_root = tempfile::tempdir().expect("temp root");
    let coordination = data_root
        .path()
        .join(host_runtime::COORDINATION_DIR_NAME)
        .join(host_runtime::LIFETIME_LOCK_NAME);

    let first = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await
    .expect("first host publishes");
    let meta = std::fs::symlink_metadata(&coordination).expect("lifetime.lock exists");
    assert!(meta.file_type().is_file());
    let identity = (meta.dev(), meta.ino());
    first.shutdown_gracefully().await;

    let second = TestHost::try_start_with(TestHandler::new(), {
        let path = data_root.path().to_path_buf();
        move |config| config.data_dir = Some(path)
    })
    .await
    .expect("second host publishes");
    let meta = std::fs::symlink_metadata(&coordination).expect("lifetime.lock still exists");
    assert_eq!(
        (meta.dev(), meta.ino()),
        identity,
        "supported code must never replace the coordination lock inode"
    );
    second.shutdown_gracefully().await;
}
