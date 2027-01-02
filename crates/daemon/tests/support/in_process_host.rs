//! A host-runtime host in the test process: one that routes to one `KernelDaemon`, with a client whose route is open
//! on the daemon's bound project, or one over a `daemon::Handler` that a stop shuts down as the shipped daemon's.

use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use host_runtime::ring_transport::PublishHook;
use host_runtime::{
    BindOutcome, Client, ClientRoute, CompositeComponent, ConnectionPlace, HealthReport,
    HostConfig, HostHandler, HostInit, InitError, LifecycleState, ManifestSnapshot, RequestCtx,
    RequestOutcome, ResourceDeclaration, RouteDifferences, RouteHandle, RouteIdentity, RouteTarget,
    TargetKind,
};
use tokio::sync::oneshot;
use tokio_util::sync::CancellationToken;

use super::kernel_daemon::{KernelDaemon, SESSION};
use super::memory_reviewer_gate::NoPublicModel;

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

    async fn bind_compared(
        &self,
        route: RouteHandle,
        _target: RouteTarget,
        identity: RouteIdentity,
        place: ConnectionPlace,
    ) -> (BindOutcome, Option<RouteDifferences>) {
        let handler = self.daemon.handler();
        let bound = CompositeComponent::bind_compared(handler, route, identity, place, || None);
        (bound.await, None)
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
    /// The host's publication, for a client of the test's own.
    pub connection_file: PathBuf,
    join: tokio::task::JoinHandle<Result<(), host_runtime::HostError>>,
    stop: CancellationToken,
    _dir: tempfile::TempDir,
}

/// A host over `handler` in this process, its data root at `root` and its stores under it, once its record reads
/// `running`. Its shutdown runs the handler's, as the shipped daemon's does.
pub async fn start_host(
    root: &Path,
    handler: daemon::Handler,
    stop: CancellationToken,
) -> tokio::task::JoinHandle<Result<(), host_runtime::HostError>> {
    use host_runtime::local_embeddings::LocalEmbeddingsComponent;
    use host_runtime::model_execution::ModelExecutionComponent;
    use host_runtime::model_execution::subprocess::group_registry::StateRoot;
    let managed = host_runtime::managed_dir_path(Some(root)).unwrap();
    std::fs::create_dir_all(&managed).unwrap();
    let owner_only = std::fs::Permissions::from_mode(0o700);
    std::fs::set_permissions(&managed, owner_only).unwrap();
    let composite = host_runtime::StaticComposite::new(
        handler,
        LocalEmbeddingsComponent::unsupported("no lane"),
        ModelExecutionComponent::new(
            Arc::new(NoPublicModel),
            StateRoot::resolve(Some(root)).unwrap(),
        ),
    )
    .unwrap();
    let descriptor = daemon::managed_store_descriptor(root).unwrap();
    let mut config = HostConfig {
        data_dir: Some(root.to_path_buf()),
        init: HostInit {
            host_capabilities: Vec::new(),
            storage: Some(serde_json::to_value(descriptor).unwrap()),
        },
        ..HostConfig::default()
    };
    config.limits.max_resident_bytes = u64::from(u32::MAX);
    let host = tokio::spawn(host_runtime::run(composite, config, stop));
    watchdog(async {
        while lifecycle_state(root) != LifecycleState::Running {
            assert!(!host.is_finished(), "the host starts");
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await;
    host
}

/// What `stop` and `status` read of the host at `root`.
pub fn lifecycle_state(root: &Path) -> LifecycleState {
    host_runtime::probe_lifecycle(Some(root), &host_runtime::ProbeFreshness::default())
        .unwrap()
        .state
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
        let client = watchdog(Client::connect(&publication)).await.unwrap();
        let route = watchdog(client.open_route(
            RouteTarget {
                module_id,
                kind: TargetKind::ToolProvider,
            },
            RouteIdentity {
                project_root: project,
                harness: harness.to_owned(),
                session: SESSION.to_owned(),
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
        Self {
            client,
            route,
            connection_file: publication,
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
