//! The harness provides a deterministic embedding engine for LocalEmbeddings protocol tests.
//! The harness provides a fake primary component and a real-loopback composite host.

#![allow(dead_code)]

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

use super::raw_client::{self, Discovered, RawFrame};
use host_runtime::local_embeddings::embed_tokens::EmbedTokens;
use host_runtime::local_embeddings::inference::InferenceError;
use host_runtime::local_embeddings::{
    EmbeddingEngine, LOCAL_EMBEDDINGS_MODULE_ID, LaneInfo, LocalEmbeddingsComponent,
    LocalEmbeddingsLimits,
};
use host_runtime::{
    BindOutcome, CancellationToken, CompositeComponent, HealthReport, HostConfig, HostError,
    HostInit, HostLimits, InitError, ManifestSnapshot, PrimaryComponent, RequestCtx,
    RequestOutcome, RouteHandle, RouteIdentity, ShutdownError, StaticComposite,
};

pub const ROOT: &str = "/workspace/project";
pub const BUDGET: Duration = Duration::from_secs(5);
type EngineGate = Arc<(Mutex<bool>, Condvar)>;

pub fn test_lane() -> LaneInfo {
    LaneInfo {
        model: "tiny-test-model".to_owned(),
        fingerprint: "a2b4c6d8e0f01234a2b4c6d8e0f01234a2b4c6d8e0f01234a2b4c6d8e0f01234".to_owned(),
        table_epoch: 1,
        dims: 8,
        execution_provider: "cpu",
        max_tokens: 512,
        max_text_bytes: 1024 * 1024,
        provenance: serde_json::json!({"source": "deterministic test engine"}),
        recommended_rows: 16,
        recommended_token_budget: 8192,
    }
}

pub struct DeterministicEngine {
    pub dims: usize,
    pub delay: Mutex<Duration>,
    pub calls: AtomicUsize,
    pub texts_embedded: AtomicUsize,
    pub call_texts: Mutex<Vec<String>>,
    pub fail_next: Mutex<Option<InferenceError>>,
    /// Token counts requested, separate from inference calls.
    pub count_calls: AtomicUsize,
    pub fail_next_count: Mutex<Option<InferenceError>>,
    gate: Mutex<Option<EngineGate>>,
}

impl DeterministicEngine {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            dims: 8,
            delay: Mutex::new(Duration::ZERO),
            calls: AtomicUsize::new(0),
            texts_embedded: AtomicUsize::new(0),
            call_texts: Mutex::new(Vec::new()),
            fail_next: Mutex::new(None),
            count_calls: AtomicUsize::new(0),
            fail_next_count: Mutex::new(None),
            gate: Mutex::new(None),
        })
    }

    pub fn set_delay(&self, delay: Duration) {
        *self.delay.lock().expect("delay lock") = delay;
    }

    pub fn fail_next(&self, error: InferenceError) {
        *self.fail_next.lock().expect("fail lock") = Some(error);
    }

    pub fn block_calls(&self) -> EngineGate {
        let gate = Arc::new((Mutex::new(false), Condvar::new()));
        *self.gate.lock().expect("gate lock") = Some(Arc::clone(&gate));
        gate
    }

    pub fn release_calls(gate: &Arc<(Mutex<bool>, Condvar)>) {
        let (released, wake) = &**gate;
        *released.lock().expect("release lock") = true;
        wake.notify_all();
    }

    pub fn vector_for(&self, text: &str) -> Vec<f32> {
        use sha2::Digest;
        let digest = sha2::Sha256::digest(text.as_bytes());
        let mut vector: Vec<f32> = digest
            .iter()
            .take(self.dims)
            .map(|b| f32::from(*b) + 1.0)
            .collect();
        let norm = vector.iter().map(|v| v * v).sum::<f32>().sqrt();
        for v in &mut vector {
            *v /= norm;
        }
        vector
    }
}

impl EmbeddingEngine for DeterministicEngine {
    /// One whitespace-separated word is one model token; the count is exact, never truncated, and counted separately from inference calls.
    fn untruncated_token_len(&self, text: &str) -> Result<EmbedTokens, InferenceError> {
        self.count_calls.fetch_add(1, Ordering::SeqCst);
        if let Some(error) = self.fail_next_count.lock().expect("count fail lock").take() {
            return Err(error);
        }
        Ok(EmbedTokens::new(text.split_whitespace().count() as u32))
    }

    fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, InferenceError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.call_texts
            .lock()
            .expect("call text lock")
            .extend(texts.iter().map(|text| (*text).to_owned()));
        let gate = self.gate.lock().expect("gate lock").clone();
        if let Some(gate) = gate {
            let (released, wake) = &*gate;
            let mut released = released.lock().expect("release lock");
            while !*released {
                released = wake.wait(released).expect("release wait");
            }
        }
        let delay = *self.delay.lock().expect("delay lock");
        if !delay.is_zero() {
            std::thread::sleep(delay);
        }
        if let Some(error) = self.fail_next.lock().expect("fail lock").take() {
            return Err(error);
        }
        self.texts_embedded.fetch_add(texts.len(), Ordering::SeqCst);
        Ok(texts.iter().map(|text| self.vector_for(text)).collect())
    }
}

/// The session that [`EchoPrimary`] refuses a route.
pub const REFUSED_SESSION: &str = "refused";

/// The primary accepts every other request so the composite can start.
pub struct EchoPrimary;

impl CompositeComponent for EchoPrimary {
    fn manifest(&self) -> ManifestSnapshot {
        ManifestSnapshot {
            module_id: "context".to_owned(),
            module_version: "0.0.1".to_owned(),
            provides: vec![serde_json::json!({"role": "tool_provider"})],
            control_ops: Vec::new(),
        }
    }

    async fn bind(&self, _route: RouteHandle, identity: RouteIdentity) -> BindOutcome {
        if identity.session == REFUSED_SESSION {
            return BindOutcome::Reject {
                code: String::new(),
                message: String::new(),
            };
        }
        BindOutcome::Accept
    }

    async fn handle(&self, ctx: RequestCtx) -> RequestOutcome {
        let Ok(mut body) = ctx.reserve_output(ctx.body.len()).await else {
            return RequestOutcome::error("internal_error", "reservation failed");
        };
        body.extend_from_slice(&ctx.body)
            .expect("reservation matches body");
        RequestOutcome::Response {
            body,
            binary: ctx.binary,
        }
    }

    async fn route_gone(&self, _route: RouteHandle) {}

    async fn health(&self) -> HealthReport {
        HealthReport::ok()
    }

    async fn shutdown(&self) -> Result<(), ShutdownError> {
        Ok(())
    }
}

impl PrimaryComponent for EchoPrimary {
    async fn initialize(&self, _init: HostInit) -> Result<(), InitError> {
        Ok(())
    }
}

pub struct LocalEmbeddingsHost {
    pub info: Discovered,
    shutdown: CancellationToken,
    join: Option<tokio::task::JoinHandle<Result<(), HostError>>>,
    _data_root: tempfile::TempDir,
}

impl LocalEmbeddingsHost {
    pub async fn start(local_embeddings: LocalEmbeddingsComponent) -> Self {
        Self::start_with(local_embeddings, |_| {}).await
    }

    pub async fn start_with(
        local_embeddings: LocalEmbeddingsComponent,
        tweak: impl FnOnce(&mut HostConfig),
    ) -> Self {
        let composite = StaticComposite::new(
            EchoPrimary,
            local_embeddings,
            super::StubComponent::new("model_execution", "management_surface"),
        )
        .expect("distinct component ids");
        let data_root = tempfile::tempdir().expect("temp data root");
        let mut config = HostConfig {
            data_dir: Some(data_root.path().to_path_buf()),
            daemon_ver: "eidnara-host/test".to_owned(),
            limits: HostLimits {
                max_resident_bytes: host_runtime::config::MIN_RESIDENT_BYTES * 2,
                ..Default::default()
            },
            ..Default::default()
        };
        config.timing.frame_deadline = Duration::from_secs(5);
        config.timing.shutdown_deadline = Duration::from_secs(5);
        config.timing.route_close_budget = Duration::from_secs(2);
        config.timing.lifecycle_callback_deadline = Duration::from_secs(3);
        tweak(&mut config);

        let publication = super::connection_file(data_root.path());
        let shutdown = CancellationToken::new();
        let run_shutdown = shutdown.clone();
        let join =
            tokio::spawn(async move { host_runtime::run(composite, config, run_shutdown).await });

        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        loop {
            if join.is_finished() {
                panic!(
                    "host exited before publishing: {:?}",
                    join.await.expect("run task joins")
                );
            }
            if std::fs::read(&publication).is_ok() {
                break;
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "host did not publish in time"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let info = raw_client::discover(&publication).expect("publication validates");
        Self {
            info,
            shutdown,
            join: Some(join),
            _data_root: data_root,
        }
    }

    pub async fn client(&self) -> raw_client::RawClient {
        raw_client::RawClient::connect(&self.info)
            .await
            .expect("authenticated connection")
    }

    pub async fn shutdown(mut self) -> Result<(), HostError> {
        self.shutdown.cancel();
        let join = self.join.take().expect("host runs once");
        tokio::time::timeout(Duration::from_secs(20), join)
            .await
            .expect("host finishes within its shutdown budget")
            .expect("run task joins")
    }
}

impl Drop for LocalEmbeddingsHost {
    fn drop(&mut self) {
        self.shutdown.cancel();
    }
}

pub async fn open_local_embeddings_route(client: &mut raw_client::RawClient) -> (u16, u32) {
    let deadline = tokio::time::Instant::now() + BUDGET;
    loop {
        match client
            .route_open_target(
                "management_surface",
                LOCAL_EMBEDDINGS_MODULE_ID,
                ROOT,
                "opencode",
                "s1",
            )
            .await
        {
            Ok(handle) => return handle,
            Err(code) if code == "module_reloading" && tokio::time::Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            Err(code) => panic!("local_embeddings route failed to bind: {code}"),
        }
    }
}

pub async fn open_local_embeddings_route_rejection(client: &mut raw_client::RawClient) -> String {
    let deadline = tokio::time::Instant::now() + BUDGET;
    loop {
        match client
            .route_open_target(
                "management_surface",
                LOCAL_EMBEDDINGS_MODULE_ID,
                ROOT,
                "opencode",
                "s1",
            )
            .await
        {
            Ok(_) => panic!("local_embeddings route unexpectedly bound"),
            Err(code) if code == "module_reloading" && tokio::time::Instant::now() < deadline => {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
            // The harness treats `module_reloading` that never settles as a timeout, not a permanent rejection.
            Err(code) if code == "module_reloading" => {
                panic!("local_embeddings route still reloading at the rejection deadline")
            }
            Err(code) => return code,
        }
    }
}

pub async fn call(
    client: &mut raw_client::RawClient,
    channel: u16,
    epoch: u32,
    method: &str,
    params: serde_json::Value,
) -> RawFrame {
    let corr = send_call(client, channel, epoch, method, params).await;
    // Correlation-filtered so unsolicited frames (e.g. liveness pings) can
    // never be mistaken for the terminal.
    let (_skipped, frame) = client
        .frames_until_corr(corr, BUDGET)
        .await
        .expect("terminal");
    frame
}

/// Publishes one application call and returns its correlation without waiting
/// for the terminal.
pub async fn send_call(
    client: &mut raw_client::RawClient,
    channel: u16,
    epoch: u32,
    method: &str,
    params: serde_json::Value,
) -> u64 {
    let corr = client.next_corr();
    let body = serde_json::to_vec(&serde_json::json!({"method": method, "params": params}))
        .expect("request serializes");
    client
        .send_frame(
            raw_client::TY_REQUEST,
            raw_client::FLAGS_INTERACTIVE,
            channel,
            epoch,
            corr,
            &body,
        )
        .await
        .expect("send request");
    corr
}

pub fn sha256_hex(text: &str) -> String {
    host_runtime::local_embeddings::protocol::sha256_hex(text.as_bytes())
}

/// The harness delegates to the production canonical-key algorithm.
pub fn request_key(lane: &LaneInfo, items: &[(String, String)]) -> String {
    let batch_items: Vec<host_runtime::local_embeddings::jobs::BatchItem> = items
        .iter()
        .map(
            |(id, text)| host_runtime::local_embeddings::jobs::BatchItem {
                id: id.clone(),
                content_sha256: sha256_hex(text),
                text: text.clone(),
            },
        )
        .collect();
    host_runtime::local_embeddings::protocol::canonical_request_key(lane, &batch_items)
}

pub fn constraints(lane: &LaneInfo) -> serde_json::Value {
    serde_json::json!({
        "model": lane.model,
        "required_fingerprint": lane.fingerprint,
        "required_epoch": lane.table_epoch,
        "allow_equivalent": false,
        "accept_declared": false,
    })
}

pub fn batch_params(lane: &LaneInfo, items: &[(String, String)]) -> serde_json::Value {
    let mut params = constraints(lane);
    params["request_key"] = request_key(lane, items).into();
    params["items"] = items
        .iter()
        .map(|(id, text)| {
            serde_json::json!({
                "id": id,
                "text": text,
                "content_sha256": sha256_hex(text),
            })
        })
        .collect::<Vec<_>>()
        .into();
    params
}

pub fn items(specs: &[(&str, &str)]) -> Vec<(String, String)> {
    specs
        .iter()
        .map(|(id, text)| ((*id).to_owned(), (*text).to_owned()))
        .collect()
}

pub fn ready_component(
    engine: Arc<DeterministicEngine>,
    limits: LocalEmbeddingsLimits,
) -> LocalEmbeddingsComponent {
    let mut lane = test_lane();
    lane.recommended_rows = lane
        .recommended_rows
        .min(u32::try_from(limits.max_batch_items).unwrap_or(u32::MAX));
    LocalEmbeddingsComponent::ready_with_engine(lane, engine, limits)
        .expect("test LocalEmbeddings limits must be valid")
}
