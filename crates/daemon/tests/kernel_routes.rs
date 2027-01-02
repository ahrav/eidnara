//! Daemon-side kernel route proofs.

use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use daemon::kernel_route_fixtures::{
    DOMAIN, admission, commit_request, egress_request, eligibility_request, ingest_begin_request,
    ingest_finish_request, ingest_page_request, ingest_request, intent, place_decision_under,
    project_scope_spec, read_request, route_identity, route_request, seed_domain, sha256_hex,
    wire_intent,
};
use daemon::kernel_routes::KernelState;
use daemon::{Handler, dev_descriptor_at};
use host_runtime::{BindOutcome, CompositeComponent, HostInit, PrimaryComponent, RouteHandle};
use storage::{StorageBackend, StorageDescriptor};

fn init(descriptor: &StorageDescriptor) -> HostInit {
    HostInit {
        host_capabilities: Vec::new(),
        storage: Some(serde_json::to_value(descriptor).expect("storage descriptor serializes")),
    }
}

/// Wall-clock milliseconds, so manual samples carry realistic timestamps.
fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock after epoch")
        .as_millis() as i64
}

fn kernel_root(descriptor: &StorageDescriptor) -> PathBuf {
    let StorageBackend::Sqlite { path } = &descriptor.backend else {
        panic!("test descriptor is SQLite");
    };
    Path::new(path).parent().unwrap().join("kernel")
}

/// Writes a kernel file this build cannot read under `descriptor`'s root, ahead of the daemon's start.
fn write_unreadable_kernel_file(descriptor: &StorageDescriptor) {
    let root = kernel_root(descriptor);
    fs::create_dir_all(&root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    // A header shorter than SQLite's 100 bytes is neither pristine nor a kernel file.
    fs::write(root.join("kernel.sqlite"), b"not a database").unwrap();
}

/// A handler whose cache and kernel stores are open, bound to one route.
struct Daemon {
    _data: tempfile::TempDir,
    descriptor: StorageDescriptor,
    handler: Handler,
    route: RouteHandle,
    project: PathBuf,
}

impl Daemon {
    async fn start() -> Self {
        Self::start_with(Handler::new().without_user_tier_for_test()).await
    }

    async fn start_with(handler: Handler) -> Self {
        Self::start_in(tempfile::tempdir().unwrap(), handler, KernelState::Ready).await
    }

    /// A handler on the data directory `data`, whose kernel store's open ends in `state`.
    async fn start_in(data: tempfile::TempDir, handler: Handler, state: KernelState) -> Self {
        let descriptor = dev_descriptor_at(data.path().to_str().unwrap());
        // Disable kernel sampling so assertions observe the controlled timestamp.
        handler.disable_background_samplers_for_test();
        PrimaryComponent::initialize(&handler, init(&descriptor))
            .await
            .unwrap();
        PrimaryComponent::activate(&handler).await.unwrap();
        wait_for_state(&handler, state).await;
        let project = data.path().join("project");
        fs::create_dir_all(&project).unwrap();
        let route = RouteHandle {
            channel: 7,
            epoch: 1,
        };
        assert!(matches!(
            handler
                .bind(route, route_identity(&project, "test", "session-a"))
                .await,
            BindOutcome::Accept
        ));
        Self {
            _data: data,
            descriptor,
            handler,
            route,
            project,
        }
    }
}

async fn wait_for_state(handler: &Handler, expected: KernelState) {
    let started = Instant::now();
    loop {
        let state = handler.kernel_state();
        if state == expected {
            return;
        }
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "kernel state stayed {state:?}, expected {expected:?}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn activation_opens_the_kernel_store_beside_the_cache_store() {
    let daemon = Daemon::start().await;
    let StorageBackend::Sqlite { path } = &daemon.descriptor.backend else {
        panic!("test descriptor is SQLite");
    };
    assert!(Path::new(path).is_file(), "cache store at {path}");
    let root = kernel_root(&daemon.descriptor);
    assert!(root.join("kernel.sqlite").is_file());
    assert_eq!(
        fs::metadata(&root).unwrap().permissions().mode() & 0o777,
        0o700
    );
    assert!(daemon.handler.kernel_store_for_test().is_some());

    daemon.handler.shutdown().await.unwrap();
    assert_eq!(daemon.handler.kernel_state(), KernelState::Unavailable);
    assert!(daemon.handler.kernel_store_for_test().is_none());
}

#[tokio::test]
async fn a_second_daemon_on_the_same_root_starts_until_the_first_releases_its_lease() {
    let first = Daemon::start().await;
    let second = Handler::new();
    PrimaryComponent::initialize(&second, init(&first.descriptor))
        .await
        .unwrap();
    PrimaryComponent::activate(&second).await.unwrap();
    // The coordinator starts in `Starting`, so the assertion only proves the
    // kernel waited if the cache-store lease wait is already observable.
    let started = Instant::now();
    loop {
        let health = second.health().await;
        let waiting = health
            .metrics
            .as_ref()
            .is_some_and(|metrics| metrics["storage_lease_wait_elapsed_ms"].is_number());
        if waiting {
            break;
        }
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "second daemon never entered the storage lease wait: {health:?}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    assert_eq!(second.kernel_state(), KernelState::Starting);
    assert!(second.kernel_store_for_test().is_none());

    first.handler.shutdown().await.unwrap();
    wait_for_state(&second, KernelState::Ready).await;
    assert!(second.kernel_store_for_test().is_some());
    second.shutdown().await.unwrap();
}

/// A kernel store whose file cannot be read through the open's window is unavailable and no store that this build
/// cannot use, in the state and on a route; the start behind the repair opens it.
#[tokio::test]
async fn a_kernel_store_whose_file_cannot_be_read_is_unavailable_and_not_unsupported() {
    assert!(
        !rustix::process::geteuid().is_root(),
        "the mode below stops no read of root's"
    );
    let data = tempfile::tempdir().unwrap();
    let root = kernel_root(&dev_descriptor_at(data.path().to_str().unwrap()));
    fs::create_dir_all(root.parent().unwrap()).unwrap();
    drop(kernel::KernelStore::open(&root).unwrap());
    let mode = |mode| {
        let file = root.join("kernel.sqlite");
        fs::set_permissions(file, fs::Permissions::from_mode(mode)).unwrap();
    };
    mode(0o000);
    let handler = Handler::new().without_user_tier_for_test();
    handler.set_store_open_window_for_test(Duration::from_millis(60));
    let daemon = Daemon::start_in(data, handler, KernelState::Unavailable).await;
    assert_eq!(
        daemon.handler.kernel_unavailable_reason_for_test(),
        Some(daemon::kernel_routes::UnavailableReason::StoreUnavailable)
    );
    let request = read_with(&daemon.project, &json!({}));
    let answer = daemon.call(daemon.route, request).await;
    assert_state(&answer, "unavailable", Some("store_unavailable"));
    // The state is answered ahead of the body, whose further member no answer names, and with no member beside it.
    let unready = json!({"kind": "unavailable", "reason": "store_unavailable"});
    for method in ["kernel.project.show", "kernel.project.export"] {
        let mut ask = route_request(method, "session-a", &daemon.project);
        ask["ids"] = json!([]);
        let answer = daemon.call(daemon.route, ask).await;
        assert_eq!(answer, json!({"state": unready}), "{method}");
    }
    daemon.handler.shutdown().await.unwrap();

    mode(0o600);
    let Daemon { _data: data, .. } = daemon;
    let handler = Handler::new().without_user_tier_for_test();
    let daemon = Daemon::start_in(data, handler, KernelState::Ready).await;
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_kernel_file_this_build_cannot_read_leaves_the_kernel_unavailable() {
    let data = tempfile::tempdir().unwrap();
    let descriptor = dev_descriptor_at(data.path().to_str().unwrap());
    write_unreadable_kernel_file(&descriptor);

    let handler = Handler::new();
    PrimaryComponent::initialize(&handler, init(&descriptor))
        .await
        .unwrap();
    PrimaryComponent::activate(&handler).await.unwrap();
    wait_for_state(&handler, KernelState::Unavailable).await;
    assert!(handler.kernel_store_for_test().is_none());
    assert_eq!(
        handler.kernel_unavailable_reason_for_test(),
        Some(daemon::kernel_routes::UnavailableReason::StoreUnsupported)
    );
    // The cache store still answers, and the daemon samples the capture queue in it.
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let metrics = handler.health().await.metrics.expect("health metrics");
        if metrics["memory_capture"]["waiting"] == 0 {
            break;
        }
        assert!(Instant::now() < deadline, "{metrics}");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // The list of projects is not that store's part alone.
    assert!(handler.memory_store_for_test().is_some());
    assert!(handler.projects(deadline).await.is_none());
    let route = RouteHandle {
        channel: 3,
        epoch: 1,
    };
    assert!(matches!(
        handler
            .bind(route, route_identity(data.path(), "test", "s"))
            .await,
        BindOutcome::Accept
    ));
    handler.shutdown().await.unwrap();
}

/// Encodes a prepared response the way the transport would.
fn response_bytes(output: &daemon::dispatch::PreparedOutput) -> Vec<u8> {
    let measured = output.measure().expect("response measures");
    let mut bytes = Vec::with_capacity(measured.len());
    measured.write_to(&mut bytes).expect("response encodes");
    bytes
}

/// Encodes a prepared response the way the transport would and parses it back.
fn response_json(output: &daemon::dispatch::PreparedOutput) -> serde_json::Value {
    serde_json::from_slice(&response_bytes(output)).expect("response is JSON")
}

fn kernel_block(health: &host_runtime::HealthReport) -> serde_json::Value {
    health.metrics.as_ref().expect("health metrics")["kernel"].clone()
}

fn domain(index: i64) -> kernel::DomainSpec {
    kernel::DomainSpec {
        domain_id: format!("domain-{index}"),
        object_id: format!("object-{index}"),
        name: format!("name-{index}"),
        source_kind: "fixture".to_string(),
        source_id: format!("source-{index}"),
        source_revision: index,
        sensitivity: kernel::Sensitivity::Normal,
    }
}

/// Emits `count` outbox rows in one commit and returns the commit sequence.
fn insert_domains(store: &kernel::KernelStore, first: i64, count: i64) -> i64 {
    store
        .commit(intent(&format!("domains-{first}-{count}")), |envelope| {
            for index in first..first + count {
                envelope.insert_domain(domain(index))?;
            }
            Ok(String::new())
        })
        .unwrap()
        .commit_seq
}

fn sanitized_module_metrics(health: &host_runtime::HealthReport) -> serde_json::Value {
    let composite = host_runtime::HealthReport {
        status: health.status,
        detail: health.detail.clone(),
        metrics: Some(serde_json::json!({
            "components": {
                daemon::DEFAULT_MODULE_ID: {
                    "status": health.status.as_str(),
                    "metrics": health.metrics.clone(),
                }
            }
        })),
    };
    let response: serde_json::Value =
        serde_json::from_slice(&host_runtime::host_status_response_json(
            &composite,
            serde_json::json!({"state": "healthy"}),
            None,
        ))
        .expect("status JSON");
    response["metrics"]["components"][daemon::DEFAULT_MODULE_ID]["metrics"].clone()
}

fn sanitized_kernel_block(health: &host_runtime::HealthReport) -> serde_json::Value {
    sanitized_module_metrics(health)["kernel"].clone()
}

/// Fields whose values depend on the run; the fixture pins their presence and
/// type, not their value.
const VOLATILE_KERNEL_FIELDS: &[&str] = &[
    "sampled_at_ms",
    "core_file_bytes",
    "artifact_usage_bytes",
    "artifact_cap_bytes",
    "outbox_position_lag",
    "oldest_unconsumed_age_ms",
    "retained_outbox_rows",
];

/// Asserts `actual` has exactly the fixture's keys, equal stable values, and
/// the same JSON type (null or number) on every volatile field.
fn assert_matches_fixture(actual: &serde_json::Value, expected: &serde_json::Value, name: &str) {
    let actual = actual
        .as_object()
        .unwrap_or_else(|| panic!("{name}: {actual}"));
    let expected = expected.as_object().unwrap();
    let mut actual_keys: Vec<_> = actual.keys().collect();
    let mut expected_keys: Vec<_> = expected.keys().collect();
    actual_keys.sort();
    expected_keys.sort();
    assert_eq!(actual_keys, expected_keys, "{name}: key set");
    for (key, want) in expected {
        let got = &actual[key];
        if VOLATILE_KERNEL_FIELDS.contains(&key.as_str()) {
            assert_eq!(
                got.is_null(),
                want.is_null(),
                "{name}.{key}: {got} vs {want}"
            );
            assert_eq!(
                got.is_number(),
                want.is_number(),
                "{name}.{key}: {got} vs {want}"
            );
        } else {
            assert_eq!(got, want, "{name}.{key}");
        }
    }
}

/// A facts sample whose wait is dropped, as the sampler's loop drops it at a stop, counts as a store job of the process
/// until its read has ended. A sample spawned beside the tracker lets `store_jobs_ended` return, and with it the
/// daemon's shutdown, while the read still holds the store.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_dropped_facts_sample_keeps_the_store_jobs_from_ending() {
    use daemon::kernel_routes::store_jobs_ended;
    use tokio::time::timeout;
    const WINDOW: Duration = Duration::from_millis(200);
    let daemon = Daemon::start().await;
    let store = daemon.handler.kernel_store_for_test().unwrap();
    let (hold, holding) = tokio::sync::oneshot::channel();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let readers = std::thread::spawn(move || {
        store.with_readers_held_for_test(|| {
            let _ = hold.send(());
            let _ = released.recv();
        });
    });
    holding.await.expect("the readers are held");
    let sample = daemon.handler.sample_kernel_health_for_test(now_ms());
    assert!(
        timeout(WINDOW, sample).await.is_err(),
        "the sample waits for a reader"
    );
    assert!(
        timeout(WINDOW, store_jobs_ended()).await.is_err(),
        "the store jobs ended while the sample still read the store"
    );
    release.send(()).expect("the readers are still held");
    timeout(Duration::from_secs(20), store_jobs_ended())
        .await
        .expect("the store jobs end once the sample has");
    readers.join().unwrap();
}

/// The fixture records the sanitized block shapes a readiness consumer
/// classifies; a field renamed in Rust or dropped by the host sanitizer fails
/// against the recorded key set.
#[tokio::test]
async fn sanitized_kernel_blocks_match_the_recorded_readiness_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/kernel-health-blocks.json"
    )))
    .unwrap();

    let daemon = Daemon::start().await;
    daemon.handler.sample_kernel_health_for_test(now_ms()).await;
    assert_matches_fixture(
        &sanitized_kernel_block(&daemon.handler.health().await),
        &fixture["no_required_consumer"],
        "no_required_consumer",
    );

    let store = daemon.handler.kernel_store_for_test().unwrap();
    daemon.register_caught_up_consumer("projector");
    let acked = insert_domains(&store, 1, 1);
    store.mark_outbox_published_through(2, 1).unwrap();
    store.acknowledge_outbox("projector", acked, 1).unwrap();
    daemon.handler.sample_kernel_health_for_test(now_ms()).await;
    assert_matches_fixture(
        &sanitized_kernel_block(&daemon.handler.health().await),
        &fixture["healthy"],
        "healthy",
    );

    insert_domains(&store, 2, 1);
    store.mark_outbox_published_through(3, 1).unwrap();
    let created_at = now_ms();
    daemon
        .handler
        .sample_kernel_health_for_test(created_at + 120_000)
        .await;
    let health = daemon.handler.health().await;
    assert_eq!(
        health.status,
        host_runtime::HealthStatus::Degraded,
        "{health:?}"
    );
    assert_matches_fixture(
        &sanitized_kernel_block(&health),
        &fixture["kernel_lagging"],
        "kernel_lagging",
    );

    daemon.handler.shutdown().await.unwrap();
    assert_matches_fixture(
        &sanitized_kernel_block(&daemon.handler.health().await),
        &fixture["kernel_unavailable"],
        "kernel_unavailable",
    );

    // Construct `KernelHealthBlock` directly because the test daemon cannot
    // reach the fixed 1 GiB warning limits.
    for (name, core_file_warn, artifact_warn) in [
        ("kernel_capacity_warn_core_file", true, false),
        ("kernel_capacity_warn_artifact", false, true),
    ] {
        assert_matches_fixture(
            &sanitized_kernel_block(&capacity_warn_health(core_file_warn, artifact_warn)),
            &fixture[name],
            name,
        );
    }
}

/// The host's `sanitize_context_metrics` allowlist is all-or-nothing: an
/// unexpected or missing allowlisted key drops `epochs` from `host.status`.
/// This pins the daemon's emitted epoch key set to that allowlist through the
/// real sanitizer path.
#[tokio::test]
async fn sanitized_status_preserves_the_epoch_block_intact() {
    let daemon = Daemon::start().await;
    let health = daemon.handler.health().await;
    let raw_epochs = health.metrics.as_ref().expect("health metrics")["epochs"].clone();
    let raw_keys = raw_epochs.as_object().expect("epochs object");
    assert!(!raw_keys.is_empty(), "health must publish render epochs");

    let sanitized = sanitized_module_metrics(&health);
    assert_eq!(
        sanitized["epochs"], raw_epochs,
        "host.status must republish the daemon's epoch block unchanged; \
         a missing block means the emitted key set drifted from the host's allowlist"
    );
}

fn capacity_warn_health(core_file_warn: bool, artifact_warn: bool) -> host_runtime::HealthReport {
    use daemon::kernel_routes::health::{KernelFactsBlock, KernelHealthBlock};
    let cap = 1u64 << 30;
    let block = KernelHealthBlock {
        kernel_state: KernelState::Ready,
        unavailable_reason: None,
        sampled_at_ms: Some(now_ms()),
        facts: Some(KernelFactsBlock {
            core_file_bytes: if core_file_warn {
                kernel::MAIN_FILE_WARN_BYTES
            } else {
                65_536
            },
            core_file_warn,
            artifact_usage_bytes: if artifact_warn { cap - cap / 5 } else { 0 },
            artifact_cap_bytes: cap,
            artifact_warn,
            artifact_ingestion_fail_closed: false,
            outbox_position_lag: Some(0),
            oldest_unconsumed_age_ms: None,
            retained_outbox_rows: 1,
            required_consumer_count: 1,
            lag_threshold_tripped: false,
        }),
        latched: false,
    };
    host_runtime::HealthReport {
        status: host_runtime::HealthStatus::Ok,
        detail: None,
        metrics: Some(serde_json::json!({
            "storage_state": "ready",
            "kernel": block.to_json(),
        })),
    }
}

/// The sanitizer drops daemon-emitted `memory_reviewer` fields absent from its allowlist.
/// The daemon's test validates the wire document but bypasses the sanitizer
/// allowlist, so a full `ready` block goes through the real sanitizer here.
#[test]
fn sanitized_status_keeps_every_memory_reviewer_counter_the_daemon_emits() {
    use daemon::memory_reviewer::lifecycle::{
        ActivationState, ActivationStateText, MemoryReviewerHealthBlock, MemoryReviewerState,
        SessionReviewCounts,
    };
    let block = MemoryReviewerHealthBlock {
        memory_reviewer_state: MemoryReviewerState::Ready,
        activation_state: ActivationStateText(ActivationState::Open),
        sampled_at_ms: Some(now_ms()),
        swept_jobs: 1,
        swept_selections: 2,
        facts: Some(memory_store::MemoryReviewerStatusFacts::default()),
        session_review: SessionReviewCounts {
            session_given_up_at_ms: Some(now_ms()),
            ..SessionReviewCounts::default()
        },
    }
    .to_json();
    let health = host_runtime::HealthReport {
        status: host_runtime::HealthStatus::Ok,
        detail: None,
        metrics: Some(serde_json::json!({
            "storage_state": "ready",
            "memory_reviewer": block,
        })),
    };
    let sanitized = sanitized_module_metrics(&health)["memory_reviewer"].clone();
    let mut emitted: Vec<&str> = block
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    let mut kept: Vec<&str> = sanitized
        .as_object()
        .expect("memory_reviewer block survives sanitization")
        .keys()
        .map(String::as_str)
        .collect();
    emitted.sort_unstable();
    kept.sort_unstable();
    assert_eq!(kept, emitted, "the host allowlist lags the daemon's block");
    assert_eq!(sanitized, block, "every value passes unchanged");
}

#[tokio::test]
async fn a_kernel_lease_held_by_another_opener_degrades_health_while_starting() {
    let data = tempfile::tempdir().unwrap();
    let descriptor = dev_descriptor_at(data.path().to_str().unwrap());
    let root = kernel_root(&descriptor);
    fs::create_dir_all(&root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    let holder = kernel::KernelStore::open(&root).unwrap();

    let handler = Handler::new();
    PrimaryComponent::initialize(&handler, init(&descriptor))
        .await
        .unwrap();
    PrimaryComponent::activate(&handler).await.unwrap();
    // The cache store opens on its own; the kernel behind it stays `Starting`
    // while the lease is held, and health says so once storage is ready.
    let started = Instant::now();
    let health = loop {
        let health = handler.health().await;
        if health.metrics.as_ref().expect("health metrics")["storage_state"] == "ready" {
            break health;
        }
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "cache store never opened: {health:?}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert_eq!(handler.kernel_state(), KernelState::Starting);
    assert_eq!(
        health.status,
        host_runtime::HealthStatus::Degraded,
        "{health:?}"
    );
    assert!(
        health
            .detail
            .as_deref()
            .is_some_and(|detail| detail.ends_with("kernel store is opening"))
    );
    assert_eq!(kernel_block(&health)["kernel_state"], "starting");

    drop(holder);
    wait_for_state(&handler, KernelState::Ready).await;
    handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn an_empty_required_consumer_set_raises_a_daemon_health_warning() {
    let daemon = Daemon::start().await;
    let store = daemon.handler.kernel_store_for_test().unwrap();
    insert_domains(&store, 1, 3);
    store.mark_outbox_published_through(3, 1).unwrap();
    daemon.handler.sample_kernel_health_for_test(now_ms()).await;

    // No consumer: lag is unknown, the block says so, and the daemon stays Ok.
    // The readiness surface renders this as `warn (no_required_consumer)`.
    let health = daemon.handler.health().await;
    assert_eq!(health.status, host_runtime::HealthStatus::Ok);
    let kernel = kernel_block(&health);
    assert_eq!(kernel["required_consumer_count"], 0);
    assert_eq!(kernel["outbox_position_lag"], serde_json::Value::Null);
    assert_eq!(kernel["oldest_unconsumed_age_ms"], serde_json::Value::Null);
    assert_eq!(kernel["retained_outbox_rows"], 3);
    assert_eq!(kernel["lag_threshold_tripped"], false);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn crossing_the_lag_threshold_raises_a_daemon_health_warning() {
    let daemon = Daemon::start().await;
    let store = daemon.handler.kernel_store_for_test().unwrap();
    let registered = daemon.register_caught_up_consumer("projector");
    let mut next = 1;
    while next <= 9_999 {
        let count = (9_999 - next + 1).min(2_500);
        insert_domains(&store, next, count);
        next += count;
    }
    store.mark_outbox_published_through(10_000, 1).unwrap();
    let created_at: i64 =
        rusqlite::Connection::open(kernel_root(&daemon.descriptor).join("kernel.sqlite"))
            .unwrap()
            .query_row(
                "SELECT MIN(created_at) FROM outbox WHERE commit_seq > ?1",
                [registered],
                |row| row.get(0),
            )
            .unwrap();

    // 9,999 published positions of lag and 59,999 ms of age: below both thresholds.
    daemon
        .handler
        .sample_kernel_health_for_test(created_at + 59_999)
        .await;
    let health = daemon.handler.health().await;
    assert_eq!(health.status, host_runtime::HealthStatus::Ok, "{health:?}");
    let kernel = kernel_block(&health);
    assert_eq!(kernel["outbox_position_lag"], 9_999);
    assert_eq!(kernel["required_consumer_count"], 1);
    assert_eq!(kernel["lag_threshold_tripped"], false);

    // The 10,000th published position trips the counter threshold.
    insert_domains(&store, 10_000, 1);
    store.mark_outbox_published_through(10_001, 1).unwrap();
    daemon
        .handler
        .sample_kernel_health_for_test(created_at + 59_999)
        .await;
    let health = daemon.handler.health().await;
    assert_eq!(health.status, host_runtime::HealthStatus::Degraded);
    assert!(
        health
            .detail
            .as_deref()
            .is_some_and(|detail| detail.ends_with("kernel outbox lag past threshold"))
    );
    let kernel = kernel_block(&health);
    assert_eq!(kernel["outbox_position_lag"], 10_000);
    assert_eq!(kernel["lag_threshold_tripped"], true);

    // Acknowledging to the tip clears the counter; age alone trips at 60 s.
    let tip = store.facts(created_at).unwrap().commit_seq;
    store.acknowledge_outbox("projector", tip - 1, 1).unwrap();
    daemon
        .handler
        .sample_kernel_health_for_test(created_at + 59_999)
        .await;
    assert_eq!(
        daemon.handler.health().await.status,
        host_runtime::HealthStatus::Ok
    );
    daemon
        .handler
        .sample_kernel_health_for_test(created_at + 120_000)
        .await;
    let health = daemon.handler.health().await;
    let kernel = kernel_block(&health);
    assert_eq!(kernel["outbox_position_lag"], 1);
    assert!(kernel["oldest_unconsumed_age_ms"].as_i64().unwrap() >= 60_000);
    assert_eq!(kernel["lag_threshold_tripped"], true);
    assert_eq!(health.status, host_runtime::HealthStatus::Degraded);

    // The routed status method reports the same sampled block.
    let status = daemon
        .handler
        .dispatch_value_for_test(
            daemon.route,
            serde_json::json!({"method": "status", "session_id": "session-a"}),
        )
        .await;
    let daemon::dispatch::PreparedOutcome::Response(output) = status else {
        panic!("status responded with {status:?}");
    };
    let value = response_json(&output);
    assert_eq!(value["kernel"]["kernel_state"], "ready");
    assert_eq!(value["kernel"]["required_consumer_count"], 1);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn the_background_sampler_publishes_facts_on_its_own() {
    let data = tempfile::tempdir().unwrap();
    let descriptor = dev_descriptor_at(data.path().to_str().unwrap());
    let handler = Handler::new();
    PrimaryComponent::initialize(&handler, init(&descriptor))
        .await
        .unwrap();
    PrimaryComponent::activate(&handler).await.unwrap();
    wait_for_state(&handler, KernelState::Ready).await;

    // `Ready` reaches the health block only once the sampler has facts.
    let started = Instant::now();
    let kernel = loop {
        let kernel = kernel_block(&handler.health().await);
        if kernel["kernel_state"] == "ready" {
            break kernel;
        }
        assert!(
            started.elapsed() < Duration::from_secs(20),
            "sampler never published: {kernel}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    };
    assert!(kernel["sampled_at_ms"].as_i64().unwrap() > 0);
    assert_eq!(kernel["retained_outbox_rows"], 0);
    assert_eq!(kernel["required_consumer_count"], 0);
    handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_failed_facts_sample_reports_the_kernel_unavailable_until_one_succeeds() {
    let daemon = Daemon::start().await;
    let sampled_at = now_ms();
    daemon
        .handler
        .sample_kernel_health_for_test(sampled_at)
        .await;
    let health = daemon.handler.health().await;
    assert_eq!(health.status, host_runtime::HealthStatus::Ok);
    let kernel = kernel_block(&health);
    assert_eq!(kernel["kernel_state"], "ready");
    assert_eq!(kernel["sampled_at_ms"], sampled_at);
    assert_eq!(kernel["core_file_warn"], false);
    assert_eq!(kernel["artifact_warn"], false);
    assert!(kernel["artifact_cap_bytes"].as_u64().unwrap() > 0);
    assert_eq!(kernel["retained_outbox_rows"], 0);

    // With no held usage count the sample walks every shard below the held
    // `objects` descriptor, so a shard it cannot open fails the sample.
    let shard = kernel_root(&daemon.descriptor).join("artifacts/objects/zz");
    fs::create_dir(&shard).unwrap();
    fs::set_permissions(&shard, fs::Permissions::from_mode(0o000)).unwrap();
    daemon
        .handler
        .kernel_store_for_test()
        .unwrap()
        .forget_artifact_usage_for_test();
    let failed_at = now_ms();
    daemon
        .handler
        .sample_kernel_health_for_test(failed_at)
        .await;
    let health = daemon.handler.health().await;
    assert_eq!(
        health.status,
        host_runtime::HealthStatus::Degraded,
        "{health:?}"
    );
    assert!(
        health
            .detail
            .as_deref()
            .is_some_and(|detail| detail.ends_with("kernel store is unavailable"))
    );
    let kernel = kernel_block(&health);
    assert_eq!(kernel["kernel_state"], "unavailable");
    assert_eq!(kernel["unavailable_reason"], "store_unavailable");
    assert_eq!(kernel["sampled_at_ms"], failed_at);
    assert!(kernel.get("core_file_bytes").is_none());
    assert!(kernel.get("lag_threshold_tripped").is_none());
    // Routes are not fenced by the health projection.
    assert_eq!(daemon.handler.kernel_state(), KernelState::Ready);
    assert!(daemon.handler.kernel_store_for_test().is_some());

    // The routed status method reports the same failed sample.
    let status = daemon
        .handler
        .dispatch_value_for_test(
            daemon.route,
            serde_json::json!({"method": "status", "session_id": "session-a"}),
        )
        .await;
    let daemon::dispatch::PreparedOutcome::Response(output) = status else {
        panic!("status responded with {status:?}");
    };
    let value = response_json(&output);
    assert_eq!(value["kernel"]["kernel_state"], "unavailable");
    assert_eq!(value["kernel"]["unavailable_reason"], "store_unavailable");

    fs::set_permissions(&shard, fs::Permissions::from_mode(0o700)).unwrap();
    let recovered_at = now_ms();
    daemon
        .handler
        .sample_kernel_health_for_test(recovered_at)
        .await;
    let health = daemon.handler.health().await;
    assert_eq!(health.status, host_runtime::HealthStatus::Ok, "{health:?}");
    let kernel = kernel_block(&health);
    assert_eq!(kernel["kernel_state"], "ready");
    assert_eq!(kernel["sampled_at_ms"], recovered_at);
    assert!(kernel.get("unavailable_reason").is_none());
    assert_eq!(kernel["retained_outbox_rows"], 0);

    daemon.handler.shutdown().await.unwrap();
    let kernel = kernel_block(&daemon.handler.health().await);
    assert_eq!(kernel["kernel_state"], "unavailable");
    assert_eq!(kernel["unavailable_reason"], "store_unavailable");
    assert!(kernel.get("core_file_bytes").is_none());
}

// ---------------------------------------------------------------------------
// `kernel.read`, `kernel.commit`, `kernel.eligibility.batch`
// ---------------------------------------------------------------------------

use daemon::dispatch::PreparedOutcome;
use kernel::{
    ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest, DecisionPayload,
    DecisionSpec, EventKind, ObservationPayload, ObservationSpec, ProviderEgress, ScopeSpec,
    ScopeTermSpec, Sensitivity, SourceClass, TaintClass,
};
use serde_json::{Value, json};

const SESSION: &str = "session-a";
const SECRET: &str = "sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678";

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

fn insert_decision(index: i64) -> Value {
    json!({"op": "insert_decision", "spec": decision_spec(index)})
}

fn token(object_id: &str, known_as_of: i64) -> Value {
    json!({"object_id": object_id, "known_as_of": known_as_of})
}

fn state_of(value: &Value) -> (String, Option<String>) {
    (
        value["state"]["kind"].as_str().unwrap().to_string(),
        value["state"]["reason"].as_str().map(str::to_string),
    )
}

fn assert_state(value: &Value, kind: &str, reason: Option<&str>) {
    assert_eq!(
        state_of(value),
        (kind.to_string(), reason.map(str::to_string)),
        "{value}"
    );
}

fn object_ids(read: &Value) -> Vec<String> {
    let mut ids: Vec<String> = read["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["object"]["object_id"].as_str().unwrap().to_string())
        .collect();
    ids.sort();
    ids
}

impl Daemon {
    async fn call(&self, route: RouteHandle, request: Value) -> Value {
        match self.handler.dispatch_value_for_test(route, request).await {
            PreparedOutcome::Response(output) => response_json(&output),
            PreparedOutcome::Error { code, message } => {
                panic!("kernel route answered {code}: {message}")
            }
            PreparedOutcome::Streamed => panic!("kernel route streamed"),
        }
    }

    async fn commit(&self, key: &str, operations: Vec<Value>, tokens: Vec<Value>) -> Value {
        self.call(
            self.route,
            commit_request(&self.project, SESSION, key, operations, tokens),
        )
        .await
    }

    async fn read(&self, surface: &str, as_of: Option<i64>) -> Value {
        self.call(
            self.route,
            read_request(&self.project, SESSION, surface, as_of),
        )
        .await
    }

    fn store(&self) -> std::sync::Arc<kernel::KernelStore> {
        self.handler.kernel_store_for_test().unwrap()
    }

    fn tip(&self) -> i64 {
        self.store().tip().unwrap()
    }

    /// Binds a second route, on a second session, to a second project root.
    async fn bind_project(&self, name: &str) -> (RouteHandle, PathBuf) {
        let root = self._data.path().join(name);
        fs::create_dir_all(&root).unwrap();
        let route = RouteHandle {
            channel: 11,
            epoch: 1,
        };
        assert!(matches!(
            self.handler
                .bind(route, route_identity(&root, "test", "session-b"))
                .await,
            BindOutcome::Accept
        ));
        (route, root)
    }

    /// The project scope id the route materialized, read back off a row.
    async fn project_scope_id(&self) -> String {
        let read = self.read("explicit_search", None).await;
        read["rows"][0]["scope_id"].as_str().unwrap().to_string()
    }
}

/// Deterministic-lineage decision written straight into the store under `scope_id`.
fn store_decision(index: i64, scope_id: &str, source_id: &str) -> DecisionSpec {
    DecisionSpec {
        decision_id: format!("store-decision-{index}"),
        object_id: format!("store-decision-object-{index}"),
        domain_id: DOMAIN.to_string(),
        proposition_id: None,
        scope_id: Some(scope_id.to_string()),
        anchor_id: None,
        evidence_id: None,
        decision_kind: "architecture".to_string(),
        payload: DecisionPayload {
            summary: format!("decision {index}"),
            rationale: format!("because {index}"),
        },
        source_kind: "repo".to_string(),
        source_id: source_id.to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    }
}

fn code_observation(index: i64, source_id: &str) -> ObservationSpec {
    ObservationSpec {
        observation_id: format!("observation-{index}"),
        object_id: format!("observation-object-{index}"),
        domain_id: DOMAIN.to_string(),
        proposition_id: None,
        scope_id: None,
        anchor_id: None,
        evidence_id: None,
        observation_kind: "code_present".to_string(),
        payload: ObservationPayload {
            summary: "code present".to_string(),
            classification: "code_present".to_string(),
            detail: None,
        },
        observed_at: 1,
        dependencies: Vec::new(),
        source_kind: "repo".to_string(),
        source_id: source_id.to_string(),
        source_revision: 1,
        sensitivity: Sensitivity::Normal,
    }
}

#[tokio::test]
async fn a_commit_on_a_fresh_store_provisions_the_referenced_domain() {
    let daemon = Daemon::start().await;
    // No seeded domain: the first commit materializes its referenced domain.
    let first = daemon
        .commit("fresh-1", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&first, "available", None);
    let read = daemon.read("explicit_search", None).await;
    assert_eq!(object_ids(&read), ["decision-object-1"]);

    // The provisioned domain row backs later commits without a second insert.
    let again = daemon
        .commit("fresh-2", vec![insert_decision(2)], vec![])
        .await;
    assert_state(&again, "available", None);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn replayed_intents_return_one_receipt_and_projects_never_collide() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let first = daemon
        .commit("create-1", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&first, "available", None);
    let commit_seq = first["receipt"]["commit_seq"].as_i64().unwrap();
    assert_eq!(first["receipt"]["replayed"], false);
    assert_eq!(first["known_as_of"], commit_seq);
    assert_eq!(
        first["tokens"],
        json!([{"object_id": "decision-object-1", "known_as_of": commit_seq}])
    );
    assert_eq!(first["merged"], json!([]));
    let tip = daemon.tip();

    let again = daemon
        .commit("create-1", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&again, "available", None);
    assert_eq!(again["receipt"]["commit_seq"], commit_seq);
    assert_eq!(again["receipt"]["replayed"], true);
    assert_eq!(again["tokens"], first["tokens"]);
    assert_eq!(daemon.tip(), tip, "a replay writes nothing");

    // The same request bytes on a route bound to another project are another
    // operation: a receipt of their own, neither replayed.
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    let mut request = commit_request(
        &project_b,
        SESSION,
        "create-1",
        vec![insert_decision(2)],
        vec![],
    );
    request["session_id"] = json!("session-b");
    let other = daemon.call(route_b, request).await;
    assert_state(&other, "available", None);
    assert_eq!(other["receipt"]["replayed"], false);
    assert_ne!(other["receipt"]["commit_seq"], commit_seq);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_token_conflicts_when_its_object_advanced_was_retracted_or_was_superseded() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let created = daemon
        .commit(
            "create",
            vec![insert_decision(1), insert_decision(2), insert_decision(3)],
            vec![],
        )
        .await;
    let n = created["known_as_of"].as_i64().unwrap();

    // Object 1 changes at N+1 (a supersession into 4); object 2 is retired.
    let changed = daemon
        .commit(
            "change",
            vec![
                json!({"op": "supersede_decision", "replaced_object_id": "decision-object-1", "spec": decision_spec(4)}),
                json!({"op": "retire_decision", "object_id": "decision-object-2"}),
            ],
            vec![],
        )
        .await;
    assert_state(&changed, "available", None);
    assert_eq!(changed["known_as_of"].as_i64().unwrap(), n + 1);
    let tip = daemon.tip();

    // Object 4 is live but changed after N: known_as_of advanced.
    let advanced = daemon
        .commit(
            "mutate-advanced",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-4"})],
            vec![token("decision-object-4", n)],
        )
        .await;
    assert_state(&advanced, "conflict", Some("known_as_of_advanced"));
    let retracted = daemon
        .commit(
            "mutate-retracted",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-3"})],
            vec![token("decision-object-2", n)],
        )
        .await;
    assert_state(&retracted, "conflict", Some("retracted"));
    let superseded = daemon
        .commit(
            "mutate-superseded",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-3"})],
            vec![token("decision-object-1", n)],
        )
        .await;
    assert_state(&superseded, "conflict", Some("superseded"));
    // A token naming an object the store never held is answered like one
    // naming another project's object, so neither is enumerable.
    let missing = daemon
        .commit(
            "mutate-missing",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-3"})],
            vec![token("never-written", n)],
        )
        .await;
    assert_state(&missing, "invalid", Some("not_found"));
    // A token from a snapshot no reader has seen is not "unchanged": it is
    // refused before any object is consulted, so a malformed `known_as_of`
    // cannot defeat the check on an object that did advance.
    for future in [tip + 1, i64::MAX] {
        let future_token = daemon
            .commit(
                "mutate-future",
                vec![json!({"op": "retire_decision", "object_id": "decision-object-4"})],
                vec![token("decision-object-4", future)],
            )
            .await;
        assert_state(&future_token, "unavailable", Some("snapshot_diverged"));
    }
    assert_eq!(daemon.tip(), tip, "a conflicting commit writes nothing");

    // A token at the current tip on an untouched object lets the mutation land.
    let landed = daemon
        .commit(
            "mutate-fresh",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-3"})],
            vec![token("decision-object-3", tip)],
        )
        .await;
    assert_state(&landed, "available", None);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_merge_folds_every_predecessor_into_one_survivor_in_one_commit() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    daemon
        .commit(
            "create",
            vec![insert_decision(1), insert_decision(2), insert_decision(3)],
            vec![],
        )
        .await;
    let before = daemon.read("explicit_search", None).await;
    assert_eq!(
        object_ids(&before),
        [
            "decision-object-1",
            "decision-object-2",
            "decision-object-3"
        ]
    );

    let merged = daemon
        .commit(
            "merge",
            vec![
                json!({"op": "supersede_decision", "replaced_object_id": "decision-object-1", "spec": decision_spec(3)}),
                json!({"op": "supersede_decision", "replaced_object_id": "decision-object-2", "spec": decision_spec(3)}),
            ],
            vec![],
        )
        .await;
    assert_state(&merged, "available", None);
    let touched: Vec<&str> = merged["tokens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|token| token["object_id"].as_str().unwrap())
        .collect();
    assert_eq!(
        touched,
        [
            "decision-object-1",
            "decision-object-2",
            "decision-object-3"
        ]
    );
    // The survivor's spec content was discarded, and the response says so.
    assert_eq!(merged["merged"], json!(["decision-object-3"]));
    let replayed = daemon
        .commit(
            "merge",
            vec![
                json!({"op": "supersede_decision", "replaced_object_id": "decision-object-1", "spec": decision_spec(3)}),
                json!({"op": "supersede_decision", "replaced_object_id": "decision-object-2", "spec": decision_spec(3)}),
            ],
            vec![],
        )
        .await;
    assert_eq!(replayed["receipt"]["replayed"], true);
    assert_eq!(replayed["merged"], merged["merged"]);
    assert_eq!(replayed["tokens"], merged["tokens"]);
    let after = daemon.read("explicit_search", None).await;
    assert_eq!(object_ids(&after), ["decision-object-3"]);
    let history = daemon
        .store()
        .object_history_as_of(daemon.tip())
        .unwrap()
        .objects;
    for predecessor in ["decision-object-1", "decision-object-2"] {
        let row = history
            .iter()
            .find(|object| object.object_id == predecessor)
            .unwrap();
        assert_eq!(row.superseded_by.as_deref(), Some("decision-object-3"));
        assert!(row.invalidated_commit_seq.is_some());
    }
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_plugin_route_cannot_declare_a_class_above_the_derived_one() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let tip = daemon.tip();
    let mut over = commit_request(
        &daemon.project,
        SESSION,
        "over",
        vec![insert_decision(1)],
        vec![],
    );
    over["asserted_source_class"] = json!("explicit_user");
    let response = daemon.call(daemon.route, over).await;
    assert_state(&response, "invalid", Some("class_over_declared"));
    assert_eq!(daemon.tip(), tip);

    let mut over_taint = commit_request(
        &daemon.project,
        SESSION,
        "taint",
        vec![insert_decision(1)],
        vec![],
    );
    over_taint["asserted_taint_class"] = json!("current_code");
    assert_state(
        &daemon.call(daemon.route, over_taint).await,
        "invalid",
        Some("class_over_declared"),
    );

    let mut unknown = commit_request(
        &daemon.project,
        SESSION,
        "unknown",
        vec![insert_decision(1)],
        vec![],
    );
    unknown["source_kind"] = json!("oracle");
    assert_state(
        &daemon.call(daemon.route, unknown).await,
        "invalid",
        Some("invalid_input"),
    );

    let mut derived = commit_request(
        &daemon.project,
        SESSION,
        "derived",
        vec![insert_decision(1)],
        vec![],
    );
    derived["asserted_source_class"] = json!("model_inference");
    derived["asserted_taint_class"] = json!("assistant_inference");
    let response = daemon.call(daemon.route, derived).await;
    assert_state(&response, "available", None);
    let read = daemon.read("explicit_search", None).await;
    assert_eq!(object_ids(&read), ["decision-object-1"]);
    // Inference-class writes serve labeled on explicit search and never on
    // the automatic surfaces.
    assert_eq!(read["rows"][0]["labeled"], true);
    // A decision object carries its decision row so the client can render
    // the text from the read alone.
    assert_eq!(
        read["rows"][0]["decision"],
        json!({
            "decision_kind": "memory",
            "payload": {"summary": "decision 1", "rationale": "because 1"},
        })
    );
    assert!(object_ids(&daemon.read("auto_inject", None).await).is_empty());
    assert!(object_ids(&daemon.read("auto_search", None).await).is_empty());
    daemon.handler.shutdown().await.unwrap();
}

// ---------------------------------------------------------------------------
// Recorded replies. Each fixture holds the bytes this route produces so a
// consumer's in-memory fake can replay them; the fixtures are regenerated only
// through `UPDATE_KERNEL_ROUTE_FIXTURES=1`.
// ---------------------------------------------------------------------------

/// The directory the recorded route fixtures live in.
const ROUTE_FIXTURE_DIR: &str =
    concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/kernel-routes");

/// `scope_id` embeds the digest of a temporary root, so the fixture carries a
/// placeholder in its place.
const SCOPE_PLACEHOLDER: &str = "project:<digest>";

/// Replaces every row's `scope_id` with the placeholder after checking it is
/// `project:` plus the digest of the canonical root, the formula the fake
/// reproduces.
fn with_scope_placeholder(project: &Path, mut read: Value) -> Value {
    // The binding hashes the canonical path's raw bytes.
    let expected = {
        use sha2::Digest as _;
        let root = project.canonicalize().unwrap();
        format!(
            "project:{:x}",
            sha2::Sha256::digest(root.as_os_str().as_bytes())
        )
    };
    for row in read["rows"].as_array_mut().unwrap() {
        assert_eq!(row["scope_id"], expected);
        row["scope_id"] = json!(SCOPE_PLACEHOLDER);
    }
    read
}

/// Compares `actual` with the checked-in fixture, or rewrites the fixture when
/// `UPDATE_KERNEL_ROUTE_FIXTURES=1`.
fn assert_matches_route_fixture(actual: &Value, name: &str) {
    let path = Path::new(ROUTE_FIXTURE_DIR).join(name);
    let mut serialized = serde_json::to_string_pretty(actual).unwrap();
    serialized.push('\n');
    if std::env::var_os("UPDATE_KERNEL_ROUTE_FIXTURES").is_some_and(|value| value == "1") {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, &serialized).unwrap();
        return;
    }
    let recorded = fs::read_to_string(&path).unwrap_or_else(|error| {
        panic!(
            "cannot read {}: {error}; regenerate it with \
             UPDATE_KERNEL_ROUTE_FIXTURES=1 cargo test -p daemon --test kernel_routes",
            path.display()
        )
    });
    let recorded: Value = serde_json::from_str(&recorded).unwrap();
    assert_eq!(
        actual,
        &recorded,
        "{} is out of date; regenerate it with \
         UPDATE_KERNEL_ROUTE_FIXTURES=1 cargo test -p daemon --test kernel_routes\n\
         route reply:\n{serialized}",
        path.display()
    );
}

/// A plugin write is inference-class: the commit receipt names it, it serves
/// labeled on `explicit_search`, and `auto_inject` serves nothing.
#[tokio::test]
async fn recorded_create_serves_labeled_on_explicit_search_and_absent_on_auto_inject() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let created = daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&created, "available", None);
    assert_matches_route_fixture(&created, "commit-available-create.json");

    let explicit = daemon.read("explicit_search", None).await;
    assert_state(&explicit, "available", None);
    assert_eq!(object_ids(&explicit), ["decision-object-1"]);
    assert_eq!(explicit["rows"][0]["labeled"], true);
    assert_matches_route_fixture(
        &with_scope_placeholder(&daemon.project, explicit),
        "read-explicit-search-labeled.json",
    );

    let injected = daemon.read("auto_inject", None).await;
    assert_state(&injected, "available", None);
    assert!(object_ids(&injected).is_empty());
    assert_matches_route_fixture(&injected, "read-auto-inject-empty.json");
    daemon.handler.shutdown().await.unwrap();
}

/// A commit refused before any work answers with the state alone: a token
/// behind the object's last change, a supersede of an id the store never
/// held, and a successor whose revision does not advance.
#[tokio::test]
async fn recorded_refusals_answer_with_the_state_alone() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let created = daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let n = created["known_as_of"].as_i64().unwrap();
    let changed = daemon
        .commit(
            "change",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "decision-object-1", "spec": decision_spec(2)})],
            vec![],
        )
        .await;
    assert_state(&changed, "available", None);

    let stale = daemon
        .commit(
            "stale",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-2"})],
            vec![token("decision-object-2", n)],
        )
        .await;
    assert_state(&stale, "conflict", Some("known_as_of_advanced"));
    assert_matches_route_fixture(&stale, "commit-conflict-known-as-of-advanced.json");

    let missing = daemon
        .commit(
            "supersede-missing",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "never-written", "spec": decision_spec(3)})],
            vec![],
        )
        .await;
    assert_state(&missing, "invalid", Some("not_found"));
    assert_matches_route_fixture(&missing, "commit-invalid-not-found.json");

    let mut same_revision = decision_spec(3);
    same_revision["source_revision"] = json!(2);
    let not_advanced = daemon
        .commit(
            "supersede-same-revision",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "decision-object-2", "spec": same_revision})],
            vec![],
        )
        .await;
    assert_state(&not_advanced, "invalid", Some("revision_not_advanced"));
    assert_matches_route_fixture(&not_advanced, "commit-invalid-revision-not-advanced.json");
    daemon.handler.shutdown().await.unwrap();
}

/// A route bound to another project reads none of this project's rows.
#[tokio::test]
async fn recorded_cross_project_read_is_empty() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let created = daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&created, "available", None);
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    let mut request_b = read_request(&project_b, SESSION, "explicit_search", None);
    request_b["session_id"] = json!("session-b");
    let read_b = daemon.call(route_b, request_b).await;
    assert_state(&read_b, "available", None);
    assert!(object_ids(&read_b).is_empty());
    assert_matches_route_fixture(&read_b, "read-cross-project-empty.json");
    daemon.handler.shutdown().await.unwrap();
}

fn supersede_decision(replaced: i64, spec: Value) -> Value {
    json!({
        "op": "supersede_decision",
        "replaced_object_id": format!("decision-object-{replaced}"),
        "spec": spec,
    })
}

/// Client `merge` creates the shared survivor from its first supersession and
/// folds each later predecessor into it; `merged` names the survivor once.
#[tokio::test]
async fn recorded_client_shaped_merge_names_the_survivor_once() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let created = daemon
        .commit(
            "create",
            vec![insert_decision(1), insert_decision(2), insert_decision(3)],
            vec![],
        )
        .await;
    assert_state(&created, "available", None);
    let merged = daemon
        .commit(
            "merge",
            vec![
                supersede_decision(1, decision_spec(4)),
                supersede_decision(2, decision_spec(4)),
                supersede_decision(3, decision_spec(4)),
            ],
            vec![],
        )
        .await;
    assert_state(&merged, "available", None);
    assert_eq!(merged["merged"], json!(["decision-object-4"]));
    assert_matches_route_fixture(&merged, "commit-available-merge.json");
    let read = daemon.read("explicit_search", None).await;
    assert_eq!(object_ids(&read), ["decision-object-4"]);
    daemon.handler.shutdown().await.unwrap();
}

/// A replacement id this project retired is a duplicate write, not a fold.
#[tokio::test]
async fn recorded_supersede_into_a_retired_id_is_already_exists() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let created = daemon
        .commit(
            "create",
            vec![insert_decision(1), insert_decision(2)],
            vec![],
        )
        .await;
    assert_state(&created, "available", None);
    let retired = daemon
        .commit(
            "retire",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-2"})],
            vec![],
        )
        .await;
    assert_state(&retired, "available", None);
    let tip = daemon.tip();
    let duplicate = daemon
        .commit(
            "supersede-retired",
            vec![supersede_decision(1, decision_spec(2))],
            vec![],
        )
        .await;
    assert_state(&duplicate, "invalid", Some("already_exists"));
    assert_eq!(daemon.tip(), tip);
    assert_matches_route_fixture(&duplicate, "commit-invalid-already-exists.json");
    daemon.handler.shutdown().await.unwrap();
}

#[test]
fn recorded_fixture_directory_holds_no_fixture_the_tests_do_not_record() {
    let source = fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/kernel_routes.rs"
    ))
    .unwrap();
    let mut recorded: Vec<&str> = source
        .split("assert_matches_route_fixture(")
        .skip(1)
        .map(|rest| {
            let start = rest.find('"').unwrap() + 1;
            let end = start + rest[start..].find('"').unwrap();
            &rest[start..end]
        })
        .filter(|name| name.ends_with(".json"))
        .collect();
    recorded.sort_unstable();
    recorded.dedup();
    let mut on_disk: Vec<String> = fs::read_dir(ROUTE_FIXTURE_DIR)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    on_disk.sort_unstable();
    assert_eq!(on_disk, recorded);
}

#[tokio::test]
async fn a_request_naming_another_project_root_is_refused_before_any_work() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let tip = daemon.tip();
    let elsewhere = daemon._data.path().join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    let response = daemon
        .call(
            daemon.route,
            commit_request(
                &elsewhere,
                SESSION,
                "foreign",
                vec![insert_decision(1)],
                vec![],
            ),
        )
        .await;
    assert_state(&response, "invalid", Some("project_mismatch"));
    assert_eq!(daemon.tip(), tip);
    assert_matches_route_fixture(&response, "commit-invalid-project-mismatch.json");
    let read = daemon
        .call(
            daemon.route,
            read_request(&elsewhere, SESSION, "explicit_search", None),
        )
        .await;
    assert_state(&read, "invalid", Some("project_mismatch"));
    // A missing project_root is a malformed request, not a kernel state.
    let mut missing = read_request(&daemon.project, SESSION, "explicit_search", None);
    missing.as_object_mut().unwrap().remove("project_root");
    assert!(matches!(
        daemon.handler.dispatch_value_for_test(daemon.route, missing).await,
        PreparedOutcome::Error { code, .. } if code == "invalid_params"
    ));
    daemon.handler.shutdown().await.unwrap();
}

/// `gated` defaults to `false`, so a request that misspells it would otherwise
/// parse as an ungated read and serve rows the freshness gate should withhold.
#[tokio::test]
async fn a_read_with_an_unknown_key_is_refused_instead_of_served_ungated() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let mut misspelled = read_request(&daemon.project, SESSION, "explicit_search", None);
    let fields = misspelled.as_object_mut().unwrap();
    fields.remove("gated");
    fields.insert("gatd".to_string(), json!(true));
    let outcome = daemon
        .handler
        .dispatch_value_for_test(daemon.route, misspelled)
        .await;
    assert!(
        matches!(
            &outcome,
            PreparedOutcome::Error { code, message }
                if code == "invalid_params" && message.contains("gatd")
        ),
        "{outcome:?}"
    );
    // The transport envelope itself is not an unknown key.
    let read = daemon.read("explicit_search", None).await;
    assert_state(&read, "available", None);
    assert_eq!(read["rows"].as_array().unwrap().len(), 1);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_read_of_an_unknown_surface_answers_invalid_input() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let read = daemon.read("auto_everything", None).await;
    assert_state(&read, "invalid", Some("invalid_input"));
    assert!(read.get("rows").is_none(), "{read}");
    daemon.handler.shutdown().await.unwrap();
}

/// A successor cannot lower its predecessor's sensitivity by omitting the field or naming a weaker label.
#[tokio::test]
async fn a_successor_inherits_its_predecessors_sensitivity() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let mut guarded = decision_spec(1);
    guarded["sensitivity"] = json!("sensitive");
    let created = daemon
        .commit(
            "create",
            vec![json!({"op": "insert_decision", "spec": guarded})],
            vec![],
        )
        .await;
    assert_state(&created, "available", None);

    // The supersession omits `sensitivity`; the replacement stays sensitive.
    let superseded = daemon
        .commit(
            "supersede",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "decision-object-1", "spec": decision_spec(2)})],
            vec![],
        )
        .await;
    assert_state(&superseded, "available", None);
    let read = daemon.read("explicit_search", None).await;
    assert_eq!(object_ids(&read), ["decision-object-2"]);
    assert_eq!(read["rows"][0]["object"]["sensitivity"], json!("sensitive"));

    // An explicit `normal` on the next revision is lifted back to the floor.
    let mut relaxed = decision_spec(3);
    relaxed["sensitivity"] = json!("normal");
    let relabeled = daemon
        .commit(
            "relabel",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "decision-object-2", "spec": relaxed})],
            vec![],
        )
        .await;
    assert_state(&relabeled, "available", None);
    let read = daemon.read("explicit_search", None).await;
    assert_eq!(object_ids(&read), ["decision-object-3"]);
    assert_eq!(read["rows"][0]["object"]["sensitivity"], json!("sensitive"));

    // Raising the label is still the successor's call.
    let mut secret = decision_spec(4);
    secret["sensitivity"] = json!("secret");
    let raised = daemon
        .commit(
            "raise",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "decision-object-3", "spec": secret})],
            vec![],
        )
        .await;
    assert_state(&raised, "available", None);
    assert!(object_ids(&daemon.read("explicit_search", None).await).is_empty());
    daemon.handler.shutdown().await.unwrap();
}

/// A fold keeps the survivor's stored label, so a sensitive predecessor may
/// only fold into a survivor labeled at least as strictly.
#[tokio::test]
async fn a_fold_into_a_less_restrictive_survivor_is_refused() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let mut guarded = decision_spec(1);
    guarded["sensitivity"] = json!("sensitive");
    let mut guarded_survivor = decision_spec(3);
    guarded_survivor["sensitivity"] = json!("sensitive");
    let created = daemon
        .commit(
            "create",
            vec![
                json!({"op": "insert_decision", "spec": guarded}),
                insert_decision(2),
                json!({"op": "insert_decision", "spec": guarded_survivor}),
            ],
            vec![],
        )
        .await;
    assert_state(&created, "available", None);
    let tip = daemon.tip();

    let laundered = daemon
        .commit(
            "fold-down",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "decision-object-1", "spec": decision_spec(2)})],
            vec![],
        )
        .await;
    assert_state(&laundered, "invalid", Some("admission_policy"));
    assert_eq!(daemon.tip(), tip);
    assert_matches_route_fixture(&laundered, "commit-invalid-admission-policy.json");

    let folded = daemon
        .commit(
            "fold-level",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "decision-object-1", "spec": decision_spec(3)})],
            vec![],
        )
        .await;
    assert_state(&folded, "available", None);
    assert_eq!(folded["merged"], json!(["decision-object-3"]));
    let read = daemon.read("explicit_search", None).await;
    assert_eq!(
        object_ids(&read),
        ["decision-object-2", "decision-object-3"]
    );
    daemon.handler.shutdown().await.unwrap();
}

/// The route-owned domain that holds project scopes, the domain whose rows
/// approve a captured memory as the user's statement, the domain whose
/// rows say the daemon observed a file's use, and the domain whose rows
/// order the lasting memories of a block are not writable by callers.
#[tokio::test]
async fn a_caller_cannot_write_into_a_daemon_owned_domain() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    for (key, domain) in [
        ("squat", "project-scopes"),
        ("approve", "user-statements"),
        ("observe", "named-files"),
        ("order", "block-order"),
    ] {
        let mut squatting = decision_spec(1);
        squatting["domain_id"] = json!(domain);
        let refused = daemon
            .commit(
                key,
                vec![json!({"op": "insert_decision", "spec": squatting})],
                vec![],
            )
            .await;
        assert_state(&refused, "invalid", Some("invalid_input"));
        let mut observing = observation_depending(1, "decision-object-1", "implements");
        observing["spec"]["domain_id"] = json!(domain);
        let refused = daemon
            .commit(&format!("{key}-observation"), vec![observing], vec![])
            .await;
        assert_state(&refused, "invalid", Some("invalid_input"));
    }
    assert!(object_ids(&daemon.read("explicit_search", None).await).is_empty());
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_project_path_shaped_like_a_secret_still_serves_its_own_rows() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let root = daemon._data.path().join(SECRET);
    fs::create_dir_all(&root).unwrap();
    let route = RouteHandle {
        channel: 13,
        epoch: 1,
    };
    assert!(matches!(
        daemon
            .handler
            .bind(route, route_identity(&root, "test", "session-s"))
            .await,
        BindOutcome::Accept
    ));
    let mut write = commit_request(
        &root,
        SESSION,
        "secret-root",
        vec![insert_decision(1)],
        vec![],
    );
    write["session_id"] = json!("session-s");
    let written = daemon.call(route, write).await;
    assert_state(&written, "available", None);
    let known_as_of = written["known_as_of"].as_i64().unwrap();

    // The scope term carries the digest, so the redactor left it alone and
    // the route matches its own rows.
    let mut read = read_request(&root, SESSION, "explicit_search", None);
    read["session_id"] = json!("session-s");
    let read = daemon.call(route, read).await;
    assert_eq!(object_ids(&read), ["decision-object-1"]);
    let terms = store
        .scope_terms(read["rows"][0]["scope_id"].as_str().unwrap())
        .unwrap();
    assert!(!terms[0].exact_value.as_deref().unwrap().contains(SECRET));
    let mut retire = commit_request(
        &root,
        SESSION,
        "retire-secret-root",
        vec![json!({"op": "retire_decision", "object_id": "decision-object-1"})],
        vec![token("decision-object-1", known_as_of)],
    );
    retire["session_id"] = json!("session-s");
    assert_state(&daemon.call(route, retire).await, "available", None);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_route_bound_through_a_symlink_stays_on_the_project_it_was_bound_to() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let link = daemon._data.path().join("link");
    std::os::unix::fs::symlink(&daemon.project, &link).unwrap();
    let route = RouteHandle {
        channel: 12,
        epoch: 1,
    };
    assert!(matches!(
        daemon
            .handler
            .bind(route, route_identity(&link, "test", "session-c"))
            .await,
        BindOutcome::Accept
    ));
    let mut through_link =
        commit_request(&link, SESSION, "via-link", vec![insert_decision(1)], vec![]);
    through_link["session_id"] = json!("session-c");
    assert_state(&daemon.call(route, through_link).await, "available", None);
    let bound_scope = daemon.project_scope_id().await;

    // Retargeting the link moves what the path names, not the route: a request
    // in the bound spelling, or in its resolved form, is served under the
    // project the bind resolved, and only a new open follows the link.
    let bound_root = daemon.project.canonicalize().unwrap();
    let other = daemon._data.path().join("other");
    fs::create_dir_all(&other).unwrap();
    fs::remove_file(&link).unwrap();
    std::os::unix::fs::symlink(&other, &link).unwrap();
    let mut retargeted = commit_request(
        &link,
        SESSION,
        "after-retarget",
        vec![insert_decision(2)],
        vec![],
    );
    retargeted["session_id"] = json!("session-c");
    assert_state(&daemon.call(route, retargeted).await, "available", None);

    let fresh = RouteHandle {
        channel: 13,
        epoch: 1,
    };
    assert!(matches!(
        daemon
            .handler
            .bind(fresh, route_identity(&link, "test", "session-b"))
            .await,
        BindOutcome::Accept
    ));
    let mut through_fresh = commit_request(
        &link,
        SESSION,
        "via-fresh",
        vec![insert_decision(3)],
        vec![],
    );
    through_fresh["session_id"] = json!("session-b");
    assert_state(&daemon.call(fresh, through_fresh).await, "available", None);

    // The scope of each directory's rows, worked from its real path's bytes.
    let scope_of = |root: &Path| {
        use sha2::Digest as _;
        let root = root.canonicalize().unwrap();
        let digest = sha2::Sha256::digest(root.as_os_str().as_bytes());
        format!("project:{digest:x}")
    };
    assert_eq!(bound_scope, scope_of(&daemon.project));
    let ids = [
        "decision-object-1",
        "decision-object-2",
        "decision-object-3",
    ];
    for (channel, session, spelling, served, named) in [
        (route, "session-c", &link, &ids[..2], &daemon.project),
        (route, "session-c", &bound_root, &ids[..2], &daemon.project),
        (fresh, "session-b", &link, &ids[2..], &other),
    ] {
        let search = read_request(spelling, session, "explicit_search", None);
        // The keys name the first row of each project: the bound project's second row stays out.
        let mut by_key = search.clone();
        by_key["object_ids"] = json!([ids[0], ids[2]]);
        for (request, rows) in [(search, served), (by_key, &served[..1])] {
            let read = daemon.call(channel, request).await;
            assert_state(&read, "available", None);
            assert_eq!(object_ids(&read), rows);
            for row in read["rows"].as_array().unwrap() {
                assert_eq!(row["scope_id"], scope_of(named), "{row}");
            }
        }
        let chain = daemon
            .call(channel, chain_request(spelling, session, &ids))
            .await;
        assert_state(&chain, "available", None);
        let states: Vec<&Value> = (chain["chains"].as_array().unwrap().iter())
            .map(|entry| &entry["state"])
            .collect();
        let expected = ids.map(|id| match served.contains(&id) {
            true => "resolved",
            false => "absent",
        });
        assert_eq!(states, expected);
    }
    daemon.handler.shutdown().await.unwrap();
}

/// Both callers of the binding's check take the two spellings the route holds and refuse every other,
/// each with its own refusal: a third spelling of the same directory, the empty string, and bytes
/// that name another directory.
#[tokio::test]
async fn a_third_spelling_of_the_bound_root_is_refused() {
    let daemon = Daemon::start().await;
    let real = daemon.project.canonicalize().unwrap();
    let link = daemon._data.path().join("link");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    // A root that is not UTF-8 has a lossy string that names no directory.
    let not_utf8 = real.with_file_name(std::ffi::OsStr::from_bytes(b"project-\xff"));
    fs::create_dir(&not_utf8).unwrap();
    let link_to_bytes = daemon._data.path().join("link-to-bytes");
    std::os::unix::fs::symlink(&not_utf8, &link_to_bytes).unwrap();
    let with_separator = |root: &Path| PathBuf::from(format!("{}/", root.display()));
    // The root with the case of its last name changed names another directory.
    let other_case = real.with_file_name(real.file_name().unwrap().to_ascii_uppercase());
    assert_ne!(other_case, real);
    for (channel, opened, accepted, refused) in [
        (
            12,
            &real,
            vec![real.clone()],
            vec![
                link.clone(),
                with_separator(&real),
                PathBuf::new(),
                other_case,
            ],
        ),
        (
            13,
            &link,
            vec![link.clone(), real.clone()],
            vec![with_separator(&link), with_separator(&real)],
        ),
        (
            15,
            &with_separator(&link),
            vec![with_separator(&link), real.clone()],
            vec![link.clone(), with_separator(&real)],
        ),
        (
            14,
            &link_to_bytes,
            vec![link_to_bytes.clone()],
            vec![PathBuf::from(not_utf8.to_string_lossy().into_owned())],
        ),
    ] {
        let route = RouteHandle { channel, epoch: 1 };
        assert!(matches!(
            daemon
                .handler
                .bind(route, route_identity(opened, "test", "session-c"))
                .await,
            BindOutcome::Accept
        ));
        let spellings = (accepted.iter().map(|root| (root, true)))
            .chain(refused.iter().map(|root| (root, false)));
        for (spelling, accepts) in spellings {
            let read = read_request(spelling, "session-c", "explicit_search", None);
            let read = daemon.call(route, read).await;
            if accepts {
                assert_state(&read, "available", None);
            } else {
                assert_state(&read, "invalid", Some("project_mismatch"));
            }
            for mut request in [
                json!({"method": "memory.capture.status"}),
                json!({"method": "memory.review.classify.next", "classifier": "test/classifier"}),
            ] {
                request["session_id"] = json!("session-c");
                request["project_root"] = json!(spelling);
                let outcome = daemon
                    .handler
                    .dispatch_value_for_test(route, request.clone())
                    .await;
                match outcome {
                    PreparedOutcome::Response(_) => assert!(accepts, "{request}"),
                    PreparedOutcome::Error { code, message } => {
                        assert!(!accepts, "{request}: {message}");
                        assert_eq!(code, "invalid_params");
                        assert!(message.ends_with("project does not match the route"));
                    }
                    PreparedOutcome::Streamed => panic!("{request} streamed"),
                }
            }
        }
    }
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn rows_serve_only_to_the_project_their_scope_names() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    assert_state(
        &daemon.commit("a", vec![insert_decision(1)], vec![]).await,
        "available",
        None,
    );
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    let mut write_b = commit_request(&project_b, SESSION, "b", vec![insert_decision(2)], vec![]);
    write_b["session_id"] = json!("session-b");
    assert_state(&daemon.call(route_b, write_b).await, "available", None);

    // A row whose project term was redacted names no resolvable project.
    // An empty scope has no project constraint.
    store
        .commit(intent("redacted-scope"), |envelope| {
            envelope.insert_scope(project_scope_spec(
                "scope-redacted",
                &format!("/projects/{SECRET}"),
            ))?;
            envelope.insert_decision(store_decision(9, "scope-redacted", "redacted-lineage"))?;
            envelope.record_admission(admission(
                "store-decision-object-9",
                EventKind::Other,
                None,
                (SourceClass::ModelInference, TaintClass::AssistantInference),
            ))?;
            envelope.insert_scope(ScopeSpec {
                scope_id: "scope-unconstrained".to_string(),
                object_id: "scope-unconstrained".to_string(),
                domain_id: DOMAIN.to_string(),
                source_kind: "fixture".to_string(),
                source_id: "scope-unconstrained".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
                terms: Vec::new(),
            })?;
            envelope.insert_decision(store_decision(
                10,
                "scope-unconstrained",
                "unconstrained-lineage",
            ))?;
            envelope.record_admission(admission(
                "store-decision-object-10",
                EventKind::Other,
                None,
                (SourceClass::ModelInference, TaintClass::AssistantInference),
            ))?;
            Ok(String::new())
        })
        .unwrap();
    let terms = store.scope_terms("scope-redacted").unwrap();
    assert!(!terms[0].exact_value.as_deref().unwrap().contains(SECRET));

    let read_a = daemon.read("explicit_search", None).await;
    assert_eq!(object_ids(&read_a), ["decision-object-1"]);
    let mut request_b = read_request(&project_b, SESSION, "explicit_search", None);
    request_b["session_id"] = json!("session-b");
    let read_b = daemon.call(route_b, request_b).await;
    assert_eq!(object_ids(&read_b), ["decision-object-2"]);
    // The unfiltered kernel view still holds all four, so the filter is what
    // hid them.
    let all = store
        .visible_as_of(kernel::Surface::ExplicitSearch, daemon.tip())
        .unwrap();
    assert_eq!(all.rows.len(), 4);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn reads_at_a_snapshot_return_what_was_visible_then() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    // The first route write materializes the project scope used below.
    daemon
        .commit("seed", vec![insert_decision(1)], vec![])
        .await;
    let scope_id = daemon.project_scope_id().await;

    // A verified decision, the maturity `auto_inject` serves, admitted at N.
    let n = store
        .commit(intent("verified"), |envelope| {
            envelope.insert_observation(code_observation(1, "verified-lineage"))?;
            envelope.insert_decision(store_decision(1, &scope_id, "verified-lineage"))?;
            envelope.record_admission(admission(
                "store-decision-object-1",
                EventKind::CodeObserved,
                Some("observation-object-1"),
                (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
            ))?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;
    let at_n = daemon.read("auto_inject", Some(n)).await;
    assert_eq!(object_ids(&at_n), ["store-decision-object-1"]);
    assert_eq!(at_n["rows"][0]["visibility"], "visible");
    assert_eq!(
        at_n["rows"][0]["token"],
        token("store-decision-object-1", n)
    );

    // N+1: the verified decision is marked stale and a second row appears.
    store
        .commit(intent("retract"), |envelope| {
            envelope.record_admission(admission(
                "store-decision-object-1",
                EventKind::MarkStale,
                None,
                (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
            ))?;
            Ok(String::new())
        })
        .unwrap();
    daemon
        .commit("later", vec![insert_decision(2)], vec![])
        .await;

    let at_tip = daemon.read("auto_inject", None).await;
    assert_state(&at_tip, "available", None);
    assert!(object_ids(&at_tip).is_empty(), "{at_tip}");
    assert_eq!(at_tip["known_as_of"], at_tip["tip"]);
    let still_n = daemon.read("auto_inject", Some(n)).await;
    assert_eq!(object_ids(&still_n), ["store-decision-object-1"]);
    assert_eq!(still_n["known_as_of"], n);
    let explicit_at_n = daemon.read("explicit_search", Some(n)).await;
    assert_eq!(
        object_ids(&explicit_at_n),
        ["decision-object-1", "store-decision-object-1"]
    );
    let explicit_at_tip = daemon.read("explicit_search", None).await;
    assert_eq!(
        object_ids(&explicit_at_tip),
        [
            "decision-object-1",
            "decision-object-2",
            "store-decision-object-1"
        ]
    );

    let future = daemon.read("auto_inject", Some(daemon.tip() + 1)).await;
    assert_state(&future, "unavailable", Some("snapshot_diverged"));
    daemon.handler.shutdown().await.unwrap();
}

fn insert_decision_with_summary(index: i64, summary: &str) -> Value {
    let mut operation = insert_decision(index);
    operation["spec"]["payload"]["summary"] = json!(summary);
    operation
}

#[tokio::test]
async fn a_read_over_the_row_cap_serves_the_newest_rows_and_flags_truncation() {
    use daemon::kernel_routes::read::MAX_READ_ROWS;

    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    // Indices ascend with commit order, so higher indices are newer.
    let total = MAX_READ_ROWS + 1;
    let mut index = 0i64;
    let mut batch = 0usize;
    while (index as usize) < total {
        let operations: Vec<Value> = (0..256.min(total - index as usize))
            .map(|offset| insert_decision(index + offset as i64))
            .collect();
        index += operations.len() as i64;
        let response = daemon
            .commit(&format!("bulk-{batch}"), operations, vec![])
            .await;
        assert_state(&response, "available", None);
        batch += 1;
    }

    let read = daemon.read("explicit_search", None).await;
    assert_state(&read, "available", None);
    assert_eq!(read["truncated"], true, "{}", read["truncated"]);
    let rows = read["rows"].as_array().unwrap();
    assert_eq!(rows.len(), MAX_READ_ROWS);
    assert_eq!(
        rows[0]["object"]["object_id"],
        format!("decision-object-{}", total - 1)
    );
    let served: std::collections::HashSet<String> = object_ids(&read).into_iter().collect();
    let missing: Vec<i64> = (0..total as i64)
        .filter(|index| !served.contains(&format!("decision-object-{index}")))
        .collect();
    // The dropped row comes from the oldest commit, the first batch of 256.
    assert_eq!(missing.len(), 1, "{missing:?}");
    assert!(missing[0] < 256, "{missing:?}");
    let sequences: Vec<i64> = rows
        .iter()
        .map(|row| row["object"]["created_commit_seq"].as_i64().unwrap())
        .collect();
    assert!(sequences.windows(2).all(|pair| pair[0] >= pair[1]));

    // The filter returns the dropped row without truncation.
    let dropped = format!("decision-object-{}", missing[0]);
    let newest = format!("decision-object-{}", total - 1);
    let mut filtered = read_request(&daemon.project, SESSION, "explicit_search", None);
    filtered["object_ids"] = json!([dropped, newest]);
    let filtered = daemon.call(daemon.route, filtered).await;
    assert_state(&filtered, "available", None);
    assert_eq!(filtered["truncated"], false, "{}", filtered["truncated"]);
    let mut expected = vec![dropped, newest];
    expected.sort();
    assert_eq!(object_ids(&filtered), expected);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_filtered_read_serves_exactly_the_named_visible_objects() {
    use daemon::kernel_routes::read::MAX_READ_OBJECT_IDS;

    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    for index in 1..=3 {
        let response = daemon
            .commit(
                &format!("seed-{index}"),
                vec![insert_decision(index)],
                vec![],
            )
            .await;
        assert_state(&response, "available", None);
    }

    // Named ids scope the read; an id no visible row carries yields nothing.
    let mut request = read_request(&daemon.project, SESSION, "explicit_search", None);
    request["object_ids"] = json!(["decision-object-1", "decision-object-3", "absent-object"]);
    let read = daemon.call(daemon.route, request).await;
    assert_state(&read, "available", None);
    assert_eq!(read["truncated"], false, "{}", read["truncated"]);
    assert_eq!(
        object_ids(&read),
        ["decision-object-1", "decision-object-3"]
    );
    // Filtered rows keep the newest-first serving order.
    assert_eq!(read["rows"][0]["object"]["object_id"], "decision-object-3");

    // More than MAX_READ_OBJECT_IDS ids returns invalid_params.
    let ids: Vec<String> = (0..=MAX_READ_OBJECT_IDS)
        .map(|index| format!("decision-object-{index}"))
        .collect();
    let mut over = read_request(&daemon.project, SESSION, "explicit_search", None);
    over["object_ids"] = json!(ids);
    assert!(matches!(
        daemon.handler.dispatch_value_for_test(daemon.route, over).await,
        PreparedOutcome::Error { code, .. } if code == "invalid_params"
    ));
    daemon.handler.shutdown().await.unwrap();
}

fn synthetic_visible_row(created_commit_seq: i64, object_id: String) -> kernel::VisibleRow {
    kernel::VisibleRow {
        object: kernel::ObjectRow {
            object_id,
            object_kind: "decision".to_string(),
            domain_id: DOMAIN.to_string(),
            source_kind: "fixture".to_string(),
            source_id: "memory-lineage".to_string(),
            source_revision: 1,
            created_commit_seq,
            invalidated_commit_seq: None,
            superseded_by: None,
            sensitivity: Sensitivity::Normal,
        },
        visibility: kernel::SurfaceVisibility::Visible,
        labeled: false,
        scope_id: None,
    }
}

proptest::proptest! {
    #[test]
    fn bounded_selection_matches_a_full_sort_and_truncate(
        keys in proptest::collection::vec((0i64..48, 0u16..256), 0..768),
        cap in 0usize..40,
    ) {
        use daemon::kernel_routes::read::NewestRows;

        let rows: Vec<kernel::VisibleRow> = keys
            .into_iter()
            .map(|(seq, id)| synthetic_visible_row(seq, format!("object-{id}")))
            .collect();
        let mut reference = rows.clone();
        reference.sort_by(|left, right| {
            right
                .object
                .created_commit_seq
                .cmp(&left.object.created_commit_seq)
                .then_with(|| left.object.object_id.cmp(&right.object.object_id))
        });
        let reference_dropped = reference.len() > cap;
        reference.truncate(cap);

        let mut newest = NewestRows::new(cap);
        for row in rows {
            newest.push(row);
        }
        let (selected, dropped) = newest.finish();
        proptest::prop_assert_eq!(dropped, reference_dropped);
        proptest::prop_assert_eq!(selected, reference);
    }
}

#[tokio::test]
async fn a_read_over_the_byte_budget_serves_the_newest_rows_that_fit() {
    use daemon::kernel_routes::read::MAX_READ_ROW_BYTES;

    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let small = daemon
        .commit("small", vec![insert_decision(0)], vec![])
        .await;
    assert_state(&small, "available", None);
    let baseline = daemon.read("explicit_search", None).await;
    assert_eq!(baseline["truncated"], false, "{}", baseline["truncated"]);

    // Rows of ~480 KiB each, one commit apiece so each is strictly newer than the last; enough of them exceed the byte budget while every summary stays under the 512 KiB redaction limit.
    let row_bytes = 480 * 1024;
    let total = MAX_READ_ROW_BYTES / row_bytes + 3;
    let summary = "s".repeat(row_bytes);
    for index in 1..=total as i64 {
        let response = daemon
            .commit(
                &format!("big-{index}"),
                vec![insert_decision_with_summary(index, &summary)],
                vec![],
            )
            .await;
        assert_state(&response, "available", None);
    }

    let read = daemon.read("explicit_search", None).await;
    assert_state(&read, "available", None);
    assert_eq!(read["truncated"], true, "{}", read["truncated"]);
    let served = object_ids(&read);
    assert!(!served.is_empty());
    assert!(served.len() < total + 1, "{}", served.len());
    // The served set is a contiguous run of the newest commits; the small oldest row is past the stopping point even though it would fit.
    let mut expected: Vec<String> = (0..served.len())
        .map(|offset| format!("decision-object-{}", total - offset))
        .collect();
    expected.sort();
    assert_eq!(served, expected);
    daemon.handler.shutdown().await.unwrap();
}

fn verdicts(response: &Value) -> Vec<(String, String)> {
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

#[tokio::test]
async fn eligibility_verdicts_cover_every_class_and_cache_per_incarnation_and_tip() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let mut secret_decision = decision_spec(8);
    secret_decision["sensitivity"] = json!("secret");
    let mut sensitive_decision = decision_spec(9);
    sensitive_decision["sensitivity"] = json!("sensitive");
    daemon
        .commit(
            "create",
            vec![
                insert_decision(1),
                insert_decision(2),
                insert_decision(3),
                insert_decision(4),
                insert_decision(6),
                json!({"op": "insert_decision", "spec": secret_decision}),
                json!({"op": "insert_decision", "spec": sensitive_decision}),
            ],
            vec![],
        )
        .await;
    daemon
        .commit(
            "change",
            vec![
                json!({"op": "retire_decision", "object_id": "decision-object-2"}),
                json!({"op": "supersede_decision", "replaced_object_id": "decision-object-3", "spec": decision_spec(5)}),
            ],
            vec![],
        )
        .await;
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    let mut write_b = commit_request(&project_b, SESSION, "b", vec![insert_decision(7)], vec![]);
    write_b["session_id"] = json!("session-b");
    daemon.call(route_b, write_b).await;
    // Written `normal`, but admitted under a `personal` taint whose floor the
    // serving view folds onto the object as `sensitive`.
    let mut personal = commit_request(
        &daemon.project,
        SESSION,
        "personal",
        vec![insert_decision(10)],
        vec![],
    );
    personal["asserted_taint_class"] = json!("personal");
    assert_state(
        &daemon.call(daemon.route, personal).await,
        "available",
        None,
    );
    // A contradicted decision stays live and normal, but `kernel.read` hides it.
    daemon
        .commit("create-11", vec![insert_decision(11)], vec![])
        .await;
    store
        .commit(intent("contradict-11"), |envelope| {
            envelope.record_admission(admission(
                "decision-object-11",
                EventKind::Contradict,
                None,
                (SourceClass::ModelInference, TaintClass::AssistantInference),
            ))?;
            Ok(String::new())
        })
        .unwrap();
    let sensitive = store
        .ingest_artifact(ingest_request(
            "sensitive",
            b"sensitive bytes",
            Sensitivity::Sensitive,
        ))
        .unwrap();

    let candidates = vec![
        json!({"object_id": "decision-object-1", "source_revision": 1}),
        json!({"object_id": "decision-object-2", "source_revision": 2}),
        json!({"object_id": "decision-object-3", "source_revision": 3}),
        json!({"object_id": "decision-object-4", "source_revision": 40}),
        json!({"object_id": "decision-object-7", "source_revision": 7}),
        json!({"object_id": "decision-object-6", "source_revision": 6, "artifact_digest": sensitive.digest}),
        json!({"object_id": "never-written", "source_revision": 1}),
        // Eligibility checks an object's class even when the object cites no artifact.
        json!({"object_id": "decision-object-8", "source_revision": 8}),
        json!({"object_id": "decision-object-9", "source_revision": 9}),
        json!({"object_id": "decision-object-10", "source_revision": 10}),
        json!({"object_id": "decision-object-11", "source_revision": 11}),
    ];
    let request = eligibility_request(&daemon.project, SESSION, "remote", candidates.clone());
    let first = daemon.call(daemon.route, request.clone()).await;
    assert_state(&first, "available", None);
    assert_eq!(first["known_as_of"], daemon.tip());
    assert_eq!(first["cache_hits"], 0);
    assert_eq!(
        verdicts(&first),
        [
            ("decision-object-1", "ok"),
            ("decision-object-2", "retracted"),
            ("decision-object-3", "superseded"),
            ("decision-object-4", "stale"),
            ("decision-object-7", "wrong_scope"),
            ("decision-object-6", "provider_sensitive"),
            ("never-written", "retracted"),
            ("decision-object-8", "provider_sensitive"),
            ("decision-object-9", "provider_sensitive"),
            ("decision-object-10", "provider_sensitive"),
            ("decision-object-11", "hidden"),
        ]
        .map(|(id, verdict)| (id.to_string(), verdict.to_string()))
    );
    assert_eq!(daemon.handler.eligibility_cache_len_for_test(), 11);

    // Same tip, same candidates: every verdict comes from the cache.
    let second = daemon.call(daemon.route, request.clone()).await;
    assert_eq!(second["cache_hits"], 11);
    assert_eq!(verdicts(&second), verdicts(&first));
    // An oversized id or a malformed digest never reaches the cache.
    for candidate in [
        json!({"object_id": "x".repeat(daemon::kernel_routes::eligibility::MAX_OBJECT_ID_BYTES + 1), "source_revision": 1}),
        json!({"object_id": "", "source_revision": 1}),
        json!({"object_id": "decision-object-1", "source_revision": 1, "artifact_digest": sensitive.digest.to_uppercase()}),
    ] {
        assert!(matches!(
            daemon
                .handler
                .dispatch_value_for_test(
                    daemon.route,
                    eligibility_request(&daemon.project, SESSION, "remote", vec![candidate]),
                )
                .await,
            PreparedOutcome::Error { code, .. } if code == "invalid_params"
        ));
    }
    assert_eq!(daemon.handler.eligibility_cache_len_for_test(), 11);
    // A different declared revision is a different key and a different verdict.
    let revised = daemon
        .call(
            daemon.route,
            eligibility_request(
                &daemon.project,
                SESSION,
                "remote",
                vec![json!({"object_id": "decision-object-1", "source_revision": 2})],
            ),
        )
        .await;
    assert_eq!(revised["cache_hits"], 0);
    assert_eq!(verdicts(&revised)[0].1, "stale");
    // Locally the sensitive artifact is eligible; destination is part of the key.
    let local = daemon
        .call(
            daemon.route,
            eligibility_request(&daemon.project, SESSION, "local", candidates.clone()),
        )
        .await;
    assert_eq!(local["cache_hits"], 0);
    assert_eq!(verdicts(&local)[5].1, "ok");
    // A secret object is refused locally too; a sensitive one is eligible.
    assert_eq!(verdicts(&local)[7].1, "provider_sensitive");
    assert_eq!(verdicts(&local)[8].1, "ok");
    assert_eq!(verdicts(&local)[9].1, "ok");
    // A hidden object is refused locally as well.
    assert_eq!(verdicts(&local)[10].1, "hidden");

    // Retiring the `ok` candidate moves the tip, so the old entries stop matching.
    daemon
        .commit(
            "retire-1",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-1"})],
            vec![],
        )
        .await;
    let third = daemon.call(daemon.route, request.clone()).await;
    assert_eq!(third["cache_hits"], 0);
    assert_eq!(verdicts(&third)[0].1, "retracted");

    // Dropping the store slot empties the map with it.
    assert!(daemon.handler.eligibility_cache_len_for_test() > 0);
    daemon.handler.shutdown().await.unwrap();
    assert_eq!(daemon.handler.eligibility_cache_len_for_test(), 0);
}

#[tokio::test]
async fn an_unadmitted_object_is_hidden_and_an_unadmitted_secret_is_provider_sensitive() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let scope_id = daemon.project_scope_id().await;
    // Written under the project's scope with no admission decision: no read
    // serves either, and one carries a secret class in the registry.
    store
        .commit(intent("unadmitted"), |envelope| {
            envelope.insert_decision(store_decision(1, &scope_id, "unadmitted-lineage"))?;
            let mut secret = store_decision(2, &scope_id, "unadmitted-lineage");
            secret.sensitivity = Sensitivity::Secret;
            envelope.insert_decision(secret)?;
            Ok(String::new())
        })
        .unwrap();
    for destination in ["local", "remote"] {
        let response = daemon
            .call(
                daemon.route,
                eligibility_request(
                    &daemon.project,
                    SESSION,
                    destination,
                    vec![
                        json!({"object_id": "store-decision-object-1", "source_revision": 1}),
                        json!({"object_id": "store-decision-object-2", "source_revision": 1}),
                    ],
                ),
            )
            .await;
        assert_eq!(
            verdicts(&response),
            [
                ("store-decision-object-1", "hidden"),
                ("store-decision-object-2", "provider_sensitive"),
            ]
            .map(|(id, verdict)| (id.to_string(), verdict.to_string())),
            "destination {destination}"
        );
    }
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_replayed_ingest_that_tightens_classification_is_not_served_from_the_cache() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let payload = b"replayable bytes";
    let handle = store
        .ingest_artifact(ingest_request("replay", payload, Sensitivity::Normal))
        .unwrap();
    let request = eligibility_request(
        &daemon.project,
        SESSION,
        "remote",
        vec![
            json!({"object_id": "decision-object-1", "source_revision": 1, "artifact_digest": handle.digest}),
        ],
    );
    let first = daemon.call(daemon.route, request.clone()).await;
    assert_eq!(verdicts(&first)[0].1, "ok");
    let tip = daemon.tip();

    // The same intent with a stronger policy replays the receipt and publishes the
    // tightened classification as one commit, so the verdict cached at the earlier
    // tip cannot answer the replayed request.
    let mut stronger = ingest_request("replay", payload, Sensitivity::Sensitive);
    stronger.provider_egress = ProviderEgress::LocalOnly;
    let replayed = store.ingest_artifact(stronger).unwrap();
    assert_eq!(replayed.digest, handle.digest);
    let tightened_tip = daemon.tip();
    assert_eq!(tightened_tip, tip + 1, "a tightening replay is one commit");

    let second = daemon.call(daemon.route, request).await;
    assert_eq!(second["known_as_of"], tightened_tip);
    assert_eq!(second["cache_hits"], 0);
    assert_eq!(verdicts(&second)[0].1, "provider_sensitive");
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn an_artifact_purge_advances_the_commit_sequence() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let handle = store
        .ingest_artifact(ingest_request("purged", b"purge me", Sensitivity::Normal))
        .unwrap();
    let before = daemon.tip();
    let result = store
        .delete_artifact(ArtifactDeletionRequest {
            intent: intent("purge"),
            identity: ArtifactDeletionIdentity::Digest(handle.digest.clone()),
            kind: ArtifactDeletionKind::Purge,
            operator_id: Some("operator-1".to_string()),
            target_locator: Some("incident://secret-1".to_string()),
            reason: Some("secret".to_string()),
            deleted_at: 42,
        })
        .unwrap();
    let after = daemon.tip();
    assert!(after > before, "purge left the tip at {before}");
    assert_eq!(result.commit_seq, after);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_commit_that_cannot_take_the_writer_by_its_deadline_is_store_busy() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let held = store.clone();
    let holder = std::thread::spawn(move || {
        held.commit(intent("hold"), |_| {
            std::thread::sleep(Duration::from_millis(1_500));
            Ok(String::new())
        })
        .unwrap()
    });
    // Let the holder take the writer before the bounded commit asks for it.
    tokio::time::sleep(Duration::from_millis(200)).await;
    let mut bounded = commit_request(
        &daemon.project,
        SESSION,
        "bounded",
        vec![insert_decision(1)],
        vec![],
    );
    bounded["deadline_ms"] = json!(100);
    let started = Instant::now();
    let busy = daemon.call(daemon.route, bounded).await;
    assert_state(&busy, "unavailable", Some("store_busy"));
    assert!(
        started.elapsed() < Duration::from_millis(1_200),
        "{:?}",
        started.elapsed()
    );
    holder.join().unwrap();

    let landed = daemon
        .commit("after", vec![insert_decision(2)], vec![])
        .await;
    assert_state(&landed, "available", None);
    let read = daemon.read("explicit_search", None).await;
    assert_eq!(object_ids(&read), ["decision-object-2"]);
    daemon.handler.shutdown().await.unwrap();
}

// ---------------------------------------------------------------------------
// Serving policy and the egress decision
// ---------------------------------------------------------------------------

fn gated_read_request(project: &Path, surface: &str, now_ms: i64) -> Value {
    let mut request = read_request(project, SESSION, surface, None);
    request["gated"] = json!(true);
    request["now_ms"] = json!(now_ms);
    request
}

fn core_connection(daemon: &Daemon) -> rusqlite::Connection {
    rusqlite::Connection::open(kernel_root(&daemon.descriptor).join("kernel.sqlite")).unwrap()
}

/// The newest outbox position, which is always the last row of its commit and
/// so a legal publication watermark.
fn newest_outbox_position(daemon: &Daemon) -> i64 {
    core_connection(daemon)
        .query_row("SELECT MAX(outbox_position) FROM outbox", [], |row| {
            row.get(0)
        })
        .unwrap()
}

/// Creation time of the oldest outbox row past `checkpoint`, the row whose
/// age the lag facts report.
fn oldest_unconsumed_created_at(daemon: &Daemon, checkpoint: i64) -> i64 {
    core_connection(daemon)
        .query_row(
            "SELECT MIN(created_at) FROM outbox WHERE commit_seq > ?1",
            [checkpoint],
            |row| row.get(0),
        )
        .unwrap()
}

impl Daemon {
    async fn gated_read(&self, surface: &str, now_ms: i64) -> Value {
        self.call(
            self.route,
            gated_read_request(&self.project, surface, now_ms),
        )
        .await
    }

    fn register_consumer(&self, consumer: &str) -> i64 {
        self.store()
            .commit(intent(&format!("register-{consumer}")), |envelope| {
                envelope.register_outbox_consumer(consumer, 1)?;
                Ok(String::new())
            })
            .unwrap()
            .commit_seq
    }

    /// Registers `consumer` and acknowledges its own registration row, so
    /// only later domain rows count as lag.
    fn register_caught_up_consumer(&self, consumer: &str) -> i64 {
        let registered = self.register_consumer(consumer);
        self.store()
            .acknowledge_outbox(consumer, registered, 1)
            .unwrap();
        registered
    }

    fn deregister_consumer(&self, consumer: &str) {
        self.store()
            .commit(intent(&format!("deregister-{consumer}")), |envelope| {
                envelope.deregister_outbox_consumer(consumer, 1)?;
                Ok(String::new())
            })
            .unwrap();
    }

    /// Emits `count` outbox rows and publishes every row emitted so far.
    fn publish_domains(&self, first: i64, count: i64) {
        let store = self.store();
        let mut next = first;
        while next < first + count {
            let batch = (first + count - next).min(2_500);
            insert_domains(&store, next, batch);
            next += batch;
        }
        store
            .mark_outbox_published_through(newest_outbox_position(self), 1)
            .unwrap();
    }
}

fn assert_stale(value: &Value, lag_positions: i64) {
    assert_state(value, "stale", None);
    assert_eq!(value["state"]["lag_positions"], lag_positions, "{value}");
    assert!(value.get("rows").is_none(), "{value}");
}

#[tokio::test]
async fn search_returns_stale_marker_and_injection_abstains_past_threshold() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("create-1", vec![insert_decision(1)], vec![])
        .await;

    // No registered consumer: freshness cannot be judged, so explicit search
    // says so, automatic surfaces abstain, and ungated reads serve rows.
    let explicit = daemon.gated_read("explicit_search", 1).await;
    assert_state(&explicit, "unavailable", Some("no_required_consumer"));
    assert!(explicit.get("rows").is_none());
    for surface in ["auto_search", "auto_inject"] {
        assert_state(&daemon.gated_read(surface, 1).await, "abstained", None);
    }
    assert_eq!(
        object_ids(&daemon.read("explicit_search", None).await),
        ["decision-object-1"]
    );

    // A consumer caught up to its registration, then 9,999 published rows.
    let registered = daemon.register_caught_up_consumer("projector");
    daemon.publish_domains(1, 9_999);
    let created_at = oldest_unconsumed_created_at(&daemon, registered);
    let below = daemon
        .gated_read("explicit_search", created_at + 59_999)
        .await;
    assert_state(&below, "available", None);
    assert_eq!(object_ids(&below), ["decision-object-1"]);

    // The 10,000th published position trips the counter threshold.
    daemon.publish_domains(10_000, 1);
    let stale = daemon
        .gated_read("explicit_search", created_at + 59_999)
        .await;
    assert_stale(&stale, 10_000);
    assert_eq!(stale["state"]["oldest_unconsumed_age_ms"], 59_999);
    for surface in ["auto_search", "auto_inject"] {
        let abstained = daemon.gated_read(surface, created_at + 59_999).await;
        assert_state(&abstained, "abstained", None);
        assert_eq!(abstained["state"]["lag_positions"], 10_000);
        assert!(abstained.get("rows").is_none());
    }
    // Canonical writes continue past the threshold, and ungated reads see them.
    let receipt = daemon
        .commit("create-2", vec![insert_decision(2)], vec![])
        .await;
    assert_state(&receipt, "available", None);
    assert!(receipt["receipt"]["commit_seq"].is_i64(), "{receipt}");
    assert_eq!(
        object_ids(&daemon.read("explicit_search", None).await),
        ["decision-object-1", "decision-object-2"]
    );
    assert_state(&daemon.read("auto_search", None).await, "available", None);

    // Acknowledging everything but the last commit leaves one unpublished
    // commit whose age alone decides the verdict.
    let tip = daemon.tip();
    store.acknowledge_outbox("projector", tip - 1, 1).unwrap();
    let created_at = oldest_unconsumed_created_at(&daemon, tip - 1);
    let fresh = daemon
        .gated_read("explicit_search", created_at + 59_999)
        .await;
    assert_state(&fresh, "available", None);
    assert_eq!(fresh["known_as_of"], tip);
    let aged = daemon
        .gated_read("explicit_search", created_at + 60_000)
        .await;
    assert_stale(&aged, 0);
    assert_eq!(aged["state"]["oldest_unconsumed_age_ms"], 60_000);
    assert_state(
        &daemon.gated_read("auto_search", created_at + 60_000).await,
        "abstained",
        None,
    );

    // Catching up and leaving returns the store to the unjudgeable state.
    store.acknowledge_outbox("projector", tip, 1).unwrap();
    daemon.deregister_consumer("projector");
    assert_state(
        &daemon
            .gated_read("explicit_search", created_at + 60_000)
            .await,
        "unavailable",
        Some("no_required_consumer"),
    );

    // A consumer that joins behind 12,000 published rows is stale by exactly
    // that many until it acknowledges past the threshold.
    let before = daemon.tip();
    let first_batch = insert_domains(&store, 20_000, 1_000);
    daemon.publish_domains(21_000, 11_000);
    let joined = daemon.register_consumer("late");
    store.acknowledge_outbox("late", before, 1).unwrap();
    let created_at = oldest_unconsumed_created_at(&daemon, before);
    assert_stale(
        &daemon.gated_read("explicit_search", created_at).await,
        12_000,
    );
    store.acknowledge_outbox("late", first_batch, 1).unwrap();
    assert_stale(
        &daemon.gated_read("explicit_search", created_at).await,
        11_000,
    );
    // The next commit holds 2,500 rows, so acknowledging it crosses back
    // under the threshold.
    store
        .acknowledge_outbox("late", first_batch + 1, 1)
        .unwrap();
    let caught_up = daemon.gated_read("explicit_search", created_at).await;
    assert_state(&caught_up, "available", None);
    assert_eq!(
        object_ids(&caught_up),
        ["decision-object-1", "decision-object-2"]
    );
    store.acknowledge_outbox("late", joined, 1).unwrap();
    daemon.deregister_consumer("late");
    assert_state(
        &daemon.gated_read("explicit_search", created_at).await,
        "unavailable",
        Some("no_required_consumer"),
    );
    assert_state(
        &daemon.gated_read("auto_search", created_at).await,
        "abstained",
        None,
    );
    daemon.handler.shutdown().await.unwrap();
}

/// Stands in for a provider: the test dispatches through it only when the
/// gate answered `allowed`, so its count is the number of requests made.
struct Recorder(std::sync::atomic::AtomicUsize);

impl Recorder {
    fn dispatch(&self) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }

    fn requests(&self) -> usize {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }
}

impl Daemon {
    /// Asks the gate, dispatches through `recorder` exactly when it allows, and returns the wire decision.
    async fn egress(
        &self,
        recorder: &Recorder,
        digest: &str,
        destination: &str,
        asserted: &str,
        owning_object_id: &str,
    ) -> Value {
        let response = self
            .call(
                self.route,
                egress_request(
                    &self.project,
                    SESSION,
                    digest,
                    destination,
                    asserted,
                    owning_object_id,
                ),
            )
            .await;
        let whole = json!({"state": {"kind": "available"}, "decision": response["decision"]});
        assert_eq!(response, whole);
        if response["decision"] == json!("allowed") {
            recorder.dispatch();
        }
        response["decision"].clone()
    }
}

fn refused(reason: &str) -> Value {
    json!({"refused": reason})
}

fn citing_decision(index: i64, evidence_id: &str) -> Value {
    let mut spec = decision_spec(index);
    spec["evidence_id"] = json!(evidence_id);
    json!({"op": "insert_decision", "spec": spec})
}

async fn egress_fixture(daemon: &Daemon) -> [String; 3] {
    let store = daemon.store();
    seed_domain(&store);
    let normal = store
        .ingest_artifact(ingest_request(
            "normal",
            b"public bytes",
            Sensitivity::Normal,
        ))
        .unwrap();
    let sensitive = store
        .ingest_artifact(ingest_request(
            "sensitive",
            b"private bytes",
            Sensitivity::Sensitive,
        ))
        .unwrap();
    let secret = store
        .ingest_artifact(ingest_request(
            "secret",
            b"classified bytes",
            Sensitivity::Secret,
        ))
        .unwrap();
    let owners = daemon
        .commit(
            "create-owners",
            vec![
                citing_decision(1, &normal.evidence_id),
                citing_decision(3, &sensitive.evidence_id),
                citing_decision(6, &secret.evidence_id),
            ],
            vec![],
        )
        .await;
    assert_state(&owners, "available", None);
    let normal_b = store
        .ingest_artifact(ingest_request(
            "normal-b",
            b"public bytes",
            Sensitivity::Normal,
        ))
        .unwrap();
    assert_eq!(normal_b.digest, normal.digest);
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    let mut write_b = commit_request(
        &project_b,
        SESSION,
        "b",
        vec![citing_decision(2, &normal_b.evidence_id)],
        vec![],
    );
    write_b["session_id"] = json!("session-b");
    assert_state(&daemon.call(route_b, write_b).await, "available", None);
    [normal.digest, sensitive.digest, secret.digest]
}

#[tokio::test]
async fn egress_gate_rejects_sensitive_remote_and_all_secret_without_a_request() {
    let daemon = Daemon::start().await;
    let [normal, sensitive, secret] = egress_fixture(&daemon).await;
    let recorder = Recorder(std::sync::atomic::AtomicUsize::new(0));
    let [owner_1, owner_3, owner_6] = [1, 3, 6].map(|index| format!("decision-object-{index}"));

    assert_eq!(
        daemon
            .egress(&recorder, &sensitive, "remote", "normal", &owner_3)
            .await,
        refused("under_declared")
    );
    // An honest declaration of the same artifact fails on its destination: the refusal above is the declaration's.
    assert_eq!(
        daemon
            .egress(&recorder, &sensitive, "remote", "sensitive", &owner_3)
            .await,
        refused("sensitive_remote")
    );
    for destination in ["local", "remote"] {
        for asserted in ["normal", "sensitive", "secret"] {
            assert_eq!(
                daemon
                    .egress(&recorder, &secret, destination, asserted, &owner_6)
                    .await,
                refused("secret"),
                "{destination} {asserted}"
            );
        }
    }
    assert_eq!(
        daemon
            .egress(&recorder, &"a".repeat(64), "remote", "normal", &owner_1)
            .await,
        refused("unknown_sensitive")
    );
    assert_eq!(
        daemon
            .egress(&recorder, &normal, "remote", "normal", "decision-object-2")
            .await,
        refused("unknown_sensitive")
    );
    assert_eq!(
        daemon
            .egress(&recorder, &normal, "remote", "normal", "never-written")
            .await,
        refused("unknown_sensitive")
    );
    assert_eq!(recorder.requests(), 0, "a refusal made a provider request");

    assert_eq!(
        daemon
            .egress(&recorder, &normal, "remote", "normal", &owner_1)
            .await,
        json!("allowed")
    );
    assert_eq!(recorder.requests(), 1);
    // Local egress of a sensitive artifact is eligible when declared honestly.
    assert_eq!(
        daemon
            .egress(
                &recorder,
                &sensitive,
                "local",
                "sensitive",
                "decision-object-3"
            )
            .await,
        json!("allowed")
    );
    assert_eq!(recorder.requests(), 2);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn egress_gate_requires_the_owning_object_to_cite_the_artifact() {
    let daemon = Daemon::start().await;
    let [normal, sensitive, _] = egress_fixture(&daemon).await;
    let recorder = Recorder(std::sync::atomic::AtomicUsize::new(0));

    assert_eq!(
        daemon
            .egress(&recorder, &normal, "remote", "normal", "decision-object-3")
            .await,
        refused("unknown_sensitive")
    );
    assert_eq!(
        daemon
            .egress(
                &recorder,
                &sensitive,
                "local",
                "sensitive",
                "decision-object-1"
            )
            .await,
        refused("wrong_scope")
    );
    assert_eq!(recorder.requests(), 0);

    assert_eq!(
        daemon
            .egress(&recorder, &normal, "remote", "normal", "decision-object-1")
            .await,
        json!("allowed")
    );
    assert_eq!(
        daemon
            .egress(
                &recorder,
                &sensitive,
                "local",
                "sensitive",
                "decision-object-3"
            )
            .await,
        json!("allowed")
    );
    assert_eq!(recorder.requests(), 2);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn egress_gate_requires_the_owning_object_to_be_live_and_unsuperseded() {
    let daemon = Daemon::start().await;
    let [normal, sensitive, _] = egress_fixture(&daemon).await;
    let recorder = Recorder(std::sync::atomic::AtomicUsize::new(0));
    assert_eq!(
        daemon
            .egress(&recorder, &normal, "remote", "normal", "decision-object-1")
            .await,
        json!("allowed")
    );
    assert_eq!(recorder.requests(), 1);

    // Owner 1 is retired and owner 3 superseded; both registry rows still
    // carry their scope and citation, so only liveness separates them from a
    // vouching owner.
    let mut successor = decision_spec(4);
    successor["evidence_id"] = json!("evidence-sensitive");
    let changed = daemon
        .commit(
            "retract-owners",
            vec![
                json!({"op": "retire_decision", "object_id": "decision-object-1"}),
                json!({"op": "supersede_decision", "replaced_object_id": "decision-object-3", "spec": successor}),
            ],
            vec![],
        )
        .await;
    assert_state(&changed, "available", None);
    assert_eq!(
        daemon
            .egress(&recorder, &normal, "remote", "normal", "decision-object-1")
            .await,
        refused("unknown_sensitive")
    );
    assert_eq!(
        daemon
            .egress(
                &recorder,
                &sensitive,
                "local",
                "sensitive",
                "decision-object-3"
            )
            .await,
        refused("wrong_scope")
    );
    // The live successor vouches for the same artifact.
    assert_eq!(
        daemon
            .egress(
                &recorder,
                &sensitive,
                "local",
                "sensitive",
                "decision-object-4"
            )
            .await,
        json!("allowed")
    );
    assert_eq!(recorder.requests(), 2);

    // Retiring the cited evidence withdraws the citation even though the
    // owner stays live; without live metadata the local verdict alone would
    // still be `allowed`.
    daemon
        .store()
        .delete_artifact(ArtifactDeletionRequest {
            intent: intent("retire-evidence"),
            identity: ArtifactDeletionIdentity::EvidenceId("evidence-sensitive".to_string()),
            kind: ArtifactDeletionKind::Delete,
            operator_id: None,
            target_locator: None,
            reason: None,
            deleted_at: 43,
        })
        .unwrap();
    assert!(is_live(&daemon.store(), "decision-object-4"));
    assert_eq!(
        daemon
            .egress(
                &recorder,
                &sensitive,
                "local",
                "sensitive",
                "decision-object-4"
            )
            .await,
        refused("wrong_scope")
    );
    assert_eq!(recorder.requests(), 2);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn egress_gate_requires_the_owning_object_to_be_served() {
    let daemon = Daemon::start().await;
    let [normal, _, _] = egress_fixture(&daemon).await;
    let recorder = Recorder(std::sync::atomic::AtomicUsize::new(0));
    assert_eq!(
        daemon
            .egress(&recorder, &normal, "remote", "normal", "decision-object-1")
            .await,
        json!("allowed")
    );
    assert_eq!(recorder.requests(), 1);

    // A contradicted owner stays live and unsuperseded but no read serves it.
    daemon
        .store()
        .commit(intent("contradict-owner"), |envelope| {
            envelope.record_admission(admission(
                "decision-object-1",
                EventKind::Contradict,
                None,
                (SourceClass::ModelInference, TaintClass::AssistantInference),
            ))?;
            Ok(String::new())
        })
        .unwrap();
    assert!(is_live(&daemon.store(), "decision-object-1"));
    assert_eq!(
        daemon
            .egress(&recorder, &normal, "remote", "normal", "decision-object-1")
            .await,
        refused("wrong_scope")
    );
    assert_eq!(recorder.requests(), 1);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn egress_gate_judges_the_owner_by_its_served_class() {
    let daemon = Daemon::start().await;
    let [normal, _, _] = egress_fixture(&daemon).await;
    let recorder = Recorder(std::sync::atomic::AtomicUsize::new(0));
    // Written `normal`, admitted under a `personal` taint: the serving view
    // classes the owner `sensitive` even though the artifact it cites is normal.
    let mut personal = commit_request(
        &daemon.project,
        SESSION,
        "personal-owner",
        vec![citing_decision(5, "evidence-normal")],
        vec![],
    );
    personal["asserted_taint_class"] = json!("personal");
    assert_state(
        &daemon.call(daemon.route, personal).await,
        "available",
        None,
    );
    assert_eq!(
        daemon
            .egress(&recorder, &normal, "remote", "normal", "decision-object-5")
            .await,
        refused("owner_sensitive")
    );
    assert_eq!(recorder.requests(), 0);
    assert_eq!(
        daemon
            .egress(&recorder, &normal, "local", "normal", "decision-object-5")
            .await,
        json!("allowed")
    );
    assert_eq!(recorder.requests(), 1);
    daemon.handler.shutdown().await.unwrap();
}

async fn commit_b(
    daemon: &Daemon,
    route_b: RouteHandle,
    project_b: &Path,
    key: &str,
    operations: Vec<Value>,
) -> Value {
    let mut request = commit_request(project_b, SESSION, key, operations, vec![]);
    request["session_id"] = json!("session-b");
    daemon.call(route_b, request).await
}

fn is_live(store: &kernel::KernelStore, object_id: &str) -> bool {
    let (_, states) = store.object_states(&[object_id.to_string()]).unwrap();
    states[0]
        .as_ref()
        .is_some_and(|state| state.object.invalidated_commit_seq.is_none())
}

#[tokio::test]
async fn another_projects_objects_are_not_found_through_commit_targets_or_tokens() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    assert_state(
        &daemon.commit("a", vec![insert_decision(1)], vec![]).await,
        "available",
        None,
    );
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    assert_state(
        &commit_b(&daemon, route_b, &project_b, "b", vec![insert_decision(2)]).await,
        "available",
        None,
    );

    let retired = daemon
        .commit(
            "retire-foreign",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-2"})],
            vec![],
        )
        .await;
    assert_state(&retired, "invalid", Some("not_found"));
    assert!(is_live(&store, "decision-object-2"));

    let superseded = daemon
        .commit(
            "supersede-foreign",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "decision-object-2", "spec": decision_spec(3)})],
            vec![],
        )
        .await;
    assert_state(&superseded, "invalid", Some("not_found"));
    assert!(is_live(&store, "decision-object-2"));

    let folded = daemon
        .commit(
            "fold-into-foreign",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "decision-object-1", "spec": decision_spec(2)})],
            vec![],
        )
        .await;
    assert_state(&folded, "invalid", Some("not_found"));
    assert!(is_live(&store, "decision-object-1"));

    // A retired foreign id answers the same as a live one, not `already_exists`.
    assert_state(
        &commit_b(
            &daemon,
            route_b,
            &project_b,
            "retire-b",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-2"})],
        )
        .await,
        "available",
        None,
    );
    let tip = daemon.tip();
    let folded_into_retired = daemon
        .commit(
            "fold-into-retired-foreign",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "decision-object-1", "spec": decision_spec(2)})],
            vec![],
        )
        .await;
    assert_state(&folded_into_retired, "invalid", Some("not_found"));
    assert!(is_live(&store, "decision-object-1"));

    let probed = daemon
        .commit(
            "probe-foreign",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-1"})],
            vec![token("decision-object-2", tip)],
        )
        .await;
    assert_state(&probed, "invalid", Some("not_found"));
    assert!(is_live(&store, "decision-object-1"));

    let missing = daemon
        .commit(
            "retire-missing",
            vec![json!({"op": "retire_decision", "object_id": "never-written"})],
            vec![],
        )
        .await;
    assert_state(&missing, "invalid", Some("not_found"));

    // A dependency target is refused like a mutation target.
    let implements = daemon
        .commit(
            "implement-foreign",
            vec![observation_implementing(1, "decision-object-2")],
            vec![],
        )
        .await;
    assert_state(&implements, "invalid", Some("not_found"));
    // The applicability reducer reads `applicability_target` the same way.
    let targets = daemon
        .commit(
            "target-foreign",
            vec![observation_depending(
                4,
                "decision-object-2",
                "applicability_target",
            )],
            vec![],
        )
        .await;
    assert_state(&targets, "invalid", Some("not_found"));
    assert_eq!(daemon.tip(), tip, "a refused commit writes nothing");

    let own = daemon
        .commit(
            "implement-own",
            vec![observation_implementing(2, "decision-object-1")],
            vec![],
        )
        .await;
    assert_state(&own, "available", None);
    // Every dependency kind is held to the bound project, so a row that
    // carries no scope, such as the domain's, answers as an id never written.
    let cites_domain = daemon
        .commit(
            "cite-domain",
            vec![observation_depending(3, "domain-object", "about")],
            vec![],
        )
        .await;
    assert_state(&cites_domain, "invalid", Some("not_found"));
    daemon.handler.shutdown().await.unwrap();
}

fn observation_implementing(index: i64, decision_object_id: &str) -> Value {
    observation_depending(index, decision_object_id, "implements")
}

fn observation_depending(index: i64, dependency_object_id: &str, kind: &str) -> Value {
    json!({
        "op": "insert_observation",
        "spec": {
            "observation_id": format!("observation-{index}"),
            "object_id": format!("observation-object-{index}"),
            "domain_id": DOMAIN,
            "observation_kind": "code_present",
            "payload": {"summary": "code present", "classification": "code_present"},
            "observed_at": index,
            "dependencies": [
                {"dependency_object_id": dependency_object_id, "dependency_kind": kind}
            ],
            "source_id": "memory-lineage",
            "source_revision": index,
        },
    })
}

#[tokio::test]
async fn a_row_under_any_scope_naming_the_project_is_readable_and_mutable() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    assert_state(
        &daemon
            .commit("seed", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    // Another producer's scope, under its own id, names this route's root by
    // the digest of its canonical path.
    let root = daemon.project.canonicalize().unwrap();
    store
        .commit(intent("alias-scope"), |envelope| {
            envelope.insert_scope(project_scope_spec(
                "scope-alias",
                &sha256_hex(root.to_string_lossy().as_bytes()),
            ))?;
            envelope.insert_decision(store_decision(1, "scope-alias", "alias-lineage"))?;
            envelope.record_admission(admission(
                "store-decision-object-1",
                EventKind::Other,
                None,
                (SourceClass::ModelInference, TaintClass::AssistantInference),
            ))?;
            // A set term that lists this project's digest among others names
            // it just as well.
            envelope.insert_scope(ScopeSpec {
                scope_id: "scope-set".to_string(),
                object_id: "scope-set".to_string(),
                domain_id: DOMAIN.to_string(),
                source_kind: "fixture".to_string(),
                source_id: "scope-set".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
                terms: vec![ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "set".to_string(),
                    set_values: Some(vec![
                        sha256_hex(b"another-project"),
                        sha256_hex(root.to_string_lossy().as_bytes()),
                    ]),
                    ..ScopeTermSpec::default()
                }],
            })?;
            envelope.insert_decision(store_decision(2, "scope-set", "set-lineage"))?;
            envelope.record_admission(admission(
                "store-decision-object-2",
                EventKind::Other,
                None,
                (SourceClass::ModelInference, TaintClass::AssistantInference),
            ))?;
            Ok(String::new())
        })
        .unwrap();

    let read = daemon.read("explicit_search", None).await;
    assert_eq!(
        object_ids(&read),
        [
            "decision-object-1",
            "store-decision-object-1",
            "store-decision-object-2"
        ]
    );
    let known_as_of = read["known_as_of"].as_i64().unwrap();
    // The write path honours the token the read handed out.
    let retired = daemon
        .commit(
            "retire-alias",
            vec![json!({"op": "retire_decision", "object_id": "store-decision-object-1"})],
            vec![token("store-decision-object-1", known_as_of)],
        )
        .await;
    assert_state(&retired, "available", None);
    assert!(!is_live(&store, "store-decision-object-1"));
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_write_naming_an_existing_id_is_already_exists_not_a_retryable_conflict() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("first", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let tip = daemon.tip();
    let duplicate = daemon
        .commit("second", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&duplicate, "invalid", Some("already_exists"));
    assert_eq!(daemon.tip(), tip);
    let retried = daemon
        .commit(
            "third",
            vec![insert_decision(1)],
            vec![token("decision-object-1", tip)],
        )
        .await;
    assert_state(&retried, "invalid", Some("already_exists"));
    assert_eq!(daemon.tip(), tip);

    // A successor whose revision does not advance is not a storage constraint:
    // every id is fresh, and a higher revision lands.
    let mut stalled = decision_spec(2);
    stalled["source_revision"] = json!(1);
    let stalled = daemon
        .commit(
            "stalled",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "decision-object-1", "spec": stalled})],
            vec![],
        )
        .await;
    assert_state(&stalled, "invalid", Some("revision_not_advanced"));
    assert_eq!(daemon.tip(), tip);
    let advanced = daemon
        .commit(
            "advanced",
            vec![json!({"op": "supersede_decision", "replaced_object_id": "decision-object-1", "spec": decision_spec(2)})],
            vec![],
        )
        .await;
    assert_state(&advanced, "available", None);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_foreign_scope_holding_the_reserved_project_id_refuses_every_write() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let root = daemon.project.canonicalize().unwrap();
    let reserved = format!("project:{}", sha256_hex(root.to_string_lossy().as_bytes()));
    store
        .commit(intent("squat"), |envelope| {
            envelope.insert_scope(ScopeSpec {
                scope_id: reserved.clone(),
                object_id: reserved.clone(),
                domain_id: DOMAIN.to_string(),
                source_kind: "fixture".to_string(),
                source_id: "squat".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
                terms: vec![ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "exact".to_string(),
                    exact_value: Some(sha256_hex(b"another-project")),
                    ..ScopeTermSpec::default()
                }],
            })?;
            Ok(String::new())
        })
        .unwrap();
    let tip = daemon.tip();
    let refused = daemon
        .commit("write", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&refused, "invalid", Some("scope_reserved"));
    assert_eq!(daemon.tip(), tip);
    assert!(!is_live(&store, "decision-object-1"));
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_request_over_the_dependency_cap_is_refused_before_the_writer() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let dependency =
        json!({"dependency_object_id": "decision-object-1", "dependency_kind": "relates_to"});
    let mut observation = observation_depending(1, "decision-object-1", "relates_to");
    observation["spec"]["dependencies"] = json!(vec![
        dependency;
        daemon::kernel_routes::commit::MAX_DEPENDENCIES
            + 1
    ]);
    let tip = daemon.tip();
    assert!(matches!(
        daemon
            .handler
            .dispatch_value_for_test(
                daemon.route,
                commit_request(&daemon.project, SESSION, "too-many", vec![observation], vec![]),
            )
            .await,
        PreparedOutcome::Error { code, .. } if code == "invalid_params"
    ));
    assert_eq!(daemon.tip(), tip);
    daemon.handler.shutdown().await.unwrap();
}

// ---------------------------------------------------------------------------
// `kernel.artifact.ingest.begin | page | finish`
// ---------------------------------------------------------------------------

const MIB: usize = 1024 * 1024;

/// UTF-8 payload of `total` bytes made of neutral lines, with `line` inserted
/// at the first line boundary at or before `target_offset`.
fn large_text_payload(total: usize, target_offset: usize, line: &str) -> Vec<u8> {
    const FILLER: &str = "plain filler line without any credential words 0123\n";
    let mut text = String::with_capacity(total + FILLER.len() + line.len());
    while text.len() + FILLER.len() <= target_offset {
        text.push_str(FILLER);
    }
    text.push_str(line);
    text.push('\n');
    while text.len() < total {
        text.push_str(FILLER);
    }
    text.truncate(total);
    text.into_bytes()
}

fn contains_secret(bytes: &[u8]) -> bool {
    bytes
        .windows(SECRET.len())
        .any(|window| window == SECRET.as_bytes())
}

/// Every byte of every regular file under `path`.
fn tree_bytes(path: &Path) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut pending = vec![path.to_path_buf()];
    while let Some(path) = pending.pop() {
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            continue;
        };
        if metadata.is_dir() {
            pending.extend(
                fs::read_dir(path)
                    .unwrap()
                    .map(|entry| entry.unwrap().path()),
            );
        } else if metadata.is_file() {
            bytes.extend(fs::read(path).unwrap());
        }
    }
    bytes
}

fn live_reservations(daemon: &Daemon) -> i64 {
    core_connection(daemon)
        .query_row(
            "SELECT COUNT(*) FROM artifact_ingestion_reservations WHERE state='Live'",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

impl Daemon {
    async fn ingest_begin(
        &self,
        route: RouteHandle,
        upload_id: &str,
        payload: &[u8],
        pages: u32,
    ) -> Value {
        self.call(
            route,
            ingest_begin_request(&self.project, SESSION, upload_id, payload, pages),
        )
        .await
    }

    async fn ingest_page(
        &self,
        route: RouteHandle,
        upload_id: &str,
        index: u32,
        bytes: &[u8],
    ) -> Value {
        self.call(
            route,
            ingest_page_request(&self.project, SESSION, upload_id, index, bytes),
        )
        .await
    }

    async fn ingest_finish(&self, route: RouteHandle, upload_id: &str) -> Value {
        self.call(
            route,
            ingest_finish_request(&self.project, SESSION, upload_id),
        )
        .await
    }

    /// Begins the upload, sends every page in order, and finishes it.
    async fn ingest_paged(
        &self,
        route: RouteHandle,
        upload_id: &str,
        payload: &[u8],
        page_size: usize,
    ) -> Value {
        let pages: Vec<&[u8]> = payload.chunks(page_size).collect();
        let begun = self
            .ingest_begin(route, upload_id, payload, pages.len() as u32)
            .await;
        assert_state(&begun, "available", None);
        for (index, page) in pages.iter().enumerate() {
            let staged = self.ingest_page(route, upload_id, index as u32, page).await;
            assert_state(&staged, "available", None);
            assert_eq!(staged["received_pages"], index + 1);
        }
        self.ingest_finish(route, upload_id).await
    }

    /// Binds a second route on the same session and project as the first.
    async fn bind_sibling(&self, channel: u16) -> RouteHandle {
        self.bind_as(channel, "test").await
    }

    fn read_artifact(&self, response: &Value) -> Vec<u8> {
        let handle = kernel::ArtifactHandle {
            digest: response["handle"]["digest"].as_str().unwrap().to_string(),
            evidence_id: response["handle"]["evidence_id"]
                .as_str()
                .unwrap()
                .to_string(),
        };
        self.store().read_artifact(&handle).unwrap()
    }
}

#[tokio::test]
async fn ingest_route_accepts_a_payload_at_the_artifact_cap() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_eq!(kernel::MAX_PAYLOAD_BYTES, 64 * MIB);

    let payload = large_text_payload(kernel::MAX_PAYLOAD_BYTES, 0, "first");
    let finished = daemon
        .ingest_paged(daemon.route, "at-cap", &payload, 8 * MIB)
        .await;
    assert_state(&finished, "available", None);
    assert_eq!(finished["handle"]["digest"], sha256_hex(&payload));
    assert_eq!(daemon.read_artifact(&finished), payload);
    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 0));

    // One byte over the cap is staged whole and refused by the kernel at finish.
    let payload = large_text_payload(kernel::MAX_PAYLOAD_BYTES + 1, 0, "first");
    let finished = daemon
        .ingest_paged(daemon.route, "over-cap", &payload, 8 * MIB)
        .await;
    assert_state(&finished, "invalid", Some("payload_too_large"));
    assert_eq!(live_reservations(&daemon), 0);
    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 0));
    assert!(
        !fs::read_dir(kernel_root(&daemon.descriptor).join("artifacts/tmp"))
            .map(|entries| entries.count() > 0)
            .unwrap_or(false)
    );
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn an_ingestion_key_reused_with_another_payload_is_a_permanent_refusal() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let finished = daemon
        .ingest_paged(daemon.route, "reused", b"first payload", 8)
        .await;
    assert_state(&finished, "available", None);
    // The same intent key now carries a different request digest.
    let reused = daemon
        .ingest_paged(daemon.route, "reused", b"second payload", 8)
        .await;
    assert_state(&reused, "invalid", Some("operation_key_reused"));
    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 0));

    // A fresh key whose request names an evidence id the registry already
    // holds is a storage constraint, refused for good rather than as a
    // store outage.
    let mut taken = ingest_begin_request(&daemon.project, SESSION, "taken", b"third payload", 1);
    taken["request"]["evidence_id"] = json!("evidence-reused");
    assert_state(&daemon.call(daemon.route, taken).await, "available", None);
    assert_state(
        &daemon
            .ingest_page(daemon.route, "taken", 0, b"third payload")
            .await,
        "available",
        None,
    );
    let finished = daemon.ingest_finish(daemon.route, "taken").await;
    assert_state(&finished, "invalid", Some("already_exists"));
    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 0));
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn ingest_route_redacts_a_secret_before_every_durable_surface() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let secret_line = format!("key {SECRET} tail");
    let payload = large_text_payload(12 * 1024, 5 * 1024, &secret_line);
    assert!(contains_secret(&payload));

    let finished = daemon
        .ingest_paged(daemon.route, "secret", &payload, 4 * 1024)
        .await;
    assert_state(&finished, "available", None);

    let stored = daemon.read_artifact(&finished);
    assert!(!contains_secret(&stored));
    assert!(
        stored
            .windows(b"<ANTHROPIC_API_KEY_REDACTED>".len())
            .any(|window| window == b"<ANTHROPIC_API_KEY_REDACTED>")
    );
    // The response digest names the redacted bytes, not the submitted ones.
    assert_eq!(finished["handle"]["digest"], sha256_hex(&stored));
    assert_ne!(finished["handle"]["digest"], sha256_hex(&payload));

    let evidence_id = finished["handle"]["evidence_id"].as_str().unwrap();
    let (detector, secret_type, meta_detector): (String, String, String) = core_connection(&daemon)
        .query_row(
            "SELECT r.detector_id, r.secret_type, m.detector_id
             FROM durable_text_redactions r JOIN evidence_meta m ON m.evidence_id = r.owner_id
             WHERE r.owner_kind='evidence' AND r.owner_id=?1",
            [evidence_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!(detector, "eidnara-secret-scanner");
    assert_eq!(secret_type, "anthropic_api_key");
    assert_eq!(meta_detector, "eidnara-secret-scanner");
    assert!(!contains_secret(&tree_bytes(&kernel_root(
        &daemon.descriptor
    ))));
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_bad_page_leaves_the_upload_resumable_and_pages_assemble_by_index() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let payload: Vec<u8> = (0..3000u32).map(|i| b'a' + (i % 26) as u8).collect();
    let pages: Vec<&[u8]> = payload.chunks(1000).collect();
    let project = daemon.project.clone();

    let begun = daemon
        .ingest_begin(daemon.route, "resume", &payload, 3)
        .await;
    assert_state(&begun, "available", None);
    assert_eq!(begun["upload_id"], "resume");
    assert!(begun["page_bytes_max"].as_u64().unwrap() >= 16 * MIB as u64);

    // Declared digest does not match the bytes.
    let mut wrong = ingest_page_request(&project, SESSION, "resume", 1, pages[1]);
    wrong["page_digest"] = json!(sha256_hex(b"other"));
    assert_state(
        &daemon.call(daemon.route, wrong).await,
        "invalid",
        Some("page_digest"),
    );
    // Out of order: the last page first.
    let staged = daemon
        .ingest_page(daemon.route, "resume", 2, pages[2])
        .await;
    assert_eq!(staged["received_pages"], 1);
    assert_eq!(staged["received_bytes"], 1000);
    // Finish before every page arrived leaves the upload staged.
    assert_state(
        &daemon.ingest_finish(daemon.route, "resume").await,
        "invalid",
        Some("page_index"),
    );
    daemon
        .ingest_page(daemon.route, "resume", 0, pages[0])
        .await;
    // A duplicate of the same bytes is acknowledged; different bytes are refused.
    let repeat = daemon
        .ingest_page(daemon.route, "resume", 0, pages[0])
        .await;
    assert_state(&repeat, "available", None);
    assert_eq!(repeat["received_bytes"], 2000);
    assert_state(
        &daemon
            .ingest_page(daemon.route, "resume", 0, pages[2])
            .await,
        "invalid",
        Some("page_digest"),
    );
    assert_state(
        &daemon
            .ingest_page(daemon.route, "resume", 3, pages[1])
            .await,
        "invalid",
        Some("page_index"),
    );
    assert_state(
        &daemon.ingest_page(daemon.route, "other", 1, pages[1]).await,
        "invalid",
        Some("upload_not_found"),
    );
    let staged = daemon
        .ingest_page(daemon.route, "resume", 1, pages[1])
        .await;
    assert_eq!(staged["received_pages"], 3);

    let finished = daemon.ingest_finish(daemon.route, "resume").await;
    assert_state(&finished, "available", None);
    assert_eq!(daemon.read_artifact(&finished), payload);
    assert_state(
        &daemon.ingest_finish(daemon.route, "resume").await,
        "invalid",
        Some("upload_not_found"),
    );

    // A whole-payload digest that does not match the assembled bytes lands nothing.
    let mut lying = ingest_begin_request(&project, SESSION, "lying", &payload, 1);
    lying["payload_digest"] = json!(sha256_hex(b"not the payload"));
    assert_state(&daemon.call(daemon.route, lying).await, "available", None);
    daemon.ingest_page(daemon.route, "lying", 0, &payload).await;
    assert_state(
        &daemon.ingest_finish(daemon.route, "lying").await,
        "invalid",
        Some("payload_digest"),
    );
    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 0));
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn route_teardown_releases_the_staged_upload_while_the_session_stays_bound() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let sibling = daemon.bind_sibling(8).await;
    let payload = vec![b'x'; 5000];

    assert_state(
        &daemon.ingest_begin(daemon.route, "torn", &payload, 5).await,
        "available",
        None,
    );
    daemon
        .ingest_page(daemon.route, "torn", 0, &payload[..1000])
        .await;
    assert_eq!(daemon.handler.staging_budget_for_test(), (5000, 1));

    CompositeComponent::route_gone(&daemon.handler, daemon.route).await;
    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 0));

    // The sibling route on the same session is untouched and can still upload.
    let finished = daemon
        .ingest_paged(sibling, "sibling", &payload, 1000)
        .await;
    assert_state(&finished, "available", None);

    // A rebound route starts from zero pages: the torn upload's id is unknown.
    let rebound = RouteHandle {
        channel: daemon.route.channel,
        epoch: 2,
    };
    assert!(matches!(
        daemon
            .handler
            .bind(rebound, route_identity(&daemon.project, "test", SESSION))
            .await,
        BindOutcome::Accept
    ));
    assert_state(
        &daemon
            .ingest_page(rebound, "torn", 1, &payload[1000..2000])
            .await,
        "invalid",
        Some("upload_not_found"),
    );
    let begun = daemon.ingest_begin(rebound, "torn", &payload, 5).await;
    assert_state(&begun, "available", None);
    let staged = daemon
        .ingest_page(rebound, "torn", 0, &payload[..1000])
        .await;
    assert_eq!(staged["received_pages"], 1);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_second_begin_replaces_or_resumes_and_only_the_pending_cap_is_queue_full() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let payload = vec![b'y'; 100];
    let replacement = vec![b'z'; 200];

    assert_state(
        &daemon
            .ingest_begin(daemon.route, "first", &payload, 1)
            .await,
        "available",
        None,
    );
    assert_eq!(daemon.handler.staging_budget_for_test(), (100, 1));

    let replaced = daemon
        .ingest_begin(daemon.route, "second", &replacement, 1)
        .await;
    assert_state(&replaced, "available", None);
    assert_eq!(replaced["upload_id"], "second");
    assert_eq!(daemon.handler.staging_budget_for_test(), (200, 1));
    assert_state(
        &daemon.ingest_page(daemon.route, "first", 0, &payload).await,
        "invalid",
        Some("upload_not_found"),
    );

    daemon
        .ingest_page(daemon.route, "second", 0, &replacement)
        .await;
    let resumed = daemon
        .ingest_begin(daemon.route, "second", &replacement, 1)
        .await;
    assert_state(&resumed, "available", None);
    assert_eq!(resumed["upload_id"], "second");
    assert_eq!(resumed["received_pages"], 1);
    assert_eq!(resumed["received_bytes"], 200);
    assert!(resumed["page_bytes_max"].as_u64().unwrap() >= 16 * MIB as u64);
    assert_eq!(daemon.handler.staging_budget_for_test(), (200, 1));

    // The same id with another declaration is a new upload, not a resume:
    // the retained page would otherwise be ingested under the new request.
    let mut redeclared = ingest_begin_request(&daemon.project, SESSION, "second", &replacement, 1);
    redeclared["request"]["asserted_sensitivity"] = json!("sensitive");
    let redeclared = daemon.call(daemon.route, redeclared).await;
    assert_state(&redeclared, "available", None);
    assert_eq!(redeclared["upload_id"], "second");
    assert!(redeclared.get("received_pages").is_none(), "{redeclared}");
    assert_eq!(daemon.handler.staging_budget_for_test(), (200, 1));
    assert_state(
        &daemon.ingest_finish(daemon.route, "second").await,
        "invalid",
        Some("page_index"),
    );
    // Re-beginning `second` starts a fresh upload, so resend page 0 before finishing.
    assert_state(
        &daemon
            .ingest_begin(daemon.route, "second", &replacement, 1)
            .await,
        "available",
        None,
    );
    daemon
        .ingest_page(daemon.route, "second", 0, &replacement)
        .await;
    assert_eq!(daemon.handler.staging_budget_for_test(), (200, 1));

    // Three more routes fill the handler-wide pending cap of four.
    let mut routes = Vec::new();
    for channel in 20..23u16 {
        let route = daemon.bind_sibling(channel).await;
        assert_state(
            &daemon.ingest_begin(route, "fill", &payload, 1).await,
            "available",
            None,
        );
        routes.push(route);
    }
    assert_eq!(daemon.handler.staging_budget_for_test(), (500, 4));
    let overflow = daemon.bind_sibling(30).await;
    assert_state(
        &daemon.ingest_begin(overflow, "overflow", &payload, 1).await,
        "unavailable",
        Some("queue_full"),
    );

    // Finishing one upload frees a slot for the waiting route.
    assert_state(
        &daemon.ingest_finish(daemon.route, "second").await,
        "available",
        None,
    );
    assert_eq!(daemon.handler.staging_budget_for_test(), (300, 3));
    assert_state(
        &daemon.ingest_begin(overflow, "overflow", &payload, 1).await,
        "available",
        None,
    );

    // A total above the allowance is refused before it reserves anything.
    let huge = json!({
        "method": "kernel.artifact.ingest.begin",
        "session_id": SESSION,
        "project_root": daemon.project.to_str().unwrap(),
        "upload_id": "huge",
        "total_bytes": 66 * MIB,
        "page_count": 8,
        "payload_digest": sha256_hex(b""),
        "intent": wire_intent("huge", "huge"),
        "request": ingest_begin_request(&daemon.project, SESSION, "huge", b"", 1)["request"].clone(),
    });
    let fresh = daemon.bind_sibling(31).await;
    assert_state(
        &daemon.call(fresh, huge).await,
        "invalid",
        Some("payload_too_large"),
    );
    assert_eq!(daemon.handler.staging_budget_for_test(), (400, 4));
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn begin_refuses_layouts_and_digests_the_kernel_could_never_accept() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let project = daemon.project.clone();

    let mut one_page = ingest_begin_request(&project, SESSION, "one-page", b"", 1);
    one_page["total_bytes"] = json!(kernel::MAX_PAYLOAD_BYTES);
    assert!(matches!(
        daemon.handler.dispatch_value_for_test(daemon.route, one_page).await,
        PreparedOutcome::Error { code, .. } if code == "invalid_params"
    ));

    let sliced = vec![b's'; daemon::kernel_routes::ingest::PAGE_COUNT_MAX as usize + 1];
    let too_many_pages =
        ingest_begin_request(&project, SESSION, "sliced", &sliced, sliced.len() as u32);
    assert!(matches!(
        daemon.handler.dispatch_value_for_test(daemon.route, too_many_pages).await,
        PreparedOutcome::Error { code, .. } if code == "invalid_params"
    ));

    // `kernel.*` bodies are strict: a field named `v` is an unknown field like any other. The
    // body is otherwise a layout the kernel accepts, so only `v` can refuse it.
    let mut carried_v = ingest_begin_request(&project, SESSION, "carried-v", b"x", 1);
    carried_v["v"] = json!(1);
    assert!(matches!(
        daemon.handler.dispatch_value_for_test(daemon.route, carried_v).await,
        PreparedOutcome::Error { code, message }
            if code == "invalid_params" && message.contains("unknown field `v`")
    ));

    let payload = vec![b'q'; 64];
    let mut upper = ingest_begin_request(&project, SESSION, "upper", &payload, 1);
    upper["payload_digest"] = json!(sha256_hex(&payload).to_uppercase());
    assert!(matches!(
        daemon.handler.dispatch_value_for_test(daemon.route, upper).await,
        PreparedOutcome::Error { code, .. } if code == "invalid_params"
    ));

    let mut upper_intent = ingest_begin_request(&project, SESSION, "upper-intent", &payload, 1);
    upper_intent["intent"]["request_digest"] = json!(sha256_hex(&payload).to_uppercase());
    assert!(matches!(
        daemon
            .handler
            .dispatch_value_for_test(daemon.route, upper_intent)
            .await,
        PreparedOutcome::Error { code, .. } if code == "invalid_params"
    ));

    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 0));

    let finished = daemon
        .ingest_paged(daemon.route, "lower", &payload, 64)
        .await;
    assert_state(&finished, "available", None);
    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 0));

    // An empty artifact is zero bytes in zero pages and finishes at once.
    assert_state(
        &daemon.ingest_begin(daemon.route, "empty", b"", 0).await,
        "available",
        None,
    );
    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 1));
    let empty = daemon.ingest_finish(daemon.route, "empty").await;
    assert_state(&empty, "available", None);
    assert_eq!(empty["handle"]["digest"], sha256_hex(b""));
    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 0));
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_receipt_is_keyed_by_route_family_and_a_blank_key_is_refused() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let payload = vec![b'r'; 64];

    // One caller-supplied key, one project, two route families: ingestion
    // first, then a commit under the same key. Sharing a receipt would hand
    // the commit the evidence id as its result and write none of its rows.
    let ingested = daemon
        .ingest_paged(daemon.route, "shared-key", &payload, 64)
        .await;
    assert_state(&ingested, "available", None);
    let tip = daemon.tip();
    let committed = daemon
        .commit("shared-key", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&committed, "available", None);
    assert_eq!(committed["receipt"]["replayed"], false);
    assert_eq!(daemon.tip(), tip + 1);
    assert_eq!(
        committed["tokens"],
        json!([{"object_id": "decision-object-1", "known_as_of": tip + 1}])
    );
    let read = daemon.read("explicit_search", None).await;
    assert_eq!(object_ids(&read), ["decision-object-1"]);

    // A blank key would be hidden from the kernel's own check by the prefix.
    for blank in ["", "   "] {
        let mut commit = commit_request(
            &daemon.project,
            SESSION,
            blank,
            vec![insert_decision(2)],
            vec![],
        );
        commit["intent"] = wire_intent(blank, "blank");
        assert!(matches!(
            daemon.handler.dispatch_value_for_test(daemon.route, commit).await,
            PreparedOutcome::Error { code, .. } if code == "invalid_params"
        ));
        let mut begin = ingest_begin_request(&daemon.project, SESSION, "blank", &payload, 1);
        begin["intent"]["operation_key"] = json!(blank);
        assert!(matches!(
            daemon.handler.dispatch_value_for_test(daemon.route, begin).await,
            PreparedOutcome::Error { code, .. } if code == "invalid_params"
        ));
    }
    assert_eq!(daemon.tip(), tip + 1);
    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 0));
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_page_for_an_unknown_upload_or_an_oversized_frame_is_refused_before_decoding() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let payload = vec![b'p'; 300];

    let mut orphan = ingest_page_request(&daemon.project, SESSION, "nobody", 0, &payload[..100]);
    orphan["bytes_base64"] = json!("not base64 at all!");
    assert_state(
        &daemon.call(daemon.route, orphan).await,
        "invalid",
        Some("upload_not_found"),
    );

    assert_state(
        &daemon
            .ingest_begin(daemon.route, "framed", &payload, 3)
            .await,
        "available",
        None,
    );
    assert_state(
        &daemon
            .ingest_page(daemon.route, "framed", 3, &payload[..100])
            .await,
        "invalid",
        Some("page_index"),
    );
    let mut too_long = ingest_page_request(&daemon.project, SESSION, "framed", 0, &payload[..100]);
    too_long["bytes_base64"] =
        json!("A".repeat(daemon::kernel_routes::ingest::PAGE_BASE64_BYTES_MAX + 4));
    assert_state(
        &daemon.call(daemon.route, too_long).await,
        "invalid",
        Some("page_too_large"),
    );
    assert_eq!(daemon.handler.staging_budget_for_test(), (300, 1));

    let finished = daemon
        .ingest_paged(daemon.route, "framed", &payload, 100)
        .await;
    assert_state(&finished, "available", None);
    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 0));
    daemon.handler.shutdown().await.unwrap();
}

/// The page decoder accepts only canonical, padded, standard-alphabet base64.
#[tokio::test]
async fn a_begun_upload_refuses_a_page_that_is_not_canonical_standard_base64() {
    use base64::Engine as _;
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    // 0xFB 0xFF 0xBF encodes as "+/+/", the standard-only '+' and '/'.
    let payload: Vec<u8> = [0xfb, 0xff, 0xbf]
        .iter()
        .copied()
        .cycle()
        .take(300)
        .collect();
    let encoded = base64::engine::general_purpose::STANDARD.encode(&payload[..100]);
    assert!(encoded.contains('+') && encoded.contains('/'));

    assert_state(
        &daemon
            .ingest_begin(daemon.route, "framed", &payload, 3)
            .await,
        "available",
        None,
    );

    let malformed = [
        format!("!{}", &encoded[1..]),
        encoded.replace('+', "-").replace('/', "_"),
        "QUJDRA".to_string(),
        "QUJDRA===".to_string(),
        "QUJDR===".to_string(),
        "QUJDRA=A".to_string(),
        // 'B' leaves four low bits set that no output byte accounts for.
        "QUJDRB==".to_string(),
        "QUJD\nRA==".to_string(),
        "QUJDRA==\n".to_string(),
        "QUJDRA==QUJDRA==".to_string(),
    ];
    for text in &malformed {
        // The handler must reject every input that `STANDARD.decode` rejects.
        assert!(
            base64::engine::general_purpose::STANDARD
                .decode(text)
                .is_err(),
            "{text:?} is accepted by the reference decoder"
        );
        let mut page = ingest_page_request(&daemon.project, SESSION, "framed", 0, &payload[..100]);
        page["bytes_base64"] = json!(text);
        match daemon
            .handler
            .dispatch_value_for_test(daemon.route, page)
            .await
        {
            PreparedOutcome::Error { code, message } => {
                assert_eq!(code, "invalid_params", "{text:?}: {message}");
                assert!(
                    message.ends_with("bytes_base64 is not standard base64"),
                    "{text:?}: {message}"
                );
            }
            other => panic!("{text:?} was not refused: {other:?}"),
        }
    }
    // Each refusal released its decode reservation and left the upload live.
    assert_eq!(daemon.handler.staging_budget_for_test(), (300, 1));

    let finished = daemon
        .ingest_paged(daemon.route, "framed", &payload, 100)
        .await;
    assert_state(&finished, "available", None);
    assert_eq!(daemon.read_artifact(&finished), payload);
    assert_eq!(daemon.handler.staging_budget_for_test(), (0, 0));
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_stale_ready_sample_reads_as_unavailable_until_a_fresh_one_lands() {
    let daemon = Daemon::start().await;
    let stale_at = now_ms();
    daemon.handler.sample_kernel_health_for_test(stale_at).await;
    assert_eq!(
        daemon.handler.health().await.status,
        host_runtime::HealthStatus::Ok
    );
    // Staleness is measured on the monotonic clock from the publish, not from
    // `sampled_at_ms`, so the block is aged rather than backdated.
    daemon.handler.expire_kernel_health_for_test();
    let health = daemon.handler.health().await;
    assert_eq!(
        health.status,
        host_runtime::HealthStatus::Degraded,
        "{health:?}"
    );
    assert!(
        health
            .detail
            .as_deref()
            .is_some_and(|detail| detail.ends_with("kernel health sample is stale"))
    );
    let kernel = kernel_block(&health);
    assert_eq!(kernel["kernel_state"], "unavailable");
    assert_eq!(kernel["unavailable_reason"], "store_unavailable");
    // The stale sample time stays visible so the age can be read off the block.
    assert_eq!(kernel["sampled_at_ms"], stale_at);
    assert!(kernel.get("retained_outbox_rows").is_none());
    // The projection is read-side only: the store is still reachable and a fresh
    // sample restores the ready block.
    assert_eq!(daemon.handler.kernel_state(), KernelState::Ready);
    let fresh_at = now_ms();
    daemon.handler.sample_kernel_health_for_test(fresh_at).await;
    let health = daemon.handler.health().await;
    assert_eq!(health.status, host_runtime::HealthStatus::Ok, "{health:?}");
    let kernel = kernel_block(&health);
    assert_eq!(kernel["kernel_state"], "ready");
    assert_eq!(kernel["sampled_at_ms"], fresh_at);
    daemon.handler.shutdown().await.unwrap();
}

// --- kernel.commit disposition operations ---

/// The git object id the tests' repository references name.
const EVIDENCE_OID: &str = "0123456789abcdef0123456789abcdef01234567";

/// A disposition operation; `mark_disputed` and `contradict` cite a
/// repository file, the evidence a dispute must carry.
fn disposition(object_id: &str, event: &str) -> Value {
    let mut operation = json!({"op": "disposition", "object_id": object_id, "event": event});
    if matches!(event, "mark_disputed" | "contradict") {
        operation["evidence_ref"] = json!({"path": "src/lib.rs", "git_object_id": EVIDENCE_OID});
    }
    operation
}

fn disposition_with_approval(object_id: &str, event: &str, approval: &str) -> Value {
    let mut operation = disposition(object_id, event);
    operation["approval_object_id"] = json!(approval);
    operation
}

fn admission_row_count(daemon: &Daemon) -> i64 {
    core_connection(daemon)
        .query_row("SELECT COUNT(*) FROM admission_decisions", [], |row| {
            row.get(0)
        })
        .unwrap()
}

fn commit_log_count(daemon: &Daemon) -> i64 {
    core_connection(daemon)
        .query_row("SELECT COUNT(*) FROM commit_log", [], |row| row.get(0))
        .unwrap()
}

/// The disposition the store holds for `object_id`, read from its latest
/// admission row rather than from any route reply.
fn stored_disposition(daemon: &Daemon, object_id: &str) -> String {
    core_connection(daemon)
        .query_row(
            "SELECT disposition FROM admission_decisions WHERE subject_object_id=?1
             ORDER BY commit_seq DESC, admission_decision_id DESC LIMIT 1",
            [object_id],
            |row| row.get(0),
        )
        .unwrap()
}

/// An approval object the kernel honors: a live `adr_accepted` decision whose
/// own admission was recorded by an explicit user, which the store API alone
/// can create. `scope_id` places it in a project.
fn seed_approval(daemon: &Daemon, object_id: &str, scope_id: Option<&str>) {
    daemon
        .store()
        .commit(intent(&format!("approve-{object_id}")), |envelope| {
            envelope.insert_decision(DecisionSpec {
                decision_id: format!("{object_id}-decision"),
                object_id: object_id.to_string(),
                domain_id: DOMAIN.to_string(),
                proposition_id: None,
                scope_id: scope_id.map(str::to_string),
                anchor_id: None,
                evidence_id: None,
                decision_kind: "adr_accepted".to_string(),
                payload: DecisionPayload {
                    summary: "Approved by the user.".to_string(),
                    rationale: String::new(),
                },
                source_kind: "user".to_string(),
                source_id: format!("{object_id}-lineage"),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
            })?;
            envelope.record_admission(admission(
                object_id,
                EventKind::AcceptedAdr,
                None,
                (SourceClass::ExplicitUser, TaintClass::UserExplicit),
            ))?;
            Ok(String::new())
        })
        .unwrap();
}

/// Each event kind yields the kernel's fixed disposition; the reply carries the
/// outcome and both dispositions, and the object becomes a token of the commit.
#[tokio::test]
async fn disposition_events_apply_the_fixed_table_and_report_outcome_and_disposition() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let cases = [
        ("mark_stale", "deny", "stale"),
        ("mark_disputed", "deny", "disputed"),
        ("explicit_reject", "reject", "rejected"),
        ("contradict", "deny", "contradicted"),
        ("quarantine", "quarantine", "quarantined"),
    ];
    for (index, (event, outcome, resulting)) in (1..).zip(cases) {
        let object_id = format!("decision-object-{index}");
        assert_state(
            &daemon
                .commit(
                    &format!("create-{index}"),
                    vec![insert_decision(index)],
                    vec![],
                )
                .await,
            "available",
            None,
        );
        let applied = daemon
            .commit(
                &format!("dispose-{index}"),
                vec![disposition(&object_id, event)],
                vec![],
            )
            .await;
        assert_state(&applied, "available", None);
        let commit_seq = applied["receipt"]["commit_seq"].as_i64().unwrap();
        assert_eq!(
            applied["dispositions"],
            json!([{
                "object_id": object_id,
                "event": event,
                "outcome": outcome,
                "previous_disposition": "active",
                "disposition": resulting,
                "denied": false,
            }]),
            "{applied}"
        );
        assert_eq!(stored_disposition(&daemon, &object_id), resulting);
        assert_eq!(
            applied["tokens"],
            json!([{"object_id": object_id, "known_as_of": commit_seq}])
        );
        if event == "quarantine" {
            assert_matches_route_fixture(&applied, "commit-available-disposition-quarantine.json");
        }
    }
    daemon.handler.shutdown().await.unwrap();
}

/// Tightening needs no approval; moving back toward a less restrictive
/// disposition is denied without one and leaves the disposition unchanged,
/// and a valid approval object lets it through.
#[tokio::test]
async fn a_relaxation_is_denied_without_a_valid_approval_and_permitted_with_one() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let scope_id = daemon.project_scope_id().await;
    let quarantined = daemon
        .commit(
            "quarantine",
            vec![disposition("decision-object-1", "quarantine")],
            vec![],
        )
        .await;
    assert_state(&quarantined, "available", None);
    let rows_after_quarantine = admission_row_count(&daemon);

    let denied = daemon
        .commit(
            "relax-unapproved",
            vec![disposition("decision-object-1", "mark_stale")],
            vec![],
        )
        .await;
    assert_state(&denied, "available", None);
    assert_eq!(
        denied["dispositions"],
        json!([{
            "object_id": "decision-object-1",
            "event": "mark_stale",
            "outcome": "deny",
            "previous_disposition": "quarantined",
            "disposition": "quarantined",
            "denied": true,
        }]),
        "{denied}"
    );
    assert_matches_route_fixture(&denied, "commit-available-disposition-denied.json");
    // The denial is itself a recorded decision, so the ledger grows by one row
    // while the stored disposition stays put.
    assert_eq!(admission_row_count(&daemon), rows_after_quarantine + 1);
    assert_eq!(
        stored_disposition(&daemon, "decision-object-1"),
        "quarantined"
    );

    let unknown_approval = daemon
        .commit(
            "relax-unknown-approval",
            vec![disposition_with_approval(
                "decision-object-1",
                "mark_stale",
                "no-such-approval",
            )],
            vec![],
        )
        .await;
    assert_state(&unknown_approval, "invalid", Some("not_found"));
    assert_eq!(
        stored_disposition(&daemon, "decision-object-1"),
        "quarantined"
    );

    seed_approval(&daemon, "approval-1", Some(&scope_id));
    let relaxed = daemon
        .commit(
            "relax-approved",
            vec![disposition_with_approval(
                "decision-object-1",
                "mark_stale",
                "approval-1",
            )],
            vec![],
        )
        .await;
    assert_state(&relaxed, "available", None);
    assert_eq!(
        relaxed["dispositions"],
        json!([{
            "object_id": "decision-object-1",
            "event": "mark_stale",
            "outcome": "deny",
            "previous_disposition": "quarantined",
            "disposition": "stale",
            "denied": false,
        }]),
        "{relaxed}"
    );
    assert_eq!(stored_disposition(&daemon, "decision-object-1"), "stale");

    // Re-marking a stale decision stale asks for the disposition it already
    // holds, so it is admitted, not denied.
    let repeated = daemon
        .commit(
            "mark-stale-again",
            vec![disposition("decision-object-1", "mark_stale")],
            vec![],
        )
        .await;
    assert_state(&repeated, "available", None);
    assert_eq!(repeated["dispositions"][0]["denied"], false, "{repeated}");
    assert_eq!(repeated["dispositions"][0]["disposition"], "stale");
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn disposition_approval_chains_of_every_kind_are_project_scoped() {
    for chain in [
        ApprovalChain::Direct,
        ApprovalChain::OwnAdmission,
        ApprovalChain::Lineage,
    ] {
        assert_disposition_approval_scope(chain).await;
    }
}

#[tokio::test]
async fn approval_chain_reader_sees_envelope_writes_and_refuses_truncation() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let scope_id = daemon.project_scope_id().await;
    seed_approval(&daemon, "approval-root", Some(&scope_id));
    daemon
        .store()
        .commit(intent("approval-chain"), |envelope| {
            let mut parent = "approval-root".to_string();
            let mut expected = vec![parent.clone()];
            for index in 1..=65 {
                let object_id = format!("store-decision-object-{index}");
                let mut spec = store_decision(index, &scope_id, &object_id);
                spec.decision_kind = "adr_accepted".to_string();
                envelope.insert_decision(spec)?;
                let mut request = admission(
                    &object_id,
                    EventKind::Approve,
                    None,
                    (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                );
                request.event.approval_object_id = Some(parent);
                let decision = envelope.record_admission(request)?;
                assert_eq!(decision.effective_maturity, kernel::Maturity::Approved);
                parent = object_id;
                expected.push(parent.clone());
                if index == 64 {
                    let mut members = envelope.approval_chain_members(&parent)?;
                    members.sort();
                    expected.sort();
                    assert_eq!(members, expected);
                }
            }
            assert_eq!(
                envelope.approval_chain_members(&parent),
                Err(kernel::KernelError::AdmissionPolicy),
            );
            Ok(String::new())
        })
        .unwrap();
    daemon.handler.shutdown().await.unwrap();
}

enum ApprovalChain {
    Direct,
    OwnAdmission,
    Lineage,
}

async fn assert_disposition_approval_scope(chain: ApprovalChain) {
    let daemon = Daemon::start().await;
    let receipt_count = || -> i64 {
        core_connection(&daemon)
            .query_row("SELECT COUNT(*) FROM operation_receipts", [], |row| {
                row.get(0)
            })
            .unwrap()
    };
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let scope_id = daemon.project_scope_id().await;
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    assert_state(
        &daemon
            .call(
                route_b,
                commit_request(
                    &project_b,
                    "session-b",
                    "create",
                    vec![insert_decision(2)],
                    vec![],
                ),
            )
            .await,
        "available",
        None,
    );
    let read_b = daemon
        .call(
            route_b,
            read_request(&project_b, "session-b", "explicit_search", None),
        )
        .await;
    let foreign_scope = read_b["rows"][0]["scope_id"].as_str().unwrap();
    assert_ne!(foreign_scope, scope_id);
    let approvals = [
        ("approval-foreign", Some(foreign_scope)),
        ("approval-unscoped", None),
        ("approval-local", Some(scope_id.as_str())),
    ];
    for (approval, scope) in approvals {
        seed_approval(&daemon, approval, scope);
    }
    // A model learns no more of another project's approval than of an unknown id.
    let foreign = vec![disposition("approval-foreign", "quarantine")];
    daemon
        .assert_refused_without_writing("foreign-subject", foreign, "not_found")
        .await;

    for (index, (root_approval, scope)) in (1..).zip(approvals) {
        let approval = match chain {
            ApprovalChain::Direct => root_approval.to_string(),
            ApprovalChain::OwnAdmission | ApprovalChain::Lineage => {
                let approval = format!("approval-child-{index}");
                let lineage = format!("{approval}-lineage");
                let mut spec = store_decision(1_000 + index, &scope_id, &lineage);
                spec.object_id = approval.clone();
                spec.decision_kind = "adr_accepted".to_string();
                daemon
                    .store()
                    .commit(intent(&format!("approve-{approval}")), |envelope| {
                        envelope.insert_decision(spec)?;
                        let mut request = admission(
                            &approval,
                            EventKind::AcceptedAdr,
                            None,
                            (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                        );
                        if matches!(chain, ApprovalChain::OwnAdmission) {
                            request.event.kind = EventKind::Approve;
                            request.event.approval_object_id = Some(root_approval.to_string());
                        }
                        let decision = envelope.record_admission(request)?;
                        assert_eq!(decision.effective_maturity, kernel::Maturity::Approved);
                        assert_eq!(
                            envelope.subject_admission(&approval)?.unwrap().1.as_deref(),
                            matches!(chain, ApprovalChain::OwnAdmission).then_some(root_approval)
                        );
                        Ok(String::new())
                    })
                    .unwrap();
                if matches!(chain, ApprovalChain::Lineage) {
                    let candidate_id = format!("lineage-{approval}");
                    let now = now_ms();
                    daemon
                        .store()
                        .stage_candidate(kernel::StagingCandidateSpec {
                            extraction_run_id: candidate_id.clone(),
                            candidate_id: candidate_id.clone(),
                            extractor: "fixture".to_string(),
                            source_kind: "repo".to_string(),
                            source_id: lineage,
                            source_revision: 1,
                            candidate_kind: "domain".to_string(),
                            payload: "Approved lineage".to_string(),
                            provenance: Some(kernel::RepositoryProvenance {
                                repository_id: "repo".to_string(),
                                revision: "abc123".to_string(),
                            }),
                            recorded_at: now,
                            lease_expires_at: now + 60_000,
                        })
                        .unwrap();
                    daemon
                        .store()
                        .commit(intent(&candidate_id), |envelope| {
                            let decision = envelope.record_admission(kernel::AdmissionRequest {
                                candidate_id: Some(candidate_id.clone()),
                                subject_object_id: None,
                                source_class: Some(SourceClass::ModelInference),
                                taint_class: Some(TaintClass::AssistantInference),
                                event: kernel::AdmissionEvent {
                                    kind: EventKind::Verify,
                                    trigger_object_id: None,
                                    approval_object_id: Some(root_approval.to_string()),
                                    evidence_id: None,
                                    reason: "Verify the approval's lineage".to_string(),
                                },
                            })?;
                            assert_eq!(decision.effective_maturity, kernel::Maturity::Verified);
                            assert_eq!(decision.sensitivity, Sensitivity::Normal);
                            Ok(String::new())
                        })
                        .unwrap();
                }
                approval
            }
        };
        let approval = approval.as_str();
        let classes = (SourceClass::ModelInference, TaintClass::AssistantInference);
        for (case_index, case) in
            (0..).zip(["explicit", "inherited", "cached", "override", "by_model"])
        {
            let unprotected = matches!(case, "explicit" | "by_model");
            let subject_index = index * 10 + case_index;
            let subject = format!("store-decision-object-{subject_index}");
            let key = format!("relax-{index}-{case}");
            daemon
                .store()
                .commit(intent(&format!("quarantine-{key}")), |envelope| {
                    envelope.insert_decision(store_decision(subject_index, &scope_id, &subject))?;
                    if !unprotected {
                        let mut request = admission(&subject, EventKind::Verify, None, classes);
                        request.event.approval_object_id = Some(approval.to_string());
                        let decision = envelope.record_admission(request)?;
                        assert_eq!(decision.effective_maturity.as_str(), "verified");
                    }
                    envelope.record_admission(admission(
                        &subject,
                        EventKind::Quarantine,
                        None,
                        classes,
                    ))?;
                    Ok(String::new())
                })
                .unwrap();
            let stored_approval: Option<String> = core_connection(&daemon)
                .query_row(
                    "SELECT approval_object_id FROM admission_decisions
                     WHERE subject_object_id=?1
                     ORDER BY commit_seq DESC, admission_decision_id DESC LIMIT 1",
                    [&subject],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(
                stored_approval.as_deref(),
                (!unprotected).then_some(approval)
            );
            assert_eq!(stored_disposition(&daemon, &subject), "quarantined");
            let admission_rows = admission_row_count(&daemon);
            let commit_rows = commit_log_count(&daemon);
            let receipts = receipt_count();
            let tip = daemon.tip();
            let outbox = newest_outbox_position(&daemon);
            let inserted_index = 100 + subject_index;
            let mut operations = vec![insert_decision(inserted_index)];
            if case == "cached" {
                operations.push(disposition_with_approval(
                    &subject,
                    "mark_disputed",
                    "approval-local",
                ));
            }
            operations.push(match case {
                _ if unprotected => disposition_with_approval(&subject, "mark_stale", approval),
                "override" => disposition_with_approval(&subject, "mark_stale", "approval-local"),
                _ => disposition(&subject, "mark_stale"),
            });
            if !unprotected {
                let key = format!("{key}-as-model");
                let dispositions = operations[1..].to_vec();
                daemon
                    .assert_refused_without_writing(&key, dispositions, "admission_policy")
                    .await;
                let behind_an_insert = daemon.commit(&key, operations.clone(), vec![]).await;
                assert_state(&behind_an_insert, "invalid", Some("admission_policy"));
            }
            let response = if case == "by_model" {
                daemon.commit(&key, operations, vec![]).await
            } else {
                daemon.commit_by_user(&key, operations, false).await
            };

            if scope == Some(scope_id.as_str()) || case == "override" {
                assert_state(&response, "available", None);
                assert_eq!(response["receipt"]["replayed"], false, "{key}: {response}");
                let mut expected = Vec::new();
                if case == "cached" {
                    expected.push(json!({
                        "object_id": subject,
                        "event": "mark_disputed",
                        "outcome": "deny",
                        "previous_disposition": "quarantined",
                        "disposition": "disputed",
                        "denied": false,
                    }));
                }
                expected.push(json!({
                    "object_id": subject,
                    "event": "mark_stale",
                    "outcome": "deny",
                    "previous_disposition": if case == "cached" { "disputed" } else { "quarantined" },
                    "disposition": "stale",
                    "denied": false,
                }));
                assert_eq!(response["dispositions"], json!(expected), "{key}");
                assert_eq!(stored_disposition(&daemon, &subject), "stale", "{key}");
                assert_eq!(commit_log_count(&daemon), commit_rows + 1, "{key}");
                assert_eq!(receipt_count(), receipts + 1, "{key}");
                assert_eq!(
                    admission_row_count(&daemon),
                    admission_rows + 1 + expected.len() as i64,
                    "{key}"
                );
            } else {
                assert_state(&response, "invalid", Some("not_found"));
                assert!(response["receipt"].is_null(), "{key}: {response}");
                assert_eq!(
                    stored_disposition(&daemon, &subject),
                    "quarantined",
                    "{key}"
                );
                assert_eq!(admission_row_count(&daemon), admission_rows, "{key}");
                assert_eq!(commit_log_count(&daemon), commit_rows, "{key}");
                assert_eq!(receipt_count(), receipts, "{key}");
                assert_eq!(daemon.tip(), tip, "{key}");
                assert_eq!(newest_outbox_position(&daemon), outbox, "{key}");
                let (_, states) = daemon
                    .store()
                    .object_states(&[format!("decision-object-{inserted_index}")])
                    .unwrap();
                assert!(
                    states[0].is_none(),
                    "{key}: insert escaped the rejected envelope"
                );
            }
        }
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A disposition targets a live decision with admission history; a retired
/// decision or a decision the store admitted nothing for is refused before
/// any event is recorded.
#[tokio::test]
async fn a_disposition_needs_a_live_admitted_decision() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit(
                "create",
                vec![insert_decision(1), insert_decision(2)],
                vec![],
            )
            .await,
        "available",
        None,
    );
    let scope_id = daemon.project_scope_id().await;
    assert_state(
        &daemon
            .commit(
                "retire-2",
                vec![json!({"op": "retire_decision", "object_id": "decision-object-2"})],
                vec![],
            )
            .await,
        "available",
        None,
    );
    daemon
        .store()
        .commit(intent("unadmitted"), |envelope| {
            envelope.insert_decision(store_decision(7, &scope_id, "unadmitted-lineage"))?;
            Ok(String::new())
        })
        .unwrap();
    seed_approval(&daemon, "approval-retired", Some(&scope_id));
    daemon
        .store()
        .commit(intent("retire-approval"), |envelope| {
            envelope.retire_decision("approval-retired")?;
            Ok(String::new())
        })
        .unwrap();
    let rows = admission_row_count(&daemon);

    for retired in ["decision-object-2", "approval-retired"] {
        let operations = vec![disposition(retired, "quarantine")];
        daemon
            .assert_refused_without_writing(retired, operations, "not_found")
            .await;
    }
    let unadmitted = daemon
        .commit(
            "dispose-unadmitted",
            vec![disposition("store-decision-object-7", "quarantine")],
            vec![],
        )
        .await;
    assert_state(&unadmitted, "invalid", Some("admission_policy"));
    assert_eq!(admission_row_count(&daemon), rows);
    daemon.handler.shutdown().await.unwrap();
}

/// An admission event does not move the object's mutation token: a token read
/// before a disposition still names the object the caller read, so a writer
/// holding it is not turned back by a disposition landing in between.
#[tokio::test]
async fn a_disposition_leaves_the_object_token_valid() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let created = daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&created, "available", None);
    let created_seq = created["receipt"]["commit_seq"].as_i64().unwrap();
    assert_state(
        &daemon
            .commit(
                "quarantine",
                vec![disposition("decision-object-1", "quarantine")],
                vec![],
            )
            .await,
        "available",
        None,
    );
    let retired = daemon
        .commit(
            "retire-with-old-token",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-1"})],
            vec![token("decision-object-1", created_seq)],
        )
        .await;
    assert_state(&retired, "available", None);
    daemon.handler.shutdown().await.unwrap();
}

/// The envelope's identity and token rules cover disposition operations: a
/// replay returns the recorded receipt and writes nothing, a reused key with
/// another digest is refused, and a conflicting token aborts the whole
/// envelope, including the operations beside the disposition.
#[tokio::test]
async fn disposition_operations_share_the_envelope_replay_and_token_rules() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let created = daemon
        .commit(
            "create",
            vec![insert_decision(1), insert_decision(2)],
            vec![],
        )
        .await;
    assert_state(&created, "available", None);
    let created_seq = created["receipt"]["commit_seq"].as_i64().unwrap();

    let first = daemon
        .commit(
            "dispose",
            vec![disposition("decision-object-1", "mark_disputed")],
            vec![],
        )
        .await;
    assert_state(&first, "available", None);
    assert_eq!(first["receipt"]["replayed"], false);
    let admission_rows = admission_row_count(&daemon);
    let commit_rows = commit_log_count(&daemon);

    let replayed = daemon
        .commit(
            "dispose",
            vec![disposition("decision-object-1", "mark_disputed")],
            vec![],
        )
        .await;
    assert_state(&replayed, "available", None);
    assert_eq!(replayed["receipt"]["replayed"], true);
    assert_eq!(
        replayed["receipt"]["commit_seq"],
        first["receipt"]["commit_seq"]
    );
    assert_eq!(replayed["dispositions"], first["dispositions"]);
    assert_eq!(replayed["tokens"], first["tokens"]);
    assert_eq!(admission_row_count(&daemon), admission_rows);
    assert_eq!(commit_log_count(&daemon), commit_rows);

    let mut reused = commit_request(
        &daemon.project,
        SESSION,
        "dispose",
        vec![disposition("decision-object-1", "quarantine")],
        vec![],
    );
    reused["intent"] = wire_intent("dispose", "other-bytes");
    let reused = daemon.call(daemon.route, reused).await;
    assert_state(&reused, "invalid", Some("operation_key_reused"));
    assert_eq!(admission_row_count(&daemon), admission_rows);
    assert_eq!(commit_log_count(&daemon), commit_rows);

    // Retiring the second decision retracts the object a token read at
    // `created_seq` still names, so the token conflicts and nothing in the
    // envelope lands: neither the insert nor the disposition beside it.
    assert_state(
        &daemon
            .commit(
                "retire-2",
                vec![json!({"op": "retire_decision", "object_id": "decision-object-2"})],
                vec![],
            )
            .await,
        "available",
        None,
    );
    let admission_rows = admission_row_count(&daemon);
    let commit_rows = commit_log_count(&daemon);
    let aborted = daemon
        .commit(
            "mixed",
            vec![
                insert_decision(3),
                disposition("decision-object-1", "quarantine"),
            ],
            vec![token("decision-object-2", created_seq)],
        )
        .await;
    assert_state(&aborted, "conflict", Some("retracted"));
    assert_eq!(admission_row_count(&daemon), admission_rows);
    assert_eq!(commit_log_count(&daemon), commit_rows);
    assert_eq!(
        object_ids(&daemon.read("explicit_search", None).await),
        ["decision-object-1"]
    );
    assert_eq!(
        stored_disposition(&daemon, "decision-object-1"),
        "disputed",
        "the aborted quarantine left the disposition where the replayed envelope put it"
    );

    // An unknown or out-of-scope target uses the existing not-found answer.
    let missing = daemon
        .commit(
            "dispose-missing",
            vec![disposition("decision-object-9", "quarantine")],
            vec![],
        )
        .await;
    assert_state(&missing, "invalid", Some("not_found"));
    assert_eq!(admission_row_count(&daemon), admission_rows);
    daemon.handler.shutdown().await.unwrap();
}

// --- kernel.commit disposition preview ---

fn receipt_count(daemon: &Daemon) -> i64 {
    core_connection(daemon)
        .query_row("SELECT COUNT(*) FROM operation_receipts", [], |row| {
            row.get(0)
        })
        .unwrap()
}

impl Daemon {
    async fn preview(&self, key: &str, operations: Vec<Value>) -> Value {
        let mut request = commit_request(&self.project, SESSION, key, operations, vec![]);
        request["preview"] = json!(true);
        self.call(self.route, request).await
    }
}

fn visibilities(auto_inject: &str, auto_search: &str, explicit_search: &str) -> Value {
    json!({
        "auto_inject": auto_inject,
        "auto_search": auto_search,
        "explicit_search": explicit_search,
    })
}

/// A preview judges the event the way the commit would and reports every
/// surface's verdict before and after, but leaves the log, the ledger, and the
/// receipts untouched, so the same key is still free for the real commit.
#[tokio::test]
async fn a_disposition_preview_reports_visibility_per_surface_and_writes_nothing() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    // A route-written decision is a candidate: labeled on `explicit_search`,
    // hidden on the automatic surfaces.
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let scope_id = daemon.project_scope_id().await;
    // A verified decision is visible on every surface.
    store
        .commit(intent("verified"), |envelope| {
            envelope.insert_observation(code_observation(1, "verified-lineage"))?;
            envelope.insert_decision(store_decision(1, &scope_id, "verified-lineage"))?;
            envelope.record_admission(admission(
                "store-decision-object-1",
                EventKind::CodeObserved,
                Some("observation-object-1"),
                (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
            ))?;
            Ok(String::new())
        })
        .unwrap();
    let tip = store.tip().unwrap();
    let commit_rows = commit_log_count(&daemon);
    let admission_rows = admission_row_count(&daemon);
    let receipts = receipt_count(&daemon);

    let previewed = daemon
        .preview(
            "preview",
            vec![
                disposition("decision-object-1", "mark_stale"),
                disposition("store-decision-object-1", "mark_stale"),
                disposition("store-decision-object-1", "quarantine"),
            ],
        )
        .await;
    assert_state(&previewed, "available", None);
    assert_eq!(previewed["known_as_of"], tip, "{previewed}");
    assert!(previewed.get("receipt").is_none(), "{previewed}");
    assert_eq!(
        previewed["previews"],
        json!([
            {
                "object_id": "decision-object-1",
                "event": "mark_stale",
                "outcome": "deny",
                "previous_disposition": "active",
                "disposition": "stale",
                "denied": false,
                "current": visibilities("hidden", "hidden", "labeled"),
                "projected": visibilities("hidden", "hidden", "labeled"),
                "visibility_changes": false,
            },
            {
                "object_id": "store-decision-object-1",
                "event": "mark_stale",
                "outcome": "deny",
                "previous_disposition": "active",
                "disposition": "stale",
                "denied": false,
                "current": visibilities("visible", "visible", "visible"),
                "projected": visibilities("hidden", "hidden", "labeled"),
                "visibility_changes": true,
            },
            // A second operation on the same target is judged after the first,
            // as the commit would judge it: its prior and its `current` are
            // the first operation's result.
            {
                "object_id": "store-decision-object-1",
                "event": "quarantine",
                "outcome": "quarantine",
                "previous_disposition": "stale",
                "disposition": "quarantined",
                "denied": false,
                "current": visibilities("hidden", "hidden", "labeled"),
                "projected": visibilities("hidden", "hidden", "hidden"),
                "visibility_changes": true,
            },
        ]),
        "{previewed}"
    );
    assert_matches_route_fixture(&previewed, "commit-available-disposition-preview.json");
    assert_eq!(store.tip().unwrap(), tip);
    assert_eq!(commit_log_count(&daemon), commit_rows);
    assert_eq!(admission_row_count(&daemon), admission_rows);
    assert_eq!(receipt_count(&daemon), receipts);
    assert_eq!(
        stored_disposition(&daemon, "store-decision-object-1"),
        "active"
    );
    assert_eq!(
        object_ids(&daemon.read("auto_inject", None).await),
        ["store-decision-object-1"]
    );

    // The previewed key was never recorded, so the real commit under it is a
    // fresh write rather than a replay, and it lands what the preview said.
    let applied = daemon
        .commit(
            "preview",
            vec![disposition("store-decision-object-1", "mark_stale")],
            vec![],
        )
        .await;
    assert_state(&applied, "available", None);
    assert_eq!(applied["receipt"]["replayed"], false, "{applied}");
    assert_eq!(applied["dispositions"][0]["disposition"], "stale");
    assert_eq!(
        daemon.read("auto_inject", None).await["rows"],
        json!([]),
        "the previewed hide came true"
    );

    // A preview under a recorded identity answers the receipt the commit would
    // replay, judging nothing; under the same key with other bytes it refuses
    // the way the commit does.
    let replayed = daemon
        .preview(
            "preview",
            vec![disposition("store-decision-object-1", "mark_stale")],
        )
        .await;
    assert_state(&replayed, "available", None);
    assert_eq!(
        replayed["receipt"],
        json!({"commit_seq": applied["receipt"]["commit_seq"], "replayed": true}),
        "{replayed}"
    );
    assert_eq!(replayed["previews"], json!([]), "{replayed}");
    let mut reused = commit_request(
        &daemon.project,
        SESSION,
        "preview",
        vec![disposition("store-decision-object-1", "quarantine")],
        vec![],
    );
    reused["intent"] = wire_intent("preview", "other-bytes");
    reused["preview"] = json!(true);
    let reused = daemon.call(daemon.route, reused).await;
    assert_state(&reused, "invalid", Some("operation_key_reused"));
    daemon.handler.shutdown().await.unwrap();
}

/// Operations in one request are judged in order against the same envelope, so
/// a later operation on an object sees the earlier one's decision as its prior.
/// A preview must carry that forward: `quarantine` then `mark_stale` on one
/// active decision is a relaxation the commit denies without an approval, and
/// the preview reports exactly the `outcome`, `previous_disposition`,
/// `disposition`, and `denied` the commit then records for both operations.
#[tokio::test]
async fn a_disposition_preview_judges_later_operations_after_earlier_ones() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let operations = vec![
        disposition("decision-object-1", "quarantine"),
        disposition("decision-object-1", "mark_stale"),
    ];

    let previewed = daemon.preview("sequence", operations.clone()).await;
    assert_state(&previewed, "available", None);
    assert_eq!(
        previewed["previews"],
        json!([
            {
                "object_id": "decision-object-1",
                "event": "quarantine",
                "outcome": "quarantine",
                "previous_disposition": "active",
                "disposition": "quarantined",
                "denied": false,
                "current": visibilities("hidden", "hidden", "labeled"),
                "projected": visibilities("hidden", "hidden", "hidden"),
                "visibility_changes": true,
            },
            {
                "object_id": "decision-object-1",
                "event": "mark_stale",
                "outcome": "deny",
                "previous_disposition": "quarantined",
                "disposition": "quarantined",
                "denied": true,
                "current": visibilities("hidden", "hidden", "hidden"),
                "projected": visibilities("hidden", "hidden", "hidden"),
                "visibility_changes": false,
            },
        ]),
        "{previewed}"
    );

    let applied = daemon.commit("sequence", operations, vec![]).await;
    assert_state(&applied, "available", None);
    let judged: Vec<Value> = previewed["previews"]
        .as_array()
        .unwrap()
        .iter()
        .map(|preview| {
            let mut result = preview.clone();
            let result = result.as_object_mut().unwrap();
            result.retain(|key, _| {
                !matches!(key.as_str(), "current" | "projected" | "visibility_changes")
            });
            Value::Object(result.clone())
        })
        .collect();
    assert_eq!(
        json!(judged),
        applied["dispositions"],
        "the preview judged what the commit recorded: {applied}"
    );
    assert_eq!(
        stored_disposition(&daemon, "decision-object-1"),
        "quarantined"
    );
    daemon.handler.shutdown().await.unwrap();
}

/// Behind a rejection the way back is `mark_stale`, which rests on the approval
/// that the decision's own admission names. A client previews the two in one
/// request to learn whether that way stands: with a valid approval the second
/// is not denied, and the store is as it was.
#[tokio::test]
async fn a_disposition_preview_grants_the_way_back_from_a_rejection_under_a_valid_approval() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let scope_id = daemon.project_scope_id().await;
    seed_approval(&daemon, "approval-1", Some(&scope_id));
    daemon
        .store()
        .commit(intent("verify"), |envelope| {
            let mut verified = admission(
                "decision-object-1",
                EventKind::Verify,
                None,
                (SourceClass::ModelInference, TaintClass::AssistantInference),
            );
            verified.event.approval_object_id = Some("approval-1".to_string());
            envelope.record_admission(verified)?;
            Ok(String::new())
        })
        .unwrap();
    let before = write_counts(&daemon);

    let operations = ["explicit_reject", "mark_stale"]
        .map(|event| disposition("decision-object-1", event))
        .to_vec();
    let previewed = daemon.commit_by_user("way-back", operations, true).await;
    assert_state(&previewed, "available", None);
    let judged: Vec<_> = previewed["previews"]
        .as_array()
        .unwrap()
        .iter()
        .map(|preview| {
            [
                "object_id",
                "event",
                "previous_disposition",
                "disposition",
                "denied",
            ]
            .map(|member| preview[member].clone())
        })
        .collect();
    assert_eq!(
        json!(judged),
        json!([
            [
                "decision-object-1",
                "explicit_reject",
                "active",
                "rejected",
                false
            ],
            [
                "decision-object-1",
                "mark_stale",
                "rejected",
                "stale",
                false
            ],
        ]),
        "{previewed}"
    );
    assert_eq!(write_counts(&daemon), before);
    assert_eq!(stored_disposition(&daemon, "decision-object-1"), "active");
    daemon.handler.shutdown().await.unwrap();
}

/// A preview of a relaxation without a valid approval reports the denial the
/// commit would record, with the disposition and every surface unchanged; a
/// preview whose approval is out of scope, or whose target is not a live
/// decision, refuses the way the commit does.
#[tokio::test]
async fn a_disposition_preview_reports_denials_and_refusals_like_the_commit() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let scope_id = daemon.project_scope_id().await;
    assert_state(
        &daemon
            .commit(
                "quarantine",
                vec![disposition("decision-object-1", "quarantine")],
                vec![],
            )
            .await,
        "available",
        None,
    );
    let admission_rows = admission_row_count(&daemon);

    let denied = daemon
        .preview(
            "relax-unapproved",
            vec![disposition("decision-object-1", "mark_stale")],
        )
        .await;
    assert_state(&denied, "available", None);
    assert_eq!(
        denied["previews"],
        json!([{
            "object_id": "decision-object-1",
            "event": "mark_stale",
            "outcome": "deny",
            "previous_disposition": "quarantined",
            "disposition": "quarantined",
            "denied": true,
            "current": visibilities("hidden", "hidden", "hidden"),
            "projected": visibilities("hidden", "hidden", "hidden"),
            "visibility_changes": false,
        }]),
        "{denied}"
    );
    assert_eq!(admission_row_count(&daemon), admission_rows);

    seed_approval(&daemon, "approval-1", Some(&scope_id));
    let admission_rows = admission_row_count(&daemon);
    let relaxed = daemon
        .preview(
            "relax-approved",
            vec![disposition_with_approval(
                "decision-object-1",
                "mark_stale",
                "approval-1",
            )],
        )
        .await;
    assert_state(&relaxed, "available", None);
    assert_eq!(relaxed["previews"][0]["denied"], false, "{relaxed}");
    assert_eq!(relaxed["previews"][0]["disposition"], "stale");
    assert_eq!(
        relaxed["previews"][0]["projected"],
        visibilities("hidden", "hidden", "labeled")
    );
    // A hidden object newly becoming labeled is not a change to anything a
    // surface serves today.
    assert_eq!(relaxed["previews"][0]["visibility_changes"], false);
    assert_eq!(
        stored_disposition(&daemon, "decision-object-1"),
        "quarantined"
    );

    let unknown_approval = daemon
        .preview(
            "relax-unknown",
            vec![disposition_with_approval(
                "decision-object-1",
                "mark_stale",
                "no-such-approval",
            )],
        )
        .await;
    assert_state(&unknown_approval, "invalid", Some("not_found"));

    let missing = daemon
        .preview(
            "missing",
            vec![disposition("decision-object-9", "quarantine")],
        )
        .await;
    assert_state(&missing, "invalid", Some("not_found"));

    let mut with_tokens = commit_request(
        &daemon.project,
        SESSION,
        "tokens",
        vec![disposition("decision-object-1", "quarantine")],
        vec![json!({"object_id": "decision-object-1", "known_as_of": 1})],
    );
    with_tokens["preview"] = json!(true);
    let error = daemon
        .handler
        .dispatch_value_for_test(daemon.route, with_tokens)
        .await;
    assert!(
        matches!(error, PreparedOutcome::Error { .. }),
        "a preview with tokens is malformed: {error:?}"
    );

    let mut with_insert = commit_request(
        &daemon.project,
        SESSION,
        "insert",
        vec![insert_decision(2)],
        vec![],
    );
    with_insert["preview"] = json!(true);
    let error = daemon
        .handler
        .dispatch_value_for_test(daemon.route, with_insert)
        .await;
    assert!(
        matches!(error, PreparedOutcome::Error { .. }),
        "a preview of an insert is malformed: {error:?}"
    );
    assert_eq!(admission_row_count(&daemon), admission_rows);
    daemon.handler.shutdown().await.unwrap();
}

/// Quarantining an approval and relaxing a decision that rests on it in one
/// request: the commit judges the relaxation after the quarantine and denies
/// it, while a preview would read the approval's authority from the ledger the
/// quarantine never reached. The preview refuses the request as malformed
/// instead; each operation previews on its own.
#[tokio::test]
async fn a_disposition_preview_refuses_an_operation_whose_authority_an_earlier_one_changes() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let scope_id = daemon.project_scope_id().await;
    assert_state(
        &daemon
            .commit(
                "quarantine",
                vec![disposition("decision-object-1", "quarantine")],
                vec![],
            )
            .await,
        "available",
        None,
    );
    seed_approval(&daemon, "approval-1", Some(&scope_id));
    let operations = vec![
        disposition("approval-1", "quarantine"),
        disposition_with_approval("decision-object-1", "mark_stale", "approval-1"),
    ];

    let mut request = commit_request(
        &daemon.project,
        SESSION,
        "coupled",
        operations.clone(),
        vec![],
    );
    request["source_kind"] = json!("user");
    request["preview"] = json!(true);
    let refused = daemon
        .handler
        .dispatch_value_for_test(daemon.route, request)
        .await;
    match &refused {
        PreparedOutcome::Error { code, message } => {
            assert_eq!(code, "invalid_params", "{refused:?}");
            assert!(message.contains("separate requests"), "{refused:?}");
        }
        other => panic!("a coupled preview is malformed: {other:?}"),
    }

    // Each operation previews alone; the relaxation is granted while the
    // approval still holds.
    let alone = daemon
        .commit_by_user("approval-alone", vec![operations[0].clone()], true)
        .await;
    assert_state(&alone, "available", None);
    assert_eq!(
        alone["previews"][0]["disposition"], "quarantined",
        "{alone}"
    );
    let alone = daemon
        .commit_by_user("relax-alone", vec![operations[1].clone()], true)
        .await;
    assert_state(&alone, "available", None);
    assert_eq!(alone["previews"][0]["denied"], false, "{alone}");
    assert_eq!(alone["previews"][0]["disposition"], "stale", "{alone}");

    let applied = daemon.commit_by_user("coupled", operations, false).await;
    assert_state(&applied, "available", None);
    assert_eq!(
        applied["dispositions"][1],
        json!({
            "object_id": "decision-object-1",
            "event": "mark_stale",
            "outcome": "deny",
            "previous_disposition": "quarantined",
            "disposition": "quarantined",
            "denied": true,
        }),
        "the commit denies the relaxation the preview declined to judge: {applied}"
    );
    assert_eq!(stored_disposition(&daemon, "approval-1"), "quarantined");
    daemon.handler.shutdown().await.unwrap();
}

// --- kernel.commit disputes carrying evidence ---

use daemon::kernel_routes::dispute::{DisputeReason, EvidenceRef};

/// A dispute operation carrying exactly the evidence fields `evidence` names.
fn dispute(object_id: &str, event: &str, evidence: Value) -> Value {
    let mut operation = json!({"op": "disposition", "object_id": object_id, "event": event});
    for (key, value) in evidence.as_object().unwrap() {
        operation[key] = value.clone();
    }
    operation
}

fn cites_id(evidence_id: &str) -> Value {
    json!({"evidence_id": evidence_id})
}

fn cites_file(path: &str, oid: &str) -> Value {
    json!({"evidence_ref": {"path": path, "git_object_id": oid}})
}

/// The row counts a refused request must leave unchanged.
fn write_counts(daemon: &Daemon) -> [i64; 4] {
    let redactions = core_connection(daemon)
        .query_row("SELECT COUNT(*) FROM durable_text_redactions", [], |row| {
            row.get(0)
        })
        .unwrap();
    [
        commit_log_count(daemon),
        admission_row_count(daemon),
        receipt_count(daemon),
        redactions,
    ]
}

/// The newest admission row for `object_id`.
#[derive(Debug)]
struct AdmissionRow {
    event_kind: String,
    evidence_id: Option<String>,
    reason: String,
    disposition: String,
    maturity: String,
    effective_maturity: String,
    outcome: String,
    classes: (String, String),
    commit_seq: i64,
}

fn latest_admission(daemon: &Daemon, object_id: &str) -> AdmissionRow {
    core_connection(daemon)
        .query_row(
            "SELECT event_kind, evidence_id, reason, disposition, maturity, effective_maturity,
                    outcome, source_class, taint_class, commit_seq
               FROM admission_decisions WHERE subject_object_id=?1
              ORDER BY commit_seq DESC, admission_decision_id DESC LIMIT 1",
            [object_id],
            |row| {
                Ok(AdmissionRow {
                    event_kind: row.get(0)?,
                    evidence_id: row.get(1)?,
                    reason: row.get(2)?,
                    disposition: row.get(3)?,
                    maturity: row.get(4)?,
                    effective_maturity: row.get(5)?,
                    outcome: row.get(6)?,
                    classes: (row.get(7)?, row.get(8)?),
                    commit_seq: row.get(9)?,
                })
            },
        )
        .unwrap()
}

/// The `actor` and `cause` the commit log holds for `commit_seq`.
fn commit_actor_and_cause(daemon: &Daemon, commit_seq: i64) -> (String, String) {
    core_connection(daemon)
        .query_row(
            "SELECT actor, cause FROM commit_log WHERE commit_seq=?1",
            [commit_seq],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap()
}

impl Daemon {
    /// A commit, or a preview, under the caller identity a plugin surface sends.
    async fn commit_as(
        &self,
        key: &str,
        operations: Vec<Value>,
        source_kind: &str,
        actor: &str,
        cause: &str,
        preview: bool,
    ) -> Value {
        let mut request = commit_request(&self.project, SESSION, key, operations, vec![]);
        request["source_kind"] = json!(source_kind);
        request["intent"]["actor"] = json!(actor);
        request["intent"]["cause"] = json!(cause);
        if preview {
            request["preview"] = json!(true);
        }
        self.call(self.route, request).await
    }

    /// A commit, or a preview, as the user's command sends it.
    async fn commit_by_user(&self, key: &str, operations: Vec<Value>, preview: bool) -> Value {
        let cause = "/eidnara-memory-mark";
        self.commit_as(key, operations, "user", "user:opencode", cause, preview)
            .await
    }

    /// Ingests one evidence artifact and cites it from a decision of the bound
    /// project, so a dispute here may cite it; returns the evidence id.
    async fn project_evidence(&self, key: &str, citing_index: i64) -> String {
        let evidence = self
            .store()
            .ingest_artifact(ingest_request(key, key.as_bytes(), Sensitivity::Normal))
            .unwrap()
            .evidence_id;
        let cited = self
            .commit(
                &format!("cite-{key}"),
                vec![citing_decision(citing_index, &evidence)],
                vec![],
            )
            .await;
        assert_state(&cited, "available", None);
        evidence
    }

    /// A preview and then a commit of `operations` under one key both refuse
    /// with `reason` and leave every row count unchanged.
    async fn assert_refused_without_writing(
        &self,
        key: &str,
        operations: Vec<Value>,
        reason: &str,
    ) {
        let before = write_counts(self);
        let previewed = self.preview(key, operations.clone()).await;
        assert_state(&previewed, "invalid", Some(reason));
        let committed = self.commit(key, operations, vec![]).await;
        assert_state(&committed, "invalid", Some(reason));
        assert_eq!(write_counts(self), before, "{key}");
    }
}

/// A dispute citing live evidence of the bound project lands with the id on
/// its admission row, a structured reason naming the derived reporter taint,
/// the subject's own classes, and the caller's actor and cause on the commit
/// log, for a command-shaped and a tool-shaped intent alike.
#[tokio::test]
async fn a_dispute_citing_live_project_evidence_lands_with_the_id_and_the_reporter() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let created = daemon
        .commit(
            "create",
            vec![insert_decision(1), insert_decision(2)],
            vec![],
        )
        .await;
    assert_state(&created, "available", None);
    let evidence = daemon.project_evidence("cited", 9).await;
    for (object_id, event, source_kind, actor, cause, taint) in [
        (
            "decision-object-1",
            "mark_disputed",
            "user",
            "user:opencode",
            "/eidnara-memory-mark mark_disputed decision-object-1",
            "user_inferred",
        ),
        (
            "decision-object-2",
            "contradict",
            "assistant",
            "agent:opencode",
            "eidnara_memory dispute call-7",
            "assistant_inference",
        ),
    ] {
        let prior = latest_admission(&daemon, object_id);
        let applied = daemon
            .commit_as(
                &format!("dispute-{object_id}"),
                vec![dispute(object_id, event, cites_id(&evidence))],
                source_kind,
                actor,
                cause,
                false,
            )
            .await;
        assert_state(&applied, "available", None);
        assert_eq!(applied["receipt"]["replayed"], false, "{applied}");
        let resulting = if event == "contradict" {
            "contradicted"
        } else {
            "disputed"
        };
        assert_eq!(applied["dispositions"][0]["outcome"], "deny", "{applied}");
        assert_eq!(applied["dispositions"][0]["disposition"], resulting);
        assert_eq!(applied["dispositions"][0]["denied"], false);

        let row = latest_admission(&daemon, object_id);
        assert_eq!(row.event_kind, event);
        assert_eq!(row.evidence_id.as_deref(), Some(evidence.as_str()));
        assert_eq!(row.disposition, resulting);
        assert_eq!(row.outcome, "deny");
        assert_eq!(row.effective_maturity, "candidate");
        assert_eq!(row.maturity, prior.maturity);
        assert_eq!(row.classes, prior.classes);
        let reason = DisputeReason::parse(&row.reason).expect("a structured reason");
        assert_eq!(reason.event.as_str(), event);
        assert_eq!(reason.reporter_taint.as_str(), taint);
        assert_eq!(reason.evidence_id.as_deref(), Some(evidence.as_str()));
        assert_eq!(reason.evidence_ref, None);
        assert_eq!(
            commit_actor_and_cause(&daemon, row.commit_seq),
            (actor.to_string(), cause.to_string())
        );
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A dispute may cite only evidence that is live and cited by a live row of
/// the bound project. An unknown id, a retired one, a live one nothing cites,
/// one cited only by an unscoped row, and one cited only by another project
/// all answer `not_found` from the preview and the commit, and write nothing.
#[tokio::test]
async fn a_dispute_citing_unusable_evidence_is_not_found_and_writes_nothing() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let uncited = store
        .ingest_artifact(ingest_request("uncited", b"uncited", Sensitivity::Normal))
        .unwrap()
        .evidence_id;
    let retired = store
        .ingest_artifact(ingest_request("retired", b"retired", Sensitivity::Normal))
        .unwrap()
        .evidence_id;
    store
        .commit(intent("retire-evidence"), |envelope| {
            envelope.retire_evidence("evidence-object-retired")?;
            Ok(String::new())
        })
        .unwrap();
    let unscoped = store
        .ingest_artifact(ingest_request("unscoped", b"unscoped", Sensitivity::Normal))
        .unwrap()
        .evidence_id;
    store
        .commit(intent("cite-unscoped"), |envelope| {
            let mut spec = store_decision(40, "unused", "unscoped-lineage");
            spec.scope_id = None;
            spec.evidence_id = Some(unscoped.clone());
            envelope.insert_decision(spec)?;
            Ok(String::new())
        })
        .unwrap();
    let foreign = store
        .ingest_artifact(ingest_request("foreign", b"foreign", Sensitivity::Normal))
        .unwrap()
        .evidence_id;
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    let mut cite_b = commit_request(
        &project_b,
        "session-b",
        "cite-foreign",
        vec![citing_decision(2, &foreign)],
        vec![],
    );
    cite_b["session_id"] = json!("session-b");
    assert_state(&daemon.call(route_b, cite_b).await, "available", None);

    for (case, evidence_id) in [
        ("unknown", "evidence-never-ingested"),
        ("retired", retired.as_str()),
        ("uncited", uncited.as_str()),
        ("unscoped", unscoped.as_str()),
        ("foreign", foreign.as_str()),
    ] {
        for event in ["mark_disputed", "contradict"] {
            daemon
                .assert_refused_without_writing(
                    &format!("{case}-{event}"),
                    vec![dispute("decision-object-1", event, cites_id(evidence_id))],
                    "not_found",
                )
                .await;
        }
    }
    assert_eq!(stored_disposition(&daemon, "decision-object-1"), "active");
    daemon.handler.shutdown().await.unwrap();
}

/// A dispute citing a repository file keeps the path and object id in its
/// structured reason, byte for byte, with no evidence id on the row; every
/// malformed reference answers `invalid_input` from the preview and the
/// commit and writes nothing.
#[tokio::test]
async fn a_dispute_citing_a_repository_file_records_it_in_the_reason() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let paths = [
        "src/a;b=c.rs",
        "notes/100%.md",
        "x@y/at@sign",
        "with space/file name.md",
        "dir/ünïcödé/日本.rs",
    ];
    let indexes: Vec<i64> = (1..=i64::try_from(paths.len()).unwrap()).collect();
    let created = daemon
        .commit(
            "create",
            indexes
                .iter()
                .map(|index| insert_decision(*index))
                .collect(),
            vec![],
        )
        .await;
    assert_state(&created, "available", None);
    let sha256 = "f".repeat(64);
    for (index, path) in indexes.iter().zip(paths) {
        let object_id = format!("decision-object-{index}");
        let oid = if index % 2 == 0 {
            sha256.as_str()
        } else {
            EVIDENCE_OID
        };
        let operations = vec![dispute(&object_id, "mark_disputed", cites_file(path, oid))];
        let before = write_counts(&daemon);
        let previewed = daemon
            .preview(&format!("file-{index}"), operations.clone())
            .await;
        assert_state(&previewed, "available", None);
        assert_eq!(write_counts(&daemon), before, "{path}");
        let applied = daemon
            .commit(&format!("file-{index}"), operations, vec![])
            .await;
        assert_state(&applied, "available", None);
        let row = latest_admission(&daemon, &object_id);
        assert_eq!(row.evidence_id, None);
        assert_eq!(row.disposition, "disputed");
        let reason = DisputeReason::parse(&row.reason).expect("a structured reason");
        assert_eq!(
            reason.evidence_ref,
            Some(EvidenceRef {
                path: path.to_string(),
                git_object_id: oid.to_string(),
            })
        );
        assert_eq!(reason.render(), row.reason);
        assert!(row.reason.is_ascii());
    }

    let upper = EVIDENCE_OID.to_uppercase();
    let long = format!("{}/x", "a".repeat(1024));
    for (path, oid) in [
        ("src/a.rs", upper.as_str()),
        ("src/a.rs", &EVIDENCE_OID[..39]),
        ("src/a.rs", &sha256[..63]),
        ("src/../a.rs", EVIDENCE_OID),
        (".git/config", EVIDENCE_OID),
        ("a\0b", EVIDENCE_OID),
        (long.as_str(), EVIDENCE_OID),
        (
            "keys/sk-ant-api03-abcdefghijklmnopqrstuvwxyzABCDEFGH12345678",
            EVIDENCE_OID,
        ),
    ] {
        daemon
            .assert_refused_without_writing(
                &format!("malformed-{}", sha256_hex(path.as_bytes())),
                vec![dispute(
                    "decision-object-1",
                    "contradict",
                    cites_file(path, oid),
                )],
                "invalid_input",
            )
            .await;
    }
    daemon.handler.shutdown().await.unwrap();
}

/// `mark_disputed` and `contradict` need evidence, and every other event
/// takes none: a dispute with neither field or an empty id, and a
/// `mark_stale` carrying evidence, answer `invalid_input` and write nothing,
/// while the other events without evidence land as they always have.
#[tokio::test]
async fn a_dispute_needs_evidence_and_other_events_take_none() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", (1..=3).map(insert_decision).collect(), vec![])
            .await,
        "available",
        None,
    );
    for event in ["mark_disputed", "contradict"] {
        for (case, evidence) in [("none", json!({})), ("empty", cites_id(""))] {
            daemon
                .assert_refused_without_writing(
                    &format!("{event}-{case}"),
                    vec![dispute("decision-object-1", event, evidence)],
                    "invalid_input",
                )
                .await;
        }
    }
    daemon
        .assert_refused_without_writing(
            "stale-with-evidence",
            vec![dispute(
                "decision-object-1",
                "mark_stale",
                cites_file("src/lib.rs", EVIDENCE_OID),
            )],
            "invalid_input",
        )
        .await;
    for (index, event, resulting) in [
        (1, "mark_stale", "stale"),
        (2, "explicit_reject", "rejected"),
        (3, "quarantine", "quarantined"),
    ] {
        let object_id = format!("decision-object-{index}");
        let applied = daemon
            .commit(event, vec![dispute(&object_id, event, json!({}))], vec![])
            .await;
        assert_state(&applied, "available", None);
        let row = latest_admission(&daemon, &object_id);
        assert_eq!(row.disposition, resulting);
        assert_eq!(row.reason, "kernel.commit");
        assert_eq!(row.evidence_id, None);
    }
    daemon.handler.shutdown().await.unwrap();
}

/// The reporter's taint is derived from `source_kind`: an asserted class above
/// the derivation answers `class_over_declared`, an unknown `source_kind`
/// answers `invalid_input`, and a lowered one is what the reason records.
#[tokio::test]
async fn a_dispute_reporter_class_is_derived_and_never_asserted_up() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let operation = || vec![disposition("decision-object-1", "mark_disputed")];
    let before = write_counts(&daemon);
    for (key, source_kind, asserted, reason) in [
        (
            "raised",
            "assistant",
            Some("user_explicit"),
            "class_over_declared",
        ),
        (
            "raised-user",
            "user",
            Some("user_explicit"),
            "class_over_declared",
        ),
        ("unknown", "oracle", None, "invalid_input"),
    ] {
        let mut request = commit_request(&daemon.project, SESSION, key, operation(), vec![]);
        request["source_kind"] = json!(source_kind);
        if let Some(asserted) = asserted {
            request["asserted_taint_class"] = json!(asserted);
        }
        assert_state(
            &daemon.call(daemon.route, request).await,
            "invalid",
            Some(reason),
        );
    }
    assert_eq!(write_counts(&daemon), before);

    let mut lowered = commit_request(&daemon.project, SESSION, "lowered", operation(), vec![]);
    lowered["source_kind"] = json!("user");
    lowered["asserted_taint_class"] = json!("assistant_inference");
    assert_state(&daemon.call(daemon.route, lowered).await, "available", None);
    let row = latest_admission(&daemon, "decision-object-1");
    let reason = DisputeReason::parse(&row.reason).unwrap();
    assert_eq!(reason.reporter_taint, TaintClass::AssistantInference);
    daemon.handler.shutdown().await.unwrap();
}

/// Two disputes of one decision under distinct identities, as two evidence
/// keys give them, land as two commits; a byte-identical repeat replays the
/// first verdict and writes nothing; the same identity with other bytes is
/// `operation_key_reused`.
#[tokio::test]
async fn dispute_identities_land_replay_and_refuse_reuse_like_every_envelope() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let evidence = daemon.project_evidence("cited", 9).await;
    let by_id = vec![dispute(
        "decision-object-1",
        "mark_disputed",
        cites_id(&evidence),
    )];
    let by_file = vec![dispute(
        "decision-object-1",
        "mark_disputed",
        cites_file("src/lib.rs", EVIDENCE_OID),
    )];
    let before = write_counts(&daemon);
    let first = daemon
        .commit("session-a/evidence-a", by_id.clone(), vec![])
        .await;
    let second = daemon
        .commit("session-a/file-b", by_file.clone(), vec![])
        .await;
    assert_state(&first, "available", None);
    assert_state(&second, "available", None);
    let after = write_counts(&daemon);
    assert_eq!(after[0], before[0] + 2, "two commit-log rows");
    assert_eq!(after[1], before[1] + 2, "two admission rows");

    let replayed = daemon.commit("session-a/evidence-a", by_id, vec![]).await;
    assert_state(&replayed, "available", None);
    assert_eq!(replayed["receipt"]["replayed"], true);
    assert_eq!(
        replayed["receipt"]["commit_seq"],
        first["receipt"]["commit_seq"]
    );
    assert_eq!(replayed["dispositions"], first["dispositions"]);
    assert_eq!(write_counts(&daemon), after);

    // The fixture digests the key alone, so other request bytes need a digest of their own.
    let mut reused = commit_request(
        &daemon.project,
        SESSION,
        "session-a/evidence-a",
        by_file,
        vec![],
    );
    reused["intent"]["request_digest"] = json!(sha256_hex(b"other bytes"));
    assert_state(
        &daemon.call(daemon.route, reused).await,
        "invalid",
        Some("operation_key_reused"),
    );
    assert_eq!(write_counts(&daemon), after);
    daemon.handler.shutdown().await.unwrap();
}

/// Against a `rejected`, `contradicted`, or `quarantined` prior a dispute is
/// recorded denied with the prior kept and the evidence on the row; from
/// `stale` it lands as `disputed` without an approval.
#[tokio::test]
async fn a_dispute_is_denied_against_a_more_restrictive_prior_and_lateral_from_stale() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", (1..=4).map(insert_decision).collect(), vec![])
            .await,
        "available",
        None,
    );
    let evidence = daemon.project_evidence("cited", 9).await;
    for (index, first, denied, resulting) in [
        (1, "explicit_reject", true, "rejected"),
        (2, "contradict", true, "contradicted"),
        (3, "quarantine", true, "quarantined"),
        (4, "mark_stale", false, "disputed"),
    ] {
        let object_id = format!("decision-object-{index}");
        let prior = daemon
            .commit(
                &format!("prior-{index}"),
                vec![disposition(&object_id, first)],
                vec![],
            )
            .await;
        assert_state(&prior, "available", None);
        let disputed = daemon
            .commit(
                &format!("dispute-{index}"),
                vec![dispute(&object_id, "mark_disputed", cites_id(&evidence))],
                vec![],
            )
            .await;
        assert_state(&disputed, "available", None);
        assert_eq!(
            disputed["dispositions"][0]["denied"], denied,
            "{first}: {disputed}"
        );
        assert_eq!(disputed["dispositions"][0]["disposition"], resulting);
        let row = latest_admission(&daemon, &object_id);
        assert_eq!(row.disposition, resulting);
        assert_eq!(row.outcome, "deny");
        assert_eq!(row.evidence_id.as_deref(), Some(evidence.as_str()));
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A dispute on a decision that bears authority withdraws that authority and
/// demotes its dependents in the same commit; each `approval_revoked` row the
/// cascade writes carries the dispute's reason under its own subject, and the
/// disputed approval keeps its historical maturity while its effective
/// support falls to `candidate`. A model's source kind is refused the same
/// dispute, and an event on the dependent that names the approval.
#[tokio::test]
async fn a_dispute_on_an_authority_bearer_copies_its_reason_onto_demoted_dependents() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let scope_id = daemon.project_scope_id().await;
    seed_approval(&daemon, "approval", Some(&scope_id));
    let route_classes = (SourceClass::ModelInference, TaintClass::AssistantInference);
    store
        .commit(intent("verify-dependent"), |envelope| {
            let mut verified =
                admission("decision-object-1", EventKind::Verify, None, route_classes);
            verified.event.approval_object_id = Some("approval".to_string());
            envelope.record_admission(verified)?;
            Ok(String::new())
        })
        .unwrap();
    let dependent_prior = latest_admission(&daemon, "decision-object-1");
    assert_ne!(dependent_prior.effective_maturity, "candidate");
    let approval_prior = latest_admission(&daemon, "approval");
    assert_ne!(approval_prior.maturity, "candidate");
    let evidence = daemon.project_evidence("cited", 9).await;

    let operations = vec![dispute("approval", "mark_disputed", cites_id(&evidence))];
    daemon
        .assert_refused_without_writing("dispute-approval", operations.clone(), "admission_policy")
        .await;
    let on_dependent = disposition_with_approval("decision-object-1", "mark_stale", "approval");
    daemon
        .assert_refused_without_writing("on-dependent", vec![on_dependent], "admission_policy")
        .await;
    let disputed = daemon
        .commit_by_user("dispute-approval", operations, false)
        .await;
    assert_state(&disputed, "available", None);
    let approval = latest_admission(&daemon, "approval");
    assert_eq!(approval.event_kind, "mark_disputed");
    assert_eq!(approval.maturity, approval_prior.maturity);
    assert_eq!(approval.effective_maturity, "candidate");
    assert_eq!(approval.classes, approval_prior.classes);
    let dependent = latest_admission(&daemon, "decision-object-1");
    assert_eq!(dependent.event_kind, "approval_revoked");
    assert_eq!(dependent.commit_seq, approval.commit_seq);
    assert_eq!(dependent.reason, approval.reason);
    assert!(DisputeReason::parse(&dependent.reason).is_some());
    let (_, source, taint, payload, _, _) = typed_row(&daemon, "decision-object-1");
    assert_eq!(
        (source, taint, payload),
        (None, None, None),
        "a cascade row is not a dispute"
    );
    let behind_cascade = vec![disposition("decision-object-1", "mark_stale")];
    daemon
        .assert_refused_without_writing("behind-cascade", behind_cascade, "admission_policy")
        .await;
    daemon.handler.shutdown().await.unwrap();
}

/// A client cannot supply the stored reason: `reason` is not a wire field of
/// a disposition, so a body carrying one is refused before any work.
#[tokio::test]
async fn a_disposition_carrying_its_own_reason_is_refused_as_an_unknown_field() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let before = write_counts(&daemon);
    let mut operation = disposition("decision-object-1", "mark_disputed");
    operation["reason"] =
        json!("v=1;op=kernel.commit;event=mark_disputed;reporter_taint=user_explicit");
    let request = commit_request(&daemon.project, SESSION, "forged", vec![operation], vec![]);
    let outcome = daemon
        .handler
        .dispatch_value_for_test(daemon.route, request)
        .await;
    assert!(
        matches!(outcome, PreparedOutcome::Error { .. }),
        "{outcome:?}"
    );
    assert_eq!(write_counts(&daemon), before);
    daemon.handler.shutdown().await.unwrap();
}

/// One evidence id cited by several rows is visible exactly when one of its
/// live citers belongs to the bound project, whatever order the scopes sort
/// in and whichever citer was written first; both evidence fields may ride
/// one dispute, and a malformed reference is refused by its form even beside
/// an id that would be `not_found`.
#[tokio::test]
async fn a_dispute_judges_every_citer_and_both_evidence_fields_together() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    assert_state(
        &daemon
            .commit("create", (1..=3).map(insert_decision).collect(), vec![])
            .await,
        "available",
        None,
    );
    // A foreign scope id that sorts before the project's own `project:` scope.
    store
        .commit(intent("foreign-scope"), |envelope| {
            envelope.insert_scope(project_scope_spec("a-foreign-scope", &"b".repeat(64)))?;
            Ok(String::new())
        })
        .unwrap();
    let scope_a = daemon.project_scope_id().await;
    let cite_in = |scope: &str, key: &str, evidence_id: &str, index: i64| {
        store
            .commit(intent(&format!("foreign-{key}")), |envelope| {
                let mut spec = store_decision(index, scope, &format!("foreign-{key}"));
                spec.evidence_id = Some(evidence_id.to_string());
                envelope.insert_decision(spec)?;
                Ok(String::new())
            })
            .unwrap();
    };
    let cite_foreign = |key: &str, evidence_id: &str, index: i64| {
        cite_in("a-foreign-scope", key, evidence_id, index);
    };
    let shared = daemon.project_evidence("shared", 9).await;
    cite_foreign("shared", &shared, 50);
    let foreign_only = store
        .ingest_artifact(ingest_request(
            "foreign-only",
            b"foreign-only",
            Sensitivity::Normal,
        ))
        .unwrap()
        .evidence_id;
    cite_foreign("only", &foreign_only, 51);
    // Foreign citers written before the project's own citer.
    let foreign_first = store
        .ingest_artifact(ingest_request(
            "foreign-first",
            b"foreign-first",
            Sensitivity::Normal,
        ))
        .unwrap()
        .evidence_id;
    cite_foreign("first-a", &foreign_first, 52);
    cite_foreign("first-b", &foreign_first, 53);
    // The route itself takes no first citation of it once another project's row cites it.
    assert_state(
        &daemon
            .commit(
                "cite-foreign-first",
                vec![citing_decision(10, &foreign_first)],
                vec![],
            )
            .await,
        "invalid",
        Some("not_found"),
    );
    cite_in(&scope_a, "own-last", &foreign_first, 54);
    // Behind its own project's citation it does, though the foreign scope is met first.
    let cites = vec![citing_decision(10, &foreign_first)];
    let taken = daemon.commit("cite-beside-foreign", cites, vec![]).await;
    assert_state(&taken, "available", None);
    let applied = daemon
        .commit(
            "foreign-first",
            vec![dispute(
                "decision-object-3",
                "mark_disputed",
                cites_id(&foreign_first),
            )],
            vec![],
        )
        .await;
    assert_state(&applied, "available", None);
    assert_eq!(
        latest_admission(&daemon, "decision-object-3")
            .evidence_id
            .as_deref(),
        Some(foreign_first.as_str())
    );

    let both = json!({
        "evidence_id": shared,
        "evidence_ref": {"path": "src/lib.rs", "git_object_id": EVIDENCE_OID},
    });
    let applied = daemon
        .commit(
            "both",
            vec![dispute("decision-object-1", "mark_disputed", both)],
            vec![],
        )
        .await;
    assert_state(&applied, "available", None);
    let row = latest_admission(&daemon, "decision-object-1");
    assert_eq!(row.evidence_id.as_deref(), Some(shared.as_str()));
    let reason = DisputeReason::parse(&row.reason).unwrap();
    assert_eq!(reason.evidence_id.as_deref(), Some(shared.as_str()));
    assert_eq!(reason.evidence_ref.unwrap().git_object_id, EVIDENCE_OID);

    daemon
        .assert_refused_without_writing(
            "foreign-only",
            vec![dispute(
                "decision-object-2",
                "contradict",
                cites_id(&foreign_only),
            )],
            "not_found",
        )
        .await;
    let malformed_beside_dead = json!({
        "evidence_id": foreign_only,
        "evidence_ref": {"path": "src/lib.rs", "git_object_id": EVIDENCE_OID.to_uppercase()},
    });
    daemon
        .assert_refused_without_writing(
            "malformed-beside-dead",
            vec![dispute(
                "decision-object-2",
                "contradict",
                malformed_beside_dead,
            )],
            "invalid_input",
        )
        .await;
    daemon.handler.shutdown().await.unwrap();
}

/// Visibility is judged when the dispute commits, not when it was previewed:
/// evidence whose only project citer retires between the two is `not_found`
/// at the commit and nothing is written.
#[tokio::test]
async fn a_dispute_previewed_while_its_evidence_was_visible_is_judged_again_at_commit() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let evidence = daemon.project_evidence("cited", 9).await;
    let operations = vec![dispute(
        "decision-object-1",
        "mark_disputed",
        cites_id(&evidence),
    )];
    assert_state(
        &daemon.preview("dispute", operations.clone()).await,
        "available",
        None,
    );
    let retired = daemon
        .commit(
            "retire-citer",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-9"})],
            vec![],
        )
        .await;
    assert_state(&retired, "available", None);
    let before = write_counts(&daemon);
    assert_state(
        &daemon.commit("dispute", operations, vec![]).await,
        "invalid",
        Some("not_found"),
    );
    assert_eq!(write_counts(&daemon), before);
    daemon.handler.shutdown().await.unwrap();
}

/// A dispute that names a valid approval may move a `contradicted` decision
/// to `disputed`, the one relaxation a dispute can make; without the approval
/// the same dispute is recorded denied.
#[tokio::test]
async fn a_dispute_relaxes_a_contradicted_prior_only_with_a_valid_approval() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let scope_id = daemon.project_scope_id().await;
    seed_approval(&daemon, "approval", Some(&scope_id));
    let evidence = daemon.project_evidence("cited", 9).await;
    assert_state(
        &daemon
            .commit(
                "contradict",
                vec![disposition("decision-object-1", "contradict")],
                vec![],
            )
            .await,
        "available",
        None,
    );
    let denied = daemon
        .commit(
            "unapproved",
            vec![dispute(
                "decision-object-1",
                "mark_disputed",
                cites_id(&evidence),
            )],
            vec![],
        )
        .await;
    assert_eq!(denied["dispositions"][0]["denied"], true, "{denied}");
    assert_eq!(
        stored_disposition(&daemon, "decision-object-1"),
        "contradicted"
    );
    let mut approved = dispute("decision-object-1", "mark_disputed", cites_id(&evidence));
    approved["approval_object_id"] = json!("approval");
    let relaxed = daemon.commit("approved", vec![approved], vec![]).await;
    assert_state(&relaxed, "available", None);
    assert_eq!(relaxed["dispositions"][0]["denied"], false, "{relaxed}");
    assert_eq!(stored_disposition(&daemon, "decision-object-1"), "disputed");
    let row = latest_admission(&daemon, "decision-object-1");
    assert_eq!(row.outcome, "deny");
    assert_eq!(row.evidence_id.as_deref(), Some(evidence.as_str()));
    daemon.handler.shutdown().await.unwrap();
}

/// The visibility check reads the envelope's own writes: an insert earlier in
/// the same commit that cites evidence makes it citable by a dispute later in
/// that commit. This records how the definition composes with the insert
/// path, which accepts live evidence whose row names no holder.
#[tokio::test]
async fn an_insert_citing_evidence_makes_it_citable_later_in_the_same_commit() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let uncited = store
        .ingest_artifact(ingest_request("uncited", b"uncited", Sensitivity::Normal))
        .unwrap()
        .evidence_id;
    daemon
        .assert_refused_without_writing(
            "alone",
            vec![dispute(
                "decision-object-1",
                "mark_disputed",
                cites_id(&uncited),
            )],
            "not_found",
        )
        .await;
    let together = daemon
        .commit(
            "together",
            vec![
                citing_decision(2, &uncited),
                dispute("decision-object-1", "mark_disputed", cites_id(&uncited)),
            ],
            vec![],
        )
        .await;
    assert_state(&together, "available", None);
    assert_eq!(
        latest_admission(&daemon, "decision-object-1")
            .evidence_id
            .as_deref(),
        Some(uncited.as_str())
    );
    daemon.handler.shutdown().await.unwrap();
}

// --- dispute rows: typed reporter columns and the use-outcome link ---

/// The typed columns of the newest admission row for `object_id`:
/// `(use_outcome_id, reporter_source_class, reporter_taint_class, event_payload, evidence_id, reason)`.
type TypedRow = (
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<String>,
    String,
);

fn typed_row(daemon: &Daemon, object_id: &str) -> TypedRow {
    core_connection(daemon)
        .query_row(
            "SELECT use_outcome_id, reporter_source_class, reporter_taint_class, event_payload,
                    evidence_id, reason
               FROM admission_decisions WHERE subject_object_id=?1
              ORDER BY commit_seq DESC, admission_decision_id DESC LIMIT 1",
            [object_id],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                ))
            },
        )
        .unwrap()
}

impl Daemon {
    /// Records that `session` on the bound route's harness was served `objects` at the tip.
    fn serve(&self, key: &str, session: &str, objects: &[&str], recorded_at: i64) -> String {
        let digest = self
            .project_scope_id_blocking()
            .strip_prefix("project:")
            .unwrap()
            .to_string();
        let served_at = self.tip();
        let mut ids: Vec<String> = objects.iter().map(|id| (*id).to_string()).collect();
        ids.sort();
        let id = std::cell::RefCell::new(String::new());
        self.store()
            .commit(intent(key), |envelope| {
                *id.borrow_mut() = envelope.insert_use_outcome(kernel::UseOutcomeSpec {
                    project_digest: digest.clone(),
                    harness: "test".to_string(),
                    session_id: session.to_string(),
                    served_set_digest: kernel::served_set_digest(objects.iter().copied()),
                    composition_revision: 1,
                    served_commit_seq: served_at,
                    session_role: kernel::SessionRole::Primary,
                    recorded_at,
                    decision_object_ids: ids.clone(),
                })?;
                Ok(String::new())
            })
            .unwrap();
        id.into_inner()
    }

    fn project_scope_id_blocking(&self) -> String {
        core_connection(self)
            .query_row(
                "SELECT scope_id FROM scopes WHERE scope_id LIKE 'project:%' LIMIT 1",
                [],
                |row| row.get(0),
            )
            .unwrap()
    }
}

/// A dispute row carries the reporter's classes and the reference it cites in
/// typed columns whose rendering is its `reason`, and links the reporting
/// session's latest prior serve of the subject; a session never served it
/// links nothing, and other events write none of the columns. A record the
/// dispute cites survives the retention sweep after it expires.
#[tokio::test]
async fn a_dispute_row_records_its_reporter_and_links_the_sessions_latest_serve() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", (1..=3).map(insert_decision).collect(), vec![])
            .await,
        "available",
        None,
    );
    let first = daemon.serve("serve-1", SESSION, &["decision-object-1"], 0);
    let second = daemon.serve(
        "serve-2",
        SESSION,
        &["decision-object-1", "decision-object-2"],
        0,
    );
    daemon.serve("serve-other", "session-z", &["decision-object-1"], 0);
    assert_ne!(first, second);
    let evidence = daemon.project_evidence("cited", 9).await;

    let path = "docs/a b@c.md";
    let by_file = dispute(
        "decision-object-1",
        "mark_disputed",
        cites_file(path, EVIDENCE_OID),
    );
    let command = daemon
        .commit_as(
            "command",
            vec![by_file],
            "user",
            "user:opencode",
            "/eidnara-memory-mark",
            false,
        )
        .await;
    assert_state(&command, "available", None);
    let (link, source, taint, payload, evidence_id, reason) =
        typed_row(&daemon, "decision-object-1");
    assert_eq!(link.as_deref(), Some(second.as_str()));
    assert_eq!(
        (source.as_deref(), taint.as_deref()),
        (Some("model_inference"), Some("user_inferred"))
    );
    assert_eq!(
        payload.as_deref(),
        Some(format!(r#"{{"path":"docs/a b@c.md","git_object_id":"{EVIDENCE_OID}"}}"#).as_str())
    );
    let rendered = DisputeReason {
        event: EventKind::MarkDisputed,
        reporter_taint: TaintClass::try_from(taint.as_deref().unwrap()).unwrap(),
        evidence_id,
        evidence_ref: Some(serde_json::from_str(payload.as_deref().unwrap()).unwrap()),
    }
    .render();
    assert_eq!(rendered, reason);

    // The bound session was never served `decision-object-3`.
    let mut tool = commit_request(
        &daemon.project,
        SESSION,
        "tool",
        vec![dispute(
            "decision-object-3",
            "contradict",
            cites_id(&evidence),
        )],
        vec![],
    );
    tool["intent"]["actor"] = json!("agent:opencode");
    assert_state(&daemon.call(daemon.route, tool).await, "available", None);
    let (link, source, taint, payload, evidence_id, reason) =
        typed_row(&daemon, "decision-object-3");
    assert_eq!(link, None);
    assert_eq!(
        (source.as_deref(), taint.as_deref(), payload),
        (Some("model_inference"), Some("assistant_inference"), None)
    );
    assert_eq!(evidence_id.as_deref(), Some(evidence.as_str()));
    assert_eq!(
        DisputeReason {
            event: EventKind::Contradict,
            reporter_taint: TaintClass::try_from(taint.as_deref().unwrap()).unwrap(),
            evidence_id,
            evidence_ref: None,
        }
        .render(),
        reason
    );

    assert_state(
        &daemon
            .commit(
                "stale",
                vec![disposition("decision-object-2", "mark_stale")],
                vec![],
            )
            .await,
        "available",
        None,
    );
    let (link, source, taint, payload, _, reason) = typed_row(&daemon, "decision-object-2");
    assert_eq!((link, source, taint, payload), (None, None, None, None));
    assert_eq!(reason, "kernel.commit");

    let expired = daemon
        .store()
        .expire_use_outcomes(kernel::USE_OUTCOME_RETENTION_MS + 1)
        .unwrap();
    assert_eq!(expired.cited, 1, "{expired:?}");
    let still_live: i64 = core_connection(&daemon)
        .query_row(
            "SELECT COUNT(*) FROM use_outcomes WHERE use_outcome_id=?1
               AND invalidated_commit_seq IS NULL",
            [&second],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(still_live, 1);
    daemon.handler.shutdown().await.unwrap();
}

/// AC14: the verifier's `source_kind` is outside the route's closed table, so every operation kind
/// under it answers `invalid_input`, and a trusted class asserted under `assistant` answers
/// `class_over_declared`; neither writes anything.
#[tokio::test]
async fn a_plugin_route_cannot_write_as_the_verifier_or_assert_trusted_local_code() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let before = write_counts(&daemon);
    let tip = daemon.tip();
    let operations = [
        ("decision", insert_decision(2)),
        (
            "observation",
            observation_implementing(3, "decision-object-1"),
        ),
        ("stale", disposition("decision-object-1", "mark_stale")),
    ];
    for (key, operation) in operations {
        let mut request = commit_request(&daemon.project, SESSION, key, vec![operation], vec![]);
        request["source_kind"] = json!("verifier");
        assert_state(
            &daemon.call(daemon.route, request).await,
            "invalid",
            Some("invalid_input"),
        );
    }
    for (key, field, class) in [
        ("trusted", "asserted_source_class", "trusted_local_code"),
        ("current", "asserted_taint_class", "current_code"),
        ("config", "asserted_taint_class", "current_config"),
    ] {
        let mut request = commit_request(
            &daemon.project,
            SESSION,
            key,
            vec![insert_decision(4)],
            vec![],
        );
        request[field] = json!(class);
        assert_state(
            &daemon.call(daemon.route, request).await,
            "invalid",
            Some("class_over_declared"),
        );
    }
    assert_eq!(write_counts(&daemon), before);
    assert_eq!(daemon.tip(), tip);
    daemon.handler.shutdown().await.unwrap();
}

/// AC14: a plugin commit cannot occupy the verifier's deterministic row ids, so a later
/// attestation of the same `(decision, oid)` finds its ids free.
#[tokio::test]
async fn a_plugin_route_cannot_write_rows_under_the_verifier_id_prefixes() {
    use daemon::attestation_verifier::attest::{ID_PREFIXES, Identity};
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    assert_state(
        &daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await,
        "available",
        None,
    );
    let before = write_counts(&daemon);
    let tip = daemon.tip();
    let ids = Identity::of("decision-object-1", &"a".repeat(40));
    for (prefix, id) in ID_PREFIXES.iter().zip([
        &ids.object_id,
        &ids.decision_id,
        &ids.witness_observation_id,
        &ids.witness_object_id,
    ]) {
        assert!(id.starts_with(prefix), "{id} under {prefix}");
    }
    let mut decision_object = decision_spec(2);
    decision_object["object_id"] = json!(ids.object_id);
    let mut decision_row = decision_spec(3);
    decision_row["decision_id"] = json!(ids.decision_id);
    let mut witness = observation_implementing(4, "decision-object-1");
    witness["spec"]["observation_id"] = json!(ids.witness_observation_id);
    let mut witness_object = observation_implementing(5, "decision-object-1");
    witness_object["spec"]["object_id"] = json!(ids.witness_object_id);
    let mut successor = decision_spec(6);
    successor["object_id"] = json!(ids.object_id);
    // An erase retires the evidence it finds under the ids that a claim unit's key derives.
    let mut evidence = observation_implementing(7, "decision-object-1");
    evidence["spec"]["object_id"] = json!(format!("srcev-object:{}", "a".repeat(64)));
    let operations = [
        ("evidence", evidence),
        (
            "object",
            json!({"op": "insert_decision", "spec": decision_object}),
        ),
        (
            "decision",
            json!({"op": "insert_decision", "spec": decision_row}),
        ),
        ("witness", witness),
        ("witness object", witness_object),
        (
            "successor",
            json!({"op": "supersede_decision", "replaced_object_id": "decision-object-1", "spec": successor}),
        ),
    ];
    for (key, operation) in operations {
        let request = commit_request(&daemon.project, SESSION, key, vec![operation], vec![]);
        assert_state(
            &daemon.call(daemon.route, request).await,
            "invalid",
            Some("invalid_input"),
        );
    }
    assert_eq!(write_counts(&daemon), before);
    assert_eq!(daemon.tip(), tip);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn recorded_read_after_a_cursor_serves_the_older_rows() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    // Decisions 3 and 4 share one commit, so the page after decision 3 starts inside that commit.
    for (key, indices) in [
        ("create-1", vec![1]),
        ("create-2", vec![2]),
        ("create-pair", vec![3, 4]),
    ] {
        let operations = indices.into_iter().map(insert_decision).collect();
        let created = daemon.commit(key, operations, vec![]).await;
        assert_state(&created, "available", None);
    }
    let newest = daemon.read("explicit_search", None).await;
    let cursor = &newest["rows"][0]["object"];
    assert_eq!(cursor["object_id"], "decision-object-3");
    assert_eq!(
        newest["rows"][1]["object"]["created_commit_seq"],
        cursor["created_commit_seq"]
    );
    let mut request = read_request(&daemon.project, SESSION, "explicit_search", None);
    request["before"] = json!({
        "created_commit_seq": cursor["created_commit_seq"],
        "object_id": cursor["object_id"],
    });
    let page = daemon.call(daemon.route, request).await;
    assert_state(&page, "available", None);
    assert_eq!(page["truncated"], false);
    let served: Vec<&str> = page["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["object"]["object_id"].as_str().unwrap())
        .collect();
    assert_eq!(
        served,
        [
            "decision-object-4",
            "decision-object-2",
            "decision-object-1"
        ]
    );
    assert_matches_route_fixture(
        &with_scope_placeholder(&daemon.project, page),
        "read-explicit-search-after-cursor.json",
    );
    for malformed in [
        json!({ "created_commit_seq": 1 }),
        json!({ "created_commit_seq": 1, "object_id": "decision-object-3", "extra": true }),
    ] {
        let mut request = read_request(&daemon.project, SESSION, "explicit_search", None);
        request["before"] = malformed;
        assert!(matches!(
            daemon.handler.dispatch_value_for_test(daemon.route, request).await,
            PreparedOutcome::Error { code, .. } if code == "invalid_params"
        ));
    }
    daemon.handler.shutdown().await.unwrap();
}

async fn commit_decisions(daemon: &Daemon, total: usize) {
    let mut index = 0usize;
    let mut batch = 0usize;
    while index < total {
        let operations: Vec<Value> = (index..total.min(index + 256))
            .map(|index| insert_decision(index as i64))
            .collect();
        index += operations.len();
        let response = daemon
            .commit(&format!("bulk-{batch}"), operations, vec![])
            .await;
        assert_state(&response, "available", None);
        batch += 1;
    }
}

#[tokio::test]
async fn paging_with_before_serves_every_row_of_a_surface_over_the_row_cap_once() {
    use daemon::kernel_routes::read::MAX_READ_ROWS;

    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let total = MAX_READ_ROWS + 300;
    commit_decisions(&daemon, total).await;
    let oldest = "decision-object-0".to_owned();

    let first = daemon.read("explicit_search", None).await;
    assert_state(&first, "available", None);
    assert_eq!(first["truncated"], true);
    assert!(!object_ids(&first).contains(&oldest));
    let snapshot = first["known_as_of"].as_i64().unwrap();
    // The cursor keeps a decision committed after the first page out of later pages. The oldest decision, retired after the first page, stays in them because they read the pinned `snapshot`.
    let inserted = daemon
        .commit(
            "after-first-page",
            vec![insert_decision(total as i64)],
            vec![],
        )
        .await;
    assert_state(&inserted, "available", None);
    let retired = daemon
        .commit(
            "retire-oldest",
            vec![json!({"op": "retire_decision", "object_id": oldest})],
            vec![token(&oldest, snapshot)],
        )
        .await;
    assert_state(&retired, "available", None);
    let mut at_tip = read_request(&daemon.project, SESSION, "explicit_search", None);
    at_tip["object_ids"] = json!([oldest]);
    let at_tip = daemon.call(daemon.route, at_tip).await;
    assert!(object_ids(&at_tip).is_empty(), "{at_tip}");

    // A cursor ahead of every row serves the first page again, so the row cap binds a cursor read as it binds an unfiltered one.
    let mut ahead = read_request(&daemon.project, SESSION, "explicit_search", Some(snapshot));
    ahead["before"] = json!({ "created_commit_seq": snapshot + 1, "object_id": "" });
    let ahead = daemon.call(daemon.route, ahead).await;
    assert_state(&ahead, "available", None);
    assert_eq!(ahead["truncated"], true);
    assert_eq!(ahead["rows"].as_array().unwrap().len(), MAX_READ_ROWS);
    assert_eq!(ahead["rows"], first["rows"]);

    let mut served: Vec<(i64, String)> = Vec::new();
    let mut page = first;
    let mut pages = 1;
    loop {
        let rows = page["rows"].as_array().unwrap();
        assert!(!rows.is_empty(), "{page}");
        served.extend(rows.iter().map(|row| {
            (
                row["object"]["created_commit_seq"].as_i64().unwrap(),
                row["object"]["object_id"].as_str().unwrap().to_owned(),
            )
        }));
        if page["truncated"] == false {
            break;
        }
        let (seq, id) = served.last().unwrap().clone();
        let mut request = read_request(&daemon.project, SESSION, "explicit_search", Some(snapshot));
        request["before"] = json!({ "created_commit_seq": seq, "object_id": id });
        page = daemon.call(daemon.route, request).await;
        assert_state(&page, "available", None);
        assert_eq!(page["known_as_of"], snapshot);
        // The first page ends inside a commit, so the cursor's object-id order decides where the next page starts.
        assert_eq!(page["rows"][0]["object"]["created_commit_seq"], seq);
        pages += 1;
        assert!(pages <= 2, "paging did not advance past the first page");
    }
    assert_eq!(pages, 2);
    assert!(
        served
            .windows(2)
            .all(|pair| pair[0].0 > pair[1].0 || (pair[0].0 == pair[1].0 && pair[0].1 < pair[1].1))
    );
    let mut ids: Vec<String> = served.into_iter().map(|(_, id)| id).collect();
    ids.sort();
    let mut expected: Vec<String> = (0..total)
        .map(|index| format!("decision-object-{index}"))
        .collect();
    expected.sort();
    assert_eq!(ids, expected);
    assert!(ids.contains(&oldest));
    daemon.handler.shutdown().await.unwrap();
}

/// The object ids of a read's rows in the order the daemon served them.
fn served_order(read: &Value) -> Vec<String> {
    read["rows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["object"]["object_id"].as_str().unwrap().to_string())
        .collect()
}

/// Commits `specs` straight into the store in one commit, each admitted as an explicit user decision.
fn commit_admitted(store: &kernel::KernelStore, key: &str, specs: Vec<DecisionSpec>) {
    store
        .commit(intent(key), |envelope| {
            for spec in specs {
                let object_id = spec.object_id.clone();
                envelope.insert_decision(spec)?;
                envelope.record_admission(admission(
                    &object_id,
                    EventKind::Other,
                    None,
                    (SourceClass::ExplicitUser, TaintClass::UserExplicit),
                ))?;
            }
            Ok(String::new())
        })
        .unwrap();
}

/// A store decision under `scope_id` whose summary starts with its index and fills `summary_bytes`.
fn sized_decision(index: i64, scope_id: Option<&str>, summary_bytes: usize) -> DecisionSpec {
    let mut spec = store_decision(
        index,
        scope_id.unwrap_or(""),
        &format!("sized-lineage-{index}"),
    );
    spec.scope_id = scope_id.map(str::to_string);
    spec.payload.summary = format!("{index:04}{}", "s".repeat(summary_bytes - 4));
    spec
}

/// A project's page serves its rows on both sides of more decisions with no scope than the row cap, and reports
/// no truncation. Three rows are at most the rows a page's first chunk asks for, so the kernel reads the
/// project's commits and leaves those
/// decisions out. Once the project's rows can fill a page the kernel walks: its scope prefilter keeps a decision
/// with no scope for every project, the route's scope filter serves it to none, and a page whose chunk holds
/// more of those than the rows it asked for reads on.
#[tokio::test]
async fn a_read_continues_past_the_rows_its_scope_filter_drops() {
    use daemon::kernel_routes::read::MAX_READ_ROWS;

    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let older = daemon
        .commit(
            "older",
            vec![insert_decision(1), insert_decision(2)],
            vec![],
        )
        .await;
    assert_state(&older, "available", None);
    let dropped: Vec<i64> = (0..(MAX_READ_ROWS + 10) as i64).collect();
    for (batch, indexes) in dropped.chunks(256).enumerate() {
        let specs = indexes
            .iter()
            .map(|&index| sized_decision(index, None, 16))
            .collect();
        commit_admitted(&store, &format!("unscoped-{batch}"), specs);
    }
    let newest = daemon
        .commit("newest", vec![insert_decision(3)], vec![])
        .await;
    assert_state(&newest, "available", None);

    let read = daemon.read("explicit_search", None).await;
    assert_state(&read, "available", None);
    assert_eq!(
        served_order(&read),
        [
            "decision-object-3",
            "decision-object-1",
            "decision-object-2"
        ]
    );
    assert_eq!(read["truncated"], false);

    let snapshot = read["known_as_of"].as_i64().unwrap();
    let mut after_newest =
        read_request(&daemon.project, SESSION, "explicit_search", Some(snapshot));
    after_newest["before"] = json!({
        "created_commit_seq": read["rows"][0]["object"]["created_commit_seq"],
        "object_id": "decision-object-3",
    });
    let page = daemon.call(daemon.route, after_newest).await;
    assert_state(&page, "available", None);
    assert_eq!(
        served_order(&page),
        ["decision-object-1", "decision-object-2"]
    );
    assert_eq!(page["truncated"], false);

    // A read of named ids serves each row as the page serves it, decision included.
    let mut named = read_request(&daemon.project, SESSION, "explicit_search", Some(snapshot));
    named["object_ids"] = json!(["decision-object-2", "decision-object-3"]);
    let named = daemon.call(daemon.route, named).await;
    assert_state(&named, "available", None);
    assert_eq!(named["rows"], json!([read["rows"][0], read["rows"][2]]));
    // The kernel's chunk under the project's term holds the three rows alone: it read the project's commits.
    assert_eq!(
        project_chunk_ids(&daemon, None).await,
        [
            "decision-object-3",
            "decision-object-1",
            "decision-object-2"
        ]
    );

    // Eight more project rows than a page holds, newer than every row above: the project can now fill a page,
    // so its second page is read by the walk, past the decisions with no scope.
    let grown: Vec<i64> = (10..10 + (MAX_READ_ROWS + 8) as i64).collect();
    for (batch, indexes) in grown.chunks(256).enumerate() {
        let operations = indexes.iter().copied().map(insert_decision).collect();
        let response = daemon
            .commit(&format!("grown-{batch}"), operations, vec![])
            .await;
        assert_state(&response, "available", None);
    }
    let first = daemon.read("explicit_search", None).await;
    assert_state(&first, "available", None);
    assert_eq!(first["truncated"], true);
    let first_rows = first["rows"].as_array().unwrap();
    assert_eq!(first_rows.len(), MAX_READ_ROWS);
    let last = &first_rows[MAX_READ_ROWS - 1]["object"];
    let mut second = read_request(
        &daemon.project,
        SESSION,
        "explicit_search",
        first["known_as_of"].as_i64(),
    );
    second["before"] = json!({
        "created_commit_seq": last["created_commit_seq"],
        "object_id": last["object_id"],
    });
    let second = daemon.call(daemon.route, second).await;
    assert_state(&second, "available", None);
    let served = served_order(&second);
    assert_eq!(served.len(), 8 + 3);
    assert_eq!(
        served[8..],
        [
            "decision-object-3",
            "decision-object-1",
            "decision-object-2"
        ]
    );
    assert_eq!(second["truncated"], false);
    // The second page's chunk holds decisions with no scope: the kernel walked.
    let after = (
        last["created_commit_seq"].as_i64().unwrap(),
        last["object_id"].as_str().unwrap(),
    );
    assert!(
        project_chunk_ids(&daemon, Some(after))
            .await
            .iter()
            .any(|id| id.starts_with("store-decision-object-"))
    );
    daemon.handler.shutdown().await.unwrap();
}

/// The object ids of the kernel's first chunk of the project's page after `after`, read at the tip under the
/// project's term with the bound of a page's first chunk, as the route reads it.
async fn project_chunk_ids(daemon: &Daemon, after: Option<(i64, &str)>) -> Vec<String> {
    use daemon::kernel_routes::read::MAX_READ_ROWS;
    use kernel::{Dimension, ScopeTermFilter, ServingPosition, Surface};

    let store = daemon.store();
    let terms = store.scope_terms(&daemon.project_scope_id().await).unwrap();
    let value = terms[0].exact_value.clone().unwrap();
    store
        .visible_chunk_as_of_in_scope(
            Surface::ExplicitSearch,
            store.tip().unwrap(),
            after.map(|(created_commit_seq, object_id)| ServingPosition {
                created_commit_seq,
                object_id,
            }),
            MAX_READ_ROWS + 1,
            u64::MAX,
            Some(ScopeTermFilter {
                dimension: Dimension::Project,
                value: &value,
            }),
            None,
            None,
        )
        .unwrap()
        .rows
        .into_iter()
        .map(|entry| entry.row.object.object_id)
        .collect()
}

/// Writes, in a commit of its own, a scope with one `branch` term and no project term, and one decision under it.
fn commit_branch_scoped_decision(store: &kernel::KernelStore, index: i64) {
    store
        .commit(intent("branch-scope"), |envelope| {
            envelope.insert_scope(ScopeSpec {
                scope_id: "scope-branch".to_string(),
                object_id: "scope-branch".to_string(),
                domain_id: DOMAIN.to_string(),
                source_kind: "fixture".to_string(),
                source_id: "scope-branch".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
                terms: vec![ScopeTermSpec {
                    dimension: "branch".to_string(),
                    operator: "set".to_string(),
                    set_values: Some(vec!["main".to_string()]),
                    ..ScopeTermSpec::default()
                }],
            })?;
            envelope.insert_decision(store_decision(index, "scope-branch", "branch-lineage"))?;
            envelope.record_admission(admission(
                &format!("store-decision-object-{index}"),
                EventKind::Other,
                None,
                (SourceClass::ExplicitUser, TaintClass::UserExplicit),
            ))?;
            Ok(String::new())
        })
        .unwrap();
}

/// The project's rows 1 and 2, then another writer's decision 9 under a scope with no project term in a commit
/// of its own, then the project's row 3. The project's rows are at most the rows a page's first chunk asks for,
/// so the kernel reads the
/// project's commits, and its chunk leaves decision 9 out.
async fn project_beside_a_branch_scoped_decision() -> Daemon {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let older = daemon
        .commit(
            "older",
            vec![insert_decision(1), insert_decision(2)],
            vec![],
        )
        .await;
    assert_state(&older, "available", None);
    commit_branch_scoped_decision(&store, 9);
    let newest = daemon
        .commit("newest", vec![insert_decision(3)], vec![])
        .await;
    assert_state(&newest, "available", None);
    assert_eq!(
        project_chunk_ids(&daemon, None).await,
        [
            "decision-object-3",
            "decision-object-1",
            "decision-object-2"
        ]
    );
    daemon
}

/// A decision under another writer's scope that has no project term, in a commit that holds no row of the
/// project, whose stored `branch` set is no JSON: the project's page is served, since the kernel reads the
/// project's commits and never returns that decision. The route fails a read that meets the decision, as a read
/// of its id shows; a walk of every commit meets it, and the base tree, which walks, answers `unavailable`.
#[tokio::test]
async fn another_writers_undecodable_scope_leaves_the_projects_page_served() {
    let daemon = project_beside_a_branch_scoped_decision().await;
    let read_damaged_row = || async {
        let mut named = read_request(&daemon.project, SESSION, "explicit_search", None);
        named["object_ids"] = json!(["store-decision-object-9"]);
        daemon.call(daemon.route, named).await
    };
    // Undamaged, the row's scope names no project, so a read of its id serves nothing.
    let undamaged = read_damaged_row().await;
    assert_state(&undamaged, "available", None);
    assert_eq!(undamaged["rows"], json!([]));
    let changed = core_connection(&daemon)
        .execute(
            "UPDATE scope_term SET set_values=CAST('not json' AS BLOB) WHERE scope_id='scope-branch'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    assert!(matches!(
        daemon.store().scope_terms("scope-branch"),
        Err(kernel::KernelError::CorruptCanonicalRow)
    ));

    let read = daemon.read("explicit_search", None).await;
    assert_state(&read, "available", None);
    assert_eq!(
        served_order(&read),
        [
            "decision-object-3",
            "decision-object-1",
            "decision-object-2"
        ]
    );
    assert_eq!(read["truncated"], false);
    // A page that starts after a cursor also chooses its form by the rule, and so is served.
    let mut after_newest = read_request(
        &daemon.project,
        SESSION,
        "explicit_search",
        read["known_as_of"].as_i64(),
    );
    after_newest["before"] = json!({
        "created_commit_seq": read["rows"][0]["object"]["created_commit_seq"],
        "object_id": "decision-object-3",
    });
    let page = daemon.call(daemon.route, after_newest).await;
    assert_state(&page, "available", None);
    assert_eq!(
        served_order(&page),
        ["decision-object-1", "decision-object-2"]
    );
    let named = read_damaged_row().await;
    assert_state(&named, "unavailable", Some("store_unsupported"));
    daemon.handler.shutdown().await.unwrap();
}

/// The defect of [`another_writers_undecodable_scope_leaves_the_projects_page_served`] in the project's own
/// scope, a second term whose stored `branch` set is no JSON, fails the project's page closed, read by the
/// project's commits on the same store.
#[tokio::test]
async fn an_undecodable_term_of_the_projects_own_scope_fails_its_page() {
    let daemon = project_beside_a_branch_scoped_decision().await;
    let scope_id = daemon.project_scope_id().await;
    add_undecodable_branch_term(&daemon, &scope_id);

    let read = daemon.read("explicit_search", None).await;
    assert_state(&read, "unavailable", Some("store_unsupported"));
    assert!(read.get("rows").is_none(), "{read}");
    daemon.handler.shutdown().await.unwrap();
}

/// The project's own scope with a term whose stored dimension is not UTF-8 fails the project's page closed. The
/// read by the scope's commits cannot find the scope's rows by that term, so without the route's check of the
/// project's own scope the page would answer `available` with the row of the alternate scope that also names the
/// project; a check that ran only for an empty page would serve that row as well.
#[tokio::test]
async fn an_undecodable_dimension_of_the_projects_own_scope_fails_its_page() {
    let daemon = project_beside_a_branch_scoped_decision().await;
    let scope_id = daemon.project_scope_id().await;
    commit_alias_scoped_decision(&daemon, 20);
    let healthy = daemon.read("explicit_search", None).await;
    assert_state(&healthy, "available", None);
    assert_eq!(
        served_order(&healthy),
        [
            "store-decision-object-20",
            "decision-object-3",
            "decision-object-1",
            "decision-object-2"
        ]
    );
    let changed = core_connection(&daemon)
        .execute(
            "UPDATE scope_term SET dimension=CAST(x'70726f6a656374ff' AS TEXT)
             WHERE scope_id=?1 AND dimension='project'",
            [&scope_id],
        )
        .unwrap();
    assert_eq!(changed, 1);

    let read = daemon.read("explicit_search", None).await;
    assert_state(&read, "unavailable", Some("store_unavailable"));
    assert!(read.get("rows").is_none(), "{read}");
    daemon.handler.shutdown().await.unwrap();
}

/// Adds to the scope `scope_id` a `branch` term whose stored set is no JSON, so its terms no longer load.
fn add_undecodable_branch_term(daemon: &Daemon, scope_id: &str) {
    core_connection(daemon)
        .execute(
            "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,set_values)
             VALUES(?1,(SELECT MAX(ordinal)+1 FROM scope_term WHERE scope_id=?1),'branch','set',
                    CAST('not json' AS BLOB))",
            [scope_id],
        )
        .unwrap();
    assert!(matches!(
        daemon.store().scope_terms(scope_id),
        Err(kernel::KernelError::CorruptCanonicalRow)
    ));
}

/// Writes, in a commit of its own, the scope `scope-alias`, which names the project by its digest under an id
/// that is not the project's own, and the admitted decision `store-decision-object-{index}` under it.
fn commit_alias_scoped_decision(daemon: &Daemon, index: i64) {
    let root = daemon.project.canonicalize().unwrap();
    daemon
        .store()
        .commit(intent("alias-scope"), |envelope| {
            envelope.insert_scope(project_scope_spec(
                "scope-alias",
                &sha256_hex(root.to_string_lossy().as_bytes()),
            ))?;
            Ok(String::new())
        })
        .unwrap();
    commit_admitted(
        &daemon.store(),
        "alias-row",
        vec![store_decision(index, "scope-alias", "alias-lineage")],
    );
}

/// The project's own scope belongs to a page from the commit that created it. A page pinned before that commit
/// serves the row of an alternate scope that names the project, though the own scope is damaged at the tip; a
/// page at or after that commit fails, also a page past the own scope's one row that holds none of its rows.
#[tokio::test]
async fn the_projects_own_scope_counts_from_the_commit_that_created_it() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    commit_alias_scoped_decision(&daemon, 1);
    let before = daemon.tip();
    let created = daemon.commit("own", vec![insert_decision(1)], vec![]).await;
    assert_state(&created, "available", None);
    let own = daemon.read("explicit_search", None).await;
    assert_eq!(
        served_order(&own),
        ["decision-object-1", "store-decision-object-1"]
    );
    let own_row = &own["rows"][0];
    let scope_id = own_row["scope_id"].as_str().unwrap().to_string();
    let created_at = own_row["object"]["created_commit_seq"].as_i64().unwrap();
    assert!(created_at > before);
    add_undecodable_branch_term(&daemon, &scope_id);

    let pinned = daemon.read("explicit_search", Some(before)).await;
    assert_state(&pinned, "available", None);
    assert_eq!(served_order(&pinned), ["store-decision-object-1"]);
    for as_of in [Some(created_at), None] {
        let read = daemon.read("explicit_search", as_of).await;
        assert_state(&read, "unavailable", Some("store_unsupported"));
        assert!(read.get("rows").is_none(), "{read}");
    }
    let mut past_own = read_request(
        &daemon.project,
        SESSION,
        "explicit_search",
        Some(created_at),
    );
    past_own["before"] = json!({
        "created_commit_seq": created_at,
        "object_id": "decision-object-1",
    });
    let page = daemon.call(daemon.route, past_own).await;
    assert_state(&page, "unavailable", Some("store_unsupported"));
    daemon.handler.shutdown().await.unwrap();
}

/// A project term of the project's own scope that loads as stored but is no canonical term, an `exact` term with
/// no value, fails the project's page closed. The kernel's match of the stored project term in its chunk query finds
/// no value in that term, so the scope matches no project and no chunk of the page holds its row: without the check's
/// canonical decode the page would answer `available` with no rows.
#[tokio::test]
async fn a_project_term_of_the_projects_own_scope_that_is_not_canonical_fails_its_page() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let created = daemon.commit("own", vec![insert_decision(1)], vec![]).await;
    assert_state(&created, "available", None);
    let scope_id = daemon.project_scope_id().await;
    let changed = core_connection(&daemon)
        .execute(
            "UPDATE scope_term SET exact_value=NULL WHERE scope_id=?1 AND dimension='project'",
            [&scope_id],
        )
        .unwrap();
    assert_eq!(changed, 1);
    assert!(daemon.store().scope_terms(&scope_id).is_ok());

    let read = daemon.read("explicit_search", None).await;
    assert_state(&read, "unavailable", Some("store_unsupported"));
    assert!(read.get("rows").is_none(), "{read}");
    daemon.handler.shutdown().await.unwrap();
}

/// A damaged own scope fails a page that the kernel reads by the walk, also a page past every row of that scope.
/// The project's six rows outnumber the store's other rows, so the walk serves the project; another writer's later
/// commit puts the page's snapshot past the commit of the cursor. The route's first chunk of a cursor page past the
/// project's rows walks and the page holds the alternate scope's row alone, before the damage and, once the own scope
/// holds a `branch` term that loads as stored and is no canonical term, an empty set, refuses.
#[tokio::test]
async fn a_walked_page_past_every_row_of_a_damaged_own_scope_refuses() {
    use daemon::kernel_routes::read::{MAX_READ_ROW_BYTES, MAX_READ_ROWS};

    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    commit_alias_scoped_decision(&daemon, 1);
    let created = daemon
        .commit("own", (1..=6).map(insert_decision).collect(), vec![])
        .await;
    assert_state(&created, "available", None);
    commit_branch_scoped_decision(&store, 9);
    let first = daemon.read("explicit_search", None).await;
    assert_eq!(served_order(&first).len(), 7);
    let last_own = first["rows"][5].clone();
    let scope_id = last_own["scope_id"].as_str().unwrap().to_string();
    assert_eq!(last_own["object"]["object_id"], "decision-object-6");
    let position = (
        last_own["object"]["created_commit_seq"].as_i64().unwrap(),
        "decision-object-6",
    );
    let snapshot = first["known_as_of"].as_i64().unwrap();
    assert!(snapshot > position.0, "{snapshot} {position:?}");
    let value = store.scope_terms(&scope_id).unwrap()[0]
        .exact_value
        .clone()
        .unwrap();
    // The first chunk of the cursor page as the route reads it: at the page's snapshot, after the cursor, with the
    // bounds of a first chunk, no form passed and the project's own scope to check.
    let chunk = store
        .visible_chunk_as_of_in_scope(
            kernel::Surface::ExplicitSearch,
            snapshot,
            Some(kernel::ServingPosition {
                created_commit_seq: position.0,
                object_id: position.1,
            }),
            MAX_READ_ROWS + 1,
            MAX_READ_ROW_BYTES as u64,
            Some(kernel::ScopeTermFilter {
                dimension: kernel::Dimension::Project,
                value: &value,
            }),
            None,
            Some(&scope_id),
        )
        .unwrap();
    assert!(!chunk.scope_commits);
    let past_own = || {
        let mut request = read_request(&daemon.project, SESSION, "explicit_search", Some(snapshot));
        request["before"] = json!({
            "created_commit_seq": position.0,
            "object_id": position.1,
        });
        daemon.call(daemon.route, request)
    };
    let healthy = past_own().await;
    assert_state(&healthy, "available", None);
    assert_eq!(served_order(&healthy), ["store-decision-object-1"]);

    core_connection(&daemon)
        .execute(
            "INSERT INTO scope_term(scope_id,ordinal,dimension,operator,set_values)
             VALUES(?1,(SELECT MAX(ordinal)+1 FROM scope_term WHERE scope_id=?1),'branch','set',
                    CAST('[]' AS BLOB))",
            [&scope_id],
        )
        .unwrap();
    let terms = store.scope_terms(&scope_id).unwrap();
    assert!(kernel::CanonicalScope::from_term_specs(&terms).is_err());
    let refused = past_own().await;
    assert_state(&refused, "unavailable", Some("store_unsupported"));
    assert!(refused.get("rows").is_none(), "{refused}");
    daemon.handler.shutdown().await.unwrap();
}

/// The project's page beside a scope at the project's reserved id that names another project and holds a
/// `branch` term, and an alternate scope that names the project with one admitted decision. `damage` runs on the
/// reserved scope's stored terms, with that scope's id as its one parameter, before the read.
async fn page_beside_a_foreign_scope_at_the_reserved_id(damage: &str) -> Value {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let root = daemon.project.canonicalize().unwrap();
    let reserved = format!("project:{}", sha256_hex(root.to_string_lossy().as_bytes()));
    store
        .commit(intent("squat"), |envelope| {
            let mut spec = project_scope_spec(&reserved, &sha256_hex(b"another-project"));
            spec.terms.push(ScopeTermSpec {
                dimension: "branch".to_string(),
                operator: "set".to_string(),
                set_values: Some(vec!["main".to_string()]),
                ..ScopeTermSpec::default()
            });
            envelope.insert_scope(spec)?;
            Ok(String::new())
        })
        .unwrap();
    commit_alias_scoped_decision(&daemon, 1);
    let changed = core_connection(&daemon)
        .execute(damage, [&reserved])
        .unwrap();
    assert_eq!(changed, 1);
    let read = daemon.read("explicit_search", None).await;
    daemon.handler.shutdown().await.unwrap();
    read
}

/// A scope at the project's reserved id whose readable project term names another project is that project's,
/// so a damaged term of it off the project dimension leaves the project's page served. A stored project term that
/// does not load (its payload is not UTF-8) names no project for certain, and fails the page.
#[tokio::test]
async fn a_scope_at_the_reserved_id_that_names_another_project_is_no_part_of_the_page() {
    let off_project = page_beside_a_foreign_scope_at_the_reserved_id(
        "UPDATE scope_term SET set_values=CAST('not json' AS BLOB)
         WHERE scope_id=?1 AND dimension='branch'",
    )
    .await;
    assert_state(&off_project, "available", None);
    assert_eq!(served_order(&off_project), ["store-decision-object-1"]);

    let on_project = page_beside_a_foreign_scope_at_the_reserved_id(
        "UPDATE scope_term SET payload=x'ff' WHERE scope_id=?1 AND dimension='project'",
    )
    .await;
    assert_state(&on_project, "unavailable", Some("store_unsupported"));
    assert!(on_project.get("rows").is_none(), "{on_project}");
}

#[tokio::test]
async fn another_writers_undecodable_scope_in_a_listed_commit_leaves_the_page_served() {
    let daemon = project_beside_a_branch_scoped_decision().await;
    let store = daemon.store();
    let project_scope = daemon.project_scope_id().await;
    let value = store.scope_terms(&project_scope).unwrap()[0]
        .exact_value
        .clone()
        .unwrap();
    commit_range_scope(&store, &value);
    commit_admitted(
        &store,
        "beside-a-range",
        vec![
            store_decision(10, "scope-elsewhere", "lineage-10"),
            store_decision(11, "scope-branch", "lineage-11"),
        ],
    );
    commit_admitted(
        &store,
        "beside-the-project",
        vec![
            store_decision(12, &project_scope, "lineage-12"),
            store_decision(13, "scope-branch", "lineage-13"),
        ],
    );
    // The kernel lists the commit of the range scope's row 10, and leaves the `branch` rows 11 and 13 out.
    assert_eq!(
        project_chunk_ids(&daemon, None).await,
        [
            "store-decision-object-12",
            "store-decision-object-10",
            "decision-object-3",
            "decision-object-1",
            "decision-object-2"
        ]
    );
    let changed = core_connection(&daemon)
        .execute(
            "UPDATE scope_term SET set_values=CAST('not json' AS BLOB) WHERE scope_id='scope-branch'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);

    let read = daemon.read("explicit_search", None).await;
    assert_state(&read, "available", None);
    assert_eq!(
        served_order(&read),
        [
            "store-decision-object-12",
            "decision-object-3",
            "decision-object-1",
            "decision-object-2"
        ]
    );
    daemon.handler.shutdown().await.unwrap();
}

fn commit_range_scope(store: &kernel::KernelStore, value: &str) {
    store
        .commit(intent("range-scope"), |envelope| {
            envelope.insert_scope(ScopeSpec {
                scope_id: "scope-elsewhere".to_string(),
                object_id: "scope-elsewhere".to_string(),
                domain_id: DOMAIN.to_string(),
                source_kind: "fixture".to_string(),
                source_id: "scope-elsewhere".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
                terms: vec![ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "range".to_string(),
                    range_start: Some(format!("{value}~")),
                    ..ScopeTermSpec::default()
                }],
            })?;
            Ok(String::new())
        })
        .unwrap();
}

/// A project read by its commits whose first chunk its payload budget ends, beside another writer's undecodable
/// scope in a commit that holds no project row: its continuation is read by the commits too, so the page is
/// served whole; the same defect in the project's own scope fails the page.
#[tokio::test]
async fn a_page_read_by_its_commits_reads_them_past_a_chunk_its_budget_ends() {
    const NEWER: i64 = 4093;
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let older = daemon
        .commit("older", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&older, "available", None);
    let project_scope = daemon.project_scope_id().await;
    let value = store.scope_terms(&project_scope).unwrap()[0]
        .exact_value
        .clone()
        .unwrap();
    commit_branch_scoped_decision(&store, 9);
    commit_range_scope(&store, &value);
    let unscoped: Vec<i64> = (100..4400).collect();
    for (batch, indexes) in unscoped.chunks(256).enumerate() {
        let specs = indexes
            .iter()
            .map(|&index| sized_decision(index, None, 16))
            .collect();
        commit_admitted(&store, &format!("unscoped-{batch}"), specs);
    }
    let large = (20_000..20_020)
        .map(|index| sized_decision(index, Some("scope-elsewhere"), 480 * 1024))
        .collect();
    commit_admitted(&store, "large-range", large);
    let newer: Vec<i64> = (10..10 + NEWER).collect();
    for (batch, indexes) in newer.chunks(256).enumerate() {
        let operations = indexes.iter().copied().map(insert_decision).collect();
        let response = daemon
            .commit(&format!("newer-{batch}"), operations, vec![])
            .await;
        assert_state(&response, "available", None);
    }
    let chunk = store
        .visible_chunk_as_of_in_scope(
            kernel::Surface::ExplicitSearch,
            store.tip().unwrap(),
            None,
            daemon::kernel_routes::read::MAX_READ_ROWS + 1,
            daemon::kernel_routes::read::MAX_READ_ROW_BYTES as u64,
            Some(kernel::ScopeTermFilter {
                dimension: kernel::Dimension::Project,
                value: &value,
            }),
            None,
            None,
        )
        .unwrap();
    assert!(chunk.scope_commits);
    assert!(!chunk.exhausted);
    assert_eq!(chunk.rows.len(), NEWER as usize + 20);
    // The premise of the page below: at the continuation's bounds the rule alone would walk, and the form the
    // route passes on reads by the commits.
    let last = &chunk.rows.last().unwrap().row.object;
    let continuation = |form: Option<bool>| {
        store
            .visible_chunk_as_of_in_scope(
                kernel::Surface::ExplicitSearch,
                store.tip().unwrap(),
                Some(kernel::ServingPosition {
                    created_commit_seq: last.created_commit_seq,
                    object_id: &last.object_id,
                }),
                daemon::kernel_routes::read::MAX_READ_ROWS + 1 - NEWER as usize,
                u64::MAX,
                Some(kernel::ScopeTermFilter {
                    dimension: kernel::Dimension::Project,
                    value: &value,
                }),
                form,
                None,
            )
            .unwrap()
            .scope_commits
    };
    assert!(!continuation(None));
    assert!(continuation(Some(true)));
    // The page is read at the first chunk's snapshot after the oldest project row is retired at the tip, so a
    // later chunk read at the tip instead would leave that row out.
    let snapshot = chunk.known_as_of;
    let retired = daemon
        .commit(
            "retire-oldest",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-1"})],
            vec![token("decision-object-1", snapshot)],
        )
        .await;
    assert_state(&retired, "available", None);
    let changed = core_connection(&daemon)
        .execute(
            "UPDATE scope_term SET set_values=CAST('not json' AS BLOB) WHERE scope_id='scope-branch'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);

    let read = daemon.read("explicit_search", Some(snapshot)).await;
    assert_state(&read, "available", None);
    assert_eq!(read["known_as_of"], snapshot);
    assert_eq!(read["tip"], daemon.tip());
    assert_eq!(read["truncated"], false);
    let served = served_order(&read);
    // The newer rows in serving order, newest commit first and each commit's rows by object id, then the oldest.
    let mut expected: Vec<String> = Vec::new();
    for batch in newer.chunks(256).rev() {
        let mut ids: Vec<String> = batch
            .iter()
            .map(|index| format!("decision-object-{index}"))
            .collect();
        ids.sort();
        expected.extend(ids);
    }
    expected.push("decision-object-1".to_string());
    assert_eq!(served, expected);

    add_undecodable_branch_term(&daemon, &project_scope);
    let read = daemon.read("explicit_search", None).await;
    assert_state(&read, "unavailable", Some("store_unsupported"));
    daemon.handler.shutdown().await.unwrap();
}

/// A page serves each decision object with its decision text when the kernel's chunk carried the row's size alone:
/// a payload over the chunk's inline size, and a row the chunk read after its payload budget was spent. One commit
/// holds more payload than the byte budget, so the page ends inside it and serves that commit's first rows in
/// object-id order.
#[tokio::test]
async fn a_page_serves_the_decisions_its_chunk_carried_by_size_alone() {
    use daemon::kernel_routes::read::MAX_READ_ROW_BYTES;

    for (name, first, count, summary_bytes) in [
        ("large", 1000_i64, 20_i64, 480 * 1024_usize),
        ("inline", 2000, 200, 60 * 1024),
    ] {
        let daemon = Daemon::start().await;
        let store = daemon.store();
        seed_domain(&store);
        let seeded = daemon
            .commit("seed", vec![insert_decision(1)], vec![])
            .await;
        assert_state(&seeded, "available", None);
        let scope_id = daemon.project_scope_id().await;
        let specs = (first..first + count)
            .map(|index| sized_decision(index, Some(&scope_id), summary_bytes))
            .collect();
        commit_admitted(&store, name, specs);

        let read = daemon.read("explicit_search", None).await;
        assert_state(&read, "available", None);
        assert_eq!(read["truncated"], true, "{name}");
        let rows = read["rows"].as_array().unwrap();
        // Every row of the commit encodes to the same length, so the byte budget, which charges each row one
        // separator byte, fixes how many the page holds.
        let row_bytes = serde_json::to_vec(&rows[0]).unwrap().len();
        let fitting = MAX_READ_ROW_BYTES / (row_bytes + 1);
        assert!(
            fitting > 1 && (fitting as i64) < count,
            "{name}: {fitting} of {count} rows fit"
        );
        let expected: Vec<String> = (first..first + fitting as i64)
            .map(|index| format!("store-decision-object-{index}"))
            .collect();
        assert_eq!(served_order(&read), expected, "{name}");
        for (row, index) in rows.iter().zip(first..) {
            let summary = row["decision"]["payload"]["summary"].as_str();
            assert_eq!(
                summary.map(|summary| (&summary[..4], summary.len())),
                Some((format!("{index:04}").as_str(), summary_bytes)),
                "{name}: row {index}"
            );
        }
        daemon.handler.shutdown().await.unwrap();
    }
}

/// A surface of exactly the row cap is served whole with no truncation, and one row more is served as the newest
/// rows of the cap with truncation, when the row past the cap is alone in the oldest commit.
#[tokio::test]
async fn the_row_cap_serves_a_surface_of_its_size_whole_and_flags_one_row_more() {
    use daemon::kernel_routes::read::MAX_READ_ROWS;

    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let oldest = daemon
        .commit("oldest", vec![insert_decision(0)], vec![])
        .await;
    assert_state(&oldest, "available", None);
    let mut index = 1_i64;
    for batch in 0..MAX_READ_ROWS / 256 {
        let operations: Vec<Value> = (0..256)
            .map(|offset| insert_decision(index + offset))
            .collect();
        index += 256;
        let response = daemon
            .commit(&format!("bulk-{batch}"), operations, vec![])
            .await;
        assert_state(&response, "available", None);
    }

    let over = daemon.read("explicit_search", None).await;
    assert_state(&over, "available", None);
    assert_eq!(over["rows"].as_array().unwrap().len(), MAX_READ_ROWS);
    assert_eq!(over["truncated"], true);
    assert!(!object_ids(&over).contains(&"decision-object-0".to_string()));

    let snapshot = over["known_as_of"].as_i64().unwrap();
    let retired = daemon
        .commit(
            "retire-oldest",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-0"})],
            vec![token("decision-object-0", snapshot)],
        )
        .await;
    assert_state(&retired, "available", None);
    let exact = daemon.read("explicit_search", None).await;
    assert_state(&exact, "available", None);
    assert_eq!(exact["rows"].as_array().unwrap().len(), MAX_READ_ROWS);
    assert_eq!(exact["truncated"], false);
    assert_eq!(served_order(&exact), served_order(&over));
    daemon.handler.shutdown().await.unwrap();
}

/// A visible decision object whose decision row is not live at the snapshot fails the read closed: the route
/// answers `store_unsupported` and serves no row with a null decision. A snapshot at which the decision row is
/// live serves the object with its decision.
#[tokio::test]
async fn a_read_fails_closed_for_a_decision_object_without_a_live_decision_row() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    for index in 1..=3 {
        let response = daemon
            .commit(
                &format!("decision-{index}"),
                vec![insert_decision(index)],
                vec![],
            )
            .await;
        assert_state(&response, "available", None);
    }
    let tip = daemon.tip();
    // The registry row stays live; only the decision row ends at the tip, as a damaged store could hold it.
    core_connection(&daemon)
        .execute(
            "UPDATE decisions SET invalidated_commit_seq=?1 WHERE object_id='decision-object-1'",
            [tip],
        )
        .unwrap();

    let broken = daemon.read("explicit_search", None).await;
    assert_state(&broken, "unavailable", Some("store_unsupported"));
    assert!(broken.get("rows").is_none(), "{broken}");

    let before = daemon.read("explicit_search", Some(tip - 1)).await;
    assert_state(&before, "available", None);
    let first = before["rows"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["object"]["object_id"] == "decision-object-1")
        .expect("the object is visible before its decision row ends");
    assert_eq!(first["decision"]["payload"]["summary"], "decision 1");
    daemon.handler.shutdown().await.unwrap();
}

/// A page serves the kernel's own payload text with its escapes and multi-byte characters intact. A payload stored
/// in any other layout is decoded by id: valid JSON for a decision payload serves the same summary and rationale a
/// read of the named object serves, and text that is no decision payload fails the read closed.
#[tokio::test]
async fn a_page_decodes_a_payload_stored_in_another_layout_and_refuses_one_that_is_no_payload() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    // Text with a quote, a backslash, control bytes, and multi-byte characters takes the stored path.
    let escaped = "quote \" slash \\ tab \t line \n bell \u{7} é \u{1F600}";
    let seeded = daemon
        .commit(
            "seed",
            vec![insert_decision(1), insert_decision_with_summary(2, escaped)],
            vec![],
        )
        .await;
    assert_state(&seeded, "available", None);
    let connection = core_connection(&daemon);
    let stored: Vec<u8> = connection
        .query_row(
            "SELECT decision_payload FROM decisions WHERE object_id='decision-object-1'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(
        String::from_utf8(stored).unwrap(),
        r#"{"summary":"decision 1","rationale":"because 1"}"#
    );
    let store_payload = |payload: &[u8]| {
        connection
            .execute(
                "UPDATE decisions SET decision_payload=?1 WHERE object_id='decision-object-1'",
                [payload],
            )
            .unwrap();
    };
    let payloads = |read: &Value| -> Vec<Value> {
        read["rows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|row| row["decision"]["payload"].clone())
            .collect()
    };
    let named = || {
        let mut named = read_request(&daemon.project, SESSION, "explicit_search", None);
        named["object_ids"] = json!(["decision-object-1"]);
        daemon.call(daemon.route, named)
    };

    let page = daemon.read("explicit_search", None).await;
    assert_state(&page, "available", None);
    assert_eq!(
        payloads(&page),
        [
            json!({"summary": "decision 1", "rationale": "because 1"}),
            json!({"summary": escaped, "rationale": "because 2"}),
        ]
    );

    for (payload, summary, rationale) in [
        (
            &br#"{ "rationale": "r\u0041\/\n", "summary": "s \ud83d\ude00", "extra": [1] }"#[..],
            "s \u{1F600}",
            "rA/\n",
        ),
        (br#"{"rationale":"r","summary":"s"}"#, "s", "r"),
        (br#"{"summary":"\u0073","rationale":"r"}"#, "s", "r"),
        (br#"{"summary":"s","rationale":"r"} "#, "s", "r"),
        (br#"{"summary":"s","rationale":"r","extra":1}"#, "s", "r"),
    ] {
        store_payload(payload);
        let text = String::from_utf8_lossy(payload);
        let page = daemon.read("explicit_search", None).await;
        assert_state(&page, "available", None);
        let decoded = json!({"summary": summary, "rationale": rationale});
        assert_eq!(payloads(&page)[0], decoded, "{text}");
        assert_eq!(page["rows"][0], named().await["rows"][0], "{text}");
    }

    for payload in [
        &br#"{}"#[..],
        br#"{"summarx":"s","rationale":"r"}"#,
        br#"{"summary":"s","rationalx":"r"}"#,
        br#"{"summary":"s","rationale":7}"#,
        br#"{"summary":"s","rationale":"r""#,
        b"{\"summary\":\"\xff\",\"rationale\":\"r\"}",
    ] {
        store_payload(payload);
        let text = String::from_utf8_lossy(payload);
        let page = daemon.read("explicit_search", None).await;
        assert_state(&page, "unavailable", Some("store_unsupported"));
        assert!(page.get("rows").is_none(), "{text}: {page}");
        assert_state(&named().await, "unavailable", Some("store_unsupported"));
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A page that fills at the end of a chunk reads on to learn whether a row follows it. The rows after the full
/// page are ones the scope filter drops, so only a later chunk holds the row that decides `truncated`: with that
/// row the read reports truncation, and without it the same page reports none. A retired project row makes the
/// project's stored rows more than a first chunk asks for, so the page is read by the walk, and the kernel's first
/// chunk is checked to end short of the deciding row. Both pages are the seeded project rows in serving order, and
/// a row of no project that only a later chunk of the walk reaches, once damaged, fails the page.
#[tokio::test]
async fn a_full_page_reads_later_chunks_to_decide_truncation() {
    use daemon::kernel_routes::read::MAX_READ_ROWS;

    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let oldest = daemon
        .commit("oldest", vec![insert_decision(0)], vec![])
        .await;
    assert_state(&oldest, "available", None);
    let scope_id = daemon.project_scope_id().await;
    // Rows of no project sit between the oldest project row and the rest in two commits. The larger one holds more
    // rows than a chunk asks for, so the chunk that fills the page ends with it, short of the surface's end.
    for (name, indexes) in [
        ("unscoped-oldest", 0..50),
        ("unscoped-older", 100..100 + MAX_READ_ROWS as i64),
    ] {
        let specs = indexes
            .map(|index| sized_decision(index, None, 16))
            .collect();
        commit_admitted(&store, name, specs);
    }
    let next = daemon
        .commit("next", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&next, "available", None);
    // The newest commit holds one project row fewer than the cap and rows of no project beside them, so the
    // first chunk ends with the page one row short.
    let newest = (10_000..10_000 + MAX_READ_ROWS as i64 - 1)
        .map(|index| sized_decision(index, Some(&scope_id), 16))
        .chain((20_000..20_010).map(|index| sized_decision(index, None, 16)))
        .collect();
    commit_admitted(&store, "newest", newest);
    // One more project row, retired before the reads, makes the project's stored rows one more than a page's first
    // chunk asks for, so the page is read by the walk: its first chunk ends with the newest commit and its rows
    // of no project, short of the page's end, and only a later chunk holds the row that decides `truncated`.
    let sentinel = daemon
        .commit("sentinel", vec![insert_decision(2)], vec![])
        .await;
    assert_state(&sentinel, "available", None);
    let retired = daemon
        .commit(
            "retire-sentinel",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-2"})],
            vec![token("decision-object-2", daemon.tip())],
        )
        .await;
    assert_state(&retired, "available", None);
    let value = store.scope_terms(&scope_id).unwrap()[0]
        .exact_value
        .clone()
        .unwrap();
    let first = store
        .visible_chunk_as_of_in_scope(
            kernel::Surface::ExplicitSearch,
            store.tip().unwrap(),
            None,
            MAX_READ_ROWS + 1,
            daemon::kernel_routes::read::MAX_READ_ROW_BYTES as u64,
            Some(kernel::ScopeTermFilter {
                dimension: kernel::Dimension::Project,
                value: &value,
            }),
            None,
            None,
        )
        .unwrap();
    assert!(!first.scope_commits);
    assert!(!first.exhausted);
    assert!(!first.rows.iter().any(|entry| {
        ["decision-object-0", "store-decision-object-0"]
            .contains(&entry.row.object.object_id.as_str())
    }));
    // The page: the newest commit's project rows by object id, then the project row of the commit `next`.
    let mut expected: Vec<String> = (10_000..10_000 + MAX_READ_ROWS as i64 - 1)
        .map(|index| format!("store-decision-object-{index}"))
        .collect();
    expected.sort();
    expected.push("decision-object-1".to_string());

    let over = daemon.read("explicit_search", None).await;
    assert_state(&over, "available", None);
    assert_eq!(served_order(&over), expected);
    assert_eq!(over["truncated"], true);

    let snapshot = over["known_as_of"].as_i64().unwrap();
    let retired = daemon
        .commit(
            "retire-oldest",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-0"})],
            vec![token("decision-object-0", snapshot)],
        )
        .await;
    assert_state(&retired, "available", None);
    let exact = daemon.read("explicit_search", None).await;
    assert_state(&exact, "available", None);
    assert_eq!(served_order(&exact), expected);
    assert_eq!(exact["truncated"], false);

    // A row of no project in the commit `unscoped-oldest`, which only a later chunk of the walk reaches, whose
    // stored decision kind is not UTF-8: the page that walks on to decide `truncated` fails on it.
    let changed = core_connection(&daemon)
        .execute(
            "UPDATE decisions SET decision_kind=CAST(x'ff' AS TEXT)
             WHERE object_id='store-decision-object-0'",
            [],
        )
        .unwrap();
    assert_eq!(changed, 1);
    let damaged = daemon.read("explicit_search", None).await;
    assert_state(&damaged, "unavailable", Some("store_unavailable"));
    assert!(damaged.get("rows").is_none(), "{damaged}");
    daemon.handler.shutdown().await.unwrap();
}

/// A gated read and the health block are judged by the consumers a search serves from. On a host with no search lifecycle owner the claim consumer serves review selection alone: while it trails the tip past the age threshold, a read beside a caught-up serving consumer is available, a read with no serving consumer answers as a host with no consumer does, and the health block counts the serving consumers.
#[tokio::test]
async fn a_lagging_claim_consumer_leaves_a_gated_read_and_health_as_they_are() {
    use daemon::claim_sources::{CLAIM_CONSUMER, ClaimMaterializer};
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    ClaimMaterializer::register(&store, 1).unwrap();
    daemon
        .commit("create-1", vec![insert_decision(1)], vec![])
        .await;
    let claims_at = store.outbox_consumer_checkpoint(CLAIM_CONSUMER).unwrap();
    let claims_at = claims_at.expect("the claim consumer is registered");
    assert!(
        claims_at < daemon.tip(),
        "the claim consumer trails the tip"
    );
    let late = oldest_unconsumed_created_at(&daemon, claims_at) + 120_000;
    assert!(
        daemon::kernel_routes::serving::lag_threshold_tripped(&store.outbox_lag(late).unwrap()),
        "the lag over every consumer is past the age threshold"
    );

    // The claim consumer alone: the read answers as it does on a host with no consumer, which explicit search serves from the canonical tip.
    let alone = daemon.gated_read("explicit_search", late).await;
    assert_state(&alone, "unavailable", Some("no_required_consumer"));
    daemon.handler.sample_kernel_health_for_test(late).await;
    let health = daemon.handler.health().await;
    assert_eq!(health.status, host_runtime::HealthStatus::Ok, "{health:?}");
    let kernel = kernel_block(&health);
    assert_eq!(kernel["required_consumer_count"], 0);
    assert_eq!(kernel["outbox_position_lag"], serde_json::Value::Null);
    assert_eq!(kernel["oldest_unconsumed_age_ms"], serde_json::Value::Null);
    assert_eq!(kernel["lag_threshold_tripped"], false);

    // Beside a serving consumer that has read through the tip, the read is available and serves the row.
    daemon.register_caught_up_consumer("projector");
    let served = daemon.gated_read("explicit_search", late).await;
    assert_state(&served, "available", None);
    assert_eq!(object_ids(&served), ["decision-object-1"]);
    daemon.handler.sample_kernel_health_for_test(late).await;
    let health = daemon.handler.health().await;
    assert_eq!(health.status, host_runtime::HealthStatus::Ok, "{health:?}");
    let kernel = kernel_block(&health);
    assert_eq!(kernel["required_consumer_count"], 1);
    assert_eq!(kernel["outbox_position_lag"], 0);
    assert_eq!(kernel["oldest_unconsumed_age_ms"], serde_json::Value::Null);
    assert_eq!(kernel["lag_threshold_tripped"], false);
    daemon.handler.shutdown().await.unwrap();
}

// ---------------------------------------------------------------------------
// `kernel.chain`
// ---------------------------------------------------------------------------

fn chain_request(project: &Path, session: &str, ids: &[&str]) -> Value {
    let mut request = route_request("kernel.chain", session, project);
    request["ids"] = json!(ids);
    request
}

fn absent() -> Value {
    json!({"state": "absent"})
}

/// The entry of a head that is its own first id, with no correction behind it; [`past`] gives another its hops.
fn resolved(
    first_id: &str,
    head_id: &str,
    head_first_id: &str,
    revision: i64,
    live: bool,
) -> Value {
    json!({
        "state": "resolved",
        "first_id": first_id,
        "head_id": head_id,
        "head_first_id": head_first_id,
        "head_revision": revision,
        "head_hops": 0,
        "head_live": live,
    })
}

/// `entry` for a head that stands `hops` corrections past the first id of its own chain.
fn past(mut entry: Value, hops: u64) -> Value {
    entry["head_hops"] = json!(hops);
    entry
}

/// The entry of a live head the commit route wrote: it admits a memory as a
/// candidate, below verified, which the explicit-search surface serves with a
/// label, so the head's caution is `inferred`.
fn candidate(first_id: &str, head_id: &str, head_first_id: &str, revision: i64) -> Value {
    let mut entry = resolved(first_id, head_id, head_first_id, revision, true);
    entry["caution"] = json!("inferred");
    entry
}

impl Daemon {
    async fn chain(&self, ids: &[&str]) -> Value {
        let response = self
            .call(self.route, chain_request(&self.project, SESSION, ids))
            .await;
        assert_state(&response, "available", None);
        response
    }

    /// `kernel.chain` on the second project's route.
    async fn chain_on(&self, route: RouteHandle, project: &Path, ids: &[&str]) -> Value {
        let response = self
            .call(route, chain_request(project, "session-b", ids))
            .await;
        assert_state(&response, "available", None);
        response
    }

    /// `kernel.chain`'s reply on the first project's route, as the transport
    /// would write it.
    async fn chain_bytes(&self, ids: &[&str]) -> Vec<u8> {
        let request = chain_request(&self.project, SESSION, ids);
        let PreparedOutcome::Response(output) = self
            .handler
            .dispatch_value_for_test(self.route, request)
            .await
        else {
            panic!("kernel.chain did not respond");
        };
        response_bytes(&output)
    }

    /// [`Self::chain_bytes`] of a request that carries the member `head_hidden` as `says`.
    async fn chain_saying_hidden(&self, ids: &[&str], says: Value) -> Vec<u8> {
        let mut request = chain_request(&self.project, SESSION, ids);
        request["head_hidden"] = says;
        let outcome = self.handler.dispatch_value_for_test(self.route, request);
        let PreparedOutcome::Response(output) = outcome.await else {
            panic!("kernel.chain did not respond");
        };
        response_bytes(&output)
    }

    /// The scope id of the second project, read back off its first row.
    async fn scope_id_on(&self, route: RouteHandle, project: &Path) -> String {
        let read = self
            .call(
                route,
                read_request(project, "session-b", "explicit_search", None),
            )
            .await;
        read["rows"][0]["scope_id"].as_str().unwrap().to_string()
    }
}

/// A revise keeps the first id; the head is the successor at its revision (KR1).
#[tokio::test]
async fn a_revised_memory_keeps_its_first_id_and_leads_to_the_successor() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let before = daemon.chain(&["decision-object-1"]).await;
    assert_eq!(
        before["chains"],
        json!([candidate(
            "decision-object-1",
            "decision-object-1",
            "decision-object-1",
            1,
        )])
    );
    let revised = daemon
        .commit(
            "revise",
            vec![supersede_decision(1, decision_spec(2))],
            vec![],
        )
        .await;
    assert_state(&revised, "available", None);
    let after = daemon
        .chain(&["decision-object-1", "decision-object-2"])
        .await;
    let entry = past(
        candidate(
            "decision-object-1",
            "decision-object-2",
            "decision-object-1",
            2,
        ),
        1,
    );
    assert_eq!(after["chains"], json!([entry, entry]));
    daemon.handler.shutdown().await.unwrap();
}

/// Each memory merged into a new survivor is its own first id, and the
/// survivor, created with two predecessors, is a first id of its own (KR2).
#[tokio::test]
async fn merged_memories_lead_to_a_survivor_that_starts_a_chain() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    daemon
        .commit(
            "create",
            vec![insert_decision(1), insert_decision(2)],
            vec![],
        )
        .await;
    let merged = daemon
        .commit(
            "merge",
            vec![
                supersede_decision(1, decision_spec(3)),
                supersede_decision(2, decision_spec(3)),
            ],
            vec![],
        )
        .await;
    assert_state(&merged, "available", None);
    let chains = daemon
        .chain(&[
            "decision-object-1",
            "decision-object-2",
            "decision-object-3",
        ])
        .await;
    assert_eq!(
        chains["chains"],
        json!([
            candidate(
                "decision-object-1",
                "decision-object-3",
                "decision-object-3",
                3,
            ),
            candidate(
                "decision-object-2",
                "decision-object-3",
                "decision-object-3",
                3,
            ),
            candidate(
                "decision-object-3",
                "decision-object-3",
                "decision-object-3",
                3,
            ),
        ])
    );
    daemon.handler.shutdown().await.unwrap();
}

fn since_request(project: &Path, session: &str, object_id: &str, revision: i64) -> Value {
    let mut request = route_request("kernel.since", session, project);
    request["object_id"] = json!(object_id);
    request["revision"] = json!(revision);
    request
}

/// The decision `index` of the domain `memory`, and the operation that writes it.
fn memory_spec(index: i64) -> Value {
    let mut spec = decision_spec(index);
    spec["domain_id"] = json!("memory");
    spec
}

fn insert_memory(index: i64) -> Value {
    json!({"op": "insert_decision", "spec": memory_spec(index)})
}

/// `kernel.since` begins behind the object at the revision asked for, on the way from the first id of the asked id's own
/// chain to its head: of a record that was merged, behind its own revision, so the survivor is named by a first id of its
/// own, and of a survivor behind the survivor. At a revision that none of them stood at it begins behind that first id,
/// also where the id asked is a correction's. An id of another project and one never written are told nothing, in the
/// same bytes, which is no empty list, and a body with a member too few, too many or of another type is refused. The
/// Kernel's log stands as it was.
#[tokio::test]
async fn what_came_since_begins_behind_the_revision_asked_for() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    for index in 1..=3 {
        let key = format!("create-{index}");
        daemon
            .commit(&key, vec![insert_memory(index)], vec![])
            .await;
    }
    let merge = [1, 2].map(|index| supersede_decision(index, memory_spec(4)));
    let merged = daemon.commit("merge", merge.to_vec(), vec![]).await;
    assert_state(&merged, "available", None);
    // A decision of another domain is none of the memories.
    for (key, operation) in [
        ("create-5", insert_memory(5)),
        ("beside", insert_decision(6)),
        ("create-8", insert_memory(8)),
        ("correct-5", supersede_decision(5, memory_spec(7))),
    ] {
        let committed = daemon.commit(key, vec![operation], vec![]).await;
        assert_state(&committed, "available", None);
    }
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    let tip = daemon.store().tip().unwrap();
    let ask = |index: i64, revision| {
        let id = format!("decision-object-{index}");
        since_request(&daemon.project, SESSION, &id, revision)
    };
    let pair = |(first, revision): (i64, i64)| json!({"first_id": format!("decision-object-{first}"), "revision": revision});
    let (third, survivor, eighth, corrected) = ((3, 3), (4, 4), (8, 8), (5, 7));
    for (index, revision, since) in [
        (1, 1, vec![third, survivor, eighth, corrected]),
        (2, 2, vec![third, survivor, eighth, corrected]),
        (2, 3, vec![third, survivor, eighth, corrected]),
        (2, 4, vec![eighth, corrected]),
        (2, 9, vec![third, survivor, eighth, corrected]),
        (3, 3, vec![survivor, eighth, corrected]),
        (4, 4, vec![eighth, corrected]),
        (5, 5, vec![eighth, corrected]),
        (7, 5, vec![eighth, corrected]),
        (7, 6, vec![eighth, corrected]),
        (7, 7, vec![]),
    ] {
        let answer = daemon.call(daemon.route, ask(index, revision)).await;
        let since: Vec<Value> = since.into_iter().map(pair).collect();
        let expected = json!({"since": since, "state": {"kind": "available"}});
        assert_eq!(answer, expected, "{index} at {revision}");
    }
    let bytes =
        async |route, request| match daemon.handler.dispatch_value_for_test(route, request).await {
            PreparedOutcome::Response(output) => {
                String::from_utf8(response_bytes(&output)).unwrap()
            }
            _ => panic!("no response"),
        };
    let never = since_request(&daemon.project, SESSION, "never-written", 1);
    let never = bytes(daemon.route, never).await;
    assert_eq!(never, r#"{"state":{"kind":"available"}}"#);
    let foreign = since_request(&project_b, "session-b", "decision-object-1", 1);
    assert_eq!(bytes(route_b, foreign).await, never);
    for (member, value) in [
        ("object_id", None),
        ("object_id", Some(Value::Null)),
        ("object_id", Some(json!(1))),
        ("revision", None),
        ("revision", Some(Value::Null)),
        ("revision", Some(json!("1"))),
        ("limit", Some(json!(1))),
    ] {
        let mut request = ask(1, 1);
        match value {
            Some(value) => request[member] = value,
            None => drop(request.as_object_mut().unwrap().remove(member)),
        }
        let refused = daemon
            .handler
            .dispatch_value_for_test(daemon.route, request.clone());
        assert!(
            matches!(refused.await, PreparedOutcome::Error { code, .. } if code == "invalid_params"),
            "{request}"
        );
    }
    assert_eq!(daemon.store().tip().unwrap(), tip);
    daemon.handler.shutdown().await.unwrap();
}

/// A memory that no answer of a Find names, though the surface serves its row, is left out and the rest of the list
/// stands: one whose first id no answer can carry, one whose way leads back over another project's record, and one under
/// a scope of this project that the daemon gives neither the project nor a person. A build that tells nothing beside one
/// of them hides the records behind it.
#[tokio::test]
async fn a_memory_that_no_find_names_leaves_the_rest_of_the_list() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    for index in 1..=6 {
        let key = format!("create-{index}");
        daemon
            .commit(&key, vec![insert_memory(index)], vec![])
            .await;
    }
    let scope = daemon.project_scope_id().await;
    let long = "x".repeat(513);
    let [mut first, mut second] = [1, 2].map(|index| store_decision(index, &scope, "long"));
    first.object_id.clone_from(&long);
    (first.domain_id, second.domain_id) = ("memory".to_owned(), "memory".to_owned());
    second.source_revision = 2;
    let root = daemon.project.canonicalize().unwrap();
    let digest = sha256_hex(root.to_string_lossy().as_bytes());
    let classes = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
    kernel::earlier_build_ids::admit(|| {
        store.commit(intent("long"), |envelope| {
            envelope.insert_scope(project_scope_spec("of-another", &"b".repeat(64)))?;
            envelope.insert_scope(project_scope_spec("of-this-one", &digest))?;
            envelope.insert_decision(first)?;
            Ok(String::new())
        })?;
        store.commit(intent("long-corrected"), |envelope| {
            let head = second.object_id.clone();
            envelope.correct_decision(&long, second)?;
            envelope.record_admission(admission(&head, EventKind::Other, None, classes))?;
            Ok(String::new())
        })
    })
    .unwrap();
    for (key, operation) in [
        ("correct-3", supersede_decision(3, memory_spec(13))),
        ("correct-5", supersede_decision(5, memory_spec(15))),
        ("create-7", insert_memory(7)),
    ] {
        let committed = daemon.commit(key, vec![operation], vec![]).await;
        assert_state(&committed, "available", None);
    }
    place_decision_under(&store, "decision-object-3", "of-another");
    place_decision_under(&store, "decision-object-4", "of-this-one");
    let read = daemon.read("explicit_search", None).await;
    let served = object_ids(&read);
    for id in [
        "store-decision-object-2",
        "decision-object-13",
        "decision-object-4",
    ] {
        assert!(served.iter().any(|served| served == id), "{served:?}");
    }
    let request = since_request(&daemon.project, SESSION, "decision-object-1", 1);
    let answer = daemon.call(daemon.route, request).await;
    let pair = |(first, revision): (i64, i64)| json!({"first_id": format!("decision-object-{first}"), "revision": revision});
    let told = [(2, 2), (6, 6), (5, 15), (7, 7)].map(pair);
    assert_eq!(answer["since"], json!(told), "{answer}");
    daemon.handler.shutdown().await.unwrap();
}

/// A later fold into a live survivor leads the folded id to it and leaves the
/// survivor's first id as it was (KR2).
#[tokio::test]
async fn a_fold_into_a_live_survivor_keeps_the_survivors_first_id() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let mut folded = decision_spec(3);
    folded["source_revision"] = json!(1);
    daemon
        .commit(
            "create",
            vec![
                insert_decision(1),
                json!({"op": "insert_decision", "spec": folded}),
            ],
            vec![],
        )
        .await;
    daemon
        .commit(
            "revise",
            vec![supersede_decision(1, decision_spec(2))],
            vec![],
        )
        .await;
    let survivor = past(
        candidate(
            "decision-object-1",
            "decision-object-2",
            "decision-object-1",
            2,
        ),
        1,
    );
    let before = daemon.chain(&["decision-object-2"]).await;
    assert_eq!(before["chains"], json!([survivor]));
    let fold = daemon
        .commit(
            "fold",
            vec![supersede_decision(3, decision_spec(2))],
            vec![],
        )
        .await;
    assert_state(&fold, "available", None);
    let after = daemon
        .chain(&["decision-object-2", "decision-object-3"])
        .await;
    assert_eq!(
        after["chains"],
        json!([
            survivor,
            past(
                candidate(
                    "decision-object-3",
                    "decision-object-2",
                    "decision-object-1",
                    2,
                ),
                1
            ),
        ])
    );
    daemon.handler.shutdown().await.unwrap();
}

/// A retired memory still resolves, to a head that is not live (KR3).
#[tokio::test]
async fn a_retired_memory_resolves_to_a_head_that_is_not_live() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    daemon
        .commit(
            "revise",
            vec![supersede_decision(1, decision_spec(2))],
            vec![],
        )
        .await;
    let retired = daemon
        .commit(
            "retire",
            vec![json!({"op": "retire_decision", "object_id": "decision-object-2"})],
            vec![],
        )
        .await;
    assert_state(&retired, "available", None);
    let chains = daemon
        .chain(&["decision-object-1", "decision-object-2"])
        .await;
    let entry = past(
        resolved(
            "decision-object-1",
            "decision-object-2",
            "decision-object-1",
            2,
            false,
        ),
        1,
    );
    assert_eq!(chains["chains"], json!([entry, entry]));
    daemon.handler.shutdown().await.unwrap();
}

/// An id inside another project's chain answers exactly as an id never
/// written, and resolves on its own project's route (IS2).
#[tokio::test]
async fn a_foreign_chain_member_answers_as_an_unwritten_id() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    let created = commit_b(
        &daemon,
        route_b,
        &project_b,
        "create-b",
        vec![insert_decision(5)],
    )
    .await;
    assert_state(&created, "available", None);
    let revise = vec![supersede_decision(5, decision_spec(6))];
    let revised = commit_b(&daemon, route_b, &project_b, "revise-b", revise).await;
    assert_state(&revised, "available", None);
    let on_a = daemon
        .chain(&["decision-object-5", "never-written", "decision-object-6"])
        .await;
    assert_eq!(on_a["chains"], json!([absent(), absent(), absent()]));
    // The whole reply for the foreign id is the reply for an unwritten one, byte for byte.
    assert_eq!(
        daemon.chain_bytes(&["decision-object-5"]).await,
        daemon.chain_bytes(&["never-written"]).await
    );
    // The comparison sees a difference where there is one.
    assert_ne!(
        daemon.chain_bytes(&["decision-object-1"]).await,
        daemon.chain_bytes(&["never-written"]).await
    );
    let on_b = daemon
        .chain_on(
            route_b,
            &project_b,
            &["decision-object-5", "decision-object-1"],
        )
        .await;
    assert_eq!(
        on_b["chains"],
        json!([
            past(
                candidate(
                    "decision-object-5",
                    "decision-object-6",
                    "decision-object-5",
                    6,
                ),
                1
            ),
            absent(),
        ])
    );
    daemon.handler.shutdown().await.unwrap();
}

/// The whole reply for one id that the caller's project does not hold: Section 7.12's `absent` entry.
const ABSENT_REPLY: &str = r#"{"chains":[{"state":"absent"}],"state":{"kind":"available"}}"#;

/// Turns the unused `set_values` of the one row a route writes for the scope `scope_id`, its `exact` project
/// term, from NULL into a blob of no bytes, so that the scope's terms no longer load: the state that one
/// changed byte of the store's file leaves and that the store's open check passes.
fn empty_the_unused_set_of_the_project_term(daemon: &Daemon, scope_id: &str) {
    let changed = core_connection(daemon)
        .execute(
            "UPDATE scope_term SET set_values=x'' WHERE scope_id=?1 AND dimension='project'",
            [scope_id],
        )
        .unwrap();
    assert_eq!(changed, 1);
    assert!(matches!(
        daemon.store().scope_terms(scope_id),
        Err(kernel::KernelError::CorruptCanonicalRow)
    ));
}

/// Another project's id answers as an id never written also where that project's stored scope does not load:
/// on `kernel.chain` byte for byte, alone and with the caller's own id resolved behind it, and on a commit
/// that retires it, replaces it, holds a token on it or records an observation that implements it (IS2). A
/// dispute of the caller's own decision that cites evidence the other project alone cites answers as one that
/// cites an evidence id never ingested. Two
/// stored states leave the scope unable to load with its `exact` project value as stored: a further `branch`
/// term whose stored set is no JSON, which no route writes, and the emptied unused set of the project term.
/// The value names the other project, and nothing else of the scope is read: a route that loads every term
/// first answers `unavailable` for the foreign id alone, and so tells it from the id never written. The
/// project the scope belongs to still fails on it, on both routes, so a route that answers `absent` for every
/// scope that does not load fails here too.
#[tokio::test]
async fn a_foreign_id_answers_as_an_unwritten_id_under_a_scope_that_does_not_load() {
    let damages: [fn(&Daemon, &str); 2] = [
        add_undecodable_branch_term,
        empty_the_unused_set_of_the_project_term,
    ];
    for (case, damage) in damages.into_iter().enumerate() {
        let daemon = Daemon::start().await;
        let store = daemon.store();
        seed_domain(&store);
        let created = daemon
            .commit("create", vec![insert_decision(1)], vec![])
            .await;
        assert_state(&created, "available", None);
        let (route_b, project_b) = daemon.bind_project("project-b").await;
        let create = vec![insert_decision(5)];
        let created = commit_b(&daemon, route_b, &project_b, "create-b", create).await;
        assert_state(&created, "available", None);
        let evidence = store
            .ingest_artifact(ingest_request("foreign", b"foreign", Sensitivity::Normal))
            .unwrap()
            .evidence_id;
        let cite = vec![citing_decision(7, &evidence)];
        let cited = commit_b(&daemon, route_b, &project_b, "cite-b", cite).await;
        assert_state(&cited, "available", None);
        let scope_b = daemon.scope_id_on(route_b, &project_b).await;
        damage(&daemon, &scope_b);

        let own = candidate(
            "decision-object-1",
            "decision-object-1",
            "decision-object-1",
            1,
        );
        let not_found = json!({"state": {"kind": "invalid", "reason": "not_found"}});
        let mut behind = Vec::new();
        for id in ["decision-object-5", "never-written"] {
            let reply = daemon.chain_bytes(&[id]).await;
            assert_eq!(String::from_utf8(reply).unwrap(), ABSENT_REPLY, "{id}");
            let reply = daemon.chain_bytes(&[id, "decision-object-1"]).await;
            let decoded: Value = serde_json::from_slice(&reply).unwrap();
            assert_state(&decoded, "available", None);
            assert_eq!(decoded["chains"], json!([absent(), own]), "{id}");
            behind.push(reply);
            let tip = daemon.tip();
            let commits = [
                (json!({"op": "retire_decision", "object_id": id}), vec![]),
                (
                    json!({"op": "supersede_decision", "replaced_object_id": id, "spec": decision_spec(2)}),
                    vec![],
                ),
                (insert_decision(3), vec![token(id, tip)]),
                (observation_implementing(4, id), vec![]),
            ];
            for (index, (operation, tokens)) in commits.into_iter().enumerate() {
                let key = format!("names-{id}-{index}-{case}");
                let refused = daemon.commit(&key, vec![operation], tokens).await;
                assert_eq!(refused, not_found, "{id}, commit {index}");
            }
            assert_eq!(daemon.tip(), tip, "a refused commit writes nothing");
        }
        assert_eq!(behind[0], behind[1], "with the caller's own id behind it");
        assert!(is_live(&store, "decision-object-5"));
        let tip = daemon.tip();
        for evidence_id in [evidence.as_str(), "evidence-never-ingested"] {
            for event in ["mark_disputed", "contradict"] {
                let key = format!("cites-{evidence_id}-{event}-{case}");
                let cites = vec![dispute("decision-object-1", event, cites_id(evidence_id))];
                let refused = daemon.commit(&key, cites, vec![]).await;
                assert_eq!(refused, not_found, "{event} citing {evidence_id}");
            }
        }
        assert_eq!(daemon.tip(), tip, "a refused dispute writes nothing");

        let request = chain_request(&project_b, "session-b", &["decision-object-5"]);
        let own_lookup = daemon.call(route_b, request).await;
        assert_state(&own_lookup, "unavailable", Some("store_unsupported"));
        assert!(own_lookup.get("chains").is_none(), "{own_lookup}");
        let retire = vec![json!({"op": "retire_decision", "object_id": "decision-object-5"})];
        let own_commit = commit_b(&daemon, route_b, &project_b, "retire-own", retire).await;
        assert_state(&own_commit, "unavailable", Some("store_unsupported"));
        daemon.handler.shutdown().await.unwrap();
    }
}

/// A scope that names the project by a set, with no `exact` term, is loaded whole and names it: its row
/// resolves on `kernel.chain` and is retired through the commit route. A scope test that takes a scope
/// without the caller's `exact` value for another project's fails here.
#[tokio::test]
async fn a_row_under_a_project_set_that_holds_the_caller_resolves_and_is_retired() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let root = daemon.project.canonicalize().unwrap();
    store
        .commit(intent("set-scope"), |envelope| {
            let mut scope = project_scope_spec("scope-set", "unused");
            scope.terms[0] = ScopeTermSpec {
                dimension: "project".to_string(),
                operator: "set".to_string(),
                set_values: Some(vec![
                    sha256_hex(b"another-project"),
                    sha256_hex(root.to_string_lossy().as_bytes()),
                ]),
                ..ScopeTermSpec::default()
            };
            envelope.insert_scope(scope)?;
            envelope.insert_decision(store_decision(2, "scope-set", "set-lineage"))?;
            Ok(String::new())
        })
        .unwrap();
    let id = "store-decision-object-2";
    assert_eq!(
        daemon.chain(&[id]).await["chains"],
        json!([resolved(id, id, id, 1, true)])
    );
    let retired = daemon
        .commit(
            "retire-under-a-set",
            vec![json!({"op": "retire_decision", "object_id": id})],
            vec![],
        )
        .await;
    assert_state(&retired, "available", None);
    assert!(!is_live(&store, id));
    daemon.handler.shutdown().await.unwrap();
}

/// A row under a scope whose `exact` project value the redactor rewrote belongs to no route's project. Its
/// id answers on `kernel.chain` as an id never written, byte for byte, while its scope loads and once the
/// scope does not: a scope test that loads such a scope whole answers `unavailable` for the row alone.
#[tokio::test]
async fn a_row_under_a_redacted_project_value_answers_as_an_unwritten_id() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    store
        .commit(intent("redacted-scope"), |envelope| {
            envelope.insert_scope(project_scope_spec("scope-redacted", SECRET))?;
            envelope.insert_decision(store_decision(3, "scope-redacted", "redacted-lineage"))?;
            Ok(String::new())
        })
        .unwrap();
    let stored = store.scope_terms("scope-redacted").unwrap();
    assert!(!stored[0].exact_value.as_deref().unwrap().contains(SECRET));
    for loads in [true, false] {
        if !loads {
            empty_the_unused_set_of_the_project_term(&daemon, "scope-redacted");
        }
        for id in ["store-decision-object-3", "never-written"] {
            let reply = daemon.chain_bytes(&[id]).await;
            assert_eq!(
                String::from_utf8(reply).unwrap(),
                ABSENT_REPLY,
                "{id}, loads: {loads}"
            );
        }
    }
    daemon.handler.shutdown().await.unwrap();
}

/// Object `chain-<label>-<index>` of a store-written lineage, at revision `index + 1`.
fn chain_spec(label: &str, index: i64, scope_id: &str) -> DecisionSpec {
    let mut spec = store_decision(index, scope_id, &format!("chain-{label}-lineage"));
    spec.decision_id = format!("chain-{label}-decision-{index}");
    spec.object_id = format!("chain-{label}-{index}");
    spec.source_revision = index + 1;
    spec
}

/// Writes `chain-<label>-<index>` for each index of `indices`, one commit each:
/// index 0 as a new decision, every other as the correction of the one before.
fn extend_chain(
    store: &kernel::KernelStore,
    label: &str,
    scope_id: &str,
    indices: std::ops::RangeInclusive<i64>,
) {
    for index in indices {
        store
            .commit(intent(&format!("chain-{label}-{index}")), |envelope| {
                let spec = chain_spec(label, index, scope_id);
                if index == 0 {
                    envelope.insert_decision(spec)?;
                } else {
                    envelope.correct_decision(&format!("chain-{label}-{}", index - 1), spec)?;
                }
                Ok(String::new())
            })
            .unwrap();
    }
}

/// A walk that steps onto an object of another project answers `absent`, in
/// each direction, as a row with no scope does.
#[tokio::test]
async fn a_walk_onto_another_projects_object_answers_absent() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let scope_a = daemon.project_scope_id().await;
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    let created = commit_b(
        &daemon,
        route_b,
        &project_b,
        "create-b",
        vec![insert_decision(2)],
    )
    .await;
    assert_state(&created, "available", None);
    let scope_b = daemon.scope_id_on(route_b, &project_b).await;
    extend_chain(&store, "x", &scope_a, 0..=0);
    let before = daemon.chain(&["chain-x-0"]).await;
    assert_eq!(
        before["chains"],
        json!([resolved("chain-x-0", "chain-x-0", "chain-x-0", 1, true)])
    );
    // The correction's successor names the second project's scope.
    extend_chain(&store, "x", &scope_a, 1..=1);
    place_decision_under(&store, "chain-x-1", &scope_b);
    let on_a = daemon.chain(&["chain-x-0", "chain-x-1"]).await;
    assert_eq!(on_a["chains"], json!([absent(), absent()]));
    let on_b = daemon
        .chain_on(route_b, &project_b, &["chain-x-1", "chain-x-0"])
        .await;
    assert_eq!(on_b["chains"], json!([absent(), absent()]));
    let mut unscoped = chain_spec("u", 0, &scope_a);
    unscoped.scope_id = None;
    store
        .commit(intent("unscoped"), |envelope| {
            envelope.insert_decision(unscoped)?;
            Ok(String::new())
        })
        .unwrap();
    assert_eq!(
        daemon.chain(&["chain-u-0"]).await["chains"],
        json!([absent()])
    );
    daemon.handler.shutdown().await.unwrap();
}

/// A stored set that is no JSON text fails the listing of scopes and not the
/// request: each id is read by its id, so a row under a further scope of the
/// project resolves, and another project's id and an unwritten one are absent.
#[tokio::test]
async fn a_lookup_goes_on_where_a_stored_set_that_is_no_json_fails_its_listing() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let root = daemon.project.canonicalize().unwrap();
    let digest = sha256_hex(root.as_os_str().as_bytes());
    for (label, project) in [("own", digest.as_str()), ("other", "b"), ("bad", "c")] {
        let write = store.commit(intent(label), |envelope| {
            envelope.insert_scope(project_scope_spec(label, project))?;
            Ok(String::new())
        });
        write.unwrap();
        extend_chain(&store, label, label, 0..=0);
    }
    let damaged = core_connection(&daemon).execute(
        "UPDATE scope_term SET operator='set',set_values=CAST('[' AS BLOB) WHERE scope_id='bad'",
        [],
    );
    assert_eq!(damaged, Ok(1));
    let own = resolved("chain-own-0", "chain-own-0", "chain-own-0", 1, true);
    let reply = daemon
        .chain(&["chain-other-0", "never", "chain-own-0"])
        .await;
    assert_eq!(reply["chains"], json!([absent(), absent(), own]));
    daemon.handler.shutdown().await.unwrap();
}

/// A daemon whose store holds the admitted decision `store-decision-object-1` under a scope of another project,
/// for [`name_the_bound_project`] to change and [`found_on`] to ask for.
async fn daemon_beside_another_projects_scope() -> Daemon {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    commit_scope(&daemon, "other", "b");
    commit_admitted(&store, "row", vec![store_decision(1, "other", "lineage")]);
    daemon
}

fn commit_scope(daemon: &Daemon, scope_id: &str, project: &str) {
    let write = daemon.store().commit(intent(scope_id), |envelope| {
        envelope.insert_scope(project_scope_spec(scope_id, project))?;
        Ok(String::new())
    });
    write.unwrap();
}

/// Gives the scope `other` the bound project's value in place, as no writer of the kernel does: the store gains no
/// scope, so a request finds the row under it only where it lists the scopes behind this change.
fn name_the_bound_project(daemon: &Daemon) {
    let root = daemon.project.canonicalize().unwrap();
    let changed = core_connection(daemon).execute(
        "UPDATE scope_term SET exact_value=?1 WHERE scope_id='other'",
        [sha256_hex(root.as_os_str().as_bytes())],
    );
    assert_eq!(changed, Ok(1));
}

/// Whether the lookup, the read by ids and the matching page of `route` each find the row.
async fn found_on(daemon: &Daemon, route: RouteHandle) -> [bool; 3] {
    let id = "store-decision-object-1";
    let chain = chain_request(&daemon.project, SESSION, &[id]);
    let mut named = read_request(&daemon.project, SESSION, "explicit_search", None);
    let mut matching = named.clone();
    named["object_ids"] = json!([id]);
    matching["matching"] = json!("because");
    matching["decisions_of"] = json!(DOMAIN);
    let chain = daemon.call(route, chain).await;
    let [named, matching] = [
        daemon.call(route, named).await,
        daemon.call(route, matching).await,
    ];
    [
        chain["chains"][0]["state"] == "resolved",
        object_ids(&named) == [id],
        object_ids(&matching) == [id],
    ]
}

/// A route's requests list the store's scopes once, at the first of them, and again once the store has gained a
/// scope: the route that listed ahead of the change does not see it, where one that lists at each request would,
/// and sees it behind a new scope of a third project. A route bound since lists for itself.
#[tokio::test]
async fn a_routes_second_request_lists_no_scopes_and_one_behind_a_new_scope_does() {
    let daemon = daemon_beside_another_projects_scope().await;
    assert_eq!(found_on(&daemon, daemon.route).await, [false; 3]);
    name_the_bound_project(&daemon);
    assert_eq!(found_on(&daemon, daemon.route).await, [false; 3]);
    let sibling = daemon.bind_sibling(8).await;
    assert_eq!(found_on(&daemon, sibling).await, [true; 3]);
    assert_eq!(found_on(&daemon, daemon.route).await, [false; 3]);
    commit_scope(&daemon, "third", "c");
    assert_eq!(found_on(&daemon, daemon.route).await, [true; 3]);
    // A listing, and a statement that passes over the scope terms, now fail: each request reads by the kept lists.
    let damage = "UPDATE scope_term SET operator='set',set_values=x'' WHERE scope_id='third'";
    assert_eq!(core_connection(&daemon).execute(damage, []), Ok(1));
    assert_eq!(found_on(&daemon, daemon.route).await, [true; 3]);
    daemon.handler.shutdown().await.unwrap();
}

/// A closed route's lists are gone: the channel bound again to the same session and project lists anew, where
/// lists kept by the channel, the session or the project would still leave the row out.
#[tokio::test]
async fn a_closed_routes_lists_of_scopes_are_gone() {
    let daemon = daemon_beside_another_projects_scope().await;
    assert_eq!(found_on(&daemon, daemon.route).await, [false; 3]);
    name_the_bound_project(&daemon);
    CompositeComponent::route_gone(&daemon.handler, daemon.route).await;
    let again = daemon.bind_sibling(daemon.route.channel).await;
    assert_eq!(again, daemon.route);
    assert_eq!(found_on(&daemon, again).await, [true; 3]);
    daemon.handler.shutdown().await.unwrap();
}

/// A chain of 1,025 links, one past what a hop bound of 1,024 holds, resolves
/// from its head, from its first id and from one link below its head, and
/// another project's route answers `absent` for each.
#[tokio::test]
async fn a_chain_of_1025_links_resolves_from_its_head_its_first_id_and_below_it() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let scope_a = daemon.project_scope_id().await;
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    extend_chain(&store, "a", &scope_a, 0..=1025);
    let ids = ["chain-a-1025", "chain-a-0", "chain-a-1024"];
    let entry = past(
        resolved("chain-a-0", "chain-a-1025", "chain-a-0", 1026, true),
        1025,
    );
    assert_eq!(
        daemon.chain(&ids).await["chains"],
        json!([entry, entry, entry])
    );
    let foreign = daemon.chain_on(route_b, &project_b, &ids).await;
    assert_eq!(foreign["chains"], json!([absent(), absent(), absent()]));
    daemon.handler.shutdown().await.unwrap();
}

/// The route's hop bound is 65,536. `chain-h-0` to `chain-h-65537` are
/// written by one commit, and a second folds each but the last into the
/// next, so `chain-h-<i>` walks `65,537 - i` hops forward to the last. A fold
/// is a later commit than its survivor's creating one, so no row has a
/// predecessor that counts: each id is its own first id, and the forward walk
/// alone meets the bound. `chain-h-1` walks 65,536 hops and resolves.
/// `chain-h-0` walks one hop more and answers `unresolved`, which is the hop
/// bound's and not the row total's, since the one-object id behind it
/// resolves. Another project's route answers `absent` for both.
#[tokio::test]
async fn a_walk_of_65536_hops_resolves_and_one_hop_more_answers_unresolved() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let scope_a = daemon.project_scope_id().await;
    let (route_b, project_b) = daemon.bind_project("project-b").await;
    let last = 65_537;
    store
        .commit(intent("chain-h-rows"), |envelope| {
            for index in 0..=last {
                envelope.insert_decision(chain_spec("h", index, &scope_a))?;
            }
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("chain-h-folds"), |envelope| {
            for index in 0..last {
                let survivor = chain_spec("h", index + 1, &scope_a);
                envelope.correct_decision(&format!("chain-h-{index}"), survivor)?;
            }
            Ok(String::new())
        })
        .unwrap();
    let head = "chain-h-65537";
    assert_eq!(
        daemon.chain(&["chain-h-1"]).await["chains"],
        json!([resolved("chain-h-1", head, head, 65_538, true)])
    );
    let single = candidate(
        "decision-object-1",
        "decision-object-1",
        "decision-object-1",
        1,
    );
    assert_eq!(
        daemon.chain(&["chain-h-0", "decision-object-1"]).await["chains"],
        json!([{"state": "unresolved"}, single])
    );
    let foreign = daemon
        .chain_on(route_b, &project_b, &["chain-h-0", "chain-h-1"])
        .await;
    assert_eq!(foreign["chains"], json!([absent(), absent()]));
    daemon.handler.shutdown().await.unwrap();
}

/// A chain of 1,025 links whose first id, `chain-l-0`, was made by merging
/// 130,047 rows into it. The head's backward walk reads a link row and a load
/// for each link, 2,050 rows, and at `chain-l-0` the merged rows' links and
/// their loads, 260,094: 262,144 in all, the request's whole row total. Asked
/// first in its request the head resolves; the same id behind it runs out of
/// rows and answers `unresolved`, as does a one-object id behind both, which
/// resolves when it is asked alone. The first id came from a merge of more
/// than 20 records, outside the promise, and `chain-l-1024`, one below the
/// head, asked alone answers `unresolved`: one row forward, 2,048 back to
/// `chain-l-0` and 260,094 there leave one row for the head's backward walk.
/// One link more takes the head past the total, asked alone: where it is a memory
/// that `kernel.since` would name, the answer holds no list, since one without it
/// could read as the last.
#[tokio::test]
async fn an_id_asked_first_in_its_request_has_the_whole_row_total() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("create", vec![insert_memory(1)], vec![])
        .await;
    let scope_a = daemon.project_scope_id().await;
    let merged = 130_047;
    let memory = |index: i64| {
        let mut spec = chain_spec("l", index, &scope_a);
        spec.domain_id = "memory".to_owned();
        spec
    };
    let source = |index: i64| {
        let mut spec = memory(index);
        spec.decision_id = format!("chain-l-merged-decision-{index}");
        spec.object_id = format!("chain-l-merged-{index}");
        spec.source_revision = 0;
        spec
    };
    store
        .commit(intent("chain-l-merged"), |envelope| {
            for index in 0..merged {
                envelope.insert_decision(source(index))?;
            }
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("chain-l-merge"), |envelope| {
            for index in 0..merged {
                envelope.correct_decision(&format!("chain-l-merged-{index}"), memory(0))?;
            }
            Ok(String::new())
        })
        .unwrap();
    let extend = |index: i64| {
        let links = store.commit(intent(&format!("chain-l-{index}")), |envelope| {
            envelope.correct_decision(&format!("chain-l-{}", index - 1), memory(index))?;
            Ok(String::new())
        });
        links.unwrap();
    };
    (1..=1025).for_each(extend);
    let entry = past(
        resolved("chain-l-0", "chain-l-1025", "chain-l-0", 1026, true),
        1025,
    );
    let head = "chain-l-1025";
    let past = daemon
        .chain(&[head, head, "never-written", "decision-object-1"])
        .await;
    let unresolved = json!({"state": "unresolved"});
    assert_eq!(
        past["chains"],
        json!([entry, unresolved, absent(), unresolved])
    );
    assert_matches_route_fixture(&past, "chain-available-three-states.json");
    let single = candidate(
        "decision-object-1",
        "decision-object-1",
        "decision-object-1",
        1,
    );
    assert_eq!(
        daemon.chain(&["decision-object-1"]).await["chains"],
        json!([single])
    );
    assert_eq!(
        daemon.chain(&["chain-l-1024"]).await["chains"],
        json!([unresolved])
    );

    let request = || since_request(&daemon.project, SESSION, "decision-object-1", 1);
    let told = daemon.call(daemon.route, request()).await;
    assert_eq!(told["since"], json!([]), "{told}");
    extend(1026);
    let classes = (SourceClass::ExplicitUser, TaintClass::UserExplicit);
    store
        .commit(intent("chain-l-served"), |envelope| {
            envelope.record_admission(admission(
                "chain-l-1026",
                EventKind::Other,
                None,
                classes,
            ))?;
            Ok(String::new())
        })
        .unwrap();
    let read = daemon.read("explicit_search", None).await;
    let served = object_ids(&read);
    assert!(served.iter().any(|served| served == "chain-l-1026"));
    let told = daemon.call(daemon.route, request()).await;
    assert_eq!(told, json!({"state": {"kind": "available"}}));
    daemon.handler.shutdown().await.unwrap();
}

/// The survivor's backward step reads all 4,096 folded rows, so 64 copies of
/// its id exhaust the 262,144-row request budget and resolve. A folded id
/// costs one row more, its step onto the survivor, so behind 63 copies it
/// answers `unresolved`.
#[tokio::test]
async fn a_request_past_its_row_total_answers_unresolved_for_the_rest() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let scope_a = daemon.project_scope_id().await;
    let survivor = chain_spec("f", 5000, &scope_a);
    store
        .commit(intent("fold-sources"), |envelope| {
            envelope.insert_decision(survivor.clone())?;
            for index in 0..4096 {
                envelope.insert_decision(chain_spec("f", index, &scope_a))?;
            }
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("folds"), |envelope| {
            for index in 0..4096 {
                envelope.correct_decision(&format!("chain-f-{index}"), survivor.clone())?;
            }
            Ok(String::new())
        })
        .unwrap();
    let entry = resolved("chain-f-5000", "chain-f-5000", "chain-f-5000", 5001, true);
    let full = daemon.chain(&["chain-f-5000"; 64]).await;
    assert_eq!(full["chains"], json!(vec![entry.clone(); 64]));
    let mut ids = vec!["chain-f-5000"; 63];
    ids.push("chain-f-0");
    let past = daemon.chain(&ids).await;
    let mut expected = vec![entry; 63];
    expected.push(json!({"state": "unresolved"}));
    assert_eq!(past["chains"], json!(expected));
    daemon.handler.shutdown().await.unwrap();
}

/// A resolved entry of a chain of two corrections whose first id is 43,652 bytes long and whose head is 43,653
/// encodes to 115 + 2 × 43,652 + 43,653 = 131,072 bytes, so 64 of them take exactly the
/// reply's 8 MiB cap and resolve. An entry whose head is one byte longer
/// encodes to 131,073 bytes and has no ceiling of its own: asked first, ahead
/// of 63 of the others, it resolves, and the 64th entry, which would bring
/// the reply to 8,388,609 bytes, answers `unresolved`. The long ids are ones an
/// earlier build admitted, before the commit bounded a decision's object id at
/// 512 bytes.
#[tokio::test]
async fn a_reply_past_its_byte_cap_answers_unresolved_for_the_rest() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let scope_a = daemon.project_scope_id().await;
    let wide = |label: &str, head_bytes: usize| {
        let first = format!("{label}{}", "a".repeat(43_652 - label.len()));
        let head = format!("{label}{}", "h".repeat(head_bytes - label.len()));
        let middle = format!("chain-{label}-1");
        let mut specs = [0, 1, 2].map(|index| chain_spec(label, index, &scope_a));
        specs[0].object_id.clone_from(&first);
        specs[2].object_id.clone_from(&head);
        let replaced = [None, Some(first.as_str()), Some(middle.as_str())];
        for (index, (spec, replaced)) in specs.into_iter().zip(replaced).enumerate() {
            kernel::earlier_build_ids::admit(|| {
                store.commit(intent(&format!("wide-{label}-{index}")), |envelope| {
                    match replaced {
                        None => envelope.insert_decision(spec).map(drop)?,
                        Some(replaced) => envelope.correct_decision(replaced, spec).map(drop)?,
                    }
                    Ok(String::new())
                })
            })
            .unwrap();
        }
        (past(resolved(&first, &head, &first, 3, true), 2), middle)
    };

    let (entry, middle) = wide("w", 43_653);
    let chains = daemon.chain(&[middle.as_str(); 64]).await;
    assert_eq!(chains["chains"], json!(vec![entry.clone(); 64]));

    let (longer_entry, longer) = wide("v", 43_654);
    let mut ids = vec![longer.as_str()];
    ids.extend([middle.as_str(); 63]);
    let chains = daemon.chain(&ids).await;
    let mut expected = vec![longer_entry];
    expected.extend(vec![entry; 62]);
    expected.push(json!({"state": "unresolved"}));
    assert_eq!(chains["chains"], json!(expected));
    daemon.handler.shutdown().await.unwrap();
}

/// An observation's correction resolves as a decision's does: the walk and
/// the predecessor read select on registry columns for every kind, and an
/// observation's own row supplies the scope the walk tests.
#[tokio::test]
async fn a_corrected_observation_resolves_to_its_successor() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let scope_a = daemon.project_scope_id().await;
    let mut first = code_observation(1, "observed-lineage");
    first.scope_id = Some(scope_a.clone());
    let mut second = code_observation(2, "observed-lineage");
    second.scope_id = Some(scope_a);
    second.source_revision = 2;
    store
        .commit(intent("observe"), |envelope| {
            envelope.insert_observation(first)?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("observe-again"), |envelope| {
            envelope.correct_observation("observation-object-1", second)?;
            Ok(String::new())
        })
        .unwrap();
    let entry = past(
        resolved(
            "observation-object-1",
            "observation-object-2",
            "observation-object-1",
            2,
            true,
        ),
        1,
    );
    assert_eq!(
        daemon
            .chain(&["observation-object-1", "observation-object-2"])
            .await["chains"],
        json!([entry, entry])
    );
    daemon.handler.shutdown().await.unwrap();
}

/// A store that fails inside a walk fails the request: `chain-e-0` and
/// `chain-g-0`, a predecessor of the merge that made `chain-g-5`, are under a
/// scope of their own that names the project, and once that scope's term no
/// longer decodes, the step onto `chain-e-0` from `chain-e-1`, the named
/// `chain-e-0` itself, and the merge's scope test from `chain-g-5` each answer
/// `store_unsupported` with no entries, also behind an unwritten id.
#[tokio::test]
async fn a_store_failure_inside_a_walk_fails_the_request() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    let scope_a = daemon.project_scope_id().await;
    let root = daemon.project.canonicalize().unwrap();
    store
        .commit(intent("member-scope"), |envelope| {
            envelope.insert_scope(project_scope_spec(
                "scope-member",
                &sha256_hex(root.to_string_lossy().as_bytes()),
            ))?;
            Ok(String::new())
        })
        .unwrap();
    extend_chain(&store, "e", &scope_a, 0..=1);
    store
        .commit(intent("merge-sources"), |envelope| {
            envelope.insert_decision(chain_spec("g", 0, &scope_a))?;
            envelope.insert_decision(chain_spec("g", 1, &scope_a))?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("merge"), |envelope| {
            for source in ["chain-g-0", "chain-g-1"] {
                envelope.correct_decision(source, chain_spec("g", 5, &scope_a))?;
            }
            Ok(String::new())
        })
        .unwrap();
    for member in ["chain-e-0", "chain-g-0"] {
        place_decision_under(&store, member, "scope-member");
    }
    let ids = ["never-written", "chain-e-1", "chain-g-5"];
    let entry = past(resolved("chain-e-0", "chain-e-1", "chain-e-0", 2, true), 1);
    let merged = resolved("chain-g-5", "chain-g-5", "chain-g-5", 6, true);
    assert_eq!(
        daemon.chain(&ids).await["chains"],
        json!([absent(), entry, merged])
    );

    let damaged = core_connection(&daemon)
        .execute(
            "UPDATE scope_term SET exact_value=NULL, set_values=x'00ff' WHERE scope_id='scope-member'",
            [],
        )
        .unwrap();
    assert_eq!(damaged, 1);
    for failing in ["chain-e-1", "chain-e-0", "chain-g-5"] {
        let ids = ["never-written", failing];
        let failed = daemon
            .call(daemon.route, chain_request(&daemon.project, SESSION, &ids))
            .await;
        assert_state(&failed, "unavailable", Some("store_unsupported"));
        assert!(failed.get("chains").is_none(), "{failing}: {failed}");
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A lookup of 64 ids is served and leaves the commit log's tip where it was;
/// a commit moves it, so the comparison can see a write (KR4).
#[tokio::test]
async fn a_lookup_of_sixty_four_ids_appends_nothing_to_the_commit_log() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    daemon
        .commit(
            "revise",
            vec![supersede_decision(1, decision_spec(2))],
            vec![],
        )
        .await;
    let unwritten: Vec<String> = (0..62).map(|index| format!("never-{index}")).collect();
    let mut ids = vec!["decision-object-1", "decision-object-2"];
    ids.extend(unwritten.iter().map(String::as_str));
    let tip = daemon.tip();
    let chains = daemon.chain(&ids).await;
    assert_eq!(daemon.tip(), tip);
    let entries = chains["chains"].as_array().unwrap();
    assert_eq!(entries.len(), 64);
    let entry = past(
        candidate(
            "decision-object-1",
            "decision-object-2",
            "decision-object-1",
            2,
        ),
        1,
    );
    assert_eq!(entries[..2], [entry.clone(), entry]);
    assert!(entries[2..].iter().all(|entry| *entry == absent()));
    daemon
        .commit("create-3", vec![insert_decision(3)], vec![])
        .await;
    assert_eq!(daemon.tip(), tip + 1);
    daemon.handler.shutdown().await.unwrap();
}

/// A request with no ids, with 65, without the field, with an unknown field or
/// with a `head_hidden` that is no boolean is refused as invalid parameters.
#[tokio::test]
async fn a_chain_request_outside_its_shape_is_refused() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let too_many: Vec<String> = (0..65).map(|index| format!("never-{index}")).collect();
    let too_many: Vec<&str> = too_many.iter().map(String::as_str).collect();
    let mut missing = chain_request(&daemon.project, SESSION, &[]);
    missing.as_object_mut().unwrap().remove("ids");
    let mut unknown = chain_request(&daemon.project, SESSION, &["never-written"]);
    unknown["idz"] = json!([]);
    let mut no_boolean = chain_request(&daemon.project, SESSION, &["never-written"]);
    no_boolean["head_hidden"] = json!("true");
    for request in [
        chain_request(&daemon.project, SESSION, &[]),
        chain_request(&daemon.project, SESSION, &too_many),
        missing,
        unknown,
        no_boolean,
    ] {
        let outcome = daemon
            .handler
            .dispatch_value_for_test(daemon.route, request)
            .await;
        assert!(
            matches!(&outcome, PreparedOutcome::Error { code, .. } if code == "invalid_params"),
            "{outcome:?}"
        );
    }
    daemon.handler.shutdown().await.unwrap();
}

// ---------------------------------------------------------------------------
// A route whose memory is off
// ---------------------------------------------------------------------------

/// Turns memory off in the own configuration of the project at `root`, for the routes opened there from now on.
fn turn_memory_off(root: &Path) {
    fs::create_dir_all(root.join(".eidnara")).unwrap();
    let text = json!({"memory": {"enabled": false}}).to_string();
    fs::write(root.join(".eidnara/eidnara.jsonc"), text).unwrap();
}

impl Daemon {
    async fn bind_as(&self, channel: u16, harness: &str) -> RouteHandle {
        let route = RouteHandle { channel, epoch: 1 };
        let identity = route_identity(&self.project, harness, SESSION);
        assert!(matches!(
            self.handler.bind(route, identity).await,
            BindOutcome::Accept
        ));
        route
    }

    /// The answer to `request` and the units the handler submitted for it: every store read of `kernel.read` and
    /// `kernel.chain` runs in one.
    async fn call_counting_units(&self, route: RouteHandle, request: Value) -> (Value, usize) {
        let (outcome, units) = self
            .handler
            .dispatch_value_for_test_observed(route, request, false)
            .await;
        let PreparedOutcome::Response(output) = outcome else {
            panic!("kernel route answered {outcome:?}");
        };
        (response_json(&output), units)
    }

    /// Checks that `route` answers each form of `kernel.read` with a page of no row at snapshot 0, `kernel.chain`
    /// with `absent` and `retrieval.query` with `disabled`, each without a store read, and still refuses a request
    /// that fails the route's checks or its own.
    async fn assert_serves_no_memory(&self, route: RouteHandle) {
        let root = &self.project;
        for form in memory_read_forms() {
            let page = json!({
                "gated": form.get("gated").is_some(),
                "known_as_of": 0,
                "rows": [],
                "state": {"kind": "available"},
                "tip": 0,
                "truncated": false,
            });
            let answer = self
                .call_counting_units(route, read_with(root, &form))
                .await;
            assert_eq!(answer, (page, 0), "{form}");
        }
        let ids = ["decision-object-1", "never-written", "decision-object-1"];
        let request = chain_request(root, SESSION, &ids);
        let chains = json!({
            "chains": [absent(), absent(), absent()],
            "state": {"kind": "available"},
        });
        assert_eq!(self.call_counting_units(route, request).await, (chains, 0));
        let request = since_request(root, SESSION, "decision-object-1", 1);
        let nothing = json!({"state": {"kind": "available"}});
        assert_eq!(self.call_counting_units(route, request).await, (nothing, 0));

        let too_many = vec!["never-written"; 65];
        let mut no_session = read_with(root, &json!({}));
        no_session.as_object_mut().unwrap().remove("session_id");
        let mut no_root = read_with(root, &json!({}));
        no_root.as_object_mut().unwrap().remove("project_root");
        for (code, request) in [
            ("bad_request", no_session),
            ("invalid_params", no_root),
            (
                "session_mismatch",
                read_request(root, "session-b", "explicit_search", None),
            ),
            ("session_mismatch", chain_request(root, "session-b", &ids)),
            (
                "invalid_params",
                read_with(root, &json!({"object_ids": too_many})),
            ),
            (
                "invalid_params",
                read_with(root, &json!({"matching": "-", "decisions_of": DOMAIN})),
            ),
            ("invalid_params", read_with(root, &json!({"unknown": true}))),
            ("invalid_params", chain_request(root, SESSION, &[])),
            ("invalid_params", chain_request(root, SESSION, &too_many)),
            ("invalid_params", chain_with_an_unknown_member(root)),
        ] {
            let shown = request.to_string();
            let (outcome, units) = self
                .handler
                .dispatch_value_for_test_observed(route, request, false)
                .await;
            assert!(
                matches!(&outcome, PreparedOutcome::Error { code: refused, .. } if refused == code),
                "{shown}: {outcome:?}"
            );
            assert_eq!(units, 0, "{shown}");
        }
        let elsewhere = root.join("elsewhere");
        for (reason, request) in [
            (
                "invalid_input",
                read_with(root, &json!({"surface": "no-such-surface"})),
            ),
            ("invalid_input", read_with(root, &json!({"as_of": -1}))),
            ("project_mismatch", read_with(&elsewhere, &json!({}))),
            ("project_mismatch", chain_request(&elsewhere, SESSION, &ids)),
            (
                "project_mismatch",
                route_request("retrieval.query", SESSION, &elsewhere),
            ),
        ] {
            let (answer, units) = self.call_counting_units(route, request).await;
            assert_state(&answer, "invalid", Some(reason));
            assert_eq!(units, 0, "{answer}");
        }
        let ranking = route_request("retrieval.query", SESSION, root);
        let ranked = self.call_counting_units(route, ranking).await;
        let disabled = json!({"kind": "terminal", "terminal": "disabled"});
        assert_eq!(ranked, (disabled, 0));
    }

    /// Checks that `route` refuses a commit, its preview, a body that holds no commit and each of the requests that the
    /// store has `applied` by the admission policy, and that a root of another project is refused ahead of that. None of
    /// them is a commit of the marks that such a route serves.
    async fn assert_refuses_a_commit(&self, route: RouteHandle, applied: &[Value]) {
        let commit = |root, operation| {
            commit_request(root, SESSION, "with-memory-off", vec![operation], vec![])
        };
        let mut preview = commit(
            &self.project,
            disposition("decision-object-1", "mark_disputed"),
        );
        preview["preview"] = json!(true);
        for request in [
            commit(&self.project, insert_decision(2)),
            preview,
            route_request("kernel.commit", SESSION, &self.project),
        ]
        .iter()
        .chain(applied)
        {
            // The whole answer, so that no member tells this refusal from another of the admission policy.
            let refused = json!({"state": {"kind": "invalid", "reason": "admission_policy"}});
            assert_eq!(
                self.call(route, request.clone()).await,
                refused,
                "{request}"
            );
        }
        let foreign = commit(&self.project.join("elsewhere"), insert_decision(2));
        let answer = self.call(route, foreign).await;
        assert_state(&answer, "invalid", Some("project_mismatch"));
    }
}

/// A chain request within its bounds that holds a member the route does not know.
fn chain_with_an_unknown_member(root: &Path) -> Value {
    let mut request = chain_request(root, SESSION, &["decision-object-1"]);
    request["unknown"] = json!(true);
    request
}

/// Runs `round` until one round leaves the two counts of `readers` where they stood. The daemon's own passes take
/// readers too and stand five seconds apart at the least, so the rounds go on for twice that at the most. A request
/// that takes a reader moves a count at every round. A read that a daemon makes once, for its first such request, goes
/// unseen. A round opens its routes from the channel it is given up.
async fn assert_takes_no_reader(
    readers: impl Fn() -> (usize, usize),
    mut round: impl AsyncFnMut(u16),
) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
    let mut channel = 21;
    loop {
        let before = readers();
        round(channel).await;
        let after = readers();
        if after == before {
            return;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "a reader was taken with memory off at each round, the last from {before:?} to {after:?}"
        );
        channel += 10;
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}

/// The members of the forms of `kernel.read`: plain, at a snapshot of each surface the gateway does not read, at a
/// snapshot above any tip, which the store alone could refuse, at snapshot 0, the least a route serves, behind a
/// position ahead of every row, gated, by ids and matching.
fn memory_read_forms() -> [Value; 9] {
    [
        json!({}),
        json!({"as_of": 1, "surface": "auto_inject"}),
        json!({"as_of": 1, "surface": "auto_search"}),
        json!({"as_of": 1_000_000}),
        json!({"as_of": 0}),
        json!({"before": {"created_commit_seq": 1_000_000, "object_id": ""}}),
        json!({"gated": true}),
        json!({"object_ids": ["decision-object-1"]}),
        json!({"matching": "decision", "decisions_of": DOMAIN}),
    ]
}

/// A read of the `explicit_search` surface at `root` with `members` in place of or beside the plain request's.
fn read_with(root: &Path, members: &Value) -> Value {
    let mut request = read_request(root, SESSION, "explicit_search", None);
    let members = members.as_object().unwrap().clone();
    request.as_object_mut().unwrap().extend(members);
    request
}

/// On a route opened while the project's configuration turns memory off, `kernel.read` and `kernel.chain` answer as
/// for a project with no memory, whatever harness opened it, and `retrieval.query` ranks nothing. A gate keyed on
/// the gateway's harness word serves the row to the plugins' routes, one keyed on its surface answers another surface
/// at the store's snapshot, and one that reads the store first submits a unit or takes a reader of the store, also
/// where it then drops what it read. `kernel.commit` writes on a `cli` route alone, but for the marks of section 7.12: one that
/// runs a preview ahead of its refusal takes a reader, and one that writes ahead of it moves the store's tip. One that
/// looks for a receipt ahead of its refusal answers a commit that was applied, and its preview, from what the store
/// recorded.
#[tokio::test]
async fn a_route_whose_memory_is_off_reads_a_project_with_no_memory() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let commit =
        |key, operation| commit_request(&daemon.project, SESSION, key, vec![operation], vec![]);
    let kept = commit("kept", insert_decision(1));
    assert_state(
        &daemon.call(daemon.route, kept.clone()).await,
        "available",
        None,
    );
    // A reader of the store is taken through its plain lock or under a request's budget, and either way moves one of
    // these two counts. A served read moves the second, and `a_served_read_takes_no_reader_through_the_plain_lock`
    // holds that a plain read moves the first.
    let readers = || {
        (
            store.plain_reader_acquisitions_for_test(),
            store.controlled_acquisitions_for_test(),
        )
    };
    for form in memory_read_forms() {
        if form.get("gated").is_none() && form.get("as_of").is_none() {
            let request = read_with(&daemon.project, &form);
            let before = readers();
            let (read, units) = daemon.call_counting_units(daemon.route, request).await;
            assert_eq!(object_ids(&read), ["decision-object-1"], "{form}");
            assert_eq!(units, 1, "{form}");
            assert_ne!(readers().1, before.1, "{form}");
        }
    }
    // The route serves snapshot 0, and the store refuses one below it with the words the other routes below refuse it
    // with.
    let least = daemon.read("explicit_search", Some(0)).await;
    assert_state(&least, "available", None);
    let below = daemon.read("explicit_search", Some(-1)).await;
    assert_state(&below, "invalid", Some("invalid_input"));
    // A preview takes dispositions alone, so a preview of a recorded commit is one of this mark.
    let mark = commit("marked", disposition("decision-object-1", "mark_disputed"));
    assert_state(
        &daemon.call(daemon.route, mark.clone()).await,
        "available",
        None,
    );
    let mut mark_preview = mark.clone();
    mark_preview["preview"] = json!(true);
    let applied = [kept, mark, mark_preview];

    turn_memory_off(&daemon.project);
    let tip = store.tip().unwrap();
    assert_takes_no_reader(readers, async |channel| {
        let mut plugins = Vec::new();
        for (offset, harness) in [(0, "opencode"), (1, "pi"), (2, "another-harness")] {
            let route = daemon.bind_as(channel + offset, harness).await;
            daemon.assert_serves_no_memory(route).await;
            plugins.push(route);
        }
        let observer = daemon.bind_as(channel + 3, "cli").await;
        daemon.assert_serves_no_memory(observer).await;
        for route in plugins {
            daemon.assert_refuses_a_commit(route, &applied).await;
        }
    })
    .await;
    let observer = daemon.bind_as(20, "cli").await;
    assert_eq!(store.tip().unwrap(), tip, "a refused commit wrote");

    // The receipts are there to answer from: a route that may commit replays each of the three.
    for route in [observer, daemon.route] {
        for request in &applied {
            let replayed = daemon.call(route, request.clone()).await;
            assert_eq!(replayed["receipt"]["replayed"], true, "{replayed}");
        }
    }
    let write = commit("written-with-memory-off", insert_decision(2));
    assert_state(&daemon.call(observer, write).await, "available", None);
    // The route opened while memory was on serves both rows.
    let read = daemon.read("explicit_search", None).await;
    assert_eq!(
        object_ids(&read),
        ["decision-object-1", "decision-object-2"]
    );
    daemon.handler.shutdown().await.unwrap();
}

/// The same answers stand where the store did not open, so neither they nor the refusals tell the store's state. A
/// route whose memory is on answers `unavailable` there, ahead of its request's own checks. A gate behind the store's
/// state answers `unavailable` on both routes, and a build that checks the body first on every route refuses the
/// malformed requests of both.
#[tokio::test]
async fn a_route_whose_memory_is_off_answers_the_same_where_the_store_did_not_open() {
    let data = tempfile::tempdir().unwrap();
    write_unreadable_kernel_file(&dev_descriptor_at(data.path().to_str().unwrap()));
    let handler = Handler::new().without_user_tier_for_test();
    let daemon = Daemon::start_in(data, handler, KernelState::Unavailable).await;

    turn_memory_off(&daemon.project);
    let off = daemon.bind_as(21, "opencode").await;
    daemon.assert_serves_no_memory(off).await;
    daemon.assert_refuses_a_commit(off, &[]).await;

    for request in [
        read_with(&daemon.project, &json!({})),
        read_with(&daemon.project, &json!({"unknown": true})),
        chain_request(&daemon.project, SESSION, &["decision-object-1"]),
        chain_request(&daemon.project, SESSION, &[]),
        chain_with_an_unknown_member(&daemon.project),
        route_request("retrieval.query", SESSION, &daemon.project),
        route_request("kernel.commit", SESSION, &daemon.project),
    ] {
        let answer = daemon.call(daemon.route, request).await;
        assert_state(&answer, "unavailable", Some("store_unsupported"));
    }
    daemon.handler.shutdown().await.unwrap();
}

/// A gateway's route opened over a configuration file that could not be read whole answers as one whose memory is
/// off, and asks nothing of the store: it submits no unit and takes no reader, and it answers the same where the
/// store did not open. A gate that reads the store and drops the rows gives a gateway the same answers. The
/// route opened ahead of the fault is the control that the row is there to read.
#[tokio::test]
async fn a_gateways_route_over_an_unread_file_asks_nothing_of_the_store() {
    fn empty_the_file(root: &Path) {
        fs::create_dir_all(root.join(".eidnara")).unwrap();
        fs::write(root.join(".eidnara/eidnara.jsonc"), "").unwrap();
    }
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let commit = daemon.commit("kept", vec![insert_decision(1)], vec![]);
    assert_state(&commit.await, "available", None);
    let readers = || {
        (
            store.plain_reader_acquisitions_for_test(),
            store.controlled_acquisitions_for_test(),
        )
    };
    empty_the_file(&daemon.project);
    assert_takes_no_reader(readers, async |channel| {
        let gateway = daemon.bind_as(channel, "cli").await;
        daemon.assert_serves_no_memory(gateway).await;
    })
    .await;
    let request = read_with(&daemon.project, &json!({}));
    let (read, units) = daemon.call_counting_units(daemon.route, request).await;
    assert_eq!(
        (object_ids(&read), units),
        (vec!["decision-object-1".to_owned()], 1)
    );
    daemon.handler.shutdown().await.unwrap();

    let data = tempfile::tempdir().unwrap();
    write_unreadable_kernel_file(&dev_descriptor_at(data.path().to_str().unwrap()));
    let handler = Handler::new().without_user_tier_for_test();
    let daemon = Daemon::start_in(data, handler, KernelState::Unavailable).await;
    empty_the_file(&daemon.project);
    let gateway = daemon.bind_as(21, "cli").await;
    daemon.assert_serves_no_memory(gateway).await;
    daemon.handler.shutdown().await.unwrap();
}

/// R1: every reader a served `kernel.read` takes runs its statements on the limited reader, under its request's
/// budget. The kernel counts the readers whose statements run on the plain connection, taken through its plain lock
/// or under a budget that bounds the wait alone. The count stands still across a
/// page read that reads a decision behind its chunk (the page's tip, chunk, scope terms and unread decisions), a
/// read by ids (its tip, rows, scope terms, payload sizes and decisions) and a served gated read (the gate's tip
/// and outbox lag ahead of the page), and it moves at a plain read. A route that called a plain kernel read, or one
/// that bounds its wait alone, at one of those reads moves it at every read.
#[tokio::test]
async fn a_served_read_takes_no_reader_through_the_plain_lock() {
    // Over the 64 KiB a chunk carries inline, so a page reads this decision's text behind its chunk.
    const LARGE: usize = 100 * 1024;
    const LARGE_ID: &str = "store-decision-object-1000";

    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    let seeded = daemon
        .commit("seed", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&seeded, "available", None);
    let scope_id = daemon.project_scope_id().await;
    commit_admitted(
        &store,
        "large",
        vec![sized_decision(1000, Some(&scope_id), LARGE)],
    );
    daemon.register_caught_up_consumer("projector");

    let plain = || store.plain_reader_acquisitions_for_test();
    let before = plain();
    store.tip().unwrap();
    assert!(plain() > before, "a plain read moves the count");
    let before = plain();
    store
        .tip_within_budget(&kernel::applicability::EvalBudget::unbounded())
        .unwrap();
    assert!(
        plain() > before,
        "a read that bounds its wait alone moves the count"
    );

    let page = read_request(&daemon.project, SESSION, "explicit_search", None);
    let mut by_ids = page.clone();
    by_ids["object_ids"] = json!(["decision-object-1", LARGE_ID]);
    let gated = gated_read_request(&daemon.project, "explicit_search", 1);
    // Both rows hold the term. A page asked with `top` counts them and reads the newer by id, or reads best first.
    let mut counts = page.clone();
    counts["matching"] = json!("because");
    counts["decisions_of"] = json!(DOMAIN);
    counts["top"] = json!(1);
    let mut best_first = counts.clone();
    best_first["room"] = json!(2);
    let both = ["decision-object-1", LARGE_ID];
    for (name, request, ids, count) in [
        ("page", page, &both[..], None),
        ("by ids", by_ids, &both, None),
        ("gated", gated, &both, None),
        ("counts", counts, &both[1..], Some("ranked")),
        ("best first", best_first, &both[1..], Some("ranked_at_most")),
    ] {
        // This fixture turns the facts sampler off. One pass of the memory reviewer's lifecycle takes the plain lock
        // several times and can span reads in a row; its passes stand five seconds apart at the least, so the reads go
        // on until one runs clear of a pass, for twice that at the most. A route that takes a plain reader moves the
        // count at every read.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let mut moved = Vec::new();
        while !moved.contains(&0) && std::time::Instant::now() < deadline {
            let before = plain();
            let read = daemon.call(daemon.route, request.clone()).await;
            assert_state(&read, "available", None);
            assert_eq!(object_ids(&read), ids, "{name}");
            if let Some(count) = count {
                assert_eq!(read[count], 2, "{name}");
            }
            let large = read["rows"]
                .as_array()
                .unwrap()
                .iter()
                .find(|row| row["object"]["object_id"] == LARGE_ID)
                .unwrap();
            assert_eq!(
                large["decision"]["payload"]["summary"]
                    .as_str()
                    .map(str::len),
                Some(LARGE),
                "{name}"
            );
            moved.push(plain() - before);
        }
        assert!(
            moved.contains(&0),
            "{name}: readers off the limited reader at each of {} reads, the first {:?}",
            moved.len(),
            &moved[..moved.len().min(8)]
        );
    }
    daemon.handler.shutdown().await.unwrap();
}

/// `explicit_search` serves heads with policy revision 0; the kernel's prior
/// loader refuses their admission rows.
#[tokio::test]
async fn a_labeled_head_whose_own_admission_the_loader_refuses_is_disputed() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    for index in [1, 2] {
        let created = daemon
            .commit(
                &format!("create-{index}"),
                vec![insert_decision(index)],
                vec![],
            )
            .await;
        assert_state(&created, "available", None);
    }
    let stale = daemon
        .commit(
            "stale",
            vec![disposition("decision-object-1", "mark_stale")],
            vec![],
        )
        .await;
    assert_state(&stale, "available", None);
    assert_eq!(stored_disposition(&daemon, "decision-object-1"), "stale");
    core_connection(&daemon)
        .execute(
            "UPDATE admission_decisions SET policy_revision=0
             WHERE subject_object_id='decision-object-1'",
            [],
        )
        .unwrap();
    let read = daemon.read("explicit_search", None).await;
    assert_eq!(
        object_ids(&read),
        ["decision-object-1", "decision-object-2"]
    );
    assert!(
        read["rows"]
            .as_array()
            .unwrap()
            .iter()
            .all(|row| row["labeled"] == true),
        "{read}"
    );
    let mut refused = resolved(
        "decision-object-1",
        "decision-object-1",
        "decision-object-1",
        1,
        true,
    );
    refused["caution"] = json!("disputed");
    let chains = daemon
        .chain(&["decision-object-1", "decision-object-2"])
        .await;
    assert_eq!(
        chains["chains"],
        json!([
            refused,
            candidate(
                "decision-object-2",
                "decision-object-2",
                "decision-object-2",
                2,
            ),
        ])
    );
    // The surface serves both, so a request that asks for `head_hidden` is told it of neither.
    let ids = ["decision-object-1", "decision-object-2"];
    let told = daemon.chain_saying_hidden(&ids, json!(true)).await;
    assert_eq!(serde_json::from_slice::<Value>(&told).unwrap(), chains);
    daemon.handler.shutdown().await.unwrap();
}

/// The own admission is read for a labeled head alone: a hidden head and a head served with no label resolve with
/// no caution, also once the kernel's loader refuses the own admission rows of each. A route that read the own
/// admission of every served head, or of every head, would answer `disputed` for one of them. Nor do the entries
/// change once those own rows hold text that is not UTF-8, a store error for the loader: a route that read the own
/// admission ahead of the surface's verdict and handed on every error but the policy's would fail the lookup.
/// A request that asks for `head_hidden` is told it of the hidden head alone, in each of these states, and a request
/// that leaves the member out or sends `false` is answered in the bytes of a daemon that knows no such member.
#[tokio::test]
async fn a_hidden_head_and_one_served_with_no_label_resolve_with_no_caution() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let mut secret = decision_spec(1);
    secret["sensitivity"] = json!("secret");
    let created = daemon
        .commit(
            "create",
            vec![json!({"op": "insert_decision", "spec": secret})],
            vec![],
        )
        .await;
    assert_state(&created, "available", None);
    assert_eq!(stored_disposition(&daemon, "decision-object-1"), "active");
    assert!(object_ids(&daemon.read("explicit_search", None).await).is_empty());
    let scope_id: String = core_connection(&daemon)
        .query_row(
            "SELECT scope_id FROM decisions WHERE object_id='decision-object-1'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    daemon
        .store()
        .commit(intent("verified"), |envelope| {
            envelope.insert_observation(code_observation(1, "verified-lineage"))?;
            envelope.insert_decision(store_decision(1, &scope_id, "verified-lineage"))?;
            envelope.record_admission(admission(
                "store-decision-object-1",
                EventKind::CodeObserved,
                Some("observation-object-1"),
                (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
            ))?;
            Ok(String::new())
        })
        .unwrap();
    let unlabeled = |read: &Value| {
        assert_eq!(object_ids(read), ["store-decision-object-1"]);
        assert_eq!(read["rows"][0]["labeled"], false, "{read}");
    };
    unlabeled(&daemon.read("explicit_search", None).await);
    let ids = ["decision-object-1", "store-decision-object-1"];
    let entries = json!([
        resolved(
            "decision-object-1",
            "decision-object-1",
            "decision-object-1",
            1,
            true,
        ),
        resolved(
            "store-decision-object-1",
            "store-decision-object-1",
            "store-decision-object-1",
            1,
            true,
        ),
    ]);
    assert_eq!(daemon.chain(&ids).await["chains"], entries);
    let untold = HIDDEN_THEN_SERVED.replace(r#""head_hidden":true,"#, "");
    let asked = async || {
        let told = daemon.chain_saying_hidden(&ids, json!(true)).await;
        assert_eq!(String::from_utf8(told).unwrap(), HIDDEN_THEN_SERVED);
        let unasked = daemon.chain_bytes(&ids).await;
        assert_eq!(String::from_utf8(unasked).unwrap(), untold);
        let with_false = daemon.chain_saying_hidden(&ids, json!(false)).await;
        assert_eq!(String::from_utf8(with_false).unwrap(), untold);
    };
    asked().await;
    let refused = core_connection(&daemon)
        .execute(
            "UPDATE admission_decisions SET policy_revision=0
             WHERE subject_object_id IN ('decision-object-1','store-decision-object-1')",
            [],
        )
        .unwrap();
    assert!(refused >= 2, "{refused} own admission rows");
    unlabeled(&daemon.read("explicit_search", None).await);
    assert_eq!(daemon.chain(&ids).await["chains"], entries);
    asked().await;
    let unreadable = core_connection(&daemon)
        .execute(
            "UPDATE admission_decisions SET outcome=CAST(x'ff' AS TEXT)
             WHERE subject_object_id IN ('decision-object-1','store-decision-object-1')",
            [],
        )
        .unwrap();
    assert!(unreadable >= 2, "{unreadable} own admission rows");
    unlabeled(&daemon.read("explicit_search", None).await);
    assert_eq!(daemon.chain(&ids).await["chains"], entries);
    asked().await;
    daemon.handler.shutdown().await.unwrap();
}

/// The answer to a request that asks for `head_hidden`, in its bytes: for a head that the surface hides and one that
/// it serves with no label, and for a head whose id the redactor flags, a labeled one and a retired one. The hidden
/// head alone carries the member.
const HIDDEN_THEN_SERVED: &str = r#"{"chains":[{"first_id":"decision-object-1","head_first_id":"decision-object-1","head_hidden":true,"head_hops":0,"head_id":"decision-object-1","head_live":true,"head_revision":1,"state":"resolved"},{"first_id":"store-decision-object-1","head_first_id":"store-decision-object-1","head_hops":0,"head_id":"store-decision-object-1","head_live":true,"head_revision":1,"state":"resolved"}],"state":{"kind":"available"}}"#;
const FLAGGED_LABELED_RETIRED: &str = r#"{"chains":[{"caution":"disputed","first_id":"AKIAQ7RSTUVWXYZ23456","head_first_id":"AKIAQ7RSTUVWXYZ23456","head_hops":0,"head_id":"AKIAQ7RSTUVWXYZ23456","head_live":true,"head_revision":1,"state":"resolved"},{"caution":"inferred","first_id":"decision-object-1","head_first_id":"decision-object-1","head_hops":0,"head_id":"decision-object-1","head_live":true,"head_revision":1,"state":"resolved"},{"first_id":"decision-object-2","head_first_id":"decision-object-2","head_hops":0,"head_id":"decision-object-2","head_live":false,"head_revision":2,"state":"resolved"}],"state":{"kind":"available"}}"#;

#[tokio::test]
async fn a_served_head_whose_id_the_redactor_flags_is_disputed() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let created = daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&created, "available", None);
    let flagged = "AKIAQ7RSTUVWXYZ23456";
    core_connection(&daemon)
        .execute_batch(&format!(
            "CREATE TEMP TABLE o AS SELECT * FROM object_registry WHERE object_id='decision-object-1';
             UPDATE o SET object_id='{flagged}';
             INSERT INTO object_registry SELECT * FROM o;
             CREATE TEMP TABLE d AS SELECT * FROM decisions WHERE object_id='decision-object-1';
             UPDATE d SET decision_id='{flagged}', object_id='{flagged}';
             INSERT INTO decisions SELECT * FROM d;
             CREATE TEMP TABLE a AS SELECT * FROM admission_decisions
               WHERE subject_object_id='decision-object-1';
             UPDATE a SET admission_decision_id=admission_decision_id||'-flagged',
                          subject_object_id='{flagged}';
             INSERT INTO admission_decisions SELECT * FROM a;"
        ))
        .unwrap();
    let read = daemon.read("explicit_search", None).await;
    assert!(
        read["rows"]
            .as_array()
            .unwrap()
            .iter()
            .any(|row| row["object"]["object_id"] == flagged && row["labeled"] == true),
        "{read}"
    );
    let mut disputed = resolved(flagged, flagged, flagged, 1, true);
    disputed["caution"] = json!("disputed");
    let chains = daemon.chain(&[flagged, "decision-object-1"]).await;
    assert_eq!(
        chains["chains"],
        json!([
            disputed,
            candidate(
                "decision-object-1",
                "decision-object-1",
                "decision-object-1",
                1,
            ),
        ])
    );
    // Asked for `head_hidden`, the lookup says it of neither, nor of a head that was rejected and then retired.
    let gone = "decision-object-2";
    let retire = json!({"op": "retire_decision", "object_id": gone});
    let steps = [
        insert_decision(2),
        disposition(gone, "explicit_reject"),
        retire,
    ];
    for (step, operation) in steps.into_iter().enumerate() {
        let key = format!("gone-{step}");
        let committed = daemon.commit(&key, vec![operation], vec![]).await;
        assert_state(&committed, "available", None);
    }
    let ids = [flagged, "decision-object-1", gone];
    let told = daemon.chain_saying_hidden(&ids, json!(true)).await;
    assert_eq!(String::from_utf8(told).unwrap(), FLAGGED_LABELED_RETIRED);
    daemon.handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn a_store_error_reading_a_labeled_heads_own_admission_fails_the_lookup() {
    let daemon = Daemon::start().await;
    seed_domain(&daemon.store());
    let created = daemon
        .commit("create", vec![insert_decision(1)], vec![])
        .await;
    assert_state(&created, "available", None);
    let stale = daemon
        .commit(
            "stale",
            vec![disposition("decision-object-1", "mark_stale")],
            vec![],
        )
        .await;
    assert_state(&stale, "available", None);
    core_connection(&daemon)
        .execute(
            "UPDATE admission_decisions SET outcome=CAST(x'ff' AS TEXT)
             WHERE subject_object_id='decision-object-1'",
            [],
        )
        .unwrap();
    let read = daemon.read("explicit_search", None).await;
    assert_eq!(read["rows"][0]["labeled"], true, "{read}");
    let response = daemon
        .call(
            daemon.route,
            chain_request(&daemon.project, SESSION, &["decision-object-1"]),
        )
        .await;
    assert_state(&response, "unavailable", Some("store_unavailable"));
    assert!(response.get("chains").is_none(), "{response}");
    daemon.handler.shutdown().await.unwrap();
}

/// A daemon whose artifact store one failed file sync latched samples the block the fixture keys
/// `kernel_ingestion_fail_closed`, through the host's sanitizer, and keeps reporting it on later samples; the same
/// daemon read `false` before the fault, also with the capacity warning raised on its sampled facts. A member set by
/// the capacity warning, or cleared by a later sample, fails, and so does a latch that changes the health status.
#[tokio::test]
async fn a_latched_artifact_store_samples_the_recorded_latched_block() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/kernel-health-blocks.json"
    )))
    .unwrap();
    let daemon = Daemon::start().await;
    let store = daemon.handler.kernel_store_for_test().unwrap();
    daemon.register_caught_up_consumer("projector");
    let acked = insert_domains(&store, 1, 1);
    store.mark_outbox_published_through(2, 1).unwrap();
    store.acknowledge_outbox("projector", acked, 1).unwrap();
    daemon.handler.sample_kernel_health_for_test(now_ms()).await;
    let healthy = daemon.handler.health().await;
    assert_matches_fixture(
        &sanitized_kernel_block(&healthy),
        &fixture["healthy"],
        "healthy",
    );
    // The block's member is the latch alone: the store's own facts with the capacity warning raised still read false.
    let mut warned = store.facts(now_ms()).unwrap();
    warned.artifact_budget.warn = true;
    let block = daemon::kernel_routes::health::KernelFactsBlock::from_facts(&warned);
    assert!(block.artifact_warn, "the block carries the warning");
    assert!(!block.artifact_ingestion_fail_closed);

    let failed = store.ingest_artifact_with_fault_for_test(
        ingest_request("latch", b"latch", kernel::Sensitivity::Normal),
        kernel::ArtifactIngestFault::FileSync,
    );
    assert!(failed.is_err(), "the faulted ingest fails");
    for _ in 0..2 {
        daemon.handler.sample_kernel_health_for_test(now_ms()).await;
        let latched = daemon.handler.health().await;
        // The latch does not itself degrade `health`: the fixture's block holds the lag flag false, so the status
        // is the one this daemon reported before the fault.
        assert_eq!(
            latched.status, healthy.status,
            "the latch alone changes no health status"
        );
        assert_matches_fixture(
            &sanitized_kernel_block(&latched),
            &fixture["kernel_ingestion_fail_closed"],
            "kernel_ingestion_fail_closed",
        );
    }
    daemon.handler.shutdown().await.unwrap();
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hold {
    Nothing,
    ProjectTier,
    UserTier,
}

impl Hold {
    /// A table whose `enabled` the user's tier alone may set. Each case sets its own in the held project's tier, so each load of that tier reports a warning that names the case.
    fn user_only_table(self) -> &'static str {
        match self {
            Self::Nothing => "source_capture",
            Self::ProjectTier => "verifier",
            Self::UserTier => "contradiction_candidates",
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_held_tier_read_of_one_open_holds_no_other_route() {
    // The standing route's transform must trigger a config load for the tier-read hook to observe it, so this test sets a summarizer model in a user tier of its own.
    const CHILD: &str = "EIDNARA_TEST_HELD_TIER_READ_USER_CONFIG";
    if std::env::var_os(CHILD).is_none() {
        let output = user_tier_child::run_with_user_tier(
            stringify!(a_held_tier_read_of_one_open_holds_no_other_route),
            CHILD,
            r#"{ "history_summarizer": { "model": "model-a" } }"#,
        );
        let stderr = String::from_utf8_lossy(&output.stderr);
        for hold in [Hold::ProjectTier, Hold::UserTier] {
            let table = hold.user_only_table();
            let warning =
                format!("daemon: config warning: ignoring /{table}/enabled from project tier");
            assert!(
                stderr.contains(&warning),
                "{hold:?}: the held load reports its warnings: {stderr}"
            );
        }
        return;
    }
    // The control runs last: a thread writes the warnings and nothing flushes it at the exit, so each held case's warning has a case's time to get out.
    for hold in [Hold::ProjectTier, Hold::UserTier, Hold::Nothing] {
        others_are_served_beside(hold).await;
    }
}

async fn others_are_served_beside(hold: Hold) {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, mpsc};

    const BOUND: Duration = Duration::from_secs(30);

    let (begun, mut read_begun) = tokio::sync::mpsc::unbounded_channel();
    let (release, held) = mpsc::channel::<()>();
    let gate = Arc::new(Mutex::new(None));
    let standing_loads = Arc::new(AtomicUsize::new(0));
    let handler = Handler::new().with_tier_read_hook_for_test({
        let gate = Arc::clone(&gate);
        let standing_loads = Arc::clone(&standing_loads);
        move |project_root: Option<&Path>| {
            if project_root.is_some_and(|root| root.ends_with("project")) {
                standing_loads.fetch_add(1, Ordering::SeqCst);
            }
            let named = match hold {
                Hold::Nothing => false,
                Hold::ProjectTier => project_root.is_some_and(|root| root.ends_with("held")),
                Hold::UserTier => project_root.is_none(),
            };
            // The first named read behind the arming takes the receiver, so one read is held.
            let held: Option<mpsc::Receiver<()>> =
                named.then(|| gate.lock().unwrap().take()).flatten();
            if let Some(held) = held {
                begun.send(()).unwrap();
                // A failed assertion drops the sender, which releases the read as well.
                let _ = held.recv();
            }
        }
    });
    let daemon =
        Arc::new(Daemon::start_with(handler.with_open_load_bound_for_test(5 * BOUND)).await);
    *gate.lock().unwrap() = Some(held);

    let open = |name: &'static str, channel: u16| {
        let daemon = Arc::clone(&daemon);
        let root = daemon._data.path().join(name);
        fs::create_dir_all(&root).unwrap();
        let memory_off = name == "held";
        let tier = root.join(".eidnara/eidnara.jsonc");
        if memory_off {
            let table = hold.user_only_table();
            let text = json!({ "memory": { "enabled": false }, table: { "enabled": true } });
            fs::create_dir(root.join(".eidnara")).unwrap();
            fs::write(&tier, text.to_string()).unwrap();
        }
        tokio::spawn(async move {
            let route = RouteHandle { channel, epoch: 1 };
            let outcome = daemon
                .handler
                .bind(route, route_identity(&root, "pi", name))
                .await;
            assert!(matches!(outcome, BindOutcome::Accept), "{name}");
            let request = read_request(&root, name, "explicit_search", None);
            assert_state(&daemon.call(route, request).await, "available", None);
            // A route serves under the config its open loaded, the project's own tier included: the tier leaves memory on by now, and a load at the request would find it so. A tier that was removed would not do, since its opt-out stands in for the missing file. The memory tool answers on a route of a plugin's harness alone, so the opens bind as `pi`.
            let expected = if memory_off {
                fs::write(&tier, "{}").unwrap();
                "memory is off for this project"
            } else {
                "memory reads are served from canonical kernel state"
            };
            let memory = json!({ "name": "eidnara_memory", "arguments": { "action": "get" } });
            let answer = daemon.call(route, memory).await.to_string();
            assert!(answer.contains(expected), "{name}: {answer}");
        })
    };

    let held_open = open("held", 21);
    if hold != Hold::Nothing {
        tokio::time::timeout(BOUND, read_begun.recv())
            .await
            .expect("the held open reaches its tier read");
    }

    tokio::time::timeout(BOUND, open("unrelated", 22))
        .await
        .unwrap_or_else(|_| panic!("{hold:?}: the unrelated open has no answer"))
        .unwrap();
    let standing = tokio::spawn({
        let daemon = Arc::clone(&daemon);
        async move { daemon.read("explicit_search", None).await }
    });
    let standing = tokio::time::timeout(BOUND, standing)
        .await
        .unwrap_or_else(|_| panic!("{hold:?}: the standing route has no answer"))
        .unwrap();
    assert_state(&standing, "available", None);

    let loads_before = standing_loads.load(Ordering::SeqCst);
    let pass = tokio::spawn({
        let daemon = Arc::clone(&daemon);
        let request = json!({
            "method": "transform",
            "kind": "transform",
            "boundary": null,
            "base_revision": "held-tier-read",
            "serializer_profile": "owned-llmrunner",
            "session_id": SESSION,
            "render_config": "held-tier-read",
            "messages": [{
                "mid": "m1",
                "ordinal": 1,
                "ck": {
                    "role": "user",
                    "content": [{"kind": {"type": "text", "text": "live prompt"}}],
                    "meta": {"harness_id": "m1"}
                }
            }]
        });
        async move { daemon.call(daemon.route, request).await }
    });
    let pass = tokio::time::timeout(BOUND, pass)
        .await
        .unwrap_or_else(|_| panic!("{hold:?}: the standing route's pass has no answer"))
        .unwrap();
    assert_eq!(pass["status"], "ok", "{hold:?}: {pass}");
    assert!(
        standing_loads.load(Ordering::SeqCst) > loads_before,
        "{hold:?}: the pass loads the config: {pass}"
    );

    if hold != Hold::Nothing {
        assert!(!held_open.is_finished(), "{hold:?}: the read is still held");
    }
    drop(release);
    tokio::time::timeout(BOUND, held_open)
        .await
        .unwrap_or_else(|_| panic!("{hold:?}: the released open has no answer"))
        .unwrap();
    daemon.handler.shutdown().await.unwrap();
}

#[path = "kernel_routes/asking_project.rs"]
mod asking_project;
#[path = "kernel_routes/class_by_holder.rs"]
mod class_by_holder;
#[path = "kernel_routes/matching_pages.rs"]
mod matching_pages;
#[path = "support/user_tier_child.rs"]
mod user_tier_child;

/// CS2 at the daemon: each health answer says what the open store says of its refused commits at that answer, over
/// the sample it last took. A ready block carries the member set, with its cause, and cleared again with no new sample
/// and no change of the health status; a block ahead of the first sample, a stale one and a failed sample's carry it as
/// `true` alone, and a closed store's carries none. The daemon has given the store an observer, whose lines this does not
/// read. A member read at the sample alone, or one that degrades the health, fails here.
#[tokio::test]
async fn each_health_answer_carries_a_refused_commit_over_the_last_sample() {
    // SAFETY: this test binary registers, unregisters and frees no VFS, so SQLite's own VFSes stand under the
    // built-in names for the life of the process.
    unsafe { storage::log_sync_fault::install_log_sync_faults() };
    let fixture: serde_json::Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/kernel-health-blocks.json"
    )))
    .unwrap();
    let daemon = Daemon::start().await;
    let store = daemon.handler.kernel_store_for_test().unwrap();
    daemon.register_caught_up_consumer("projector");
    let acked = insert_domains(&store, 1, 1);
    store.mark_outbox_published_through(2, 1).unwrap();
    store.acknowledge_outbox("projector", acked, 1).unwrap();
    let root = kernel_root(&daemon.descriptor);
    let refuse = |cause: &str| {
        let fail = match cause {
            "no_space" => storage::log_sync_fault::fail_log_writes,
            "io_error" => storage::log_sync_fault::fail_log_syncs,
            _ => panic!("no fault gives {cause}"),
        };
        let fault = fail(&root, usize::MAX);
        let refused = store.commit(intent("refused"), |_| Ok(String::new()));
        assert_eq!(refused.map(|_| ()), Err(kernel::KernelError::Io));
        drop(fault);
    };
    let land = |key: &str| {
        let landed = store.commit(intent(key), |_| Ok(String::new())).unwrap();
        assert!(!landed.replayed);
    };
    let members = |block: &serde_json::Value| {
        ["commit_refused_for_storage", "commit_refusal_cause"].map(|name| block.get(name).cloned())
    };
    let set = |cause: &str| [Some(json!(true)), Some(json!(cause))];
    // An answer over a block with no facts: its state, its sample's time as the daemon gives it, and the members.
    let answered = async || {
        let health = daemon.handler.health().await;
        let block = sanitized_kernel_block(&health);
        (
            block["kernel_state"].clone(),
            kernel_block(&health)["sampled_at_ms"].clone(),
            members(&block),
        )
    };
    // A store keeps its first observer, so one given to the installed store is told of a transition only where the
    // daemon gave none.
    let told = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let late = std::sync::Arc::clone(&told);
    store.observe_refused_commits(move |_, _| {
        late.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    });

    // Ahead of the first sample.
    refuse("io_error");
    let starting = json!("starting");
    assert_eq!(
        answered().await,
        (starting.clone(), json!(null), set("io_error"))
    );
    land("lands-unsampled");
    assert_eq!(answered().await, (starting, json!(null), [None, None]));

    // Over a ready sample.
    daemon.handler.sample_kernel_health_for_test(now_ms()).await;
    let healthy = daemon.handler.health().await;
    refuse("no_space");
    let answer = daemon.handler.health().await;
    assert_eq!(answer.status, healthy.status);
    let block = sanitized_kernel_block(&answer);
    let name = "kernel_commit_refused_for_storage";
    assert_matches_fixture(&block, &fixture[name], name);
    let sampled_at = kernel_block(&healthy)["sampled_at_ms"].clone();
    assert_eq!(block["sampled_at_ms"], sampled_at, "no new sample");
    let request = json!({"method": "status", "session_id": "session-a"});
    let status = daemon.call(daemon.route, request).await;
    assert_eq!(members(&status["kernel"]), set("no_space"));
    land("lands-sampled");
    let block = sanitized_kernel_block(&daemon.handler.health().await);
    assert_matches_fixture(&block, &fixture["healthy"], "healthy");

    // Over a stale sample.
    let unavailable = json!("unavailable");
    daemon.handler.expire_kernel_health_for_test();
    refuse("io_error");
    assert_eq!(
        answered().await,
        (unavailable.clone(), sampled_at.clone(), set("io_error"))
    );
    land("lands-stale");
    assert_eq!(
        answered().await,
        (unavailable.clone(), sampled_at, [None, None])
    );

    // Over a failed sample: the store refuses a time below zero ahead of any read.
    daemon.handler.sample_kernel_health_for_test(-1).await;
    refuse("no_space");
    assert_eq!(
        answered().await,
        (unavailable.clone(), json!(-1), set("no_space"))
    );
    land("lands-failed");
    assert_eq!(
        answered().await,
        (unavailable.clone(), json!(-1), [None, None])
    );
    assert_eq!(told.load(std::sync::atomic::Ordering::SeqCst), 0);

    // A closed store.
    refuse("no_space");
    daemon.handler.shutdown().await.unwrap();
    let (state, _, members) = answered().await;
    assert_eq!((state, members), (unavailable, [None, None]));
}

/// Bytes, a question about them and its answers.
struct EgressRow {
    held: &'static str,
    digest: String,
    asserted: &'static str,
    owner: String,
    local: &'static str,
    remote: &'static str,
}

type HeldClass = (&'static str, Sensitivity, ProviderEgress);

/// Ingests `payload` and commits the decision `index` that cites it, for the project
/// of `b` or for the daemon's own. Returns the digest.
async fn hold(
    daemon: &Daemon,
    b: Option<&(RouteHandle, PathBuf)>,
    index: i64,
    payload: &str,
    (_, sensitivity, provider_egress): HeldClass,
) -> String {
    let key = index.to_string();
    let mut request = ingest_request(&key, payload.as_bytes(), sensitivity);
    request.provider_egress = provider_egress;
    let handle = daemon.store().ingest_artifact(request).unwrap();
    let cite = vec![citing_decision(index, &handle.evidence_id)];
    let committed = match b {
        Some((route, root)) => commit_b(daemon, *route, root, &key, cite).await,
        None => daemon.commit(&key, cite, vec![]).await,
    };
    assert_state(&committed, "available", None);
    assert!(is_live(
        &daemon.store(),
        &format!("decision-object-{index}")
    ));
    handle.digest
}

fn purge(daemon: &Daemon, digest: &str) {
    daemon
        .store()
        .delete_artifact(ArtifactDeletionRequest {
            intent: intent(digest),
            identity: ArtifactDeletionIdentity::Digest(digest.to_string()),
            kind: ArtifactDeletionKind::Purge,
            operator_id: Some("operator-1".to_string()),
            target_locator: Some("incident://egress-table".to_string()),
            reason: Some("purged by an operator".to_string()),
            deleted_at: 42,
        })
        .unwrap();
}

#[tokio::test]
async fn an_egress_decision_answers_by_the_routes_own_scope() {
    use ProviderEgress::{LocalOnly, RemoteAllowed};
    use Sensitivity::{Normal, Secret, Sensitive};

    let normal = ("normal", Normal, RemoteAllowed);
    let local_only = ("normal, local only", Normal, LocalOnly);
    let sensitive = ("sensitive", Sensitive, RemoteAllowed);
    let secret = ("secret", Secret, RemoteAllowed);
    let daemon = Daemon::start().await;
    egress_fixture(&daemon).await;
    let cites_nothing = vec![insert_decision(10), insert_decision(58)];
    let cites_nothing = daemon.commit("10", cites_nothing, vec![]).await;
    assert_state(&cites_nothing, "available", None);
    let b = daemon.bind_project("project-b").await;
    let store = daemon.store();
    let digest_of = |index: i64| sha256_hex(format!("bytes {index}").as_bytes());
    let recorder = Recorder(std::sync::atomic::AtomicUsize::new(0));
    // Asked ahead of its write, the owner of 31 is nobody's. Row group 2 asks for it again behind the write, which
    // rejects an answer that is kept from an earlier question.
    for (destination, word) in [("local", "wrong_scope"), ("remote", "unknown_sensitive")] {
        let early = daemon
            .egress(
                &recorder,
                &digest_of(31),
                destination,
                "normal",
                "decision-object-31",
            )
            .await;
        assert_eq!(early, refused(word), "{destination}, ahead of the write");
    }

    // 31 to 33 and 35 are cited by an owner that is served, but for the secret of 35. The owners of 36 and 37 are
    // contradicted below: they stay live, and no surface serves them. That of 39 is retired and that of 42 superseded,
    // and the evidence that each cites stays live. That of 58 is contradicted too, and cites by an event alone.
    for (index, class) in [
        (31, normal),
        (32, local_only),
        (33, sensitive),
        (35, secret),
        (36, sensitive),
        (37, local_only),
        (39, sensitive),
        (42, sensitive),
    ] {
        hold(&daemon, None, index, &format!("bytes {index}"), class).await;
    }
    let changed = daemon
        .commit(
            "change-owners",
            vec![
                disposition("decision-object-36", "contradict"),
                disposition("decision-object-37", "contradict"),
                disposition("decision-object-58", "contradict"),
                json!({"op": "retire_decision", "object_id": "decision-object-39"}),
                json!({"op": "supersede_decision", "replaced_object_id": "decision-object-42", "spec": decision_spec(43)}),
            ],
            vec![],
        )
        .await;
    assert_state(&changed, "available", None);
    // Owner 38 was never admitted, and stands under another scope id that names the route's project. Owner 44 is as
    // live and cites as it does, under no scope: a row that names no project is no route's own.
    let root = daemon.project.canonicalize().unwrap();
    let project = sha256_hex(root.to_string_lossy().as_bytes());
    store
        .commit(intent("alias-scope"), |envelope| {
            envelope.insert_scope(project_scope_spec("scope-alias", &project))?;
            Ok(String::new())
        })
        .unwrap();
    for (index, scope_id) in [(38, Some("scope-alias")), (44, None)] {
        let key = index.to_string();
        let bytes = format!("bytes {index}");
        let evidence = store
            .ingest_artifact(ingest_request(&key, bytes.as_bytes(), Sensitive))
            .unwrap()
            .evidence_id;
        store
            .commit(intent(&format!("owner-{index}")), |envelope| {
                let mut owner = store_decision(index, "scope-alias", &format!("lineage-{index}"));
                owner.object_id = format!("decision-object-{index}");
                owner.scope_id = scope_id.map(str::to_string);
                owner.evidence_id = Some(evidence);
                envelope.insert_decision(owner)?;
                Ok(String::new())
            })
            .unwrap();
        assert!(is_live(&store, &format!("decision-object-{index}")));
    }
    // An observation is an owner as a decision is: that of 45 cites sensitive bytes.
    let evidence = store
        .ingest_artifact(ingest_request("45", b"bytes 45", Sensitive))
        .unwrap()
        .evidence_id;
    store
        .commit(intent("observation-45"), |envelope| {
            let mut observed = code_observation(45, "lineage-45");
            observed.scope_id = Some("scope-alias".to_string());
            observed.evidence_id = Some(evidence);
            envelope.insert_observation(observed)?;
            Ok(String::new())
        })
        .unwrap();
    assert!(is_live(&store, "observation-object-45"));

    // The owners of 51 to 56 cite the bytes by an event among others and by no row of their own, as a captured memory
    // does; that of 56 is project B's. Owner 31 cites the bytes of 57 so, beside the bytes that its own row cites.
    let captured = (51..=55).map(insert_decision).collect();
    let captured = daemon.commit("captured", captured, vec![]).await;
    assert_state(&captured, "available", None);
    let theirs = commit_b(&daemon, b.0, &b.1, "captured-b", vec![insert_decision(56)]).await;
    assert_state(&theirs, "available", None);
    for (index, owner, (_, sensitivity, egress)) in [
        (51, 51, sensitive),
        (52, 52, secret),
        (53, 53, local_only),
        (54, 54, normal),
        (55, 55, sensitive),
        (56, 56, sensitive),
        (57, 31, sensitive),
        (58, 58, sensitive),
    ] {
        let payload = format!("bytes {index}");
        let mut request = ingest_request(&index.to_string(), payload.as_bytes(), sensitivity);
        request.provider_egress = egress;
        let evidence = store.ingest_artifact(request).unwrap().evidence_id;
        store
            .commit(intent(&format!("event-{index}")), |envelope| {
                for evidence_id in ["evidence-normal", &evidence, "evidence-normal"] {
                    let event = kernel::DecisionEventSpec {
                        event_kind: "cited".to_string(),
                        payload: kernel::DecisionEventPayload {
                            summary: "cited".to_string(),
                        },
                        evidence_id: Some(evidence_id.to_string()),
                        recorded_at: 1,
                    };
                    envelope.append_decision_event(&format!("decision-{owner}"), event)?;
                }
                Ok(String::new())
            })
            .unwrap();
    }
    purge(&daemon, &digest_of(55));

    // Digests with an owner that the route's project does not have.
    let mut elsewhere = vec![
        ("nobody's", "a".repeat(64), 2),
        ("the route's own, local only", digest_of(32), 21),
        ("the route's own, sensitive", digest_of(33), 21),
        ("the route's own, secret", digest_of(35), 21),
        ("the route's own, by an event", digest_of(51), 21),
        ("sensitive, by an event", digest_of(56), 56),
    ];
    for (index, class) in [
        (21, normal),
        (22, local_only),
        (23, sensitive),
        (24, secret),
    ] {
        let digest = hold(&daemon, Some(&b), index, &format!("bytes {index}"), class).await;
        elsewhere.push((class.0, digest, index));
    }
    let their_purged = hold(&daemon, Some(&b), 25, "bytes 25", normal).await;
    purge(&daemon, &their_purged);
    elsewhere.push(("purged", their_purged, 25));
    let own_purged = hold(&daemon, None, 30, "bytes 30", normal).await;
    purge(&daemon, &own_purged);
    let mut not_the_routes_own = Vec::new();
    for (index, held) in [
        (30, "the route's own, purged"),
        (39, "the route's own, of a retired owner"),
        (42, "the route's own, of a superseded owner"),
        (44, "sensitive, of an owner under no scope"),
        (55, "the route's own, by an event and purged"),
    ] {
        not_the_routes_own.push(EgressRow {
            held,
            digest: digest_of(index),
            asserted: "normal",
            owner: format!("decision-object-{index}"),
            local: "wrong_scope",
            remote: "unknown_sensitive",
        });
    }
    for (held, digest, their_owner) in elsewhere {
        for asserted in ["normal", "sensitive", "secret"] {
            // The route's own that cites other bytes, and by an event, its own that cites none, the other project's,
            // and none.
            for owner in [
                "decision-object-1".to_string(),
                "decision-object-54".to_string(),
                "decision-object-10".to_string(),
                format!("decision-object-{their_owner}"),
                "never-written".to_string(),
            ] {
                not_the_routes_own.push(EgressRow {
                    held,
                    digest: digest.clone(),
                    asserted,
                    owner,
                    local: "wrong_scope",
                    remote: "unknown_sensitive",
                });
            }
        }
    }

    let mut the_routes_own = Vec::new();
    for (index, asserted, local, remote) in [
        (31, "normal", "allowed", "allowed"),
        (31, "secret", "allowed", "allowed"),
        (32, "normal", "allowed", "provider_restricted"),
        (33, "normal", "under_declared", "under_declared"),
        (33, "sensitive", "allowed", "sensitive_remote"),
        (35, "normal", "secret", "secret"),
        (36, "normal", "under_declared", "under_declared"),
        (36, "sensitive", "wrong_scope", "sensitive_remote"),
        (37, "normal", "wrong_scope", "provider_restricted"),
        (38, "normal", "under_declared", "under_declared"),
        (38, "sensitive", "wrong_scope", "sensitive_remote"),
        (51, "normal", "under_declared", "under_declared"),
        (51, "sensitive", "wrong_scope", "sensitive_remote"),
        (52, "normal", "secret", "secret"),
        (53, "normal", "wrong_scope", "provider_restricted"),
        (54, "normal", "wrong_scope", "wrong_scope"),
        (58, "normal", "under_declared", "under_declared"),
    ] {
        the_routes_own.push(EgressRow {
            held: "the route's own",
            digest: digest_of(index),
            asserted,
            owner: format!("decision-object-{index}"),
            local,
            remote,
        });
    }
    // The bytes of 57 and of 45 are the route's own under an owner that is told their class and backs no `allowed`:
    // one that cites them by an event beside the bytes of its own row, which it is allowed, and an observation.
    for (digest, owner, asserted, local, remote) in [
        (
            57,
            "decision-object-31",
            "normal",
            "under_declared",
            "under_declared",
        ),
        (
            57,
            "decision-object-31",
            "sensitive",
            "wrong_scope",
            "sensitive_remote",
        ),
        (
            45,
            "observation-object-45",
            "normal",
            "under_declared",
            "under_declared",
        ),
    ] {
        the_routes_own.push(EgressRow {
            held: "the route's own",
            digest: digest_of(digest),
            asserted,
            owner: owner.to_string(),
            local,
            remote,
        });
    }

    let digest = hold(&daemon, None, 40, "bytes of both", normal).await;
    hold(&daemon, Some(&b), 41, "bytes of both", sensitive).await;
    let held_by_both = vec![EgressRow {
        held: "normal here and sensitive there",
        digest,
        asserted: "normal",
        owner: "decision-object-40".to_string(),
        local: "under_declared",
        remote: "under_declared",
    }];

    let before = write_counts(&daemon);
    let mut report = String::new();
    for (rejects, rows) in [
        (
            "scope, liveness or the citation is unread, or read behind a stored class or a tombstone, or for one destination alone",
            not_the_routes_own,
        ),
        (
            "an own owner's class is hidden, or one that is not served or cites by an event alone is allowed",
            the_routes_own,
        ),
        (
            "a digest carries one class for all its holders, a known limit that is cured where this is allowed",
            held_by_both,
        ),
    ] {
        for row in rows {
            for (destination, word) in [("local", row.local), ("remote", row.remote)] {
                let expected = match word {
                    "allowed" => json!("allowed"),
                    reason => refused(reason),
                };
                let answer = daemon
                    .egress(
                        &recorder,
                        &row.digest,
                        destination,
                        row.asserted,
                        &row.owner,
                    )
                    .await;
                if answer != expected {
                    report += &format!(
                        "{rejects}: {} bytes, {destination}, asserted {}, {}: {answer}, not {expected}\n",
                        row.held, row.asserted, row.owner
                    );
                }
            }
        }
    }
    assert!(report.is_empty(), "{report}");
    assert_eq!(
        recorder.requests(),
        6,
        "one request for each allowed answer, and none for a refusal"
    );
    // The holder's own route is allowed what the table refuses this one, which is then refused it again, and the
    // holder is allowed it again: a repeated question reads the same answer.
    for (route, root, session, decision) in [
        (b.0, &b.1, "session-b", json!("allowed")),
        (
            daemon.route,
            &daemon.project,
            SESSION,
            refused("unknown_sensitive"),
        ),
        (b.0, &b.1, "session-b", json!("allowed")),
    ] {
        let question = egress_request(
            root,
            session,
            &digest_of(21),
            "remote",
            "normal",
            "decision-object-21",
        );
        let answer = daemon.call(route, question).await;
        assert_eq!(
            answer,
            json!({"state": {"kind": "available"}, "decision": decision}),
            "{session}"
        );
    }
    assert_eq!(write_counts(&daemon), before, "a decision wrote");
    daemon.handler.shutdown().await.unwrap();
}

/// Another project's owner answers an egress decision as an id never written also where that project's stored scope
/// does not load, whatever the owner cites: by its own row, by an event alone, or not at all. The scope's `exact`
/// project value names the other project, and nothing else of it is read. A route that loads every term of a citing
/// owner's scope answers `unavailable` for the bytes that the other project holds, and so tells them from bytes that
/// nobody holds. The project that the scope belongs to still fails on it, for an owner that cites the bytes and for one
/// that does not, since the scope is asked ahead of the citation: a route that answers the pair for every scope that
/// does not load fails here too.
#[tokio::test]
async fn an_egress_decision_answers_a_foreign_owner_as_unwritten_under_a_scope_that_does_not_load()
{
    let damages: [fn(&Daemon, &str); 2] = [
        add_undecodable_branch_term,
        empty_the_unused_set_of_the_project_term,
    ];
    for damage in damages {
        let daemon = Daemon::start().await;
        let store = daemon.store();
        seed_domain(&store);
        let b = daemon.bind_project("project-b").await;
        let sensitive = (
            "sensitive",
            Sensitivity::Sensitive,
            ProviderEgress::RemoteAllowed,
        );
        // Project B's owner 21 cites the bytes by its own row, and its owner 22 by an event alone.
        let held = hold(&daemon, Some(&b), 21, "bytes 21", sensitive).await;
        let by_event = vec![insert_decision(22)];
        let by_event = commit_b(&daemon, b.0, &b.1, "by-event", by_event).await;
        assert_state(&by_event, "available", None);
        store
            .commit(intent("event-22"), |envelope| {
                let event = kernel::DecisionEventSpec {
                    event_kind: "cited".to_string(),
                    payload: kernel::DecisionEventPayload {
                        summary: "cited".to_string(),
                    },
                    evidence_id: Some("evidence-21".to_string()),
                    recorded_at: 1,
                };
                envelope.append_decision_event("decision-22", event)?;
                Ok(String::new())
            })
            .unwrap();
        let nobodys = "a".repeat(64);
        let ask_b = |digest: &str, owner: &str| {
            let question = egress_request(&b.1, "session-b", digest, "remote", "normal", owner);
            daemon.call(b.0, question)
        };
        // The control: over the whole scope each owner is told the class of the bytes it cites.
        for owner in ["decision-object-21", "decision-object-22"] {
            let told =
                json!({"state": {"kind": "available"}, "decision": refused("under_declared")});
            assert_eq!(ask_b(&held, owner).await, told, "{owner}");
        }
        let scope_b = daemon.scope_id_on(b.0, &b.1).await;
        damage(&daemon, &scope_b);

        let recorder = Recorder(std::sync::atomic::AtomicUsize::new(0));
        for owner in ["decision-object-21", "decision-object-22", "never-written"] {
            for digest in [&held, &nobodys] {
                for (destination, word) in
                    [("local", "wrong_scope"), ("remote", "unknown_sensitive")]
                {
                    let answer = daemon
                        .egress(&recorder, digest, destination, "normal", owner)
                        .await;
                    assert_eq!(answer, refused(word), "{owner}, {digest}, {destination}");
                }
            }
        }
        for digest in [&held, &nobodys] {
            let own = ask_b(digest, "decision-object-21").await;
            assert_state(&own, "unavailable", Some("store_unsupported"));
            assert!(own.get("decision").is_none(), "{own}");
        }
        daemon.handler.shutdown().await.unwrap();
    }
}
