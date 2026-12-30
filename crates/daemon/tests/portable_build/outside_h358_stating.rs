//! The real-build provider with a way to state a caution and a hide: a disposition of `kernel.commit`, sent through a
//! plugin's route on the daemon that the provider started. The device of the outside seat h335's prototype
//! (`crates/daemon/tests/shared_case_matrix/stating.rs` on `eid-outside/eid-1/outside-h335-fields`), taken as it stands
//! there but for this paragraph and for one addition, so that the seat h358 can hold a version 2 binding of a real
//! build to a hidden record
//! and to a caution: the events are the product's own (`mark_stale`, `mark_disputed`, and `contradict` for a hide), and
//! the build provider's seeding mode files none of them.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use daemon::kernel_route_fixtures::{commit_request, route_identity, sha256_hex};
use host_runtime::{Client, RequestOptions, RouteTarget, TargetKind};
use portable_conformance::{
    BuildProvider, Caution, Opened, Provider, ProviderError, Quotation, Sent, SentCapture,
    Statement, StoreState, Stored,
};
use portable_contract::{
    BindAnswer, BindRequest, CaptureAnswer, EndAnswer, EndRequest, FindAnswer, FindRequest,
    LeasedWork, ReachAnswer, ReachRequest, ReadAnswer, ReadRequest, WriteAnswer, WriteRequest,
};
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

/// The git object id that the evidence of a dispute names.
const EVIDENCE_OID: &str = "0123456789abcdef0123456789abcdef01234567";

/// A real-build provider that states a caution and a hide itself.
pub struct Stating {
    inner: BuildProvider,
    /// The publication of the daemon under the provider's data root.
    connection_file: PathBuf,
    runtime: tokio::runtime::Runtime,
    /// The project root that each stated workspace's memory stands under.
    roots: HashMap<String, PathBuf>,
    /// The workspace of the memory that each key names.
    workspaces: HashMap<String, String>,
    /// The seat h358's addition: the principal whose own note each key names, in whose name the route of a disposition on
    /// it is opened, since a route of no principal does not find a principal's own record.
    owners: HashMap<String, String>,
    stated: usize,
}

fn failed(what: &str, error: impl std::fmt::Debug) -> ProviderError {
    ProviderError(format!("{what}: {error:?}"))
}

impl Stating {
    /// `inner` over the data root at `data_root`, its real path.
    pub fn new(inner: BuildProvider, data_root: &Path) -> Self {
        let runtime_dir =
            host_runtime::runtime_dir_path(Some(data_root)).expect("a runtime directory");
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .expect("a runtime");
        Self {
            inner,
            connection_file: runtime_dir.join(host_runtime::CONNECTION_FILE_NAME),
            runtime,
            roots: HashMap::new(),
            workspaces: HashMap::new(),
            owners: HashMap::new(),
            stated: 0,
        }
    }

    pub fn stop(&mut self) -> Result<(), ProviderError> {
        self.inner.stop()
    }

    /// Files `event` on the latest record under `key` and holds the answer to the mark `word`.
    fn dispose(&mut self, key: &str, event: &str, word: &str) -> Result<(), ProviderError> {
        let none = || ProviderError("no memory is stored under that key".to_owned());
        let head = self.inner.head_object_id(key).ok_or_else(none)?;
        let workspace = self.workspaces.get(key).ok_or_else(none)?;
        let owner = self.owners.get(key).cloned();
        let root = self.roots.get(workspace).ok_or_else(none)?.clone();
        self.stated += 1;
        let sent_as = format!("stated-{}", self.stated);
        let connection_file = self.connection_file.clone();
        self.runtime.block_on(async move {
            let client = Client::connect(&connection_file).await;
            let client = client.map_err(|error| failed("a plugin's connection", error))?;
            let session = "plugin-session";
            let target = RouteTarget {
                module_id: "context".to_owned(),
                kind: TargetKind::ToolProvider,
            };
            let mut identity = route_identity(&root, "opencode", session);
            identity.principal = owner;
            let route = client.open_route(target, identity).await;
            let route = route.map_err(|error| failed("a plugin's route", error))?;
            let mut operation = json!({"op": "disposition", "object_id": head, "event": event});
            if matches!(event, "mark_disputed" | "contradict") {
                operation["evidence_ref"] =
                    json!({"path": "src/lib.rs", "git_object_id": EVIDENCE_OID});
            }
            let operations = vec![operation];
            let text = serde_json::to_string(&operations).expect("the operations encode");
            let mut request = commit_request(&root, session, &sent_as, operations, vec![]);
            request["intent"]["actor"] = json!("agent:opencode");
            request["intent"]["request_digest"] = json!(sha256_hex(text.as_bytes()));
            let options = RequestOptions {
                timeout: Duration::from_secs(30),
                ..RequestOptions::default()
            };
            let body = serde_json::to_vec(&request).expect("the request encodes");
            let response = client.request(route, body, options).await;
            let response = response.map_err(|error| failed("a disposition's commit", error))?;
            let answer: Value = serde_json::from_slice(&response.body)
                .map_err(|error| failed("a disposition's answer", error))?;
            let mark = &answer["dispositions"][0];
            if answer["state"]["kind"] != "available"
                || mark["disposition"] != word
                || mark["denied"] != false
            {
                return Err(failed("a disposition", answer));
            }
            Ok(())
        })
    }
}

impl Provider for Stating {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.roots.clear();
        self.workspaces.clear();
        self.owners.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        match statement {
            Statement::Caution { key, caution, .. } => {
                let (event, word) = match caution {
                    Caution::Outdated => ("mark_stale", "stale"),
                    Caution::Disputed => ("mark_disputed", "disputed"),
                };
                self.dispose(key, event, word).map(|()| None)
            }
            Statement::Hide { key, .. } => {
                // The event that hides: `contradict`, or the one of the product's other two that
                // `SHARED_CASE_MATRIX_HIDE` names.
                let named = std::env::var("SHARED_CASE_MATRIX_HIDE");
                let (event, word) = match named.as_deref() {
                    Ok("explicit_reject") => ("explicit_reject", "rejected"),
                    Ok("quarantine") => ("quarantine", "quarantined"),
                    _ => ("contradict", "contradicted"),
                };
                self.dispose(key, event, word).map(|()| None)
            }
            _ => {
                let stored = self.inner.seed(statement)?;
                match (statement, &stored) {
                    (
                        Statement::Workspace {
                            workspace,
                            directory,
                            existing_project,
                            resolves,
                            ..
                        },
                        _,
                    ) => {
                        let mapped = directory
                            .as_ref()
                            .filter(|_| *existing_project && *resolves);
                        let root = match mapped {
                            Some(directory) => std::fs::canonicalize(directory)
                                .map_err(|error| failed("a project directory", error))?,
                            None => unmapped_root(workspace),
                        };
                        self.roots.insert(workspace.clone(), root);
                    }
                    (Statement::Put { workspace, memory }, Some(stored)) => {
                        if let (true, Some(author)) = (memory.own, &memory.author) {
                            (self.owners).insert(stored.key.clone(), author.clone());
                        }
                        (self.workspaces).insert(stored.key.clone(), workspace.clone());
                    }
                    _ => {}
                }
                Ok(stored)
            }
        }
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

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        self.inner.reach(gateway, request)
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        self.inner.end(gateway, request)
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        self.inner.write(gateway, request)
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        self.inner.capture(gateway, request)
    }

    fn infer(&mut self, work: &LeasedWork, answer: &[Quotation]) -> Result<String, ProviderError> {
        self.inner.infer(work, answer)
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

    fn bind_wait(&self) -> Duration {
        self.inner.bind_wait()
    }
}
