//! What a session stores and what its wrap-up asks for, where the daemon cannot read a configuration file whole, with one
//! row over a whole file that turns memory off; there the route is opened as the host opens one, over the project's own
//! file on disk. Behind them, what a pass does whose consumer reads memory as off.

use super::source_capture_tests::{pass, pi_request, report, settle, transform_with};
use super::use_outcome_writer_tests::seed_memories;
use super::*;
use crate::canonical_memory::Observed;

/// The project's own file as a refused write leaves it, as one that sets nothing, and as one that turns memory off.
const EMPTIED: &str = "";
const WHOLE: &str = "{}";
const OFF: &str = r#"{"memory": {"enabled": false}}"#;

/// Opens the Pi session's route at `project` as the host opens one, in the place of the route it had.
async fn bind_session(handler: &Handler, project: &Path) {
    let identity = kernel_route_fixtures::route_identity(project, "pi", "ses");
    let bound = handler.bind(test_route(7), identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
}

/// A Pi session's route in a project whose own file holds `text`, or that has none, under a user's file that names a model and turns
/// capture on. The project holds one verified memory.
async fn session_over(
    text: Option<&str>,
) -> (
    Handler,
    Arc<ProducerState>,
    Arc<MemoryStore>,
    tempfile::TempDir,
    PathBuf,
) {
    let producer = Arc::new(ProducerState::default());
    let (mut handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
    let user = dir.path().join("user");
    let user_text =
        r#"{"history_summarizer": {"model": "test/model"}, "memory": {"auto_capture": true}}"#;
    for (root, text) in [(&user, Some(user_text)), (&project, text)] {
        std::fs::create_dir_all(root.join(".eidnara")).unwrap();
        if let Some(text) = text {
            std::fs::write(root.join(".eidnara/eidnara.jsonc"), text).unwrap();
        }
    }
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    core.fixed_config = None;
    core.tier_reader =
        Arc::new(move |root, held| config::read_tier(Some(root.unwrap_or(&user)), held));
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a.")],
    );
    bind_session(&handler, &project).await;
    (handler, producer, store, dir, project)
}

/// Neither the harness's own request nor a pass's checkpoint queues a message. The file that sets nothing is the control
/// that each of the two queues one here. The file that turns memory off leaves promotion on, which the emptied one does
/// not: a gate that asks promotion alone queues both there.
#[tokio::test]
async fn a_session_over_an_emptied_file_queues_nothing_for_capture() {
    for (text, state, pending) in [
        (WHOLE, "accepted", [1, 2]),
        (OFF, "disabled", [0, 0]),
        (EMPTIED, "disabled", [0, 0]),
    ] {
        let (handler, _producer, store, _dir, project) = session_over(Some(text)).await;
        let queued = || {
            let status = store.memory_capture_status(&capture_key(&project)).unwrap();
            status.pending
        };
        let typed = json!({"method": "memory.capture", "session_id": "ses", "messages": [
            {"id": "u1", "role": "user", "text": "Use port 4321 for staging."},
        ]});
        let answer = tool_body(handler.dispatch_value(test_route(7), typed).await);
        assert_eq!(answer["state"], state, "{text:?}: {answer}");
        assert_eq!(queued(), pending[0], "{text:?}: the request");

        let answered = capture_ingress("m1", "assistant", "Staging uses port 4321.", 1);
        let pass = serde_json::to_value(capture_transform_request(&[answered])).unwrap();
        let served = call_transform_request(&handler, pass).await;
        assert_eq!(served["status"], "ok", "{text:?}: {served}");
        handler.tasks.close();
        handler.tasks.wait().await;
        assert_eq!(queued(), pending[1], "{text:?}: the pass's checkpoint");
    }
}

/// What an earlier route queued stays through a route over an emptied file, which offers none of it and adds nothing, and
/// a later route with memory on is handed it. The first route finds no file: a whole one would be held and stand in for
/// the emptied one.
#[tokio::test]
async fn a_row_queued_by_an_earlier_route_outlives_a_session_over_an_emptied_file() {
    let (handler, _producer, store, _dir, project) = session_over(None).await;
    let queue = || store.memory_capture_status(&capture_key(&project)).unwrap();
    let ask = async |request| tool_body(handler.dispatch_value(test_route(7), request).await);
    let typed = |id, text| {
        json!({"method": "memory.capture", "session_id": "ses",
            "messages": [{"id": id, "role": "user", "text": text}]})
    };
    let next = json!({"method": "memory.capture.next", "session_id": "ses", "model": "test/model"});
    let first = "Use port 4321 for staging.";
    assert_eq!(ask(typed("u1", first)).await["state"], "accepted");
    let queued = queue();
    assert_eq!(queued.pending, 1);

    let file = project.join(".eidnara/eidnara.jsonc");
    std::fs::write(&file, EMPTIED).unwrap();
    bind_session(&handler, &project).await;
    let refused = ask(typed("u2", "Use port 5432 for staging.")).await;
    assert_eq!(refused["state"], "disabled");
    let answered = capture_ingress("m1", "assistant", "Staging uses port 5432.", 1);
    let pass = serde_json::to_value(capture_transform_request(&[answered])).unwrap();
    assert_eq!(call_transform_request(&handler, pass).await["status"], "ok");
    let offered = ask(next.clone()).await;
    assert_eq!(offered["state"], "disabled", "{offered}");
    handler.tasks.close();
    handler.tasks.wait().await;
    assert_eq!(queue(), queued);

    std::fs::write(&file, WHOLE).unwrap();
    bind_session(&handler, &project).await;
    let offered = ask(next).await.to_string();
    assert!(offered.contains(first), "{offered}");
    assert!(!offered.contains("5432"), "{offered}");
}

/// A wrap-up of a session that Eidnara already folds, over a file that is emptied at the route's open and still at the
/// wrap-up: its prompt holds no project memory and asks for no fact, and a fact that the producer returns all the same is
/// dropped. The file that reads is the control that a wrap-up here does all three: its fact passes the check and is
/// turned away for want of a reviewer alone. A session that is new to the daemon has no wrap-up over such a file.
#[tokio::test]
async fn a_wrapup_over_an_emptied_file_composes_no_memory_and_asks_for_no_fact() {
    for (text, on) in [(WHOLE, true), (EMPTIED, false)] {
        let (handler, producer, store, _dir, _project) = session_over(Some(text)).await;
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta;
        meta.eidnara_folds = Some(true);
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
        cache_wrapup_messages(&handler, wrapup_messages(80, 800));
        *producer.next_fact.lock().unwrap() = Some("[s1:0-7] A rule of the session.".to_owned());
        let wrapup = json!({"method": "session.wrapup", "session_id": "ses"});
        let answer = tool_body(handler.dispatch_value(test_route(7), wrapup).await);
        assert_eq!(answer["disposition"], "completed", "{text:?}: {answer}");
        let prompts = producer.prompts.lock().unwrap();
        assert!(!prompts.is_empty(), "{text:?}: the wrap-up fired");
        for prompt in prompts.iter() {
            assert_eq!(prompt.contains("Rule a."), on, "{text:?}: {prompt}");
            let asks = !prompt.contains("<fact_extraction>disabled</fact_extraction>");
            assert_eq!(asks, on, "{text:?}: {prompt}");
        }
        let summarized = store.load("ses").unwrap().meta.history_summarizer;
        let refused = summarized.memory_reviewer_nonadmission.latest;
        let unavailable = memory_store::MemoryReviewerNonadmissionCode::MemoryReviewerUnavailable;
        assert_eq!(
            refused.map(|refused| refused.code),
            on.then_some(unavailable),
            "{text:?}"
        );
    }
}

/// The native request of a session of `harness` whose window holds `turns`, each an id, a role, and a text. Every
/// window length has a render configuration of its own, so each such pass renders and commits.
fn native_turns(harness: &str, turns: &[(&str, &str, &str)], member: Option<bool>) -> Value {
    let mut rows: Vec<Value> = Vec::new();
    for (index, (id, role, text)) in turns.iter().enumerate() {
        let at = 1_700_000_000_000 + index as u64;
        let content = json!([{ "type": "text", "text": text }]);
        rows.push(if harness == "pi" {
            let parent = rows.last().map_or(Value::Null, |row| row["id"].clone());
            json!({ "id": id, "type": "message", "parentId": parent, "message": {
                "role": role, "content": content, "timestamp": at, "usage": {}, "stopReason": "stop",
            } })
        } else {
            json!({ "info": { "id": id, "sessionID": "ses", "role": role, "time": { "created": at } },
                "parts": content })
        });
    }
    let base = format!("base-{}", turns.len());
    let mut request = if harness == "pi" {
        pi_request(&rows, &base)
    } else {
        transform_with(&rows, &base)
    };
    request["render_config"] = json!(base);
    if let Some(member) = member {
        request["memory_enabled"] = json!(member);
    }
    request
}

/// Marks the project's read report, which a served read clears, and tells whether one came since the last mark.
fn read_since_mark(handler: &Handler, project: &crate::kernel_routes::ProjectBinding) -> bool {
    let marked = Observed::Withheld("no read behind this one".to_owned());
    let reads = handler.kernel.memory_read_report();
    reads.observe(project, marked).is_some()
}

/// On a route whose memory is on, a second pass renders behind one that composed the project's memory and recorded it.
/// With `memory_enabled` as `false` it composes no memory, reads no store, hands nothing to source capture or to the
/// capture queue, and leaves the use-outcome record as it was. With `true` or no member it does each of these, which
/// shows that every observer here sees one, and the two are served alike. A pass queues on a route of Pi alone.
#[tokio::test]
async fn a_pass_that_carries_memory_off_composes_reads_and_hands_off_nothing() {
    let config = DaemonConfig {
        memory_auto_capture: true,
        source_capture_enabled: true,
        ..default_test_config()
    };
    let turns = [
        ("a1b2c3d1", "user", "Run the suite."),
        ("a1b2c3d2", "assistant", "The suite passes."),
        ("a1b2c3d3", "user", "Cut the release."),
    ];
    for harness in ["pi", "opencode"] {
        let mut answers = Vec::new();
        for member in [None, Some(true), Some(false)] {
            let case = format!("{harness} {member:?}");
            let producer = Arc::new(ProducerState::default());
            let (handler, store, _dir, project) =
                handler_with_store_and_kernel(producer, config.clone()).await;
            let mut bound = binding_with_harness(project.to_str().unwrap(), harness, "ses");
            bound.config = config.clone();
            let memory_project = bound.kernel_project.clone();
            handler.bind_route(test_route(7), bound);
            let kernel = handler.kernel.kernel_store().unwrap();
            seed_memories(&kernel, &project, &[("mem-a", "Rule a.")]);
            let records = || {
                kernel
                    .served_set(memory_project.digest(), harness, "ses")
                    .unwrap()
            };
            let queued = || {
                let status = store.memory_capture_status(&capture_key(&project)).unwrap();
                status.pending
            };
            let take_read = || read_since_mark(&handler, &memory_project);

            let first = pass(&handler, native_turns(harness, &turns[..1], None)).await;
            assert!(first.to_string().contains("Rule a."), "{case}: {first}");
            settle(&handler).await;
            let (recorded, sources) = (records(), report(&handler));
            assert_eq!(recorded.as_ref().map(Vec::len), Some(1), "{case}");
            assert_eq!(queued(), 0, "{case}");
            // The first pass's own read.
            take_read();

            let answer = pass(&handler, native_turns(harness, &turns, member)).await;
            assert_eq!(answer["action"], "HARD", "{case}: {answer}");
            settle(&handler).await;
            handler.tasks.close();
            handler.tasks.wait().await;
            let on = member != Some(false);
            assert_eq!(answer.to_string().contains("Rule a."), on, "{case}");
            assert_eq!(answer.get("project_memory").is_some(), on, "{case}");
            assert_eq!(take_read(), on, "{case}: the store");
            assert_eq!(records() != recorded, on, "{case}: the use-outcome record");
            assert_eq!(report(&handler) != sources, on, "{case}: source capture");
            let queues = i64::from(on && harness == "pi");
            assert_eq!(queued(), queues, "{case}: the capture queue");
            answers.push(answer);
        }
        assert_eq!(
            answers[0], answers[1],
            "{harness}: no member reads as `true`"
        );
    }
}

/// One window under one render configuration, so the member alone moves m0: the first pass that carries `false` rebuilds
/// it without the project's memory, a second rebuilds nothing, the first with no member brings the memory back, and a
/// second keeps it.
#[tokio::test]
async fn a_member_that_turns_memory_off_and_none_behind_it_each_rebuild_m0_once() {
    for harness in ["pi", "opencode"] {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, project) =
            handler_with_store_and_kernel(producer, default_test_config()).await;
        let bound = binding_with_harness(project.to_str().unwrap(), harness, "ses");
        handler.bind_route(test_route(7), bound);
        seed_memories(
            &handler.kernel.kernel_store().unwrap(),
            &project,
            &[("mem-a", "Rule a.")],
        );
        let window = [("a1b2c3d1", "user", "Run the suite.")];
        let first = pass(&handler, native_turns(harness, &window, None)).await;
        assert!(first.to_string().contains("Rule a."), "{harness}: {first}");
        let epoch = json!("project_memory_epoch");
        for (step, member, action, reason, holds) in [
            ("the first `false`", Some(false), "HARD", &epoch, false),
            (
                "the second `false`",
                Some(false),
                "SOFT+",
                &Value::Null,
                false,
            ),
            ("no member", None, "HARD", &epoch, true),
            ("no member again", None, "SOFT+", &Value::Null, true),
        ] {
            let answer = pass(&handler, native_turns(harness, &window, member)).await;
            let case = format!("{harness}, {step}: {answer}");
            assert_eq!(answer["action"], action, "{case}");
            assert_eq!(&answer["materialize_reason"], reason, "{case}");
            assert_eq!(answer.to_string().contains("Rule a."), holds, "{case}");
            // The renderer had the switch itself, not only a pass with no read.
            let composed = store.load("ses").unwrap().meta;
            assert_eq!(composed.memory_disabled, !holds, "{case}");
        }
    }
}

/// On a route whose memory is off a pass takes no read of the store, with no member and with `memory_enabled` as
/// `true` alike. `a_pass_that_carries_memory_off_composes_reads_and_hands_off_nothing` sees that read on a route whose
/// memory is on.
#[tokio::test]
async fn a_pass_on_a_route_whose_memory_is_off_reads_no_store_whatever_it_carries() {
    let producer = Arc::new(ProducerState::default());
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(producer, default_test_config()).await;
    let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", "ses");
    bound.config.memory_enabled = false;
    let memory_project = bound.kernel_project.clone();
    handler.bind_route(test_route(7), bound);
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a.")],
    );
    read_since_mark(&handler, &memory_project);
    for (turns, member) in [(1, None), (2, Some(true))] {
        let window = [
            ("a1b2c3d1", "user", "Run the suite."),
            ("a1b2c3d2", "assistant", "The suite passes."),
        ];
        let answer = pass(&handler, native_turns("pi", &window[..turns], member)).await;
        assert_eq!(answer["action"], "HARD", "{member:?}: {answer}");
        assert!(!read_since_mark(&handler, &memory_project), "{member:?}");
    }
}

/// With automatic injection off the summarizer's firing alone reads the project's memory. The firing of a pass that
/// carries `memory_enabled` as `false` takes no read, its prompt holds no memory and asks for no fact, and a fact that
/// its model returns all the same is not judged; the firing of the same pass with no member does each.
#[tokio::test]
async fn a_firing_of_a_pass_that_carries_memory_off_reads_no_memory_and_asks_for_no_fact() {
    for (member, on) in [(None, true), (Some(false), false)] {
        let producer = Arc::new(ProducerState::default());
        *producer.next_fact.lock().unwrap() = Some("A fact nobody asked for.".to_owned());
        let (handler, store, _dir, project) =
            handler_with_store_and_kernel(Arc::clone(&producer), default_test_config()).await;
        let mut bound = binding(project.to_str().unwrap(), "ses");
        bound.config.memory_auto_inject = false;
        let memory_project = bound.kernel_project.clone();
        handler.bind_route(test_route(7), bound);
        seed_memories(
            &handler.kernel.kernel_store().unwrap(),
            &project,
            &[("mem-a", "Rule a.")],
        );
        read_since_mark(&handler, &memory_project);
        let mut firing = request(big_messages());
        if let Some(member) = member {
            firing["memory_enabled"] = json!(member);
        }
        let answer = call_transform_request(&handler, firing).await;
        let fired = &answer["history_summarizer"]["fired"];
        assert_eq!(fired, true, "{member:?}: {answer}");
        wait_for_count(&producer.starts, 1).await;
        let prompt = producer.prompts.lock().unwrap()[0].clone();
        assert_eq!(read_since_mark(&handler, &memory_project), on, "{member:?}");
        assert_eq!(prompt.contains("Rule a."), on, "{member:?}: {prompt}");
        let asks = !prompt.contains("<fact_extraction>disabled</fact_extraction>");
        assert_eq!(asks, on, "{member:?}: {prompt}");
        wait_for_idle(&store).await;
        let run = store.load("ses").unwrap().meta.history_summarizer;
        assert_eq!(run.last_failure, None, "{member:?}");
        let judgement = run.memory_reviewer_nonadmission.latest;
        assert_eq!(judgement.is_some(), on, "{member:?}: {judgement:?}");
    }
}

/// `null` is no boolean either: the consumer that has no reading leaves the member out.
#[tokio::test]
async fn a_pass_whose_memory_switch_is_no_boolean_is_refused() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) = handler_with_store(producer, default_test_config());
    for value in [json!("false"), json!(0), Value::Null] {
        let mut body = request(vec![ck("m1", 1, "hello")]);
        body["memory_enabled"] = value.clone();
        match call_transform_outcome(&handler, body).await {
            PreparedOutcome::Error { code, .. } => assert_eq!(code, "bad_request", "{value}"),
            other => panic!("{value} was served: {other:?}"),
        }
        assert!(!store.has_cache_state("ses").unwrap(), "{value}");
    }
}
