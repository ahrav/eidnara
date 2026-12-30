//! The real build's provider with a caution and a hide, which the build's seeding mode cannot state: each is filed as the
//! product's own event, a disposition of `kernel.commit`, through a plugin's route on the daemon that the provider started.
//! It hands on the calls of version 1 alone, and its Bind lists what the build lists.

use std::collections::HashMap;
use std::path::PathBuf;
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

use super::Build;

/// The git object id that the evidence of a dispute names.
const EVIDENCE_OID: &str = "0123456789abcdef0123456789abcdef01234567";

/// The host session of the plugin's routes.
const SESSION: &str = "plugin-session";

pub struct Stating {
    inner: BuildProvider,
    /// The publication of the daemon under the provider's data root.
    connection_file: PathBuf,
    runtime: tokio::runtime::Runtime,
    /// The workspace of the memory that each key names.
    workspaces: HashMap<String, String>,
    /// The events filed so far in the run, which number their operation keys.
    filed: usize,
}

fn failed(what: &str, error: impl std::fmt::Debug) -> ProviderError {
    ProviderError(format!("{what}: {error:?}"))
}

impl Stating {
    /// The provider of `build`, whose events go to the daemon under the same data root.
    pub fn new(build: &Build) -> Self {
        let directory = host_runtime::runtime_dir_path(Some(&build.data_root()));
        let directory = directory.expect("a runtime directory");
        Self {
            inner: build.provider(),
            connection_file: directory.join(host_runtime::CONNECTION_FILE_NAME),
            runtime: tokio::runtime::Runtime::new().expect("a runtime"),
            workspaces: HashMap::new(),
            filed: 0,
        }
    }

    pub fn stop(&mut self) -> Result<(), ProviderError> {
        self.inner.stop()
    }

    /// Files `event` on the latest record under `key`, and fails unless the daemon answers that this request, and no earlier
    /// one, gave the record the mark `word`. The connect alone is made again, for up to ten seconds, since a busy daemon can
    /// miss one; the event is sent once. The memory's workspace maps no existing project, as in each case file that states a
    /// caution or a hide.
    fn file(&mut self, key: &str, event: &str, word: &str) -> Result<(), ProviderError> {
        let none = || ProviderError("no memory is stored under that key".to_owned());
        let record = self.inner.latest_object_id(key).ok_or_else(none)?;
        let mut operation = json!({"op": "disposition", "object_id": record, "event": event});
        if matches!(event, "mark_disputed" | "contradict") {
            operation["evidence_ref"] =
                json!({"path": "src/lib.rs", "git_object_id": EVIDENCE_OID});
        }
        let root = unmapped_root(self.workspaces.get(key).ok_or_else(none)?);
        self.filed += 1;
        let operation_key = format!("stated-{}", self.filed);
        let request = commit_request(&root, SESSION, &operation_key, vec![operation], vec![]);
        let body = serde_json::to_vec(&request).expect("the request encodes");
        let answer: Value = self.runtime.block_on(async {
            let deadline = Instant::now() + Duration::from_secs(10);
            let client = loop {
                let client = Client::connect(&self.connection_file).await;
                if client.is_ok() || Instant::now() >= deadline {
                    break client;
                }
                tokio::time::sleep(Duration::from_millis(20)).await;
            };
            let client = client.map_err(|error| failed("a plugin's connection", error))?;
            let target = RouteTarget {
                module_id: "context".to_owned(),
                kind: TargetKind::ToolProvider,
            };
            let route = client.open_route(target, route_identity(&root, "opencode", SESSION));
            let route = route
                .await
                .map_err(|error| failed("a plugin's route", error))?;
            let answer = client.request(route, body, RequestOptions::default()).await;
            let answer = answer.map_err(|error| failed("a disposition's commit", error))?;
            serde_json::from_slice(&answer.body)
                .map_err(|error| failed("a disposition's answer", error))
        })?;
        let mark = &answer["dispositions"][0];
        let is_filed = answer["state"]["kind"] == "available"
            && answer["receipt"]["replayed"] == false
            && mark["object_id"] == record
            && mark["event"] == event
            && mark["disposition"] == word
            && mark["denied"] == false;
        is_filed
            .then_some(())
            .ok_or_else(|| failed("a disposition", answer))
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
        self.workspaces.clear();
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
                    (self.workspaces).insert(stored.key.clone(), workspace.clone());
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
