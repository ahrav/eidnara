//! What a session stores and what its wrap-up asks for, where the daemon cannot read a configuration file whole. The
//! route is opened as the host opens one, over the project's own file on disk.

use super::use_outcome_writer_tests::seed_memories;
use super::*;

/// The project's own file as a refused write leaves it, and as one that sets nothing.
const EMPTIED: &str = "";
const WHOLE: &str = "{}";

/// A Pi session's route in a project whose own file holds `text`, under a user's file that names a model and turns
/// capture on. The project holds one verified memory.
async fn session_over(
    text: &str,
) -> (
    Handler,
    Arc<ProducerState>,
    Arc<MemoryStore>,
    tempfile::TempDir,
    PathBuf,
) {
    let producer = Arc::new(ProducerState::default());
    let (_, store, dir, project) = handler_with_store(Arc::clone(&producer), default_test_config());
    let user = dir.path().join("user");
    for (root, text) in [
        (
            &user,
            r#"{"history_summarizer": {"model": "test/model"}, "memory": {"auto_capture": true}}"#,
        ),
        (&project, text),
    ] {
        std::fs::create_dir_all(root.join(".eidnara")).unwrap();
        std::fs::write(root.join(".eidnara/eidnara.jsonc"), text).unwrap();
    }
    let mut handler = Handler::with_producer_factory_and_config(
        Arc::new(TestProducerFactory {
            state: Arc::clone(&producer),
        }),
        default_test_config(),
    );
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    core.fixed_config = None;
    core.tier_reader =
        Arc::new(move |root, held| config::read_tier(Some(root.unwrap_or(&user)), held));
    handler.install_store_for_test(Arc::clone(&store));
    handler.kernel.set_expected(true);
    let kernel = dir.path().join("kernel");
    handler
        .kernel
        .open(kernel, StoreOpenPolicy::default(), handler.cancel.clone())
        .await;
    seed_memories(
        &handler.kernel.kernel_store().unwrap(),
        &project,
        &[("mem-a", "Rule a.")],
    );
    let identity = kernel_route_fixtures::route_identity(&project, "pi", "ses");
    let bound = handler.bind(test_route(7), identity).await;
    assert!(matches!(bound, BindOutcome::Accept));
    (handler, producer, store, dir, project)
}

/// Neither the harness's own request nor a pass's checkpoint queues a message. The file that reads is the control that
/// each of the two queues one here.
#[tokio::test]
async fn a_session_over_an_emptied_file_queues_nothing_for_capture() {
    for (text, state, pending) in [(WHOLE, "accepted", [1, 2]), (EMPTIED, "disabled", [0, 0])] {
        let (handler, _producer, store, _dir, project) = session_over(text).await;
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

/// A wrap-up of a session that Eidnara already folds, over a file that is emptied at the route's open and still at the
/// wrap-up: its prompt holds no project memory and asks for no fact. The file that reads is the control that a wrap-up
/// here does both. A session that is new to the daemon has no wrap-up over such a file.
#[tokio::test]
async fn a_wrapup_over_an_emptied_file_composes_no_memory_and_asks_for_no_fact() {
    for (text, on) in [(WHOLE, true), (EMPTIED, false)] {
        let (handler, producer, store, _dir, _project) = session_over(text).await;
        let loaded = store.load("ses").unwrap();
        let mut meta = loaded.meta;
        meta.eidnara_folds = Some(true);
        store
            .commit("ses", loaded.row_version, &loaded.core, &meta)
            .unwrap();
        cache_wrapup_messages(&handler, wrapup_messages(80, 800));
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
    }
}
