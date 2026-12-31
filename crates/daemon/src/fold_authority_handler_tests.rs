use super::*;

pub(super) fn native_config() -> DaemonConfig {
    let mut config = default_test_config();
    config.model_chain.clear();
    config
}

pub(super) fn bind_with(handler: &Handler, project: &Path, channel: u16, config: DaemonConfig) {
    let mut bound = binding(project.to_str().unwrap(), "ses");
    bound.config = config;
    handler.bind_route(test_route(channel), bound);
}

fn stored_authority(store: &MemoryStore) -> Option<bool> {
    store.load("ses").unwrap().meta.eidnara_folds
}

pub(super) fn assert_native_state(store: &MemoryStore, session: &str, context: &str) {
    let meta = store.load(session).unwrap().meta;
    assert_eq!(meta.eidnara_folds, Some(false), "{context}");
    assert!(
        store.all_block_identities_for_test(session).is_empty(),
        "{context}"
    );
    assert_eq!(meta.tail_hygiene_baseline, None, "{context}");
    assert_eq!(meta.coverage_ordinal, None, "{context}");
    assert_eq!(meta.folded_history_segment_seq, 0, "{context}");
}

async fn status_summary(handler: &Handler, channel: u16) -> String {
    let status = call_dispatch_request_on_channel(
        handler,
        channel,
        json!({ "method": "session.status", "session_id": "ses" }),
    )
    .await;
    // `session.status` ignores fields outside its shape: a body carrying `v` is answered too.
    let carried = call_dispatch_request_on_channel(
        handler,
        channel,
        json!({ "method": "session.status", "v": 1, "session_id": "ses" }),
    )
    .await;
    assert!(carried["summary"].is_string(), "{carried}");
    status["summary"].as_str().unwrap().to_string()
}

async fn quiet_transform(handler: &Handler, messages: Vec<IngressMessage>) -> Value {
    call_transform_request(handler, request_with_usage(messages, 1_000, 50_000)).await
}

/// Establish the authority on a fresh row with no eligible head for a summary. A low usage number
/// on a long history would still leave the test's next write racing a possible firing.
async fn adopt_eidnara_without_firing(handler: &Handler, store: &MemoryStore) {
    let response = quiet_transform(handler, vec![ck("m1", 1, "first turn")]).await;
    assert_eq!(response["status"], "ok", "{response}");
    assert_eq!(response["history_summarizer"]["fired"], false, "{response}");
    assert_eq!(stored_authority(store), Some(true));
}

#[tokio::test(flavor = "current_thread")]
async fn native_authority_skips_every_fold_step_even_with_a_live_chain() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    bind_with(&handler, &project, 7, native_config());
    store.start_statement_reuse_probe();
    let full_loads = Arc::new(Mutex::new(None));
    {
        let store = Arc::clone(&store);
        let full_loads = Arc::clone(&full_loads);
        *handler
            .between_transform_and_prepare
            .lock()
            .expect("interleave hook mutex") = Some(Box::new(move || {
            *full_loads.lock().expect("hook cell") =
                Some(store.cache_state_load_runs(CacheStateSelect::Full));
        }));
    }

    let response = call_transform(&handler, big_messages()).await;

    assert_eq!(response["status"], "ok", "{response}");
    let diagnostics = &response["history_summarizer"];
    assert_eq!(diagnostics["fired"], false);
    assert_eq!(diagnostics["state"], "disabled");
    assert_eq!(diagnostics["no_fire"], "native_authority");
    let at_hook = full_loads.lock().expect("hook cell").expect("the hook ran");
    assert_eq!(
        store.cache_state_load_runs(CacheStateSelect::Full),
        at_hook,
        "preparation loads nothing under native folds"
    );
    let loaded = store.load("ses").unwrap();
    assert_native_state(&store, "ses", "native first pass");
    assert_eq!(loaded.meta.history_summarizer.last_no_fire, None);
    assert!(loaded.meta.newest_live_block_id.is_some());
    assert_eq!(
        loaded
            .meta
            .last_usage
            .as_ref()
            .map(|usage| usage.current_total_input_tokens),
        Some(45_000)
    );
    let timings = &response["timings"];
    assert_eq!(timings["trigger_tokenized_blocks"], 0, "{timings}");
    assert_eq!(timings["trigger_eval"], 0.0, "{timings}");
    assert_eq!(timings["trigger_boundary_build"], 0.0, "{timings}");

    let again = call_transform(&handler, big_messages()).await;
    assert_eq!(again["history_summarizer"]["no_fire"], "native_authority");
    assert_eq!(
        store.load("ses").unwrap().row_version,
        loaded.row_version,
        "a repeated native pass writes no no-fire"
    );
    assert_eq!(producer.starts.load(Ordering::SeqCst), 0);
    assert_eq!(producer.connects.load(Ordering::SeqCst), 0);
}

#[tokio::test(flavor = "current_thread")]
async fn wrapup_is_refused_under_native_authority() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    bind_with(&handler, &project, 7, native_config());
    let _ = call_transform(&handler, big_messages()).await;
    assert_eq!(stored_authority(&store), Some(false));
    cache_wrapup_messages(&handler, wrapup_messages(80, 800));

    let response = tool_body(
        handler
            .dispatch_value(
                test_route(7),
                json!({ "method": "session.wrapup", "session_id": "ses" }),
            )
            .await,
    );

    assert_eq!(response["ok"], false, "{response}");
    assert_eq!(response["reason"], "native_authority", "{response}");
    assert_eq!(
        response["detail"], "the session's fold authority is the host's native compaction",
        "{response}"
    );
    assert_eq!(producer.starts.load(Ordering::SeqCst), 0);
}

#[tokio::test(flavor = "current_thread")]
async fn a_subagent_pass_under_native_authority_reports_native_authority() {
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    bind_with(&handler, &project, 7, native_config());
    let mut subagent = request(big_messages());
    subagent["is_subagent"] = json!(true);

    let response = call_transform_request(&handler, subagent).await;

    assert_eq!(response["status"], "ok", "{response}");
    let diagnostics = &response["history_summarizer"];
    assert_eq!(diagnostics["fired"], false, "{diagnostics}");
    assert_eq!(diagnostics["state"], "disabled", "{diagnostics}");
    assert_eq!(diagnostics["no_fire"], "native_authority", "{diagnostics}");
    assert_native_state(&store, "ses", "native subagent pass");
}

#[tokio::test(flavor = "current_thread")]
async fn the_first_committing_pass_adopts_over_a_state_sync_row() {
    for eidnara in [false, true] {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, project) = handler_with_store(producer, default_test_config());
        let synced = handler
            .dispatch_value(test_route(7), seed_batch(0, 1, 0, 0))
            .await;
        assert!(matches!(synced, PreparedOutcome::Response(_)), "{synced:?}");
        let row = store.load("ses").unwrap();
        assert!(row.row_version.is_some(), "the sync created the row");
        assert_eq!(
            row.meta.eidnara_folds, None,
            "row existence is not adoption"
        );
        let config = if eidnara {
            default_test_config()
        } else {
            native_config()
        };
        bind_with(&handler, &project, 7, config);

        let _ = quiet_transform(&handler, big_messages()).await;

        assert_eq!(stored_authority(&store), Some(eidnara));
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_losing_first_adopter_converges_on_the_winner() {
    let session = "authority-race";
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, project) = handler_with_store(producer, default_test_config());
    for (channel, config) in [(7, native_config()), (8, default_test_config())] {
        let mut bound = binding(project.to_str().unwrap(), session);
        bound.config = config;
        handler.bind_route(test_route(channel), bound);
    }
    let rival = Arc::clone(&store);
    crate::transform::install_transform_attempt_hook(session, move || {
        let loaded = rival.load(session).unwrap();
        let mut meta = loaded.meta.clone();
        meta.eidnara_folds = Some(true);
        rival
            .commit(session, loaded.row_version, &loaded.core, &meta)
            .unwrap();
    });
    let mut losing = request(big_messages());
    losing["session_id"] = json!(session);

    let response = call_transform_request_on_channel(&handler, 7, losing).await;

    assert_eq!(response["status"], "ok", "{response}");
    assert_eq!(
        store.load(session).unwrap().meta.eidnara_folds,
        Some(true),
        "the loser adopts nothing"
    );
    let diagnostics = &response["history_summarizer"];
    assert_ne!(diagnostics["no_fire"], "native_authority", "{diagnostics}");
    assert!(
        diagnostics["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("fold authority pending native")),
        "{diagnostics}"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn an_unresolved_configuration_adopts_nothing() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, project) = handler_with_store(producer, default_test_config());
    let mut unresolved = native_config();
    unresolved.admission = config::ConfigAdmission::Unresolved {
        reason: "compaction.enabled is not a literal boolean".to_string(),
    };
    for unresolved in [with_edits(unresolved.clone()), unresolved] {
        bind_with(&handler, &project, 7, unresolved);

        let response = call_transform(&handler, big_messages()).await;

        assert_eq!(response["status"], "ok", "{response}");
        let no_fire = &response["history_summarizer"]["no_fire"];
        assert_eq!(no_fire, "native_authority", "{response}");
        assert_eq!(stored_authority(&store), None);
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_quiescent_bind_changes_authority_in_both_directions_through_the_reset() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, project) = handler_with_store(producer, default_test_config());
    bind_with(&handler, &project, 7, native_config());
    let _ = call_transform(&handler, big_messages()).await;
    assert_eq!(stored_authority(&store), Some(false));
    let epoch = store.load("ses").unwrap().meta.revert_epoch;

    bind_with(&handler, &project, 7, default_test_config());
    let _ = quiet_transform(&handler, big_messages()).await;
    join_transform_firing(&handler).await;
    let eidnara = store.load("ses").unwrap();
    assert_eq!(eidnara.meta.eidnara_folds, Some(true));
    assert_eq!(
        eidnara.meta.revert_epoch,
        epoch + 1,
        "the change is the epoch-fenced reset"
    );

    bind_with(&handler, &project, 7, native_config());
    let _ = call_transform(&handler, big_messages()).await;
    let native = store.load("ses").unwrap();
    assert_native_state(&store, "ses", "after the change to native");
    assert_eq!(native.meta.revert_epoch, epoch + 2);
}

#[tokio::test(flavor = "current_thread")]
async fn a_sibling_binding_keeps_the_change_pending_until_a_quiescent_bind() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, project) = handler_with_store(producer, default_test_config());
    bind_with(&handler, &project, 7, native_config());
    let _ = call_transform(&handler, big_messages()).await;
    assert_eq!(stored_authority(&store), Some(false));

    bind_with(&handler, &project, 8, default_test_config());
    let response = call_transform_request_on_channel(&handler, 8, request(big_messages())).await;
    assert_eq!(response["status"], "ok", "{response}");
    assert_eq!(
        stored_authority(&store),
        Some(false),
        "the pass runs under the stored authority"
    );
    let diagnostics = &response["history_summarizer"];
    assert_eq!(diagnostics["no_fire"], "native_authority");
    assert!(
        diagnostics["reason"]
            .as_str()
            .unwrap()
            .contains("fold authority pending eidnara: another binding is open"),
        "{diagnostics}"
    );
    let summary = status_summary(&handler, 8).await;
    assert!(
        summary.starts_with("fold authority native; fold authority pending eidnara"),
        "{summary}"
    );

    handler.unbind_route(test_route(7));
    let _ = call_transform_request_on_channel(&handler, 8, request(big_messages())).await;
    assert_eq!(
        stored_authority(&store),
        Some(false),
        "a later pass of the same binding changes nothing"
    );

    bind_with(&handler, &project, 8, default_test_config());
    let _ = call_transform_request_on_channel(&handler, 8, request(big_messages())).await;
    assert_eq!(stored_authority(&store), Some(true));
}

#[tokio::test(flavor = "current_thread")]
async fn status_names_no_failed_run_on_a_route_with_edits_and_no_summaries() {
    use memory_store::summarizer_timeline::{ModelFailure, ModelFailureCause, ModelFailures};
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    adopt_eidnara_without_firing(&handler, &store).await;
    let loaded = store.load("ses").unwrap();
    let mut failed = loaded.meta;
    failed.history_summarizer.model_failures = Some(ModelFailures {
        model_chain_digest: "a chain".to_string(),
        models: vec![ModelFailure::new(
            "test/model",
            ModelFailureCause::Unavailable,
        )],
        runs: 1,
        unexplained: false,
    });
    store
        .commit("ses", loaded.row_version, &loaded.core, &failed)
        .unwrap();
    handler
        .summarizer_failures
        .admit("opencode", "ses")
        .gave_way(false);
    for compaction_edits in [true, false] {
        let config = DaemonConfig {
            compaction_enabled: false,
            compaction_edits,
            ..default_test_config()
        };
        bind_with(&handler, &project, 8, config);
        let request = json!({ "method": "session.status", "session_id": "ses" });
        let status = call_dispatch_request_on_channel(&handler, 8, request).await;
        let is_pending = status_summary(&handler, 8)
            .await
            .contains("fold authority pending native");
        assert_eq!(is_pending, !compaction_edits);
        for member in ["model_failures", "gave_way"] {
            let is_present = status["history_summarizer"].get(member).is_some();
            assert_eq!(is_present, !compaction_edits, "{member}: {status}");
        }
    }
}

/// The configuration can name native folds while the last applied authority still has Eidnara fold the session.
#[tokio::test(flavor = "current_thread")]
async fn status_names_the_failed_models_by_the_applied_authority() {
    use memory_store::summarizer_timeline::{ModelFailure, ModelFailureCause, ModelFailures};
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, project) = handler_with_store(producer, default_test_config());
    adopt_eidnara_without_firing(&handler, &store).await;
    let fail = |store: &MemoryStore| {
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta;
        meta.history_summarizer.model_failures = Some(ModelFailures {
            model_chain_digest: history_summarizer::model_chain_digest(
                &default_test_config().model_chain,
            ),
            models: vec![ModelFailure::new(
                "test/model",
                ModelFailureCause::Unavailable,
            )],
            runs: 1,
            unexplained: false,
        });
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
    };
    fail(&store);

    let named = async |channel: u16| {
        let status = call_dispatch_request_on_channel(
            &handler,
            channel,
            json!({ "method": "session.status", "session_id": "ses" }),
        )
        .await;
        status["history_summarizer"].get("model_failures").is_some()
    };
    bind_with(&handler, &project, 8, native_config());
    assert!(
        status_summary(&handler, 8)
            .await
            .contains("fold authority pending native")
    );
    assert!(named(8).await, "Eidnara still folds the session");

    handler.unbind_route(test_route(7));
    bind_with(&handler, &project, 8, native_config());
    let _ = call_transform_request_on_channel(&handler, 8, request(big_messages())).await;
    assert_eq!(stored_authority(&store), Some(false));
    fail(&store);
    bind_with(&handler, &project, 7, default_test_config());
    assert!(
        !named(7).await,
        "the harness folds it until a pass applies the change"
    );
    // The change is applied behind the status's read of the session: its answer keeps to the row that it read.
    let switched = Arc::clone(&store);
    *handler
        .status_snapshot_hook
        .lock()
        .expect("status snapshot hook mutex") = Some(Box::new(move || {
        let loaded = switched.load("ses").unwrap();
        let mut meta = loaded.meta;
        meta.eidnara_folds = Some(true);
        switched
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
    }));
    assert!(!named(7).await, "the harness folded the row that was read");
    assert!(named(7).await, "Eidnara folds the row of the next answer");

    // A row that no pass has stamped: what it folded says who folds, and only without that the route's configuration.
    let unstamp = |folded_history_segment_seq: i64| {
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta;
        meta.eidnara_folds = None;
        meta.folded_history_segment_seq = folded_history_segment_seq;
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
    };
    unstamp(1);
    assert!(named(8).await, "the row holds Eidnara's folds");
    unstamp(0);
    assert!(!named(8).await, "the route names native folds");
    assert!(named(7).await, "the route names Eidnara");
}

#[tokio::test(flavor = "current_thread")]
async fn a_busy_summarizer_keeps_the_change_pending_across_a_restart() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, project) = handler_with_store(producer, default_test_config());
    adopt_eidnara_without_firing(&handler, &store).await;
    let loaded = store.load("ses").unwrap();
    let mut busy = loaded.meta.clone();
    busy.history_summarizer.state = HistorySummarizerPhase::AwaitingProducer;
    store
        .commit("ses", loaded.row_version, &loaded.core, &busy)
        .unwrap();

    handler.bindings.lock().expect("bindings mutex").clear();
    bind_with(&handler, &project, 7, native_config());
    let _ = call_transform(&handler, big_messages()).await;

    assert_eq!(stored_authority(&store), Some(true));
    assert!(
        status_summary(&handler, 7)
            .await
            .contains("fold authority pending native")
    );
}

#[tokio::test(flavor = "current_thread")]
async fn an_ordinary_recomp_reset_preserves_the_adopted_authority() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, project) = handler_with_store(producer, default_test_config());
    bind_with(&handler, &project, 7, native_config());
    let _ = call_transform(&handler, big_messages()).await;
    let loaded = store.load("ses").unwrap();

    store
        .reset_session_for_recomp("ses", loaded.row_version)
        .unwrap();

    assert_eq!(stored_authority(&store), Some(false));
}

#[tokio::test(flavor = "current_thread")]
async fn legacy_rows_adopt_by_their_fold_artifacts() {
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let first = call_transform(&handler, big_messages()).await;
    assert_eq!(first["history_summarizer"]["fired"], true, "{first}");
    join_transform_firing(&handler).await;
    let _ = quiet_transform(&handler, big_messages()).await;
    join_transform_firing(&handler).await;
    let folded = store.load("ses").unwrap();
    let folded_identities = store.all_block_identities_for_test("ses");
    assert!(!folded_identities.is_empty());
    let mut legacy = folded.meta.clone();
    legacy.eidnara_folds = None;
    store
        .commit("ses", folded.row_version, &folded.core, &legacy)
        .unwrap();
    assert_eq!(
        store.load_fold_authority("ses").unwrap().applied,
        Some(true),
        "the folded row carries fold coordinates"
    );
    bind_with(&handler, &project, 7, native_config());

    let mut appended = big_messages();
    appended.push(ck("m81", 81, "turn 81"));
    let _ = call_transform(&handler, appended).await;
    assert_eq!(
        stored_authority(&store),
        Some(true),
        "fold artifacts adopt Eidnara"
    );

    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    bind_with(&handler, &project, 7, native_config());
    let _ = call_transform(&handler, big_messages()).await;
    let plain = store.load("ses").unwrap();
    let mut legacy = plain.meta.clone();
    legacy.eidnara_folds = None;
    store
        .commit("ses", plain.row_version, &plain.core, &legacy)
        .unwrap();
    bind_with(&handler, &project, 7, native_config());
    let mut appended = big_messages();
    appended.push(ck("m81", 81, "turn 81"));
    let _ = call_transform(&handler, appended).await;
    assert_eq!(
        stored_authority(&store),
        Some(false),
        "no artifacts adopt the binding"
    );

    // A legacy row that holds block identities and no fold coordinates.
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    bind_with(&handler, &project, 7, native_config());
    let _ = call_transform(&handler, big_messages()).await;
    let additive = store.load("ses").unwrap();
    let mut legacy = additive.meta.clone();
    legacy.eidnara_folds = None;
    store
        .commit_with_block_identities_for_test(
            "ses",
            additive.row_version,
            &additive.core,
            &legacy,
            &memory_store::BlockIdentityDelta {
                upserts: folded_identities,
                ..memory_store::BlockIdentityDelta::default()
            },
        )
        .unwrap();
    assert!(!store.all_block_identities_for_test("ses").is_empty());
    bind_with(&handler, &project, 7, native_config());
    let mut appended = big_messages();
    appended.push(ck("m81", 81, "turn 81"));
    let response = call_transform(&handler, appended).await;
    assert_eq!(
        stored_authority(&store),
        Some(false),
        "stored identities alone adopt the binding"
    );
    assert_eq!(
        response["history_summarizer"]["no_fire"], "native_authority",
        "{response}"
    );
    assert_eq!(
        store.load("ses").unwrap().meta.revert_epoch,
        additive.meta.revert_epoch,
        "adoption over the legacy row runs no authority reset"
    );
    assert_native_state(
        &store,
        "ses",
        "legacy identities are cleared by the native adoption",
    );
}

#[tokio::test(flavor = "current_thread")]
async fn session_status_names_the_applied_authority_and_the_user_config_path() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, dir, project) = handler_with_store(producer, default_test_config());
    let mut config = native_config();
    let user_config = dir
        .path()
        .join("config")
        .join("eidnara")
        .join("eidnara.jsonc");
    config.user_config_path = Some(user_config.clone());
    bind_with(&handler, &project, 7, config);
    let _ = call_transform(&handler, big_messages()).await;

    let summary = status_summary(&handler, 7).await;

    assert!(
        summary.starts_with(&format!(
            "fold authority native; user config encoded:{}; session",
            user_config.display()
        )),
        "{summary}"
    );
}

struct Descent {
    handler: Handler,
    store: Arc<MemoryStore>,
    _dir: tempfile::TempDir,
    project: PathBuf,
    request: Value,
    response: Value,
}

impl Descent {
    fn target(&self) -> memory_store::LoadedState {
        self.store.load(DESCENT_TARGET).unwrap()
    }
}

const DESCENT_TARGET: &str = "authority-lineage-target";

async fn descend_from(source_config: DaemonConfig) -> Descent {
    descend_with_head(source_config, lineage_summary_user()).await
}

async fn descend_with_head(source_config: DaemonConfig, head: IngressMessage) -> Descent {
    let target = DESCENT_TARGET;
    let source = "authority-lineage-source";
    let (handler, store, dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let mut source_binding = binding(project.to_str().unwrap(), source);
    source_binding.config = source_config;
    handler.bind_route(test_route(8), source_binding);
    handler.bind_route(test_route(7), binding(project.to_str().unwrap(), target));
    let source_messages = (1..=10)
        .map(|ordinal| {
            ck(
                &format!("prior-{ordinal}"),
                ordinal,
                &format!("turn {ordinal}"),
            )
        })
        .collect::<Vec<_>>();
    let source_request = native_cache_request(source, source_messages, Vec::new());
    let source_response = call_transform_request_on_channel(
        &handler,
        8,
        serde_json::to_value(source_request).unwrap(),
    )
    .await;
    assert_eq!(source_response["status"], "ok", "{source_response}");
    let source_epoch = store.load(source).unwrap().meta.revert_epoch;
    let configure_lineage = |request: &mut TransformRequest, subagent: bool| {
        request.lineage_switched = true;
        request.is_subagent = subagent;
        request.descent_edge_id = 101;
        request.prior_conversation_key = source.to_string();
        request.prior_epoch = source_epoch;
        request.new_epoch = source_epoch.saturating_add(1);
        request.constituents = vec![(
            source.to_string(),
            target.to_string(),
            source_epoch.saturating_add(1),
        )];
        request.compaction_observed = true;
    };
    let messages = vec![
        head,
        wire_with_role("lineage-tail", 2, "assistant", "continued answer"),
    ];

    let mut subagent = native_cache_request(target, messages.clone(), Vec::new());
    configure_lineage(&mut subagent, true);
    let passthrough =
        call_transform_request(&handler, serde_json::to_value(subagent).unwrap()).await;
    assert_eq!(passthrough["status"], "ok", "{passthrough}");
    assert_eq!(
        store.load(target).unwrap().meta.eidnara_folds,
        None,
        "a protocol passthrough adopts nothing"
    );

    let mut descent = native_cache_request(target, messages, Vec::new());
    configure_lineage(&mut descent, false);
    let request = serde_json::to_value(descent).unwrap();
    let response = call_transform_request(&handler, request.clone()).await;
    assert_eq!(response["status"], "ok", "{response}");
    assert_eq!(response["lineage_switch_consumed_id"], 101);
    Descent {
        handler,
        store,
        _dir: dir,
        project,
        request,
        response,
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_descended_target_carries_the_source_authority() {
    let descent = descend_from(default_test_config()).await;
    let target = descent.target();

    assert_eq!(descent.response["lineage_descent_disposition"], "descended");
    assert_eq!(target.meta.eidnara_folds, Some(true));
    assert!(target.meta.descent_completed);
}

#[tokio::test(flavor = "current_thread")]
async fn a_resent_descent_after_a_change_to_native_is_acknowledged_as_a_replay() {
    let descent = descend_from(default_test_config()).await;
    let descended = descent.target();
    let mut native = binding(descent.project.to_str().unwrap(), DESCENT_TARGET);
    native.config = native_config();
    descent.handler.bind_route(test_route(7), native);

    let resent = call_transform_request(&descent.handler, descent.request.clone()).await;

    assert_eq!(resent["status"], "ok", "{resent}");
    assert_eq!(resent["lineage_switch_consumed_id"], 101);
    assert_eq!(resent["lineage_descent_disposition"], "replay");
    let target = descent.target();
    assert_native_state(
        &descent.store,
        DESCENT_TARGET,
        "resent descent under native authority",
    );
    assert_eq!(target.meta.revert_epoch, descended.meta.revert_epoch + 1);
}

#[tokio::test(flavor = "current_thread")]
async fn an_early_disposition_target_adopts_its_own_binding() {
    let head = wire_with_role("lineage-head", 1, "user", "an ordinary question");
    let descent = descend_with_head(native_config(), head).await;
    let target = descent.target();

    assert_eq!(
        descent.response["lineage_descent_disposition"],
        "not_compaction_shape"
    );
    assert_eq!(target.meta.eidnara_folds, Some(true));
    assert!(!target.meta.descent_completed);
}

#[tokio::test(flavor = "current_thread")]
async fn a_descended_target_whose_binding_disagrees_resets_to_a_first_pass() {
    let descent = descend_from(native_config()).await;
    let target = descent.target();

    assert_eq!(descent.response["lineage_descent_disposition"], "replay");
    assert_eq!(
        target.meta.revert_epoch, 1,
        "one epoch-fenced reset follows the descent"
    );
    assert_eq!(target.meta.eidnara_folds, Some(true));
    assert!(!target.meta.descent_completed);
    assert_eq!(target.meta.ordinal_continuation_base, None);
    assert!(
        target
            .meta
            .last_recut
            .as_deref()
            .is_some_and(|recut| recut.starts_with("fold authority reset to Eidnara")),
        "{:?}",
        target.meta.last_recut
    );
}

async fn native_metadata_bytes(history: u64) -> usize {
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    bind_with(&handler, &project, 7, native_config());
    let full = (1..=history)
        .map(|ordinal| ck(&format!("m{ordinal}"), ordinal, &format!("turn {ordinal}")))
        .collect::<Vec<_>>();
    let response = call_transform(&handler, full).await;
    assert_eq!(response["status"], "ok", "{response}");
    let mut slice = vec![wire_with_role(
        "native-summary",
        1,
        "user",
        "What did we do so far? The conversation so far is summarized here.",
    )];
    slice.extend((1..=40).map(|offset| {
        let ordinal = offset + 1;
        ck(
            &format!("m{}", history + offset),
            ordinal,
            &format!("turn {}", history + offset),
        )
    }));
    let response = call_transform(&handler, slice).await;
    assert_eq!(response["status"], "ok", "{response}");
    let meta = store.load("ses").unwrap().meta;
    assert_native_state(&store, "ses", "native slice");
    serde_json::to_vec(&meta).unwrap().len()
}

#[tokio::test(flavor = "current_thread")]
async fn native_metadata_does_not_grow_with_the_message_count() {
    let small = native_metadata_bytes(1_000).await;
    let large = native_metadata_bytes(20_000).await;

    assert!(
        large.abs_diff(small) * 100 <= small,
        "metadata at 20k messages is {large} bytes against {small} at 1k"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn an_emergency_rerun_after_publication_keeps_the_change_pending() {
    let producer = Arc::new(ProducerState::default());
    producer.block_output.store(true, Ordering::SeqCst);
    let (handler, store, _dir, project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let messages = big_messages();
    let first = call_transform(&handler, messages.clone()).await;
    assert_eq!(first["history_summarizer"]["fired"], true);
    wait_for_count(&producer.starts, 1).await;
    let epoch = store.load("ses").unwrap().meta.revert_epoch;

    bind_with(&handler, &project, 7, native_config());
    let runner = blocking_unit_tests::JoinedUnitRunner::default();
    let emergency =
        handler.test_client_prepare_request(request_with_usage(messages, 48_000, 50_000));
    let mut blocked =
        Box::pin(handler.handle_transform_with_runner(test_route(7), emergency.clone(), &runner));
    blocking_unit_tests::park(&mut blocked).await;
    wait_for_count(&runner.completed, 1).await;
    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
    let response = tool_body(handler.test_client_apply(&emergency, blocked.await));

    assert!(response["action"].is_string(), "{response}");
    assert!(
        m0_text(&response).contains("autonomous summary"),
        "the rerun refolds with the published summary"
    );
    wait_for_idle(&store).await;
    let loaded = store.load("ses").unwrap();
    assert_eq!(loaded.meta.eidnara_folds, Some(true));
    assert_eq!(loaded.meta.revert_epoch, epoch, "the rerun resets nothing");
    assert!(
        status_summary(&handler, 7)
            .await
            .contains("fold authority pending native"),
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_pass_whose_route_is_unbound_while_it_waits_keeps_its_binding_intent() {
    let session = "authority-unbound-wait";
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let mut bound = binding(project.to_str().unwrap(), session);
    bound.config = native_config();
    handler.bind_route(test_route(8), bound);
    let units = Arc::clone(&handler.transform_units)
        .acquire_many_owned(crate::transform_unit::TRANSFORM_UNITS_AT_ONCE as u32)
        .await
        .unwrap();
    let mut request = request(big_messages());
    request["session_id"] = json!(session);
    let mut waiting = Box::pin(call_transform_request_on_channel(&handler, 8, request));
    blocking_unit_tests::park(&mut waiting).await;

    handler.unbind_route(test_route(8));
    drop(units);
    let response = waiting.await;

    assert_eq!(response["status"], "ok", "{response}");
    assert_eq!(
        store.load(session).unwrap().meta.eidnara_folds,
        Some(false),
        "the pass adopts its own binding's authority"
    );
    assert_eq!(
        response["history_summarizer"]["no_fire"], "native_authority",
        "{response}"
    );
    let bindings = handler.bindings.lock().expect("bindings mutex");
    assert!(
        !bindings.by_route[&test_route(7)].first_pass_settled,
        "another session's binding keeps its first pass"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_fold_artifact_written_after_the_plan_replans_the_adoption() {
    let session = "authority-late-artifact";
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let mut bound = binding(project.to_str().unwrap(), session);
    bound.config = native_config();
    handler.bind_route(test_route(9), bound);
    store
        .commit(session, None, &CoreState::empty(), &ModuleMeta::default())
        .unwrap();
    let writer = Arc::clone(&store);
    crate::transform::install_transform_attempt_hook(
        &format!("fold_authority:{session}"),
        move || {
            let loaded = writer.load(session).unwrap();
            let mut meta = loaded.meta.clone();
            meta.history_summarizer.state = HistorySummarizerPhase::AwaitingProducer;
            writer
                .commit(session, loaded.row_version, &loaded.core, &meta)
                .unwrap();
        },
    );
    let mut pass = request(big_messages());
    pass["session_id"] = json!(session);

    let response = call_transform_request_on_channel(&handler, 9, pass).await;

    assert_eq!(response["status"], "ok", "{response}");
    assert_eq!(
        store.load(session).unwrap().meta.eidnara_folds,
        Some(true),
        "the legacy fold artifact decides the adoption"
    );
}

#[tokio::test(flavor = "current_thread")]
async fn a_sibling_bound_during_the_change_keeps_it_pending() {
    let session = "authority-interleave";
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let bound = |config: DaemonConfig| {
        let mut bound = binding(project.to_str().unwrap(), session);
        bound.config = config;
        bound
    };
    let pass = || {
        let mut pass = request_with_usage(big_messages(), 1_000, 50_000);
        pass["session_id"] = json!(session);
        pass
    };
    handler.bind_route(test_route(7), bound(native_config()));
    let _ = call_transform_request_on_channel(&handler, 7, pass()).await;
    let native = store.load(session).unwrap();
    assert_eq!(native.meta.eidnara_folds, Some(false));
    handler.bind_route(test_route(7), bound(default_test_config()));
    let bindings = Arc::clone(&handler.bindings);
    let sibling = bound(native_config());
    crate::transform::install_transform_attempt_hook(
        &format!("fold_authority:{session}"),
        move || {
            bindings
                .lock()
                .expect("bindings mutex")
                .insert(test_route(8), sibling.clone());
        },
    );

    let raced = call_transform_request_on_channel(&handler, 7, pass()).await;

    assert_eq!(raced["status"], "ok", "{raced}");
    let kept = store.load(session).unwrap();
    assert_eq!(kept.meta.eidnara_folds, Some(false));
    assert_eq!(kept.meta.revert_epoch, native.meta.revert_epoch);
    let diagnostics = &raced["history_summarizer"];
    assert_eq!(diagnostics["no_fire"], "native_authority", "{diagnostics}");
    assert!(
        diagnostics["reason"].as_str().is_some_and(
            |reason| reason.contains("fold authority pending eidnara: another binding is open")
        ),
        "{diagnostics}"
    );
}

pub(super) async fn restarted(dir: &tempfile::TempDir) -> (Handler, Arc<MemoryStore>) {
    let data_home = dir.path().join("data");
    let store = Arc::new(reopen_store_after_restart(data_home.to_str().unwrap()).await);
    let handler = Handler::with_producer_factory_and_config(
        Arc::new(TestProducerFactory {
            state: Arc::new(ProducerState::default()),
        }),
        default_test_config(),
    );
    handler.install_store_for_test(Arc::clone(&store));
    (handler, store)
}

#[tokio::test(flavor = "current_thread")]
async fn authority_changes_survive_restarts_and_serve_first_passes() {
    let (handler, store, dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let _ = quiet_transform(&handler, big_messages()).await;
    join_transform_firing(&handler).await;
    let folded = store.load("ses").unwrap();
    assert_eq!(folded.meta.eidnara_folds, Some(true));
    assert!(!store.all_block_identities_for_test("ses").is_empty());
    drop((handler, store));

    let (handler, store) = restarted(&dir).await;
    bind_with(&handler, &project, 7, native_config());
    let _ = call_transform(&handler, big_messages()).await;
    let native = store.load("ses").unwrap();
    assert_native_state(&store, "ses", "after the change to native across a restart");
    assert_eq!(native.meta.revert_epoch, folded.meta.revert_epoch + 1);
    drop((handler, store));

    let (handler, store) = restarted(&dir).await;
    bind_with(&handler, &project, 7, default_test_config());
    let slice = big_messages_from(40);
    let response = quiet_transform(&handler, slice).await;
    assert_eq!(response["status"], "ok", "{response}");
    join_transform_firing(&handler).await;
    let eidnara = store.load("ses").unwrap();
    assert_eq!(eidnara.meta.eidnara_folds, Some(true));
    assert_eq!(eidnara.meta.revert_epoch, native.meta.revert_epoch + 1);
    assert_eq!(eidnara.meta.coverage_ordinal, None);
}

/// `compaction.edits` beside `config`, which names no summarizer or keeps Eidnara's compaction off.
fn with_edits(mut config: DaemonConfig) -> DaemonConfig {
    config.compaction_edits = true;
    config
}

/// The user's file names a summarizer by now: the handler's own configuration does. The session keeps to its binding.
#[tokio::test(flavor = "current_thread")]
async fn a_session_with_the_agents_drops_alone_asks_no_summarizer_and_says_no_stall() {
    let compaction_off = DaemonConfig {
        compaction_enabled: false,
        ..default_test_config()
    };
    for (config, no_fire) in [
        (native_config(), "no_models"),
        (compaction_off, "compaction_off"),
    ] {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        bind_with(&handler, &project, 7, with_edits(config));
        let _ = quiet_transform(&handler, big_messages()).await;
        let loaded = store.load("ses").unwrap();
        let mut stalled = loaded.meta.clone();
        stalled.history_summarizer.last_no_fire = Some("no_models".to_string());
        store
            .commit("ses", loaded.row_version, &loaded.core, &stalled)
            .unwrap();

        let at_the_wall = request_with_usage(big_messages(), 48_000, 50_000);
        let response = call_transform_request(&handler, at_the_wall).await;

        let diagnostics = &response["history_summarizer"];
        assert_eq!(diagnostics["no_fire"], json!(no_fire), "{response}");
        assert_eq!(stored_authority(&store), Some(true), "{no_fire}");
        let status = status_summary(&handler, 7).await;
        assert!(
            status.starts_with("fold authority eidnara; user config "),
            "{status}"
        );
        cache_wrapup_messages(&handler, wrapup_messages(80, 800));
        let request = json!({ "method": "session.wrapup", "session_id": "ses" });
        let wrapup = tool_body(handler.dispatch_value(test_route(7), request).await);
        assert_eq!(wrapup["reason"], "native_authority", "{wrapup}");
        assert_eq!(producer.starts.load(Ordering::SeqCst), 0, "{no_fire}");
        assert_eq!(producer.connects.load(Ordering::SeqCst), 0, "{no_fire}");
    }
}

/// Where Eidnara makes no summary, a pass leaves neither what the user typed nor a tool's output in a file or a cell below
/// the data home, on Pi and on OpenCode, though the request reports the tool and asks for shortened texts. A session whose
/// window Eidnara managed before has both in its stored rows, keeps them behind a start without summaries, and stores
/// nothing further from there on. The capture of messages for memory is off here: what waits in its queue is stored apart. It
/// rejects a pass that stores a text for the tool or the shortening that the request names, or for the agent's drops.
#[tokio::test(flavor = "current_thread")]
async fn a_session_without_summaries_stores_no_text_of_its_messages() {
    let compaction_off = DaemonConfig {
        compaction_enabled: false,
        ..default_test_config()
    };
    let states = [
        ("no model", native_config()),
        ("compaction off", compaction_off.clone()),
        ("no model, edits", with_edits(native_config())),
        ("compaction off, edits", with_edits(compaction_off)),
    ];
    let said = [
        "count the coins",
        "amber lantern folds seven quiet maps",
        "granite whistle borrows a slow umbrella",
    ];
    let later = "ask 1 word";
    let needles = [&said[..], &[later]]
        .concat()
        .iter()
        .map(|text| (text.to_string(), text.as_bytes().to_vec()))
        .collect::<Vec<_>>();
    for turn in [transient_tests::pi_turn(), transient_tests::opencode_turn()] {
        for (state, without) in &states {
            for managed_first in [false, true] {
                let (handler, _store, dir, project) =
                    handler_with_store(Arc::new(ProducerState::default()), default_test_config());
                let pass = async |config: &DaemonConfig, exchanges: u64| {
                    bind_with(&handler, &project, 7, config.clone());
                    let mut request = turn.request(exchanges, 1_000);
                    request["terse_text_compression_enabled"] = json!(true);
                    let response = call_transform_request(&handler, request).await;
                    assert_eq!(response["status"], "ok", "{response}");
                };
                if managed_first {
                    pass(&default_test_config(), 0).await;
                }
                pass(without, 0).await;
                pass(without, 1).await;
                let found = transient_tests::found_below(dir.path(), &needles);
                if !managed_first {
                    assert!(found.is_empty(), "{state}: {found:#?}");
                    continue;
                }
                for text in said {
                    let row = format!("tags.source_bytes: {text}");
                    let is_kept = found.iter().any(|place| place.ends_with(&row));
                    assert!(is_kept, "{state}, {text}: {found:#?}");
                }
                let is_stored = found.iter().any(|place| place.ends_with(later));
                assert!(!is_stored, "{state}: {found:#?}");
            }
        }
    }
}

/// The summarizer is shown what the user typed and is told to keep a line whose wording counts. A summary that quotes one
/// is stored with it, and goes with the session's rows. It rejects a store that cuts the quoted line, and a delete that
/// leaves the summary.
#[tokio::test(flavor = "current_thread")]
async fn a_summary_that_quotes_a_typed_line_is_stored_with_it_until_the_session_is_deleted() {
    let producer = Arc::new(ProducerState::default());
    let typed = "count the coins, twice over";
    let quotes = format!("I counted.\nU: {typed}\nI counted anew.");
    let answer = history_summarizer_output(1, 3, &quotes);
    producer.outputs.lock().unwrap().push_back(answer);
    let (handler, store, _dir, project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let mut messages = big_messages();
    messages[0] = ck("m1", 1, typed);
    let fired = call_transform(&handler, messages).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    join_transform_firing(&handler).await;
    assert!(producer.prompts.lock().unwrap()[0].contains(typed));
    let stored = store.load_history_segments("ses").unwrap();
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].p1.as_deref(), Some(quotes.as_str()));

    let project = project.to_str().unwrap();
    assert!(store.delete_session("ses", project).unwrap() > 0);
    assert_eq!(store.load_history_segments("ses").unwrap(), []);
}

/// A pause under a lifetime of 0 is any time at all, and two readings of the clock can be one.
fn another_millisecond() {
    let (last, until) = (now_ms(), Instant::now() + Duration::from_secs(5));
    while now_ms() <= last {
        assert!(Instant::now() < until, "the clock stands");
        std::thread::yield_now();
    }
}

/// A daemon ended in the middle of a run, and the user then turned Eidnara's summaries off: the run is given up, and a
/// session that it folded earlier carries a drop out in an ordinary pass again.
#[tokio::test(flavor = "current_thread")]
async fn a_run_that_an_ended_daemon_left_holds_back_no_drop_with_edits_alone() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    store
        .replace_history_segments("ses", &[stored_comp(1, 1, 2, "m2", "Hung the door.")])
        .unwrap();
    let served = async |tokens: u64| {
        let window = (1..=6)
            .map(|n| {
                let role = if n % 2 == 1 { "user" } else { "assistant" };
                wire_with_role(&format!("m{n}"), n, role, &format!("said {n}."))
            })
            .collect();
        let mut request = request_with_usage(window, tokens, 50_000);
        request["protected_tags"] = json!(0);
        request["cache_ttl"] = json!("1h");
        let response = call_transform_request(&handler, request).await;
        assert_eq!(response["status"], "ok", "{response}");
        response["messages"].to_string()
    };
    assert!(served(1_000).await.contains("Hung the door."));
    let loaded = store.load("ses").unwrap();
    let mut left = loaded.meta;
    left.history_summarizer.state = HistorySummarizerPhase::Firing;
    store
        .commit("ses", loaded.row_version, &loaded.core, &left)
        .unwrap();
    store
        .append_pending_agent_drops("ses", &["m4#0".to_string()], 1)
        .unwrap();
    let config = DaemonConfig {
        compaction_enabled: false,
        ..with_edits(default_test_config())
    };
    bind_with(&handler, &project, 7, config);

    assert!(served(36_000).await.contains("said 4."), "the run stands");
    let until = Instant::now() + Duration::from_secs(30);
    while store.load_history_summarizer_phase("ses").unwrap() != HistorySummarizerPhase::Idle {
        assert!(Instant::now() < until, "nobody ended the run");
        tokio::task::yield_now().await;
    }
    let behind = served(36_000).await;
    assert!(!behind.contains("said 4."), "{behind}");
    assert!(behind.contains("said 3."), "{behind}");
    assert_eq!(producer.starts.load(Ordering::SeqCst), 0);
}

/// A route with the edits alone answers that it makes no summary, also while the daemon follows a run that the route
/// did not begin. The status alone tells of that run. Here it is one that an earlier process left with its model: it is
/// alive from the pass that takes it up until it has ended.
#[tokio::test(flavor = "current_thread")]
async fn the_status_alone_tells_of_a_run_that_was_left_on_a_route_with_edits_alone() {
    let (producer, handler, store, _dir, project) = a_handler_whose_model_holds_its_answer();
    let messages = big_messages();
    seed_awaiting(&store, &messages);
    bind_with(&handler, &project, 7, edits_without_compaction());
    assert_eq!(is_run_alive(&handler).await, json!(false));

    let taken_up = call_transform(&handler, messages).await;
    let answered = &taken_up["history_summarizer"];
    assert_eq!(answered["no_fire"], "compaction_off", "{taken_up}");
    assert_eq!(is_run_alive(&handler).await, json!(true));

    producer.block_output.store(false, Ordering::SeqCst);
    let until = Instant::now() + TEST_WAIT_BUDGET;
    while is_run_alive(&handler).await == json!(true) {
        assert!(Instant::now() < until, "the run is still alive");
        producer.notify.notify_waiters();
        tokio::time::sleep(TEST_WAIT_POLL).await;
    }
    assert_eq!(store.load_history_segments("ses").unwrap().len(), 1);
    assert_eq!(producer.starts.load(Ordering::SeqCst), 0);
}

/// The same of a run that a pass of this process began, ahead of the bind that leaves the edits alone: its summary is
/// stored once its model answers.
#[tokio::test(flavor = "current_thread")]
async fn a_run_from_before_the_bind_goes_on_and_stores_its_summary_with_edits_alone() {
    let (producer, handler, store, _dir, project) = a_handler_whose_model_holds_its_answer();
    let messages = big_messages();
    let began = call_transform(&handler, messages.clone()).await;
    assert_eq!(began["history_summarizer"]["fired"], true, "{began}");
    wait_for_count(&producer.await_outputs, 1).await;
    bind_with(&handler, &project, 7, edits_without_compaction());

    let behind = call_transform(&handler, messages).await;
    let answered = &behind["history_summarizer"];
    assert_eq!(answered["no_fire"], "compaction_off", "{behind}");
    assert_eq!(is_run_alive(&handler).await, json!(true));
    assert!(store.load_history_segments("ses").unwrap().is_empty());

    producer.block_output.store(false, Ordering::SeqCst);
    producer.notify.notify_waiters();
    wait_for_idle(&store).await;
    assert_eq!(store.load_history_segments("ses").unwrap().len(), 1);
    assert_eq!(producer.starts.load(Ordering::SeqCst), 1);
}

/// A handler whose summarizer model has one answer, which it gives once the test lets it.
fn a_handler_whose_model_holds_its_answer() -> (
    Arc<ProducerState>,
    Handler,
    Arc<MemoryStore>,
    tempfile::TempDir,
    PathBuf,
) {
    let producer = Arc::new(ProducerState::default());
    producer.block_output.store(true, Ordering::SeqCst);
    let told = history_summarizer_output(1, 3, "what the run told");
    producer.outputs.lock().unwrap().push_back(told);
    let (handler, store, dir, project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    (producer, handler, store, dir, project)
}

/// A summarizer is named, Eidnara's compaction is off, and the agent's drops are carried out.
fn edits_without_compaction() -> DaemonConfig {
    with_edits(DaemonConfig {
        compaction_enabled: false,
        ..default_test_config()
    })
}

#[tokio::test(flavor = "current_thread")]
async fn a_drop_is_carried_out_once_across_a_restart_a_later_summarizer_and_the_key_taken_out() {
    const MESSAGES: u64 = 9;
    // What a folding pass takes out by itself.
    const REMINDER: &str = "\n\n<system-reminder>of the host</system-reminder>";
    let window = || -> Vec<IngressMessage> {
        let role = |n: u64| if n % 2 == 1 { "user" } else { "assistant" };
        (1..=MESSAGES)
            .map(|n| {
                let reminder = if n == 1 { REMINDER } else { "" };
                wire_with_role(
                    &format!("m{n}"),
                    n,
                    role(n),
                    &format!("said {n}.{reminder}"),
                )
            })
            .collect()
    };
    let missing = async |handler: &Handler, is_behind_a_pause: bool| -> Vec<u64> {
        let mut request = request_with_usage(window(), 1_000, 50_000);
        request["protected_tags"] = json!(0);
        request["serializer_profile"] = json!("opencode-aisdk");
        request["provider_id"] = json!("anthropic");
        request["cache_ttl"] = json!(if is_behind_a_pause { "0" } else { "1h" });
        another_millisecond();
        let response = call_transform_request(handler, request).await;
        assert_eq!(response["status"], "ok", "{response}");
        let served = response["native_messages"].to_string();
        assert!(served.contains("of the host"), "{response}");
        (1..=MESSAGES)
            .filter(|n| !served.contains(&format!("said {n}.")))
            .collect()
    };
    let state = |store: &MemoryStore| {
        let meta = store.load("ses").unwrap().meta;
        let waiting = store.load_pending_agent_drops("ses").unwrap().len();
        (meta.eidnara_folds, meta.revert_epoch, waiting)
    };
    let mark = |store: &MemoryStore, id: &str| {
        store
            .append_pending_agent_drops("ses", &[id.to_string()], 1)
            .unwrap();
    };
    let edits = || with_edits(native_config());

    let (handler, store, dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    bind_with(&handler, &project, 7, edits());
    assert!(missing(&handler, false).await.is_empty());
    mark(&store, "m4#0");
    assert_eq!(missing(&handler, true).await, [4]);
    let mut refused = edits();
    refused.admission = config::ConfigAdmission::Unresolved {
        reason: "an unknown key".to_string(),
    };
    bind_with(&handler, &project, 7, refused);
    assert_eq!(missing(&handler, true).await, [4]);
    bind_with(&handler, &project, 7, edits());
    mark(&store, "m6#0");
    drop((handler, store));

    let (handler, store) = restarted(&dir).await;
    for config in [edits(), default_test_config()] {
        bind_with(&handler, &project, 7, config);
        assert_eq!(missing(&handler, false).await, [4]);
        assert_eq!(state(&store), (Some(true), 0, 1));
    }

    // Behind the reset the harness's own array goes out, and the drop that was never served still waits.
    for _ in 0..2 {
        bind_with(&handler, &project, 7, native_config());
        assert!(missing(&handler, true).await.is_empty());
        assert_eq!(state(&store), (Some(false), 1, 1));
    }
    bind_with(&handler, &project, 7, edits());
    assert_eq!(missing(&handler, true).await, [6]);
    assert_eq!(state(&store), (Some(true), 2, 0));
}

/// The user turns Eidnara's compaction off and sets the key: the session keeps the summaries that it has. A window that
/// holds none of its messages resets it, as in a session that Eidnara folds.
#[tokio::test(flavor = "current_thread")]
async fn a_folded_session_keeps_its_summaries_with_the_key_until_a_window_without_its_messages() {
    const SUMMARY: &str = "Hung the door.";
    for edits in [true, false] {
        let (handler, store, _dir, project) =
            handler_with_store(Arc::new(ProducerState::default()), default_test_config());
        store
            .replace_history_segments("ses", &[stored_comp(1, 1, 2, "m2", SUMMARY)])
            .unwrap();
        let window = |session: &str| {
            (1..=4)
                .map(|n| ck(&format!("{session}{n}"), n, &format!("{session} says {n}")))
                .collect::<Vec<_>>()
        };
        let folded = quiet_transform(&handler, window("m")).await;
        assert!(folded.to_string().contains(SUMMARY), "{folded}");

        bind_with(
            &handler,
            &project,
            7,
            DaemonConfig {
                compaction_enabled: false,
                compaction_edits: edits,
                ..default_test_config()
            },
        );
        let kept = quiet_transform(&handler, window("m")).await;
        assert_eq!(kept.to_string().contains(SUMMARY), edits, "{kept}");
        let stored = store.load_history_segments("ses").unwrap();
        assert_eq!(stored.is_empty(), !edits);
        let before = store.load("ses").unwrap().meta.revert_epoch;
        let disjoint = quiet_transform(&handler, window("other")).await;
        let resets = store.load("ses").unwrap().meta.revert_epoch - before;
        assert_eq!(resets, u64::from(edits));
        assert_eq!(disjoint["boundary"], Value::Null, "{disjoint}");
        if edits {
            assert_eq!(disjoint["materialize_reason"], "first_render", "{disjoint}");
            assert!(store.load_history_segments("ses").unwrap().is_empty());
        }
    }
}

/// Beside the agent's drops nothing new is stored: the numbers name blocks, and no row holds a text of one.
#[tokio::test(flavor = "current_thread")]
async fn a_session_with_the_agents_drops_alone_stores_the_text_of_no_block() {
    for (config, has_numbers) in [
        (with_edits(native_config()), true),
        (native_config(), false),
    ] {
        let (handler, store, _dir, project) =
            handler_with_store(Arc::new(ProducerState::default()), default_test_config());
        bind_with(&handler, &project, 7, config);
        let mut step = assistant_tool_call("call-1", 2);
        let hangs = tool_result("result-1", 3, "It hangs.");
        step.ck
            .content_mut()
            .extend(hangs.ck.content().iter().cloned());
        let window = vec![
            ck("m1", 1, "Hang the door."),
            step,
            wire_with_role("m3", 3, "assistant", "Done."),
        ];
        let mut request = request_with_usage(window, 1_000, 50_000);
        request["tool_present"] = json!(true);
        request["serializer_profile"] = json!("opencode-aisdk");
        for _ in 0..2 {
            let response = call_transform_request(&handler, request.clone()).await;
            assert_eq!(response["status"], "ok", "{response}");
        }
        let rows = store.load_tags_for_session("ses").unwrap();
        assert_eq!(!rows.is_empty(), has_numbers);
        assert!(
            rows.iter().all(|row| row.source_bytes.is_empty()),
            "{rows:?}"
        );
        assert!(rows.iter().all(|row| row.token_count > 0), "{rows:?}");
    }
}

/// The sentences that the ticket's ruled words bring into the guidance of a session with edits alone, as it is served.
/// The first and the last stand in the full text alone: they are the halves of the sentence that the ruled ones part.
const RULED_SENTENCES: [&str; 4] = [
    "Marking is NOT an immediate delete — it queues the content.",
    "A marked output stays in your requests until the session has paused for longer than the provider's cache lifetime; the next request behind such a pause leaves it out.",
    "While a summary that Eidnara made of this session still stands, a full context window releases it too, as soon as the next request.",
    "So mark a tool output as soon as you're done with it rather than hoarding the call for the end of the turn.",
];

/// `text` without the line of the day, which two answers tell differently around midnight.
fn undated(text: &str) -> String {
    let lines = text
        .lines()
        .filter(|line| !line.starts_with("Today's date:"));
    lines.collect::<Vec<_>>().join("\n")
}

/// Nothing promises the model a summary where none is made, and what a user wrote as guidance stays as written.
#[tokio::test(flavor = "current_thread")]
async fn the_guidance_promises_no_summary_and_no_release_by_pressure_with_edits_alone() {
    let (handler, _store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let own = DaemonConfig {
        prompt_surface_guidance_override: Some("Nothing is lost either way.".to_string()),
        ..with_edits(native_config())
    };
    let guidance = async |config: DaemonConfig, session: &str, preset: &str| {
        let mut bound = binding(project.to_str().unwrap(), session);
        bound.config = config;
        handler.bind_route(test_route(7), bound);
        let request = json!({
            "kind": "guidance.get",
            "session_id": session,
            "tool_present": true,
            "prompt_surface_preset": preset,
        });
        let answer = call_dispatch_request(&handler, request).await;
        answer["bytes"].as_str().unwrap().to_string()
    };
    for preset in ["full", "light"] {
        let folding = guidance(default_test_config(), &format!("folds-{preset}"), preset).await;
        let unset = guidance(native_config(), &format!("unset-{preset}"), preset).await;
        assert_eq!(undated(&folding), undated(&unset), "{preset}");
        let alone = guidance(
            with_edits(native_config()),
            &format!("alone-{preset}"),
            preset,
        )
        .await;
        for promise in ["automatically", "your full context", "either way"] {
            assert!(folding.contains(promise), "{preset}: {promise}");
            assert!(!alone.contains(promise), "{preset}: {promise}");
        }
        // A full window alone releases nothing there, and the text says what does.
        assert!(!alone.contains("under pressure"), "{preset}");
        assert_eq!(folding.contains("under pressure"), preset == "full");
        for (text, is_said) in [(&alone, true), (&folding, false)] {
            assert_eq!(text.contains("behind such a pause"), is_said, "{preset}");
        }
        // Sentences are gone, and none is added but the ruled ones: every other one stands in the folding text, in its
        // order. A session whose summary still stands is served the same text, and there a full window releases.
        let (served, standing) = (undated(&alone), undated(&folding));
        let (mut rest, mut ruled) = (standing.as_str(), Vec::new());
        let sentences = (served.lines())
            .flat_map(|line| line.split_inclusive(". "))
            .flat_map(|said| said.split_inclusive(".** "));
        for sentence in sentences.map(str::trim).filter(|said| !said.is_empty()) {
            if RULED_SENTENCES.contains(&sentence) {
                ruled.push(sentence);
                continue;
            }
            let at = rest.find(sentence);
            let at = at.unwrap_or_else(|| panic!("{preset}: {sentence}"));
            rest = &rest[at + sentence.len()..];
        }
        let brought = if preset == "full" {
            &RULED_SENTENCES[..]
        } else {
            &RULED_SENTENCES[1..3]
        };
        assert_eq!(ruled, brought, "{preset}");
        for kept in [
            "The last 20 tags",
            "\"1-5,8,12-15\"",
            "NEVER drop assistant",
        ] {
            assert!(alone.contains(kept), "{preset}: {kept}");
        }
    }
    let own = guidance(own, "own", "full").await;
    assert!(own.contains("Nothing is lost either way."), "{own}");
}

#[tokio::test(flavor = "current_thread")]
async fn a_session_with_the_agents_drops_alone_gets_no_list_of_tasks_that_nobody_made() {
    let compaction_off = DaemonConfig {
        compaction_enabled: false,
        ..default_test_config()
    };
    for (config, is_added) in [
        (default_test_config(), true),
        (with_edits(compaction_off), false),
    ] {
        let (handler, store, _dir, project) =
            handler_with_store(Arc::new(ProducerState::default()), default_test_config());
        bind_with(&handler, &project, 7, config);
        let mut listed = assistant_tool_call("call-1", 2);
        listed.ck.content_mut()[0] = WireBlock::bare(BlockKind::ToolCall {
            id: "call-1".to_string(),
            name: "todowrite".to_string(),
            input: json!({ "todos": [
                { "content": "Hang the door", "status": "in_progress", "priority": "high" }
            ] }),
            provider_executed: false,
        });
        let window = vec![
            ck("m1", 1, "Go on."),
            listed,
            tool_result("result-1", 3, "saved"),
        ];
        for _ in 0..2 {
            let mut request = request_with_usage(window.clone(), 1_000, 50_000);
            request["todo_tool_present"] = json!(true);
            request["cache_ttl"] = json!("0");
            another_millisecond();
            let response = call_transform_request(&handler, request).await;
            assert_eq!(response["status"], "ok", "{response}");
        }
        let added = store.load("ses").unwrap().meta.synthetic_todo;
        assert_eq!(added.is_some(), is_added);
    }
}

/// The key taken out asks for the reset, which waits for each of the three reasons and then comes once.
#[tokio::test(flavor = "current_thread")]
async fn the_key_taken_out_waits_for_a_sibling_a_later_bind_and_a_busy_summarizer() {
    let (handler, store, _dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let state = |store: &MemoryStore| {
        let meta = store.load("ses").unwrap().meta;
        (meta.eidnara_folds, meta.revert_epoch)
    };
    let pass = async |channel: u16| {
        let request = request_with_usage(vec![ck("m1", 1, "first turn")], 1_000, 50_000);
        let response = call_transform_request_on_channel(&handler, channel, request).await;
        assert_eq!(response["status"], "ok", "{response}");
        response["history_summarizer"]["reason"].to_string()
    };
    bind_with(&handler, &project, 7, with_edits(native_config()));
    pass(7).await;
    assert_eq!(state(&store), (Some(true), 0));

    bind_with(&handler, &project, 8, native_config());
    let sibling = pass(8).await;
    assert!(sibling.contains("another binding is open"), "{sibling}");
    handler.unbind_route(test_route(7));
    let later = pass(8).await;
    assert!(later.contains("it applies at the next bind"), "{later}");

    let loaded = store.load("ses").unwrap();
    let mut busy = loaded.meta.clone();
    busy.history_summarizer.state = HistorySummarizerPhase::AwaitingProducer;
    store
        .commit("ses", loaded.row_version, &loaded.core, &busy)
        .unwrap();
    bind_with(&handler, &project, 8, native_config());
    let summarizing = pass(8).await;
    assert!(
        summarizing.contains("the summarizer is busy"),
        "{summarizing}"
    );
    assert_eq!(state(&store), (Some(true), 0));

    let loaded = store.load("ses").unwrap();
    let mut idle = loaded.meta.clone();
    idle.history_summarizer.state = HistorySummarizerPhase::Idle;
    store
        .commit("ses", loaded.row_version, &loaded.core, &idle)
        .unwrap();
    for _ in 0..2 {
        bind_with(&handler, &project, 8, native_config());
        pass(8).await;
        assert_eq!(state(&store), (Some(false), 1));
    }
}

#[derive(Debug, Clone, Copy)]
enum AuthorityOp {
    Bind { channel: u16, eidnara: bool },
    Unbind { channel: u16 },
    Transform { channel: u16 },
    Status { channel: u16 },
    Restart,
}

#[derive(Default)]
struct AuthorityModel {
    stored: Option<bool>,
    epoch: u64,
    bound: BTreeMap<u16, (bool, bool)>,
}

impl AuthorityModel {
    fn transform(&mut self, channel: u16) {
        let Some(&(intent, settled)) = self.bound.get(&channel) else {
            return;
        };
        let sibling = self.bound.len() > 1;
        match self.stored {
            None => self.stored = Some(intent),
            Some(stored) if stored != intent && !settled && !sibling => {
                self.stored = Some(intent);
                self.epoch += 1;
            }
            Some(_) => {}
        }
        self.bound.insert(channel, (intent, true));
    }

    fn summary(&self, channel: u16) -> Option<String> {
        let &(intent, settled) = self.bound.get(&channel)?;
        let name = fold_authority::authority_name;
        Some(match self.stored {
            None => format!("fold authority unadopted (intent {})", name(intent)),
            Some(stored) if stored != intent => {
                let reason = if !settled && self.bound.len() > 1 {
                    fold_authority::PendingReason::SiblingBound
                } else {
                    fold_authority::PendingReason::LaterBind
                };
                let pending = fold_authority::PendingAuthority {
                    target: intent,
                    reason,
                };
                format!("fold authority {}; {}", name(stored), pending.describe())
            }
            Some(stored) => format!("fold authority {}", name(stored)),
        })
    }
}

fn next_op(state: &mut u64) -> AuthorityOp {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    let channel = 7 + (*state >> 8) as u16 % 2;
    match *state % 16 {
        0..=3 => AuthorityOp::Bind {
            channel,
            eidnara: (*state >> 16).is_multiple_of(2),
        },
        4 => AuthorityOp::Unbind { channel },
        5..=11 => AuthorityOp::Transform { channel },
        12..=14 => AuthorityOp::Status { channel },
        _ => AuthorityOp::Restart,
    }
}

fn aimed_at_a_binding(op: AuthorityOp, model: &AuthorityModel) -> AuthorityOp {
    let channel = match op {
        AuthorityOp::Unbind { channel }
        | AuthorityOp::Transform { channel }
        | AuthorityOp::Status { channel } => channel,
        AuthorityOp::Bind { .. } | AuthorityOp::Restart => return op,
    };
    let Some(&bound) = model
        .bound
        .keys()
        .find(|bound| **bound == channel)
        .or_else(|| model.bound.keys().next())
    else {
        return AuthorityOp::Bind {
            channel,
            eidnara: channel == 7,
        };
    };
    match op {
        AuthorityOp::Unbind { .. } => AuthorityOp::Unbind { channel: bound },
        AuthorityOp::Transform { .. } => AuthorityOp::Transform { channel: bound },
        _ => AuthorityOp::Status { channel: bound },
    }
}

async fn run_authority_history(seed: u64, operations: usize) {
    let (mut handler, mut store, dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    handler.unbind_route(test_route(7));
    let mut model = AuthorityModel::default();
    let mut state = seed.wrapping_add(1).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    let mut trace = Vec::new();
    let mut ordinal = 0u64;
    for _ in 0..operations {
        let op = aimed_at_a_binding(next_op(&mut state), &model);
        trace.push(op);
        let context = || format!("seed {seed}: {trace:?}");
        match op {
            AuthorityOp::Bind { channel, eidnara } => {
                let config = if eidnara {
                    default_test_config()
                } else {
                    native_config()
                };
                bind_with(&handler, &project, channel, config);
                model.bound.insert(channel, (eidnara, false));
            }
            AuthorityOp::Unbind { channel } => {
                handler.unbind_route(test_route(channel));
                model.bound.remove(&channel);
            }
            AuthorityOp::Transform { channel } => {
                ordinal += 1;
                let messages = (1..=ordinal)
                    .map(|n| ck(&format!("m{n}"), n, &format!("turn {n}")))
                    .collect();
                let response = call_transform_request_on_channel(
                    &handler,
                    channel,
                    request_with_usage(messages, 1_000, 50_000),
                )
                .await;
                assert_eq!(response["status"], "ok", "{response} {}", context());
                model.transform(channel);
                let loaded = store.load("ses").unwrap();
                assert_eq!(loaded.meta.eidnara_folds, model.stored, "{}", context());
                assert_eq!(loaded.meta.revert_epoch, model.epoch, "{}", context());
                if loaded.meta.eidnara_folds == Some(false) {
                    assert_native_state(&store, "ses", &context());
                }
            }
            AuthorityOp::Status { channel } => {
                let expected = model.summary(channel).expect("a bound channel");
                let summary = status_summary(&handler, channel).await;
                assert!(
                    summary.starts_with(&format!("{expected}; ")),
                    "{summary} vs {expected}: {}",
                    context()
                );
            }
            AuthorityOp::Restart => {
                drop((handler, store));
                (handler, store) = restarted(&dir).await;
                model.bound.clear();
            }
        }
    }
}

#[tokio::test(flavor = "current_thread")]
async fn bounded_operation_histories_follow_the_authority_model() {
    for seed in 0..100 {
        run_authority_history(seed, 32).await;
    }
}

#[tokio::test(flavor = "current_thread")]
async fn session_status_names_a_stalled_eidnara_summarizer_in_the_authority_prefix() {
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    adopt_eidnara_without_firing(&handler, &store).await;
    let loaded = store.load("ses").unwrap();
    let mut stalled = loaded.meta.clone();
    stalled.history_summarizer.last_no_fire = Some("no_models".to_string());
    store
        .commit("ses", loaded.row_version, &loaded.core, &stalled)
        .unwrap();

    let summary = status_summary(&handler, 7).await;

    let fixture: serde_json::Value = serde_json::from_str(include_str!(
        "../../../packages/opencode-plugin/src/shared/__fixtures__/fold-authority-status.json"
    ))
    .expect("the status fixture parses");
    let stalled_applied = fixture["stalled_applied"]
        .as_str()
        .expect("stalled_applied");
    assert!(
        summary.starts_with(&format!("fold authority {stalled_applied}; user config ")),
        "{summary}"
    );
}

/// The user's own file decides over each new summary of a session that Eidnara folds, whatever the daemon went by before.
/// A request at the wall waits for no summary that is not made. The session keeps Eidnara's folding, the status and a
/// wrapup say why, and a later request that finds the file right begins one.
#[tokio::test(flavor = "current_thread")]
async fn a_folded_session_gets_no_new_summary_that_the_users_file_does_not_allow() {
    for (document, no_fire, stalled, said) in [
        (
            "{",
            "config_unread",
            "configuration unread",
            "cannot be read",
        ),
        (
            r#"{"enabled":false}"#,
            "eidnara_off",
            "Eidnara off",
            "; enabled is off",
        ),
        (
            r#"{"compaction":{"enabled":false}}"#,
            "compaction_off",
            "compaction off",
            "compaction.enabled is off",
        ),
        (
            r#"{"history_summarizer":{"disable":"true"}}"#,
            "no_models",
            "no models",
            "history_summarizer.disable turns the summarizer off",
        ),
    ] {
        let producer = Arc::new(ProducerState::default());
        let (mut handler, store, _dir, project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("eidnara/eidnara.jsonc");
        std::fs::create_dir(file.parent().unwrap()).unwrap();
        std::fs::write(&file, document).unwrap();
        let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
        let base = Some(home.path().as_os_str().to_owned());
        core.summary_consent = crate::memory_capture::UserConsent::of_user_file(
            move || (base.clone(), None),
            &core.capture_switch,
        )
        .of_summaries();
        bind_with(&handler, &project, 7, default_test_config());
        let _ = quiet_transform(&handler, big_messages()).await;
        assert_eq!(stored_authority(&store), Some(true), "{document}");

        let at_the_wall = request_with_usage(big_messages(), 48_000, 50_000);
        let response = call_transform_request(&handler, at_the_wall).await;

        let diagnostics = &response["history_summarizer"];
        assert_eq!(diagnostics["no_fire"], json!(no_fire), "{response}");
        assert_eq!(response["timings"]["emergency_wait"], json!(0.0));
        assert_eq!(stored_authority(&store), Some(true), "the folds stay");
        let status = status_summary(&handler, 7).await;
        let stall = format!("eidnara, summarizer stalled ({stalled} at the last pass)");
        assert!(status.contains(&stall), "{status}");
        cache_wrapup_messages(&handler, wrapup_messages(80, 800));
        let request = json!({
            "method": "session.wrapup",
            "session_id": "ses",
            "command_id": "no-summary"
        });
        let wrapup = tool_body(handler.dispatch_value(test_route(7), request).await);
        assert!(
            wrapup["summary"].as_str().unwrap().contains(said),
            "{wrapup}"
        );
        assert_eq!(producer.starts.load(Ordering::SeqCst), 0, "{document}");
        assert_eq!(producer.connects.load(Ordering::SeqCst), 0, "{document}");

        std::fs::write(&file, "{}").unwrap();
        let response = call_transform(&handler, big_messages()).await;
        assert_eq!(
            response["history_summarizer"]["fired"],
            json!(true),
            "{response}"
        );
    }
}

#[test]
fn status_paths_are_percent_encoded_for_the_summary() {
    assert_eq!(
        status_path(Path::new("/home/a  b/x;y%z/eidnara.jsonc")),
        "encoded:/home/a%20%20b/x%3By%25z/eidnara.jsonc"
    );
    assert_eq!(
        status_path(Path::new("/home/u/.config/eidnara/eidnara.jsonc")),
        "encoded:/home/u/.config/eidnara/eidnara.jsonc"
    );
}

/// A task still queued when a test drops its handler owns the store's lease and releases it after a timer of its own; the restart helper's timer wait between two tries lets the one runtime thread drive that task, so the next try opens the store. On the paused clock the owner's timer fires at half the helper's interval whatever the host's load, and the helper's deadline runs on the wall clock: a helper that yields once, or waits less than the hold, and then blocks leaves the owner waiting until that deadline, and the correct helper opens after one retry.
#[tokio::test(flavor = "current_thread", start_paused = true)]
async fn the_store_reopen_yields_to_a_queued_task_that_holds_the_lease() {
    let (handler, store, dir, _project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let owner = tokio::spawn({
        let store = Arc::clone(&store);
        async move {
            tokio::time::sleep(Duration::from_millis(10)).await;
            drop(store)
        }
    });
    drop((handler, store));
    let data_home = dir.path().join("data");
    let started = tokio::time::Instant::now();
    let _reopened = reopen_store_after_restart(data_home.to_str().unwrap()).await;
    assert!(owner.is_finished(), "the queued owner ran first");
    let waited = started.elapsed();
    assert!(
        (Duration::from_millis(20)..Duration::from_millis(40)).contains(&waited),
        "one retry on the paused clock, waited {waited:?}"
    );
}
