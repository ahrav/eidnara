//! One daemon under a data root of its own with the test's client, and the directories that the plays of one schedule
//! share.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::route_identity;
use host_runtime::{Client, ClientRoute, RouteTarget, TargetKind};
use portable_gateway::GatewayConfig;

use super::support::direct_host::{FixtureProcess, Launch, wait_for_store};
use super::support::gateway_process::private_dir;
use super::support::held_calls::Scene;

/// The directories that the plays of one schedule share, so that a mapped project has one identity in each play: a home
/// that holds nothing, the project that the readiness check opens, and the two tenants' projects, two directories of
/// one name.
pub struct Dirs {
    scratch: tempfile::TempDir,
    pub home: PathBuf,
    pub readiness: PathBuf,
    pub projects: [PathBuf; 2],
}

impl Dirs {
    pub fn new() -> Self {
        let scratch = private_dir();
        let base = std::fs::canonicalize(scratch.path()).expect("the scratch directory resolves");
        let home = base.join("home");
        std::fs::create_dir(&home).expect("a home directory");
        let project = |parent: &str| {
            let root = base.join(parent).join("app");
            std::fs::create_dir_all(root.join(".git")).expect("a project");
            root
        };
        Self {
            home,
            readiness: project("readiness"),
            projects: [project("a"), project("b")],
            scratch,
        }
    }

    /// Every entry below the shared directories, by its path: a play that wrote there would reach the next play.
    pub fn entries(&self) -> Vec<PathBuf> {
        let mut found = Vec::new();
        let mut open = vec![self.scratch.path().to_path_buf()];
        while let Some(directory) = open.pop() {
            for entry in std::fs::read_dir(&directory).expect("a shared directory lists") {
                let path = entry.expect("an entry").path();
                if path.is_dir() {
                    open.push(path.clone());
                }
                found.push(path);
            }
        }
        found.sort();
        found
    }
}

/// One fixture daemon under a data root of its own, and a client of the test's own, which holds one of the connections
/// the daemon admits. Its user tier names a model, without which capture issues no lease.
pub struct Site {
    daemon: Option<FixtureProcess>,
    /// With `NEIGHBOUR_DAEMON=build` in the environment: a daemon that this crate's `eidnara-host start` starts with a
    /// development payload, as the isolation target's real-build switch starts one, in place of the fixture daemon.
    scene: Option<Scene>,
    _state: tempfile::TempDir,
    tier: tempfile::TempDir,
    pub root: PathBuf,
    pub client: Option<Client>,
}

impl Site {
    pub async fn start(dirs: &Dirs) -> Self {
        let state = private_dir();
        let build = std::env::var("NEIGHBOUR_DAEMON").is_ok_and(|word| word == "build");
        let scene = build.then(Scene::new);
        let root = scene.as_ref().map_or_else(
            || std::fs::canonicalize(state.path()).expect("the state root resolves"),
            Scene::data_root,
        );
        let tier = private_dir();
        let user = tier.path().join("eidnara");
        std::fs::create_dir(&user).expect("the user tier's directory");
        let config = r#"{"history_summarizer":{"model":"test/model"}}"#;
        std::fs::write(user.join("eidnara.jsonc"), config).expect("the user tier");
        let mut site = Self {
            daemon: None,
            scene,
            _state: state,
            tier,
            root,
            client: None,
        };
        site.up(dirs).await;
        site
    }

    /// Starts the daemon under the root, connects the test's client and waits until the stores are open.
    async fn up(&mut self, dirs: &Dirs) {
        if let Some(scene) = &self.scene {
            let payload = scene.scratch.path().join("payload");
            let payload = payload.to_str().expect("a UTF-8 path");
            let mut start = scene.command(&["start", "--payload-dir", payload]);
            start.env("XDG_CONFIG_HOME", self.tier.path());
            let output = start.stdin(std::process::Stdio::null()).output();
            let output = output.expect("the start command runs");
            let started: serde_json::Value =
                serde_json::from_slice(&output.stdout).unwrap_or_default();
            assert_eq!(
                started["state"],
                "running",
                "{started}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        } else {
            let log = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(self.root.join("daemon.log"));
            let log = log.expect("the daemon's log");
            let launch = Launch::at(self.root.clone()).config_home(self.tier.path());
            self.daemon = Some(launch.stderr(log.into()).start());
        }
        let client = Client::connect(self.connection_file()).await;
        let client = client.expect("the test's client connects");
        let route = open_route(&client, &dirs.readiness, "opencode", "readiness", None).await;
        wait_for_store(&client, route, "readiness").await;
        client
            .close_route(route)
            .await
            .expect("the readiness route closes");
        self.client = Some(client);
    }

    /// Stops the daemon as its operator does and starts it again under the same root. No gateway runs meanwhile.
    pub async fn restart(&mut self, dirs: &Dirs) {
        if let Some(client) = self.client.take() {
            let _ = client.close().await;
        }
        if let Some(daemon) = self.daemon.take() {
            daemon.shutdown();
        }
        if let Some(scene) = &self.scene {
            let stopped = scene.lifecycle(&["stop"]);
            assert_eq!(stopped["state"], "stopped", "{stopped}");
        }
        self.up(dirs).await;
    }

    /// A handle on a data root whose daemon another thread's site runs: it starts and stops nothing and has no client.
    pub fn attached(root: PathBuf) -> Self {
        Self {
            daemon: None,
            scene: None,
            _state: private_dir(),
            tier: private_dir(),
            root,
            client: None,
        }
    }

    pub fn connection_file(&self) -> PathBuf {
        host_runtime::runtime_dir_path(Some(&self.root))
            .expect("the runtime directory's path")
            .join(host_runtime::CONNECTION_FILE_NAME)
    }

    pub fn config(&self, dirs: &Dirs) -> GatewayConfig {
        self.config_at(&dirs.home)
    }

    /// The configuration of a gateway of the library under this data root, with `home` as its home directory.
    pub fn config_at(&self, home: &Path) -> GatewayConfig {
        GatewayConfig::new(self.connection_file())
            .with_home(Some(home.to_path_buf()))
            .with_reserved_probe(home.join("no-reserved-path"))
    }

    pub fn client(&self) -> &Client {
        self.client.as_ref().expect("the test's client")
    }

    /// The connections that count against the daemon's bound, as the isolation target counts them.
    async fn live(&self) -> u64 {
        let status = self.client().host_status().await.expect("host.status");
        let count = |member: &str| {
            status.shared_memory[member]["completed"]
                .as_u64()
                .expect("host.status counts connections")
        };
        let charged = |bucket: &str, name: &str| {
            status.shared_memory["accounting"][bucket][name]
                .as_u64()
                .expect("host.status counts charges")
        };
        let instances =
            charged("active", "client_instances") + charged("quarantined", "client_instances");
        (count("activation") - count("reclamation"))
            .max(instances)
            .max(charged("active", "workers"))
    }

    /// Waits until the daemon holds at most `held` connections: the test's own client and the gateways that run.
    pub async fn settled(&self, held: u64) {
        if held == u64::MAX {
            return;
        }
        let deadline = Instant::now() + Duration::from_secs(20);
        while self.live().await > held {
            assert!(Instant::now() < deadline, "a connection was never released");
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
    }
}

/// A route at `root` with a plugin's harness name, which names `person` as its principal where one is given.
pub async fn open_route(
    client: &Client,
    root: &Path,
    harness: &str,
    session: &str,
    person: Option<&str>,
) -> ClientRoute {
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let mut identity = route_identity(root, harness, session);
    identity.principal = person.map(str::to_owned);
    let route = client.open_route(target, identity).await;
    route.expect("route opens")
}
