//! External-runtime witnesses for a built host payload package.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]

use std::os::unix::fs::{FileExt as _, MetadataExt as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use host_runtime::generation::{CurrentProfile, DEFERRED_MODEL, GenerationStore};
use host_runtime::{Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use serde_json::Value;
use sha2::Digest as _;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");
const BUNDLE_DIR: &str = "payload/model/gte-modernbert-base-f32";
const ORT_LIBRARY: &str = "payload/ort/libonnxruntime.so";

/// The locked hard budget for embedding certification, counted here from the first bind that asks for the lane.
fn certification_budget() -> Duration {
    let lock: Value = serde_json::from_str(daemon::production_inputs::PRODUCTION_INPUTS_LOCK_JSON)
        .expect("production inputs lock parses");
    let hard = lock["cold_start_budgets_ms"]["linux_local_embeddings_certification_post_publication"]
        ["hard"]
        .as_u64()
        .expect("the lock names a certification hard budget");
    Duration::from_millis(hard)
}

fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", sha2::Sha256::digest(bytes))
}

fn payload_dir() -> PathBuf {
    std::env::var_os("EIDNARA_HOST_TEST_PAYLOAD_DIR")
        .map(PathBuf::from)
        .expect("EIDNARA_HOST_TEST_PAYLOAD_DIR must name a built payload package directory")
}

fn manifest_digest(dir: &Path) -> String {
    let bytes = std::fs::read(dir.join("payload-manifest.json")).expect("payload manifest");
    sha256(bytes.strip_suffix(b"\n").unwrap_or(&bytes))
}

fn lifecycle(data: &Path, args: &[&str]) -> Value {
    let output = Command::new(BIN)
        .args(args)
        .env_clear()
        .env("XDG_DATA_HOME", data)
        .env("EIDNARA_HOST_TEST_PHASE_CAP_MS", "30000")
        .output()
        .expect("eidnara-host runs");
    serde_json::from_slice(&output.stdout).unwrap_or_else(|_| {
        panic!(
            "eidnara-host {args:?} printed no result: {} {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    })
}

fn generation_args<'a>(
    command: &'a str,
    digest: &'a str,
    source: Option<&'a Path>,
) -> Vec<&'a str> {
    let mut args = vec![command, "--payload-manifest-digest", digest];
    if let Some(source) = source {
        args.extend(["--payload-dir", source.to_str().expect("payload path")]);
    }
    args
}

struct Daemon {
    data: tempfile::TempDir,
}

impl Daemon {
    fn start(payload: &Path) -> Self {
        let daemon = Self {
            data: tempfile::tempdir().expect("data root"),
        };
        let digest = manifest_digest(payload);
        let result = lifecycle(
            daemon.data.path(),
            &generation_args("start", &digest, Some(payload)),
        );
        assert_eq!(result["reason"], "started", "start failed: {result}");
        daemon
    }

    fn stop(&self) {
        let result = lifecycle(self.data.path(), &["stop"]);
        assert_eq!(result["reason"], "stopped", "stop failed: {result}");
    }

    fn log(&self) -> String {
        let log = host_runtime::coordination_dir_path(Some(self.data.path()))
            .expect("coordination directory")
            .join("eidnara.log");
        std::fs::read_to_string(log).expect("daemon log")
    }

    async fn client(&self) -> Client {
        let publication = host_runtime::runtime_dir_path(Some(self.data.path()))
            .expect("runtime dir")
            .join(host_runtime::CONNECTION_FILE_NAME);
        Client::connect(&publication)
            .await
            .expect("published daemon authenticates")
    }
}

impl Drop for Daemon {
    fn drop(&mut self) {
        let _ = Command::new(BIN)
            .arg("stop")
            .env_clear()
            .env("XDG_DATA_HOME", self.data.path())
            .output();
    }
}

struct StagedCheck {
    store: GenerationStore,
    digest: String,
    model: PathBuf,
    stamp: PathBuf,
}

impl StagedCheck {
    fn read(daemon: &Daemon) -> Self {
        let store = GenerationStore::open_probe(Some(daemon.data.path()))
            .expect("generation store")
            .expect("a start staged the store");
        let CurrentProfile::Current(digest) = store.read_current().expect("current profile") else {
            panic!("a start must select a generation");
        };
        let model = store
            .root()
            .join("generations")
            .join(&digest)
            .join(DEFERRED_MODEL);
        let stamp = store
            .root()
            .join("generation-checks")
            .join(format!("{digest}.v1"));
        Self {
            store,
            digest,
            model,
            stamp,
        }
    }

    fn assert_recorded(&self) {
        assert!(
            self.stamp.is_file(),
            "a full ordinary start wrote its stamp"
        );
        assert!(self.store.validate_checked_start(&self.digest).is_some());
    }

    fn assert_forgotten(&self) {
        assert!(!self.stamp.exists(), "the launch retired its stamp");
        assert!(self.store.validate_checked_start(&self.digest).is_none());
        assert_eq!(
            self.store.read_current().unwrap(),
            CurrentProfile::Current(self.digest.clone())
        );
    }
}

fn first_byte(path: &Path) -> u8 {
    let mut byte = [0];
    std::fs::File::open(path)
        .unwrap()
        .read_exact_at(&mut byte, 0)
        .unwrap();
    byte[0]
}

/// Changes only bytes in a disposable staged copy. Neither the recorded digest nor the file shape changes.
fn change_model_byte(path: &Path) -> u8 {
    let file = std::fs::OpenOptions::new().write(true).open(path).unwrap();
    let before = file.metadata().unwrap();
    let original = first_byte(path);
    file.write_all_at(&[original ^ 1], 0).unwrap();
    file.sync_data().unwrap();
    let after = file.metadata().unwrap();
    assert_eq!(
        (after.dev(), after.ino(), after.len(), after.mode()),
        (before.dev(), before.ino(), before.len(), before.mode())
    );
    original
}

async fn lane_state(client: &Client) -> String {
    let status = client.host_status().await.expect("host status");
    status.metrics["components"]["local_embeddings"]["metrics"]["local_embeddings_state"]
        .as_str()
        .unwrap_or("absent")
        .to_owned()
}

/// Opens the module's route, which asks for the lane, until the lane has settled: the route, or the
/// code that refuses it. The client gives one open 30 seconds and then says that its own deadline has
/// passed, which tells nothing of the lane, so that is asked again as a lane that still loads is.
/// Polling outlasts the locked budget so a miss reports its elapsed time; the settled answer must
/// arrive within the budget.
async fn settled_route(daemon: &Daemon, client: &Client) -> Result<ClientRoute, String> {
    let budget = certification_budget();
    let started = tokio::time::Instant::now();
    loop {
        let opened = client
            .open_route(
                RouteTarget {
                    module_id: "local_embeddings".to_owned(),
                    kind: TargetKind::ManagementSurface,
                },
                RouteIdentity {
                    project_root: daemon.data.path().to_path_buf(),
                    harness: "opencode".to_owned(),
                    session: "payload-witness".to_owned(),
                    principal: None,
                    consumer_module_id: None,
                    consumer_launch_nonce: None,
                    consumer_capabilities: Vec::new(),
                    admission_facts: None,
                    credential_fingerprints: Default::default(),
                    provider_addresses: Default::default(),
                },
            )
            .await
            .map_err(|error| error.code().to_owned());
        let elapsed = started.elapsed();
        let loading = |code: &String| code == "host.module_reloading" || code == "deadline_expired";
        if !opened.as_ref().err().is_some_and(loading) {
            assert!(
                elapsed <= budget,
                "the lane settled after {elapsed:?}, beyond the locked {budget:?} budget"
            );
            return opened;
        }
        assert!(
            elapsed < 2 * budget,
            "the lane never settled within {:?}",
            2 * budget
        );
    }
}

#[tokio::test]
#[ignore = "requires EIDNARA_HOST_TEST_PAYLOAD_DIR; run with --ignored"]
async fn a_built_payload_reaches_ready_and_serves_a_certified_embedding() {
    let payload = payload_dir();
    let daemon = Daemon::start(&payload);
    let client = daemon.client().await;
    assert_eq!(
        lane_state(&client).await,
        "idle",
        "nothing has asked for the lane"
    );
    let route = settled_route(&daemon, &client)
        .await
        .expect("local_embeddings route opens");

    let bundle = payload.join(BUNDLE_DIR);
    let manifest: Value =
        serde_json::from_slice(&std::fs::read(bundle.join("manifest.json")).expect("manifest"))
            .expect("manifest json");
    let corpus: Value =
        serde_json::from_slice(&std::fs::read(bundle.join("corpus.json")).expect("corpus"))
            .expect("corpus json");
    let probe = &corpus["items"][0];
    let body = serde_json::json!({
        "method": "embed.query",
        "params": {
            "text": probe["text"],
            "model": manifest["model"],
            "required_fingerprint": manifest["fingerprint"],
            "required_epoch": manifest["table_epoch"],
            "allow_equivalent": false,
            "accept_declared": false,
        }
    });
    let response = client
        .request(
            route,
            serde_json::to_vec(&body).expect("request body"),
            RequestOptions::default(),
        )
        .await
        .expect("embed.query answers");
    let response: Value = serde_json::from_slice(&response.body).expect("response json");
    let result = &response["result"];
    assert_eq!(result["fingerprint"], manifest["fingerprint"], "{response}");
    assert_eq!(result["model"], manifest["model"], "{response}");
    assert_eq!(result["vectors"].as_array().map(Vec::len), Some(1));
    let got = result["vectors"][0]["vector"].as_array().expect("vector");
    let expected = probe["expected"].as_array().expect("expected");
    assert_eq!(got.len(), 768);
    assert_eq!(expected.len(), got.len());
    let tolerance = corpus["tolerance"].as_f64().expect("tolerance");
    for (got, expected) in got.iter().zip(expected) {
        let drift =
            (got.as_f64().expect("component") - expected.as_f64().expect("component")).abs();
        assert!(
            drift <= tolerance,
            "served vector drifts {drift} from the corpus"
        );
    }
}

#[tokio::test]
#[ignore = "requires EIDNARA_HOST_TEST_PAYLOAD_DIR; run with --ignored"]
async fn a_checked_start_reaches_the_child_and_repairs_only_on_a_later_full_start() {
    const MODEL_REFUSAL: &str = "artifact hash mismatch: model.onnx";
    let source = payload_dir();
    let digest = manifest_digest(&source);
    let daemon = Daemon::start(&source);
    let data = daemon.data.path();
    for (index, package) in [None, Some(source.as_path())].into_iter().enumerate() {
        let staged = StagedCheck::read(&daemon);
        staged.assert_recorded();
        daemon.stop();
        let original = change_model_byte(&staged.model);
        staged.assert_recorded();

        let result = lifecycle(data, &generation_args("start", &digest, package));
        assert_eq!(
            result["reason"], "started",
            "the checked child must publish: {result}"
        );
        assert_eq!(
            first_byte(&staged.model),
            original ^ 1,
            "start did not restage the model"
        );
        let client = daemon.client().await;
        assert_eq!(lane_state(&client).await, "idle");
        assert!(staged.stamp.exists(), "no asset has been needed yet");
        let refused = settled_route(&daemon, &client)
            .await
            .expect_err("the changed model must not load");
        assert_eq!(refused, "host.artifact_invalid");
        staged.assert_forgotten();
        assert_eq!(
            first_byte(&staged.model),
            original ^ 1,
            "first use did not alter the model"
        );
        let log = daemon.log();
        assert_eq!(log.matches(MODEL_REFUSAL).count(), index + 1, "{log}");
        assert!(
            log.lines()
                .any(|line| line.contains(MODEL_REFUSAL) && line.contains("stop the daemon"))
        );
        drop(client);
        daemon.stop();

        let refused = lifecycle(data, &generation_args("start", &digest, None));
        assert_eq!(refused["reason"], "native_payload_invalid", "{refused}");
        assert_eq!(refused["state"], "stopped", "{refused}");
        assert_eq!(lifecycle(data, &["probe"])["reason"], "not_running");
        let repaired = lifecycle(data, &generation_args("start", &digest, Some(&source)));
        assert_eq!(
            repaired["reason"], "started",
            "the package can repair a stopped generation: {repaired}"
        );
        assert_eq!(
            first_byte(&staged.model),
            original,
            "the full start restores the staged bytes"
        );
        staged.assert_recorded();
    }
}

#[tokio::test]
#[ignore = "requires EIDNARA_HOST_TEST_PAYLOAD_DIR; run with --ignored"]
async fn a_refused_restart_retires_the_check_without_touching_the_incumbent() {
    let source = payload_dir();
    let digest = manifest_digest(&source);
    for package in [None, Some(source.as_path())] {
        let daemon = Daemon::start(&source);
        let staged = StagedCheck::read(&daemon);
        let client = daemon.client().await;
        assert_eq!(lane_state(&client).await, "idle");
        let original = change_model_byte(&staged.model);
        staged.assert_recorded();
        let refused = lifecycle(
            daemon.data.path(),
            &generation_args("restart", &digest, package),
        );
        assert_eq!(refused["reason"], "native_payload_invalid", "{refused}");
        assert_eq!(refused["state"], "running", "{refused}");
        assert_eq!(refused["effects"]["stop_committed"], false, "{refused}");
        assert_eq!(refused["effects"]["start_committed"], false, "{refused}");
        staged.assert_forgotten();
        assert_eq!(
            first_byte(&staged.model),
            original ^ 1,
            "a protected model is not replaced"
        );
        assert_eq!(
            lane_state(&client).await,
            "idle",
            "the original connection still answers"
        );
    }
}

fn copy_payload(source: &Path, into: &Path) {
    let status = Command::new("cp")
        .args(["-a", "--reflink=auto"])
        .arg(source.join("payload"))
        .arg(source.join("payload-manifest.json"))
        .arg(into)
        .status()
        .expect("cp runs");
    assert!(status.success(), "payload copy failed");
}

fn payload_with_broken_runtime(source: &Path, into: &Path) {
    copy_payload(source, into);
    let broken = std::fs::read(into.join("payload/native/shm_native.node")).expect("addon bytes");
    std::fs::write(into.join(ORT_LIBRARY), &broken).expect("replace runtime");
    let manifest_path = into.join("payload-manifest.json");
    let mut manifest: Value =
        serde_json::from_slice(&std::fs::read(&manifest_path).expect("manifest"))
            .expect("manifest json");
    for entry in manifest["files"].as_array_mut().expect("files") {
        if entry["path"] == ORT_LIBRARY {
            entry["size"] = broken.len().into();
            entry["sha256"] = sha256(&broken).into();
        }
    }
    let mut bytes = serde_json::to_vec(&manifest).expect("manifest bytes");
    bytes.push(b'\n');
    std::fs::write(&manifest_path, bytes).expect("manifest write");
}

#[tokio::test]
#[ignore = "requires EIDNARA_HOST_TEST_PAYLOAD_DIR; run with --ignored"]
async fn a_valid_payload_whose_runtime_fails_to_initialize_reports_degraded() {
    // Health exposes no failure detail, so the ready witness over the unmodified payload is this test's control.
    let copy = tempfile::tempdir().expect("payload copy");
    payload_with_broken_runtime(&payload_dir(), copy.path());
    let daemon = Daemon::start(copy.path());
    let client = daemon.client().await;
    let refused = settled_route(&daemon, &client)
        .await
        .expect_err("a lane that failed to load serves no route");
    assert_eq!(refused, "host.artifact_invalid");
    let log = daemon.log();
    let cause = log
        .lines()
        .find(|line| line.contains("the search model could not be loaded"))
        .expect("the owner log names the failure");
    assert!(
        cause.contains("ONNX Runtime library failed to load"),
        "{cause}"
    );
    assert!(!cause.contains("stop the daemon"), "{cause}");
    // Nothing starts any more, so the next health poll is one health interval away.
    let deadline = tokio::time::Instant::now() + Duration::from_secs(60);
    loop {
        let state = lane_state(&client).await;
        if state == "degraded" {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "the lane still reads {state}"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

#[tokio::test]
#[ignore = "requires EIDNARA_HOST_TEST_PAYLOAD_DIR; run with --ignored"]
async fn a_corrupt_or_missing_manifest_listed_file_refuses_startup() {
    let source = payload_dir();
    let digest = manifest_digest(&source);
    for (case, damage) in [
        ("corrupt ORT library", ORT_LIBRARY),
        (
            "missing corpus",
            "payload/model/gte-modernbert-base-f32/corpus.json",
        ),
    ] {
        let copy = tempfile::tempdir().expect("payload copy");
        copy_payload(&source, copy.path());
        let target = copy.path().join(damage);
        if case.starts_with("corrupt") {
            let mut bytes = std::fs::read(&target).expect("target bytes");
            bytes[0] ^= 0x01;
            std::fs::write(&target, bytes).expect("corrupt");
        } else {
            std::fs::remove_file(&target).expect("remove");
        }
        let data = tempfile::tempdir().expect("data root");
        let result = lifecycle(
            data.path(),
            &[
                "start",
                "--payload-dir",
                copy.path().to_str().expect("payload path"),
                "--payload-manifest-digest",
                &digest,
            ],
        );
        if result["ok"] == true {
            lifecycle(data.path(), &["stop"]);
        }
        assert_eq!(result["ok"], false, "{case}: {result}");
        assert_eq!(
            result["reason"], "native_payload_invalid",
            "{case}: {result}"
        );
        let publication = host_runtime::runtime_dir_path(Some(data.path()))
            .expect("runtime dir")
            .join(host_runtime::CONNECTION_FILE_NAME);
        assert!(!publication.exists(), "{case}: no host published health");
    }
}
