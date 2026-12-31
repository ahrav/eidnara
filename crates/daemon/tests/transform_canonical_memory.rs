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
    DOMAIN, KernelDaemon, SESSION, StartOptions, commit_request, insert_decision, state_kind,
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
    // The first pass records what it served in a commit behind its answer, so the tip can move by itself ahead of this
    // pass's read.
    let pinned = second["project_memory"]["known_as_of"].as_i64().unwrap();
    assert!(
        (quarantined_tip..=daemon.tip()).contains(&pinned),
        "{second}"
    );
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

/// Commits a decision in the daemon's project through a `cli` route, which commits also where memory is off.
async fn commit_through_cli(daemon: &KernelDaemon) {
    let route = daemon.bind_another(8, "cli").await;
    let commit = commit_request(
        daemon.project(),
        "asserted",
        "asserted",
        vec![insert_decision(1)],
    );
    let asserted = daemon.call_on(route, commit).await;
    assert_eq!(state_kind(&asserted), "available", "{asserted}");
}

/// With memory disabled no canonical read is taken: the pass records no
/// composition at all, rather than a `canonical` record for a block it never
/// rendered, and a store that would have withheld is never consulted. A pass
/// whose consumer sends `memory_enabled` as `true` turns no memory on here.
#[tokio::test]
async fn a_memory_disabled_pass_takes_no_canonical_read() {
    let daemon =
        KernelDaemon::start_with_project_config(Some(json!({"memory": {"enabled": false}}))).await;
    commit_through_cli(&daemon).await;
    // `kernel.read` serves no row on this route, so the scope is the one of the project's root.
    let scope_id = format!("project:{}", daemon.project_digest());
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
    let mut carrying = transform_request();
    carrying["memory_enabled"] = json!(true);
    let carried = daemon.call(carrying).await;
    assert_eq!(carried["status"], "ok", "{carried}");
    for response in [response, carried] {
        assert!(
            !served_text(&response).contains("<project-memory>"),
            "{response}"
        );
        assert!(
            response.get("project_memory").is_none(),
            "a disabled pass must record no composition: {response}"
        );
    }
    daemon.shutdown().await;
}

/// A route keeps the configuration it was opened under. Here the open of a session of OpenCode falls inside a save
/// in place of the project's own file, which holds no byte at that moment, and the save ends before the pass with a
/// file that leaves memory on. The pass composes no project memory: one that loads the configuration again would.
#[tokio::test]
async fn a_pass_on_a_route_opened_inside_a_save_of_the_projects_file_composes_no_project_memory() {
    let data = tempfile::tempdir().unwrap();
    let file = data.path().join("project/.eidnara/eidnara.jsonc");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "").unwrap();
    let daemon = KernelDaemon::start_with(StartOptions {
        data: Some(data),
        harness: "opencode".to_owned(),
        ..StartOptions::default()
    })
    .await;
    std::fs::write(&file, "{}").unwrap();
    commit_through_cli(&daemon).await;
    let scope_id = format!("project:{}", daemon.project_digest());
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
    assert!(
        !served_text(&response).contains("<project-memory>"),
        "{response}"
    );
    assert!(response.get("project_memory").is_none(), "{response}");
    daemon.shutdown().await;
}

/// A project's file that gives no object may hold an opt-out that nobody can read or that its bytes still show, so a daemon
/// that starts beside one serves no stored memory there. The file that reads is the control: the same rule is in its prompt.
#[tokio::test]
async fn a_project_file_that_gives_no_object_keeps_stored_memory_out_of_the_prompt() {
    let off = br#"{"memory": {"enabled": false}} "#.as_slice();
    for (name, text, serves) in [
        ("reads", b"{}".to_vec(), true),
        ("Latin-1", [off, b"// d\xe9sactiv\xe9"].concat(), false),
        ("cut short", off[..off.len() - 2].to_vec(), false),
    ] {
        let data = tempfile::tempdir().unwrap();
        let tier = data.path().join("project/.eidnara");
        std::fs::create_dir_all(&tier).unwrap();
        std::fs::write(tier.join("eidnara.jsonc"), text).unwrap();
        let daemon = KernelDaemon::start_in(data, None).await;
        commit_through_cli(&daemon).await;
        commit_verified_memory(
            &daemon.store(),
            "rule",
            "mem-rule",
            &format!("project:{}", daemon.project_digest()),
            "PROJECT_RULES",
            "Keep the public contract.",
        );

        let response = daemon.call(transform_request()).await;
        assert_eq!(response["status"], "ok", "{name}: {response}");
        assert_eq!(
            served_text(&response).contains("Keep the public contract."),
            serves,
            "{name}: {response}"
        );
        daemon.shutdown().await;
    }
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
        support::user_tier_child::run_with_user_tier(
            stringify!(rows_past_the_configured_budget_are_dropped_by_the_reader),
            CHILD,
            r#"{"memory": {"injection_budget_tokens": 500}}"#,
        );
        return;
    }
    // The child reads the user tier that its environment names.
    let daemon = KernelDaemon::start_with(StartOptions {
        user_tier: true,
        ..StartOptions::default()
    })
    .await;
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

    // What a new session's block has no room for, as the list of the memories asks for it.
    let left_out = async || {
        let request = json!({
            "method": "kernel.read",
            "session_id": SESSION,
            "project_root": daemon.project().to_str().unwrap(),
            "surface": "explicit_search",
            "as_of": null,
            "gated": false,
            "block_room": true,
        });
        // Where the daemon commits by itself between its two reads, the answer names nothing.
        for _ in 0..20 {
            let page = daemon.call(request.clone()).await;
            if let Some(ids) = page.get("block_left_out") {
                return ids.clone();
            }
        }
        panic!("no answer says what finds no room")
    };
    assert_eq!(left_out().await, json!([]));
    let unasked = daemon.read("explicit_search", None, None).await;
    assert!(unasked.get("block_left_out").is_none(), "{unasked}");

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
    assert_eq!(left_out().await, json!(["mem-long"]));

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
    assert_eq!(left_out().await, json!(["mem-longer", "mem-long"]));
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
