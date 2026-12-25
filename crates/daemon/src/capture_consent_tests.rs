//! The user's consent to capture in a session that is open. The route keeps the configuration of its bind, in which
//! capture is on, and the user's own file is asked anew.

use super::*;
use std::sync::atomic::Ordering::SeqCst;

async fn capturing() -> (Handler, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    let state = Arc::new(ProducerState::default());
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(state, default_test_config()).await;
    handler.bind_route(test_route(7), capture_binding(&project, "pi"));
    (handler, store, dir, project)
}

/// The answer of `method` on route 7.
async fn answer(handler: &HandlerCore, method: &str, fields: Value) -> Value {
    let mut request = json!({"method": method, "session_id": "ses"});
    let fields = fields.as_object().unwrap().clone();
    request.as_object_mut().unwrap().extend(fields);
    let route = test_route(7);
    tool_body(match method {
        "memory.capture" => handler.handle_memory_capture(route, &request).await,
        "memory.capture.next" => handler.handle_native_capture_next(route, &request).await,
        "memory.capture.submit" => handler.handle_native_capture_submit(route, &request).await,
        other => panic!("no such method: {other}"),
    })
}

fn rule() -> Value {
    let text = "From now on always run clippy before a commit.";
    json!({"messages": [{"id": "native-user-1", "role": "user", "text": text}]})
}

#[tokio::test]
async fn an_open_session_stores_no_message_once_the_user_turned_capture_off() {
    for (yeses, state, count) in [(0, "disabled", 0), (usize::MAX, "accepted", 1)] {
        let (handler, store, _dir, project) = capturing().await;
        handler.capture_yeses.store(yeses, SeqCst);
        let offered = answer(&handler, "memory.capture", rule()).await;
        assert_eq!(offered["state"], state, "{offered}");
        let reply = [capture_ingress("m1", "assistant", "Use port 4321.", 1)];
        let request = capture_transform_request(&reply);
        let pi = capture_binding(&project, "pi");
        let checkpointed = handler
            .checkpoint_transform_sources(Arc::clone(&store), &pi, &request, 1)
            .await;
        assert_eq!(checkpointed, count);
        let status = store.memory_capture_status(&capture_key(&project)).unwrap();
        assert_eq!(status.pending, 2 * i64::try_from(count).unwrap());
    }
}

/// The no can come while the batch is made ready: the first look says yes then, and the last one no. That one stands
/// behind the record of the dispatch, which can wait for another writer. The batch goes to nobody, so the record is
/// taken back, and no source comes nearer to the number of tries at which it is given up.
#[tokio::test]
async fn an_open_session_is_handed_no_extraction_once_the_user_turned_capture_off() {
    for yeses in [0, 1] {
        let (handler, store, _dir, project) = capturing().await;
        let attempts = || {
            let queued = store.pending_memory_captures(&capture_key(&project), "pi", i64::MAX);
            let attempts: Vec<_> = queued.unwrap().iter().map(|job| job.attempts).collect();
            attempts
        };
        let offered = answer(&handler, "memory.capture", rule()).await;
        assert_eq!(offered["state"], "accepted", "{offered}");

        // Where nothing can be taken back, the record shows that it came ahead of the last look.
        let kept = "CREATE TRIGGER kept BEFORE UPDATE ON memory_capture_jobs
                    WHEN NEW.attempts<OLD.attempts BEGIN SELECT RAISE(ABORT,'kept'); END";
        for (trigger, counted) in [("DROP TRIGGER IF EXISTS kept", 0), (kept, yeses)] {
            store.execute_tag_sql_for_test(trigger).unwrap();
            handler.capture_yeses.store(yeses, SeqCst);
            let next = answer(&handler, "memory.capture.next", json!({})).await;
            assert_eq!(next, json!({"state": "disabled"}), "{yeses}");
            assert_eq!(attempts(), [u32::try_from(counted).unwrap()], "{yeses}");
        }
    }
}

/// A file system that does not answer. The first look never ends, nobody waits for it, or behind it, longer than a short
/// time, and no other one begins.
#[test]
fn a_file_of_the_user_that_does_not_answer_is_a_no_in_time_for_each_that_asks() {
    static LOOKS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    fn hangs(_: &mut (), _: Option<&str>, _: Option<&str>) -> bool {
        LOOKS.fetch_add(1, SeqCst);
        std::thread::sleep(Duration::from_secs(60));
        true
    }
    let consent = crate::memory_capture::UserConsent::of_user_tier(|| (None, None), hangs);
    let began = Instant::now();
    let askers: Vec<_> = (0..3)
        .map(|_| {
            let consent = consent.clone();
            std::thread::spawn(move || consent.enabled())
        })
        .collect();
    for asker in askers {
        assert!(!asker.join().unwrap());
    }
    assert!(began.elapsed() < Duration::from_secs(20));
    assert_eq!(LOOKS.load(SeqCst), 1);
}

/// Who asks while a look runs waits for the next one: the one under way can have read the file ahead of a change.
#[test]
fn nobody_takes_the_answer_of_a_look_that_began_ahead_of_the_question() {
    static SAYS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
    static READ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    fn slow(_: &mut (), _: Option<&str>, _: Option<&str>) -> bool {
        let says = SAYS.load(SeqCst);
        READ.fetch_add(1, SeqCst);
        std::thread::sleep(Duration::from_millis(200));
        says
    }
    let consent = crate::memory_capture::UserConsent::of_user_tier(|| (None, None), slow);
    let first = consent.clone();
    let first = std::thread::spawn(move || first.enabled());
    while READ.load(SeqCst) == 0 {
        std::thread::yield_now();
    }
    SAYS.store(false, SeqCst);
    assert!(!consent.enabled());
    assert!(first.join().unwrap(), "the first look read the yes");
    assert_eq!(READ.load(SeqCst), 2);
}

/// The last look lasts, and the request is cancelled meanwhile. The batch goes to nobody, so the record of its dispatch and
/// its lease are given back: the next claim gets it, as its first attempt.
#[tokio::test]
async fn a_batch_whose_request_is_cancelled_during_the_last_look_is_given_back() {
    let (mut handler, store, _dir, project) = capturing().await;
    let (looks_last, last_look) = std::sync::mpsc::channel();
    let (lets_go, let_go) = std::sync::mpsc::channel::<()>();
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    let (file, let_go) = (core.capture_consent.clone(), Mutex::new(let_go));
    let looks = std::sync::atomic::AtomicUsize::new(0);
    core.capture_consent = crate::memory_capture::UserConsent::of(move || {
        // The offer has one look, and the claim two.
        if looks.fetch_add(1, SeqCst) == 2 {
            looks_last.send(()).unwrap();
            let_go.lock().unwrap().recv().unwrap();
        }
        file.enabled()
    });
    answer(&handler, "memory.capture", rule()).await;
    let core = Arc::clone(&handler.core);
    let claim = tokio::spawn(async move { answer(&core, "memory.capture.next", json!({})).await });
    tokio::task::spawn_blocking(move || last_look.recv().unwrap())
        .await
        .unwrap();
    claim.abort();
    assert!(claim.await.unwrap_err().is_cancelled());
    lets_go.send(()).unwrap();

    let mut next = Value::Null;
    for _ in 0..200 {
        next = answer(&handler, "memory.capture.next", json!({})).await;
        if next["state"] != "pending" {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(next["state"], "work", "{next}");
    let queued = store.pending_memory_captures(&capture_key(&project), "pi", i64::MAX);
    let attempts: Vec<_> = queued.unwrap().iter().map(|job| job.attempts).collect();
    assert_eq!(attempts, [1]);
}

#[tokio::test]
async fn an_answer_of_the_model_is_not_kept_once_the_user_turned_capture_off() {
    let (handler, store, _dir, project) = capturing().await;
    answer(&handler, "memory.capture", rule()).await;
    let work = answer(&handler, "memory.capture.next", json!({})).await;
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let decision = json!({"message_id": prompt["messages"][0]["id"], "memories": []});
    let output = json!({"version": 1, "decisions": [decision]}).to_string();
    let submission = json!({"lease": work["lease"], "model": work["model"], "output": output});

    handler.capture_yeses.store(0, SeqCst);
    let submitted = answer(&handler, "memory.capture.submit", submission).await;

    assert_eq!(submitted["state"], "disabled", "{submitted}");
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!(
        (status.pending, status.prepared, status.completed),
        (1, 0, 0)
    );
}
