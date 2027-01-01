//! The real build's provider with a way to state a caution and a hide, which `BuildProvider` refuses, since the build's
//! seeding mode files neither. This one files the product's own event on the memory: a disposition of `kernel.commit`,
//! sent on a plugin's route of the daemon that the provider started. It hands on the calls of version 1 alone.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, route_identity};
use host_runtime::{Client, ConnectionInfo, RequestOptions, RouteTarget, TargetKind};
use portable_conformance::{
    BuildProvider, Caution, Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored,
};
use portable_contract::{
    BindAnswer, BindRequest, FindAnswer, FindRequest, ReadAnswer, ReadRequest,
};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::Build;

/// A real build's provider that states a caution and a hide itself, of a memory that every principal of its workspace
/// reads and whose workspace is no existing project. It refuses the mark of any other ahead of a connect.
pub struct Stating {
    inner: BuildProvider,
    /// The publication of the daemon under the provider's data root.
    connection_file: PathBuf,
    /// The project root under which the memory of each key stands, for each memory that this provider marks.
    roots: HashMap<String, PathBuf>,
    /// The workspaces of the open case that are existing projects.
    projects: HashSet<String>,
    /// The marks tried so far in the run, which gives the request of each an id of its own.
    sent: usize,
}

fn failed(what: &str, cause: impl std::fmt::Debug) -> ProviderError {
    ProviderError(format!("{what}: {cause:?}"))
}

impl Stating {
    /// Over the provider of `build` and the publication under its data root.
    pub fn new(build: &Build) -> Self {
        let runtime_dir = host_runtime::runtime_dir_path(Some(&build.data_root()));
        let runtime_dir = runtime_dir.expect("the daemon's runtime directory");
        Self {
            inner: build.provider(),
            connection_file: runtime_dir.join(host_runtime::CONNECTION_FILE_NAME),
            roots: HashMap::new(),
            projects: HashSet::new(),
            sent: 0,
        }
    }

    pub fn stop(&mut self) -> Result<(), ProviderError> {
        self.inner.stop()
    }

    /// Sends `event` once, on the record stored under the pair of `key` and `revision`. Fails unless the answer is
    /// available, was not replayed and holds the mark `word` of that record, not denied: an available answer also holds a
    /// mark that the daemon denied.
    fn file(
        &mut self,
        (key, revision): (&str, u64),
        event: &str,
        word: &str,
    ) -> Result<(), ProviderError> {
        let object_id = self.inner.head_object_id(key, revision)?;
        let unmarked = "no mark is stated of an existing project's memory or of a principal's own";
        let root = (self.roots.get(key)).ok_or_else(|| failed(unmarked, key))?;
        self.sent += 1;
        let mut operation = json!({"op": "disposition", "object_id": object_id, "event": event});
        if event != "mark_stale" {
            let git_object_id = "0123456789".repeat(4);
            operation["evidence_ref"] =
                json!({"path": "src/lib.rs", "git_object_id": git_object_id});
        }
        let (session, sent_as) = ("plugin-session", format!("stated-{}", self.sent));
        let request = commit_request(root, session, &sent_as, vec![operation], vec![]);
        let socket = self.connection_file.with_file_name("setup.sock");
        let exchange = async {
            // A connect that fails sends no event, so it is made again while ten seconds have not passed. A publication that
            // names another directory's socket leads to another root's daemon: it is not dialed, by the gateway's own rule.
            let deadline = Instant::now() + Duration::from_secs(10);
            let client = loop {
                let own = |publication: &ConnectionInfo| {
                    Path::new(&publication.setup_socket) == socket.as_path()
                };
                match Client::connect_accepting(&self.connection_file, own).await {
                    Err(cause)
                        if cause.code() != "discovery_rejected" && Instant::now() < deadline =>
                    {
                        tokio::time::sleep(Duration::from_millis(20)).await;
                    }
                    client => break client,
                }
            };
            let client = client.map_err(|cause| failed("a plugin's connection", cause))?;
            let target = RouteTarget {
                module_id: "context".to_owned(),
                kind: TargetKind::ToolProvider,
            };
            let identity = route_identity(root, "opencode", session);
            let route = client.open_route(target, identity).await;
            let route = route.map_err(|cause| failed("a plugin's route", cause))?;
            let body = request.to_string().into_bytes();
            let response = client.request(route, body, RequestOptions::default());
            let response = response.await;
            response.map_err(|cause| failed("an event's commit", cause))
        };
        let mut runtime = tokio::runtime::Builder::new_current_thread();
        let runtime = runtime.enable_all().build();
        let runtime = runtime.map_err(|cause| failed("a runtime", cause))?;
        let response = runtime.block_on(exchange);
        // A drop of the runtime waits for a read of the publication that outlived its connect's deadline.
        runtime.shutdown_background();
        let answer = serde_json::from_slice::<Value>(&response?.body);
        let answer = answer.map_err(|cause| failed("an event's answer", cause))?;
        let mark = &answer["dispositions"][0];
        let is_filed = answer["state"]["kind"] == "available"
            && answer["receipt"]["replayed"] == false
            && mark["object_id"] == object_id
            && mark["disposition"] == word
            && mark["denied"] == false;
        is_filed.then_some(()).ok_or_else(|| failed(event, answer))
    }
}

impl Provider for Stating {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn passed_over(&self) -> Vec<String> {
        self.inner.passed_over()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.roots.clear();
        self.projects.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let (key, revision, event, word) = match statement {
            Statement::Caution {
                key,
                revision,
                caution,
            } => match caution {
                Caution::Outdated => (key, revision, "mark_stale", "stale"),
                Caution::Disputed => (key, revision, "mark_disputed", "disputed"),
            },
            Statement::Hide { key, revision } => (key, revision, "contradict", "contradicted"),
            _ => {
                let stored = self.inner.seed(statement)?;
                match (statement, &stored) {
                    (
                        Statement::Workspace {
                            workspace,
                            existing_project: true,
                            ..
                        },
                        _,
                    ) => {
                        self.projects.insert(workspace.clone());
                    }
                    (Statement::Put { workspace, memory }, Some(stored))
                        if !memory.own && !self.projects.contains(workspace) =>
                    {
                        let root = unmapped_root(workspace);
                        self.roots.insert(stored.key.clone(), root);
                    }
                    _ => {}
                }
                return Ok(stored);
            }
        };
        self.file((key, *revision), event, word).map(|()| None)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.inner.bind(gateway, request)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        self.inner.find(gateway, request)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.inner.read(gateway, request)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }
}
