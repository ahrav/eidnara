//! What the runs on the shared connection leave behind them, at a host that counts the routes that stand.

use std::sync::atomic::AtomicUsize;
use std::task::Poll;

use host_runtime::model_execution::ModelExecutionComponent;
use host_runtime::model_execution::backend::{
    BackendEvent, BackendFuture, BackendRequest, BackendTerminal, EventSink, FinishReason,
    LlmExecutionBackend,
};
use host_runtime::model_execution::subprocess::group_registry::StateRoot;
use host_runtime::model_execution::usage::TokenUsage;
use host_runtime::{
    BindOutcome, CompositeComponent, HealthReport, HealthStatus, HostConfig, HostError,
    HostHandler, HostInit, InitError, ManifestSnapshot, RequestCtx, RequestOutcome,
    ResourceDeclaration,
};

use super::*;

const READY: Duration = Duration::from_secs(30);

/// The routes that stand, and what each one that was opened states of its harness's addresses.
struct Routes {
    active: Arc<AtomicUsize>,
    stated: Arc<Mutex<Vec<StatedAddresses>>>,
    model: Option<ModelExecutionComponent>,
}

impl HostHandler for Routes {
    fn manifests(&self) -> Vec<ManifestSnapshot> {
        let mut manifest = self.model.as_ref().map_or_else(
            || ManifestSnapshot {
                module_id: DEFAULT_RUNNER_MODULE_ID.to_owned(),
                module_version: "0.1.0-test".to_owned(),
                provides: vec![json!({"role": "management_surface"})],
                control_ops: Vec::new(),
            },
            CompositeComponent::manifest,
        );
        // No host starts without a tool provider.
        manifest
            .provides
            .push(json!({"role": "tool_provider", "tools": []}));
        vec![manifest]
    }

    fn resource_declarations(&self) -> Vec<ResourceDeclaration> {
        vec![
            self.model
                .as_ref()
                .map_or_else(ResourceDeclaration::default, CompositeComponent::resources),
        ]
    }

    async fn initialize(&self, _init: HostInit) -> Result<(), InitError> {
        Ok(())
    }

    async fn bind(
        &self,
        route: RouteHandle,
        _target: RouteTarget,
        identity: RouteIdentity,
    ) -> BindOutcome {
        let stated = StatedAddresses(identity.provider_addresses.clone());
        let bound = if let Some(model) = &self.model {
            model.bind(route, identity).await
        } else {
            BindOutcome::Accept
        };
        if matches!(&bound, BindOutcome::Accept) {
            self.stated.lock().unwrap().push(stated);
            self.active.fetch_add(1, Ordering::SeqCst);
        }
        bound
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        if let Some(model) = &self.model {
            model.handle(ctx).await
        } else {
            RequestOutcome::error("unsupported", "the test host runs no model")
        }
    }

    async fn route_gone(&self, route: RouteHandle) {
        if let Some(model) = &self.model {
            model.route_gone(route).await;
        }
        self.active.fetch_sub(1, Ordering::SeqCst);
    }

    async fn health(&self) -> HealthReport {
        HealthReport {
            status: HealthStatus::Ok,
            detail: None,
            metrics: None,
        }
    }

    async fn shutdown(&self) {
        if let Some(model) = &self.model {
            model.shutdown().await.unwrap();
        }
    }
}

/// Answers within the model component's real supervised run; no provider is contacted.
struct Answers<R, F> {
    report: R,
    answer: Arc<F>,
}

impl<R, F> LlmExecutionBackend for Answers<R, F>
where
    R: Fn(&BackendRequest) -> Option<TokenUsage> + Send + Sync + 'static,
    F: Fn(&BackendRequest) -> String + Send + Sync + 'static,
{
    fn execute(
        &self,
        request: BackendRequest,
        sink: EventSink,
        _: CancellationToken,
    ) -> BackendFuture {
        let answer = Arc::clone(&self.answer);
        let report = (self.report)(&request);
        Box::pin(async move {
            assert!(sink.mark_dispatched());
            if let Some(usage) = report {
                sink.emit(BackendEvent::ReportedUsage(usage));
            }
            let text = answer(&request);
            sink.emit(BackendEvent::AnsweringModel {
                model: request.model,
            });
            sink.emit(BackendEvent::AssistantText {
                text,
                finish_reason: None,
            });
            BackendTerminal::Completed {
                finish_reason: FinishReason::Completed,
            }
        })
    }
}

pub(crate) struct TestHost {
    root: tempfile::TempDir,
    routes: Arc<AtomicUsize>,
    stated: Arc<Mutex<Vec<StatedAddresses>>>,
    own: OwnConnection,
    supervisor: Option<Arc<Supervisor>>,
    stop: CancellationToken,
    host: JoinHandle<Result<(), HostError>>,
}

impl TestHost {
    async fn start() -> Self {
        Self::start_host(None).await
    }

    pub(crate) async fn answering(
        wire_report: &Value,
        answer: impl Fn(&BackendRequest) -> String + Send + Sync + 'static,
    ) -> Self {
        let report = TokenUsage::from_wire(wire_report);
        Self::reporting(move |_| report, answer).await
    }

    /// A host whose model reports for each request what `report` gives for it.
    pub(crate) async fn reporting(
        report: impl Fn(&BackendRequest) -> Option<TokenUsage> + Send + Sync + 'static,
        answer: impl Fn(&BackendRequest) -> String + Send + Sync + 'static,
    ) -> Self {
        let backend = Answers {
            report,
            answer: Arc::new(answer),
        };
        Self::start_host(Some(Arc::new(backend))).await
    }

    pub(crate) fn producer_factory(&self) -> Arc<dyn crate::HistorySummarizerProducerFactory> {
        let supervisor = Arc::clone(self.supervisor.as_ref().expect("a model host"));
        Arc::new(crate::RealHistorySummarizerProducerFactory {
            cancellation: self.stop.child_token(),
            own: self.own.clone(),
            usage_supervisor: Arc::new(OnceLock::from(supervisor)),
        })
    }

    pub(crate) async fn start_host(backend: Option<Arc<dyn LlmExecutionBackend>>) -> Self {
        Self::start_on(tempfile::tempdir().unwrap(), backend).await
    }

    async fn start_on(
        root: tempfile::TempDir,
        backend: Option<Arc<dyn LlmExecutionBackend>>,
    ) -> Self {
        let routes = Arc::new(AtomicUsize::new(0));
        let stated = Arc::default();
        let mut config = HostConfig {
            data_dir: Some(root.path().to_owned()),
            ..HostConfig::default()
        };
        let stop = CancellationToken::new();
        let model = backend.map(|backend| {
            let state = StateRoot::resolve(Some(root.path())).unwrap();
            ModelExecutionComponent::new(backend, state)
        });
        if let Some(model) = &model {
            config.limits.max_resident_bytes += model.resources().retained_resident_bytes;
        }
        let supervisor = model.as_ref().map(ModelExecutionComponent::supervisor);
        let handler = Routes {
            active: Arc::clone(&routes),
            stated: Arc::clone(&stated),
            model,
        };
        let host = host_runtime::run(handler, config, stop.clone());
        let host = tokio::spawn(host);
        let publication = host_runtime::runtime_dir_path(Some(root.path())).unwrap();
        let publication = publication.join(host_runtime::CONNECTION_FILE_NAME);
        let begun = std::time::Instant::now();
        while Client::connect(&publication).await.is_err() {
            assert!(!host.is_finished() && begun.elapsed() < READY, "no host");
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        Self {
            own: OwnConnection::new(publication),
            root,
            routes,
            stated,
            supervisor,
            stop,
            host,
        }
    }

    /// A run with `routes` routes on the shared connection.
    async fn run(&self, routes: usize) -> ManagedConnection {
        let connection = self.own.take_part().await.unwrap();
        for _ in 0..routes {
            let target = RouteTarget {
                module_id: DEFAULT_RUNNER_MODULE_ID.to_owned(),
                kind: TargetKind::ManagementSurface,
            };
            let identity = RouteIdentity {
                project_root: self.root.path().to_owned(),
                harness: "opencode".to_owned(),
                session: "a session".to_owned(),
                principal: None,
                consumer_module_id: None,
                consumer_launch_nonce: None,
                consumer_capabilities: Vec::new(),
                admission_facts: None,
                credential_fingerprints: BTreeMap::new(),
                provider_addresses: Default::default(),
            };
            connection.open_route(target, identity).await.unwrap();
        }
        connection
    }

    /// Waits until the routes of the runs that ended are gone, and no other one with them.
    async fn standing(&self, routes: usize) {
        let begun = std::time::Instant::now();
        loop {
            let stand = self.routes.load(Ordering::SeqCst);
            if stand == routes {
                return;
            }
            assert!(
                stand > routes && begun.elapsed() < READY,
                "{stand} routes, not {routes}"
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    }

    pub(crate) async fn end(self) {
        self.end_and_keep_root().await;
    }

    async fn end_and_keep_root(self) -> tempfile::TempDir {
        self.stop.cancel();
        self.host.await.unwrap().unwrap();
        self.root
    }
}

/// A run can be cancelled once its close has begun, and it can be dropped on a thread that has no runtime. Neither leaves
/// a route to the runs that go on.
#[tokio::test(flavor = "current_thread")]
async fn a_run_that_ends_in_the_middle_of_its_close_or_on_another_thread_leaves_no_route() {
    let host = TestHost::start().await;
    let stays = host.run(1).await;
    let (cancelled, dropped) = (host.run(3).await, host.run(3).await);
    host.standing(7).await;

    let mut close = cancelled.close();
    std::future::poll_fn(|context| {
        assert!(close.as_mut().poll(context).is_pending());
        Poll::Ready(())
    })
    .await;
    drop(close);
    drop(cancelled);
    host.standing(4).await;

    std::thread::spawn(move || drop(dropped)).join().unwrap();
    host.standing(1).await;
    stays.close().await.unwrap();
    host.standing(0).await;
    host.end().await;
}

/// The client has 28 places for the frames that clean up. Twice as many runs end at once, and the connection goes on under
/// the one that stays.
#[tokio::test(flavor = "current_thread")]
async fn runs_that_end_at_once_leave_the_connection_to_the_others() {
    let host = TestHost::start().await;
    let stays = host.run(1).await;
    let mut ending = Vec::new();
    for _ in 0..2 * CLIENT_CLEANUP_QUEUE_FRAMES {
        ending.push(host.run(1).await);
    }
    // Each is closed by a task of its own, and none of these has its turn before the last one is dropped.
    drop(ending);
    host.standing(1).await;
    assert!(stays.client().unwrap().is_live());
    stays.close().await.unwrap();
    host.standing(0).await;
    host.end().await;
}

/// The daemon's factory states on a run's route what the binding stated, and prints no address of it.
#[tokio::test(flavor = "current_thread")]
async fn a_run_of_the_daemons_factory_states_the_addresses_that_it_was_given() {
    let host = TestHost::start().await;
    let factory = crate::RealHistorySummarizerProducerFactory {
        cancellation: CancellationToken::new(),
        own: host.own.clone(),
        usage_supervisor: Arc::default(),
    };
    let entries = [
        ("anthropic", "https://gw.corp/a/key"),
        ("openai", "not_moved"),
    ];
    let entries = entries.map(|(provider, entry)| (provider.to_owned(), entry.to_owned()));
    let stated = StatedAddresses(entries.into());
    let claims = BTreeMap::new();
    let run = crate::HistorySummarizerProducerFactory::connect(
        &factory,
        host.root.path(),
        "opencode",
        &claims,
        &stated,
    );
    let mut run = run.await.unwrap();
    run.bind_session("a session").await.unwrap();
    run.status("run").await.expect_err("the host runs no model");
    assert_eq!(*host.stated.lock().unwrap(), std::slice::from_ref(&stated));
    assert_eq!(format!("{stated:?}"), "2");
    drop(run);
    host.standing(0).await;
    host.end().await;
}

/// A model that works until `let_go`, whatever cancel comes, as a harness whose child does not end.
struct Held {
    begun: Arc<Mutex<Vec<String>>>,
    let_go: CancellationToken,
}

impl LlmExecutionBackend for Held {
    fn execute(
        &self,
        request: BackendRequest,
        _: EventSink,
        _: CancellationToken,
    ) -> BackendFuture {
        self.begun.lock().unwrap().push(request.run_id);
        let let_go = self.let_go.clone();
        Box::pin(async move {
            let_go.cancelled().await;
            BackendTerminal::Completed {
                finish_reason: FinishReason::Completed,
            }
        })
    }
}

/// Eight runs hold every place for a harness, so a ninth waits in the host's queue, and as many requests as the host answers at once wait for the end of the first. The daemon ends the ninth all the same, by its cancel, by its session where its id is not known, and by the deletion of its session, as a sorting ends its call: the end is confirmed, and no model is asked once the places are free. It rejects an end that has to find a place among the host's command callbacks.
#[tokio::test(flavor = "current_thread")]
async fn a_run_that_waits_in_the_hosts_queue_ends_however_busy_the_host_is() {
    for end in ["cancel", "end_session", "purge_session"] {
        a_queued_run_ends_by(end).await;
    }
}

async fn a_queued_run_ends_by(end: &str) {
    use host_runtime::model_execution::backend::Harness;
    use host_runtime::model_execution::config::{MAX_BACKEND_PROCESSES, MAX_COMMAND_CALLBACKS};
    let (begun, let_go) = (Arc::default(), CancellationToken::new());
    let backend = Held {
        begun: Arc::clone(&begun),
        let_go: let_go.clone(),
    };
    let host = TestHost::start_host(Some(Arc::new(backend))).await;
    let factory = host.producer_factory();
    let (claims, addresses) = (BTreeMap::new(), StatedAddresses::default());
    let mut runs = Vec::new();
    for session in 0..=MAX_BACKEND_PROCESSES {
        let connect = factory.connect(host.root.path(), "opencode", &claims, &addresses);
        let mut producer = connect.await.unwrap();
        let session = format!("a session {session}");
        let run = producer.start(&session, "", "a prompt", "anthropic/model");
        let run = run.await.unwrap().run_id;
        runs.push((producer, session, run));
    }
    let supervisor = host.supervisor.clone().expect("a model host");
    let first = SessionKey {
        project_root: host.root.path().to_owned(),
        harness: Harness::parse("opencode").unwrap(),
        session: runs[0].1.clone(),
        principal: None,
    };
    let asked: Vec<_> = (0..MAX_COMMAND_CALLBACKS)
        .map(|_| {
            let (supervisor, key) = (Arc::clone(&supervisor), first.clone());
            let run = runs[0].2.clone();
            tokio::spawn(async move { supervisor.cancel(&key, &run).await })
        })
        .collect();
    while supervisor.metrics().free_command_permits > 0 {
        tokio::task::yield_now().await;
    }

    let (mut producer, session, queued) = runs.pop().unwrap();
    let ended = match end {
        "cancel" => producer.cancel(&queued).await,
        "end_session" => producer.end_session(&session).await,
        _ => producer.purge_session(&session).await,
    };
    let_go.cancel();
    for cancel in asked {
        cancel.await.unwrap().unwrap();
    }
    while supervisor.metrics().free_run_slots < 32 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let begun = begun.lock().unwrap().clone();
    assert!(
        !begun.contains(&queued),
        "{end}, asked all the same: {ended:?}"
    );
    ended.expect("the host confirms the end");
    assert_eq!(begun.len(), MAX_BACKEND_PROCESSES);
    drop((producer, runs));
    host.end().await;
}

/// The answer to a send was lost while the send was under way still. The end of its session comes first at the host, which then refuses the send: no run begins. It rejects an end that finds no run and leaves nothing behind.
#[tokio::test(flavor = "current_thread")]
async fn a_send_that_arrives_behind_the_end_of_its_session_begins_no_run() {
    let host = TestHost::start_host(Some(Arc::new(Leaves("unused")))).await;
    let factory = host.producer_factory();
    let (claims, addresses) = (BTreeMap::new(), StatedAddresses::default());
    let connect = factory.connect(host.root.path(), "opencode", &claims, &addresses);
    let mut producer = connect.await.unwrap();
    producer.end_session("a session").await.unwrap();
    let late = producer.start("a session", "", "a prompt", "anthropic/model");
    let refused = late.await.expect_err("the session has ended");
    assert_eq!(refused.code(), Some("host.session_deleted"), "{refused:?}");
    let supervisor = host.supervisor.clone().expect("a model host");
    assert_eq!(supervisor.metrics().live_runs, 0);
    let other = producer.start("another session", "", "a prompt", "anthropic/model");
    other.await.expect("the end is that session's alone");
    drop(producer);
    host.end().await;
}

/// A daemon that is started again has its host started again with it. The model of a run at the first one is told to end with it, and the second one, on the same data, has no such run: the daemon finds nothing to take up again, and nothing goes on without a limit.
#[tokio::test(flavor = "current_thread")]
async fn a_restart_ends_each_run_of_the_host_and_the_next_host_knows_none() {
    let first = TestHost::start_host(Some(Arc::new(Leaves("the run was told to end")))).await;
    let (claims, addresses) = (BTreeMap::new(), StatedAddresses::default());
    let factory = first.producer_factory();
    let connect = factory.connect(first.root.path(), "opencode", &claims, &addresses);
    let mut producer = connect.await.unwrap();
    let run = producer.start("a session", "", "a prompt", "anthropic/model");
    let run = run.await.unwrap().run_id;
    let supervisor = first.supervisor.clone().expect("a model host");
    while supervisor.metrics().free_backend_permits == 8 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    drop(producer);
    // The host ends once the model's task has, and that ends by its cancel alone.
    let root = first.end_and_keep_root().await;
    assert_eq!(supervisor.metrics().live_runs, 0);

    let second = TestHost::start_on(root, Some(Arc::new(Leaves("unused")))).await;
    let factory = second.producer_factory();
    let connect = factory.connect(second.root.path(), "opencode", &claims, &addresses);
    let mut producer = connect.await.unwrap();
    producer.bind_session("a session").await.unwrap();
    let found = producer.status(&run).await.unwrap();
    assert!(matches!(found, RunState::Missing { .. }), "{found:?}");
    drop(producer);
    second.end().await;
}

/// A model that ends with its cancel and leaves what its words say.
struct Leaves(&'static str);

impl LlmExecutionBackend for Leaves {
    fn execute(&self, _: BackendRequest, _: EventSink, cancel: CancellationToken) -> BackendFuture {
        use host_runtime::model_execution::backend::{BackendError, ErrorClass};
        let error = BackendError {
            class: ErrorClass::Permanent,
            message: self.0.to_owned(),
            retry_after_secs: None,
            provider_code: None,
        };
        let unproven = self.0 == UNPROVEN;
        Box::pin(async move {
            cancel.cancelled().await;
            match unproven {
                true => BackendTerminal::FailedUnresolved(error),
                false => BackendTerminal::Failed(error),
            }
        })
    }
}

const UNPROVEN: &str = "process group teardown was not confirmed";

/// A run that left a file or a record on the disk is over, so its cancel is confirmed and the next model can be asked. One whose process cannot be shown to have ended is not.
#[tokio::test(flavor = "current_thread")]
async fn a_cancel_is_confirmed_once_the_runs_work_is_over_whatever_it_left() {
    for (words, confirmed) in [
        (
            "pi run stopped; additionally sensitive temp cleanup failed (PermissionDenied)",
            true,
        ),
        (
            "pi backend could not remove its crash-ownership record",
            true,
        ),
        (UNPROVEN, false),
    ] {
        let host = TestHost::start_host(Some(Arc::new(Leaves(words)))).await;
        let factory = host.producer_factory();
        let (claims, addresses) = (BTreeMap::new(), StatedAddresses::default());
        let connect = factory.connect(host.root.path(), "opencode", &claims, &addresses);
        let mut producer = connect.await.unwrap();
        let run = producer.start("a session", "", "a prompt", "anthropic/model");
        let run = run.await.unwrap().run_id;
        // It works once it has the place that it was queued for.
        let supervisor = host.supervisor.clone().expect("a model host");
        while supervisor.metrics().free_backend_permits == 8 {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let ended = producer.cancel(&run).await;
        assert_eq!(ended.is_ok(), confirmed, "{words}: {ended:?}");
        drop(producer);
        // A host that cannot show the end of a run reports its own end as unclean.
        host.stop.cancel();
        let _ = host.host.await.unwrap();
    }
}

/// The connection cannot be had while another run dials it or closes it. A run waits for that no longer than a connect
/// takes, and fails as one that has sent nothing.
#[tokio::test(start_paused = true)]
async fn a_run_that_gets_no_connection_in_time_has_sent_nothing() {
    let own = OwnConnection::new("/unused");
    let _held = own.0.standing.lock().await;
    let begun = tokio::time::Instant::now();
    let asked = tokio::time::timeout(READY, own.take_part()).await;
    let refused = asked.expect("it gives up by itself").err();
    let refused = refused.expect("no connection stands");
    let waited = begun.elapsed();
    assert!(
        (CLIENT_HANDSHAKE_TIMEOUT..CLIENT_HANDSHAKE_TIMEOUT * 2).contains(&waited),
        "{waited:?}"
    );
    assert_eq!(
        refused.send_outcome(),
        Some(HistorySummarizerSendOutcome::NotSent)
    );
}
