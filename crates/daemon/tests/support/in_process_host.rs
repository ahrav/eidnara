//! A host-runtime host in the test process that routes to one `KernelDaemon`, and a client with one route
//! open on the daemon's bound project.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use host_runtime::ring_transport::PublishHook;
use host_runtime::{
    BindOutcome, Client, ClientRoute, CompositeComponent, HealthReport, HostConfig, HostHandler,
    HostInit, InitError, ManifestSnapshot, RequestCtx, RequestOutcome, ResourceDeclaration,
    RouteHandle, RouteIdentity, RouteTarget, TargetKind,
};
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

use super::kernel_daemon::{KernelDaemon, SESSION};

struct Hosted {
    daemon: Arc<KernelDaemon>,
    activated: Mutex<Option<oneshot::Sender<()>>>,
}

impl HostHandler for Hosted {
    fn manifests(&self) -> Vec<ManifestSnapshot> {
        vec![CompositeComponent::manifest(self.daemon.handler())]
    }

    fn resource_declarations(&self) -> Vec<ResourceDeclaration> {
        vec![CompositeComponent::resources(self.daemon.handler())]
    }

    async fn initialize(&self, _init: HostInit) -> Result<(), InitError> {
        Ok(())
    }

    async fn activate(&self) -> Result<(), InitError> {
        if let Some(sender) = self.activated.lock().unwrap().take() {
            let _ = sender.send(());
        }
        Ok(())
    }

    async fn bind(
        &self,
        route: RouteHandle,
        _target: RouteTarget,
        identity: RouteIdentity,
    ) -> BindOutcome {
        CompositeComponent::bind(self.daemon.handler(), route, identity).await
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        CompositeComponent::handle(self.daemon.handler(), ctx).await
    }

    async fn route_gone(&self, route: RouteHandle) {
        CompositeComponent::route_gone(self.daemon.handler(), route).await;
    }

    async fn health(&self) -> HealthReport {
        CompositeComponent::health(self.daemon.handler()).await
    }

    async fn shutdown(&self) {}
}

pub struct Host {
    pub client: Client,
    pub route: ClientRoute,
    join: tokio::task::JoinHandle<Result<(), host_runtime::HostError>>,
    stop: CancellationToken,
    _dir: tempfile::TempDir,
}

pub async fn watchdog<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(30), future)
        .await
        .expect("the operation finishes before the watchdog")
}

impl Host {
    /// Starts the host with `hook` called at each frame it publishes, and opens the client's route.
    pub async fn start(daemon: Arc<KernelDaemon>, hook: Option<PublishHook>) -> Self {
        Self::start_as(daemon, hook, "test").await
    }

    /// [`Self::start`] with the client's route bound for `harness`.
    pub async fn start_as(
        daemon: Arc<KernelDaemon>,
        hook: Option<PublishHook>,
        harness: &str,
    ) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (activated, ready) = oneshot::channel();
        let project = daemon.project().to_owned();
        let module_id = CompositeComponent::manifest(daemon.handler()).module_id;
        let hosted = Hosted {
            daemon,
            activated: Mutex::new(Some(activated)),
        };
        let mut config = HostConfig {
            data_dir: Some(dir.path().join("host")),
            ..HostConfig::default()
        };
        config.limits.max_resident_bytes = u64::from(u32::MAX);
        config.timing.route_close_budget = Duration::from_secs(5);
        config.timing.shutdown_deadline = Duration::from_secs(10);
        let publication = host_runtime::runtime_dir_path(config.data_dir.as_deref())
            .unwrap()
            .join(host_runtime::CONNECTION_FILE_NAME);
        let stop = CancellationToken::new();
        let mut join = tokio::spawn(host_runtime::run_with_publish_hook(
            hosted,
            config,
            stop.clone(),
            hook,
        ));
        watchdog(async {
            tokio::select! {
                result = ready => {
                    if result.is_err() {
                        panic!("the host stopped before activation: {:?}", (&mut join).await);
                    }
                }
                result = &mut join => panic!("the host stopped before activation: {result:?}"),
            }
        })
        .await;
        let client = watchdog(Client::connect(publication)).await.unwrap();
        let route = watchdog(client.open_route(
            RouteTarget {
                module_id,
                kind: TargetKind::ToolProvider,
            },
            RouteIdentity {
                project_root: project,
                harness: harness.to_owned(),
                session: SESSION.to_owned(),
                consumer_module_id: None,
                consumer_launch_nonce: None,
                consumer_capabilities: Vec::new(),
                admission_facts: None,
                credential_fingerprints: Default::default(),
            },
        ))
        .await
        .unwrap();
        Self {
            client,
            route,
            join,
            stop,
            _dir: dir,
        }
    }

    pub async fn stop(self) {
        watchdog(self.client.close()).await.unwrap();
        self.stop.cancel();
        watchdog(self.join)
            .await
            .unwrap()
            .expect("the host stops cleanly");
    }
}
