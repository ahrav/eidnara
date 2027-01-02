//! `KernelDaemon` starts a `Handler` on test storage with its kernel store open
//! and one route bound, and builds `kernel.*` requests.

use std::fs;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use daemon::context_capabilities::CapabilitySource;
use daemon::dispatch::PreparedOutcome;
use daemon::kernel_route_fixtures::route_identity;
use daemon::kernel_routes::KernelState;
use daemon::search_lifecycle_owner::{SearchLifecycleOwner, SliceEvent};
use daemon::{Handler, dev_descriptor_at};
use host_runtime::{
    BindOutcome, CompositeComponent, HostInit, PrimaryComponent, RouteHandle, RouteIdentity,
};
use serde_json::{Value, json};
use storage::StorageDescriptor;

pub const SESSION: &str = "stage1-session";
pub const DOMAIN: &str = "stage1-domain";

/// A `retrieval.*` or `memory_reviewer.*` request envelope for `SESSION` at `project`.
pub fn envelope(method: &str, project: &Path, body: Value) -> Value {
    let mut request = json!({
        "method": method,
        "session_id": SESSION,
        "project_root": project.to_str().unwrap(),
    });
    for (key, value) in body.as_object().unwrap() {
        request[key] = value.clone();
    }
    request
}

/// A `transform` of `SESSION` at 90% of its context limit, whose tail is long enough for the summarizer to fire: eighty user messages of 800 words each.
pub fn foldable_transform(revision: &str) -> Value {
    let messages: Vec<Value> = (1..=80)
        .map(|ordinal| {
            json!({
                "mid": format!("m{ordinal}"),
                "ordinal": ordinal,
                "ck": {
                    "role": "user",
                    "content": [{"kind": {"type": "text", "text": "word ".repeat(800)}}],
                    "meta": {"harness_id": format!("m{ordinal}")},
                },
            })
        })
        .collect();
    json!({
        "method": "transform",
        "kind": "transform",
        "boundary": null,
        "base_revision": revision,
        "serializer_profile": "owned-llmrunner",
        "session_id": SESSION,
        "render_config": "foldable",
        "usage": {"current_total_input_tokens": 90_000, "context_limit_tokens": 100_000},
        "messages": messages,
    })
}

/// A whole answer for every message of `work`'s prompt, each memory quoting its own message.
pub fn whole_answer(work: &Value) -> String {
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let decisions: Vec<Value> = prompt["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|message| {
            json!({"message_id": message["id"], "memories": [{
                "category": "PROJECT_RULES",
                "content": message["text"],
                "quote": message["text"],
                "speaker": "user",
            }]})
        })
        .collect();
    json!({"version": 1, "decisions": decisions}).to_string()
}

pub struct StartOptions {
    pub data: Option<tempfile::TempDir>,
    pub project_config: Option<Value>,
    pub harness: String,
    pub consumer_capabilities: Vec<String>,
    pub capability_source: Option<Arc<dyn CapabilitySource>>,
    /// Runs the daemon's claim-source maintenance; off by default so background publication changes no tip or count a test reads.
    pub claim_sources: bool,
    /// Loads the user tier of the process's environment into a route's configuration; off by default so a test holds whatever the invoking user's own file sets. A daemon with a `before_tier_read` loads it also where this is off.
    pub user_tier: bool,
    /// Loads the user tier under this directory into a route's configuration, in place of the environment's. A daemon with a `before_tier_read` loads the environment's all the same.
    pub config_home: Option<PathBuf>,
    /// Runs ahead of each tier read of a config load; see `Handler::with_tier_read_hook_for_test`.
    pub before_tier_read: Option<BeforeTierRead>,
    /// How long a route's open waits for its load, in place of the daemon's own bound.
    pub open_load_bound: Option<Duration>,
    /// The lane the handler embeds with, in place of a ready one over the test engine.
    pub lane: Option<host_runtime::local_embeddings::LocalEmbeddingsComponent>,
}

pub type BeforeTierRead = Box<dyn Fn(Option<&Path>) + Send + Sync>;

impl Default for StartOptions {
    fn default() -> Self {
        Self {
            data: None,
            project_config: None,
            harness: "test".to_owned(),
            consumer_capabilities: Vec::new(),
            capability_source: None,
            claim_sources: false,
            user_tier: false,
            config_home: None,
            before_tier_read: None,
            open_load_bound: None,
            lane: None,
        }
    }
}

pub struct KernelDaemon {
    /// Dropped to end what [`Self::hold_slice`] holds, and so ahead of the handler.
    held_slice: Arc<Mutex<Option<std::sync::mpsc::Sender<()>>>>,
    handler: Handler,
    /// The engine behind the handler's embedding lane, so a test can script one inference outcome.
    engine: Arc<super::embedding_fixtures::TestEngine>,
    route: RouteHandle,
    project: PathBuf,
    /// The data directory's resolved form, which the store descriptor is composed from.
    home: PathBuf,
    // Fields drop in declaration order; the directory must outlive the handler
    // that holds files inside it.
    _data: tempfile::TempDir,
}

impl KernelDaemon {
    pub async fn start() -> Self {
        Self::start_with_project_config(None).await
    }

    /// Starts the daemon with `project_config` written to the project's
    /// `.eidnara/eidnara.jsonc` before the route binds, so the binding reads it.
    pub async fn start_with_project_config(project_config: Option<Value>) -> Self {
        Self::start_in(tempfile::tempdir().unwrap(), project_config).await
    }

    /// Starts the daemon over `data`, so records written there before the start are found by it.
    pub async fn start_in(data: tempfile::TempDir, project_config: Option<Value>) -> Self {
        Self::start_with(StartOptions {
            data: Some(data),
            project_config,
            ..StartOptions::default()
        })
        .await
    }

    pub async fn start_with(options: StartOptions) -> Self {
        let data = options.data.unwrap_or_else(|| tempfile::tempdir().unwrap());
        let project_config = options.project_config;
        // A route is pinned to the resolved form of its root, and a count and a delete name that form byte for byte:
        // the directory is resolved once here, so a temporary directory under a link gives every caller the real path.
        let home = fs::canonicalize(data.path()).unwrap();
        let descriptor: StorageDescriptor = dev_descriptor_at(home.to_str().unwrap());
        let engine = super::embedding_fixtures::TestEngine::new();
        let lane = options.lane.unwrap_or_else(|| {
            super::embedding_fixtures::component(
                &engine,
                host_runtime::local_embeddings::LocalEmbeddingsLimits::default(),
            )
        });
        let mut handler = Handler::new().with_local_embeddings(lane);
        if !options.user_tier {
            handler = handler.without_user_tier_for_test();
        }
        if let Some(config_home) = &options.config_home {
            handler = handler.with_user_tier_in_for_test(config_home);
        }
        if let Some(source) = options.capability_source {
            handler = handler.with_capability_source(source);
        }
        if let Some(before_read) = options.before_tier_read {
            handler = handler.with_tier_read_hook_for_test(before_read);
        }
        if let Some(bound) = options.open_load_bound {
            handler = handler.with_open_load_bound_for_test(bound);
        }
        handler.disable_background_samplers_for_test();
        if !options.claim_sources {
            handler.pause_claim_sources_for_test();
        }
        let init = HostInit {
            host_capabilities: Vec::new(),
            storage: Some(serde_json::to_value(&descriptor).unwrap()),
        };
        PrimaryComponent::initialize(&handler, init).await.unwrap();
        PrimaryComponent::activate(&handler).await.unwrap();
        let started = Instant::now();
        // The lifecycle's owner is bound right behind the kernel.
        while handler.kernel_state() != KernelState::Ready || handler.search_lifecycle().is_none() {
            assert_ne!(
                handler.kernel_state(),
                KernelState::Unavailable,
                "kernel store unavailable: {:?}",
                handler.kernel_unavailable_reason_for_test()
            );
            assert!(
                started.elapsed() < Duration::from_secs(20),
                "kernel state stayed {:?}",
                handler.kernel_state()
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
        let project = home.join("project");
        fs::create_dir_all(&project).unwrap();
        if let Some(config) = project_config {
            let config_dir = project.join(".eidnara");
            fs::create_dir_all(&config_dir).unwrap();
            fs::write(
                config_dir.join("eidnara.jsonc"),
                serde_json::to_vec_pretty(&config).unwrap(),
            )
            .unwrap();
        }
        let route = RouteHandle {
            channel: 7,
            epoch: 1,
        };
        let identity = RouteIdentity {
            project_root: project.clone(),
            harness: options.harness,
            session: SESSION.to_owned(),
            principal: None,
            consumer_module_id: None,
            consumer_launch_nonce: None,
            consumer_capabilities: options.consumer_capabilities,
            admission_facts: None,
            credential_fingerprints: std::collections::BTreeMap::new(),
            provider_addresses: Default::default(),
        };
        assert!(matches!(
            handler.bind(route, identity).await,
            BindOutcome::Accept
        ));
        Self {
            held_slice: Arc::default(),
            handler,
            engine,
            route,
            project,
            home,
            _data: data,
        }
    }

    pub fn engine(&self) -> &super::embedding_fixtures::TestEngine {
        &self.engine
    }

    pub async fn outcome(&self, request: Value) -> PreparedOutcome {
        self.outcome_on(self.route, request).await
    }

    pub async fn outcome_on(&self, route: RouteHandle, request: Value) -> PreparedOutcome {
        Box::pin(self.handler.dispatch_value_for_test(route, request)).await
    }

    /// Binds a second route on the same handler and project, so two bindings can be observed side by side.
    pub async fn bind_another(&self, channel: u16, harness: &str) -> RouteHandle {
        self.bind_root_as(channel, &self.project, harness).await
    }

    pub async fn bind_root(&self, channel: u16, root: &Path) -> RouteHandle {
        self.bind_root_as(channel, root, "test").await
    }

    pub async fn bind_root_as(&self, channel: u16, root: &Path, harness: &str) -> RouteHandle {
        let route = RouteHandle { channel, epoch: 1 };
        let identity = route_identity(root, harness, SESSION);
        assert!(matches!(
            self.handler.bind(route, identity).await,
            BindOutcome::Accept
        ));
        route
    }

    pub async fn outcome_observed(
        &self,
        request: Value,
        cancel_before_step: bool,
    ) -> (PreparedOutcome, usize) {
        self.handler
            .dispatch_value_for_test_observed(self.route, request, cancel_before_step)
            .await
    }

    /// [`Handler::dispatch_value_for_test_cancellable`] on this daemon's route.
    pub async fn outcome_cancellable(
        &self,
        request: Value,
        cancel: tokio_util::sync::CancellationToken,
    ) -> (PreparedOutcome, usize) {
        self.handler
            .dispatch_value_for_test_cancellable(self.route, request, cancel)
            .await
    }

    /// [`Handler::dispatch_value_for_test_gated`] on this daemon's route.
    pub async fn outcome_gated(
        &self,
        request: Value,
        gate: Arc<tokio::sync::Semaphore>,
        submitted: Arc<std::sync::atomic::AtomicUsize>,
    ) -> PreparedOutcome {
        self.handler
            .dispatch_value_for_test_gated(self.route, request, gate, submitted)
            .await
    }

    pub async fn call(&self, request: Value) -> Value {
        self.call_on(self.route, request).await
    }

    /// The `terminal` label of a route's typed refusal or terminal answer.
    pub async fn terminal(&self, request: Value) -> String {
        match self.outcome(request).await {
            PreparedOutcome::Response(output) => {
                let value = output.json_for_test().unwrap().clone();
                assert_eq!(value["kind"], "terminal", "{value}");
                value["terminal"].as_str().unwrap().to_string()
            }
            PreparedOutcome::Error { code, message } => panic!("{code}: {message}"),
            PreparedOutcome::Streamed => panic!("streamed"),
        }
    }

    pub async fn bytes_on(&self, route: RouteHandle, request: Value) -> Vec<u8> {
        match self.outcome_on(route, request).await {
            PreparedOutcome::Response(output) => {
                let mut bytes = Vec::new();
                output.measure().unwrap().write_to(&mut bytes).unwrap();
                bytes
            }
            PreparedOutcome::Error { code, message } => {
                panic!("kernel route answered {code}: {message}")
            }
            PreparedOutcome::Streamed => panic!("kernel route streamed"),
        }
    }

    /// Seeds the digest from `key`, matching `tests/kernel_routes.rs`, so a retry under the same key replays.
    pub async fn commit(&self, key: &str, operations: Vec<Value>) -> Value {
        self.commit_with_digest_seed(key, key, operations).await
    }

    /// The kernel refuses a stored `key` whose digest differs, so a `digest_seed` other than `key` reaches that path.
    pub async fn commit_with_digest_seed(
        &self,
        key: &str,
        digest_seed: &str,
        operations: Vec<Value>,
    ) -> Value {
        self.call(commit_request(&self.project, key, digest_seed, operations))
            .await
    }

    pub async fn read(
        &self,
        surface: &str,
        as_of: Option<i64>,
        object_ids: Option<&[&str]>,
    ) -> Value {
        let mut request = read_request(&self.project, surface, as_of);
        if let Some(ids) = object_ids {
            request["object_ids"] = json!(ids);
        }
        self.call(request).await
    }

    pub async fn eligibility(&self, destination: &str, candidates: Vec<Value>) -> Value {
        self.call(json!({
            "method": "kernel.eligibility.batch",
            "session_id": SESSION,
            "project_root": self.project.to_str().unwrap(),
            "destination": destination,
            "candidates": candidates,
        }))
        .await
    }

    pub fn store(&self) -> Arc<kernel::KernelStore> {
        self.handler.kernel_store_for_test().unwrap()
    }

    /// The Memory Store the daemon installed, so a test can write ledger rows the daemon then reads.
    pub fn memory_store(&self) -> Option<Arc<memory_store::MemoryStore>> {
        self.handler.memory_store_for_test()
    }

    /// The Kernel project digest the bound route stages review inputs under.
    pub fn project_digest(&self) -> String {
        self.handler.project_digest_for_test(self.route).unwrap()
    }

    pub fn tip(&self) -> i64 {
        self.store().tip().unwrap()
    }

    pub fn handler(&self) -> &Handler {
        &self.handler
    }

    pub fn project(&self) -> &Path {
        &self.project
    }

    /// Root path the store descriptor was composed from.
    pub fn data_home(&self) -> &Path {
        &self.home
    }

    /// Holds the search lifecycle's loop at the start of the first slice at which `look` finds what it looks for, and
    /// answers that. The hold ends with the next call, which takes its place, or with the end of the daemon.
    ///
    /// The loop runs the claim-source slices, the lifecycle's slices and their recordings one after the other, so none
    /// of them commits, moves the family or writes a file meanwhile. Other tasks of the daemon go on, among them a
    /// supervisor of the embeddings that an earlier slice started, which can write to the family. A slice that a test
    /// runs itself meets the hold as the loop's do, so a test that holds the loop runs none.
    pub async fn hold_slice<T: Send + 'static>(
        &self,
        look: impl Fn(&SearchLifecycleOwner) -> Option<T> + Send + Sync + 'static,
    ) -> T {
        let owner = self.handler.search_lifecycle().expect("a bound owner");
        let (looked_at, holder) = (Arc::downgrade(&owner), Arc::downgrade(&self.held_slice));
        let (found, mut finds) = tokio::sync::mpsc::unbounded_channel();
        let (release, held) = std::sync::mpsc::channel();
        let held = Mutex::new(held);
        let tap = move |event: &SliceEvent| match event {
            SliceEvent::Waiting { .. } => {
                let look = || looked_at.upgrade().and_then(|owner| look(&owner));
                if let Some(find) = catch_unwind(AssertUnwindSafe(look)).transpose() {
                    let holds = find.is_ok();
                    let _ = found.send(find);
                    if holds {
                        // Nothing is sent: the wait ends when `release` is dropped.
                        let _ = held.lock().unwrap().recv();
                    }
                }
            }
            SliceEvent::Cancelled => {
                holder.upgrade().map(|held| held.lock().unwrap().take());
            }
            _ => {}
        };
        {
            // Of two calls at once, one leaves both the tap and what ends its wait.
            let mut held_slice = self.held_slice.lock().unwrap();
            owner.tap_slice_events_for_test(tap);
            *held_slice = Some(release);
        }
        owner.wake_slices_for_test();
        let find = tokio::time::timeout(Duration::from_secs(120), finds.recv()).await;
        let find =
            find.unwrap_or_else(|_| panic!("no slice found it: {:?}", owner.lifecycle_record()));
        find.expect("no later call took its place")
            .unwrap_or_else(|panic| resume_unwind(panic))
    }

    pub async fn shutdown(self) {
        self.handler.shutdown().await.unwrap();
    }

    /// Shuts the daemon down and returns its data directory, so a test can start a successor over it.
    pub async fn shutdown_keeping_data(self) -> tempfile::TempDir {
        self.handler.shutdown().await.unwrap();
        self._data
    }

    pub async fn call_on(&self, route: RouteHandle, request: Value) -> Value {
        serde_json::from_slice(&self.bytes_on(route, request).await).unwrap()
    }

    /// The bytes of a `kernel.read` of `surface` at the tip, as text, so two reads compare byte for
    /// byte and an unequal pair prints legibly.
    pub async fn read_text(&self, surface: &str) -> String {
        let request = read_request(&self.project, surface, None);
        String::from_utf8(self.bytes_on(self.route, request).await).unwrap()
    }

    pub fn kernel_log(&self) -> PathBuf {
        let mut log = self.store().db_path_for_test().as_os_str().to_owned();
        log.push("-wal");
        log.into()
    }
}

fn digest(seed: &str) -> String {
    use sha2::Digest as _;
    format!("{:x}", sha2::Sha256::digest(seed.as_bytes()))
}

pub fn commit_request(
    project: &Path,
    key: &str,
    digest_seed: &str,
    operations: Vec<Value>,
) -> Value {
    json!({
        "method": "kernel.commit",
        "session_id": SESSION,
        "project_root": project.to_str().unwrap(),
        "intent": {
            "producer": "plugin",
            "operation_key": key,
            "request_digest": digest(digest_seed),
            "actor": "assistant",
            "cause": "eidnara_memory",
        },
        "tokens": [],
        "operations": operations,
        "source_kind": "assistant",
    })
}

pub fn read_request(project: &Path, surface: &str, as_of: Option<i64>) -> Value {
    json!({
        "method": "kernel.read",
        "session_id": SESSION,
        "project_root": project.to_str().unwrap(),
        "surface": surface,
        "as_of": as_of,
        "gated": false,
    })
}

fn decision_spec(index: i64) -> Value {
    json!({
        "decision_id": format!("decision-{index}"),
        "object_id": format!("decision-object-{index}"),
        "domain_id": DOMAIN,
        "decision_kind": "memory",
        "payload": {"summary": format!("decision {index}"), "rationale": format!("because {index}")},
        "source_id": "memory-lineage",
        "source_revision": index,
    })
}

pub fn insert_decision(index: i64) -> Value {
    json!({"op": "insert_decision", "spec": decision_spec(index)})
}

pub fn candidate(object_id: &str, source_revision: i64) -> Value {
    json!({"object_id": object_id, "source_revision": source_revision})
}

pub fn state_kind(value: &Value) -> &str {
    value["state"]["kind"].as_str().unwrap()
}

pub fn state_reason(value: &Value) -> Option<&str> {
    value["state"]["reason"].as_str()
}

pub fn retire_decision(object_id: &str) -> Value {
    json!({"op": "retire_decision", "object_id": object_id})
}

pub fn object_ids(read: &Value) -> Vec<String> {
    let mut ids: Vec<String> = read["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["object"]["object_id"].as_str().unwrap().to_string())
        .collect();
    ids.sort();
    ids
}

pub fn verdicts(response: &Value) -> Vec<(String, String)> {
    response["verdicts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            (
                entry["object_id"].as_str().unwrap().to_string(),
                entry["verdict"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}
