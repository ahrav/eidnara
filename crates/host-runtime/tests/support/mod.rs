//! This crate provides a scriptable linked handler and a real-loopback host launcher for `host-runtime` conformance tests.

#![allow(dead_code)]

pub mod echo_host;
pub mod local_embeddings;
pub mod model_execution;
pub mod process_resources;
pub mod raw_client;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use host_runtime::{
    BindOutcome, CancellationToken, CompositeComponent, HealthReport, HealthStatus, HostConfig,
    HostError, HostHandler, HostLimits, InitError, ManifestSnapshot, PrimaryComponent, RequestCtx,
    RequestOutcome, ResourceDeclaration, RouteHandle, RouteIdentity, RouteTarget,
    SecondaryComponent, ShutdownError,
};

use raw_client::Discovered;

pub const LINKED_MODULE_ID: &str = "context";
pub const MODULE_VERSION: &str = "0.1.0-test";

/// Canary values: if any of these reach a diagnostic sink, redaction failed.
pub const CANARY_SESSION: &str = "CANARY-SESSION-9d3f";
pub const CANARY_BODY: &[u8] = b"CANARY-BODY-51ab";

fn output_error() -> RequestOutcome {
    RequestOutcome::error("internal_error", "test handler could not reserve output")
}

async fn response_from_slice(ctx: &RequestCtx, bytes: &[u8], binary: bool) -> RequestOutcome {
    let Ok(mut body) = ctx.reserve_output(bytes.len()).await else {
        return output_error();
    };
    body.extend_from_slice(bytes)
        .expect("reservation matches response length");
    RequestOutcome::Response { body, binary }
}

async fn zero_response(ctx: &RequestCtx, len: usize) -> RequestOutcome {
    let Ok(mut body) = ctx.reserve_output(len).await else {
        return output_error();
    };
    body.resize(len, 0)
        .expect("reservation matches response length");
    RequestOutcome::Response {
        body,
        binary: false,
    }
}

async fn json_output(
    ctx: &RequestCtx,
    value: &serde_json::Value,
) -> Result<host_runtime::OutputBuffer, host_runtime::StreamClosed> {
    let mut body = ctx.reserve_output(256).await?;
    serde_json::to_writer(&mut body, value).map_err(|_| host_runtime::StreamClosed)?;
    Ok(body)
}

async fn json_response(ctx: &RequestCtx, value: serde_json::Value) -> RequestOutcome {
    match json_output(ctx, &value).await {
        Ok(body) => RequestOutcome::Response {
            body,
            binary: false,
        },
        Err(_) => output_error(),
    }
}

/// `Event` records handler observations in occurrence order.
#[derive(Debug, Clone, PartialEq)]
pub enum Event {
    Initialized,
    Bind(RouteHandle, String),
    Request(RouteHandle),
    RouteGone(RouteHandle),
    Health,
    Shutdown,
    HandlerDropped,
}

#[derive(Debug, Clone)]
pub enum BindPolicy {
    AcceptAll,
    /// `RejectSession` rejects binds whose session equals `session`.
    RejectSession {
        session: String,
        code: String,
        message: String,
    },
    /// `BlockUntilReleased` blocks binds until released so close can race an in-flight bind.
    BlockUntilReleased,
    Panic,
    Hang,
    /// `BlockThread` sleeps the worker thread inside one poll, so no timer can interrupt the callback until it returns.
    BlockThread(Duration),
}

/// Marks its handler future ended when the future completes or is dropped.
struct HandlerEnd(Arc<AtomicBool>);

impl Drop for HandlerEnd {
    fn drop(&mut self) {
        self.0.store(true, Ordering::SeqCst);
    }
}

struct Inner {
    events: Mutex<Vec<Event>>,
    identities: Mutex<Vec<(RouteHandle, RouteIdentity)>>,
    dispatches: AtomicUsize,
    output_asks: AtomicUsize,
    output_reservations: AtomicUsize,
    output_fills: AtomicUsize,
    bind_policy: Mutex<BindPolicy>,
    bind_gate: tokio::sync::Semaphore,
    binds_in_flight: AtomicUsize,
    route_gone_overlapped_bind: AtomicBool,
    completion_gate: tokio::sync::Semaphore,
    health: Mutex<HealthReport>,
    init_result: Mutex<Result<(), String>>,
    block_init: Mutex<bool>,
    init_gate: tokio::sync::Semaphore,
    init_hold: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    hang_route_gone: Mutex<bool>,
    block_route_gone: Mutex<bool>,
    route_gone_gate: tokio::sync::Semaphore,
    panic_route_gone: Mutex<bool>,
    block_shutdown: Mutex<bool>,
    shutdown_gate: tokio::sync::Semaphore,
    shutdown_hold: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    block_runtime_drop: AtomicBool,
    runtime_drop_started: AtomicBool,
    runtime_drop_gate: (Mutex<bool>, Condvar),
    /// The closures of the `blocking_hold` family wait on this gate from their blocking thread.
    blocking_gate: Arc<(Mutex<bool>, Condvar)>,
    blocking_started: Arc<AtomicUsize>,
    /// Incremented when the `blocking_hold` closure's captured charge is dropped.
    blocking_charge_released: Arc<AtomicUsize>,
    blocking_started_at_route_gone: AtomicUsize,
    blocking_refused: Arc<AtomicUsize>,
    /// Counts `direct_fill` serializers that ran after their handler future had ended.
    direct_outlived_handler: Arc<AtomicUsize>,
}

/// Releases a captured resident charge and counts the release, whichever side drops it.
struct CountedCharge {
    _charge: host_runtime::wire::ByteCharge,
    released: Arc<AtomicUsize>,
}

impl Drop for CountedCharge {
    fn drop(&mut self) {
        self.released.fetch_add(1, Ordering::SeqCst);
    }
}

/// `TestHandler` chooses per-request behavior from the request body so the raw client can drive it over the wire.
pub struct TestHandler {
    inner: Arc<Inner>,
    record_runtime_drop: bool,
}

impl Clone for TestHandler {
    fn clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            record_runtime_drop: false,
        }
    }
}

impl TestHandler {
    pub fn new() -> Self {
        Self {
            inner: Arc::new(Inner {
                events: Mutex::new(Vec::new()),
                identities: Mutex::new(Vec::new()),
                dispatches: AtomicUsize::new(0),
                output_asks: AtomicUsize::new(0),
                output_reservations: AtomicUsize::new(0),
                output_fills: AtomicUsize::new(0),
                bind_policy: Mutex::new(BindPolicy::AcceptAll),
                bind_gate: tokio::sync::Semaphore::new(0),
                binds_in_flight: AtomicUsize::new(0),
                route_gone_overlapped_bind: AtomicBool::new(false),
                completion_gate: tokio::sync::Semaphore::new(0),
                health: Mutex::new(HealthReport::ok()),
                init_result: Mutex::new(Ok(())),
                block_init: Mutex::new(false),
                init_gate: tokio::sync::Semaphore::new(0),
                init_hold: Mutex::new(None),
                hang_route_gone: Mutex::new(false),
                block_route_gone: Mutex::new(false),
                route_gone_gate: tokio::sync::Semaphore::new(0),
                panic_route_gone: Mutex::new(false),
                block_shutdown: Mutex::new(false),
                shutdown_gate: tokio::sync::Semaphore::new(0),
                shutdown_hold: Mutex::new(None),
                block_runtime_drop: AtomicBool::new(false),
                runtime_drop_started: AtomicBool::new(false),
                runtime_drop_gate: (Mutex::new(false), Condvar::new()),
                blocking_gate: Arc::new((Mutex::new(false), Condvar::new())),
                blocking_started: Arc::new(AtomicUsize::new(0)),
                blocking_charge_released: Arc::new(AtomicUsize::new(0)),
                blocking_started_at_route_gone: AtomicUsize::new(0),
                blocking_refused: Arc::new(AtomicUsize::new(0)),
                direct_outlived_handler: Arc::new(AtomicUsize::new(0)),
            }),
            record_runtime_drop: false,
        }
    }

    /// How many closures of the `blocking_hold` family have started on their thread.
    pub fn blocking_started(&self) -> usize {
        self.inner.blocking_started.load(Ordering::SeqCst)
    }

    /// How many times a `blocking_hold` closure's charge was released.
    pub fn blocking_charges_released(&self) -> usize {
        self.inner.blocking_charge_released.load(Ordering::SeqCst)
    }

    pub fn blocking_started_at_route_gone(&self) -> usize {
        self.inner
            .blocking_started_at_route_gone
            .load(Ordering::SeqCst)
    }

    pub fn blocking_refused(&self) -> usize {
        self.inner.blocking_refused.load(Ordering::SeqCst)
    }

    /// Lets every held closure of the `blocking_hold` family finish.
    pub fn release_blocking(&self) {
        let (lock, ready) = &*self.inner.blocking_gate;
        *lock.lock().expect("blocking gate lock") = true;
        ready.notify_all();
    }

    fn runtime_clone(&self) -> Self {
        Self {
            inner: Arc::clone(&self.inner),
            record_runtime_drop: true,
        }
    }

    pub fn events(&self) -> Vec<Event> {
        self.inner.events.lock().expect("events lock").clone()
    }

    pub fn dispatch_count(&self) -> usize {
        self.inner.dispatches.load(Ordering::SeqCst)
    }

    /// How many `direct_fill` serializers ran after the handler that produced them had ended.
    pub fn direct_outlived_handler_count(&self) -> usize {
        self.inner.direct_outlived_handler.load(Ordering::SeqCst)
    }

    /// How many `reserve_then_await_completion` handlers have asked for their reservation.
    pub fn output_ask_count(&self) -> usize {
        self.inner.output_asks.load(Ordering::SeqCst)
    }

    pub fn output_reservation_count(&self) -> usize {
        self.inner.output_reservations.load(Ordering::SeqCst)
    }

    /// How many `reserve_then_await_completion` handlers have filled their answer.
    pub fn output_fill_count(&self) -> usize {
        self.inner.output_fills.load(Ordering::SeqCst)
    }

    pub fn binds(&self) -> Vec<RouteHandle> {
        self.events()
            .into_iter()
            .filter_map(|event| match event {
                Event::Bind(handle, _) => Some(handle),
                _ => None,
            })
            .collect()
    }

    pub fn identities(&self) -> Vec<(RouteHandle, RouteIdentity)> {
        self.inner
            .identities
            .lock()
            .expect("identities lock")
            .clone()
    }

    pub fn route_gones(&self) -> Vec<RouteHandle> {
        self.events()
            .into_iter()
            .filter_map(|event| match event {
                Event::RouteGone(handle) => Some(handle),
                _ => None,
            })
            .collect()
    }

    pub fn handler_dropped(&self) -> bool {
        self.events().contains(&Event::HandlerDropped)
    }

    pub fn block_handler_drop(&self) {
        self.inner.block_runtime_drop.store(true, Ordering::SeqCst);
    }

    pub fn handler_drop_started(&self) -> bool {
        self.inner.runtime_drop_started.load(Ordering::SeqCst)
    }

    pub fn release_handler_drop(&self) {
        let (lock, ready) = &self.inner.runtime_drop_gate;
        *lock.lock().expect("drop gate lock") = true;
        ready.notify_all();
    }

    pub fn set_bind_policy(&self, policy: BindPolicy) {
        *self.inner.bind_policy.lock().expect("policy lock") = policy;
    }

    pub fn release_bind(&self) {
        self.inner.bind_gate.add_permits(1);
    }

    pub fn release_completion(&self) {
        self.inner.completion_gate.add_permits(1);
    }

    pub fn set_health(&self, status: HealthStatus, detail: Option<&str>) {
        *self.inner.health.lock().expect("health lock") = HealthReport {
            status,
            detail: detail.map(str::to_owned),
            metrics: None,
        };
    }

    pub fn fail_init(&self, message: &str) {
        *self.inner.init_result.lock().expect("init lock") = Err(message.to_owned());
    }

    pub fn block_init(&self) {
        *self.inner.block_init.lock().expect("init block lock") = true;
    }

    pub fn release_init(&self) {
        self.inner.init_gate.add_permits(1);
    }

    /// `initialize` runs `hold` synchronously on the thread polling the initialization future.
    pub fn hold_init(&self, hold: impl FnOnce() + Send + 'static) {
        *self.inner.init_hold.lock().expect("init hold lock") = Some(Box::new(hold));
    }

    pub fn hang_route_gone(&self) {
        *self.inner.hang_route_gone.lock().expect("hang lock") = true;
    }

    /// Reports whether any `route_gone` started while a `bind` was still executing.
    pub fn route_gone_overlapped_bind(&self) -> bool {
        self.inner.route_gone_overlapped_bind.load(Ordering::SeqCst)
    }

    pub fn block_route_gone(&self) {
        *self.inner.block_route_gone.lock().expect("block lock") = true;
    }

    pub fn release_route_gone(&self) {
        self.inner.route_gone_gate.add_permits(1);
    }

    pub fn panic_route_gone(&self) {
        *self.inner.panic_route_gone.lock().expect("panic lock") = true;
    }

    pub fn block_shutdown(&self) {
        *self
            .inner
            .block_shutdown
            .lock()
            .expect("shutdown block lock") = true;
    }

    pub fn release_shutdown(&self) {
        self.inner.shutdown_gate.add_permits(1);
    }

    /// `shutdown` runs `hold` synchronously on the thread polling the shutdown future.
    pub fn hold_shutdown(&self, hold: impl FnOnce() + Send + 'static) {
        *self.inner.shutdown_hold.lock().expect("shutdown hold lock") = Some(Box::new(hold));
    }

    fn push(&self, event: Event) {
        self.inner.events.lock().expect("events lock").push(event);
    }
}

impl Default for TestHandler {
    fn default() -> Self {
        Self::new()
    }
}

impl Drop for TestHandler {
    fn drop(&mut self) {
        if self.record_runtime_drop {
            self.inner
                .runtime_drop_started
                .store(true, Ordering::SeqCst);
            if self.inner.block_runtime_drop.load(Ordering::SeqCst) {
                let (lock, ready) = &self.inner.runtime_drop_gate;
                let mut released = lock.lock().expect("drop gate lock");
                while !*released {
                    released = ready.wait(released).expect("drop gate wait");
                }
            }
            self.push(Event::HandlerDropped);
        }
    }
}

impl HostHandler for TestHandler {
    fn manifests(&self) -> Vec<ManifestSnapshot> {
        vec![ManifestSnapshot {
            module_id: LINKED_MODULE_ID.to_owned(),
            module_version: MODULE_VERSION.to_owned(),
            provides: vec![serde_json::json!({
                "role": "tool_provider",
                "tools": [{
                    "name": "eidnara_reduce",
                    "execution_mode": "pure",
                    "schema": {"type": "object"}
                }],
                "identity_scope": ["session", "project"],
                "concurrency": "module_managed",
                "emits_push": false,
                "sub_supervises": false,
                "forward_compatible_extra": {"nested": true}
            })],
            control_ops: vec!["health.check".to_owned()],
        }]
    }

    async fn initialize(&self, _init: host_runtime::HostInit) -> Result<(), InitError> {
        let hold = self.inner.init_hold.lock().expect("init hold lock").take();
        if let Some(hold) = hold {
            hold();
        }
        if *self.inner.block_init.lock().expect("init block lock") {
            let _permit = self
                .inner
                .init_gate
                .acquire()
                .await
                .expect("init gate remains open");
        }
        let outcome = self.inner.init_result.lock().expect("init lock").clone();
        match outcome {
            Ok(()) => {
                self.push(Event::Initialized);
                Ok(())
            }
            Err(message) => Err(InitError(message)),
        }
    }

    async fn bind(
        &self,
        route: RouteHandle,
        _target: RouteTarget,
        identity: RouteIdentity,
    ) -> BindOutcome {
        self.inner
            .identities
            .lock()
            .expect("identities lock")
            .push((route, identity.clone()));
        self.push(Event::Bind(route, identity.session.clone()));
        let policy = self.inner.bind_policy.lock().expect("policy lock").clone();
        match policy {
            BindPolicy::AcceptAll => BindOutcome::Accept,
            BindPolicy::RejectSession {
                session,
                code,
                message,
            } => {
                if identity.session == session {
                    BindOutcome::Reject { code, message }
                } else {
                    BindOutcome::Accept
                }
            }
            BindPolicy::BlockUntilReleased => {
                let _permit = self
                    .inner
                    .bind_gate
                    .acquire()
                    .await
                    .expect("bind gate is never closed");
                BindOutcome::Accept
            }
            BindPolicy::Panic => panic!("bind panic"),
            BindPolicy::Hang => {
                std::future::pending::<()>().await;
                unreachable!("pending bind never resolves")
            }
            BindPolicy::BlockThread(duration) => {
                self.inner.binds_in_flight.fetch_add(1, Ordering::SeqCst);
                std::thread::sleep(duration);
                self.inner.binds_in_flight.fetch_sub(1, Ordering::SeqCst);
                BindOutcome::Accept
            }
        }
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        self.inner.dispatches.fetch_add(1, Ordering::SeqCst);
        self.push(Event::Request(ctx.route));

        let request: serde_json::Value =
            serde_json::from_slice(&ctx.body).unwrap_or(serde_json::Value::Null);
        let mode = request["mode"].as_str().unwrap_or("echo");

        match mode {
            "echo" => response_from_slice(&ctx, &ctx.body, ctx.binary).await,
            "len" => {
                json_response(&ctx, serde_json::json!({"received_bytes": ctx.body.len()})).await
            }
            "response_bytes" => {
                zero_response(&ctx, request["bytes"].as_u64().unwrap_or(1) as usize).await
            }
            "direct_fill" => {
                let len = request["bytes"].as_u64().unwrap_or(1) as usize;
                let value = request["value"].as_u64().unwrap_or(0xa5) as u8;
                // `fault` makes the serializer write one byte short or long, fail, or panic halfway.
                let fault = request["fault"].as_str().unwrap_or("none").to_owned();
                let ended = Arc::new(AtomicBool::new(false));
                let _handler_end = HandlerEnd(Arc::clone(&ended));
                let outlived = Arc::clone(&self.inner.direct_outlived_handler);
                match ctx
                    .output_from_writer(len, move |writer| {
                        if ended.load(Ordering::SeqCst) {
                            outlived.fetch_add(1, Ordering::SeqCst);
                        }
                        let written = match fault.as_str() {
                            "underfill" => len - 1,
                            "overflow" => len + 1,
                            "error" | "panic" => len / 2,
                            _ => len,
                        };
                        let chunk = [value; 1024];
                        for _ in 0..written / chunk.len() {
                            writer.write_all(&chunk)?;
                        }
                        writer.write_all(&chunk[..written % chunk.len()])?;
                        match fault.as_str() {
                            "error" => Err(std::io::Error::other("injected serializer failure")),
                            "panic" => panic!("injected serializer panic"),
                            _ => Ok(()),
                        }
                    })
                    .await
                {
                    Ok(body) => RequestOutcome::Response { body, binary: true },
                    Err(_) => output_error(),
                }
            }
            "reserve_then_await_completion" => {
                let len = request["bytes"].as_u64().unwrap_or(1) as usize;
                self.inner.output_asks.fetch_add(1, Ordering::SeqCst);
                let Ok(mut body) = ctx.reserve_output(len).await else {
                    return output_error();
                };
                self.inner
                    .output_reservations
                    .fetch_add(1, Ordering::SeqCst);
                self.inner
                    .completion_gate
                    .acquire()
                    .await
                    .expect("completion gate remains open")
                    .forget();
                body.resize(len, 0)
                    .expect("reservation matches response length");
                self.inner.output_fills.fetch_add(1, Ordering::SeqCst);
                RequestOutcome::Response {
                    body,
                    binary: false,
                }
            }
            "oversize_response" => {
                let _ = ctx.reserve_output(64 * 1024 * 1024 + 1).await;
                output_error()
            }
            "oversize_stream" => {
                let _ = ctx.reserve_output(64 * 1024 * 1024 + 1).await;
                output_error()
            }
            "error" => RequestOutcome::error(
                request["code"].as_str().unwrap_or("app_error"),
                request["message"].as_str().unwrap_or("failed"),
            ),
            "stream" => {
                let items = request["items"].as_u64().unwrap_or(3);
                for index in 0..items {
                    let Ok(item) = json_output(&ctx, &serde_json::json!({"item": index})).await
                    else {
                        return RequestOutcome::Streamed;
                    };
                    if ctx.stream(item, false).await.is_err() {
                        return RequestOutcome::Streamed;
                    }
                }
                RequestOutcome::Streamed
            }
            "stream_then_hang" => {
                let items = request["items"].as_u64().unwrap_or(1);
                for index in 0..items {
                    if let Ok(item) = json_output(&ctx, &serde_json::json!({"item": index})).await {
                        let _ = ctx.stream(item, false).await;
                    }
                }
                std::future::pending::<()>().await;
                unreachable!("pending never resolves")
            }
            "await_cancel" => {
                ctx.cancelled().await;
                response_from_slice(&ctx, b"observed-cancel", false).await
            }
            "await_completion" => {
                // `forget` consumes each completion permit until `release_completion` releases it, preventing later iterations from completing without racing the release.
                self.inner
                    .completion_gate
                    .acquire()
                    .await
                    .expect("completion gate remains open")
                    .forget();
                response_from_slice(&ctx, b"completed", false).await
            }
            "hang" => {
                std::future::pending::<()>().await;
                unreachable!("pending never resolves")
            }
            "slow" => {
                let ms = request["ms"].as_u64().unwrap_or(50);
                tokio::time::sleep(Duration::from_millis(ms)).await;
                response_from_slice(&ctx, b"slow-done", false).await
            }
            "panic" => panic!("{}", String::from_utf8_lossy(CANARY_BODY)),
            // `blocking_hold` awaits held work; `blocking_detached` starts it and answers at
            // once, so only route close can join it; `blocking_panic` panics on the thread.
            // `blocking_orphan` returns its response immediately and spawns a task that
            // repeatedly calls `ctx.run_blocking` until the route refuses the offer.
            "blocking_orphan" => {
                let response = response_from_slice(&ctx, b"orphaned", false).await;
                let started = Arc::clone(&self.inner.blocking_started);
                let refused = Arc::clone(&self.inner.blocking_refused);
                tokio::spawn(async move {
                    loop {
                        let started = Arc::clone(&started);
                        match ctx
                            .run_blocking(move || {
                                started.fetch_add(1, Ordering::SeqCst);
                            })
                            .await
                        {
                            Ok(()) => {}
                            Err(host_runtime::BlockingWorkFailed::RouteClosing) => {
                                refused.fetch_add(1, Ordering::SeqCst);
                                return;
                            }
                            Err(_) => return,
                        }
                    }
                });
                response
            }
            "blocking_hold"
            | "blocking_hold_egress"
            | "blocking_detached"
            | "blocking_panic"
            | "blocking_cooperative" => {
                // `blocking_hold_egress` also carries a reservation of every ordinary egress byte
                // (`EGRESS_RESERVED_BYTES` with the header) into its closure, where a cancellation
                // does not end it as it ends a handler's wait.
                let reserved = if mode == "blocking_hold_egress" {
                    let Ok(reserved) = ctx.reserve_output(64 * 1024 * 1024).await else {
                        return output_error();
                    };
                    Some(reserved)
                } else {
                    None
                };
                let Some(charge) = ctx.try_reserve_resident(1024) else {
                    return RequestOutcome::error(
                        "scratch_exhausted",
                        "the test handler could not reserve its held charge",
                    );
                };
                let charge = CountedCharge {
                    _charge: charge,
                    released: Arc::clone(&self.inner.blocking_charge_released),
                };
                if mode == "blocking_panic" {
                    let outcome = ctx
                        .run_blocking(move || -> Vec<u8> {
                            let _charge = charge;
                            panic!("{}", String::from_utf8_lossy(CANARY_BODY))
                        })
                        .await;
                    return match outcome {
                        Ok(body) => response_from_slice(&ctx, &body, false).await,
                        Err(_) => RequestOutcome::error("internal_error", "blocking work failed"),
                    };
                }
                let gate = Arc::clone(&self.inner.blocking_gate);
                let started = Arc::clone(&self.inner.blocking_started);
                let cooperative = mode == "blocking_cooperative";
                let signal = ctx.cancel_signal();
                let held = ctx.run_blocking(move || {
                    started.fetch_add(1, Ordering::SeqCst);
                    let (lock, ready) = &*gate;
                    let mut released = lock.lock().expect("blocking gate lock");
                    while !*released && !(cooperative && signal.is_cancelled()) {
                        released = ready
                            .wait_timeout(released, Duration::from_millis(10))
                            .expect("blocking gate lock")
                            .0;
                    }
                    drop(charge);
                    drop(reserved);
                    b"held-done".to_vec()
                });
                if mode == "blocking_detached" || cooperative {
                    drop(held);
                    return response_from_slice(&ctx, b"detached", false).await;
                }
                match held.await {
                    Ok(body) => response_from_slice(&ctx, &body, false).await,
                    Err(_) => RequestOutcome::error("internal_error", "blocking work failed"),
                }
            }
            other => {
                RequestOutcome::error("unknown_mode", format!("unsupported test mode {other}"))
            }
        }
    }

    async fn route_gone(&self, route: RouteHandle) {
        if self.inner.binds_in_flight.load(Ordering::SeqCst) > 0 {
            self.inner
                .route_gone_overlapped_bind
                .store(true, Ordering::SeqCst);
        }
        if *self.inner.panic_route_gone.lock().expect("panic lock") {
            panic!("route_gone panic for {route:?}");
        }
        if *self.inner.hang_route_gone.lock().expect("hang lock") {
            std::future::pending::<()>().await;
        }
        if *self.inner.block_route_gone.lock().expect("block lock") {
            let _permit = self
                .inner
                .route_gone_gate
                .acquire()
                .await
                .expect("route-gone gate remains open");
        }
        self.inner.blocking_started_at_route_gone.store(
            self.inner.blocking_started.load(Ordering::SeqCst),
            Ordering::SeqCst,
        );
        self.push(Event::RouteGone(route));
    }

    async fn health(&self) -> HealthReport {
        self.push(Event::Health);
        self.inner.health.lock().expect("health lock").clone()
    }

    async fn shutdown(&self) {
        let hold = self
            .inner
            .shutdown_hold
            .lock()
            .expect("shutdown hold lock")
            .take();
        if let Some(hold) = hold {
            hold();
        }
        if *self
            .inner
            .block_shutdown
            .lock()
            .expect("shutdown block lock")
        {
            let _permit = self
                .inner
                .shutdown_gate
                .acquire()
                .await
                .expect("shutdown gate remains open");
        }
        self.push(Event::Shutdown);
    }
}

/// An empty data root by its real path: the temporary directory can lie behind a link, which the host follows.
pub fn temp_data_root() -> tempfile::TempDir {
    let real = std::fs::canonicalize(std::env::temp_dir()).expect("the temporary directory");
    tempfile::tempdir_in(real).expect("temp data root")
}

pub struct TestHost {
    pub handler: TestHandler,
    pub info: Discovered,
    pub data_root: tempfile::TempDir,
    publication: PathBuf,
    shutdown: CancellationToken,
    join: Option<tokio::task::JoinHandle<Result<(), HostError>>>,
}

impl TestHost {
    /// `start` waits for publication before returning.
    pub async fn start() -> Self {
        Self::start_with(|_config| {}).await
    }

    /// `start` waits for publication before returning.
    pub async fn start_with(tweak: impl FnOnce(&mut HostConfig)) -> Self {
        Self::try_start_with(TestHandler::new(), tweak)
            .await
            .expect("host must publish")
    }

    pub async fn start_with_publish_hook(hook: host_runtime::ring_transport::PublishHook) -> Self {
        Self::try_start_with_publish_hook(TestHandler::new(), |_config| {}, Some(hook))
            .await
            .expect("host must publish")
    }

    /// Starts `handler`, returning the harness once the publication appears.
    pub async fn try_start_with(
        handler: TestHandler,
        tweak: impl FnOnce(&mut HostConfig),
    ) -> Result<Self, HostError> {
        Self::try_start_with_publish_hook(handler, tweak, None).await
    }

    pub async fn try_start_with_publish_hook(
        handler: TestHandler,
        tweak: impl FnOnce(&mut HostConfig),
        publish_hook: Option<host_runtime::ring_transport::PublishHook>,
    ) -> Result<Self, HostError> {
        let data_root = temp_data_root();
        let mut config = HostConfig {
            data_dir: Some(data_root.path().to_path_buf()),
            daemon_ver: "eidnara-host/test".to_owned(),
            limits: HostLimits {
                // The limit must accommodate one 64 MiB frame.
                max_resident_bytes: host_runtime::config::MIN_RESIDENT_BYTES * 2,
                // The tests count the capacity of `max_connections` exactly.
                own_connections: 0,
                ..Default::default()
            },
            ..Default::default()
        };
        config.timing.auth_deadline = Duration::from_secs(2);
        config.timing.frame_deadline = Duration::from_secs(5);
        config.timing.shutdown_deadline = Duration::from_secs(5);
        config.timing.route_close_budget = Duration::from_secs(2);
        config.timing.lifecycle_callback_deadline = Duration::from_secs(2);
        tweak(&mut config);

        // A data-root tweak requires the publication path from the effective configuration.
        let publication = connection_file(
            config
                .data_dir
                .as_deref()
                .expect("the harness always configures a data root"),
        );

        // A predecessor may already have published at this path, so a
        // pre-existing snapshot must not be mistaken for this host's own.
        let existing = std::fs::read(&publication).ok();
        let shutdown = CancellationToken::new();
        let run_handler = handler.runtime_clone();
        let run_shutdown = shutdown.clone();
        let join = tokio::spawn(async move {
            host_runtime::run_with_publish_hook(run_handler, config, run_shutdown, publish_hook)
                .await
        });

        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        loop {
            // If `join` has finished, return its error before accepting a stale publication.
            // publication.
            if join.is_finished() {
                return Err(join
                    .await
                    .expect("run task joins")
                    .expect_err("run returned success without publishing"));
            }
            match std::fs::read(&publication) {
                Ok(bytes) if Some(&bytes) != existing.as_ref() => break,
                _ => {}
            }
            if tokio::time::Instant::now() >= deadline {
                shutdown.cancel();
                panic!("host did not publish within its startup budget");
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        let info = raw_client::discover(&publication).expect("publication must validate");
        Ok(Self {
            handler,
            info,
            data_root,
            publication,
            shutdown,
            join: Some(join),
        })
    }

    pub fn publication_path(&self) -> PathBuf {
        self.publication.clone()
    }

    pub fn runtime_dir(&self) -> PathBuf {
        self.publication
            .parent()
            .expect("a publication always sits in a runtime directory")
            .to_path_buf()
    }

    pub async fn client(&self) -> raw_client::RawClient {
        raw_client::RawClient::connect(&self.info)
            .await
            .expect("negotiated connection")
    }

    pub async fn shutdown(self) -> Result<(), HostError> {
        self.shutdown.cancel();
        self.ended().await
    }

    /// Joins a host that something else has stopped, such as a client's `host.shutdown`, and signals nothing itself.
    pub async fn ended(mut self) -> Result<(), HostError> {
        let join = self.join.take().expect("host runs once");
        tokio::time::timeout(Duration::from_secs(20), join)
            .await
            .expect("host must finish within its shutdown budget")
            .expect("run task joins")
    }

    pub async fn shutdown_gracefully(self) {
        let handler = self.handler.clone();
        self.shutdown().await.expect("graceful shutdown");
        assert!(
            handler.handler_dropped(),
            "the runtime must drop the handler before returning"
        );
    }
}

impl Drop for TestHost {
    fn drop(&mut self) {
        // A test that panics mid-way must not leave a host holding the lock.
        self.shutdown.cancel();
    }
}

pub fn connection_file(data_root: &Path) -> PathBuf {
    data_root
        .join("eidnara")
        .join("run")
        .join(host_runtime::CONNECTION_FILE_NAME)
}

pub fn echo_body(payload: &str) -> Vec<u8> {
    serde_json::to_vec(&serde_json::json!({"mode": "echo", "payload": payload}))
        .expect("body serializes")
}

pub fn mode_body(value: serde_json::Value) -> Vec<u8> {
    serde_json::to_vec(&value).expect("body serializes")
}

/// `TestComponent` serves as a scriptable child for three-component hosts. Request body `hang` parks the task while retaining pending and task permits for capacity-isolation tests; other bodies return `{"served_by": id}`.
/// `TestComponent` chooses behavior from the request body: `hang` parks the handler task forever while retaining pending and task permits for capacity-isolation tests; other bodies return `{"served_by": id}`.
#[derive(Clone)]
pub struct StubComponent {
    id: &'static str,
    role: &'static str,
    resources: ResourceDeclaration,
    dispatches: Arc<AtomicUsize>,
    projects: StubProjects,
    page: StubPage,
    pages_asked: Arc<Mutex<Vec<host_runtime::ProjectPage>>>,
    project_reads: Arc<AtomicUsize>,
    project_deadline: Arc<Mutex<Option<std::time::Instant>>>,
    binds: Arc<AtomicUsize>,
}

/// What a [`StubComponent`] does with `host.project.export_page`.
#[derive(Clone, Default)]
pub enum StubPage {
    #[default]
    Unavailable,
    Answer(Vec<u8>),
    Panic,
    /// Waits for the host's cancellation, tells of it and then has no page.
    UntilCancelled(Arc<tokio::sync::Notify>),
}

/// What a [`StubComponent`] does with `host.projects`.
#[derive(Clone, Default)]
pub enum StubProjects {
    #[default]
    Unavailable,
    List(host_runtime::ProjectList),
    Hang,
    Panic,
    /// Panics ahead of the future, where the handler makes it itself.
    PanicAtOnce,
    /// Never answers, and panics where the host drops it.
    HangAndPanicInDrop,
}

impl StubProjects {
    pub async fn answer(&self) -> Option<host_runtime::ProjectList> {
        match self {
            Self::Unavailable => None,
            Self::List(list) => Some(list.clone()),
            Self::Hang => std::future::pending().await,
            Self::Panic | Self::PanicAtOnce => panic!("the stub's list panics"),
            Self::HangAndPanicInDrop => {
                struct PanicInDrop;
                impl Drop for PanicInDrop {
                    fn drop(&mut self) {
                        panic!("the stub's list panics in its drop");
                    }
                }
                let _panics = PanicInDrop;
                std::future::pending().await
            }
        }
    }
}

impl StubComponent {
    pub fn new(id: &'static str, role: &'static str) -> Self {
        Self {
            id,
            role,
            resources: ResourceDeclaration::default(),
            dispatches: Arc::new(AtomicUsize::new(0)),
            projects: StubProjects::default(),
            page: StubPage::default(),
            pages_asked: Arc::default(),
            project_reads: Arc::new(AtomicUsize::new(0)),
            project_deadline: Arc::default(),
            binds: Arc::new(AtomicUsize::new(0)),
        }
    }

    pub fn bind_count(&self) -> usize {
        self.binds.load(Ordering::SeqCst)
    }

    /// The deadline that the newest `host.projects` was asked with.
    pub fn project_deadline(&self) -> Option<std::time::Instant> {
        *self.project_deadline.lock().expect("deadline lock")
    }

    pub fn with_projects(mut self, projects: StubProjects) -> Self {
        self.projects = projects;
        self
    }

    pub fn with_page(mut self, page: StubPage) -> Self {
        self.page = page;
        self
    }

    /// Each page that the component was asked for.
    pub fn pages_asked(&self) -> Vec<host_runtime::ProjectPage> {
        self.pages_asked.lock().expect("pages lock").clone()
    }

    pub fn project_read_count(&self) -> usize {
        self.project_reads.load(Ordering::SeqCst)
    }

    pub fn with_resources(mut self, resources: ResourceDeclaration) -> Self {
        self.resources = resources;
        self
    }

    pub fn dispatch_count(&self) -> usize {
        self.dispatches.load(Ordering::SeqCst)
    }
}

impl CompositeComponent for StubComponent {
    fn manifest(&self) -> ManifestSnapshot {
        ManifestSnapshot {
            module_id: self.id.to_owned(),
            module_version: "0.0.1".to_owned(),
            provides: vec![serde_json::json!({"role": self.role})],
            control_ops: Vec::new(),
        }
    }

    fn resources(&self) -> ResourceDeclaration {
        self.resources
    }

    async fn bind(&self, _route: RouteHandle, _identity: RouteIdentity) -> BindOutcome {
        self.binds.fetch_add(1, Ordering::SeqCst);
        BindOutcome::Accept
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        self.dispatches.fetch_add(1, Ordering::SeqCst);
        let request: serde_json::Value =
            serde_json::from_slice(&ctx.body).unwrap_or(serde_json::Value::Null);
        if request["mode"].as_str() == Some("hang") {
            std::future::pending::<()>().await;
            unreachable!("pending never resolves")
        }
        json_response(&ctx, serde_json::json!({"served_by": self.id})).await
    }

    async fn route_gone(&self, _route: RouteHandle) {}

    async fn health(&self) -> HealthReport {
        HealthReport::ok()
    }

    async fn shutdown(&self) -> Result<(), ShutdownError> {
        Ok(())
    }
}

impl PrimaryComponent for StubComponent {
    async fn projects(&self, deadline: std::time::Instant) -> Option<host_runtime::ProjectList> {
        self.project_reads.fetch_add(1, Ordering::SeqCst);
        *self.project_deadline.lock().expect("deadline lock") = Some(deadline);
        self.projects.answer().await
    }

    async fn project_export_page(
        &self,
        page: host_runtime::ProjectPage,
        cancel: host_runtime::CancelSignal,
    ) -> Option<Vec<u8>> {
        self.pages_asked.lock().expect("pages lock").push(page);
        match &self.page {
            StubPage::Unavailable => None,
            StubPage::Answer(answer) => Some(answer.clone()),
            StubPage::Panic => panic!("the stub's page panics"),
            StubPage::UntilCancelled(told) => {
                cancel.cancelled().await;
                told.notify_one();
                None
            }
        }
    }

    async fn initialize(&self, _init: host_runtime::HostInit) -> Result<(), InitError> {
        Ok(())
    }
}

impl SecondaryComponent for StubComponent {
    async fn initialize(&self) -> Result<(), InitError> {
        Ok(())
    }
}

/// The direct profile uses three stub children in catalog order so runtime tests do not target a single component.
pub fn stub_trio() -> (StubComponent, StubComponent, StubComponent) {
    (
        StubComponent::new("context", "tool_provider"),
        StubComponent::new("local_embeddings", "management_surface"),
        StubComponent::new("model_execution", "management_surface"),
    )
}

/// `CompositeTestHost` runs a real loopback host over an arbitrary linked handler.
/// `CompositeTestHost` supports three-child composite tests that [`TestHost`]'s fixed [`TestHandler`] cannot express.
pub struct CompositeTestHost {
    pub info: Discovered,
    shutdown: CancellationToken,
    join: Option<tokio::task::JoinHandle<Result<(), HostError>>>,
    data_root: tempfile::TempDir,
}

impl CompositeTestHost {
    /// `try_start` returns the harness after publication or the runtime's startup error.
    /// `try_start` returns `host_runtime::run`'s error when the run task ends before publication.
    pub async fn try_start<H: HostHandler>(
        handler: H,
        tweak: impl FnOnce(&mut HostConfig),
    ) -> Result<Self, HostError> {
        let data_root = temp_data_root();
        let mut config = HostConfig {
            data_dir: Some(data_root.path().to_path_buf()),
            daemon_ver: "eidnara-host/test".to_owned(),
            limits: HostLimits {
                max_resident_bytes: host_runtime::config::MIN_RESIDENT_BYTES * 2
                    + host_runtime::model_execution::config::DECLARED_RETAINED_RESIDENT_BYTES,
                ..Default::default()
            },
            ..Default::default()
        };
        config.timing.frame_deadline = Duration::from_secs(5);
        config.timing.shutdown_deadline = Duration::from_secs(5);
        config.timing.route_close_budget = Duration::from_secs(2);
        config.timing.lifecycle_callback_deadline = Duration::from_secs(2);
        tweak(&mut config);

        let publication = connection_file(
            config
                .data_dir
                .as_deref()
                .expect("the harness always configures a data root"),
        );
        let shutdown = CancellationToken::new();
        let run_shutdown = shutdown.clone();
        let join =
            tokio::spawn(async move { host_runtime::run(handler, config, run_shutdown).await });

        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        loop {
            if join.is_finished() {
                return Err(join
                    .await
                    .expect("run task joins")
                    .expect_err("run returned success without publishing"));
            }
            if std::fs::read(&publication).is_ok() {
                break;
            }
            if tokio::time::Instant::now() >= deadline {
                shutdown.cancel();
                panic!("host did not publish within its startup budget");
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let info = raw_client::discover(&publication).expect("publication must validate");
        Ok(Self {
            info,
            shutdown,
            join: Some(join),
            data_root,
        })
    }

    pub async fn start<H: HostHandler>(handler: H, tweak: impl FnOnce(&mut HostConfig)) -> Self {
        Self::try_start(handler, tweak)
            .await
            .expect("host must publish")
    }

    pub fn publication_path(&self) -> PathBuf {
        connection_file(self.data_root.path())
    }

    pub async fn client(&self) -> raw_client::RawClient {
        raw_client::RawClient::connect(&self.info)
            .await
            .expect("authenticated connection")
    }

    pub async fn shutdown(mut self) -> Result<(), HostError> {
        self.shutdown.cancel();
        let join = self.join.take().expect("host runs once");
        tokio::time::timeout(Duration::from_secs(20), join)
            .await
            .expect("host must finish within its shutdown budget")
            .expect("run task joins")
    }
}

impl Drop for CompositeTestHost {
    fn drop(&mut self) {
        self.shutdown.cancel();
    }
}

pub fn assert_control_ops(modules: &serde_json::Value, expected: &[&str]) {
    let modules = modules.as_array().expect("modules array");
    assert!(!modules.is_empty(), "catalog returned no modules");
    let expected = serde_json::json!(expected);
    for module in modules {
        assert_eq!(
            module["control_ops"], expected,
            "{} control_ops must list implemented operations only",
            module["module_id"]
        );
    }
}
