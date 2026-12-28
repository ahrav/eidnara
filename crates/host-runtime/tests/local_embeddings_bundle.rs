//! These tests validate bundle handling and certified-inference conformance for the local_embeddings-tiny fixture.
//!
//! Native-inference tests take the ONNX Runtime library path from `EIDNARA_LOCAL_EMBEDDINGS_TEST_ORT_LIBRARY`.
//! Those tests are `#[ignore]`d so a default `cargo test` reports them as ignored rather than passed.
//! The module doc of `tests/local_embeddings_fixture.rs` gives the Linux command that runs the tiny-fixture tests,
//! the library path that command requires, and the fixture changes that call for it.

mod support;

use std::path::{Path, PathBuf};
use std::time::Duration;

use host_runtime::local_embeddings::inference::InferenceError;
use host_runtime::local_embeddings::{
    LocalEmbeddingsComponent, LocalEmbeddingsConfig, LocalEmbeddingsLimits, LocalEmbeddingsStatus,
};
use host_runtime::{CompositeComponent, HostError, SecondaryComponent, StaticComposite};
use sha2::{Digest, Sha256};

use support::local_embeddings::{DeterministicEngine, EchoPrimary, test_lane};

const ORT_LIBRARY_ENV: &str = "EIDNARA_LOCAL_EMBEDDINGS_TEST_ORT_LIBRARY";

fn fixture_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/local_embeddings-tiny")
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

/// An ignored native-inference test fails loudly when run without the variable instead of passing vacuously.
fn ort_library() -> (PathBuf, String) {
    let path = std::env::var_os(ORT_LIBRARY_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| panic!("{ORT_LIBRARY_ENV} must name an ONNX Runtime shared library"));
    let bytes = std::fs::read(&path).expect("ORT library is readable");
    let hash = sha256_hex(&bytes);
    (path, hash)
}

#[tokio::test]
async fn host_only_platform_reports_exact_local_embeddings_unsupported_state() {
    let component = LocalEmbeddingsComponent::unsupported("local_embeddings_unsupported");
    SecondaryComponent::initialize(&component)
        .await
        .expect("unsupported lane initializes");
    assert!(matches!(
        component.status(),
        LocalEmbeddingsStatus::Disabled { reason } if reason == "local_embeddings_unsupported"
    ));
    let health = CompositeComponent::health(&component).await;
    assert_eq!(
        health.metrics.expect("metrics")["local_embeddings_state"],
        "unsupported"
    );
}

fn copy_fixture_to(dir: &Path) {
    for entry in std::fs::read_dir(fixture_dir()).expect("fixture dir") {
        let entry = entry.expect("fixture entry");
        std::fs::copy(entry.path(), dir.join(entry.file_name())).expect("copy fixture file");
    }
}

fn config_for(dir: &Path, ort: &(PathBuf, String)) -> LocalEmbeddingsConfig {
    LocalEmbeddingsConfig {
        bundle_dir: dir.to_path_buf(),
        bundle_manifest_sha256: None,
        ort_library: ort.0.clone(),
        ort_library_sha256: ort.1.clone(),
        limits: LocalEmbeddingsLimits::default(),
    }
}

/// Pre-ORT rejection tests use a syntactically valid ORT identity and never load the library.
fn pre_ort_identity() -> (PathBuf, String) {
    (
        PathBuf::from("/nonexistent/libonnxruntime.so"),
        "1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef".to_owned(),
    )
}

async fn initialize(config: LocalEmbeddingsConfig) -> LocalEmbeddingsComponent {
    let component = LocalEmbeddingsComponent::new(Some(config));
    component
        .initialize()
        .await
        .expect("expected artifact faults never fail initialization");
    component.load_for_test().await;
    component
}

fn disabled_reason(component: &LocalEmbeddingsComponent) -> String {
    match component.status() {
        LocalEmbeddingsStatus::Disabled { reason } => reason,
        other => panic!("expected a disabled lane, got {other:?}"),
    }
}

/// The ordinary lane, with real tiny fixture bytes; either file fails before native inference.
#[cfg(target_os = "linux")]
#[tokio::test]
async fn a_checked_start_waits_to_verify_assets_but_never_loads_changed_bytes() {
    use host_runtime::generation::{DEFERRED_MODEL, DEFERRED_ORT};

    checked_start_load_refuses_changed(DEFERRED_MODEL, "artifact hash mismatch: model.onnx").await;
    checked_start_load_refuses_changed(DEFERRED_ORT, "ONNX Runtime library hash mismatch").await;
}

#[cfg(target_os = "linux")]
fn stage_check_fixture(root: &Path, store: &host_runtime::generation::GenerationStore) -> String {
    use host_runtime::generation::{DEFERRED_MODEL, DEFERRED_ORT, SourceSpec, StageMeta};

    let source = |rel_path: String, source: PathBuf| SourceSpec {
        rel_path,
        source,
        executable: false,
        expected_size: None,
        expected_sha256: None,
    };
    let bundle = Path::new(DEFERRED_MODEL).parent().unwrap();
    let mut sources: Vec<_> = std::fs::read_dir(fixture_dir())
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            source(
                bundle.join(entry.file_name()).to_str().unwrap().to_owned(),
                entry.path(),
            )
        })
        .collect();
    let ort_stub = root.join("ort-stub");
    std::fs::write(&ort_stub, b"must never be loaded in this test").unwrap();
    sources.push(source(DEFERRED_ORT.to_owned(), ort_stub));
    store
        .stage_and_promote(
            &sources,
            &StageMeta {
                target: "linux-x64-gnu".into(),
                release_contract_sha256: "a".repeat(64),
                inputs_lock_sha256: "b".repeat(64),
                source_payload_manifest_sha256: "c".repeat(64),
            },
            &Default::default(),
        )
        .unwrap()
}

#[cfg(target_os = "linux")]
#[test]
fn a_full_start_repairs_only_masked_owner_permissions_on_the_check_directory() {
    use std::os::unix::fs::{PermissionsExt as _, symlink};

    use host_runtime::generation::GenerationStore;
    use host_runtime::lifecycle::LifecycleTransactionLock;

    let root = tempfile::tempdir().unwrap();
    let tx = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
    let store = GenerationStore::open(Some(root.path())).unwrap();
    let digest = stage_check_fixture(root.path(), &store);
    let full = store.validate(&digest).unwrap();
    let checks = store.root().join("generation-checks");
    std::fs::create_dir(&checks).unwrap();
    let set_mode = |path: &Path, mode| {
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    let mode = |path: &Path| std::fs::metadata(path).unwrap().permissions().mode() & 0o7777;
    for masked in [0o500, 0o000] {
        set_mode(&checks, masked);
        assert!(store.validate_checked_start(&digest).is_none());
        assert_eq!(mode(&checks), masked, "the reader does not repair it");
        store.remember_start_check(&full, &tx).unwrap();
        assert_eq!(mode(&checks), 0o700);
        let reopened = GenerationStore::open_probe(Some(root.path()))
            .unwrap()
            .unwrap();
        assert!(reopened.validate_checked_start(&digest).is_some());
    }
    for unsafe_mode in [0o755, 0o1700] {
        set_mode(&checks, unsafe_mode);
        assert!(store.remember_start_check(&full, &tx).is_err());
        assert_eq!(mode(&checks), unsafe_mode);
        assert!(store.validate_checked_start(&digest).is_none());
    }
    set_mode(&checks, 0o700);
    std::fs::remove_dir_all(&checks).unwrap();
    let other = root.path().join("not-checks");
    std::fs::create_dir(&other).unwrap();
    set_mode(&other, 0o500);
    symlink(&other, &checks).unwrap();
    assert!(store.remember_start_check(&full, &tx).is_err());
    assert_eq!(mode(&other), 0o500);
    assert!(store.validate_checked_start(&digest).is_none());
}

#[cfg(target_os = "linux")]
async fn checked_start_load_refuses_changed(rel_path: &str, mismatch: &str) {
    use std::os::unix::fs::PermissionsExt as _;

    use host_runtime::generation::{
        DEFERRED_MODEL, DEFERRED_ORT, EMBEDDING_BUNDLE, GenerationStore,
    };
    use host_runtime::lifecycle::LifecycleTransactionLock;
    use host_runtime::local_embeddings::GenerationLoadCheck;

    let root = tempfile::tempdir().unwrap();
    let tx = LifecycleTransactionLock::acquire_exclusive(Some(root.path())).unwrap();
    let store = GenerationStore::open(Some(root.path())).unwrap();
    let digest = stage_check_fixture(root.path(), &store);
    let bundle = Path::new(DEFERRED_MODEL).parent().unwrap();
    let current = store.root().join("generations").join(&digest);
    let stamp = store
        .root()
        .join("generation-checks")
        .join(format!("{digest}.v1"));
    let full = store.validate(&digest).unwrap();
    assert!(store.validate_checked_start(&digest).is_none());
    store.remember_start_check(&full, &tx).unwrap();
    let recorded = std::fs::read(&stamp).expect("full check records its stamp");
    let restore_stamp = |bytes: &[u8]| {
        std::fs::write(&stamp, bytes).unwrap();
        std::fs::set_permissions(&stamp, std::fs::Permissions::from_mode(0o600)).unwrap();
    };
    let shape = store.validate_checked_start(&digest).unwrap();
    assert!(
        store.validate(&digest).is_ok(),
        "the old full checker accepts the same tree"
    );

    store.forget_start_check(&digest).unwrap();
    store.remember_start_check(&shape, &tx).unwrap();
    assert!(
        !stamp.exists(),
        "a shape check cannot issue a full-check stamp"
    );
    store.remember_start_check(&full, &tx).unwrap();

    let path = current.join(rel_path);
    let mut changed = std::fs::read(&path).unwrap();
    changed[0] ^= 1;
    std::fs::write(&path, &changed).unwrap();
    assert!(
        store.validate_checked_start(&digest).is_some(),
        "the stamp defers content, not shape"
    );
    assert!(store.validate(&digest).is_err());
    assert!(stamp.exists(), "general validation is read-only");
    assert!(
        store
            .confirm_for_start(&digest, &tx, &mut |_| Ok(()), false)
            .unwrap()
            .is_none(),
        "restart still checks the bytes"
    );
    assert!(!stamp.exists(), "a rejected full start retires the stamp");
    restore_stamp(&recorded);
    std::fs::write(&path, &changed[1..]).unwrap();
    assert!(
        store.validate_checked_start(&digest).is_none(),
        "shape still checks the size"
    );
    std::fs::write(&path, &changed).unwrap();
    let mut wrong = recorded.clone();
    wrong[0] = if wrong[0] == b'0' { b'1' } else { b'0' };
    restore_stamp(&wrong);
    assert!(
        store
            .confirm_for_start(&digest, &tx, &mut |_| Ok(()), true)
            .unwrap()
            .is_none(),
        "a stamp naming another digest cannot defer a check"
    );
    assert!(
        !stamp.exists(),
        "a rejected fallback full check retires the stamp"
    );
    restore_stamp(&recorded);
    let stamped = store.validate_checked_start(&digest).unwrap();
    let pin = |name: &str| {
        stamped
            .manifest
            .files
            .iter()
            .find(|file| file.path == name)
            .unwrap()
    };
    let mut config = config_for(
        &stamped.descriptor_root_path().join(bundle),
        &(
            stamped.descriptor_root_path().join(DEFERRED_ORT),
            pin(DEFERRED_ORT).sha256.clone(),
        ),
    );
    config.bundle_manifest_sha256 = Some(pin(EMBEDDING_BUNDLE).sha256.clone());
    let component = LocalEmbeddingsComponent::with_generation_check(
        Some(config),
        Some(GenerationLoadCheck {
            generation: digest,
            deferred_model: Some(pin(DEFERRED_MODEL).clone()),
            store,
        }),
    );
    component.initialize().await.unwrap();
    assert!(matches!(component.status(), LocalEmbeddingsStatus::Idle));
    component.load_for_test().await;
    let reason = disabled_reason(&component);
    assert!(reason.contains(mismatch), "{reason}");
    assert!(
        !stamp.exists(),
        "a failed load removes its stamp, even with the lifecycle lock held"
    );
    assert!(tx.is_exclusive());
    assert_eq!(
        std::fs::read(path).unwrap(),
        changed,
        "the loader never deletes payload bytes"
    );
}

async fn expect_disabled_with(mutate: impl FnOnce(&Path), expected_fragment: &str) {
    let dir = tempfile::tempdir().expect("temp bundle dir");
    copy_fixture_to(dir.path());
    mutate(dir.path());
    let component = initialize(config_for(dir.path(), &pre_ort_identity())).await;
    let reason = disabled_reason(&component);
    assert!(
        reason.contains(expected_fragment),
        "reason {reason:?} does not mention {expected_fragment:?}"
    );
}

/// Infeasible limits fail host startup before bundle activation begins.
async fn expect_limits_fail_startup(
    mutate: impl FnOnce(&mut LocalEmbeddingsLimits),
    expected_fragment: &str,
) {
    let dir = tempfile::tempdir().expect("temp bundle dir");
    copy_fixture_to(dir.path());
    let mut config = config_for(dir.path(), &pre_ort_identity());
    mutate(&mut config.limits);
    let component = LocalEmbeddingsComponent::new(Some(config));
    let error = component
        .initialize()
        .await
        .expect_err("infeasible limits must fail initialization");
    assert!(
        matches!(component.status(), LocalEmbeddingsStatus::Disabled { .. }),
        "failed initialization must not publish a starting lane"
    );
    let reason = error.to_string();
    assert!(
        reason.contains(expected_fragment),
        "error {reason:?} does not mention {expected_fragment:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn waiting_query_memory_bound_rejects_both_construction_paths() {
    // At default limits, K=4 is the largest feasible waiter count.
    // Available scratch after retained metadata is 182,781,184 bytes.
    // Each waiter slot consumes 2 * max_text_bytes + 256 + 65,536 = 2,162,944 bytes.
    // Queued text consumes max_queued_request_bytes = 67,108,864 bytes.
    // Queued metadata consumes 64 jobs * (2*64 + 64 * 960) = 3,940,352 bytes.
    // Worst-case parsing consumes 3 * 32 MiB + 64 * 640 + 4096 = 100,708,352 bytes.
    // K = 4 consumes 182,572,288 bytes, within the 182,781,184-byte scratch bound.
    // K = 5 consumes 184,735,232 bytes, exceeding the 182,781,184-byte scratch bound.
    const BOUNDARY: usize = 4;

    // K=4, the largest feasible value, constructs on both paths.
    let accepted = LocalEmbeddingsLimits {
        max_waiting_queries: BOUNDARY,
        ..LocalEmbeddingsLimits::default()
    };
    host_runtime::local_embeddings::bundle::load_bundle(&fixture_dir(), &accepted, None)
        .expect("the boundary configuration loads through the bundle path");
    LocalEmbeddingsComponent::ready_with_engine(test_lane(), DeterministicEngine::new(), accepted)
        .expect("the boundary configuration constructs through the engine path");

    // Five waiter slots exceed the scratch bound on both construction paths.
    expect_limits_fail_startup(
        |limits| limits.max_waiting_queries = BOUNDARY + 1,
        "query admission capacity requires",
    )
    .await;

    let limits = LocalEmbeddingsLimits {
        max_waiting_queries: BOUNDARY + 1,
        ..LocalEmbeddingsLimits::default()
    };
    let error = match LocalEmbeddingsComponent::ready_with_engine(
        test_lane(),
        DeterministicEngine::new(),
        limits,
    ) {
        Ok(_) => panic!("the ready-engine seam must apply serving-limit validation"),
        Err(error) => error,
    };
    assert!(
        error
            .to_string()
            .contains("query admission capacity requires")
    );
}

fn edit_manifest(dir: &Path, edit: impl FnOnce(&mut serde_json::Value)) {
    let path = dir.join("manifest.json");
    let mut manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(&path).expect("manifest")).expect("manifest json");
    edit(&mut manifest);
    std::fs::write(&path, serde_json::to_vec(&manifest).expect("serialize")).expect("write");
}

fn edit_certified_manifest(dir: &Path, edit: impl FnOnce(&mut serde_json::Value)) {
    edit_manifest(dir, |value| {
        edit(value);
        let manifest: host_runtime::local_embeddings::bundle::BundleManifest =
            serde_json::from_value(value.clone()).expect("edited manifest");
        value["fingerprint"] =
            host_runtime::local_embeddings::bundle::canonical_fingerprint(&manifest).into();
    });
}

#[test]
fn bundles_require_bpe_dropout_to_be_disabled() {
    for dropout in [None, Some(0.0), Some(0.001), Some(0.5), Some(1.0)] {
        let dir = tempfile::tempdir().expect("temp bundle dir");
        copy_fixture_to(dir.path());
        let path = dir.path().join("tokenizer.json");
        let mut tokenizer: serde_json::Value =
            serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        tokenizer["model"] = serde_json::json!({
            "type": "BPE",
            "dropout": dropout,
            "unk_token": "[UNK]",
            "vocab": {"[PAD]": 0, "[UNK]": 1, "a": 2, "b": 3, "ab": 4},
            "merges": [["a", "b"]]
        });
        let bytes = serde_json::to_vec(&tokenizer).unwrap();
        tokenizers::Tokenizer::from_bytes(&bytes)
            .expect("the dropout fixture is a valid tokenizer");
        std::fs::write(path, &bytes).unwrap();
        edit_certified_manifest(dir.path(), |m| {
            m["tokenizer"]["tokenizer"]["sha256"] = sha256_hex(&bytes).into()
        });
        let result = host_runtime::local_embeddings::bundle::load_bundle(
            dir.path(),
            &LocalEmbeddingsLimits::default(),
            None,
        );
        if dropout.is_some_and(|p| p > 0.0) {
            let error = match result {
                Err(error) => error,
                Ok(_) => {
                    panic!("an exact-count bundle must reject enabled BPE dropout: {dropout:?}")
                }
            };
            assert!(
                error.to_string().contains("BPE dropout must be disabled"),
                "{error}"
            );
        } else {
            result.expect("a tokenizer with disabled dropout remains valid");
        }
    }
}

fn corpus() -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(fixture_dir().join("corpus.json")).expect("corpus"))
        .expect("corpus json")
}

// ---------------------------------------------------------------------------
// Pre-ORT rejection paths disable LocalEmbeddings before native model construction and do not require an ONNX Runtime library.
// ---------------------------------------------------------------------------

#[tokio::test]
async fn unconfigured_component_is_disabled_not_fatal() {
    let component = LocalEmbeddingsComponent::new(None);
    component.initialize().await.expect("initialize");
    assert!(disabled_reason(&component).contains("no bundle configured"));

    let outcome = component
        .bind(
            host_runtime::RouteHandle {
                channel: 1,
                epoch: 1,
            },
            identity(),
        )
        .await;
    match outcome {
        host_runtime::BindOutcome::Reject { code, .. } => assert_eq!(code, "artifact_invalid"),
        host_runtime::BindOutcome::Accept => panic!("a disabled lane must not accept binds"),
    }
    assert_eq!(
        component.health().await.status,
        host_runtime::HealthStatus::Degraded
    );
    // A lane that rejects every bind does not consume a general handler-task slot during query admission; a host reserving all but one slot still starts.
    assert_eq!(
        component.resources().general_task_hold_bound,
        0,
        "a disabled lane must declare no parked general handler tasks"
    );
    // A serving lane must fit the running query and every allowed waiter within the host's general handler-task limit.
    let ready = LocalEmbeddingsComponent::ready_with_engine(
        test_lane(),
        DeterministicEngine::new(),
        LocalEmbeddingsLimits {
            max_waiting_queries: 2,
            max_queued_request_bytes: 8 * 1024 * 1024,
            ..LocalEmbeddingsLimits::default()
        },
    )
    .expect("two waiters fit the default scratch pool");
    assert_eq!(ready.resources().general_task_hold_bound, 3);
}

fn identity() -> host_runtime::RouteIdentity {
    host_runtime::RouteIdentity {
        project_root: PathBuf::from("/workspace/project"),
        harness: "opencode".to_owned(),
        session: "s1".to_owned(),
        principal: None,
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: std::collections::BTreeMap::new(),
        provider_addresses: Default::default(),
    }
}

#[tokio::test]
async fn one_bit_changes_to_each_artifact_disable_the_lane() {
    for name in [
        "model.onnx",
        "embedding.bin",
        "tokenizer.json",
        "config.json",
        "special_tokens_map.json",
        "tokenizer_config.json",
        "corpus.json",
    ] {
        expect_disabled_with(
            move |dir| {
                let path = dir.join(name);
                let mut bytes = std::fs::read(&path).expect("artifact");
                let last = bytes.len() - 1;
                bytes[last] ^= 0x01;
                std::fs::write(&path, bytes).expect("write");
            },
            "hash mismatch",
        )
        .await;
    }
}

#[tokio::test]
async fn bundle_content_faults_disable_the_lane() {
    expect_disabled_with(
        |dir| std::fs::remove_file(dir.join("embedding.bin")).expect("remove"),
        "missing",
    )
    .await;
    expect_disabled_with(
        |dir| std::fs::write(dir.join("extra-initializer.bin"), b"x").expect("write"),
        "unlisted",
    )
    .await;
    // The listed entry set makes this case reach symlink rejection before unlisted-entry rejection.
    // Artifacts open with `O_NOFOLLOW`, so the symlink fails with `ELOOP` and its target never has to exist.
    expect_disabled_with(
        |dir| {
            let real = dir.join("model.onnx");
            std::fs::remove_file(&real).expect("remove");
            std::os::unix::fs::symlink("/nonexistent/elsewhere", &real).expect("symlink");
        },
        "not a regular file",
    )
    .await;
    expect_disabled_with(
        |dir| {
            let path = dir.join("manifest.json");
            let text = std::fs::read_to_string(&path).expect("manifest");
            let duplicated = text.replacen(
                "\"schema_version\":",
                "\"table_epoch\": 9, \"schema_version\":",
                1,
            );
            std::fs::write(&path, duplicated).expect("write");
        },
        "strict JSON",
    )
    .await;
    expect_disabled_with(
        |dir| {
            let path = dir.join("tokenizer_config.json");
            let contents = br#"{"model_max_length": 8}"#;
            std::fs::write(&path, contents).expect("write");
            edit_manifest(dir, |m| {
                m["tokenizer"]["tokenizer_config"]["sha256"] = sha256_hex(contents).into();
            });
        },
        "pad_token",
    )
    .await;
}

#[tokio::test]
async fn a_stale_fingerprint_disables_the_lane() {
    // Keeping `fingerprint` unchanged after an embedding-space edit serves a different embedding space under the same lane identity.
    // The digest stays well-formed: only its binding to the contents breaks.
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["fingerprint"] = "a1".repeat(32).into()),
        "canonical embedding-space fingerprint",
    )
    .await;
    // Changing `table_epoch` without updating `fingerprint` also invalidates the canonical fingerprint.
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["table_epoch"] = 9.into()),
        "canonical embedding-space fingerprint",
    )
    .await;
}

#[test]
fn the_committed_fixture_carries_its_canonical_fingerprint() {
    // `the_committed_fixture_carries_its_canonical_fingerprint` detects fixture fingerprint drift when ONNX Runtime is unavailable.
    let limits = LocalEmbeddingsLimits {
        max_text_bytes: 123_456,
        ..LocalEmbeddingsLimits::default()
    };
    let bundle = host_runtime::local_embeddings::bundle::load_bundle(&fixture_dir(), &limits, None)
        .unwrap_or_else(|error| panic!("{error}; {FIXTURE_LOAD_HINT}"));
    assert_eq!(bundle.max_text_bytes, limits.max_text_bytes);
    assert_eq!(
        bundle.manifest.fingerprint,
        host_runtime::local_embeddings::bundle::canonical_fingerprint(&bundle.manifest),
        "load_bundle admits a manifest only when it carries the crate's fingerprint"
    );
    // The literal is the fixture's committed fingerprint. Changed fixture data that both
    // encoders hash alike loads and fails at this comparison; an encoding disagreement
    // fails at the load above.
    assert_eq!(
        bundle.manifest.fingerprint,
        "3e126b1b83f890470fd871a3b65a9d6cc7ad4924b986e703b3f30795f0da9afc",
        "the committed fixture fingerprint changed; {PINNED_FINGERPRINT_HINT}"
    );
}

/// The generation manifest hashes the bundle manifest, which hashes every artifact.
/// The loader rejects a bundle whose manifest digest differs from the generation's committed digest.
/// A bundle swapped after generation validation can change embedding bytes while the selection remains valid.
#[test]
fn a_bundle_manifest_outside_the_committed_digest_does_not_load() {
    let limits = LocalEmbeddingsLimits::default();
    let manifest_bytes =
        std::fs::read(fixture_dir().join("manifest.json")).expect("fixture manifest");
    let committed = sha256_hex(&manifest_bytes);

    host_runtime::local_embeddings::bundle::load_bundle(&fixture_dir(), &limits, Some(&committed))
        .expect("the digest the generation committed admits the bundle it names");

    let other = sha256_hex(b"a manifest this generation never staged");
    let Err(error) =
        host_runtime::local_embeddings::bundle::load_bundle(&fixture_dir(), &limits, Some(&other))
    else {
        panic!("a manifest outside the committed digest must not load");
    };
    assert!(
        error
            .0
            .contains("does not match the digest its generation committed"),
        "unexpected rejection: {}",
        error.0
    );
}

/// Host limits that contradict the manifest's own serving bounds disable the lane before ORT loads.
#[tokio::test]
async fn limits_incoherent_with_the_manifest_disable_the_lane_before_ort() {
    type IncoherentLimit = (fn(&mut LocalEmbeddingsLimits), [&'static str; 2]);
    let cases: [IncoherentLimit; 2] = [
        // `recommended_page_size` must not exceed `max_batch_items` because clients receive the recommendation verbatim while admission rejects larger batches.
        (
            |limits| limits.max_batch_items = 8,
            ["recommended batch rows", "max batch items"],
        ),
        (
            |limits| limits.max_retained_result_bytes = 1,
            ["maximum batch result", "retained-result limit"],
        ),
    ];
    for (mutate, fragments) in cases {
        let dir = tempfile::tempdir().expect("temp bundle dir");
        copy_fixture_to(dir.path());
        let mut config = config_for(dir.path(), &pre_ort_identity());
        mutate(&mut config.limits);
        let component = initialize(config).await;
        let reason = disabled_reason(&component);
        for fragment in fragments {
            assert!(
                reason.contains(fragment),
                "reason {reason:?} does not mention {fragment:?}"
            );
        }
    }
}

#[tokio::test]
async fn incoherent_host_serving_limits_fail_startup_before_ort() {
    expect_limits_fail_startup(|limits| limits.max_text_bytes = 3, "UTF-8 code point").await;
    expect_limits_fail_startup(|limits| limits.max_batch_items = 0, "max batch items").await;
    expect_limits_fail_startup(|limits| limits.max_retained_jobs = 0, "retained job count").await;
    expect_limits_fail_startup(|limits| limits.max_queued_jobs = 0, "queued job count").await;
    expect_limits_fail_startup(
        |limits| limits.retention = std::time::Duration::ZERO,
        "result retention",
    )
    .await;
    expect_limits_fail_startup(
        |limits| limits.max_queued_request_bytes = limits.max_batch_text_bytes as u64 - 1,
        "queued request bytes",
    )
    .await;
}

#[tokio::test]
async fn manifest_field_bounds_disable_the_lane() {
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["schema_version"] = 2.into()),
        "schema version",
    )
    .await;
    // `table_epoch` must not exceed 9_007_199_254_740_991 because JSON clients represent it as a number.
    // constraint mismatch.
    expect_disabled_with(
        |dir| {
            edit_manifest(dir, |m| {
                m["table_epoch"] = serde_json::Value::from(9_007_199_254_740_992u64)
            })
        },
        "table_epoch out of bounds",
    )
    .await;
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["model_file"]["name"] = "/etc/passwd".into()),
        "path separator",
    )
    .await;
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["model_file"]["name"] = "..".into()),
        "reserved",
    )
    .await;
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["model_file"]["sha256"] = "0".repeat(64).into()),
        "placeholder",
    )
    .await;
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["model_file"]["sha256"] = "abc123".into()),
        "64 lowercase hex",
    )
    .await;
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["pooling"] = "max".into()),
        "pooling",
    )
    .await;
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["quantization"] = "int4".into()),
        "quantization",
    )
    .await;
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["output"] = serde_json::json!({"name": "logits"})),
        "allowlisted",
    )
    .await;
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["output"] = serde_json::json!({"index": 8})),
        "bound",
    )
    .await;
    expect_disabled_with(
        |dir| {
            edit_manifest(dir, |m| {
                m["output"] = serde_json::json!({"name": "last_hidden_state", "index": 0})
            })
        },
        "exactly one",
    )
    .await;
    expect_disabled_with(|dir| edit_manifest(dir, |m| m["dims"] = 0.into()), "dims").await;
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["max_tokens"] = 16.into()),
        "model_max_length",
    )
    .await;
    expect_disabled_with(
        |dir| edit_manifest(dir, |m| m["unexpected_field"] = 1.into()),
        "schema invalid",
    )
    .await;
}

#[tokio::test]
async fn missing_bundle_directory_disables_the_lane() {
    let dir = tempfile::tempdir().expect("temp dir");
    let gone = dir.path().join("never-created");
    let component = initialize(config_for(&gone, &pre_ort_identity())).await;
    assert!(disabled_reason(&component).contains("missing"));
}

// ---------------------------------------------------------------------------
// Tests exercise native paths only when a certified ONNX Runtime library is available to this process.
// Native inference must be repeatable within tolerance, not bit-exact.
// ---------------------------------------------------------------------------

#[tokio::test]
#[ignore = "requires EIDNARA_LOCAL_EMBEDDINGS_TEST_ORT_LIBRARY; run with --ignored"]
async fn certified_bundle_loads_and_serves_expected_vectors() {
    let ort = ort_library();
    let dir = tempfile::tempdir().expect("temp bundle dir");
    copy_fixture_to(dir.path());
    let component = initialize(config_for(dir.path(), &ort)).await;
    let lane = match component.status() {
        LocalEmbeddingsStatus::Ready(lane) => lane,
        other => panic!("expected a ready lane, got {other:?}"),
    };
    assert_eq!(lane.model, "tiny-test-model");
    assert_eq!(lane.dims, 8);
    assert_eq!(lane.table_epoch, 1);
    assert_eq!(lane.recommended_rows, 16);

    let corpus = corpus();
    let tolerance = corpus["tolerance"].as_f64().expect("tolerance") as f32;
    for item in corpus["items"].as_array().expect("items") {
        let text = item["text"].as_str().expect("text");
        let expected: Vec<f32> = item["expected"]
            .as_array()
            .expect("expected")
            .iter()
            .map(|v| v.as_f64().expect("component") as f32)
            .collect();
        let got = component.embed_blocking(&[text]).expect("embed");
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].len(), expected.len(), "dims for {text}");
        for (g, e) in got[0].iter().zip(&expected) {
            assert!(
                (g - e).abs() <= tolerance,
                "component drift beyond tolerance for {text}"
            );
        }
    }

    let first = component
        .embed_blocking(&["alpha beta gamma"])
        .expect("embed");
    let second = component
        .embed_blocking(&["alpha beta gamma"])
        .expect("embed");
    for (a, b) in first[0].iter().zip(&second[0]) {
        assert!((a - b).abs() <= tolerance);
    }

    // The tokenizer truncates at `max_tokens`, so later tokens cannot change the vector.
    let truncated = component
        .embed_blocking(&["alpha beta gamma delta epsilon zeta eta theta"])
        .expect("embed");
    let overflowing = component
        .embed_blocking(&["alpha beta gamma delta epsilon zeta eta theta iota kappa"])
        .expect("embed");
    for (a, b) in truncated[0].iter().zip(&overflowing[0]) {
        assert!((a - b).abs() <= tolerance);
    }

    // The in-process count from the same verified bytes sees the whole text, so the preflight refuses what the wire path silently truncates.
    let limits = host_runtime::local_embeddings::EmbeddingInputLimits::of_lane(&lane);
    let admitted = component
        .preflight_embedding(limits, "alpha beta gamma delta epsilon zeta eta theta")
        .expect("eight words fit the eight-token window");
    assert_eq!(admitted.tokens().get(), 8);
    assert_eq!(
        component.preflight_embedding(
            limits,
            "alpha beta gamma delta epsilon zeta eta theta iota kappa"
        ),
        Err(
            host_runtime::local_embeddings::DenseUnavailable::TokenOverflow {
                tokens: host_runtime::local_embeddings::embed_tokens::EmbedTokens::new(10),
                max_tokens: host_runtime::local_embeddings::embed_tokens::EmbedTokens::new(8),
            }
        )
    );

    // Zero-token inputs are refused before native inference.
    for text in ["", "   "] {
        match component.embed_blocking(&[text]) {
            Err(InferenceError::Input(_)) => {}
            other => panic!("expected an input rejection for {text:?}, got {other:?}"),
        }
    }
    assert!(matches!(
        component.status(),
        LocalEmbeddingsStatus::Ready(_)
    ));
}

#[tokio::test]
#[ignore = "requires EIDNARA_LOCAL_EMBEDDINGS_PRODUCTION_BUNDLE and EIDNARA_LOCAL_EMBEDDINGS_TEST_ORT_LIBRARY; run with --ignored"]
async fn production_bundle_from_environment_certifies_offline() {
    let bundle_dir = std::env::var_os("EIDNARA_LOCAL_EMBEDDINGS_PRODUCTION_BUNDLE")
        .map(PathBuf::from)
        .expect(
            "EIDNARA_LOCAL_EMBEDDINGS_PRODUCTION_BUNDLE must name a certified production bundle",
        );
    let ort = ort_library();
    let component = initialize(config_for(&bundle_dir, &ort)).await;
    let lane = match component.status() {
        LocalEmbeddingsStatus::Ready(lane) => lane,
        other => panic!("production bundle did not certify: {other:?}"),
    };
    assert_eq!(lane.model, "gte-modernbert-base-f32");
    assert_eq!(lane.dims, 768);
    assert_eq!(lane.table_epoch, 1);
    // Certification built the serving session, so both ran with the process-fixed thread count.
    assert_eq!(
        host_runtime::local_embeddings::inference::CAPTURED_INTRA_THREADS
            .load(std::sync::atomic::Ordering::Relaxed),
        host_runtime::local_embeddings::inference::inference_threads()
    );

    let corpus: serde_json::Value = serde_json::from_slice(
        &std::fs::read(bundle_dir.join("corpus.json")).expect("production corpus"),
    )
    .expect("production corpus json");
    let tolerance = corpus["tolerance"].as_f64().expect("tolerance") as f32;
    let mut captured = Vec::new();
    for item in corpus["items"].as_array().expect("items") {
        let text = item["text"].as_str().expect("text");
        let expected: Vec<f32> = item["expected"]
            .as_array()
            .expect("expected")
            .iter()
            .map(|value| value.as_f64().expect("component") as f32)
            .collect();
        let vectors = component.embed_blocking(&[text]).expect("embed");
        captured.push(serde_json::json!({"text": text, "expected": vectors[0]}));
        for (got, expected) in vectors[0].iter().zip(expected) {
            assert!((got - expected).abs() <= tolerance);
        }
    }
    if let Some(path) = std::env::var_os("EIDNARA_LOCAL_EMBEDDINGS_CAPTURE_CORPUS") {
        let output = serde_json::json!({"tolerance": 0.0001, "items": captured});
        std::fs::write(
            path,
            serde_json::to_vec(&output).expect("serialize captured corpus"),
        )
        .expect("write captured corpus");
    }
}

#[tokio::test]
#[ignore = "requires EIDNARA_LOCAL_EMBEDDINGS_TEST_ORT_LIBRARY; run with --ignored"]
async fn wrong_but_dimension_compatible_output_fails_certification() {
    let ort = ort_library();
    let dir = tempfile::tempdir().expect("temp bundle dir");
    copy_fixture_to(dir.path());
    edit_certified_manifest(dir.path(), |m| {
        m["output"] = serde_json::json!({"name": "token_embeddings"});
    });
    let component = initialize(config_for(dir.path(), &ort)).await;
    assert!(disabled_reason(&component).contains("semantic certification"));
}

#[tokio::test]
#[ignore = "requires EIDNARA_LOCAL_EMBEDDINGS_TEST_ORT_LIBRARY; run with --ignored"]
async fn wrong_pooling_fails_certification() {
    let ort = ort_library();
    let dir = tempfile::tempdir().expect("temp bundle dir");
    copy_fixture_to(dir.path());
    edit_certified_manifest(dir.path(), |m| m["pooling"] = "cls".into());
    let component = initialize(config_for(dir.path(), &ort)).await;
    assert!(disabled_reason(&component).contains("semantic certification"));
}

#[tokio::test]
#[ignore = "requires EIDNARA_LOCAL_EMBEDDINGS_TEST_ORT_LIBRARY; run with --ignored"]
async fn wrong_ort_identity_disables_the_lane() {
    let ort = ort_library();
    let dir = tempfile::tempdir().expect("temp bundle dir");
    copy_fixture_to(dir.path());

    let mut wrong_hash = config_for(dir.path(), &ort);
    wrong_hash.ort_library_sha256 =
        "1234567890abcdef1234567890abcdef1234567890abcdef1234567890abcdef".to_owned();
    let component = initialize(wrong_hash).await;
    assert!(disabled_reason(&component).contains("hash mismatch"));

    let mut missing = config_for(dir.path(), &ort);
    missing.ort_library = dir.path().join("libnothere.so");
    let component = initialize(missing).await;
    assert!(disabled_reason(&component).contains("missing"));

    let mut placeholder = config_for(dir.path(), &ort);
    placeholder.ort_library_sha256 = "0".repeat(64);
    let component = initialize(placeholder).await;
    assert!(disabled_reason(&component).contains("not a real digest"));
}

// ---------------------------------------------------------------------------
// The component's incarnation tracker owns the blocking load.
// The blocking load cannot outlive the component's shutdown drain or instance lock.
// ---------------------------------------------------------------------------

/// One gate closure queues later `spawn_blocking` calls because the runtime has one blocking thread.
fn single_blocking_thread_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .max_blocking_threads(1)
        .build()
        .expect("test runtime")
}

/// The gate occupies the runtime's only blocking thread until its sender drops.
/// The component's bundle-load `spawn_blocking` call stays queued behind the gate.
fn blocking_pool_gate() -> (std::sync::mpsc::Sender<()>, tokio::task::JoinHandle<()>) {
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let gate = tokio::task::spawn_blocking(move || {
        let _ = rx.recv();
    });
    (tx, gate)
}

#[test]
fn a_required_load_keeps_shutdown_waiting_until_it_stops() {
    single_blocking_thread_runtime().block_on(async {
        let dir = tempfile::tempdir().expect("temp bundle dir");
        copy_fixture_to(dir.path());
        let component =
            LocalEmbeddingsComponent::new(Some(config_for(dir.path(), &pre_ort_identity())));
        component.initialize().await.expect("initialize");
        let (gate_tx, gate) = blocking_pool_gate();

        component.require();
        assert!(matches!(
            component.status(),
            LocalEmbeddingsStatus::Starting
        ));

        // The load has not run, so the incarnation tracker still owns it; shutdown's drain must wait.
        let waited = tokio::time::timeout(Duration::from_millis(200), component.shutdown()).await;
        assert!(
            waited.is_err(),
            "shutdown must wait for the queued blocking load"
        );

        drop(gate_tx);
        gate.await.expect("gate closure joins");
        tokio::time::timeout(Duration::from_secs(10), component.shutdown())
            .await
            .expect("shutdown completes once the blocking load stopped")
            .expect("local_embeddings shutdown returns cleanly");

        // Shutdown writes the last state, whatever the load it joined came to, and nothing asks the lane back.
        component.require();
        assert!(matches!(
            component.status(),
            LocalEmbeddingsStatus::Disabled { reason } if reason.contains("shut down")
        ));
    });
}

/// The bundle directory does not exist, so a load that began would leave the lane disabled with its reason. The one blocking thread is held across the first bind, so the load it begins cannot settle ahead of the checks.
#[test]
fn a_configured_lane_is_idle_and_healthy_until_a_bind_asks_for_it() {
    single_blocking_thread_runtime().block_on(async {
        let dir = tempfile::tempdir().expect("temp dir");
        let gone = dir.path().join("never-created");
        let component = LocalEmbeddingsComponent::new(Some(config_for(&gone, &pre_ort_identity())));
        component.initialize().await.expect("initialize");
        SecondaryComponent::activate(&component)
            .await
            .expect("activation has nothing to do");
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert!(matches!(component.status(), LocalEmbeddingsStatus::Idle));
        let health = component.health().await;
        assert_eq!(health.status, host_runtime::HealthStatus::Ok);
        assert_eq!(
            health.metrics.expect("metrics")["local_embeddings_state"],
            "idle"
        );

        let bind = || {
            component.bind(
                host_runtime::RouteHandle {
                    channel: 1,
                    epoch: 1,
                },
                identity(),
            )
        };
        let code = |outcome: host_runtime::BindOutcome| match outcome {
            host_runtime::BindOutcome::Reject { code, .. } => code,
            host_runtime::BindOutcome::Accept => panic!("no bind can be served"),
        };
        let (gate_tx, gate) = blocking_pool_gate();
        assert_eq!(code(bind().await), "module_reloading");
        assert!(
            matches!(component.status(), LocalEmbeddingsStatus::Starting),
            "the refused bind has begun the load"
        );
        drop(gate_tx);
        gate.await.expect("gate closure joins");
        component.load_for_test().await;
        assert!(disabled_reason(&component).contains("missing"));
        assert_eq!(code(bind().await), "artifact_invalid");
        // A lane that has settled is not loaded a second time.
        component.require();
        assert!(disabled_reason(&component).contains("missing"));
    });
}

fn host_config(data_root: &Path) -> host_runtime::HostConfig {
    host_runtime::HostConfig {
        data_dir: Some(data_root.to_path_buf()),
        daemon_ver: "eidnara-host/test".to_owned(),
        limits: host_runtime::HostLimits {
            max_resident_bytes: host_runtime::config::MIN_RESIDENT_BYTES * 2,
            ..Default::default()
        },
        ..Default::default()
    }
}

fn probe_composite()
-> StaticComposite<EchoPrimary, LocalEmbeddingsComponent, support::StubComponent> {
    StaticComposite::new(
        EchoPrimary,
        LocalEmbeddingsComponent::new(None),
        support::StubComponent::new("model_execution", "management_surface"),
    )
    .expect("distinct component ids")
}

#[test]
fn a_required_load_holds_the_instance_lock_until_it_stops() {
    single_blocking_thread_runtime().block_on(async {
        let bundle_dir = tempfile::tempdir().expect("temp bundle dir");
        copy_fixture_to(bundle_dir.path());
        let data_root = tempfile::tempdir().expect("temp data root");
        let (gate_tx, gate) = blocking_pool_gate();

        let local_embeddings =
            LocalEmbeddingsComponent::new(Some(config_for(bundle_dir.path(), &pre_ort_identity())));
        let composite = StaticComposite::new(
            EchoPrimary,
            local_embeddings.clone(),
            support::StubComponent::new("model_execution", "management_surface"),
        )
        .expect("distinct component ids");
        let shutdown = host_runtime::CancellationToken::new();
        let run_shutdown = shutdown.clone();
        let mut config = host_config(data_root.path());
        config.timing.shutdown_deadline = Duration::from_secs(20);
        let publication = host_runtime::runtime_dir_path(Some(data_root.path()))
            .expect("runtime dir")
            .join(host_runtime::CONNECTION_FILE_NAME);
        let host = tokio::spawn(async move { host_runtime::run(composite, config, run_shutdown).await });

        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        while std::fs::read(&publication).is_err() {
            assert!(
                tokio::time::Instant::now() < deadline,
                "the host must publish"
            );
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        local_embeddings.require();
        assert!(matches!(
            local_embeddings.status(),
            LocalEmbeddingsStatus::Starting
        ));

        // The lock refuses a successor until the queued load stops.
        shutdown.cancel();
        let refused = host_runtime::run(
            probe_composite(),
            host_config(data_root.path()),
            host_runtime::CancellationToken::new(),
        )
        .await;
        assert!(
            matches!(refused, Err(HostError::Instance(_))),
            "the lock must stay held while the blocking load is owned, got {refused:?}"
        );

        // Shutdown drains and the guard drops after the load completes.
        drop(gate_tx);
        gate.await.expect("gate closure joins");
        let result = host.await.expect("run task joins");
        assert!(
            result.is_ok(),
            "shutdown after publication drains gracefully, got {result:?}"
        );

        let deadline = tokio::time::Instant::now() + Duration::from_secs(10);
        loop {
            // With a pre-cancelled token, `run` acquires the lock, observes shutdown before initialization, and hands its guard to a reaper that releases it before listener startup or publication.
            // The reaper starts no listener and publishes nothing.
            let probe_shutdown = host_runtime::CancellationToken::new();
            probe_shutdown.cancel();
            let outcome = host_runtime::run(
                probe_composite(),
                host_config(data_root.path()),
                probe_shutdown,
            )
            .await;
            match outcome {
                Err(HostError::Instance(_)) => {}
                other => {
                    assert!(
                        matches!(other, Err(HostError::InitFailed(_))),
                        "a pre-cancelled probe reports its own aborted initialization, got {other:?}"
                    );
                    break;
                }
            }
            assert!(
                tokio::time::Instant::now() < deadline,
                "the lock must release once the blocking load stopped"
            );
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    });
}

/// Regeneration writes the fingerprint that `canonical_fingerprint` in
/// `tests/local_embeddings_fixture.rs` computes.
const FIXTURE_LOAD_HINT: &str = "when the fingerprint pre-image changes on purpose, \
    update canonical_fingerprint in tests/local_embeddings_fixture.rs \
    to match the crate and run EIDNARA_REGENERATE_FIXTURES=1 \
    cargo test --locked -p host-runtime --test local_embeddings_fixture; \
    when regeneration changes a fixture file, run the ONNX Runtime tests \
    that the module doc of tests/local_embeddings_fixture.rs names; \
    then review the fixture diff and, only if the new digest is intended, update the \
    fingerprint literal in the_committed_fixture_carries_its_canonical_fingerprint by hand";

const PINNED_FINGERPRINT_HINT: &str = "when regeneration changed a fixture file, run the ONNX Runtime tests \
    that the module doc of tests/local_embeddings_fixture.rs names, then review the fixture diff \
    and update this literal by hand only if the new digest is intended";
