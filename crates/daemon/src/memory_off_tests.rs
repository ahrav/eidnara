//! What a session stores and what its wrap-up asks for, where the daemon cannot read a configuration file whole, with one
//! row over a whole file that turns memory off. The route is opened as the host opens one, over the project's own file
//! on disk.

use super::use_outcome_writer_tests::seed_memories;
use super::*;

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
