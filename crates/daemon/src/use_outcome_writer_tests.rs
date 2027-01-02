use super::*;
use crate::kernel_routes::KernelOpenCoordinator;
use crate::use_outcome_writer::{Serve, UseOutcomeWrite, WRITE_BUDGET};
use kernel::KernelError;
use kernel_route_fixtures::{MEMORY_DOMAIN, commit_verified_memory, ensure_domain, intent};

pub(super) fn bound(project: &Path) -> SessionBinding {
    binding(project.to_str().unwrap(), "ses")
}

/// The production writer wait, as the handler hands it off.
fn record_serve(kernel: &KernelOpenCoordinator, serve: &Serve<'_>) -> Option<UseOutcomeWrite> {
    crate::use_outcome_writer::record_serve(kernel, serve, WRITE_BUDGET)
}

/// Commits the project's scope and one verified memory decision per `(object_id, summary)`.
pub(super) fn seed_memories(
    kernel: &kernel::KernelStore,
    project: &Path,
    memories: &[(&str, &str)],
) {
    let binding = bound(project);
    let scope_id = binding.kernel_project.scope_id();
    kernel
        .commit(intent(&format!("scope-{}", memories.len())), |envelope| {
            ensure_domain(envelope, MEMORY_DOMAIN)?;
            if envelope.object_state(&scope_id)?.is_none() {
                envelope.insert_scope(binding.kernel_project.scope_spec(MEMORY_DOMAIN))?;
            }
            Ok(String::new())
        })
        .unwrap();
    for (object_id, summary) in memories {
        commit_verified_memory(
            kernel,
            object_id,
            object_id,
            &scope_id,
            "PROJECT_RULES",
            summary,
        );
    }
}

pub(super) fn served(handler: &Handler, project: &Path) -> Vec<kernel::UseOutcomeRecord> {
    let binding = bound(project);
    handler
        .kernel
        .kernel_store()
        .unwrap()
        .served_set(binding.kernel_project.digest(), &binding.harness, "ses")
        .unwrap()
        .unwrap_or_default()
}

fn counts(handler: &Handler) -> Vec<(&'static str, u64)> {
    UseOutcomeWrite::ALL
        .iter()
        .map(|outcome| (outcome.name(), handler.use_outcome_writes.get(*outcome)))
        .filter(|(_, count)| *count > 0)
        .collect()
}

fn kernel_commits(handler: &Handler) -> i64 {
    handler.kernel.kernel_store().unwrap().tip().unwrap()
}

/// The first HARD fold over a Canonical composition records one serve with the snapshot's ids, `served_commit_seq = known_as_of`, the digest, the revision, and the primary role; a fold whose composition changed records a second serve.
#[tokio::test(flavor = "current_thread")]
async fn a_hard_fold_records_its_frozen_composition_once_per_served_set() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(
        &kernel,
        &project,
        &[("mem-b", "Rule b."), ("mem-a", "Rule a.")],
    );

    let first = call_transform(&handler, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(first["action"], "HARD", "{first}");
    let composition = &first["project_memory"];
    assert_eq!(composition["kind"], "canonical", "{first}");
    let records = served(&handler, &project);
    assert_eq!(records.len(), 1);
    let serve = &records[0].serve;
    assert_eq!(records[0].decision_object_ids, ["mem-a", "mem-b"]);
    assert_eq!(
        serve.served_set_digest,
        kernel::served_set_digest(["mem-a", "mem-b"])
    );
    assert_eq!(
        serve.served_commit_seq,
        composition["known_as_of"].as_i64().unwrap()
    );
    assert_eq!(
        serve.composition_revision,
        composition["revision"].as_u64().unwrap()
    );
    assert_eq!(serve.session_role, kernel::SessionRole::Primary);
    assert_eq!(counts(&handler), [("written", 1)]);

    let quiet = call_transform(&handler, vec![ck("m1", 1, "hello"), ck("m2", 2, "again")]).await;
    assert_ne!(quiet["action"], "HARD", "{quiet}");
    assert_eq!(
        served(&handler, &project).len(),
        1,
        "a pass that froze nothing records nothing"
    );

    seed_memories(&kernel, &project, &[("mem-c", "Rule c.")]);
    let changed = call_transform(
        &handler,
        vec![
            ck("m1", 1, "hello"),
            ck("m2", 2, "again"),
            ck("m3", 3, "more"),
        ],
    )
    .await;
    assert_eq!(changed["action"], "HARD", "{changed}");
    let records = served(&handler, &project);
    assert_eq!(records.len(), 2);
    assert_eq!(records[1].decision_object_ids, ["mem-a", "mem-b", "mem-c"]);
    assert_eq!(counts(&handler), [("written", 2)]);
}

/// A write at an equal served-set digest replays and adds no commit; the same key under another harness or role is a conflict that leaves the first record unchanged.
#[tokio::test(flavor = "current_thread")]
async fn an_equal_digest_replays_and_another_harness_or_role_conflicts() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
    let snapshot = canonical_memory::CanonicalMemorySnapshot::new(
        kernel.tip().unwrap(),
        false,
        vec![canonical_memory::CanonicalMemory {
            object_id: "mem-a".to_string(),
            category: "PROJECT_RULES".to_string(),
            mark: String::new(),
            content: "Rule a.".to_string(),
        }],
    );
    let binding = bound(&project);
    let set = snapshot.served_set();
    let serve = |harness: &'static str, is_subagent: bool| Serve {
        project: &binding.kernel_project,
        harness,
        session_id: "ses",
        is_subagent,
        served: &set,
        recorded_at: 1,
    };
    assert_eq!(
        record_serve(&handler.kernel, &serve("daemon-test", false)),
        Some(UseOutcomeWrite::Written)
    );
    let tip = kernel_commits(&handler);
    assert_eq!(
        record_serve(&handler.kernel, &serve("daemon-test", false)),
        Some(UseOutcomeWrite::Replayed)
    );
    assert_eq!(kernel_commits(&handler), tip, "a replay commits nothing");
    assert_eq!(
        record_serve(&handler.kernel, &serve("other-harness", false)),
        Some(UseOutcomeWrite::Conflict)
    );
    assert_eq!(
        record_serve(&handler.kernel, &serve("daemon-test", true)),
        Some(UseOutcomeWrite::Conflict)
    );
    let records = served(&handler, &project);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].serve.session_role, kernel::SessionRole::Primary);
}

/// A route bound with memory disabled takes no read and records nothing; a pass whose read was withheld records nothing; an Available composition with no rows records a serve with no decision rows.
#[tokio::test(flavor = "current_thread")]
async fn only_an_available_composition_is_recorded() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(&kernel, &project, &[]);
    let empty = call_transform(&handler, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(empty["action"], "HARD", "{empty}");
    let records = served(&handler, &project);
    assert_eq!(records.len(), 1, "{empty}");
    assert!(records[0].decision_object_ids.is_empty());

    for engine in [
        default_test_config(),
        fold_authority_handler_tests::native_config(),
    ] {
        let (disabled, _store, _dir, disabled_project) =
            handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
        disabled.bind_route(
            test_route(7),
            SessionBinding {
                config: DaemonConfig {
                    memory_enabled: false,
                    ..engine
                },
                ..bound(&disabled_project)
            },
        );
        let kernel = disabled.kernel.kernel_store().unwrap();
        seed_memories(&kernel, &disabled_project, &[("mem-a", "Rule a.")]);
        // A live record with a null `last_transform_at` is stale for any pass, so a touch on the disabled route would count.
        let stale = canonical_memory::CanonicalMemorySnapshot::new(
            kernel.tip().unwrap(),
            false,
            vec![canonical_memory::CanonicalMemory {
                object_id: "mem-a".to_string(),
                category: "PROJECT_RULES".to_string(),
                mark: String::new(),
                content: "Rule a.".to_string(),
            }],
        );
        let binding = bound(&disabled_project);
        let stale = stale.served_set();
        assert_eq!(
            record_serve(
                &disabled.kernel,
                &Serve {
                    project: &binding.kernel_project,
                    harness: &binding.harness,
                    session_id: "ses",
                    is_subagent: false,
                    served: &stale,
                    recorded_at: 1,
                },
            ),
            Some(UseOutcomeWrite::Written)
        );
        let response = call_transform(&disabled, vec![ck("m1", 1, "hello")]).await;
        assert_eq!(response["action"], "HARD", "{response}");
        let records = served(&disabled, &disabled_project);
        assert_eq!(records.len(), 1, "the disabled pass recorded no serve");
        assert_eq!(
            records[0].serve.last_transform_at, None,
            "the disabled pass touched no record"
        );
        assert!(
            counts(&disabled).is_empty(),
            "a disabled route attempts no write"
        );
        assert!(
            crate::use_outcome_writer::LifecycleWrite::ALL
                .iter()
                .all(|write| disabled.use_outcome_lifecycle.get(*write) == 0),
            "a disabled route takes no Kernel read to touch records"
        );
    }

    for engine in [
        default_test_config(),
        fold_authority_handler_tests::native_config(),
    ] {
        let (withheld, _store, _dir, withheld_project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        withheld.bind_route(
            test_route(7),
            SessionBinding {
                config: engine,
                ..bound(&withheld_project)
            },
        );
        let response = call_transform(&withheld, vec![ck("m1", 1, "hello")]).await;
        assert_eq!(response["project_memory"]["kind"], "withheld", "{response}");
        assert_eq!(response["action"], "HARD", "{response}");
        assert!(
            counts(&withheld).is_empty(),
            "a withheld read attempts no write"
        );
    }
}

/// A Kernel that fails after the fold's Memory Store commit leaves the response bytes and the frozen composition equal to a run with no fault, the pass answers `ok`, the outcome is counted, and a later HARD fold at the same served set records the serve.
#[tokio::test(flavor = "current_thread")]
async fn a_failed_write_changes_nothing_the_harness_receives_and_a_later_fold_repairs_it() {
    for (fault, name) in [
        (KernelError::Deadline, "deadline"),
        (KernelError::Busy, "deadline"),
        (KernelError::Held, "kernel_unavailable"),
        (KernelError::FenceLost, "kernel_unavailable"),
    ] {
        let producer = Arc::new(ProducerState::default());
        let (clean, clean_store, _dir, clean_project) =
            handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
        seed_memories(
            &clean.kernel.kernel_store().unwrap(),
            &clean_project,
            &[("mem-a", "Rule a.")],
        );
        let (faulted, faulted_store, _dir, faulted_project) =
            handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
        seed_memories(
            &faulted.kernel.kernel_store().unwrap(),
            &faulted_project,
            &[("mem-a", "Rule a.")],
        );
        *faulted.use_outcome_fault.lock().unwrap() = Some(Some(fault));

        let expected = call_transform(&clean, vec![ck("m1", 1, "hello")]).await;
        let observed = call_transform(&faulted, vec![ck("m1", 1, "hello")]).await;
        assert_eq!(observed["status"], "ok", "{name}: {observed}");
        for field in [
            "messages",
            "project_memory",
            "action",
            "decision",
            "committed",
            "boundary",
            "materialize_reason",
            "history_summarizer",
        ] {
            assert_eq!(observed[field], expected[field], "{name}: {field}");
        }
        assert_eq!(
            faulted_store.load("ses").unwrap().meta.project_memory,
            clean_store.load("ses").unwrap().meta.project_memory,
            "{name}"
        );
        assert!(served(&faulted, &faulted_project).is_empty(), "{name}");
        assert_eq!(counts(&faulted), [(name, 1)], "{name}");

        // Context pressure folds HARD again over the unchanged composition.
        let repaired = call_transform_with_usage(&faulted, big_messages(), 48_000, 50_000).await;
        assert_eq!(
            repaired["project_memory"], observed["project_memory"],
            "{name}: the served set is unchanged"
        );
        let records = served(&faulted, &faulted_project);
        assert_eq!(records.len(), 1, "{name}");
        assert_eq!(records[0].decision_object_ids, ["mem-a"], "{name}");
    }
}

/// A fold attempt discarded by a compare-and-swap conflict leaves no Kernel row; the retried attempt records exactly one serve.
#[tokio::test(flavor = "current_thread")]
async fn a_discarded_attempt_leaves_no_serve_and_the_retry_records_one() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a.")],
    );
    // A session of its own keeps the process-wide attempt hook from firing on another test's pass.
    let session = "discarded-attempt";
    let session_binding = binding(project.to_str().unwrap(), session);
    handler.bind_route(test_route(9), session_binding.clone());
    let rival = Arc::clone(&store);
    let raced = Arc::new(Mutex::new(None));
    let fired = Arc::clone(&raced);
    let writes = Arc::clone(&handler.use_outcome_writes);
    // The hook runs just before the attempt's CAS, so a write handed off ahead of that commit would hold a slot here.
    crate::transform::install_transform_attempt_hook(session, move || {
        let loaded = rival.load(session).unwrap();
        rival
            .commit(session, loaded.row_version, &loaded.core, &loaded.meta)
            .unwrap();
        *fired.lock().unwrap() = Some((
            loaded.meta.project_memory,
            writes.writes_in_flight(),
            writes.get(UseOutcomeWrite::Written),
        ));
    });
    let mut raced_request = request(vec![ck("m1", 1, "hello")]);
    raced_request["session_id"] = json!(session);
    let response = call_transform_request_on_channel(&handler, 9, raced_request).await;
    assert_eq!(
        *raced.lock().unwrap(),
        Some((None, 0, 0)),
        "the rival committed before the attempt's commit, while no composition was stored and no write was handed off"
    );
    assert_eq!(response["action"], "HARD", "{response}");
    let after = store.load(session).unwrap();
    assert!(
        after.row_version > Some(1),
        "the rival's commit and the retried attempt's commit both landed"
    );
    assert!(after.meta.project_memory.is_some());
    let records = handler
        .kernel
        .kernel_store()
        .unwrap()
        .served_set(
            session_binding.kernel_project.digest(),
            &session_binding.harness,
            session,
        )
        .unwrap()
        .unwrap_or_default();
    assert_eq!(records.len(), 1);
    let composition = &response["project_memory"];
    assert_eq!(composition["kind"], "canonical", "{response}");
    assert_eq!(records[0].decision_object_ids, ["mem-a"]);
    assert_eq!(
        records[0].serve.served_commit_seq,
        composition["known_as_of"].as_i64().unwrap()
    );
    assert_eq!(
        records[0].serve.composition_revision,
        composition["revision"].as_u64().unwrap()
    );
    assert_eq!(
        after.meta.project_memory,
        serde_json::from_value(composition.clone()).ok(),
        "the retry's persisted composition is the one the record names"
    );
    assert_eq!(counts(&handler), [("written", 1)]);
}

/// A subagent pass that freezes a Canonical composition records the `subagent` role: on the additive engine a HARD freezes it, and on the `eidnara_folds` engine, where a subagent plans no HARD, its first pass does. A primary pass records `primary` on each engine.
#[tokio::test(flavor = "current_thread")]
async fn the_session_role_follows_the_pass_subagent_flag_on_each_engine() {
    for (folds, is_subagent, role) in [
        (false, true, kernel::SessionRole::Subagent),
        (false, false, kernel::SessionRole::Primary),
        (true, true, kernel::SessionRole::Subagent),
        (true, false, kernel::SessionRole::Primary),
    ] {
        let producer = Arc::new(ProducerState::default());
        let (handler, _store, _dir, project) =
            handler_with_store_and_kernel(producer, default_test_config()).await;
        let config = if folds {
            default_test_config()
        } else {
            fold_authority_handler_tests::native_config()
        };
        handler.bind_route(
            test_route(7),
            SessionBinding {
                config,
                ..bound(&project)
            },
        );
        seed_memories(
            &handler.kernel.kernel_store().unwrap(),
            &project,
            &[("mem-a", "Rule a.")],
        );
        let mut pass = request(vec![ck("m1", 1, "hello")]);
        pass["is_subagent"] = json!(is_subagent);
        let response = call_transform_request(&handler, pass).await;
        assert_eq!(response["status"], "ok", "{response}");
        assert_eq!(
            response["action"] == "HARD",
            !(folds && is_subagent),
            "{response}"
        );
        assert_eq!(
            response["project_memory"]["kind"], "canonical",
            "{response}"
        );
        assert!(
            serde_json::to_string(&response)
                .unwrap()
                .contains("<project-memory>"),
            "{response}"
        );
        let roles: Vec<_> = served(&handler, &project)
            .iter()
            .map(|record| record.serve.session_role)
            .collect();
        assert_eq!(roles, [role], "{response}");
    }
}

/// A fresh fold over an equal served set at a later `known_as_of` replays the first record: the serve key names the served set, not the snapshot sequence.
#[tokio::test(flavor = "current_thread")]
async fn an_equal_served_set_at_a_later_known_as_of_replays() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
    let first = call_transform(&handler, vec![ck("m1", 1, "hello")]).await;
    let deleted = handler
        .core
        .handle_session_delete_value(
            test_route(7),
            &json!({"method":"session.delete","session_id":"ses"}),
        )
        .await;
    assert!(
        matches!(deleted, PreparedOutcome::Response(_)),
        "{deleted:?}"
    );
    kernel
        .commit(intent("unrelated"), |envelope| {
            ensure_domain(envelope, "unrelated")?;
            Ok(String::new())
        })
        .unwrap();
    let later = call_transform(&handler, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(later["action"], "HARD", "{later}");
    let first_seq = first["project_memory"]["known_as_of"].as_i64().unwrap();
    assert!(later["project_memory"]["known_as_of"].as_i64().unwrap() > first_seq);
    // Both folds serve the one seeded memory: the commit between them adds a domain alone.
    assert_eq!(
        later["project_memory"]["revision"], first["project_memory"]["revision"],
        "{later}"
    );
    let records = served(&handler, &project);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].serve.served_commit_seq, first_seq);
    assert_eq!(counts(&handler), [("written", 1), ("replayed", 1)]);
}

/// A disposition committed between a HARD fold and the next pass hides the disputed decision from the next composition, so the fold it requests records the smaller served set.
#[tokio::test(flavor = "current_thread")]
async fn a_dispute_between_folds_records_the_next_served_set_without_it() {
    use kernel::{EventKind, SourceClass, TaintClass};
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(
        &kernel,
        &project,
        &[("mem-a", "Rule a."), ("mem-b", "Rule b.")],
    );
    let first = call_transform(&handler, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(first["action"], "HARD", "{first}");
    kernel
        .commit(intent("dispute"), |envelope| {
            envelope.record_admission(kernel_route_fixtures::admission(
                "mem-a",
                EventKind::MarkDisputed,
                None,
                (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
            ))?;
            Ok(String::new())
        })
        .unwrap();
    let next = call_transform(&handler, vec![ck("m1", 1, "hello"), ck("m2", 2, "again")]).await;
    assert_eq!(next["action"], "HARD", "{next}");
    let records = served(&handler, &project);
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].decision_object_ids, ["mem-a", "mem-b"]);
    assert_eq!(records[1].decision_object_ids, ["mem-b"]);
    let disputed = kernel.served_sessions_for("mem-a").unwrap();
    assert_eq!(disputed.len(), 1);
    assert!(disputed[0].disputed_after_serve);
}

/// A pass whose read was withheld records nothing, and the first pass that reads the same rows Available folds and records them.
#[tokio::test(flavor = "current_thread")]
async fn a_withheld_read_then_an_available_read_of_the_same_rows_records_once() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, dir, project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let withheld = call_transform(&handler, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(withheld["project_memory"]["kind"], "withheld", "{withheld}");
    assert_eq!(withheld["action"], "HARD", "{withheld}");
    handler.kernel.set_expected(true);
    handler
        .kernel
        .open(
            dir.path().join("kernel"),
            StoreOpenPolicy::default(),
            handler.cancel.clone(),
        )
        .await;
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a.")],
    );
    let available =
        call_transform(&handler, vec![ck("m1", 1, "hello"), ck("m2", 2, "again")]).await;
    assert_eq!(
        available["project_memory"]["kind"], "canonical",
        "{available}"
    );
    assert_eq!(available["action"], "HARD", "{available}");
    let records = served(&handler, &project);
    assert_eq!(records.len(), 1);
    assert_eq!(counts(&handler), [("written", 1)]);
}

/// A wrapup reads consent from the live config, not the route's frozen one; it composes its prompt from its own read and records no serve, because only a transform pass that froze a composition writes one.
#[tokio::test(flavor = "current_thread")]
async fn a_wrapup_under_a_config_that_differs_from_the_binding_records_no_serve() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
    handler.bind_route(
        test_route(7),
        SessionBinding {
            config: DaemonConfig {
                memory_enabled: false,
                ..default_test_config()
            },
            ..bound(&project)
        },
    );
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a.")],
    );
    cache_wrapup_messages(&handler, wrapup_messages(80, 800));
    let body = tool_body(
        handler
            .dispatch_value(
                test_route(7),
                json!({ "method": "session.wrapup", "session_id": "ses" }),
            )
            .await,
    );
    assert_eq!(body["ok"], json!(true), "{body}");
    assert!(
        producer.starts.load(Ordering::SeqCst) >= 1,
        "the wrapup fired"
    );
    assert!(served(&handler, &project).is_empty());
    assert!(counts(&handler).is_empty());
}

/// Commits one verified memory decision per id, with short source and observation identities, so an object id longer
/// than the Kernel's identity-value bound still enters the memory domain. Each id is one an earlier build admitted,
/// before the commit bounded a decision's object id at 512 bytes.
fn seed_long_id_memories(kernel: &kernel::KernelStore, project: &Path, ids: &[String]) {
    kernel::earlier_build_ids::admit(|| seed_memories_with_ids(kernel, project, ids));
}

fn seed_memories_with_ids(kernel: &kernel::KernelStore, project: &Path, ids: &[String]) {
    use kernel::{
        AdmissionEvent, AdmissionRequest, EventKind, ObservationPayload, ObservationSpec,
        SourceClass, TaintClass,
    };
    let binding = bound(project);
    let scope_id = binding.kernel_project.scope_id();
    kernel
        .commit(intent("scope-long-ids"), |envelope| {
            ensure_domain(envelope, MEMORY_DOMAIN)?;
            if envelope.object_state(&scope_id)?.is_none() {
                envelope.insert_scope(binding.kernel_project.scope_spec(MEMORY_DOMAIN))?;
            }
            Ok(String::new())
        })
        .unwrap();
    for (index, object_id) in ids.iter().enumerate() {
        kernel
            .commit(intent(&format!("long-id-{index}")), |envelope| {
                let mut spec = kernel_route_fixtures::memory_decision_spec(
                    object_id,
                    &scope_id,
                    "PROJECT_RULES",
                    "Rule.",
                );
                spec.decision_id = format!("long-decision-{index}");
                spec.source_id = format!("long-source-{index}");
                envelope.insert_decision(spec)?;
                let observation = format!("long-observed-{index}");
                envelope.insert_observation(ObservationSpec {
                    observation_id: observation.clone(),
                    object_id: observation.clone(),
                    domain_id: MEMORY_DOMAIN.to_string(),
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
                    source_id: format!("long-source-{index}"),
                    source_revision: 1,
                    sensitivity: kernel::Sensitivity::Normal,
                })?;
                envelope.record_admission(AdmissionRequest {
                    candidate_id: None,
                    subject_object_id: Some(object_id.clone()),
                    source_class: Some(SourceClass::TrustedLocalCode),
                    taint_class: Some(TaintClass::CurrentCode),
                    event: AdmissionEvent {
                        kind: EventKind::CodeObserved,
                        trigger_object_id: Some(observation),
                        approval_object_id: None,
                        evidence_id: None,
                        reason: "CodeObserved".to_string(),
                    },
                })?;
                Ok(String::new())
            })
            .unwrap();
    }
}

/// A composition whose rendered block outgrows the Memory Store's durable-text bound fails its commit, so the pass hands
/// off no serve: the bound that `RETAINED_SERVED_SET_BYTES_BOUND` declares per write holds because only a committed
/// block, which renders every served id in full, reaches the hand-off.
#[tokio::test(flavor = "current_thread")]
async fn a_block_past_the_durable_text_bound_commits_nothing_and_hands_off_no_serve() {
    let producer = Arc::new(ProducerState::default());
    let config = DaemonConfig {
        memory_budget_tokens: 50_000_000.0,
        ..default_test_config()
    };
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(producer, config.clone()).await;
    handler.bind_route(
        test_route(7),
        SessionBinding {
            config,
            ..bound(&project)
        },
    );
    // One id at the Kernel's identity bound renders a block past the Memory Store's durable-text bound.
    let id = format!(
        "0{}",
        "m".repeat(context_core::redaction::MAX_REDACTABLE_BYTES - 1)
    );
    assert!(id.len() >= memory_store::MAX_DURABLE_TEXT_BYTES);
    seed_long_id_memories(&handler.kernel.kernel_store().unwrap(), &project, &[id]);
    let outcome = call_transform_outcome(&handler, request(vec![ck("m1", 1, "hello")])).await;
    match outcome {
        PreparedOutcome::Error { code, message } => {
            assert_eq!(code, "transform_failed", "{message}");
            assert!(message.contains("InputLimit"), "{message}");
        }
        other => panic!("the oversized block committed: {other:?}"),
    }
    assert!(counts(&handler).is_empty(), "{:?}", counts(&handler));
    assert!(served(&handler, &project).is_empty());
    assert!(handler.block_lines.lock().unwrap().is_empty());
}

/// A numbered block writes no id, so the Memory Store commit no longer bounds the served ids; the numbered trim does: a
/// memory whose id alone passes the durable-text bound leaves the block and the served set, the pass commits, and the
/// memory of a short id beside it is served, rendered by its number, and recorded alone, so a serve job never retains
/// more id bytes than `RETAINED_SERVED_SET_BYTES_BOUND` declares.
#[tokio::test(flavor = "current_thread")]
async fn a_numbered_block_serves_no_id_past_the_durable_text_bound() {
    let producer = Arc::new(ProducerState::default());
    let config = DaemonConfig {
        memory_budget_tokens: 50_000_000.0,
        memory_numbered_block: true,
        ..default_test_config()
    };
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(producer, config.clone()).await;
    let binding = SessionBinding {
        config,
        ..binding_with_harness(project.to_str().unwrap(), "opencode", "ses")
    };
    handler.bind_route(test_route(7), binding.clone());
    let kernel = handler.kernel.kernel_store().unwrap();
    // The short memory is committed first, so the long one is newer and the
    // trim meets it first: a trim that stopped at the first id refusal would
    // serve nothing.
    seed_memories(
        &kernel,
        &project,
        &[("mem-short", "Keep the public contract.")],
    );
    let id = format!(
        "0{}",
        "m".repeat(context_core::redaction::MAX_REDACTABLE_BYTES - 1)
    );
    assert!(id.len() >= memory_store::MAX_DURABLE_TEXT_BYTES);
    seed_long_id_memories(&kernel, &project, &[id]);
    let response = call_transform(&handler, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(response["action"], "HARD", "{response}");
    let m0 = synthetic_text(&response, 0);
    let block = crate::decay_render::m0_block(&m0, "project-memory").expect("the block");
    assert!(
        block.contains("\n1: Keep the public contract.\n"),
        "{block}"
    );
    assert!(
        !block.contains("Rule.") && !block.contains("mmmm"),
        "{block}"
    );
    let records = kernel
        .served_set(binding.kernel_project.digest(), "opencode", "ses")
        .unwrap()
        .unwrap_or_default();
    assert_eq!(records.len(), 1, "{:?}", counts(&handler));
    assert_eq!(records[0].decision_object_ids, ["mem-short"]);
    assert_eq!(counts(&handler), [("written", 1)]);
}

/// The outcome vocabulary is closed: the counters and the log line carry these names and nothing else.
#[test]
fn the_write_outcomes_are_a_closed_vocabulary() {
    assert_eq!(
        UseOutcomeWrite::ALL.map(UseOutcomeWrite::name),
        [
            "written",
            "replayed",
            "conflict",
            "deadline",
            "kernel_unavailable",
            "refused"
        ]
    );
}

/// A Kernel that is starting at the write, a Kernel writer held past the write budget, a same-key serve under another role on a later fold, and a read at sequence 0 each leave the response alone and count their outcome; the held writer bounds the measured wait.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_real_failure_paths_count_their_outcomes_and_bound_the_wait() {
    let producer = Arc::new(ProducerState::default());
    let (starting, _store, _dir, project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    starting.kernel.set_expected(true);
    let snapshot = canonical_memory::CanonicalMemorySnapshot::new(3, false, Vec::new());
    let binding = bound(&project);
    let set = snapshot.served_set();
    let serve = Serve {
        project: &binding.kernel_project,
        harness: "daemon-test",
        session_id: "ses",
        is_subagent: false,
        served: &set,
        recorded_at: 1,
    };
    assert_eq!(
        record_serve(&starting.kernel, &serve),
        None,
        "a Kernel that is not Ready attempts no write"
    );

    let (held, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
    let kernel = held.kernel.kernel_store().unwrap();
    seed_memories(&kernel, &project, &[]);
    let snapshot =
        canonical_memory::CanonicalMemorySnapshot::new(kernel.tip().unwrap(), false, Vec::new());
    let binding = bound(&project);
    let set = snapshot.served_set();
    let serve = Serve {
        project: &binding.kernel_project,
        harness: "daemon-test",
        session_id: "ses",
        is_subagent: false,
        served: &set,
        recorded_at: 1,
    };
    let (holding, release) = std::sync::mpsc::channel::<()>();
    let (entered, writer_held) = std::sync::mpsc::channel::<()>();
    let holder = {
        let kernel = Arc::clone(&kernel);
        std::thread::spawn(move || {
            kernel
                .commit(intent("hold-writer"), |_| {
                    entered.send(()).unwrap();
                    release.recv().unwrap();
                    Ok(String::new())
                })
                .unwrap();
        })
    };
    writer_held.recv().unwrap();
    let started = std::time::Instant::now();
    let outcome = record_serve(&held.kernel, &serve);
    let waited = started.elapsed();
    holding.send(()).unwrap();
    holder.join().unwrap();
    assert_eq!(outcome, Some(UseOutcomeWrite::Deadline));
    eprintln!("use-outcome writer wait under a held writer: {waited:?}");
    assert!(
        waited >= std::time::Duration::from_millis(250)
            && waited < std::time::Duration::from_secs(5),
        "the wait is bounded by the write budget: {waited:?}"
    );
    assert!(served(&held, &project).is_empty());
    assert_eq!(
        record_serve(&held.kernel, &serve),
        Some(UseOutcomeWrite::Written)
    );
    let as_subagent = Serve {
        is_subagent: true,
        ..serve
    };
    for _ in 0..2 {
        assert_eq!(
            record_serve(&held.kernel, &as_subagent),
            Some(UseOutcomeWrite::Conflict),
            "a conflict is not repaired by a later fold"
        );
    }
    let records = served(&held, &project);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].serve.session_role, kernel::SessionRole::Primary);

    let (fresh, _store, _dir, fresh_project) =
        handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
    assert_eq!(fresh.kernel.kernel_store().unwrap().tip().unwrap(), 0);
    let response = call_transform(&fresh, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(response["action"], "HARD", "{response}");
    assert_eq!(response["project_memory"]["known_as_of"], 0, "{response}");
    assert!(
        counts(&fresh).is_empty(),
        "a read at sequence 0 names no commit, so no write is attempted"
    );
    assert!(served(&fresh, &fresh_project).is_empty());
    let line = "daemon: project memory block of session \"ses\": entries served: 0; left out for room: 0; \
                left out as the session's own statements: 0";
    assert_eq!(*fresh.block_lines.lock().unwrap(), [line]);
}

/// A recorded served set replays from a reader while another writer holds the Kernel writer.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_recorded_served_set_replays_while_another_writer_holds_the_writer() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(
        &kernel,
        &project,
        &[("mem-a", "Rule a."), ("mem-b", "Rule b.")],
    );
    let snapshot = canonical_memory::CanonicalMemorySnapshot::new(
        kernel.tip().unwrap(),
        false,
        ["mem-a", "mem-b"]
            .map(|object_id| canonical_memory::CanonicalMemory {
                object_id: object_id.to_string(),
                category: "PROJECT_RULES".to_string(),
                mark: String::new(),
                content: format!("Rule {object_id}."),
            })
            .to_vec(),
    );
    let binding = bound(&project);
    let set = snapshot.served_set();
    let serve = Serve {
        project: &binding.kernel_project,
        harness: "daemon-test",
        session_id: "ses",
        is_subagent: false,
        served: &set,
        recorded_at: 1,
    };
    assert_eq!(
        record_serve(&handler.kernel, &serve),
        Some(UseOutcomeWrite::Written)
    );
    let (holding, release) = std::sync::mpsc::channel::<()>();
    let (entered, writer_held) = std::sync::mpsc::channel::<()>();
    let holder = {
        let kernel = Arc::clone(&kernel);
        std::thread::spawn(move || {
            kernel
                .commit(intent("hold-writer"), |_| {
                    entered.send(()).unwrap();
                    release.recv().unwrap();
                    Ok(String::new())
                })
                .unwrap();
        })
    };
    writer_held.recv().unwrap();
    let started = std::time::Instant::now();
    let replayed = record_serve(&handler.kernel, &serve);
    let waited = started.elapsed();
    let conflict = record_serve(
        &handler.kernel,
        &Serve {
            is_subagent: true,
            ..serve
        },
    );
    let other_session = Serve {
        session_id: "other",
        ..serve
    };
    let deadline = record_serve(&handler.kernel, &other_session);
    holding.send(()).unwrap();
    holder.join().unwrap();
    assert_eq!(replayed, Some(UseOutcomeWrite::Replayed));
    // The writer stays held past the budget, so `Replayed` can only come from the pooled reader; the measured wait is diagnostic.
    eprintln!("use-outcome replay under a held writer: {waited:?}");
    assert_eq!(conflict, Some(UseOutcomeWrite::Conflict));
    assert_eq!(deadline, Some(UseOutcomeWrite::Deadline));
    let served_in = |session_id: &str| {
        kernel
            .served_set(binding.kernel_project.digest(), "daemon-test", session_id)
            .unwrap()
            .unwrap_or_default()
    };
    let records = served_in("ses");
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].decision_object_ids, ["mem-a", "mem-b"]);
    assert_eq!(records[0].serve.session_role, kernel::SessionRole::Primary);
    assert!(served_in("other").is_empty());
    assert_eq!(
        record_serve(&handler.kernel, &other_session),
        Some(UseOutcomeWrite::Written)
    );

    let (entered, writer_held) = std::sync::mpsc::channel::<()>();
    let brief = {
        let kernel = Arc::clone(&kernel);
        std::thread::spawn(move || {
            kernel
                .commit(intent("hold-writer-briefly"), |_| {
                    entered.send(()).unwrap();
                    std::thread::sleep(std::time::Duration::from_millis(20));
                    Ok(String::new())
                })
                .unwrap();
        })
    };
    writer_held.recv().unwrap();
    let started = std::time::Instant::now();
    // The claim is that a new served set waits for the writer's release rather than answering from the reader; a
    // generous budget tolerates a stalled host. The measured wait is diagnostic.
    let written = crate::use_outcome_writer::record_serve(
        &handler.kernel,
        &Serve {
            session_id: "third",
            ..serve
        },
        std::time::Duration::from_secs(30),
    );
    let waited = started.elapsed();
    brief.join().unwrap();
    eprintln!("use-outcome write after a brief hold: {waited:?}");
    assert_eq!(
        written,
        Some(UseOutcomeWrite::Written),
        "a new served set waits for the writer's release"
    );
    let third = served_in("third");
    assert_eq!(third.len(), 1);
    assert_eq!(third[0].decision_object_ids, ["mem-a", "mem-b"]);
}

/// The outcome vocabulary indexes its counters in order, and the Kernel errors the writer meets map to their closed names.
#[test]
fn every_kernel_error_maps_to_a_closed_outcome() {
    for (index, outcome) in UseOutcomeWrite::ALL.iter().enumerate() {
        assert_eq!(*outcome as usize, index);
    }
    for (error, outcome) in [
        (KernelError::Conflict, UseOutcomeWrite::Conflict),
        (KernelError::Busy, UseOutcomeWrite::Deadline),
        (KernelError::Deadline, UseOutcomeWrite::Deadline),
        (KernelError::FenceLost, UseOutcomeWrite::KernelUnavailable),
        (KernelError::Held, UseOutcomeWrite::KernelUnavailable),
        (KernelError::InvalidInput, UseOutcomeWrite::Refused),
        (KernelError::NotFound, UseOutcomeWrite::Refused),
    ] {
        assert_eq!(UseOutcomeWrite::from_error(error), outcome, "{error:?}");
    }
}

/// An emergency pass that reruns after its HARD first run records one serve: that of the block that the answer has.
#[tokio::test(flavor = "current_thread")]
async fn an_emergency_pass_that_reruns_records_one_serve() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a.")],
    );
    let emergency = call_transform_with_usage(&handler, big_messages(), 48_000, 50_000).await;
    assert_eq!(
        emergency["history_summarizer"]["fired"], true,
        "{emergency}"
    );
    let runs = tool_body(
        handler
            .handle_session_status_value(
                test_route(7),
                &json!({ "method": "session.status", "session_id": "ses" }),
            )
            .await,
    )["pass_trace"]["scheduler_history"]
        .as_array()
        .unwrap()
        .len();
    assert!(runs >= 2, "the pass reran");
    assert_eq!(served(&handler, &project).len(), 1);
    assert_eq!(counts(&handler), [("written", 1)]);
}

/// Stores `rule` as the statement `mem-own` that capture took from message `m1` of the session `ses`.
fn state_own_rule(kernel: &kernel::KernelStore, project: &Path, rule: &str) {
    let scope = bound(project).kernel_project.scope_id();
    let stated = kernel.commit(intent("own-rule"), |envelope| {
        let mut own = super::pi_native_serving_tests::statement(&scope, "mem-own", 1);
        own.payload.summary = format!("User stated: {rule}");
        own.payload.rationale = json!({ "session": "ses", "message": "m1" }).to_string();
        envelope.insert_decision(own)?;
        let of = ("assistant", "memory_capture", 1);
        super::pi_native_serving_tests::verify_on(envelope, "mem-own", of)?;
        Ok(String::new())
    });
    stated.unwrap();
}

/// The first run of an emergency pass is a HARD while a rule of the session's own stands in the tail. The summary that it
/// waits for takes the message away, so the block of the rerun has the rule. That one is served, and it alone is on record.
#[tokio::test(flavor = "current_thread")]
async fn an_emergency_pass_records_the_set_that_its_answer_has_and_no_other() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
    let kernel = handler.kernel.kernel_store().unwrap();
    canonical_memory::untime_looks_for_test(&kernel_routes::ProjectBinding::new(&project));
    seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
    const RULE: &str = "Tag each release from the main branch alone.";
    let mut messages = big_messages();
    messages[0] = ck("m1", 1, &format!("{RULE} {}", "word ".repeat(800)));
    state_own_rule(&kernel, &project, RULE);
    // No clock ends a step that this test needs. The serve's write has a minute, and the wait for the summary is on the
    // runtime's clock, which stands while a task of the pass can go on.
    let minute = std::time::Duration::from_secs(60);
    handler.use_outcome_writes.set_write_budget(minute);
    tokio::time::pause();
    let emergency = call_transform_with_usage(&handler, messages, 48_000, 50_000).await;
    assert_eq!(
        emergency["history_summarizer"]["fired"], true,
        "{emergency}"
    );
    let text = emergency.to_string();
    assert!(text.contains(&format!("User stated: {RULE}")), "{text}");
    let records = served(&handler, &project);
    let sets: Vec<_> = (records.iter())
        .map(|record| record.decision_object_ids.join(" "))
        .collect();
    assert_eq!(sets, ["mem-a mem-own"]);
    // The first run's block was stored as well, so the log has both.
    let line = |counts: &str| {
        format!("daemon: project memory block of session \"ses\": entries served: {counts}")
    };
    let lines = [
        line("1; left out for room: 0; left out as the session's own statements: 1 (mem-own)"),
        line("2; left out for room: 0; left out as the session's own statements: 0"),
    ];
    assert_eq!(*handler.block_lines.lock().unwrap(), lines);
    assert_eq!(counts(&handler), [("written", 1)]);
}

/// The first run of an emergency pass composes a block with a rule of the session's own. While the pass waits for its summary
/// the store loses what the rule says, so the rerun cannot tell that it stands and composes m0 without a memory. The answer has
/// no block, and none is on record.
#[tokio::test(flavor = "current_thread")]
async fn an_emergency_pass_whose_rerun_has_no_block_records_none() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
    let kernel = handler.kernel.kernel_store().unwrap();
    canonical_memory::untime_looks_for_test(&kernel_routes::ProjectBinding::new(&project));
    seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
    state_own_rule(
        &kernel,
        &project,
        "Tag each release from the main branch alone.",
    );
    let first = stored_comp(1, 1, 2, "m2", "The release was tagged.");
    store.append_history_segments("ses", &[first]).unwrap();
    let served_first = Arc::new(Mutex::new(None));
    let (seen, reads) = (Arc::clone(&served_first), Arc::clone(&store));
    let path = dir.path().join("kernel").join("kernel.sqlite");
    *producer.on_start.lock().unwrap() = Some(Box::new(move || {
        *seen.lock().unwrap() =
            Some(serde_json::to_string(&reads.load("ses").unwrap().core).unwrap());
        let lose = "UPDATE decisions SET decision_payload=x'7b' WHERE object_id='mem-own'";
        let lost = rusqlite::Connection::open(path).unwrap().execute(lose, []);
        assert_eq!(lost, Ok(1));
    }));
    let emergency = call_transform_with_usage(&handler, big_messages(), 48_000, 50_000).await;
    assert_eq!(
        emergency["history_summarizer"]["fired"], true,
        "{emergency}"
    );
    let first = served_first.lock().unwrap().take().unwrap();
    assert!(first.contains("Tag each release") && first.contains("Rule a."));
    let text = emergency.to_string();
    assert!(!text.contains("<project-memory>"), "{text}");
    assert_eq!(emergency["project_memory"]["kind"], "withheld", "{text}");
    assert_eq!(served(&handler, &project), []);
    assert_eq!(counts(&handler), []);
}

/// A pass hands its serve to the Kernel once, however often it runs, and counts what came of that: one writer wait per pass at most.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_that_reruns_hands_its_serve_to_the_kernel_once() {
    for (fault, expected, records) in [
        (None, vec![("kernel_unavailable", 1)], 0),
        (Some(KernelError::Deadline), vec![("deadline", 1)], 0),
        (Some(KernelError::Conflict), vec![("conflict", 1)], 0),
        (
            Some(KernelError::FenceLost),
            vec![("kernel_unavailable", 1)],
            0,
        ),
    ] {
        let producer = Arc::new(ProducerState::default());
        let (handler, _store, _dir, project) =
            handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
        seed_memories(
            &handler.kernel.kernel_store().unwrap(),
            &project,
            &[("mem-a", "Rule a.")],
        );
        *handler.use_outcome_fault.lock().unwrap() = Some(fault);
        let emergency = call_transform_with_usage(&handler, big_messages(), 48_000, 50_000).await;
        assert_eq!(emergency["status"], "ok", "{fault:?}: {emergency}");
        assert_eq!(counts(&handler), expected, "{fault:?}");
        assert_eq!(served(&handler, &project).len(), records, "{fault:?}");
    }
}

/// Holds the Kernel writer on its own thread until the returned sender is sent to or dropped.
fn hold_kernel_writer(
    kernel: &Arc<kernel::KernelStore>,
) -> (std::sync::mpsc::Sender<()>, std::thread::JoinHandle<()>) {
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (entered, writer_held) = std::sync::mpsc::channel::<()>();
    let holder = {
        let kernel = Arc::clone(kernel);
        std::thread::spawn(move || {
            kernel
                .commit(intent("hold-writer-across-a-pass"), |_| {
                    entered.send(()).unwrap();
                    let _ = released.recv();
                    Ok(String::new())
                })
                .unwrap();
        })
    };
    writer_held.recv().unwrap();
    (release, holder)
}

/// The response can return while a serve write the pass handed off remains pending.
pub(super) async fn transform_leaving_serves_pending(
    handler: &Handler,
    messages: Vec<IngressMessage>,
) -> Value {
    transform_request_leaving_serves_pending(handler, request(messages)).await
}

/// [`transform_leaving_serves_pending`] for a request carrying usage, so a pass under context pressure refolds.
pub(super) async fn transform_with_usage_leaving_serves_pending(
    handler: &Handler,
    messages: Vec<IngressMessage>,
    current_total_input_tokens: u64,
    context_limit_tokens: u64,
) -> Value {
    transform_request_leaving_serves_pending(
        handler,
        request_with_usage(messages, current_total_input_tokens, context_limit_tokens),
    )
    .await
}

async fn transform_request_leaving_serves_pending(handler: &Handler, request: Value) -> Value {
    let request = handler.test_client_prepare_request(request);
    let outcome = handler
        .handle_transform_with_runner(
            test_route(7),
            request.clone(),
            &transform_unit::DetachedRunner::default(),
        )
        .await;
    match handler.test_client_apply(&request, outcome) {
        PreparedOutcome::Response(bytes) => serde_json::from_slice(&bytes).unwrap(),
        other => panic!("unexpected handler outcome: {other:?}"),
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hard_fold_answers_while_another_writer_holds_the_kernel_writer() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
    // A writer wait far past the pass means an inline write would hold the response until the release below, which
    // this test never sends before the response arrives; a detached job keeps waiting while the pass answers.
    handler
        .use_outcome_writes
        .set_write_budget(std::time::Duration::from_secs(30));
    let (release, holder) = hold_kernel_writer(&kernel);

    let response = transform_leaving_serves_pending(&handler, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(response["action"], "HARD", "{response}");
    assert_eq!(
        response["project_memory"]["kind"], "canonical",
        "{response}"
    );
    assert!(
        counts(&handler).is_empty(),
        "the response arrives while the serve write is pending: {:?}",
        counts(&handler)
    );
    assert!(served(&handler, &project).is_empty());

    release.send(()).unwrap();
    holder.join().unwrap();
    handler.use_outcome_writes.settled().await;
    assert_eq!(counts(&handler), [("written", 1)]);
    let records = served(&handler, &project);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].decision_object_ids, ["mem-a"]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_fold_past_the_writes_in_flight_counts_a_deadline_and_a_later_fold_repairs_it() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a.")],
    );
    let occupied = handler.use_outcome_writes.occupy_every_slot();
    let first = transform_leaving_serves_pending(&handler, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(first["action"], "HARD", "{first}");
    assert_eq!(counts(&handler), [("deadline", 1)]);
    assert!(served(&handler, &project).is_empty());
    drop(occupied);

    let repaired = call_transform_with_usage(&handler, big_messages(), 48_000, 50_000).await;
    assert_eq!(
        repaired["project_memory"], first["project_memory"],
        "{repaired}"
    );
    let records = served(&handler, &project);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].decision_object_ids, ["mem-a"]);
    assert_eq!(counts(&handler), [("written", 1), ("deadline", 1)]);
}

/// A committed HARD fold whose boundary read then fails answers an error, and the composition its commit froze is still recorded once.
#[tokio::test(flavor = "current_thread")]
async fn a_fold_whose_boundary_read_fails_after_its_commit_records_its_serve() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a.")],
    );
    let descriptor = dev_descriptor_at(dir.path().join("data").to_str().unwrap());
    let StorageBackend::Sqlite { path } = descriptor.backend else {
        panic!("the test store is SQLite");
    };
    // A session of its own keeps the process-wide attempt hook from firing on another test's pass.
    let session = "boundary-read-fails";
    handler.bind_route(test_route(9), binding(project.to_str().unwrap(), session));
    crate::transform::install_transform_attempt_hook(
        &format!("rendered_boundary:{session}"),
        move || {
            rusqlite::Connection::open(&path)
                .unwrap()
                .execute(
                    "ALTER TABLE history_segments RENAME TO history_segments_moved",
                    [],
                )
                .unwrap();
        },
    );
    let mut boundary_request = request(vec![ck("m1", 1, "hello")]);
    boundary_request["session_id"] = json!(session);
    let outcome = handler
        .handle_transform_applied_for_test(test_route(9), boundary_request)
        .await;
    assert!(
        matches!(outcome, PreparedOutcome::Error { .. }),
        "{outcome:?}"
    );
    let binding = bound(&project);
    let records = handler
        .kernel
        .kernel_store()
        .unwrap()
        .served_set(binding.kernel_project.digest(), &binding.harness, session)
        .unwrap()
        .unwrap_or_default();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].decision_object_ids, ["mem-a"]);
    assert_eq!(counts(&handler), [("written", 1)]);
    assert_eq!(
        records[0].serve.last_transform_at,
        Some(records[0].serve.recorded_at),
        "the serve job's touch carries the committing pass's time"
    );
}

/// At a budget whose second selection keeps the delivered row, the first row the budget leaves out adds the `ALSO_IN_MEMORY` element to the block and no object to the served set: the block's revision changes, this pass folds HARD, and its serve, for the same project, session, harness, and role, replays the record the first fold wrote.
#[tokio::test(flavor = "current_thread")]
async fn a_block_that_gains_the_also_in_memory_element_replays_its_serve() {
    let producer = Arc::new(ProducerState::default());
    let config = DaemonConfig {
        memory_budget_tokens: 500.0,
        ..default_test_config()
    };
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(producer, config.clone()).await;
    handler.bind_route(
        test_route(7),
        SessionBinding {
            config,
            ..bound(&project)
        },
    );
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
    // The served messages as JSON text, where a line break reads `\n`.
    let block = |response: &Value| serde_json::to_string(&response["messages"]).unwrap();
    const ELEMENT: &str = r"\nfurther statements of the user\n</ALSO_IN_MEMORY>\n";

    let first = call_transform(&handler, vec![ck("m1", 1, "hello")]).await;
    assert_eq!(first["action"], "HARD", "{first}");
    assert!(block(&first).contains("mem-a: Rule a."), "{first}");
    assert!(!block(&first).contains("ALSO_IN_MEMORY"), "{first}");
    assert_eq!(counts(&handler), [("written", 1)]);

    // A rule of more tokens than the budget: the delivered row stays, and the element says a statement was left out.
    commit_verified_memory(
        &kernel,
        "mem-long",
        "mem-long",
        &bound(&project).kernel_project.scope_id(),
        "PROJECT_RULES",
        &"x ".repeat(2_000),
    );
    let second = call_transform(&handler, vec![ck("m1", 1, "hello"), ck("m2", 2, "again")]).await;
    assert_eq!(second["action"], "HARD", "{second}");
    assert_ne!(
        second["project_memory"]["revision"], first["project_memory"]["revision"],
        "{second}"
    );
    let served_block = block(&second);
    assert!(served_block.contains("mem-a: Rule a."), "{second}");
    assert!(served_block.contains(ELEMENT), "{second}");
    assert!(!served_block.contains("mem-long"), "{second}");

    let records = served(&handler, &project);
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].decision_object_ids, ["mem-a"]);
    assert_eq!(
        records[0].serve.composition_revision,
        first["project_memory"]["revision"].as_u64().unwrap(),
        "the record keeps the revision of the fold that wrote it"
    );
    assert_eq!(counts(&handler), [("written", 1), ("replayed", 1)]);
}

/// An answer whose m0 is composed for a second root records what that block serves for the root's project, also where the pass
/// commits nothing, and once for a set. The stored m0 and the record of the first root stay as they are.
#[tokio::test(flavor = "current_thread")]
async fn an_m0_composed_for_the_answer_of_a_second_root_records_its_served_set() {
    const SESSION: &str = "composed-for-a-second-root";
    let producer = Arc::new(ProducerState::default());
    let (mut handler, store, dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    let other = dir.path().join("other");
    std::fs::create_dir(&other).unwrap();
    let kernel = handler.kernel.kernel_store().unwrap();
    seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
    seed_memories(
        &kernel,
        &other,
        &[("mem-b", "Rule b."), ("mem-c", "Rule c.")],
    );
    let segments = [("a", 1), ("t2", 2)];
    let segments = segments.map(|(mid, at)| transform::tests::comp(at - 1, at, at, mid, "S"));
    store.replace_history_segments(SESSION, &segments).unwrap();
    let full = vec![ck("a", 1, "raw"), ck("t2", 2, "two"), ck("t3", 3, "tail")];
    let asked = |route: u16, mut asked: TransformRequest| {
        asked.session_id = SESSION.to_owned();
        let asked = if route == 8 {
            transform::tests::switched(asked)
        } else {
            asked
        };
        serde_json::to_value(asked).unwrap()
    };
    handler.bind_route(test_route(9), binding(project.to_str().unwrap(), SESSION));
    handler.bind_route(test_route(8), binding(other.to_str().unwrap(), SESSION));
    let whole = asked(9, transform_request(full, 0, 200_000));
    let first = call_transform_request_on_channel(&handler, 9, whole).await;
    assert_eq!(first["action"], "HARD", "{first}");
    let served = |root: &Path| {
        let binding = bound(root);
        let served = kernel.served_set(binding.kernel_project.digest(), &binding.harness, SESSION);
        served.unwrap().unwrap_or_default()
    };
    // A revert of a switched session defers the rebuild that the other root's rules ask for.
    let reverted = |turns: u64| {
        let mut window = vec![ck("a", 1, "raw")];
        window.extend((2..2 + turns).map(|at| ck(&format!("new-{at}"), at, "new turn")));
        asked(8, transform_request(window, 0, 200_000))
    };
    let holds_b_alone = |answer: &Value, commits: bool| {
        assert_eq!(answer["action"], "SOFT+", "{answer}");
        assert_eq!(answer["committed"], json!(commits), "{answer}");
        let shown = answer.to_string();
        let held = ["Rule a.", "Rule b.", "Rule c."].map(|rule| shown.contains(rule));
        assert_eq!(held, [false, true, true], "{answer}");
    };

    // The first pass commits, and the boundary cannot be read behind it, nor behind the next one, which commits nothing. So each
    // answer fails, as one does at the response, and nobody received the block.
    let StorageBackend::Sqlite { path } =
        dev_descriptor_at(dir.path().join("data").to_str().unwrap()).backend
    else {
        panic!("the test store is SQLite");
    };
    let rename = |path: &str, from: &str, to: &str| {
        let beside = rusqlite::Connection::open(path).unwrap();
        beside
            .execute(&format!("ALTER TABLE {from} RENAME TO {to}"), [])
            .unwrap();
    };
    for fails_at in ["the boundary", "the boundary of a replay", "the response"] {
        if fails_at == "the response" {
            let core = Arc::get_mut(&mut handler.core).unwrap();
            core.output_revisions = edit_recipe::RevisionAllocator::starting_at("host", u64::MAX);
        } else {
            let at = path.clone();
            crate::transform::install_transform_attempt_hook(
                &format!("rendered_boundary:{SESSION}"),
                move || rename(&at, "history_segments", "moved"),
            );
        }
        let failed = handler
            .handle_transform_applied_for_test(test_route(8), reverted(1))
            .await;
        assert!(
            matches!(failed, PreparedOutcome::Error { .. }),
            "{failed:?}"
        );
        handler.use_outcome_writes.settled().await;
        assert_eq!(served(&other), [], "{fails_at}");
        if fails_at != "the response" {
            rename(&path, "moved", "history_segments");
        }
    }
    Arc::get_mut(&mut handler.core).unwrap().output_revisions = Default::default();

    // With the writer down the answer goes out as it is, and commits. The next pass commits nothing and writes the record, which has
    // no time of a commit. One more changes nothing.
    *handler.use_outcome_fault.lock().unwrap() = Some(None);
    let mut recorded = Vec::new();
    for (commits, records) in [(true, 0), (false, 1), (false, 1)] {
        // A later clock makes a touch of this pass observable.
        tokio::time::sleep(Duration::from_millis(2)).await;
        let answer = call_transform_request_on_channel(&handler, 8, reverted(2)).await;
        handler.use_outcome_writes.settled().await;
        holds_b_alone(&answer, commits);
        let stands = served(&other);
        assert_eq!(stands.len(), records);
        for record in &stands {
            assert_eq!(record.decision_object_ids, ["mem-b", "mem-c"]);
            assert_eq!(record.serve.last_transform_at, None);
        }
        if !recorded.is_empty() {
            assert_eq!(stands, recorded);
        }
        recorded = stands;
    }

    // The record that a committing pass writes has the time of that pass, and a pass that commits nothing leaves it.
    seed_memories(&kernel, &other, &[("mem-d", "Rule d.")]);
    for commits in [true, false] {
        tokio::time::sleep(Duration::from_millis(2)).await;
        let answer = call_transform_request_on_channel(&handler, 8, reverted(3)).await;
        handler.use_outcome_writes.settled().await;
        holds_b_alone(&answer, commits);
        assert!(answer.to_string().contains("Rule d."), "{answer}");
        let stands = served(&other);
        assert_eq!(stands.len(), 2);
        let grown = ["mem-b", "mem-c", "mem-d"];
        let grown = (stands.iter()).find(|record| record.decision_object_ids == grown);
        let serve = &grown.unwrap().serve;
        assert_eq!(serve.last_transform_at, Some(serve.recorded_at));
        if !commits {
            assert_eq!(stands, recorded);
        }
        recorded = stands;
    }
    assert_eq!(served(&project).len(), 1);
    let stored = format!("{:?}", store.load(SESSION).unwrap().core);
    assert!(!stored.contains("Rule b."), "{stored}");
}
