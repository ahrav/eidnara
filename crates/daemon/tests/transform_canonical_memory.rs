//! The transform composes its project-memory block from canonical kernel rows
//! read through the daemon's own store, and pins the snapshot it composed from.

mod support;

use std::path::Path;

use daemon::kernel_route_fixtures::{
    admission, commit_verified_memory, decision_spec_in_domain, intent, memory_decision_spec,
    route_identity, verify_decision,
};
use host_runtime::{BindOutcome, CompositeComponent as _, RouteHandle};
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

/// A project's file that gives no object may hold an opt-out that nobody can read, so a daemon that starts beside one
/// serves no stored memory there. The file that reads is the control: the same rule is in its prompt.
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

/// A daemon whose user names `folders` of its project in the own settings file, as those whose memory is given beside the
/// project's.
async fn daemon_naming(folders: &[&str]) -> KernelDaemon {
    let data = tempfile::tempdir().unwrap();
    let home = std::fs::canonicalize(data.path()).unwrap();
    let project = home.join("project");
    let paths = folders.iter().map(|folder| project.join(folder));
    let named = json!({"memory": {"beside_checkout": paths.collect::<Vec<_>>()}});
    let config_home = home.join("config-home");
    std::fs::create_dir_all(config_home.join("eidnara")).unwrap();
    std::fs::write(config_home.join("eidnara/eidnara.jsonc"), named.to_string()).unwrap();
    KernelDaemon::start_with(StartOptions {
        data: Some(data),
        config_home: Some(config_home),
        ..StartOptions::default()
    })
    .await
}

/// A pass of `route` for a session that works in the folder `beneath` the root, which the served text is asked of.
async fn served_in(daemon: &KernelDaemon, route: RouteHandle, beneath: &str) -> String {
    let mut request = transform_request();
    request["working_directory"] = json!(beneath);
    let served = daemon.call_on(route, request).await;
    assert_eq!(served["status"], "ok", "{served}");
    served_text(&served)
}

/// The route `channel` of a session of `principal` at `root`, and the scope under which the store keeps what is kept for
/// that person alone there, or for everyone where no one is named.
async fn route_and_scope(
    daemon: &KernelDaemon,
    channel: u16,
    root: &Path,
    principal: Option<&str>,
) -> (RouteHandle, String) {
    std::fs::create_dir_all(root).unwrap();
    let route = RouteHandle { channel, epoch: 1 };
    let mut identity = route_identity(root, "test", SESSION);
    identity.principal = principal.map(str::to_owned);
    assert!(matches!(
        daemon.handler().bind(route, identity).await,
        BindOutcome::Accept
    ));
    let mut first = insert_decision(i64::from(channel));
    first["spec"]["principal_only"] = json!(principal.is_some());
    let key = format!("first-{channel}");
    let laid = commit_request(root, &key, &key, vec![first]);
    assert_eq!(state_kind(&daemon.call_on(route, laid).await), "available");
    let read = json!({
        "method": "kernel.read", "session_id": SESSION, "project_root": root.to_str().unwrap(),
        "surface": "explicit_search", "as_of": null, "gated": false,
    });
    let rows = daemon.call_on(route, read).await["rows"].take();
    let own = format!("decision-object-{channel}");
    let mut rows = rows.as_array().unwrap().iter();
    let row = rows.find(|row| row["object"]["object_id"] == own).unwrap();
    (route, row["scope_id"].as_str().unwrap().to_owned())
}

/// What a folder that the user names kept under its own path is in the block of a session there, marked and beside the
/// project's, and in that of no session elsewhere. What one person keeps there alone is that person's. Rejects a daemon
/// that reads one of the two alone, one that reads each folder unasked or outside of the project, one that gives a folder's
/// rows to the whole project or a person's to another, and one that leaves out whose they are.
#[tokio::test]
async fn a_session_in_a_folder_that_the_user_names_is_given_what_it_kept_beside_the_projects() {
    let daemon = daemon_naming(&["services/api/../api", "link", "../away"]).await;
    let (project, store) = (daemon.project().to_owned(), daemon.store());
    let folder = project.join("services/api");
    let away = daemon.data_home().join("away");
    let roots = [
        (21, "rule", project.clone(), None),
        (22, "own", folder.clone(), None),
        (23, "alice", folder.clone(), Some("alice")),
        (24, "bob", folder.clone(), Some("bob")),
        (25, "beside", project.join("services/web"), None),
        (26, "above", project.join("services"), None),
        (27, "away", away.clone(), None),
    ];
    for (channel, name, root, principal) in &roots {
        let (_, scope) = route_and_scope(&daemon, *channel, root, *principal).await;
        let (id, text) = (format!("mem-{name}"), format!("What {name} says."));
        commit_verified_memory(&store, name, &id, &scope, "PROJECT_RULES", &text);
    }
    std::os::unix::fs::symlink(&away, project.join("link")).unwrap();
    let nobody = daemon.bind_root(31, &project).await;
    let (alice, _) = route_and_scope(&daemon, 32, &project, Some("alice")).await;
    let shown = |text: &str| -> Vec<String> {
        let lines = text.split(r"\n").filter(|line| line.starts_with("mem-"));
        lines.map(str::to_owned).collect()
    };
    let own = " (kept for this folder alone)";
    let rule = "mem-rule: What rule says.".to_owned();
    let both = [format!("mem-own{own}: What own says."), rule.clone()];
    let text = served_in(&daemon, nobody, "services/api").await;
    assert_eq!(shown(&text), both);
    for beneath in ["", "services/web", "services", "link", "../away"] {
        let text = served_in(&daemon, nobody, beneath).await;
        assert_eq!(shown(&text), [rule.as_str()], "{beneath:?}");
    }
    let hers = shown(&served_in(&daemon, alice, "services/api").await).join("\n");
    assert_eq!(hers.matches(own).count(), 2, "{hers}");
    for (text, is_given) in [
        ("What own", true),
        ("What alice", true),
        ("What bob", false),
    ] {
        assert_eq!(hers.contains(text), is_given, "{text}: {hers}");
    }
    daemon.shutdown().await;
}

/// Where the folder's own settings file turns memory off, or its project was archived, nothing that the folder kept is
/// read, and the project's rows stand. A project's file names no folder. Rejects a daemon that asks the project's
/// configuration alone, and one that takes the word from a repository.
#[tokio::test]
async fn nothing_of_a_folder_is_given_whose_own_file_or_whose_archive_says_no() {
    let daemon = daemon_naming(&["by-file", "by-archive"]).await;
    let by_project = daemon.project().join("by-project");
    let named = json!({"memory": {"beside_checkout": [by_project]}});
    std::fs::create_dir(daemon.project().join(".eidnara")).unwrap();
    let file = daemon.project().join(".eidnara/eidnara.jsonc");
    std::fs::write(file, named.to_string()).unwrap();
    let (route, scope) = route_and_scope(&daemon, 21, daemon.project(), None).await;
    let rule = "Keep the public contract.";
    commit_verified_memory(
        &daemon.store(),
        "r",
        "mem-rule",
        &scope,
        "PROJECT_RULES",
        rule,
    );
    for (channel, name) in [(22, "by-file"), (23, "by-archive"), (24, "by-project")] {
        let folder = daemon.project().join(name);
        let (_, scope) = route_and_scope(&daemon, channel, &folder, None).await;
        let text = format!("What {name} says.");
        commit_verified_memory(&daemon.store(), name, name, &scope, "PROJECT_RULES", &text);
        let is_named = name != "by-project";
        let served = served_in(&daemon, route, name).await;
        assert_eq!(served.contains(&text), is_named, "{name}: {served}");
        if !is_named {
            continue;
        }
        if name == "by-file" {
            std::fs::create_dir(folder.join(".eidnara")).unwrap();
            let file = folder.join(".eidnara/eidnara.jsonc");
            std::fs::write(file, r#"{"memory": {"enabled": false}}"#).unwrap();
        } else {
            let operator = daemon.bind_root_as(channel + 10, &folder, "cli").await;
            let order =
                json!({"op": "archive_project", "operator_id": "operator-1", "archived": true});
            let archive = commit_request(&folder, "archive", "archive", vec![order]);
            let answer = daemon.call_on(operator, archive).await;
            assert_eq!(state_kind(&answer), "available", "{answer}");
        }
        let text_behind = served_in(&daemon, route, name).await;
        assert!(!text_behind.contains(&text), "{name}: {text_behind}");
        assert!(text_behind.contains(rule), "{name}: {text_behind}");
    }
    daemon.shutdown().await;
}
