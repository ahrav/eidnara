#[path = "write_cancel_tests.rs"]
mod write_cancel_tests;

use super::*;
use host_runtime::{
    Client, ClientRoute, HostConfig, HostError, HostHandler, HostInit, RequestOptions,
    ResponseStream, RouteTarget, SendOutcome, TargetKind,
};
use tokio::sync::oneshot::error::TryRecvError;

const PANIC_CANARY: &str = "CANARY-TRANSFORM-PANIC-7a5e";
const PANIC_CHILD_ENV: &str = "EIDNARA_TRANSFORM_PANIC_CHILD";
const PROBE_BODY: &[u8] = b"resident-probe";

struct SettleGate {
    reached: oneshot::Sender<()>,
    release: oneshot::Receiver<()>,
}

struct ObservedHandler {
    handler: Handler,
    activated: Mutex<Option<oneshot::Sender<()>>>,
    probe: Mutex<Option<oneshot::Sender<RequestCtx>>>,
    request_seen: Mutex<Option<oneshot::Sender<(CancelSignal, usize)>>>,
    gone: Mutex<Option<oneshot::Sender<(RouteHandle, usize)>>>,
    settle_gate: Arc<Mutex<Option<SettleGate>>>,
}

impl HostHandler for ObservedHandler {
    fn manifests(&self) -> Vec<ManifestSnapshot> {
        vec![self.handler.manifest()]
    }

    fn resource_declarations(&self) -> Vec<ResourceDeclaration> {
        vec![self.handler.resources()]
    }

    fn install_connection_key(&self, key: [u8; 32], daemon_id: [u8; 16]) {
        self.handler.install_connection_key(key, daemon_id);
    }

    async fn initialize(&self, init: HostInit) -> Result<(), InitError> {
        self.handler.initialize(init).await
    }

    async fn activate(&self) -> Result<(), InitError> {
        self.handler.activate().await?;
        self.activated
            .lock()
            .unwrap()
            .take()
            .unwrap()
            .send(())
            .unwrap();
        Ok(())
    }

    async fn bind(
        &self,
        route: RouteHandle,
        _target: RouteTarget,
        identity: RouteIdentity,
    ) -> BindOutcome {
        self.handler.bind(route, identity).await
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        if ctx.body.as_slice() == PROBE_BODY {
            self.probe
                .lock()
                .unwrap()
                .take()
                .unwrap()
                .send(ctx)
                .unwrap();
            return RequestOutcome::Streamed;
        }
        if let Some(seen) = self.request_seen.lock().unwrap().take() {
            let (ingress_bytes, _) = ctx.body.ingress_charge_for_test();
            let _ = seen.send((ctx.cancel_signal(), ingress_bytes));
        }
        let outcome = self.handler.handle(ctx).await;
        let gate = self.settle_gate.lock().unwrap().take();
        if let Some(gate) = gate {
            let _ = gate.reached.send(());
            let _ = gate.release.await;
        }
        outcome
    }

    async fn route_gone(&self, route: RouteHandle) {
        let permits = self.handler.transform_units.available_permits();
        self.handler.route_gone(route).await;
        if let Some(gone) = self.gone.lock().unwrap().take() {
            let _ = gone.send((route, permits));
        }
    }

    async fn health(&self) -> HealthReport {
        self.handler.health().await
    }

    async fn shutdown(&self) {
        self.handler.shutdown().await.unwrap();
    }
}

#[derive(Debug, PartialEq, Eq)]
struct PublishedError {
    route: RouteHandle,
    correlation: u64,
    transform_permits: usize,
    page_permits: (usize, usize),
}

struct DaemonHost {
    core: Arc<HandlerCore>,
    store: Arc<MemoryStore>,
    client: Client,
    route: ClientRoute,
    probe: RequestCtx,
    request_seen: oneshot::Receiver<(CancelSignal, usize)>,
    gone: oneshot::Receiver<(RouteHandle, usize)>,
    error_published: oneshot::Receiver<PublishedError>,
    settle_gate: Arc<Mutex<Option<SettleGate>>>,
    join: tokio::task::JoinHandle<Result<(), HostError>>,
    stop_on_drop: tokio_util::sync::DropGuard,
    _dir: tempfile::TempDir,
}

impl DaemonHost {
    async fn start(hook: Box<dyn FnOnce() + Send>) -> Self {
        Self::start_with(hook, default_test_config(), false, "daemon-test").await
    }

    /// A host whose route claims `harness`; capture runs only for the harness a pass's serializer profile carries.
    async fn start_with(
        hook: Box<dyn FnOnce() + Send>,
        config: DaemonConfig,
        kernel: bool,
        harness: &str,
    ) -> Self {
        let built = handler_with_store(Arc::new(ProducerState::default()), config);
        Self::start_over(built, hook, kernel, harness).await
    }

    /// A host over a store that a test wrote to, as a restart finds it.
    async fn start_over(
        (handler, store, dir, project): (Handler, Arc<MemoryStore>, tempfile::TempDir, PathBuf),
        hook: Box<dyn FnOnce() + Send>,
        kernel: bool,
        harness: &str,
    ) -> Self {
        handler.disable_background_samplers_for_test();
        if kernel {
            handler
                .kernel
                .open(
                    dir.path().join("kernel"),
                    StoreOpenPolicy::default(),
                    handler.cancel.clone(),
                )
                .await;
        }
        handler.unbind_route(test_route(7));
        assert!(handler.bindings.lock().unwrap().by_route.is_empty());
        *handler.after_transform_commit.lock().unwrap() = Some(hook);
        let core = Arc::clone(&handler.core);
        let (activated, ready) = oneshot::channel();
        let (probe_tx, probe_rx) = oneshot::channel();
        let (seen_tx, request_seen) = oneshot::channel();
        let (gone_tx, gone) = oneshot::channel();
        let settle_gate = Arc::new(Mutex::new(None));
        let observed = ObservedHandler {
            handler,
            activated: Mutex::new(Some(activated)),
            probe: Mutex::new(Some(probe_tx)),
            request_seen: Mutex::new(Some(seen_tx)),
            gone: Mutex::new(Some(gone_tx)),
            settle_gate: Arc::clone(&settle_gate),
        };
        let mut config = HostConfig {
            data_dir: Some(dir.path().join("host")),
            ..HostConfig::default()
        };
        config.init.storage = Some(
            serde_json::to_value(dev_descriptor_at(dir.path().join("data").to_str().unwrap()))
                .unwrap(),
        );
        config.limits.max_resident_bytes += DECLARED_RETAINED_RESIDENT_BYTES;
        config.timing.route_close_budget = Duration::from_secs(2);
        config.timing.shutdown_deadline = Duration::from_secs(5);
        let publication = host_runtime::runtime_dir_path(config.data_dir.as_deref())
            .unwrap()
            .join(host_runtime::CONNECTION_FILE_NAME);
        let shutdown = CancellationToken::new();
        let stop_on_drop = shutdown.clone().drop_guard();
        let (error_tx, error_published) = oneshot::channel();
        let error_tx = Mutex::new(Some(error_tx));
        let publish_core = Arc::clone(&core);
        let (page_jobs, page_bytes) = core.kernel.page_decode_semaphores_for_test();
        let publish_hook = Arc::new(move |kind, channel, epoch, correlation| {
            if kind == host_runtime::wire::FrameType::Error
                && channel != 0
                && let Some(send) = error_tx.lock().unwrap().take()
            {
                let _ = send.send(PublishedError {
                    route: RouteHandle { channel, epoch },
                    correlation,
                    transform_permits: publish_core.transform_units.available_permits(),
                    page_permits: (
                        page_jobs.available_permits(),
                        page_bytes.available_permits(),
                    ),
                });
            }
        });
        let mut join = tokio::spawn(host_runtime::run_with_publish_hook(
            observed,
            config,
            shutdown,
            Some(publish_hook),
        ));
        watchdog(async {
            tokio::select! {
                result = ready => result.expect("host must activate"),
                result = &mut join => panic!("host stopped before activation: {result:?}"),
            }
        })
        .await;
        let client = watchdog(Client::connect(publication)).await.unwrap();
        let route = watchdog(client.open_route(
            RouteTarget {
                module_id: DEFAULT_MODULE_ID.to_owned(),
                kind: TargetKind::ToolProvider,
            },
            RouteIdentity {
                project_root: project,
                harness: harness.to_owned(),
                session: "ses".to_owned(),
                principal: None,
                consumer_module_id: None,
                consumer_launch_nonce: None,
                consumer_capabilities: Vec::new(),
                admission_facts: None,
                credential_fingerprints: Default::default(),
                provider_addresses: Default::default(),
            },
        ))
        .await
        .unwrap();
        let mut response =
            watchdog(client.request_stream(route, PROBE_BODY.to_vec(), RequestOptions::default()))
                .await
                .unwrap();
        let probe = watchdog(probe_rx).await.unwrap();
        assert_eq!(watchdog(response.next()).await.unwrap(), None);
        Self {
            core,
            store,
            client,
            route,
            probe,
            request_seen,
            gone,
            error_published,
            settle_gate,
            join,
            stop_on_drop,
            _dir: dir,
        }
    }

    fn hold_next_settled(&self) -> (oneshot::Receiver<()>, oneshot::Sender<()>) {
        let (reached, settled) = oneshot::channel();
        let (release, released) = oneshot::channel();
        *self.settle_gate.lock().unwrap() = Some(SettleGate {
            reached,
            release: released,
        });
        (settled, release)
    }

    fn transform_body(&self) -> Vec<u8> {
        serde_json::to_vec(&request(vec![ck("m1", 1, "durable host transform")])).unwrap()
    }

    async fn transform(&self) -> ResponseStream {
        watchdog(self.client.request_stream(
            self.route,
            self.transform_body(),
            RequestOptions::default(),
        ))
        .await
        .unwrap()
    }

    /// A successful probe releases its reservation before returning.
    fn scratch_is_free(&self) -> bool {
        self.probe
            .try_reserve_resident(self.probe.resident_capacity())
            .is_some()
    }

    fn assert_scratch_released(&self) {
        let _all = self
            .probe
            .try_reserve_resident(self.probe.resident_capacity())
            .expect("all scratch bytes must return after transform completion");
        assert!(
            self.probe.try_reserve_resident(1).is_none(),
            "release must not grow the pool"
        );
    }

    async fn stop(self) {
        drop(self.probe);
        watchdog(self.client.close()).await.unwrap();
        drop(self.stop_on_drop);
        watchdog(self.join)
            .await
            .unwrap()
            .expect("host must shut down cleanly");
    }
}

/// A run that waited when the daemon stopped has no model call by the start alone, nor by the open of a route: the daemon asks
/// for its connection at a pass of the session, whose binding says what the harness states. The wait here is a sample: it
/// would miss a call that a timer brings later. With the host that verifies, `gateway-opencode.test.ts` of the end-to-end
/// tests holds the same for a new run, which is refused until a session states where it calls the provider.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_run_that_waited_over_a_restart_asks_for_no_connection_ahead_of_a_pass() {
    let producer = Arc::new(ProducerState::default());
    let built = handler_with_store(Arc::clone(&producer), default_test_config());
    let messages = seed_a_run_that_waits(&built.1, &producer);
    let host = DaemonHost::start_over(built, Box::new(|| {}), false, "daemon-test").await;
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert_eq!(producer.connects.load(Ordering::SeqCst), 0);

    let body = serde_json::to_vec(&request(messages)).unwrap();
    watchdog(
        host.client
            .request(host.route, body, RequestOptions::default()),
    )
    .await
    .unwrap();
    watchdog(async {
        while producer.connects.load(Ordering::SeqCst) == 0 {
            tokio::time::sleep(TEST_WAIT_POLL).await;
        }
    })
    .await;
    host.stop().await;
}

#[derive(Clone, Copy)]
enum Interruption {
    RouteClose,
    RequestCancel,
}

async fn interrupt_held_transform(interruption: Interruption) {
    let (mut gate, hook) = BlockingGate::new();
    let mut host = DaemonHost::start(hook).await;
    host.assert_scratch_released();
    let baseline = watchdog(host.client.host_status()).await.unwrap();
    assert_eq!(baseline.shared_memory["state"], "healthy");
    assert!(baseline.shared_memory["accounting"]["active"].is_object());
    let (_, ingress_available) = host.probe.body.ingress_charge_for_test();
    let ingress_baseline = ingress_available();
    // The pages of a long store are written anew while no request is under way.
    assert_eq!(host.core.erases.rewritten_now(), u64::MAX);
    let mut response = host.transform().await;
    let (cancel, ingress_held) = watchdog(&mut host.request_seen).await.unwrap();
    gate.wait_entered().await;
    assert!(host.core.erases.rewritten_now() < u64::MAX);
    let committed = host.store.load("ses").unwrap();
    assert!(committed.row_version.is_some());
    assert!(committed.meta.initialized);
    assert!(!cancel.is_cancelled());
    assert!(ingress_held > 0);
    // Raw input can drop on handler abort; decoded scratch remains owned by the worker.
    assert_eq!(ingress_available(), ingress_baseline - ingress_held);

    match interruption {
        Interruption::RouteClose => watchdog(host.client.close_route(host.route)).await.unwrap(),
        Interruption::RequestCancel => response.cancel().unwrap(),
    }
    watchdog(cancel.cancelled()).await;
    assert_eq!(host.core.bindings.lock().unwrap().by_route.len(), 1);
    assert!(
        host.core
            .bindings
            .lock()
            .unwrap()
            .get(&host.route.handle())
            .is_some()
    );
    assert_eq!(
        host.core.transform_units.available_permits(),
        TRANSFORM_UNITS_AT_ONCE - 1
    );
    assert!(
        host.probe
            .try_reserve_resident(host.probe.resident_capacity())
            .is_none()
    );
    assert_eq!(host.gone.try_recv(), Err(TryRecvError::Empty));
    assert_eq!(host.error_published.try_recv(), Err(TryRecvError::Empty));
    assert!(!host.join.is_finished());
    assert_eq!(
        host.store.load("ses").unwrap().row_version,
        committed.row_version
    );
    drop(gate);
    if matches!(interruption, Interruption::RequestCancel) {
        // ResponseStream::cancel settles its receiver locally. The publication hook proves a server Error was emitted, but does not expose the error code.
        let published = watchdog(&mut host.error_published).await.unwrap();
        assert_eq!(published.route, host.route.handle());
        assert_eq!(published.correlation, response.correlation());
        assert_eq!(published.transform_permits, TRANSFORM_UNITS_AT_ONCE);
        assert_eq!(ingress_available(), ingress_baseline);
        assert_eq!(
            host.core.transform_units.available_permits(),
            TRANSFORM_UNITS_AT_ONCE
        );
        host.assert_scratch_released();
        assert_eq!(host.core.bindings.lock().unwrap().by_route.len(), 1);
        assert!(
            host.core
                .bindings
                .lock()
                .unwrap()
                .get(&host.route.handle())
                .is_some()
        );
        assert_eq!(host.gone.try_recv(), Err(TryRecvError::Empty));
        assert!(!host.join.is_finished());
        watchdog(host.client.close_route(host.route)).await.unwrap();
    }
    assert_eq!(
        watchdog(&mut host.gone).await.unwrap(),
        (host.route.handle(), TRANSFORM_UNITS_AT_ONCE),
        "route-gone must not overlap a live transform unit"
    );
    assert_eq!(ingress_available(), ingress_baseline);
    assert!(host.core.bindings.lock().unwrap().by_route.is_empty());
    assert!(
        host.core
            .transform_route_channels
            .lock()
            .unwrap()
            .is_empty()
    );
    assert!(
        !host
            .core
            .transform_session_roots
            .lock()
            .unwrap()
            .contains_key("ses")
    );
    assert_eq!(
        host.core.transform_units.available_permits(),
        TRANSFORM_UNITS_AT_ONCE
    );
    host.assert_scratch_released();
    let persisted = host.store.load("ses").unwrap();
    assert!(persisted.row_version >= committed.row_version);
    assert_eq!(
        persisted.core, committed.core,
        "late cancellation cannot undo a durable commit"
    );
    let after = watchdog(host.client.host_status()).await.unwrap();
    assert_eq!(after.shared_memory["state"], "healthy");
    assert_eq!(
        after.shared_memory["accounting"],
        baseline.shared_memory["accounting"]
    );
    host.stop().await;
}

#[tokio::test(flavor = "current_thread")]
async fn route_close_keeps_binding_and_scratch_until_transform_finishes() {
    interrupt_held_transform(Interruption::RouteClose).await;
}

#[tokio::test(flavor = "current_thread")]
async fn request_cancel_waits_for_committed_transform_and_releases_scratch() {
    interrupt_held_transform(Interruption::RequestCancel).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_settled_direct_response_holds_its_decode_charges_until_it_publishes() {
    let host = DaemonHost::start(Box::new(|| {})).await;
    host.assert_scratch_released();
    let (mut settled, release) = host.hold_next_settled();
    let response = {
        let response =
            host.client
                .request(host.route, host.transform_body(), RequestOptions::default());
        tokio::pin!(response);
        watchdog(async {
            tokio::select! {
                result = &mut settled => result.expect("the handler settles the transform"),
                result = &mut response => panic!("the response published before release: {result:?}"),
            }
        })
        .await;
        assert!(
            !host.scratch_is_free(),
            "the decode charges stay held while the settled response waits to publish"
        );
        release.send(()).unwrap();
        watchdog(response).await.unwrap()
    };
    let body: Value = serde_json::from_slice(&response.body).unwrap();
    assert!(
        body["operations"].is_array(),
        "the transform settles as a recipe"
    );
    host.assert_scratch_released();
    host.stop().await;
}

/// Hands the child the words to panic with, so that it reads them at run time.
const PANIC_WORDS_ENV: &str = "EIDNARA_PANIC_WORDS";
const PANIC_CHILD_END: &str = "the last report of the child that panics";

#[tokio::test(flavor = "current_thread")]
async fn transform_panic_is_redacted_and_maps_to_wire_internal_error() {
    let child_name = format!(
        "{}::transform_panic_child",
        module_path!().split_once("::").unwrap().1,
    );
    let mut child = tokio::process::Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", &child_name, "--nocapture"])
        .env(PANIC_CHILD_ENV, "1")
        .env(PANIC_WORDS_ENV, PANIC_CANARY)
        .kill_on_drop(true)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    // The diagnostic is a report of the log's writer, and a process that ends drops a report that is still queued.
    // The child stays until its last report is read here, and the writer's queue keeps the diagnostic ahead of it.
    let mut log = tokio::io::BufReader::new(child.stderr.take().unwrap());
    let mut stderr = String::new();
    watchdog(async {
        while !stderr.ends_with(&format!("{PANIC_CHILD_END}\n")) {
            if tokio::io::AsyncBufReadExt::read_line(&mut log, &mut stderr)
                .await
                .unwrap()
                == 0
            {
                break;
            }
        }
    })
    .await;
    // `wait_with_output` closes the child's standard input first.
    let output = watchdog(child.wait_with_output()).await.unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "child failed:\n{stdout}\n{stderr}");
    assert!(stdout.contains("1 passed"), "the exact child test must run");
    assert_eq!(
        stderr
            .matches("eidnara-host handler callback panicked (details redacted)")
            .count(),
        2,
        "one of the transform and one of the store's work: {stderr}"
    );
    // The panics that no handler's guard is around.
    let places: Vec<&str> = (stderr.lines())
        .filter_map(|line| {
            line.split_once("daemon: panicked at ")?
                .1
                .strip_suffix(" (words left out)")
        })
        .collect();
    assert_eq!(places.len(), 3, "{stderr}");
    for place in places {
        let numbers = place
            .strip_prefix(concat!(file!(), ":"))
            .unwrap_or_default();
        let is_number = |text: &str| text.parse::<u32>().is_ok();
        assert!(
            (numbers.split_once(':'))
                .is_some_and(|(line, column)| is_number(line) && is_number(column)),
            "{place}: {stderr}"
        );
    }
    assert_eq!(stderr.matches("joined: it panicked").count(), 2, "{stderr}");
    assert!(
        !stderr.contains(PANIC_CANARY),
        "panic payload escaped redaction"
    );
    assert!(
        !stdout.contains(PANIC_CANARY),
        "panic payload escaped to stdout"
    );
}

#[tokio::test(flavor = "current_thread")]
#[ignore = "subprocess role launched by the panic-redaction parent test"]
async fn transform_panic_child() {
    assert_eq!(std::env::var(PANIC_CHILD_ENV).as_deref(), Ok("1"));
    // As the daemon does ahead of its host.
    crate::panic_words::keep_words_out_of_the_log();
    let mut host = DaemonHost::start(Box::new(|| panic!("{PANIC_CANARY}"))).await;
    let (_, ingress_available) = host.probe.body.ingress_charge_for_test();
    let ingress_baseline = ingress_available();
    let mut response = host.transform().await;
    let terminal = watchdog(response.next()).await.unwrap_err();
    assert_eq!(terminal.code(), "host.internal_error");
    assert_eq!(terminal.outcome(), SendOutcome::Terminal);
    assert_eq!(ingress_available(), ingress_baseline);
    let published = watchdog(&mut host.error_published).await.unwrap();
    assert_eq!(published.route, host.route.handle());
    assert_eq!(published.correlation, response.correlation());
    assert_eq!(published.transform_permits, TRANSFORM_UNITS_AT_ONCE);
    assert!(
        host.store.load("ses").unwrap().row_version.is_some(),
        "panic hook must follow the real commit"
    );
    assert_eq!(
        host.core.transform_units.available_permits(),
        TRANSFORM_UNITS_AT_ONCE
    );
    host.assert_scratch_released();
    watchdog(host.client.close_route(host.route)).await.unwrap();
    assert_eq!(
        watchdog(&mut host.gone).await.unwrap(),
        (host.route.handle(), TRANSFORM_UNITS_AT_ONCE),
        "route-gone must not overlap a live transform unit"
    );
    assert_eq!(ingress_available(), ingress_baseline);
    assert!(host.core.bindings.lock().unwrap().by_route.is_empty());
    // The store's work of a request that no route joins, such as a captured message's.
    let stopped = crate::kernel_routes::blocking::<()>(|| panic!("{PANIC_CANARY}")).await;
    assert!(stopped.is_err());
    // A task and a thread of the daemon's own, whose end is reported by whoever waits for it.
    let task: tokio::task::JoinHandle<()> = tokio::spawn(async { panic!("{PANIC_CANARY}") });
    let work: tokio::task::JoinHandle<()> =
        tokio::task::spawn_blocking(|| panic!("{PANIC_CANARY}"));
    for ended in [task.await, work.await] {
        let error = ended.unwrap_err();
        reportln!("joined: {}", crate::panic_words::how_it_ended(&error));
    }
    // Words of the type of a literal that were read at run time, as a user's would be.
    let read: &'static str = std::env::var(PANIC_WORDS_ENV).unwrap().leak();
    assert!(std::panic::catch_unwind(|| std::panic::panic_any(read)).is_err());
    host.stop().await;
    // The process stays until its parent has read this report: an exit drops what the writer has still queued.
    reportln!("{PANIC_CHILD_END}");
    let _ = std::io::stdin().read_line(&mut String::new());
}

/// The transport's own `handle` starts source capture after it settles the response: a capture-enabled native pass publishes its user text, and the slot and charge return.
#[tokio::test(flavor = "current_thread")]
async fn the_host_starts_source_capture_after_the_response_settles() {
    let mut config = default_test_config();
    config.model_chain.clear();
    config.source_capture_enabled = true;
    let host = DaemonHost::start_with(Box::new(|| {}), config, true, "opencode").await;
    let native = [json!({
        "info": { "id": "msg_u1", "sessionID": "ses", "role": "user", "time": { "created": 1_700_000_000_000u64 } },
        "parts": [{ "type": "text", "text": "captured through the host" }],
    })];
    let messages = codec::decode_opencode(&native).messages;
    let mut request = request_with_usage(messages, 1_000, 200_000);
    request["serializer_profile"] = json!("opencode-aisdk");
    request["native_messages"] = json!(native);
    request["base_revision"] = json!("base-1");
    // A native profile sends its native window alone, as the plugins do.
    request.as_object_mut().unwrap().remove("messages");
    let response = watchdog(host.client.request(
        host.route,
        serde_json::to_vec(&request).unwrap(),
        RequestOptions::default(),
    ))
    .await
    .unwrap();
    let body: Value = serde_json::from_slice(&response.body).unwrap();
    assert_eq!(body["status"], "ok", "{body}");
    watchdog(async {
        while host.core.source_capture.report(false, now_ms())["completed"] != 1 {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await;
    let report = host.core.source_capture.report(false, now_ms());
    assert_eq!(report["admitted"], 1);
    assert_eq!(report["retained_bytes"], 0);
    let store = host.core.kernel.kernel_store().unwrap();
    let live = store
        .live_source_descriptors(
            kernel::source_identity::OccurrenceClass::Messages,
            store.tip().unwrap(),
            None,
            std::num::NonZeroUsize::new(8).unwrap(),
            &kernel::applicability::EvalBudget::unbounded(),
        )
        .unwrap();
    assert_eq!(live.rows.len(), 1);
    host.stop().await;
}

/// The harness is killed while the daemon makes a summary of its session: its connection ends with no word of a close.
/// The host tells the daemon that the route is gone, the run has its two minutes, and is cancelled then at the runner.
#[tokio::test(flavor = "current_thread")]
async fn a_killed_harness_leaves_the_run_of_its_summary_two_minutes() {
    let producer = Arc::new(ProducerState::default());
    producer.block_output.store(true, Ordering::SeqCst);
    let built = handler_with_store(Arc::clone(&producer), default_test_config());
    let host = DaemonHost::start_over(built, Box::new(|| {}), false, "daemon-test").await;
    let body = serde_json::to_vec(&request(big_messages())).unwrap();
    let sent = host
        .client
        .request(host.route, body, RequestOptions::default());
    watchdog(sent).await.unwrap();
    watchdog(wait_for_count(&producer.await_outputs, 1)).await;

    let DaemonHost {
        core, client, gone, ..
    } = host;
    let before = tokio::time::Instant::now();
    drop(client);
    watchdog(gone).await.unwrap();
    let after = tokio::time::Instant::now();
    let retired = || {
        let live = core.live_history_summarizer_sessions.lock().unwrap();
        live.get("ses").is_none_or(|run| run.retired.is_cancelled())
    };
    tokio::time::pause();
    // The route closed between the two readings of the clock, however long the host took to tell of it.
    let due = core.live_history_summarizer_sessions.lock().unwrap()["ses"].ends_at;
    let due = due.expect("the close set the run's instant");
    let bound = Duration::from_secs(120);
    assert!((before + bound..=after + bound).contains(&due));
    pass(due - tokio::time::Instant::now() - Duration::from_millis(1)).await;
    let early = retired();
    pass(Duration::from_millis(3)).await;
    let ended = retired();
    tokio::time::resume();
    watchdog(async {
        while core
            .live_history_summarizer_sessions
            .lock()
            .unwrap()
            .contains_key("ses")
        {
            tokio::time::sleep(TEST_WAIT_POLL).await;
        }
    })
    .await;
    assert_eq!((early, ended), (false, true), "the run has two minutes");
    assert_eq!(producer.cancels.lock().unwrap().len(), 1);
}
