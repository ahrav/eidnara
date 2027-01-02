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
        "memory.capture.return" => handler.handle_memory_capture_return(route, &request).await,
        other => panic!("no such method: {other}"),
    })
}

fn reported() -> Value {
    json!({"input": 31, "output": 17, "cache_read": 5, "cache_write": 2})
}

fn one_reported_call() -> Value {
    let mut row = json!({"kind": "extraction", "calls": 1, "unreported": 0, "refused": 0});
    let tokens = reported().as_object().unwrap().clone();
    row.as_object_mut().unwrap().extend(tokens);
    json!([row])
}

async fn counted(handler: &Handler) -> Value {
    let request = json!({"method": "session.status", "session_id": "ses"});
    let shown = handler.dispatch_value(test_route(7), request).await;
    tool_body(shown)["model_usage"]["project"].clone()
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

/// A write that waits for SQLite's lock keeps the store's connection, and the look at the user's file takes the switch's mark
/// from that store. The file has two seconds to answer. A message that is handed in meanwhile is stored behind the write, and
/// not turned away as if capture were off.
#[tokio::test]
async fn a_hand_in_outlasts_a_write_that_keeps_the_look_from_the_store() {
    use crate::memory_capture::{UserConsent, switch::CaptureSwitch};
    let (mut handler, store, _dir, project) = capturing().await;
    // Without a file capture is on.
    let home = tempfile::tempdir().unwrap();
    let base = Some(home.path().as_os_str().to_owned());
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    let switch = CaptureSwitch::new(Arc::clone(&core.store));
    core.capture_consent =
        UserConsent::of_user_file(move || (base.clone(), None), &switch).of_capture();
    let (holds, held) = std::sync::mpsc::channel();
    let writer = std::thread::spawn({
        let store = Arc::clone(&store);
        move || {
            store
                .with_conn_for_test(|_| {
                    holds.send(()).unwrap();
                    std::thread::sleep(Duration::from_millis(2_500));
                    Ok(())
                })
                .unwrap();
        }
    });
    held.recv().unwrap();
    let offered = answer(&handler, "memory.capture", rule()).await;
    writer.join().unwrap();
    assert_eq!(offered["state"], "accepted", "{offered}");
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!(status.pending, 1);
}

/// A file that gives no answer at all is asked three times, and then the hand-in ends as with capture off.
#[tokio::test]
async fn a_hand_in_asks_a_file_without_an_answer_three_times() {
    use crate::memory_capture::{UserConsent, switch::CaptureWord};
    for (silent, state) in [(2, "accepted"), (usize::MAX, "disabled")] {
        let (mut handler, _store, _dir, _project) = capturing().await;
        let asks = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
        let (file, asked) = (core.capture_consent.clone(), Arc::clone(&asks));
        core.capture_consent = UserConsent::of(move || {
            if asked.fetch_add(1, SeqCst) < silent {
                return CaptureWord::Unanswered;
            }
            file.word()
        });
        let offered = answer(&handler, "memory.capture", rule()).await;
        assert_eq!(offered["state"], state, "{offered}");
        assert_eq!(asks.load(SeqCst), 3);
    }
}

/// The no can come while the batch is made ready: the first look says yes then, and the last one no. That one stands
/// behind the record of the dispatch, which can wait for another writer. The batch goes to nobody, so the record is
/// taken back, and it counts for nothing in the source's retry delay.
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
    fn hangs(_: &mut (), _: Option<&std::ffi::OsStr>, _: Option<&std::ffi::OsStr>) -> bool {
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
    // Two seconds for all three, and not for one behind the other.
    assert!(began.elapsed() < Duration::from_secs(5));
    assert_eq!(LOOKS.load(SeqCst), 1);
}

/// Who asks while a look runs waits for the next one: the one under way can have read the file ahead of a change.
#[test]
fn nobody_takes_the_answer_of_a_look_that_began_ahead_of_the_question() {
    static SAYS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
    static READ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    fn slow(_: &mut (), _: Option<&std::ffi::OsStr>, _: Option<&std::ffi::OsStr>) -> bool {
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

/// A file that answers behind the bound. Whoever asked has given up by then, and what the look has read changes nothing: not
/// a typing error that is put right since, and not a yes. The same answers in time do.
#[test]
fn a_look_that_ends_late_changes_nothing() {
    use crate::config::{CaptureModels, CaptureSetting, Changed};
    use crate::memory_capture::switch::{CaptureSwitch, CaptureWord};
    let no = CaptureSetting::No {
        in_jsonc: true,
        unread: true,
    };
    let yes = CaptureSetting::Yes {
        in_jsonc: true,
        changed: Changed::at((1, 1)),
        models: CaptureModels::Any,
    };
    for (in_time, late) in [(yes.clone(), no.clone()), (no.clone(), yes.clone())] {
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(MemoryStore::open_for_test(dir.path(), "switch"));
        let switch = CaptureSwitch::new(Arc::new(Mutex::new(Some(Arc::clone(&store)))));
        assert_eq!(switch.look(|| None), CaptureWord::Unanswered);
        assert_eq!(store.capture_mark().unwrap(), Default::default());
        // What the file says, and whether its reading lasts.
        let file = Arc::new(Mutex::new((in_time.clone(), false)));
        let (lets_go, let_go) = std::sync::mpsc::channel();
        let (ends, ended) = std::sync::mpsc::channel();
        let (read, let_go) = (Arc::clone(&file), Mutex::new(let_go));
        let consent = crate::memory_capture::UserConsent::of_user_tier(
            || (None, None),
            move |_: &mut (), _, _| {
                let word = switch.look(|| {
                    let (setting, lasts) = read.lock().unwrap().clone();
                    if lasts {
                        let_go.lock().unwrap().recv().unwrap();
                    }
                    Some(setting)
                });
                ends.send(()).unwrap();
                word
            },
        );
        let word = consent.word();
        ended.recv().unwrap();
        assert_eq!(word.is_yes(), in_time != no);
        let mark = store.capture_mark().unwrap();
        assert_eq!(mark.off_ms.is_some(), in_time == no);

        *file.lock().unwrap() = (late.clone(), true);
        assert_eq!(consent.word(), CaptureWord::Unanswered);
        // The look has begun a moment behind the question.
        std::thread::sleep(Duration::from_millis(200));
        lets_go.send(()).unwrap();
        ended.recv().unwrap();
        assert_eq!(store.capture_mark().unwrap(), mark, "{late:?}");

        *file.lock().unwrap() = (late.clone(), false);
        assert_eq!(consent.word().is_yes(), late != no);
        assert_ne!(store.capture_mark().unwrap(), mark, "{late:?} in time");
    }
}

/// Two looks by a clock that the test steps, so each time here is one that the test wrote, and the machine's clock decides
/// nothing. Each look tells its beginning and its end and reads what the test gives it, and each asker tells what it has.
///
/// The first look is given a yes 1.1 seconds behind its beginning, part-way into its two seconds, and its asker has that
/// yes. A second asker has asked while that look ran. It takes nothing of it: its own look begins behind the first one,
/// 1.1 seconds behind the question. When its two seconds are over it goes with no answer. Then its look is given a no. The
/// file took 0.9 seconds of the look's own two, so the no counts though its asker has gone.
#[test]
fn a_look_that_began_late_counts_when_its_asker_has_gone() {
    use crate::config::{CaptureModels, CaptureSetting, Changed};
    use crate::memory_capture::UserConsent;
    use crate::memory_capture::stepped_clock::SteppedClock;
    use crate::memory_capture::switch::{CaptureSwitch, CaptureWord};
    #[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum Step {
        Began,
        Ended,
        Has(&'static str, &'static str),
    }
    let clock = SteppedClock::new();
    clock.holds_here();
    let dir = tempfile::tempdir().unwrap();
    let store = Arc::new(MemoryStore::open_for_test(dir.path(), "switch"));
    let switch = CaptureSwitch::new(Arc::new(Mutex::new(Some(Arc::clone(&store)))));
    let (steps, stepped) = std::sync::mpsc::channel();
    let (lets_go, let_go) = std::sync::mpsc::channel::<CaptureSetting>();
    let let_go = Mutex::new(let_go);
    let (look_clock, look_steps) = (clock.clone(), steps.clone());
    let consent = UserConsent::of_user_tier(
        || (None, None),
        move |_: &mut (), _, _| {
            look_clock.holds_here();
            let word = switch.look(|| {
                look_steps.send(Step::Began).unwrap();
                let_go.lock().unwrap().recv().ok()
            });
            look_steps.send(Step::Ended).unwrap();
            word
        },
    );
    let asks = |who: &'static str| {
        let (clock, consent, steps) = (clock.clone(), consent.clone(), steps.clone());
        std::thread::spawn(move || {
            clock.holds_here();
            let has = match consent.word() {
                CaptureWord::Yes { .. } => "a yes",
                CaptureWord::No { .. } => "a no",
                CaptureWord::Unanswered => "no answer",
                CaptureWord::Failed => "a failure",
            };
            steps.send(Step::Has(who, has)).unwrap();
        })
    };
    // What follows one step of the test comes in no order of its own, so it is compared sorted.
    let next = |count: usize| {
        let mut next: Vec<Step> = (0..count).map(|_| stepped.recv().unwrap()).collect();
        next.sort();
        next
    };
    asks("the first");
    assert_eq!(next(1), [Step::Began]);
    // The second has asked once it has read the time twice: for its bound, and at the lock of the looks for what is left of
    // it. It keeps that lock until it waits, so the first look cannot end ahead of that.
    let second = asks("the second");
    clock.read_by(second.thread().id(), 2);

    clock.step(Duration::from_millis(1_100));
    let yes = CaptureSetting::Yes {
        in_jsonc: true,
        changed: Changed::NEVER,
        models: CaptureModels::Any,
    };
    lets_go.send(yes).unwrap();
    let (first_has, second_look) = (Step::Has("the first", "a yes"), Step::Began);
    assert_eq!(next(3), [second_look, Step::Ended, first_has]);

    clock.step(Duration::from_millis(900));
    assert_eq!(next(1), [Step::Has("the second", "no answer")]);
    assert_eq!(store.capture_mark().unwrap(), Default::default());
    let no = CaptureSetting::No {
        in_jsonc: true,
        unread: false,
    };
    lets_go.send(no).unwrap();
    assert_eq!(next(1), [Step::Ended]);
    let mark = store.capture_mark().unwrap();
    assert!(mark.off_ms.is_some(), "the look left nothing");
}

/// The user's no stands in `eidnara.jsonc`, and an `eidnara.json` beside it is edited meanwhile, which nobody reads. Then the
/// first one goes, and the other says yes by a time that lies ahead of what was said under the no. The look that finds it
/// counts, also for a daemon that has started in between.
#[tokio::test]
async fn a_file_that_the_no_had_hidden_counts_from_the_look_and_not_from_its_edit() {
    use crate::memory_capture::UserConsent;
    use crate::memory_capture::switch::CaptureSwitch;
    let a_moment = || tokio::time::sleep(Duration::from_millis(60));
    for (is_renamed, starts_anew) in [(false, false), (true, true)] {
        let (mut handler, _store, _dir, _project) = capturing().await;
        let home = tempfile::tempdir().unwrap();
        let at = home.path().join("eidnara");
        std::fs::create_dir(&at).unwrap();
        let (jsonc, json) = (at.join("eidnara.jsonc"), at.join("eidnara.json"));
        std::fs::write(&jsonc, r#"{"memory":{"auto_capture":false}}"#).unwrap();
        // Each daemon has a switch and a consent of its own.
        let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
        let slot = Arc::clone(&core.store);
        let base = Some(home.path().as_os_str().to_owned());
        let starts = move || {
            let base = base.clone();
            let switch = CaptureSwitch::new(Arc::clone(&slot));
            UserConsent::of_user_file(move || (base.clone(), None), &switch).of_capture()
        };
        let daemon = Arc::new(Mutex::new(starts()));
        let asked = Arc::clone(&daemon);
        core.capture_consent = UserConsent::of(move || {
            let consent = asked.lock().unwrap().clone();
            consent.word()
        });

        let first = said("first", Some(now_ms()));
        let refused = offer(&handler, &[first]).await;
        assert_eq!(refused, ("disabled".to_owned(), 0));
        a_moment().await;
        std::fs::write(&json, "{}").unwrap();
        a_moment().await;
        let hidden = said("hidden", Some(now_ms()));
        a_moment().await;
        if is_renamed {
            std::fs::rename(&jsonc, at.join("away")).unwrap();
        } else {
            std::fs::remove_file(&jsonc).unwrap();
        }
        if starts_anew {
            *daemon.lock().unwrap() = starts();
        }
        let accepted = |taken| ("accepted".to_owned(), taken);
        assert_eq!(offer(&handler, &[hidden]).await, accepted(0));
        a_moment().await;
        let behind = said("behind", Some(now_ms()));
        assert_eq!(offer(&handler, &[behind]).await, accepted(1));
    }
}

/// The file does not answer, and each pass of a session that was opened with capture off is due to look. One of them does,
/// and the others start none. Behind that the next one looks again.
#[tokio::test]
async fn passes_start_one_look_at_a_time() {
    let (mut handler, _store, _dir, project) = capturing().await;
    let (looks, looked) = std::sync::mpsc::channel();
    let (lets_go, let_go) = std::sync::mpsc::channel::<()>();
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    let let_go = Mutex::new(let_go);
    core.capture_consent = crate::memory_capture::UserConsent::of(move || {
        looks.send(()).unwrap();
        let_go.lock().unwrap().recv().unwrap();
        crate::memory_capture::switch::CaptureWord::Unanswered
    });
    let off = SessionBinding {
        config: default_test_config(),
        ..capture_binding(&project, "pi")
    };
    for _ in 0..2 {
        for _ in 0..3 {
            handler.look_at_the_switch(&off);
        }
        lets_go.send(()).unwrap();
        settled(&handler).await;
        assert_eq!(looked.try_iter().count(), 1);
    }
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
        file.word()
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
    let submission = json!({"lease": work["lease"], "model": work["model"], "output": output, "usage": reported()});

    handler.capture_yeses.store(0, SeqCst);
    let submitted = answer(&handler, "memory.capture.submit", submission).await;

    assert_eq!(submitted["state"], "disabled", "{submitted}");
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!(
        (status.pending, status.prepared, status.completed),
        (1, 0, 0)
    );
    // The harness ran the call all the same, and the user's no is no refusal of its answer.
    assert_eq!(counted(&handler).await, one_reported_call());
}

/// The same where the session comes back with capture off in its own configuration while the model answers.
#[tokio::test]
async fn an_answer_to_a_session_that_turned_capture_off_is_counted_and_not_kept() {
    let (handler, store, _dir, project) = capturing().await;
    answer(&handler, "memory.capture", rule()).await;
    let work = answer(&handler, "memory.capture.next", json!({})).await;
    let mut off = capture_binding(&project, "pi");
    off.config.memory_auto_capture = false;
    handler.bind_route(test_route(7), off);
    let submission = json!({"lease": work["lease"], "model": work["model"], "output": "{}", "usage": reported()});
    let submitted = answer(&handler, "memory.capture.submit", submission).await;
    assert_eq!(submitted, json!({"state": "disabled"}));
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!(status.pending, 1);
    assert_eq!(counted(&handler).await, one_reported_call());
}

/// Has `handler` ask the user's file under `home`, as the daemon does.
fn asks_the_file_under(handler: &mut Handler, home: &Path) {
    let base = Some(home.as_os_str().to_owned());
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    let base = move || (base.clone(), None);
    core.capture_consent =
        crate::memory_capture::UserConsent::of_user_file(base, &core.capture_switch).of_capture();
}

/// A typing error in the user's file stops capture as their no does, also one in the name of a key, and so does a directory of the configuration that the daemon cannot follow. The answer to each call says which of the two it is.
#[tokio::test]
async fn an_answer_tells_a_file_that_does_not_read_from_the_users_no() {
    let off = r#"{"memory":{"auto_capture":false}}"#;
    // The directory of the configuration goes up from `up`, and a row without a document takes `up` away.
    for (document, no) in [
        (Some("{"), json!({"state": "disabled", "unread": true})),
        (
            Some(r#"{"memory.auto_capture":false}"#),
            json!({"state": "disabled", "unread": true}),
        ),
        (None, json!({"state": "disabled", "unread": true})),
        (Some(off), json!({"state": "disabled"})),
    ] {
        let (mut handler, _store, _dir, _project) = capturing().await;
        let home = tempfile::tempdir().unwrap();
        let up = home.path().join("up");
        std::fs::create_dir(&up).unwrap();
        let file = home.path().join("cfg/eidnara/eidnara.jsonc");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        asks_the_file_under(&mut handler, &up.join("../cfg"));
        let named = r#"{"history_summarizer":{"model":"test/model"}}"#;
        std::fs::write(&file, named).unwrap();
        answer(&handler, "memory.capture", rule()).await;
        let work = answer(&handler, "memory.capture.next", json!({})).await;
        assert_eq!(work["state"], "work", "{work}");
        let submission = json!({"lease": work["lease"], "model": work["model"], "output": "{}"});

        match document {
            Some(document) => std::fs::write(&file, document).unwrap(),
            None => std::fs::remove_dir(&up).unwrap(),
        }
        for (method, fields) in [
            ("memory.capture", rule()),
            ("memory.capture.submit", submission),
            ("memory.capture.next", json!({})),
        ] {
            assert_eq!(answer(&handler, method, fields).await, no, "{method}");
        }
    }
}

/// The user turns the summarizer off while a session is open that has a model of its own for the statement reading, and
/// another for the review. The reading that was handed out is not kept, and nobody is asked from then on. With the key at
/// `false` the reading's own model is asked.
#[tokio::test]
async fn nobody_reads_a_message_once_the_users_file_turns_the_summarizer_off() {
    for off in [false, true] {
        let (mut handler, _store, _dir, project) = capturing().await;
        let home = tempfile::tempdir().unwrap();
        let file = home.path().join("eidnara/eidnara.jsonc");
        std::fs::create_dir(file.parent().unwrap()).unwrap();
        asks_the_file_under(&mut handler, home.path());
        let write = |off: bool| {
            let document = json!({
                "history_summarizer": { "model": "test/model", "disable": off },
                "memory": { "statement_reading": { "enabled": true, "model": "own/reader" } },
                "memory_reviewer": { "enabled": true, "model": "own/reviewer" }
            });
            std::fs::write(&file, document.to_string()).unwrap();
        };
        write(false);
        let mut binding = capture_binding(&project, "pi");
        binding.config.statement_reading.enabled = true;
        binding.config.statement_reading.model = Some("own/reader".into());
        handler.bind_route(test_route(7), binding);
        answer(&handler, "memory.capture", rule()).await;
        let first = answer(&handler, "memory.capture.next", json!({})).await;
        assert_eq!(first["model"], "own/reader", "{first}");

        write(off);
        let submission = json!({"lease": first["lease"], "model": first["model"], "output": "{}"});
        answer(&handler, "memory.capture.submit", submission).await;
        let next = answer(&handler, "memory.capture.next", json!({})).await;
        assert_eq!(
            next["state"],
            if off { "pending" } else { "work" },
            "{next}"
        );
        assert_eq!(next["model"].is_null(), off, "{next}");
    }
}

/// An offered message of the user, said at `at`.
fn said(id: &str, at: Option<i64>) -> Value {
    let mut message =
        json!({"id": id, "role": "user", "text": format!("Always deploy {id} on Mondays.")});
    if let Some(at) = at {
        message["created_at_ms"] = json!(at);
    }
    message
}

/// The state of an offer of `messages`, and how many of them the queue took or held before.
async fn offer(handler: &HandlerCore, messages: &[Value]) -> (String, usize) {
    let reply = answer(handler, "memory.capture", json!({ "messages": messages })).await;
    let taken = reply["jobs"].as_array().map_or(0, Vec::len);
    (reply["state"].as_str().unwrap().to_owned(), taken)
}

/// One evening. The user turns capture off, says something, turns it on again the next morning and goes on in the same
/// session, whose plugin offers all of it. The morning begins with the file and not with the first look behind it,
/// which comes with a message. A later change of the file passes over what was said ahead of it and leaves what is queued.
/// A change counts 20 ms behind its stamp.
#[tokio::test]
async fn what_was_said_while_capture_was_off_is_not_taken_once_it_is_on_again() {
    let (handler, store, _dir, project) = capturing().await;
    let accepted = |taken| ("accepted".to_owned(), taken);
    let a_moment = || tokio::time::sleep(Duration::from_millis(5));
    let evening = now_ms();
    let before = [said("before", Some(evening)), said("undated", None)];
    assert_eq!(offer(&handler, &before).await, accepted(2));

    handler.capture_yeses.store(0, SeqCst);
    let late = said("late", Some(evening));
    let refused = offer(&handler, std::slice::from_ref(&late)).await;
    assert_eq!(refused, ("disabled".to_owned(), 0));
    a_moment().await;

    let morning = now_ms();
    handler.capture_yeses.store(usize::MAX, SeqCst);
    handler.capture_changed_ms.store(morning, SeqCst);
    tokio::time::sleep(Duration::from_millis(40)).await;
    let in_the_tick = said("in-the-tick", Some(morning + 20));
    let first = said("first", Some(morning + 21));
    let all = [late, said("another-undated", None), in_the_tick, first];
    assert_eq!(offer(&handler, &all).await, accepted(1));

    let edited = now_ms();
    handler.capture_changed_ms.store(edited, SeqCst);
    let second = said("second", Some(morning + 22));
    assert_eq!(offer(&handler, &[second]).await, accepted(0));
    // What is passed over is not named either where the queue holds it.
    assert_eq!(offer(&handler, &before[..1]).await, accepted(0));

    let mut replies = [
        capture_ingress("reply-late", "assistant", "Use port 4321.", 1),
        capture_ingress("reply-first", "assistant", "Use port 8765.", 2),
    ];
    replies[0].ck.meta.created_at_ms = Some(evening);
    replies[1].ck.meta.created_at_ms = Some(morning + 21);
    let request = capture_transform_request(&replies);
    let pi = capture_binding(&project, "pi");
    let checkpointed = handler
        .checkpoint_transform_sources(Arc::clone(&store), &pi, &request, 2)
        .await;
    assert_eq!(checkpointed, 0);
    let reserve = metered_decode::unbounded_reserve();
    let again = handler.capture_checkpoint(Arc::clone(&store), &pi, &request, 2, &reserve);
    assert!(
        again.is_none(),
        "what was passed over is not looked at again"
    );
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!(status.pending, 3);

    // A reply behind the change is taken, so what is passed over is told by its time.
    let mut reply = [capture_ingress(
        "reply-behind",
        "assistant",
        "Use port 2468.",
        1,
    )];
    reply[0].ck.meta.created_at_ms = Some(edited + 21);
    tokio::time::sleep(Duration::from_millis(40)).await;
    let request = capture_transform_request(&reply);
    let checkpointed = handler
        .checkpoint_transform_sources(Arc::clone(&store), &pi, &request, 1)
        .await;
    assert_eq!(checkpointed, 1);
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!(status.pending, 4);
    // Its row holds that time, as a row of the capture request does.
    let jobs = store.pending_memory_captures(&capture_key(&project), "pi", now_ms());
    let jobs = jobs.unwrap();
    let behind = jobs
        .iter()
        .find(|job| job.text == "Use port 2468.")
        .unwrap();
    assert_eq!(behind.said_at_ms, Some(edited + 21));
}

/// The directory of the configuration goes up from `up`, which goes away. The file is edited while it is away, and `up`
/// comes back without a mark on the file. Rejects a daemon that reads from the edit on: what was said between the edit
/// and the look that found the file again was said while nobody could know what the user wants.
#[tokio::test]
async fn what_was_said_while_the_directory_was_away_is_not_taken_once_it_is_back() {
    let (mut handler, _store, _dir, _project) = capturing().await;
    let home = tempfile::tempdir().unwrap();
    let up = home.path().join("up");
    std::fs::create_dir(&up).unwrap();
    let file = home.path().join("cfg/eidnara/eidnara.jsonc");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    let named = r#"{"history_summarizer":{"model":"test/model"}}"#;
    std::fs::write(&file, named).unwrap();
    asks_the_file_under(&mut handler, &up.join("../cfg"));
    let accepted = |taken| ("accepted".to_owned(), taken);
    let a_moment = || tokio::time::sleep(Duration::from_millis(40));

    std::fs::remove_dir(&up).unwrap();
    let first = [said("first", Some(now_ms()))];
    assert_eq!(offer(&handler, &first).await, ("disabled".to_owned(), 0));
    a_moment().await;
    std::fs::write(&file, format!("{named}\n")).unwrap();
    a_moment().await;
    let away = said("away", Some(now_ms()));
    a_moment().await;

    std::fs::create_dir(&up).unwrap();
    assert_eq!(
        offer(&handler, std::slice::from_ref(&away)).await,
        accepted(0)
    );
    a_moment().await;
    let behind = said("behind", Some(now_ms() + 1_100));
    assert_eq!(offer(&handler, &[away, behind]).await, accepted(1));
}

/// The directory of the configuration goes up from `real`, which is there from first to last. The file says no and is
/// then edited to say yes. Under such a path the yes begins with the look that finds it, whether or not the directory was
/// ever away (Section 7.9 of `docs/host-wire-protocol.md`). Rejects a daemon that counts the look only where a look has
/// seen the directory away, and reads from the edit on otherwise. The edit comes a moment behind the no, since a stamp that
/// is no later than the no counts the look for every path. On a file system that keeps whole seconds alone the second
/// that the stamp gains covers the message too.
#[tokio::test]
async fn a_yes_under_a_path_that_goes_up_begins_with_the_look_that_finds_it() {
    let (mut handler, _store, _dir, _project) = capturing().await;
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir(home.path().join("real")).unwrap();
    let file = home.path().join("cfg/eidnara/eidnara.jsonc");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, r#"{"memory":{"auto_capture":false}}"#).unwrap();
    asks_the_file_under(&mut handler, &home.path().join("real/../cfg"));
    let accepted = |taken| ("accepted".to_owned(), taken);
    let a_moment = || tokio::time::sleep(Duration::from_millis(40));

    let first = [said("first", Some(now_ms()))];
    assert_eq!(offer(&handler, &first).await, ("disabled".to_owned(), 0));
    a_moment().await;
    std::fs::write(&file, r#"{"history_summarizer":{"model":"test/model"}}"#).unwrap();
    a_moment().await;
    let edited = said("edited", Some(now_ms()));
    a_moment().await;

    assert_eq!(
        offer(&handler, std::slice::from_ref(&edited)).await,
        accepted(0)
    );
    a_moment().await;
    let behind = said("behind", Some(now_ms() + 1_100));
    assert_eq!(offer(&handler, &[edited, behind]).await, accepted(1));
}

/// The directory of the configuration goes up from `real`, and no look met a no. What was said ahead of the last change of
/// the file is passed over there as under every other path. Rejects a daemon that knows no change under such a path.
#[tokio::test]
async fn a_yes_under_a_path_that_goes_up_passes_over_what_was_said_ahead_of_the_files_change() {
    use std::os::unix::fs::MetadataExt as _;
    let (mut handler, _store, _dir, _project) = capturing().await;
    let home = tempfile::tempdir().unwrap();
    std::fs::create_dir(home.path().join("real")).unwrap();
    let file = home.path().join("cfg/eidnara/eidnara.jsonc");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, r#"{"history_summarizer":{"model":"test/model"}}"#).unwrap();
    let stamp = std::fs::metadata(&file).unwrap();
    let changed = stamp.ctime() * 1_000 + stamp.ctime_nsec() / 1_000_000;
    asks_the_file_under(&mut handler, &home.path().join("real/../cfg"));
    let messages = [
        said("ahead", Some(changed - 1)),
        said("behind", Some(changed + 1_100)),
    ];
    let accepted = |taken| ("accepted".to_owned(), taken);
    assert_eq!(offer(&handler, &messages[..1]).await, accepted(0));
    assert_eq!(offer(&handler, &messages).await, accepted(1));
}

/// A file that says yes and is older than the no, as one that a disk brought back into its place. Nobody knows when that
/// was, so the time of the look that found it stands, for this session and for each later one: the first message of a new
/// session comes ahead of that session's own first look.
#[tokio::test]
async fn a_yes_older_than_the_no_counts_from_the_look_that_found_it() {
    let (handler, _store, _dir, project) = capturing().await;
    let a_moment = || tokio::time::sleep(Duration::from_millis(5));
    handler.capture_yeses.store(0, SeqCst);
    let late = said("late", Some(now_ms()));
    offer(&handler, std::slice::from_ref(&late)).await;
    a_moment().await;

    handler.capture_yeses.store(usize::MAX, SeqCst);
    handler.capture_changed_ms.store(1_000, SeqCst);
    let accepted = |taken| ("accepted".to_owned(), taken);
    assert_eq!(
        offer(&handler, std::slice::from_ref(&late)).await,
        accepted(0)
    );
    a_moment().await;
    let next = said("next", Some(now_ms()));
    a_moment().await;
    assert_eq!(offer(&handler, &[late.clone(), next]).await, accepted(1));

    let another = SessionBinding {
        session: "another".into(),
        ..capture_binding(&project, "pi")
    };
    handler.bind_route(test_route(7), another);
    let messages = [late, said("first-of-another", Some(now_ms()))];
    let request =
        json!({"method": "memory.capture", "session_id": "another", "messages": messages});
    let reply = tool_body(handler.handle_memory_capture(test_route(7), &request).await);
    assert_eq!(reply["jobs"].as_array().map(Vec::len), Some(1), "{reply}");
}

/// Capture that comes on again behind a no is told with each answer until a harness says that its user saw it. A harness
/// that told of an earlier time settles nothing of a later one, a restart of the daemon keeps what is untold, and capture
/// that was never off tells nothing.
#[tokio::test]
async fn capture_that_came_on_again_is_told_until_a_harness_says_that_the_user_saw_it() {
    use crate::config::{CaptureModels, CaptureSetting, Changed};
    use crate::memory_capture::switch::{CaptureSwitch, CaptureWord};

    let (handler, _store, _dir, _project) = capturing().await;
    let came_on = async || {
        let messages = json!({"messages": [said("m1", Some(now_ms()))]});
        let reply = answer(&handler, "memory.capture", messages).await;
        assert_eq!(reply["state"], "accepted", "{reply}");
        reply.get("came_on_ms").map(|at| at.as_i64().unwrap())
    };
    let told = async |at: i64| {
        let reply = answer(&handler, "memory.capture", json!({"told_ms": at})).await;
        assert_eq!(reply, json!({"state": "accepted", "jobs": []}));
    };
    assert_eq!(came_on().await, None);

    let mut last = None;
    for _ in 0..2 {
        handler.capture_yeses.store(0, SeqCst);
        assert_eq!(offer(&handler, &[said("m1", None)]).await.0, "disabled");
        tokio::time::sleep(Duration::from_millis(5)).await;
        handler.capture_yeses.store(usize::MAX, SeqCst);
        let at = came_on().await;
        assert!(at > last, "{at:?} {last:?}");
        told(last.unwrap_or(1)).await;
        assert_eq!(came_on().await, at);

        let anew = CaptureSwitch::new(Arc::clone(&handler.store));
        let word = anew.look(|| {
            Some(CaptureSetting::Yes {
                in_jsonc: true,
                changed: Changed::NEVER,
                models: CaptureModels::Any,
            })
        });
        let CaptureWord::Yes { read_from, .. } = word else {
            panic!("{word:?}");
        };
        assert_eq!(read_from.untold_since(), at);

        told(at.unwrap()).await;
        assert_eq!(came_on().await, None);
        last = at;
    }
    for wrong in [
        json!({"told_ms": "1"}),
        json!({"told_ms": 1, "messages": [said("m1", None)]}),
    ] {
        let mut request = json!({"method": "memory.capture", "session_id": "ses"});
        let fields = wrong.as_object().unwrap().clone();
        request.as_object_mut().unwrap().extend(fields);
        let refused = handler.handle_memory_capture(test_route(7), &request).await;
        assert!(
            matches!(refused, PreparedOutcome::Error { ref code, .. } if code == "invalid_params"),
            "{wrong}: {refused:?}"
        );
    }
}

/// Returns once every job that `handler` has started is over.
pub(super) async fn settled(handler: &HandlerCore) {
    handler.tasks.close();
    tokio::time::timeout(Duration::from_secs(10), handler.tasks.wait())
        .await
        .unwrap();
    handler.tasks.reopen();
}

/// Has the looks of `handler` at the user's file go without an answer while the switch that this gives says so.
pub(super) fn holds_the_file(handler: &mut Handler) -> Arc<std::sync::atomic::AtomicBool> {
    let holds = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    let (file, is_held) = (core.capture_consent.clone(), Arc::clone(&holds));
    core.capture_consent = crate::memory_capture::UserConsent::of(move || {
        if is_held.load(SeqCst) {
            return crate::memory_capture::switch::CaptureWord::Unanswered;
        }
        file.word()
    });
    holds
}

/// A session that is opened with capture off offers nothing, so its passes have the user's file looked at: also right
/// behind a yes that another session has found, and behind a look that the file did not answer. A no does for a minute,
/// and no pass writes the row of its session for it. What was said until then is read in no session, also in one that was
/// open all the time and asked nothing.
#[tokio::test]
async fn a_pass_of_a_session_that_was_opened_with_capture_off_shows_that_it_is_off() {
    let (mut handler, store, _dir, project) = capturing().await;
    let holds = holds_the_file(&mut handler);
    let ahead = said("ahead", Some(now_ms()));
    assert_eq!(offer(&handler, &[ahead]).await, ("accepted".to_owned(), 1));
    let off = SessionBinding {
        config: default_test_config(),
        ..capture_binding(&project, "pi")
    };
    assert!(!crate::memory_capture::capture_enabled(&off));
    handler.bind_route(test_route(7), off);
    handler.capture_yeses.store(0, SeqCst);
    let pass = async || {
        let prompt = capture_ingress("m1", "user", "Use port 4321.", 1);
        let request = request_with_usage(vec![prompt], 1_000, 200_000);
        let passed = handler
            .handle_transform_applied_for_test(test_route(7), request)
            .await;
        assert!(matches!(passed, PreparedOutcome::Response(_)), "{passed:?}");
        settled(&handler).await;
        store.capture_mark().unwrap()
    };
    let late = said("late", Some(now_ms()));
    holds.store(true, SeqCst);
    assert_eq!(pass().await, memory_store::CaptureMark::default());
    holds.store(false, SeqCst);
    let seen = pass().await;
    assert!(seen.off_ms.is_some(), "{seen:?}");
    assert_eq!(pass().await, seen, "the next pass is no minute later");

    handler.bind_route(test_route(7), capture_binding(&project, "pi"));
    handler.capture_yeses.store(usize::MAX, SeqCst);
    assert_eq!(offer(&handler, &[late]).await, ("accepted".to_owned(), 0));
}

/// The daemon is started anew while capture is off. The mark is in the store, so the new one passes over what was said as
/// the old one would have.
#[tokio::test]
async fn a_daemon_that_starts_anew_knows_that_capture_was_off() {
    let mark = memory_store::CaptureMark::default();
    let asked = now_ms();
    for (kept, changed_ms, taken) in [
        (mark, asked, 1),
        (
            memory_store::CaptureMark {
                off_ms: Some(asked + 5),
                ..mark
            },
            1_000,
            0,
        ),
        (
            memory_store::CaptureMark {
                off_ms: Some(asked - 5),
                ..mark
            },
            asked,
            1,
        ),
        (
            memory_store::CaptureMark {
                on_since_ms: Some(asked),
                ..mark
            },
            1_000,
            1,
        ),
    ] {
        let (handler, store, _dir, _project) = capturing().await;
        store.keep_capture_mark(kept).unwrap();
        handler.capture_changed_ms.store(changed_ms, SeqCst);
        let messages = [said("ahead", Some(asked)), said("behind", Some(asked + 21))];
        tokio::time::sleep(Duration::from_millis(60)).await;
        let reply = offer(&handler, &messages).await;
        assert_eq!(
            reply,
            ("accepted".to_owned(), taken),
            "{kept:?} {changed_ms}"
        );
    }
}

/// A file system that holds the look at the user's file. The question goes without an answer and leaves nothing behind it,
/// the message stays with its harness, and it is taken at the next offer, but where the file was changed behind it.
#[tokio::test]
async fn a_slow_disk_costs_no_message() {
    for (is_changed, taken) in [(false, 1), (true, 0)] {
        let (mut handler, store, _dir, _project) = capturing().await;
        let holds = holds_the_file(&mut handler);
        handler.capture_changed_ms.store(1_000, SeqCst);
        let early = [said("early", Some(now_ms()))];
        holds.store(true, SeqCst);
        assert_eq!(offer(&handler, &early).await, ("disabled".to_owned(), 0));
        let mark = store.capture_mark().unwrap();
        assert_eq!(mark, memory_store::CaptureMark::default());
        tokio::time::sleep(Duration::from_millis(5)).await;
        if is_changed {
            handler.capture_changed_ms.store(now_ms(), SeqCst);
        }
        holds.store(false, SeqCst);
        let reply = offer(&handler, &early).await;
        assert_eq!(reply, ("accepted".to_owned(), taken), "{is_changed}");
    }
}

/// The file says no as the daemon opens its store, and nobody asks for anything: no pass, no call of capture, and no review
/// of sessions, whose pass is a look. The mark holds the no all the same. The open goes on while the file gives no answer.
#[tokio::test]
async fn a_no_at_the_stores_open_is_in_the_mark() {
    let state = Arc::new(ProducerState::default());
    let factory = Arc::new(TestProducerFactory { state });
    let mut handler = Handler::with_producer_factory_and_config(factory, default_test_config());
    handler.capture_yeses.store(0, SeqCst);
    let (begins, begun) = std::sync::mpsc::channel();
    let (lets_go, let_go) = std::sync::mpsc::channel::<()>();
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    let (file, let_go) = (core.capture_consent.clone(), Mutex::new(let_go));
    core.capture_consent = crate::memory_capture::UserConsent::of(move || {
        begins.send(()).unwrap();
        // An open that waits for the look ends as a failure and does not hang.
        let _ = let_go.lock().unwrap().recv_timeout(Duration::from_secs(20));
        file.word()
    });
    let data = tempfile::tempdir().unwrap();
    let opened_at = now_ms();
    let descriptor = dev_descriptor_at(data.path().to_str().unwrap());
    let StorageBackend::Sqlite { path } = &descriptor.backend else {
        panic!("the test's descriptor is SQLite's");
    };
    let root = kernel_routes::kernel_root_for(path);
    let another = kernel::KernelStore::open(&root).unwrap();
    handler.begin_store_open(descriptor).unwrap();
    let until = Instant::now() + Duration::from_secs(10);
    while begun.try_recv().is_err() {
        assert!(Instant::now() < until, "the look waits for the Kernel");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    drop(another);
    while handler.kernel.state() != kernel_routes::KernelState::Ready {
        assert!(Instant::now() < until, "the open waits for the look");
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let store = handler.store().unwrap();
    assert_eq!(store.capture_mark().unwrap().off_ms, None);

    lets_go.send(()).unwrap();
    let until = Instant::now() + Duration::from_secs(10);
    let off = loop {
        if let Some(off) = store.capture_mark().unwrap().off_ms {
            break off;
        }
        assert!(Instant::now() < until, "no look as the store opened");
        tokio::time::sleep(Duration::from_millis(5)).await;
    };
    assert!(opened_at <= off, "{opened_at} {off}");
}

/// A yes behind a no settles a time, and nobody has told it. The file is changed again: each answer has the settled time
/// still, and a harness that says that it told that time ends it.
#[tokio::test]
async fn a_later_change_of_the_file_moves_no_settled_time() {
    let (handler, store, _dir, _project) = capturing().await;
    let ask = async |fields: Value| answer(&handler, "memory.capture", fields).await;
    let nothing_new = json!({"messages": [said("m1", Some(1))]});
    let no = memory_store::CaptureMark {
        off_ms: Some(500),
        off_by_jsonc: true,
        ..Default::default()
    };
    store.keep_capture_mark(no).unwrap();
    for changed in [1_000, 3_020] {
        handler.capture_changed_ms.store(changed, SeqCst);
        assert_eq!(ask(nothing_new.clone()).await["came_on_ms"], 1_020);
    }
    ask(json!({"told_ms": 1_020})).await;
    assert_eq!(ask(nothing_new).await.get("came_on_ms"), None);
}

/// Behind a no, a yes whose file has a stamp ahead of the clock settles a time no later than its look. What is said up to
/// the change of the file is passed over all the same.
#[tokio::test]
async fn a_stamp_ahead_of_the_clock_settles_no_time_behind_the_look() {
    let (handler, _store, _dir, _project) = capturing().await;
    handler.capture_yeses.store(0, SeqCst);
    assert_eq!(offer(&handler, &[said("m1", None)]).await.0, "disabled");
    let floor = now_ms() + 60_020;
    handler.capture_yeses.store(usize::MAX, SeqCst);
    handler.capture_changed_ms.store(floor - 20, SeqCst);
    let messages = json!({"messages": [said("at-the-floor", Some(floor))]});
    let reply = answer(&handler, "memory.capture", messages).await;
    assert_eq!(reply["jobs"], json!([]), "{reply}");
    assert!(reply["came_on_ms"].as_i64().unwrap() <= now_ms(), "{reply}");
    let behind = said("behind", Some(floor + 1));
    assert_eq!(offer(&handler, &[behind]).await, ("accepted".to_owned(), 1));
}

/// No look met a no, and the file was changed. One request holds a message from ahead of the change and one that gives no
/// time, and the second alone is taken. No answer tells that capture came on again.
#[tokio::test]
async fn a_change_of_the_file_passes_over_no_message_without_a_time() {
    let (handler, store, _dir, project) = capturing().await;
    let changed = now_ms();
    handler.capture_changed_ms.store(changed, SeqCst);
    let messages = json!({"messages": [said("ahead", Some(changed - 1)), said("undated", None)]});
    let reply = answer(&handler, "memory.capture", messages).await;
    assert_eq!(reply["jobs"].as_array().map(Vec::len), Some(1), "{reply}");
    assert_eq!(reply.get("came_on_ms"), None, "{reply}");
    let queued = store.pending_memory_captures(&capture_key(&project), "pi", i64::MAX);
    let queued: Vec<_> = (queued.unwrap().into_iter())
        .map(|job| job.message_id)
        .collect();
    assert_eq!(queued, ["undated"]);
}

/// No look met a no. The user puts a link in the place of the directory of their file, and the file that it leads to is
/// older than a message that was said ahead of the link.
#[tokio::test]
async fn a_link_on_the_way_to_the_file_passes_over_what_was_said_ahead_of_it() {
    use std::os::unix::fs::{MetadataExt as _, symlink};
    let (mut handler, _store, _dir, _project) = capturing().await;
    let home = tempfile::tempdir().unwrap();
    let elsewhere = home.path().join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    std::fs::write(elsewhere.join("eidnara.jsonc"), "{}").unwrap();
    let stamped = |path: &Path| {
        let stamp = std::fs::symlink_metadata(path).unwrap();
        stamp.ctime() * 1_000 + stamp.ctime_nsec() / 1_000_000
    };
    tokio::time::sleep(Duration::from_millis(60)).await;
    let link = home.path().join("eidnara");
    symlink(&elsewhere, &link).unwrap();
    let linked = stamped(&link);
    let ahead = linked - 1;
    assert!(stamped(&elsewhere.join("eidnara.jsonc")) + 20 < ahead);
    asks_the_file_under(&mut handler, home.path());
    let messages = [
        said("ahead", Some(ahead)),
        said("behind", Some(linked + 1_100)),
    ];
    let accepted = |taken| ("accepted".to_owned(), taken);
    assert_eq!(offer(&handler, &messages[..1]).await, accepted(0));
    assert_eq!(offer(&handler, &messages).await, accepted(1));
}

/// What the queue holds was taken in under a yes, so a later change of the file takes nothing out of it, and it is handed
/// out once.
#[tokio::test]
async fn the_queue_is_read_behind_an_edit() {
    let (handler, _store, _dir, _project) = capturing().await;
    let at = now_ms();
    let messages = [said("taken", Some(at))];
    let accepted = |taken| ("accepted".to_owned(), taken);
    assert_eq!(offer(&handler, &messages).await, accepted(1));

    handler.capture_changed_ms.store(at, SeqCst);
    assert_eq!(offer(&handler, &messages).await, accepted(0));
    let work = answer(&handler, "memory.capture.next", json!({})).await;
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let messages = prompt["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 1, "{prompt}");
    assert!(
        messages[0].to_string().contains("deploy taken on"),
        "{prompt}"
    );
    let decision = json!({"message_id": messages[0]["id"], "memories": []});
    let output = json!({"version": 1, "decisions": [decision]}).to_string();
    let submission = json!({"lease": work["lease"], "model": work["model"], "output": output});
    answer(&handler, "memory.capture.submit", submission).await;
    let again = answer(&handler, "memory.capture.next", json!({})).await;
    assert_eq!(again["state"], "ready", "{again}");
}

/// The user edits the file and asks the status whether it took, ahead of the next message. No other look comes in between.
#[tokio::test]
async fn a_status_tells_a_change_of_the_users_file_ahead_of_the_next_message() {
    let (handler, _store, _dir, _project) = capturing().await;
    let offered = answer(&handler, "memory.capture", rule()).await;
    assert_eq!(offered["state"], "accepted", "{offered}");
    for (yeses, says) in [(usize::MAX, "on"), (0, "off"), (usize::MAX, "on")] {
        handler.capture_yeses.store(yeses, SeqCst);
        let request = json!({"method": "session.status", "session_id": "ses", "looks": true});
        let status = handler.dispatch_value_for_test(test_route(7), request);
        let status = tool_body(status.await);
        assert_eq!(status["capture"], says, "{yeses}");
    }
}

/// Nothing is taken of a deleted session while the daemon knows its id, so a status that the user asks for says that in a
/// harness that has it open still, also where the user's file gives no answer. It is off where the file says no, and says
/// nothing where the session has other keys than the daemon's or the store lost the word, as of any session. A status
/// without a look says nothing of it. Once the daemon knows the id no more it calls capture on. Fails for a status that
/// goes by the user's file alone, and for one that asks for the deletion ahead of the file or the keys.
#[tokio::test]
async fn a_status_of_a_deleted_session_does_not_call_capture_on() {
    let (handler, store, _dir, project) = capturing().await;
    let ask = async |request: Value| {
        tool_body(
            handler
                .dispatch_value_for_test(test_route(7), request)
                .await,
        )
    };
    let status = json!({"method": "session.status", "session_id": "ses", "looks": true});
    assert_eq!(ask(status.clone()).await["capture"], "on");
    ask(json!({"method": "session.delete", "session_id": "ses"})).await;
    assert_eq!(ask(status.clone()).await["capture"], "deleted");
    let without_a_look = json!({"method": "session.status", "session_id": "ses"});
    assert_eq!(ask(without_a_look).await.get("capture"), None);
    use crate::memory_capture::switch::CaptureWord;
    let binding = capture_binding(&project, "pi");
    let mut other_keys = capture_binding(&project, "pi");
    other_keys.config.keep_text_from_models();
    other_keys.config.session_keys.held = true;
    let says = async |word: CaptureWord, binding: &SessionBinding| {
        handler.capture_says(Some(word), &store, binding).await
    };
    let yes = handler.capture_consent.word();
    let no = CaptureWord::No { unread: false };
    assert_eq!(
        says(CaptureWord::Unanswered, &binding).await,
        Some("deleted")
    );
    assert_eq!(says(CaptureWord::Failed, &binding).await, None);
    assert_eq!(says(no, &binding).await, Some("off"));
    assert_eq!(says(yes.clone(), &binding).await, Some("deleted"));
    assert_eq!(says(yes, &other_keys).await, None);
    forget_the_deletions(&handler);
    assert_eq!(
        says(CaptureWord::Unanswered, &binding).await,
        Some("unanswered")
    );
    assert_eq!(ask(status.clone()).await["capture"], "on");
    ask(json!({"method": "session.delete", "session_id": "ses"})).await;
    handler.capture_yeses.store(0, SeqCst);
    assert_eq!(ask(status).await["capture"], "off");
}

/// The store lets a deletion's mark go behind 30 days. A daemon that has run since goes on taking nothing of the session,
/// with a time or without one, and its status goes on saying so. Once it knows the id no more, both are taken. Fails for a
/// daemon that keeps a dated message out by the store's mark alone.
#[tokio::test]
async fn a_daemon_that_outlasts_the_mark_keeps_the_deleted_session_out() {
    let (handler, store, _dir, project) = capturing().await;
    let ask = async |method: &str| {
        let request = json!({"method": method, "session_id": "ses", "looks": true});
        let answer = handler.dispatch_value_for_test(test_route(7), request);
        tool_body(answer.await)
    };
    assert_eq!(ask("session.delete").await["ok"], true);
    let (day, minute) = (86_400_000, 60_000);
    let later = now_ms() + 31 * day;
    for at in [later, later + 90 * minute] {
        store.sweep_memory_captures(at).unwrap();
    }
    let marked = store.session_deleted_at("ses", &[capture_key(&project)]);
    assert_eq!(marked.unwrap(), None);
    let messages = [said("dated", Some(now_ms() + 1)), said("undated", None)];
    assert_eq!(offer(&handler, &messages).await, ("accepted".to_owned(), 0));
    assert_eq!(ask("session.status").await["capture"], "deleted");
    forget_the_deletions(&handler);
    assert_eq!(offer(&handler, &messages).await, ("accepted".to_owned(), 2));
    assert_eq!(ask("session.status").await["capture"], "on");
}

/// A deletion took a message in one folder, and a pass of another one holds that message with a new one behind it. The new
/// one alone is queued, and no later pass asks for either again. The user's word in the first folder opens both for the
/// next pass of the second. Fails for a pass that ends at the taken message, and for a word that leaves what the passes of
/// another folder count as taken.
#[tokio::test]
async fn a_pass_elsewhere_goes_on_behind_a_taken_message_and_offers_it_again_behind_the_word() {
    let (handler, store, dir, project) = capturing().await;
    let other = dir.path().join("other-project");
    std::fs::create_dir_all(&other).unwrap();
    let pass = async |root: &Path, ids: &[&str]| {
        let reply = (ids.iter()).map(|id| capture_ingress(id, "assistant", "Use port 4321.", 1));
        let request = capture_transform_request(&reply.collect::<Vec<_>>());
        let binding = capture_binding(root, "pi");
        handler
            .checkpoint_transform_sources(Arc::clone(&store), &binding, &request, 2)
            .await
    };
    assert_eq!(pass(&project, &["m1"]).await, 1);
    let delete = json!({"method": "session.delete", "session_id": "ses"});
    let deleted = handler.dispatch_value_for_test(test_route(7), delete).await;
    assert_eq!(tool_body(deleted)["ok"], true);
    assert_eq!(pass(&other, &["m1", "m2"]).await, 2);
    assert_eq!(queued_messages(&store), ["m2"]);
    assert_eq!(pass(&other, &["m1", "m2"]).await, 0);
    let word = answer(&handler, "memory.capture.return", json!({})).await;
    assert_eq!(word["state"], "returned");
    assert_eq!(pass(&other, &["m1", "m2"]).await, 2);
    assert_eq!(queued_messages(&store), ["m2", "m1"]);
}

/// Empties the daemon's list of deleted sessions, as a restart does and as 4,096 later deletions do for one.
pub(super) fn forget_the_deletions(handler: &Handler) {
    *handler.capture_commit_gate.lock().unwrap() = Default::default();
}

/// A harness asks the status for its own purposes too, some of them each second. No look at the user's file comes with that,
/// and nothing is written: the status goes by the last no, and says nothing of a yes.
#[tokio::test]
async fn a_status_that_the_user_did_not_ask_for_looks_at_no_file() {
    let (handler, store, _dir, _project) = capturing().await;
    let says = async |looks: Option<bool>| {
        let mut request = json!({"method": "session.status", "session_id": "ses"});
        if let Some(looks) = looks {
            request["looks"] = json!(looks);
        }
        let status = handler.dispatch_value_for_test(test_route(7), request);
        tool_body(status.await).get("capture").cloned()
    };
    handler.capture_yeses.store(0, SeqCst);
    let version = || store.capture_mark().unwrap();
    let before = version();
    for looks in [None, Some(false)] {
        assert_eq!(says(looks).await, None, "{looks:?}");
        assert_eq!(version(), before, "{looks:?}");
    }
    assert_eq!(says(Some(true)).await, Some(json!("off")));
    let no = version();
    assert_ne!(no, before);
    handler.capture_yeses.store(usize::MAX, SeqCst);
    assert_eq!(says(None).await, Some(json!("off")));
    assert_eq!(version(), no);
}

/// The status calls capture on where the user's file has just said so. It says of a file that gave no answer that it gave
/// none, and nothing where the store lost the word or where the session has another key than the daemon. Where the project's
/// file turned capture off as the session was bound, it is off whatever the look found.
#[tokio::test]
async fn a_status_calls_capture_on_only_where_the_users_file_has_just_said_so() {
    use crate::memory_capture::switch::CaptureWord;
    let (handler, store, _dir, project) = capturing().await;
    let yes = handler.capture_consent.word();
    assert!(yes.is_yes());
    for (looked, with_our_key, with_another) in [
        (Some(yes), Some("on"), None),
        (Some(CaptureWord::Unanswered), Some("unanswered"), None),
        (Some(CaptureWord::Failed), None, None),
        (
            Some(CaptureWord::No { unread: false }),
            Some("off"),
            Some("off"),
        ),
        (None, None, None),
    ] {
        let mut binding = capture_binding(&project, "pi");
        let says = handler.capture_says(looked.clone(), &store, &binding).await;
        assert_eq!(says, with_our_key, "{looked:?}");
        // As a bind holds a session for its keys, and as the project's file turns capture off for one.
        binding.config.keep_text_from_models();
        for (held, says) in [(true, with_another), (false, Some("off"))] {
            binding.config.session_keys.held = held;
            let said = handler.capture_says(looked.clone(), &store, &binding).await;
            assert_eq!(said, says, "{looked:?}, held: {held}");
        }
    }
}

/// The mark is the user's, so a store that does not give or take it is told as that, and not as the user's no. Nothing is
/// taken meanwhile. A no is one all the same, and it counts once the store is well again.
#[tokio::test]
async fn a_store_that_does_not_keep_the_mark_is_no_wish_of_the_users() {
    let (handler, store, _dir, project) = capturing().await;
    let queued = || {
        store
            .memory_capture_status(&capture_key(&project))
            .unwrap()
            .pending
    };
    let refuses = "CREATE TRIGGER refuses BEFORE INSERT ON cache_state
                   BEGIN SELECT RAISE(ABORT,'full'); END;
                   CREATE TRIGGER refuses_too BEFORE UPDATE ON cache_state
                   BEGIN SELECT RAISE(ABORT,'full'); END";
    let takes = "DROP TRIGGER refuses; DROP TRIGGER refuses_too";
    let late = said("late", Some(now_ms()));

    store.execute_tag_sql_for_test(refuses).unwrap();
    handler.capture_yeses.store(0, SeqCst);
    let refused = answer(&handler, "memory.capture", json!({"messages": [late]})).await;
    assert_eq!(refused, json!({"state": "disabled"}));
    handler.capture_yeses.store(usize::MAX, SeqCst);
    let failed = answer(&handler, "memory.capture", json!({"messages": [late]})).await;
    assert_eq!(failed, json!({"state": "store_failed", "accepted": []}));
    let next = answer(&handler, "memory.capture.next", json!({})).await;
    assert_eq!(next, json!({"state": "store_failed"}));
    assert_eq!(queued(), 0);

    store.execute_tag_sql_for_test(takes).unwrap();
    assert_eq!(offer(&handler, &[late]).await, ("accepted".to_owned(), 0));
    tokio::time::sleep(Duration::from_millis(5)).await;
    let first = said("first", Some(now_ms()));
    assert_eq!(offer(&handler, &[first]).await, ("accepted".to_owned(), 1));
}

/// A session that was deleted stays open and goes on, so its passes hold what its agent said. Nothing of that with no time
/// waits for a model while the daemon knows of the deletion. Another session, and what is new of one that comes back once
/// the daemon knows of none, are captured. What the deletion took stays out then too.
#[tokio::test]
async fn a_pass_of_a_deleted_session_stores_nothing_for_capture() {
    let (handler, store, _dir, project) = capturing().await;
    let reply = [capture_ingress("m1", "assistant", "Use port 4321.", 1)];
    let request = capture_transform_request(&reply);
    let pass = async |session: &str| {
        let binding = SessionBinding {
            session: session.to_owned(),
            ..capture_binding(&project, "pi")
        };
        handler
            .checkpoint_transform_sources(Arc::clone(&store), &binding, &request, 1)
            .await
    };
    let pending = || {
        let status = store.memory_capture_status(&capture_key(&project));
        status.unwrap().pending
    };
    assert_eq!((pass("ses").await, pending()), (1, 1));
    let delete = json!({"method": "session.delete", "session_id": "ses"});
    let deleted = handler.dispatch_value_for_test(test_route(7), delete).await;
    assert_eq!(tool_body(deleted)["ok"], true);
    for _ in 0..2 {
        assert_eq!((pass("ses").await, pending()), (0, 0));
    }
    assert_eq!((pass("another").await, pending()), (1, 1));
    forget_the_deletions(&handler);
    assert_eq!(
        (pass("ses").await, pending()),
        (1, 1),
        "handed over, and not taken"
    );
    let binding = capture_binding(&project, "pi");
    let reply = [capture_ingress("m2", "assistant", "Use port 4321.", 1)];
    let request = capture_transform_request(&reply);
    let pass = handler.checkpoint_transform_sources(Arc::clone(&store), &binding, &request, 1);
    assert_eq!((pass.await, pending()), (1, 2));
}

/// The passes behind a delete hold what the agent said ahead of it, what it said at that very time, what bears no time and
/// what it said behind it. None is queued while the daemon knows the id, and none counts as taken. Once it knows the id no
/// more, a pass queues the last two, and the first two stay out by their times and count as taken. A restart leaves nothing
/// of what was counted, and they stay out all the same. Fails for a checkpoint that goes by the times alone, for one that
/// counts as taken what the id keeps out, and for one that asks the store of known deletions alone.
#[tokio::test]
async fn a_pass_behind_a_delete_stores_nothing_until_the_daemon_forgets_it() {
    let (handler, store, _dir, project) = capturing().await;
    let binding = capture_binding(&project, "pi");
    let delete = json!({"method": "session.delete", "session_id": "ses"});
    let deleted = handler.dispatch_value_for_test(test_route(7), delete).await;
    assert_eq!(tool_body(deleted)["ok"], true);
    let key = capture_key(&project);
    let marked = store.session_deleted_at("ses", std::slice::from_ref(&key));
    let marked = marked.unwrap().unwrap();
    let times = [Some(marked - 1), Some(marked), None, Some(marked + 1)];
    let reply = ["ahead", "at", "undated", "later"].map(|id| {
        let text = format!("Deploy {id} on Mondays.");
        capture_ingress(id, "assistant", &text, 1)
    });
    let mut reply = Vec::from(reply);
    for (message, time) in reply.iter_mut().zip(times) {
        message.ck.meta.created_at_ms = time;
    }
    let request = capture_transform_request(&reply);
    let pass = || handler.checkpoint_transform_sources(Arc::clone(&store), &binding, &request, 4);
    let waiting = || {
        let waiting = store.pending_memory_captures(&key, "pi", now_ms()).unwrap();
        let ids = waiting.into_iter().map(|job| job.message_id);
        ids.collect::<Vec<_>>()
    };
    let memo_len = || (handler.capture_memo.lock().unwrap()).session_len(&key, "ses");
    for _ in 0..2 {
        pass().await;
        assert_eq!(waiting(), [""; 0]);
        assert_eq!(memo_len(), 0);
    }
    forget_the_deletions(&handler);
    let of_the_project = std::collections::BTreeSet::from([key.clone()]);
    for _ in 0..2 {
        pass().await;
        assert_eq!(waiting(), ["undated", "later"]);
        assert_eq!(memo_len(), 4);
        (handler.capture_memo.lock().unwrap()).remove_session("ses", &of_the_project);
    }
}

/// The user's word opens a deleted session to capture at once, to a pass as to a hand-in, and the status says so. What a
/// pass had counted as taken for its time, behind what stands for a restart, is offered by the next pass and queued. Fails
/// for a word that leaves the count of an earlier pass, and for one that ends the mark or the daemon's list alone.
#[tokio::test]
async fn a_pass_behind_the_users_word_stores_what_its_agent_said_ahead_of_the_delete() {
    for restarts in [true, false] {
        let (handler, store, _dir, project) = capturing().await;
        let binding = capture_binding(&project, "pi");
        let ask = async |method: &str| {
            let request = json!({"method": method, "session_id": "ses", "looks": true});
            tool_body(
                handler
                    .dispatch_value_for_test(test_route(7), request)
                    .await,
            )
        };
        let delete = json!({"method": "session.delete", "session_id": "ses"});
        let deleted = handler.dispatch_value_for_test(test_route(7), delete).await;
        assert_eq!(tool_body(deleted)["ok"], true);
        if restarts {
            forget_the_deletions(&handler);
        }
        let mut reply = [
            capture_ingress("ahead", "assistant", "Deploy on Mondays.", 1),
            capture_ingress("undated", "assistant", "Tag on Fridays.", 1),
        ];
        reply[0].ck.meta.created_at_ms = Some(1);
        reply[1].ck.meta.created_at_ms = None;
        let request = capture_transform_request(&reply);
        let pass =
            || handler.checkpoint_transform_sources(Arc::clone(&store), &binding, &request, 2);
        pass().await;
        let undated: &[&str] = if restarts { &["undated"] } else { &[] };
        assert_eq!(queued_messages(&store), undated, "restarts: {restarts}");

        let word = answer(&handler, "memory.capture.return", json!({})).await;
        assert_eq!(word, json!({"state": "returned", "session_id": "ses"}));
        assert_eq!(ask("session.status").await["capture"], "on");
        pass().await;
        let mut queued = queued_messages(&store);
        queued.sort();
        assert_eq!(queued, ["ahead", "undated"], "restarts: {restarts}");
    }
}

/// A word that the store does not write down opens nothing: the answer is a failure, and a later word is taken. Fails for
/// a word that the daemon's list takes ahead of the store.
#[tokio::test]
async fn a_word_that_the_store_does_not_take_opens_nothing() {
    let (handler, store, _dir, _project) = capturing().await;
    let delete = json!({"method": "session.delete", "session_id": "ses"});
    let deleted = handler.dispatch_value_for_test(test_route(7), delete).await;
    assert_eq!(tool_body(deleted)["ok"], true);
    let fails = "CREATE TRIGGER fails BEFORE DELETE ON memory_capture_jobs
                 BEGIN SELECT RAISE(ABORT,'kept'); END;";
    store.execute_tag_sql_for_test(fails).unwrap();
    let word = answer(&handler, "memory.capture.return", json!({})).await;
    assert_eq!(word, json!({"state": "store_failed"}));
    let messages = [said("dated", Some(now_ms() + 1)), said("undated", None)];
    assert_eq!(offer(&handler, &messages).await, ("accepted".to_owned(), 0));
    store
        .execute_tag_sql_for_test("DROP TRIGGER fails;")
        .unwrap();
    let word = answer(&handler, "memory.capture.return", json!({})).await;
    assert_eq!(word["state"], "returned");
    assert_eq!(offer(&handler, &messages).await, ("accepted".to_owned(), 2));
}

/// The gate names four projects of one id, and an id deleted for a fifth counts as deleted for every one. That is of the
/// messages with no time alone: in a sixth project, which no deletion was for, one with a time gets its job out of the same
/// request, however early it was said. Fails for a daemon that takes the gate's word for a message with a time.
#[tokio::test]
async fn an_id_deleted_for_five_projects_keeps_out_of_a_sixth_what_bears_no_time_alone() {
    let (handler, store, dir, _project) = capturing().await;
    let roots: Vec<PathBuf> = (1..=6).map(|n| dir.path().join(format!("p{n}"))).collect();
    for (route, root) in (11..).zip(&roots) {
        std::fs::create_dir_all(root).unwrap();
        handler.bind_route(test_route(route), capture_binding(root, "pi"));
    }
    for route in 11..=15 {
        let delete = json!({"method": "session.delete", "session_id": "ses"});
        let deleted = handler.dispatch_value_for_test(test_route(route), delete);
        assert_eq!(tool_body(deleted.await)["ok"], true, "{route}");
    }
    let messages = [said("dated", Some(1)), said("undated", None)];
    let request = json!({"method": "memory.capture", "session_id": "ses", "messages": messages});
    let taken = handler
        .handle_memory_capture(test_route(16), &request)
        .await;
    let taken = tool_body(taken);
    assert_eq!(taken["jobs"].as_array().map(Vec::len), Some(1), "{taken}");
    let waiting = store.pending_memory_captures(&capture_key(&roots[5]), "pi", now_ms());
    let waiting: Vec<_> = waiting
        .unwrap()
        .into_iter()
        .map(|job| job.message_id)
        .collect();
    assert_eq!(waiting, ["dated"]);
}

/// A deletion holds the gate, and the clock goes on ahead of the store's delete. What is said meanwhile, behind the call
/// and ahead of the store's delete, is of the deleted session: the mark has the time of the store's delete. The clock's
/// next millisecond is read on the deletion's own thread, under the gate and right ahead of that delete. The mark alone
/// judges the messages here, as behind a restart. Fails for a mark with the time of the call, and for one read ahead of the
/// gate.
///
/// The wall clock is read three times in turn: at the hook's entry, for the message, and by the daemon for the mark.
/// Where a later reading is not the greater one, the clock was set back and the readings say nothing of the daemon, so
/// the case is laid anew, three times at most. A daemon that reads the mark's time ahead of the hook has the earlier mark
/// on a clock that does not go back between its reading and the hook's entry.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn what_is_said_until_the_stores_delete_begins_is_kept_out() {
    for attempt in 1..=3 {
        let (handler, store, _dir, project) = capturing().await;
        let (said_at, meanwhile) = std::sync::mpsc::channel();
        let ahead_of_the_sweep = move || {
            let deadline = std::time::Instant::now() + Duration::from_secs(20);
            let reached = now_ms();
            let mut meanwhile = now_ms();
            while meanwhile <= reached && std::time::Instant::now() < deadline {
                std::thread::yield_now();
                meanwhile = now_ms();
            }
            said_at.send((reached, meanwhile)).unwrap();
        };
        let hook = &handler.core.source_capture.before_session_sweep;
        *hook.lock().unwrap() = Some(Arc::new(ahead_of_the_sweep));
        let delete = json!({"method": "session.delete", "session_id": "ses"});
        let deleted = handler.dispatch_value_for_test(test_route(7), delete).await;
        assert_eq!(tool_body(deleted)["ok"], true);
        let (reached, meanwhile) = meanwhile
            .try_recv()
            .expect("the deletion came to its sweep");
        let marked = store.session_deleted_at("ses", &[capture_key(&project)]);
        let marked = marked.unwrap().unwrap();
        if (meanwhile <= reached || marked < meanwhile) && attempt < 3 {
            continue;
        }
        assert!(reached < meanwhile, "the clock did not go on");
        forget_the_deletions(&handler);
        let kept_out = said("meanwhile", Some(meanwhile));
        assert_eq!(
            offer(&handler, &[kept_out]).await,
            ("accepted".to_owned(), 0)
        );
        let later = said("later", Some(marked + 1));
        assert_eq!(offer(&handler, &[later]).await, ("accepted".to_owned(), 1));
        break;
    }
}

/// A store that does not say when a session was deleted takes nothing of a request: the answer is no `accepted`, so the
/// harness offers its messages again. That is a mark whose time is a text and one whose time is missing, and the request
/// holds a message said ahead of the deletion. Fails for a daemon that takes a failed read, or a mark with no time, for a
/// session that was never deleted: it queues the earlier message.
#[tokio::test]
async fn a_hand_in_whose_read_of_the_mark_fails_is_not_accepted() {
    for damaged in ["'damaged'", "NULL"] {
        let (handler, store, _dir, project) = capturing().await;
        let delete = json!({"method": "session.delete", "session_id": "ses"});
        let deleted = handler.dispatch_value_for_test(test_route(7), delete).await;
        assert_eq!(tool_body(deleted)["ok"], true);
        let marked = store.session_deleted_at("ses", &[capture_key(&project)]);
        let marked = marked.unwrap().unwrap();
        damage_the_mark(&store, damaged);
        let messages = [
            said("earlier", Some(marked)),
            said("later", Some(marked + 1)),
        ];
        let failed = answer(&handler, "memory.capture", json!({"messages": messages})).await;
        let refused = json!({"state": "store_failed", "accepted": []});
        assert_eq!(failed, refused, "{damaged}");
        assert_eq!(queued_messages(&store), [""; 0], "{damaged}");
        damage_the_mark(&store, &marked.to_string());
        forget_the_deletions(&handler);
        assert_eq!(offer(&handler, &messages).await, ("accepted".to_owned(), 1));
        assert_eq!(queued_messages(&store), ["later"], "{damaged}");
    }
}

/// Sets the time of each mark to the SQL value `time`. With one that is no integer the read of the mark fails, and a
/// write of a message would not.
pub(super) fn damage_the_mark(store: &MemoryStore, time: &str) {
    let sql = format!("UPDATE memory_capture_jobs SET abandoned_at_ms={time} WHERE message_id=''");
    store.execute_tag_sql_for_test(&sql).unwrap();
}

/// The ids of the messages in the queue, in the order they came, by a read that asks for no mark's time.
fn queued_messages(store: &MemoryStore) -> Vec<String> {
    let read = |conn: &storage::GuardedConn<'_>| {
        let ids = "SELECT message_id FROM memory_capture_jobs WHERE message_id<>'' ORDER BY rowid";
        conn.prepare(ids)?
            .query_map([], |row| row.get(0))?
            .collect()
    };
    store.with_conn_for_test(read).unwrap()
}

/// A pass whose read of the mark fails queues nothing and counts nothing as taken, and the next pass behind the repair
/// takes what the first held. Fails for a checkpoint that takes a failed read for a session that was never deleted, and
/// for one that counts its messages as taken.
#[tokio::test]
async fn a_pass_whose_read_of_the_mark_fails_stores_and_learns_nothing() {
    let (handler, store, _dir, binding, request) = a_pass_behind_a_failed_read().await;
    assert_eq!(queued_messages(&store), [""; 0]);
    let key = binding.kernel_project.digest();
    let learned = (handler.capture_memo.lock().unwrap()).session_len(key, "ses");
    assert_eq!(learned, 0);
    damage_the_mark(&store, "1");
    let pass = handler.checkpoint_transform_sources(Arc::clone(&store), &binding, &request, 1);
    assert_eq!(pass.await, 1);
    assert_eq!(queued_messages(&store), ["later"]);
}

/// Deletes the session and damages its mark, and behind what stands for a restart runs a pass with a reply said behind the
/// delete, which it gives with the route.
pub(super) async fn a_pass_behind_a_failed_read() -> (
    Handler,
    Arc<MemoryStore>,
    tempfile::TempDir,
    SessionBinding,
    TransformRequest,
) {
    let (handler, store, dir, project) = capturing().await;
    let binding = capture_binding(&project, "pi");
    let delete = json!({"method": "session.delete", "session_id": "ses"});
    let deleted = handler.dispatch_value_for_test(test_route(7), delete).await;
    assert_eq!(tool_body(deleted)["ok"], true);
    let mut reply = [capture_ingress(
        "later",
        "assistant",
        "Deploy on Mondays.",
        1,
    )];
    reply[0].ck.meta.created_at_ms = Some(now_ms() + 1);
    let request = capture_transform_request(&reply);
    forget_the_deletions(&handler);
    damage_the_mark(&store, "'damaged'");
    let pass = handler.checkpoint_transform_sources(Arc::clone(&store), &binding, &request, 1);
    assert_eq!(pass.await, 0);
    (handler, store, dir, binding, request)
}

/// Capture came on behind a no, and nobody has told the user. A request of which a deletion passes over every message is
/// answered with that time all the same, until the harness says that it told it. Fails for an answer that leaves the
/// time out where no message is taken.
#[tokio::test]
async fn an_answer_of_which_a_deletion_passes_over_every_message_tells_that_capture_came_on() {
    let (handler, store, _dir, _project) = capturing().await;
    let no = memory_store::CaptureMark {
        off_ms: Some(500),
        off_by_jsonc: true,
        ..Default::default()
    };
    store.keep_capture_mark(no).unwrap();
    handler.capture_changed_ms.store(1_000, SeqCst);
    let delete = json!({"method": "session.delete", "session_id": "ses"});
    let deleted = handler.dispatch_value_for_test(test_route(7), delete).await;
    assert_eq!(tool_body(deleted)["ok"], true);
    // Said behind the yes and ahead of the delete.
    let passed_over = json!({"messages": [said("m1", Some(2_000))]});
    let told = answer(&handler, "memory.capture", passed_over.clone()).await;
    assert_eq!(
        told,
        json!({"state": "accepted", "jobs": [], "came_on_ms": 1_020})
    );
    answer(&handler, "memory.capture", json!({"told_ms": 1_020})).await;
    let untold = answer(&handler, "memory.capture", passed_over).await;
    assert_eq!(untold, json!({"state": "accepted", "jobs": []}));
}

/// The route was opened with three models of three providers, and the user has taken two of them out since. What waits in
/// the queue goes to the one that the file still names, also where a session of the new file has queued it. The first
/// model is gone in the first case, and in the second the whole chain is: nothing is handed out then, no attempt is
/// counted, and the message stays in the queue. So it is where the file names the first model to read statements alone. A
/// look at the models of the route alone sends the text to the first one.
///
/// In the fourth case the user takes the model out while the batch is made ready. It goes to nobody, and the record of the
/// dispatch is taken back.
#[tokio::test]
async fn an_open_session_gives_no_message_to_a_model_that_the_user_has_taken_out() {
    let named = |models: &[&str]| config::CaptureModels::Named {
        chain: models.iter().map(|model| (*model).into()).collect(),
        reading: Default::default(),
        reviewers: Vec::new(),
    };
    let to_read = config::CaptureModels::Named {
        chain: ["new/d".to_owned()].into(),
        reading: reads_with(Some("gone/a")),
        reviewers: Vec::new(),
    };
    for (looks, model) in [
        (vec![named(&["kept/b", "new/d"])], Some("kept/b")),
        (vec![named(&["new/d"])], None),
        (vec![to_read], None),
        (vec![named(&["gone/a"]), named(&["new/d"])], None),
        (vec![named(&["gone/a", "kept/b"])], Some("gone/a")),
    ] {
        let case = format!("{looks:?}");
        let (handler, store, _dir, project) = capturing().await;
        let mut binding = capture_binding(&project, "pi");
        binding.config.model_chain = ["gone/a", "kept/b", "gone/c"].map(String::from).to_vec();
        handler.bind_route(test_route(7), binding);
        answer(&handler, "memory.capture", rule()).await;
        *handler.named_models.lock().unwrap() = looks.into();
        let next = answer(&handler, "memory.capture.next", json!({})).await;
        assert_eq!(next["model"].as_str(), model, "{case}: {next}");
        let state = if model.is_some() { "work" } else { "pending" };
        assert_eq!(next["state"], state, "{case}: {next}");
        let queued = store.pending_memory_captures(&capture_key(&project), "pi", i64::MAX);
        let attempts: Vec<_> = queued.unwrap().iter().map(|job| job.attempts).collect();
        assert_eq!(attempts, [u32::from(model.is_some())], "{case}");
    }
}

/// The user drops a message while a claim that holds it asks their file for the last time. It goes to no model, not with
/// the other one of its batch and not for the statement reading. The other one has no try counted and is handed out next.
/// A question whether to drop takes nothing from the claim.
#[tokio::test]
async fn a_message_that_is_dropped_while_a_claim_asks_the_file_goes_to_no_model() {
    for (reads_statements, drops) in [(false, true), (true, true), (false, false), (true, false)] {
        let case = format!("reads {reads_statements}, drops {drops}");
        let (mut handler, store, _dir, project) = capturing().await;
        let mut binding = capture_binding(&project, "pi");
        binding.config.statement_reading.enabled = reads_statements;
        handler.bind_route(test_route(7), binding);
        let begun = Arc::new(tokio::sync::Notify::new());
        let (release, held) = std::sync::mpsc::channel::<()>();
        let (begins, held, looks) = (Arc::clone(&begun), Mutex::new(held), Mutex::new(0));
        let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
        let file = core.capture_consent.clone();
        core.capture_consent = crate::memory_capture::UserConsent::of(move || {
            let look = {
                let mut looks = looks.lock().unwrap();
                *looks += 1;
                *looks
            };
            // Each of the two offers has one look. A claim asks at its begin, and once more ahead of the hand-out.
            if look == 4 {
                begins.notify_one();
                let _ = held.lock().unwrap().recv();
            }
            file.word()
        });

        let drop_waiting = |fields: Value| {
            let mut request =
                json!({"method": "memory.capture.drop", "session_id": "ses", "all": false});
            let fields = fields.as_object().unwrap().clone();
            request.as_object_mut().unwrap().extend(fields);
            handler.dispatch_value_for_test(test_route(7), request)
        };
        answer(&handler, "memory.capture", rule()).await;
        let counted = tool_body(drop_waiting(json!({"preview": true})).await);
        let text = "From now on never push on a Friday.";
        let second = json!({"messages": [{"id": "native-user-2", "role": "user", "text": text}]});
        answer(&handler, "memory.capture", second).await;

        let mut claim = Box::pin(answer(&handler, "memory.capture.next", json!({})));
        tokio::select! {
            claimed = &mut claim => panic!("{case}: the claim is held, {claimed}"),
            () = begun.notified() => {}
        }
        if drops {
            let yes = json!({"preview": false, "through": counted["through"]});
            let dropped = tool_body(drop_waiting(yes).await);
            assert_eq!(
                (&dropped["count"], &dropped["since"]),
                (&json!(1), &json!(1)),
                "{case}"
            );
        } else {
            let counted = tool_body(drop_waiting(json!({"preview": true})).await);
            assert_eq!(counted["count"], 2, "{case}: {counted}");
        }
        release.send(()).unwrap();
        let mut claimed = claim.await;
        let holds = |work: &Value, said: &str| work["prompt"].as_str().unwrap().contains(said);
        if drops {
            assert_eq!(claimed, json!({"state": "pending"}), "{case}");
            let queued = store.pending_memory_captures(&capture_key(&project), "pi", i64::MAX);
            let queued: Vec<_> = (queued.unwrap().iter())
                .map(|job| (job.message_id.clone(), job.attempts))
                .collect();
            assert_eq!(queued, [("native-user-2".to_owned(), 0)], "{case}");
            claimed = answer(&handler, "memory.capture.next", json!({})).await;
            assert!(holds(&claimed, "on a Friday"), "{case}: {claimed}");
        }
        assert_eq!(claimed["state"], "work", "{case}: {claimed}");
        assert_eq!(holds(&claimed, "clippy"), !drops, "{case}: {claimed}");
        // Without the reading both are of one batch.
        if !reads_statements {
            assert!(holds(&claimed, "on a Friday"), "{case}: {claimed}");
        }
    }
}

/// A claim has asked the queue for the last time and is about to issue what it holds. A drop, or the deletion of the session,
/// waits until it has: nothing is issued behind a drop that the user has been told of. That holds for a batch, and for each
/// of the two readings.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_drop_and_a_deletion_wait_for_the_claim_that_is_about_to_issue_its_work() {
    let (batch, reading, changes) = (
        crate::memory_capture::CAPTURE_SYSTEM_PROMPT,
        crate::memory_capture::STATEMENT_READING_SYSTEM_PROMPT,
        crate::memory_capture::STATEMENT_CHANGE_SYSTEM_PROMPT,
    );
    for (name, work, deletes) in [("batch", batch), ("reading", reading), ("changes", changes)]
        .into_iter()
        .flat_map(|(name, work)| [(name, work, false), (name, work, true)])
    {
        let case = format!("{name}, deletes {deletes}");
        let (mut handler, store, _dir, project) = capturing().await;
        let mut binding = capture_binding(&project, "pi");
        binding.config.statement_reading = crate::config::StatementReadingConfig {
            enabled: work != batch,
            changes: work == changes,
            ..Default::default()
        };
        handler.bind_route(test_route(7), binding);
        let (asks_last, asked_last) = std::sync::mpsc::channel();
        let (release, held) = std::sync::mpsc::channel::<()>();
        let looks = Arc::new(Mutex::new(None::<(std::thread::ThreadId, u32)>));
        let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
        let (file, leases) = (
            core.capture_consent.clone(),
            Arc::clone(&core.native_capture),
        );
        let (held, counted) = (Mutex::new(Some(held)), Arc::clone(&looks));
        core.capture_consent = crate::memory_capture::UserConsent::of(move || {
            let mut looks = counted.lock().unwrap();
            // The claim asks at its begin, and once more ahead of the issue, which needs the leases that are taken
            // here. The sorting of what the project holds, which an empty queue starts, asks as well, and is not
            // counted.
            if let Some((claim, looks)) = looks.as_mut()
                && *claim == std::thread::current().id()
            {
                *looks += 1;
                if *looks == 2 {
                    let leases = Arc::clone(&leases);
                    let held = held.lock().unwrap().take().unwrap();
                    let (holds, holding) = std::sync::mpsc::channel();
                    std::thread::spawn(move || {
                        let _leases = leases.lock().unwrap();
                        holds.send(()).unwrap();
                        let _ = held.recv();
                    });
                    holding.recv().unwrap();
                    asks_last.send(()).unwrap();
                }
            }
            file.word()
        });
        let submit = async |work: &Value, output: Value| {
            let fields = json!({"lease": work["lease"], "model": work["model"], "output": output.to_string()});
            answer(&handler, "memory.capture.submit", fields).await
        };
        let offer = async |id: &str, text: &str| {
            let messages = json!({"messages": [{"id": id, "role": "user", "text": text}]});
            let taken = answer(&handler, "memory.capture", messages).await;
            assert_eq!(taken["state"], "accepted", "{case}: {taken}");
        };
        let next = async || answer(&handler, "memory.capture.next", json!({})).await;
        offer("u1", "House rules:\n- squash before merging").await;
        if work == changes {
            // A change is read where a stored statement can be meant.
            let said = json!({"statements": [{"quote": "squash before merging", "holds": "lasting",
                "speaker": "user", "category": "PROJECT_RULES"}]});
            submit(&next().await, said).await;
            let nothing =
                json!({"version": 1, "decisions": [{"message_id": "source_1", "memories": []}]});
            submit(&next().await, nothing).await;
            assert_eq!(next().await["state"], "ready", "{case}");
            offer("u2", "no squash before merging from now on").await;
            submit(&next().await, json!({"statements": []})).await;
        } else if work == batch {
            offer("u2", "Releases are cut on Mondays from now on.").await;
        }
        let queued = || {
            let queued = store.unprepared_in_queue(&capture_key(&project), "pi");
            queued.unwrap().0
        };
        let waiting = queued();
        assert_eq!(waiting, if work == batch { 2 } else { 1 }, "{case}");

        // The whole claim runs on the thread that gets it ready.
        let gets_ready = move || {
            *looks.lock().unwrap() = Some((std::thread::current().id(), 0));
        };
        handler.native_capture.lock().unwrap().preparing_for_test = Some(Arc::new(gets_ready));
        let handler = Arc::new(handler);
        let claim = {
            let handler = Arc::clone(&handler);
            tokio::spawn(async move { answer(&handler, "memory.capture.next", json!({})).await })
        };
        tokio::task::block_in_place(|| asked_last.recv().unwrap());
        // The claim comes first however slow the host is: what follows waits until it holds what waits unread.
        let until = Instant::now() + Duration::from_secs(30);
        while !store.unread_captures_are_held() {
            assert!(
                Instant::now() < until,
                "{case}: the claim issues its work and holds nothing"
            );
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        let ends = {
            let handler = Arc::clone(&handler);
            let request = if deletes {
                json!({"method": "session.delete", "session_id": "ses"})
            } else {
                json!({"method": "memory.capture.drop", "session_id": "ses", "all": false,
                    "preview": false})
            };
            tokio::spawn(async move {
                tool_body(
                    handler
                        .dispatch_value_for_test(test_route(7), request)
                        .await,
                )
            })
        };
        // Each holds the capture gate through its write, so that no publication saves a memory of what it takes.
        until_the_gate_is_held(&handler).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        let ahead_of_the_issue = queued();
        release.send(()).unwrap();
        let (claimed, ended) = (claim.await.unwrap(), ends.await.unwrap());
        assert_eq!(claimed["system"], work, "{case}: {claimed}");
        assert_eq!(
            ahead_of_the_issue, waiting,
            "{case}: taken out of the queue ahead of the issue"
        );
        let expected = if deletes { json!(true) } else { json!(waiting) };
        assert_eq!(
            ended[if deletes { "ok" } else { "count" }],
            expected,
            "{case}: {ended}"
        );
        assert_eq!(queued(), 0, "{case}");
    }
}

/// The user's file has said yes, and the last look at the queue waits for the store for longer than that word holds: the
/// user can have said no since. The batch goes to nobody, no try is counted, and the next claim is handed it.
#[tokio::test]
async fn a_yes_that_is_older_than_a_second_when_the_queue_has_answered_hands_out_nothing() {
    let (mut handler, store, _dir, project) = capturing().await;
    let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
    let (file, looks) = (core.capture_consent.clone(), Mutex::new(0));
    let held_store = Arc::clone(&store);
    // The test's own handlers let a word hold for longer than the product does.
    let of_the_product = crate::memory_capture::CaptureWaits::default();
    (core.native_capture.lock().unwrap()).set_waits_for_test(of_the_product);
    core.capture_consent = crate::memory_capture::UserConsent::of(move || {
        let word = file.word();
        let mut looks = looks.lock().unwrap();
        *looks += 1;
        // The offer has one look. The claim asks at its begin, and once more ahead of the hand-out.
        if *looks == 3 {
            let (holds, held) = std::sync::mpsc::channel();
            let store = Arc::clone(&held_store);
            std::thread::spawn(move || {
                let hold = store.with_conn_for_test(|_| {
                    holds.send(()).unwrap();
                    std::thread::sleep(Duration::from_secs(3));
                    Ok(())
                });
                hold.unwrap();
            });
            held.recv().unwrap();
        }
        word
    });
    let attempts = || {
        let queued = store.pending_memory_captures(&capture_key(&project), "pi", i64::MAX);
        let attempts: Vec<_> = queued.unwrap().iter().map(|job| job.attempts).collect();
        attempts
    };
    answer(&handler, "memory.capture", rule()).await;
    let next = answer(&handler, "memory.capture.next", json!({})).await;
    assert_eq!(next, json!({"state": "pending"}));
    assert_eq!(attempts(), [0]);
    let next = answer(&handler, "memory.capture.next", json!({})).await;
    assert_eq!(next["state"], "work", "{next}");
    assert_eq!(attempts(), [1]);
}

/// The statement reading on, with `model` as its own.
fn reads_with(model: Option<&str>) -> config::StatementReadingConfig {
    config::StatementReadingConfig {
        enabled: true,
        model: model.map(String::from),
        changes: false,
    }
}

/// The user turns the statement reading off while a session is open that was opened with it. The message goes to its
/// extraction then, and nobody is asked for the reading, neither its own model nor the chain. Where the no comes while the
/// request is made ready, that one is not handed out and counts no try.
#[tokio::test]
async fn an_open_session_asks_nobody_for_a_reading_that_the_user_has_turned_off() {
    use crate::memory_capture::{
        CAPTURE_SYSTEM_PROMPT as BATCH, STATEMENT_READING_SYSTEM_PROMPT as READING,
    };
    let on = reads_with(Some("test/reader"));
    let off = config::StatementReadingConfig {
        enabled: false,
        ..on.clone()
    };
    type Asked = &'static [(&'static str, &'static str)];
    let cases: [(Vec<_>, Asked); 4] = [
        (vec![on.clone()], &[(READING, "test/reader")]),
        (vec![off.clone()], &[(BATCH, "test/model")]),
        (vec![Default::default()], &[(BATCH, "test/model")]),
        (vec![on.clone(), off], &[("", ""), (BATCH, "test/model")]),
    ];
    for (looks, asked) in cases {
        let case = format!("{looks:?}");
        let (handler, store, _dir, project) = capturing().await;
        let mut binding = capture_binding(&project, "pi");
        binding.config.statement_reading = on.clone();
        handler.bind_route(test_route(7), binding);
        answer(&handler, "memory.capture", rule()).await;
        let named = |reading| config::CaptureModels::Named {
            chain: ["test/model".to_owned()].into(),
            reading,
            reviewers: Vec::new(),
        };
        *handler.named_models.lock().unwrap() = looks.into_iter().map(named).collect();
        for (system, model) in asked {
            let next = answer(&handler, "memory.capture.next", json!({})).await;
            if system.is_empty() {
                assert_eq!(next, json!({"state": "pending"}), "{case}");
                let queued = store.pending_memory_captures(&capture_key(&project), "pi", i64::MAX);
                let attempts: Vec<_> = queued.unwrap().iter().map(|job| job.attempts).collect();
                assert_eq!(attempts, [0], "{case}");
                continue;
            }
            assert_eq!(next["system"].as_str(), Some(*system), "{case}: {next}");
            assert_eq!(next["model"].as_str(), Some(*model), "{case}: {next}");
        }
    }
}

/// The user turns the change reading alone off while a session is open that was opened with it. The message is still read
/// for what it states, and it goes to its extraction then, with no request in between.
#[tokio::test]
async fn an_open_session_asks_nobody_for_a_change_reading_that_the_user_has_turned_off() {
    use crate::memory_capture::{CAPTURE_SYSTEM_PROMPT, STATEMENT_CHANGE_SYSTEM_PROMPT};
    for (changes, system) in [
        (true, STATEMENT_CHANGE_SYSTEM_PROMPT),
        (false, CAPTURE_SYSTEM_PROMPT),
    ] {
        let (handler, _store, _dir, project) = capturing().await;
        let mut binding = capture_binding(&project, "pi");
        let reading = |changes| config::StatementReadingConfig {
            changes,
            ..reads_with(None)
        };
        binding.config.statement_reading = reading(true);
        handler.bind_route(test_route(7), binding);
        let offer = async |id: &str, text: &str| {
            let messages = json!({"messages": [{"id": id, "role": "user", "text": text}]});
            let taken = answer(&handler, "memory.capture", messages).await;
            assert_eq!(taken["state"], "accepted", "{changes}: {taken}");
        };
        let next = async || answer(&handler, "memory.capture.next", json!({})).await;
        let answers = async |output: Value| {
            let work = next().await;
            let fields = json!({"lease": work["lease"], "model": work["model"], "output": output.to_string()});
            answer(&handler, "memory.capture.submit", fields).await
        };
        // A change is read where a stored statement can be meant.
        offer("u1", "House rules:\n- squash before merging").await;
        answers(
            json!({"statements": [{"quote": "squash before merging", "holds": "lasting",
            "speaker": "user", "category": "PROJECT_RULES"}]}),
        )
        .await;
        answers(json!({"version": 1, "decisions": [{"message_id": "source_1", "memories": []}]}))
            .await;
        assert_eq!(next().await["state"], "ready", "{changes}");

        let named = config::CaptureModels::Named {
            chain: ["test/model".to_owned()].into(),
            reading: reading(changes),
            reviewers: Vec::new(),
        };
        *handler.named_models.lock().unwrap() = [named].into();
        offer("u2", "no squash before merging from now on").await;
        answers(json!({"statements": []})).await;
        let work = next().await;
        assert_eq!(work["system"].as_str(), Some(system), "{changes}: {work}");
    }
}

/// The statement reading has a model of its own, which the user has taken out. The chain reads the message in its place.
#[tokio::test]
async fn a_statement_reading_whose_model_is_taken_out_is_asked_of_the_chain() {
    for (reader, model) in [("test/reader", "test/reader"), ("new/reader", "test/model")] {
        let (handler, _store, _dir, project) = capturing().await;
        let mut binding = capture_binding(&project, "pi");
        binding.config.statement_reading = config::StatementReadingConfig {
            enabled: true,
            model: Some("test/reader".into()),
            ..Default::default()
        };
        handler.bind_route(test_route(7), binding);
        answer(&handler, "memory.capture", rule()).await;
        let named = config::CaptureModels::Named {
            chain: ["test/model".to_owned()].into(),
            reading: reads_with(Some(reader)),
            reviewers: Vec::new(),
        };
        *handler.named_models.lock().unwrap() = [named].into();
        let next = answer(&handler, "memory.capture.next", json!({})).await;
        assert_eq!(next["state"], "work", "{next}");
        assert_eq!(next["model"], model, "{next}");
    }
}
