use std::time::Duration;

use daemon::kernel_route_fixtures::route_identity;
use daemon::{Handler, dev_descriptor_at};
use host_runtime::{
    BindOutcome, CompositeComponent, HealthStatus, HostInit, MemoryOff, MemoryOffCause,
    MemoryOffTier, PrimaryComponent, RouteHandle,
};
use memory_store::MemoryStore;
use storage::StorageDescriptor;

fn assert_primary<T: PrimaryComponent>() {}

fn init(descriptor: &StorageDescriptor) -> HostInit {
    HostInit {
        host_capabilities: Vec::new(),
        storage: Some(serde_json::to_value(descriptor).expect("storage descriptor serializes")),
    }
}

#[tokio::test]
async fn host_lifecycle_uses_full_route_handles() {
    assert_primary::<Handler>();
    let data = tempfile::tempdir().unwrap();
    let descriptor = dev_descriptor_at(data.path().to_str().unwrap());
    let handler = Handler::new();

    let manifest = handler.manifest();
    assert_eq!(manifest.module_id, "context");
    assert_eq!(manifest.provides[0]["role"], "tool_provider");
    assert!(handler.resources().reserved_handler_tasks == 0);
    PrimaryComponent::initialize(&handler, init(&descriptor))
        .await
        .unwrap();
    PrimaryComponent::activate(&handler).await.unwrap();

    let old = RouteHandle {
        channel: 17,
        epoch: 4,
    };
    let newer = RouteHandle {
        channel: 17,
        epoch: 5,
    };
    assert!(matches!(
        handler
            .bind(old, route_identity(data.path(), "test", "old"))
            .await,
        BindOutcome::Accept
    ));
    assert!(matches!(
        handler
            .bind(newer, route_identity(data.path(), "test", "new"))
            .await,
        BindOutcome::Accept
    ));
    handler.route_gone(old).await;
    let health = handler.health().await;
    assert_ne!(health.status, HealthStatus::Failing);
    let epochs = &health.metrics.expect("health metrics")["epochs"];
    assert_eq!(
        epochs["memory_render_epoch"],
        daemon::MEMORY_RENDER_FORMAT_EPOCH
    );
    assert_eq!(
        epochs["history_segment_render_epoch"],
        daemon::HISTORY_SEGMENT_RENDER_FORMAT_EPOCH
    );
    assert_eq!(
        epochs["profile_epoch"],
        daemon::PROFILE_EPOCH_CLAUDE_CODE_ANTHROPIC
    );
    assert_eq!(epochs["tagger_epoch"], daemon::TAGGER_FEATURE_EPOCH);
    assert_eq!(epochs["state_sync_epoch"], daemon::STATE_SYNC_EPOCH);

    handler.route_gone(newer).await;
    handler.shutdown().await.unwrap();
    assert!(
        PrimaryComponent::initialize(&handler, init(&descriptor))
            .await
            .is_err()
    );
    let reopened = Handler::new();
    PrimaryComponent::initialize(&reopened, init(&descriptor))
        .await
        .unwrap();
    reopened.shutdown().await.unwrap();
    assert!(PrimaryComponent::activate(&reopened).await.is_err());
}

/// What the daemon says of a bound route's memory is what the load at that route's open found. Rejects one that reads the
/// file as it is now, and one that keeps its word for the project.
#[tokio::test]
async fn a_bound_route_names_the_file_that_turned_its_memory_off() {
    let project = tempfile::tempdir().unwrap();
    let tier = project.path().join(".eidnara");
    std::fs::create_dir(&tier).unwrap();
    let handler = Handler::new().without_user_tier_for_test();
    let route = |channel| RouteHandle { channel, epoch: 1 };
    let unread = MemoryOff {
        cause: MemoryOffCause::UnreadFile,
        tier: MemoryOffTier::Project,
        file: "eidnara.jsonc".to_owned(),
    };
    for (channel, text, expected) in [(1, "[]", Some(&unread)), (2, "{}", None)] {
        std::fs::write(tier.join("eidnara.jsonc"), text).unwrap();
        let identity = route_identity(project.path(), "opencode", text);
        assert_eq!(
            handler.memory_off(route(channel)),
            None,
            "ahead of the bind"
        );
        let outcome = handler.bind(route(channel), identity).await;
        assert!(matches!(outcome, BindOutcome::Accept));
        assert_eq!(
            handler.memory_off(route(channel)).as_ref(),
            expected,
            "{text}"
        );
    }
    assert_eq!(
        handler.memory_off(route(1)),
        Some(unread),
        "the first route"
    );
}

#[tokio::test]
async fn invalid_initialization_fails_and_partial_shutdown_is_safe() {
    let handler = Handler::new();
    let error = PrimaryComponent::initialize(
        &handler,
        HostInit {
            host_capabilities: Vec::new(),
            storage: Some(serde_json::json!({"backend": "not-a-storage-descriptor"})),
        },
    )
    .await
    .expect_err("invalid storage must prevent publication");
    assert!(
        error
            .to_string()
            .contains("invalid Eidnara storage descriptor")
    );
    assert_ne!(handler.health().await.status, HealthStatus::Failing);
    handler.shutdown().await.unwrap();
}

#[tokio::test]
async fn shutdown_cancels_and_joins_blocked_store_open() {
    let data = tempfile::tempdir().unwrap();
    let descriptor = dev_descriptor_at(data.path().to_str().unwrap());
    let held = MemoryStore::open(&descriptor).expect("hold single-writer lease");
    let handler = Handler::new();
    PrimaryComponent::initialize(&handler, init(&descriptor))
        .await
        .unwrap();
    PrimaryComponent::activate(&handler).await.unwrap();

    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            if handler
                .health()
                .await
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("waiting on storage lease"))
            {
                break;
            }
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("store waiter reached blocked phase");

    tokio::time::timeout(Duration::from_secs(1), handler.shutdown())
        .await
        .expect("shutdown joined blocked waiter")
        .unwrap();
    drop(held);
    MemoryStore::open(&descriptor).expect("shutdown retained no store lease");
}

#[test]
fn adapter_source_has_one_prepared_outcome_and_tracked_spawn_boundary() {
    let source = include_str!("../src/lib.rs");
    let production = source
        .split("#[cfg(test)]\nmod tests {")
        .next()
        .expect("production source");

    assert!(!production.contains("HandlerOutcome"));
    assert!(!production.contains("ModuleHandler"));
    let removed_client_api = ["host", "client", "rs"].join("_") + "::";
    assert!(!production.contains(&removed_client_api));
    assert!(!production.contains("tokio::spawn("));
    assert!(production.contains("spawn_module_task"));
    // The cancellation token is the sole shutdown state.
    // The `spawn_gate` is a critical section, not a second shutdown flag.
    // A separate admission boolean can diverge from the cancellation token.
    assert!(production.contains("spawn_gate"));
    assert!(
        !production.contains("task_admission_open"),
        "admission must be derived from the cancellation token, not tracked separately"
    );
    assert!(production.contains("self.tasks.close()"));
    assert!(production.contains("self.cancel.cancel()"));
    assert!(production.contains("self.tasks.wait().await"));

    let transform = production
        .split("fn respond_transform")
        .nth(1)
        .expect("transform preparation")
        .split("fn emit_pass_timing")
        .next()
        .unwrap();
    assert!(transform.contains("PreparedOutput::transform_recipe"));
    assert!(!transform.contains("serde_json::to_vec"));
    assert!(!transform.contains("Vec::with_capacity"));
}
