//! The real build's provider with a way to state a caution and a hide, which `BuildProvider` refuses, since the build's
//! seeding mode files neither. This one files the product's own event on the memory: a disposition of `kernel.commit`,
//! sent on a plugin's route of the daemon that the provider started. It hands on the calls of version 1 alone.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, route_identity};
use host_runtime::{Client, RequestOptions, RouteTarget, TargetKind};
use portable_conformance::{
    BuildProvider, Caution, Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored,
};
use portable_contract::{
    BindAnswer, BindRequest, FindAnswer, FindRequest, ReadAnswer, ReadRequest,
};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

/// A real build's provider that states a caution and a hide itself, of a memory whose workspace is no existing project.
pub struct Stating {
    inner: BuildProvider,
    /// The publication of the daemon under the provider's data root.
    connection_file: PathBuf,
    /// The project root under which the memory of each key stands.
    roots: HashMap<String, PathBuf>,
    /// The events sent so far in the run, each under a request id of its own.
    sent: usize,
}

fn failed(what: &str, cause: impl std::fmt::Debug) -> ProviderError {
    ProviderError(format!("{what}: {cause:?}"))
}

impl Stating {
    /// `inner` over the data root at `data_root`, its real path.
    pub fn new(inner: BuildProvider, data_root: &Path) -> Self {
        let runtime_dir = host_runtime::runtime_dir_path(Some(data_root));
        let runtime_dir = runtime_dir.expect("the daemon's runtime directory");
        Self {
            inner,
            connection_file: runtime_dir.join(host_runtime::CONNECTION_FILE_NAME),
            roots: HashMap::new(),
            sent: 0,
        }
    }

    pub fn stop(&mut self) -> Result<(), ProviderError> {
        self.inner.stop()
    }

    /// Sends `event` once, on the latest record under `key`, whatever revision the statement names. Fails unless the
    /// answer is available and holds the mark `word`, not denied: an available answer also holds a mark that the daemon
    /// denied.
    fn file(&mut self, key: &str, event: &str, word: &str) -> Result<(), ProviderError> {
        let stored = (self.inner.head_object_id(key)).zip(self.roots.get(key));
        let (object_id, root) = stored.ok_or_else(|| failed("no memory under the key", key))?;
        self.sent += 1;
        let mut operation = json!({"op": "disposition", "object_id": object_id, "event": event});
        if event != "mark_stale" {
            let git_object_id = "0123456789".repeat(4);
            operation["evidence_ref"] =
                json!({"path": "src/lib.rs", "git_object_id": git_object_id});
        }
        let (session, sent_as) = ("plugin-session", format!("stated-{}", self.sent));
        let request = commit_request(root, session, &sent_as, vec![operation], vec![]);
        let exchange = async {
            // A connect that fails sends no event, so it is made again for up to ten seconds.
            let deadline = Instant::now() + Duration::from_secs(10);
            let client = loop {
                match Client::connect(&self.connection_file).await {
                    Err(_) if Instant::now() < deadline => {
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
            let options = RequestOptions {
                timeout: Duration::from_secs(30),
                ..RequestOptions::default()
            };
            let body = request.to_string().into_bytes();
            let response = client.request(route, body, options).await;
            response.map_err(|cause| failed("an event's commit", cause))
        };
        let runtime = tokio::runtime::Runtime::new();
        let runtime = runtime.map_err(|cause| failed("a runtime", cause))?;
        let response = runtime.block_on(exchange)?;
        let answer = serde_json::from_slice::<Value>(&response.body);
        let answer = answer.map_err(|cause| failed("an event's answer", cause))?;
        let mark = &answer["dispositions"][0];
        let is_filed = answer["state"]["kind"] == "available"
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
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        let (key, event, word) = match statement {
            Statement::Caution { key, caution, .. } => match caution {
                Caution::Outdated => (key, "mark_stale", "stale"),
                Caution::Disputed => (key, "mark_disputed", "disputed"),
            },
            Statement::Hide { key, .. } => (key, "contradict", "contradicted"),
            _ => {
                let stored = self.inner.seed(statement)?;
                if let (Statement::Put { workspace, .. }, Some(stored)) = (statement, &stored) {
                    let root = unmapped_root(workspace);
                    self.roots.insert(stored.key.clone(), root);
                }
                return Ok(stored);
            }
        };
        self.file(key, event, word).map(|()| None)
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
