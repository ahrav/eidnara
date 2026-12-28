//! What the runs on the shared connection leave behind them, at a host that counts the routes that stand.

use std::sync::atomic::AtomicUsize;
use std::task::Poll;

use host_runtime::{
    BindOutcome, HealthReport, HealthStatus, HostConfig, HostError, HostHandler, HostInit,
    InitError, ManifestSnapshot, RequestCtx, RequestOutcome,
};

use super::*;

const READY: Duration = Duration::from_secs(30);

/// The routes that stand, and what each one that was opened states of its harness's addresses.
struct Routes(Arc<AtomicUsize>, Arc<Mutex<Vec<StatedAddresses>>>);

impl HostHandler for Routes {
    fn manifests(&self) -> Vec<ManifestSnapshot> {
        vec![ManifestSnapshot {
            module_id: DEFAULT_RUNNER_MODULE_ID.to_owned(),
            module_version: "0.1.0-test".to_owned(),
            // No host starts without a tool provider.
            provides: vec![
                json!({"role": "management_surface"}),
                json!({"role": "tool_provider", "tools": []}),
            ],
            control_ops: Vec::new(),
        }]
    }

    async fn initialize(&self, _init: HostInit) -> Result<(), InitError> {
        Ok(())
    }

    async fn bind(
        &self,
        _route: RouteHandle,
        _target: RouteTarget,
        identity: RouteIdentity,
    ) -> BindOutcome {
        let stated = StatedAddresses(identity.provider_addresses);
        self.1.lock().unwrap().push(stated);
        self.0.fetch_add(1, Ordering::SeqCst);
        BindOutcome::Accept
    }

    async fn handle(&self, _ctx: RequestCtx) -> RequestOutcome {
        RequestOutcome::error("unsupported", "the test host runs no model")
    }

    async fn route_gone(&self, _route: RouteHandle) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }

    async fn health(&self) -> HealthReport {
        HealthReport {
            status: HealthStatus::Ok,
            detail: None,
            metrics: None,
        }
    }

    async fn shutdown(&self) {}
}

struct TestHost {
    root: tempfile::TempDir,
    routes: Arc<AtomicUsize>,
    stated: Arc<Mutex<Vec<StatedAddresses>>>,
    own: OwnConnection,
    stop: CancellationToken,
    host: JoinHandle<Result<(), HostError>>,
}

impl TestHost {
    async fn start() -> Self {
        let root = tempfile::tempdir().unwrap();
        let routes = Arc::new(AtomicUsize::new(0));
        let stated = Arc::default();
        let config = HostConfig {
            data_dir: Some(root.path().to_owned()),
            ..HostConfig::default()
        };
        let stop = CancellationToken::new();
        let handler = Routes(Arc::clone(&routes), Arc::clone(&stated));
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

    async fn end(self) {
        self.stop.cancel();
        self.host.await.unwrap().unwrap();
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
