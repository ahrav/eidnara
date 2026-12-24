//! The transform composes its project-memory block from canonical kernel rows
//! read through the daemon's own store, and pins the snapshot it composed from.

mod support;

use daemon::kernel_route_fixtures::{
    admission, commit_verified_memory, decision_spec_in_domain, intent, memory_decision_spec,
    verify_decision,
};
use kernel::{
    DomainSpec, EventKind, KernelStore, ScopeSpec, ScopeTermSpec, Sensitivity, SourceClass,
    TaintClass,
};
use serde_json::{Value, json};
use support::applied::applied_messages;
use support::kernel_daemon::{
    DOMAIN, KernelDaemon, SESSION, StartOptions, insert_decision, object_ids, state_kind,
};

fn transform_request() -> Value {
    json!({
        "method": "transform",
        "boundary": null,
        "kind": "transform",
        "boundary": null,
        "base_revision": "canonical-memory-base",
        "serializer_profile": "owned-llmrunner",
        "session_id": SESSION,
        "render_config": "canonical-memory",
        "messages": [{
            "mid": "m1",
            "ordinal": 1,
            "ck": {
                "role": "user",
                "content": [{"kind": {"type": "text", "text": "live prompt"}}],
                "meta": {"harness_id": "m1"}
            }
        }]
    })
}

/// Every request in this file carries the same input array, so the recipe applies against any of them.
fn served_text(response: &Value) -> String {
    serde_json::to_string(&applied_messages(&transform_request(), response)).unwrap()
}

#[tokio::test]
async fn transform_composes_project_memory_from_canonical_rows_and_observes_absence() {
    let daemon = KernelDaemon::start().await;
    // The route-asserted decision materializes the bound project's scope and
    // stays a candidate, which the automatic surface withholds.
    let asserted = daemon.commit("asserted", vec![insert_decision(1)]).await;
    assert_eq!(state_kind(&asserted), "available");
    let scope_id = daemon.read("explicit_search", None, None).await["rows"][0]["scope_id"]
        .as_str()
        .unwrap()
        .to_string();
    let store = daemon.store();
    for (key, object_id, kind, summary) in [
        (
            "rule",
            "mem-rule",
            "PROJECT_RULES",
            "Keep the public contract.",
        ),
        (
            "soon-quarantined",
            "mem-quarantine",
            "CONSTRAINTS",
            "Soon quarantined.",
        ),
        ("soon-retired", "mem-retired", "NAMING", "Soon retired."),
        ("old", "mem-old", "ARCHITECTURE", "Old architecture note."),
        ("anti", "mem-anti", "REJECTED_APPROACH", "Shelved design."),
        ("plain-kind", "mem-kind", "memory", "Plain decision kind."),
    ] {
        commit_verified_memory(&store, key, object_id, &scope_id, kind, summary);
    }
    store
        .commit(intent("other-project"), |envelope| {
            envelope.insert_scope(ScopeSpec {
                scope_id: "scope-other".to_string(),
                object_id: "scope-other".to_string(),
                domain_id: DOMAIN.to_string(),
                source_kind: "repo".to_string(),
                source_id: "scope-other".to_string(),
                source_revision: 1,
                sensitivity: Sensitivity::Normal,
                terms: vec![ScopeTermSpec {
                    dimension: "project".to_string(),
                    operator: "exact".to_string(),
                    exact_value: Some("f".repeat(64)),
                    ..ScopeTermSpec::default()
                }],
            })?;
            envelope.insert_decision(memory_decision_spec(
                "mem-other",
                "scope-other",
                "PROJECT_RULES",
                "Other project rule.",
            ))?;
            verify_decision(envelope, "mem-other")?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("other-domain"), |envelope| {
            envelope.insert_decision(decision_spec_in_domain(
                "note-arch",
                &scope_id,
                DOMAIN,
                "ARCHITECTURE",
                "Architecture from another domain.",
            ))?;
            verify_decision(envelope, "note-arch")?;
            Ok(String::new())
        })
        .unwrap();
    store
        .commit(intent("shape"), |envelope| {
            envelope.retire_decision("mem-retired")?;
            let mut replacement = memory_decision_spec(
                "mem-new",
                &scope_id,
                "ARCHITECTURE",
                "New architecture note.",
            );
            replacement.source_id = "mem-old-lineage".to_string();
            replacement.source_revision = 2;
            envelope.supersede_decision("mem-old", replacement)?;
            Ok(String::new())
        })
        .unwrap();
    let tip = daemon.tip();

    let first = daemon.call(transform_request()).await;
    assert_eq!(first["status"], "ok", "{first}");
    assert_eq!(first["action"], "HARD", "{first}");
    let text = served_text(&first);
    assert!(text.contains("<project-memory>"), "{text}");
    assert!(
        text.contains("mem-rule: Keep the public contract."),
        "{text}"
    );
    assert!(text.contains("mem-quarantine: Soon quarantined."), "{text}");
    for absent in [
        "decision 1",
        "Soon retired.",
        "Old architecture note.",
        "Shelved design.",
        "Plain decision kind.",
        "Other project rule.",
        "Architecture from another domain.",
    ] {
        assert!(!text.contains(absent), "{absent} leaked into {text}");
    }
    assert_eq!(
        first["project_memory"],
        json!({
            "kind": "canonical",
            "known_as_of": tip,
            "truncated": false,
            "revision": first["project_memory"]["revision"],
        }),
        "{first}"
    );
    assert!(first["project_memory"]["revision"].is_u64());

    // A quarantine between two passes hides the row on the next pinned read.
    store
        .commit(intent("quarantine"), |envelope| {
            envelope.record_admission(admission(
                "mem-quarantine",
                EventKind::Quarantine,
                None,
                (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
            ))?;
            Ok(String::new())
        })
        .unwrap();
    let quarantined_tip = daemon.tip();
    assert!(quarantined_tip > tip);

    let second = daemon.call(transform_request()).await;
    assert_eq!(second["status"], "ok", "{second}");
    assert_eq!(second["action"], "HARD", "{second}");
    assert_eq!(
        second["materialize_reason"], "project_memory_epoch",
        "{second}"
    );
    let text = served_text(&second);
    assert!(
        text.contains("mem-rule: Keep the public contract."),
        "{text}"
    );
    assert!(!text.contains("Soon quarantined."), "{text}");
    assert_eq!(second["project_memory"]["kind"], "canonical");
    assert_eq!(second["project_memory"]["known_as_of"], quarantined_tip);
    assert_eq!(second["project_memory"]["truncated"], false);
    assert_ne!(
        second["project_memory"]["revision"],
        first["project_memory"]["revision"]
    );

    // A pass with unchanged rows keeps the frozen m0.
    let third = daemon.call(transform_request()).await;
    assert_eq!(third["status"], "ok", "{third}");
    assert_ne!(third["action"], "HARD", "{third}");
    assert_eq!(third["project_memory"], second["project_memory"]);

    // Unknown top-level fields such as `claim_lane` are ignored rather than rejected.
    let mut with_lane = transform_request();
    with_lane["claim_lane"] = json!({"enabled": true, "snapshot_vector": null});
    let ignored = daemon.call(with_lane).await;
    assert_eq!(ignored["status"], "ok", "{ignored}");
    assert_eq!(ignored["project_memory"], third["project_memory"]);
    assert_eq!(served_text(&ignored), served_text(&third));
    daemon.shutdown().await;
}

/// Emits `count` outbox rows in one commit, so a registered consumer that never
/// acknowledges falls behind by that many positions once they are published.
fn emit_outbox_rows(store: &KernelStore, first: i64, count: i64) {
    store
        .commit(intent(&format!("domains-{first}-{count}")), |envelope| {
            for index in first..first + count {
                envelope.insert_domain(DomainSpec {
                    domain_id: format!("lag-domain-{index}"),
                    object_id: format!("lag-object-{index}"),
                    name: format!("lag-{index}"),
                    source_kind: "repo".to_string(),
                    source_id: format!("lag-source-{index}"),
                    source_revision: index,
                    sensitivity: Sensitivity::Normal,
                })?;
            }
            Ok(String::new())
        })
        .unwrap();
}

/// A registered outbox consumer that stops acknowledging, as a search projection whose rebuild stalls does, maintains derived state only. The automatic memory read keeps serving the canonical rows at the tip, so a statement committed while the consumer is stalled reaches the next pass, while a gated `kernel.read` over the same store still reports the lag.
#[tokio::test]
async fn a_stalled_consumer_leaves_project_memory_served_from_current_canonical_rows() {
    let daemon = KernelDaemon::start().await;
    let asserted = daemon.commit("asserted", vec![insert_decision(1)]).await;
    assert_eq!(state_kind(&asserted), "available");
    let scope_id = daemon.read("explicit_search", None, None).await["rows"][0]["scope_id"]
        .as_str()
        .unwrap()
        .to_string();
    let store = daemon.store();
    commit_verified_memory(
        &store,
        "rule",
        "mem-rule",
        &scope_id,
        "PROJECT_RULES",
        "Keep the public contract.",
    );

    // The consumer registers and acknowledges once, then stops while the outbox moves past it by the position threshold.
    let registered = store
        .commit(intent("register-indexer"), |envelope| {
            envelope.register_outbox_consumer("indexer", 1)?;
            Ok(String::new())
        })
        .unwrap()
        .commit_seq;
    store.acknowledge_outbox("indexer", registered, 1).unwrap();
    for batch in 0..4 {
        emit_outbox_rows(&store, batch * 2_500, 2_500);
    }
    let newest_boundary = store
        .pending_outbox(usize::MAX)
        .unwrap()
        .into_iter()
        .filter(|entry| entry.commit_boundary)
        .map(|entry| entry.outbox_position)
        .max()
        .unwrap();
    store
        .mark_outbox_published_through(newest_boundary, 1)
        .unwrap();
    let lag = store.outbox_lag(i64::MAX / 2).unwrap();
    assert!(
        daemon::kernel_routes::serving::lag_threshold_tripped(&lag),
        "{lag:?}"
    );
    let mut gated = json!({
        "method": "kernel.read",
        "session_id": SESSION,
        "project_root": daemon.project().to_str().unwrap(),
        "surface": "explicit_search",
        "as_of": null,
        "gated": true,
    });
    let stale = daemon.call(gated.clone()).await;
    assert_eq!(state_kind(&stale), "stale", "{stale}");

    // The pass pins the tip it reads; work the pass commits after its read can move the tip past it.
    let read_from = daemon.tip();
    let served = daemon.call(transform_request()).await;
    assert_eq!(served["status"], "ok", "{served}");
    assert_eq!(served["action"], "HARD", "{served}");
    assert!(
        served_text(&served).contains("mem-rule: Keep the public contract."),
        "{served}"
    );
    assert_eq!(served["project_memory"]["kind"], "canonical", "{served}");
    let pinned = served["project_memory"]["known_as_of"].as_i64().unwrap();
    assert!((read_from..=daemon.tip()).contains(&pinned), "{served}");

    // A statement committed while the consumer stays stalled reaches the next pass, read at the new tip.
    commit_verified_memory(
        &store,
        "port",
        "mem-port",
        &scope_id,
        "PROJECT_RULES",
        "Serve the API on the configured port.",
    );
    let tip = daemon.tip();
    let current = daemon.call(transform_request()).await;
    assert_eq!(current["status"], "ok", "{current}");
    assert_eq!(current["action"], "HARD", "{current}");
    assert_eq!(
        current["materialize_reason"], "project_memory_epoch",
        "{current}"
    );
    let text = served_text(&current);
    assert!(
        text.contains("mem-rule: Keep the public contract."),
        "{text}"
    );
    assert!(
        text.contains("mem-port: Serve the API on the configured port."),
        "{text}"
    );
    let pinned = current["project_memory"]["known_as_of"].as_i64().unwrap();
    assert!((tip..=daemon.tip()).contains(&pinned), "{current}");
    gated["as_of"] = json!(tip);
    assert_eq!(state_kind(&daemon.call(gated).await), "stale");
    daemon.shutdown().await;
}

/// With memory disabled no canonical read is taken: the pass records no
/// composition at all, rather than a `canonical` record for a block it never
/// rendered, and a store that would have withheld is never consulted.
#[tokio::test]
async fn a_memory_disabled_pass_takes_no_canonical_read() {
    let daemon =
        KernelDaemon::start_with_project_config(Some(json!({"memory": {"enabled": false}}))).await;
    let asserted = daemon.commit("asserted", vec![insert_decision(1)]).await;
    assert_eq!(state_kind(&asserted), "available");
    let scope_id = daemon.read("explicit_search", None, None).await["rows"][0]["scope_id"]
        .as_str()
        .unwrap()
        .to_string();
    commit_verified_memory(
        &daemon.store(),
        "rule",
        "mem-rule",
        &scope_id,
        "PROJECT_RULES",
        "Keep the public contract.",
    );

    let response = daemon.call(transform_request()).await;
    assert_eq!(response["status"], "ok", "{response}");
    assert_eq!(response["action"], "HARD", "{response}");
    assert!(
        !served_text(&response).contains("<project-memory>"),
        "{response}"
    );
    assert!(
        response.get("project_memory").is_none(),
        "a disabled pass must record no composition: {response}"
    );
    daemon.shutdown().await;
}

/// The reader trims injectable rows to the configured memory budget before
/// pinning them, so a row the budget cannot admit is neither rendered nor
/// digested into the revision, and the block's `ALSO_IN_MEMORY` element says
/// that a statement was left out. This budget keeps the short row in the
/// second selection, so the first row it leaves out adds the element, which
/// is a new revision and one HARD fold here; a second such row changes
/// neither the delivered row nor the element's line, so the block is the
/// same bytes and the pass folds nothing.
#[tokio::test]
async fn rows_past_the_configured_budget_are_dropped_by_the_reader() {
    const CHILD: &str = "EIDNARA_TEST_CANONICAL_MEMORY_USER_CONFIG";
    if std::env::var_os(CHILD).is_none() {
        let config_home = tempfile::tempdir().unwrap();
        let config_dir = config_home.path().join("eidnara");
        std::fs::create_dir(&config_dir).unwrap();
        std::fs::write(
            config_dir.join("eidnara.jsonc"),
            r#"{"memory": {"injection_budget_tokens": 500}}"#,
        )
        .unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg(stringify!(
                rows_past_the_configured_budget_are_dropped_by_the_reader
            ))
            .arg("--nocapture")
            .env("XDG_CONFIG_HOME", config_home.path())
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "user-config reader test failed:\n{}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        return;
    }
    let daemon = KernelDaemon::start().await;
    let asserted = daemon.commit("asserted", vec![insert_decision(1)]).await;
    assert_eq!(state_kind(&asserted), "available");
    let scope_id = daemon.read("explicit_search", None, None).await["rows"][0]["scope_id"]
        .as_str()
        .unwrap()
        .to_string();
    let store = daemon.store();
    const SHORT: &str = "mem-short: Keep the public contract.";
    const ELEMENT: &str = r"\nfurther statements of the user\n</ALSO_IN_MEMORY>\n";
    // The block of a served response, as it reads in the JSON text of the
    // applied messages, and that block split around its `ALSO_IN_MEMORY`
    // element.
    let block = |text: &str| -> String {
        let start = text.find("<project-memory>").expect("the block");
        let end = text.find("</project-memory>").expect("the block's end");
        text[start..end].to_owned()
    };
    let around_element = |block: &str| -> (String, String) {
        let start = block.find("<ALSO_IN_MEMORY note=").expect("the element");
        let end = block.find(ELEMENT).expect("the element's end") + ELEMENT.len();
        (
            format!("{}{}", &block[..start], &block[end..]),
            block[start..end].to_owned(),
        )
    };
    commit_verified_memory(
        &store,
        "short",
        "mem-short",
        &scope_id,
        "PROJECT_RULES",
        "Keep the public contract.",
    );

    // The budget holds the one row: the block leaves nothing out and
    // carries no element.
    let whole = daemon.call(transform_request()).await;
    assert_eq!(whole["status"], "ok", "{whole}");
    let text = served_text(&whole);
    assert!(text.contains(SHORT), "{text}");
    assert!(!text.contains("ALSO_IN_MEMORY"), "{text}");
    let bare_block = block(&text);

    // A row the budget cannot admit: the delivered row is the same, the
    // element says a statement was left out, and the new revision folds
    // the session's m0 once.
    let long_summary = "x ".repeat(2_000);
    commit_verified_memory(
        &store,
        "long",
        "mem-long",
        &scope_id,
        "PROJECT_RULES",
        &long_summary,
    );
    let first = daemon.call(transform_request()).await;
    assert_eq!(first["status"], "ok", "{first}");
    assert_eq!(first["action"], "HARD", "{first}");
    assert_eq!(
        first["materialize_reason"], "project_memory_epoch",
        "{first}"
    );
    assert_ne!(
        first["project_memory"]["revision"], whole["project_memory"]["revision"],
        "{first}"
    );
    let text = served_text(&first);
    assert!(text.contains(SHORT), "{text}");
    assert!(!text.contains("mem-long"), "{text}");
    assert!(text.contains(ELEMENT), "{text}");
    assert_eq!(first["project_memory"]["kind"], "canonical", "{first}");
    // The block differs from the one before by the element alone, which
    // holds the statements line and no other.
    let with_element = block(&text);
    let (rest, element) = around_element(&with_element);
    assert_eq!(rest, bare_block, "{text}");
    assert_eq!(element.matches(r"\n").count(), 3, "{element}");

    // A second row the budget excludes changes no rendered byte, so the
    // revision holds and the frozen m0 is kept.
    commit_verified_memory(
        &store,
        "longer",
        "mem-longer",
        &scope_id,
        "PROJECT_RULES",
        &format!("{long_summary} and more"),
    );
    let second = daemon.call(transform_request()).await;
    assert_eq!(second["status"], "ok", "{second}");
    assert_ne!(second["action"], "HARD", "{second}");
    assert_eq!(
        second["project_memory"]["revision"], first["project_memory"]["revision"],
        "{second}"
    );
    assert_eq!(block(&served_text(&second)), with_element, "{second}");
    daemon.shutdown().await;
}

/// On a host whose search lifecycle owner runs the claim consumer, the consumer's descriptors reach the search projection, so its lag counts toward a read's freshness: while it trails the tip past the age threshold, a gated explicit search reports `stale` and the health block counts the consumer and reports the lag. The harness installs the owner through the daemon's activation and holds its claim slices, so the consumer registered here stays behind.
#[tokio::test]
async fn a_lagging_claim_consumer_counts_on_a_host_with_a_search_lifecycle_owner() {
    use daemon::claim_sources::{CLAIM_CONSUMER, ClaimMaterializer};
    let daemon = KernelDaemon::start().await;
    assert!(
        daemon.handler().search_lifecycle().is_some(),
        "the harness installs a search lifecycle owner"
    );
    let store = daemon.store();
    ClaimMaterializer::register(&store, 1).unwrap();
    let asserted = daemon.commit("asserted", vec![insert_decision(1)]).await;
    assert_eq!(state_kind(&asserted), "available");
    let claims_at = store
        .outbox_consumer_checkpoint(CLAIM_CONSUMER)
        .unwrap()
        .expect("the claim consumer is registered");
    assert!(
        claims_at < daemon.tip(),
        "the claim consumer trails the tip"
    );
    let late = i64::MAX / 2;
    let all = store.outbox_lag(late).unwrap();
    assert!(
        daemon::kernel_routes::serving::lag_threshold_tripped(&all),
        "{all:?}"
    );

    let stale = daemon
        .call(json!({
            "method": "kernel.read",
            "session_id": SESSION,
            "project_root": daemon.project().to_str().unwrap(),
            "surface": "explicit_search",
            "as_of": null,
            "gated": true,
            "now_ms": late,
        }))
        .await;
    assert_eq!(state_kind(&stale), "stale", "{stale}");
    daemon.handler().sample_kernel_health_for_test(late).await;
    let health = host_runtime::CompositeComponent::health(daemon.handler()).await;
    let kernel = &health.metrics.as_ref().expect("health metrics")["kernel"];
    assert_eq!(kernel["required_consumer_count"], all.consumer_count);
    assert_eq!(kernel["lag_threshold_tripped"], true);
    assert_eq!(health.status, host_runtime::HealthStatus::Degraded);
    daemon.shutdown().await;
}

/// Under the build's `NUMBERED_BLOCK`, a pass of a session bound under the
/// `opencode` harness and one bound under another harness both open the
/// fact's line with its id.
#[tokio::test]
async fn an_opencode_session_and_another_harness_open_their_lines_with_ids() {
    for harness in ["opencode", "test"] {
        let daemon = KernelDaemon::start_with(StartOptions {
            harness: harness.to_owned(),
            ..StartOptions::default()
        })
        .await;
        let asserted = daemon.commit("asserted", vec![insert_decision(1)]).await;
        assert_eq!(state_kind(&asserted), "available", "{harness}");
        let scope_id = daemon.read("explicit_search", None, None).await["rows"][0]["scope_id"]
            .as_str()
            .unwrap()
            .to_string();
        commit_verified_memory(
            &daemon.store(),
            "short",
            "mem-short",
            &scope_id,
            "PROJECT_RULES",
            "Keep the public contract.",
        );
        let served = daemon.call(transform_request()).await;
        assert_eq!(served["status"], "ok", "{harness}: {served}");
        let text = served_text(&served);
        assert!(text.contains("<project-memory>"), "{harness}: {text}");
        assert!(
            text.contains(r"\nmem-short: Keep the public contract.\n"),
            "{harness}: {text}"
        );
    }
}

/// A read by id names a memory by the start of its id once a pass has frozen the session's
/// block beside its m0: a start that one fact of the block has reads that fact, and a start
/// that two facts share reads nothing. Before any pass the session holds no block to answer
/// from, and a start reads nothing, whatever the store holds. A whole id reads its object
/// throughout.
#[tokio::test]
async fn a_read_by_id_takes_the_start_of_an_id_the_sessions_block_holds() {
    let daemon = KernelDaemon::start().await;
    let asserted = daemon.commit("asserted", vec![insert_decision(1)]).await;
    assert_eq!(state_kind(&asserted), "available");
    let scope_id = daemon.read("explicit_search", None, None).await["rows"][0]["scope_id"]
        .as_str()
        .unwrap()
        .to_string();
    // The two ids agree through seven digits and differ at the eighth.
    let rule = "mem_0123456a9f3c1e7a5b2d8c4f6a0e1b3d";
    let constraint = "mem_0123456b9f3c1e7a5b2d8c4f6a0e1b3d";
    let store = daemon.store();
    commit_verified_memory(
        &store,
        "rule",
        rule,
        &scope_id,
        "PROJECT_RULES",
        "Keep the public contract.",
    );
    commit_verified_memory(
        &store,
        "constraint",
        constraint,
        &scope_id,
        "CONSTRAINTS",
        "Ship on Tuesdays.",
    );
    let nothing: [&str; 0] = [];

    let named = daemon
        .read("explicit_search", None, Some(&["mem_0123456a"]))
        .await;
    assert_eq!(object_ids(&named), nothing, "{named}");
    let whole = daemon.read("explicit_search", None, Some(&[rule])).await;
    assert_eq!(object_ids(&whole), [rule], "{whole}");

    let pass = daemon.call(transform_request()).await;
    assert_eq!(pass["status"], "ok", "{pass}");
    assert_eq!(pass["action"], "HARD", "{pass}");
    let text = served_text(&pass);
    assert!(
        text.contains(&format!("{rule}: Keep the public contract.")),
        "{text}"
    );
    assert!(
        text.contains(&format!("{constraint}: Ship on Tuesdays.")),
        "{text}"
    );

    let named = daemon
        .read("explicit_search", None, Some(&["mem_0123456a"]))
        .await;
    assert_eq!(object_ids(&named), [rule], "{named}");
    let both = daemon
        .read("explicit_search", None, Some(&["mem_0123456b", rule]))
        .await;
    assert_eq!(object_ids(&both), [rule, constraint], "{both}");
    // A start and the id it names are one object, read once.
    let once = daemon
        .read("explicit_search", None, Some(&["mem_0123456a", rule]))
        .await;
    assert_eq!(object_ids(&once), [rule], "{once}");
    // Seven digits, which both facts start with, name neither, and five are no start a block shows.
    for start in ["mem_0123456", "mem_01234"] {
        let read = daemon.read("explicit_search", None, Some(&[start])).await;
        assert_eq!(object_ids(&read), nothing, "{start}: {read}");
    }
    let whole = daemon
        .read("explicit_search", None, Some(&[constraint]))
        .await;
    assert_eq!(object_ids(&whole), [constraint], "{whole}");
    daemon.shutdown().await;
}
