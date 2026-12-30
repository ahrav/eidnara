//! A `session.delete` that is overtaken by the first pass of another project's session of the same id, or of another
//! person on the same root, and what a served delete drops of this process.

use super::super::named_files_tests::{NOTES, observed_use, write as write_named_files};
use super::super::source_capture_tests::{live, pi_request, settle};
use super::*;
use kernel::source_identity::OccurrenceClass::Messages;

/// The route of the project that deletes, and in the tests of persons alice's (`HERS`).
const DELETING: u16 = 7;
/// The route of the other project, and in the tests of persons bob's (`HIS`).
const OTHER: u16 = 8;

/// Where the other route's pass commits in the delete.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Place {
    /// The delete has asked the lineage rule, and waits for the capture gate.
    AtTheGate,
    /// Its Kernel step has run, and its delete in the memory store has not.
    BehindTheKernelStep,
}

const PLACES: [Place; 2] = [Place::AtTheGate, Place::BehindTheKernelStep];

fn a_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

/// The delete of `ses` on `route` with `beside` run at `place` of it, which is handed what a held gate guards: the
/// delete's answer, or its error's code. A delete that is refused at the gate has not come as far as the other place.
fn deleted_beside(
    runtime: &tokio::runtime::Runtime,
    handler: &Handler,
    (route, place): (u16, Place),
    beside: impl FnOnce(Option<&mut memory_capture::DeletedSessions>),
) -> Value {
    let core = &handler.core;
    let idle = Arc::strong_count(core);
    let (there, arrived) = std::sync::mpsc::channel();
    let (go, gone) = std::sync::mpsc::channel::<()>();
    let gone = Mutex::new(gone);
    let mut gate = (place == Place::AtTheGate).then(|| core.capture_commit_gate.lock().unwrap());
    core.native_capture.lock().unwrap().step_for_test = Some(Arc::new(move |step| {
        if step == "session" {
            there.send(()).unwrap();
            if place == Place::BehindTheKernelStep {
                let _ = gone.lock().unwrap().recv();
            }
        }
    }));
    let deleting = {
        let core = Arc::clone(core);
        runtime.spawn(async move {
            core.handle_session_delete_value(test_route(route), &delete_ses())
                .await
        })
    };
    // At the gate: the request holds the core, its task does, and so does the deletion's work once the rule has answered.
    let is_there = || match gate {
        Some(_) => Arc::strong_count(core) >= idle + 3,
        None => arrived.try_recv().is_ok(),
    };
    let deadline = Instant::now() + Duration::from_secs(20);
    while !is_there() {
        assert!(Instant::now() < deadline, "the delete never came {place:?}");
        runtime.block_on(tokio::task::yield_now());
    }
    beside(gate.as_deref_mut());
    drop((gate, go));
    let answer = runtime.block_on(deleting).unwrap();
    core.native_capture.lock().unwrap().step_for_test = None;
    match answer {
        PreparedOutcome::Error { code, .. } => {
            assert!(arrived.try_recv().is_err(), "refused behind the Kernel");
            json!(code)
        }
        answer => tool_body(answer),
    }
}

/// The first pass of the session on `route`, which commits. Nothing of it is at work any more behind this.
fn first_pass(runtime: &tokio::runtime::Runtime, handler: &Handler, route: u16, window: Value) {
    let passed = call_transform_request_on_channel(handler, route, window);
    let passed = runtime.block_on(passed);
    assert_eq!(passed["committed"], json!(true), "{passed}");
    let deadline = Instant::now() + Duration::from_secs(20);
    // The deletion's own task stands beside the pass's.
    while handler.tasks.len() > 1 {
        assert!(Instant::now() < deadline, "the pass's work never ended");
        runtime.block_on(tokio::task::yield_now());
    }
}

fn beside_the_project(project: &Path) -> PathBuf {
    let other = project.with_file_name("other-project");
    std::fs::create_dir_all(&other).unwrap();
    other
}

/// Project B's first accepted pass for a session id commits during project A's delete of its own session of that id. The
/// delete is refused, and each row of the memory store stands as that pass left it. At the gate nothing has changed: the
/// session's source in the Kernel is live, its message waits, and a failed command and a named file handed off ahead of
/// the delete are recorded. Behind the Kernel step the source is retired, the message that waited has ended, and neither
/// hand-off writes. Fails for a delete with no read of its own, for a first read behind the fence, and for a second one
/// ahead of the Kernel step's end. That the second stands in the store's transaction is held by the store's own test of
/// what the lineage refuses.
#[test]
fn a_delete_that_another_projects_first_pass_overtakes_is_refused_and_takes_nothing_of_it() {
    for place in PLACES {
        let runtime = a_runtime();
        let producer = Arc::new(ProducerState::default());
        let opened = handler_with_store_and_kernel(producer, default_test_config());
        let (handler, store, _dir, project) = runtime.block_on(opened);
        let other = beside_the_project(&project);
        let own = failure_binding(&project, "pi", "ses");
        handler.bind_route(test_route(DELETING), own.clone());
        bind_ses(&handler, OTHER, &other);

        // A source in the Kernel of a session that the memory store holds nothing of.
        let said = json!({"id": "pi-u1", "type": "message", "parentId": null, "message": {
            "role": "user", "content": "list the files", "timestamp": 1_000}});
        let said = pi_request(&[said], "base-1");
        runtime.block_on(async {
            super::super::source_capture_tests::pass_on(&handler, test_route(DELETING), said).await;
            settle(&handler).await;
            passes_settled(&handler).await;
        });
        store.delete_session("ses", "no-notes").unwrap();
        handler.purge_session_state("ses", "route_teardown", &BTreeSet::new());
        handler.transform_route_channels.lock().unwrap().clear();

        // A message of the session that waits, and what a failed command and a named file hand off ahead of the delete.
        let waits = [("u1", "user", THURSDAY)];
        runtime.block_on(enqueue(&handler, DELETING, "ses", &waits));
        let ran = [failed_run("call-1", "cargo test -p api", 1_000)];
        let failure = handler.failure_checkpoint(&own, &command_window("ses", &ran));
        let failure = failure.expect("a failed command");
        std::fs::create_dir_all(project.join("docs")).unwrap();
        std::fs::write(project.join(NOTES), "Tag the release.").unwrap();
        let (binding, observed) = observed_use(&handler, &project, "ses");
        let named = &handler.named_files;
        let named = named.keep(&binding.kernel_project, "ses", &observed, now_ms());
        let named = named.expect("a named file");

        let kernel = handler.kernel.kernel_store().unwrap();
        let [own_key, other_key] = [&project, &other].map(|root| capture_key(root));
        let pending = |key: &str| store.memory_capture_status(key).unwrap().pending;
        let mut before = None;
        let answer = deleted_beside(&runtime, &handler, (DELETING, place), |_| {
            first_pass(&runtime, &handler, OTHER, request(vec![ck("m1", 1, "a")]));
            let theirs = memory_store::memory_capture::CaptureSource {
                project: &other_key,
                harness: "opencode",
                session_id: "ses",
                message_id: "u1",
                role: "user",
                text: TUESDAY,
            };
            store.enqueue_memory_capture(theirs, now_ms()).unwrap();
            let rows = rows_of(&store, "ses");
            before = Some((rows, held(&handler, &store), live(&kernel, Messages).len()));
        });
        let (rows, held_before, sources) = before.unwrap();
        let root = canonical_root(&other).to_str().unwrap().to_owned();
        assert_eq!((rows.0.is_some(), &rows.2), (true, &vec![root]));
        assert_eq!(
            (answer, rows_of(&store, "ses")),
            (json!("session_unresolved"), rows),
            "{place:?}: the answer, and the other project's cache row and lineage"
        );
        assert!(held(&handler, &store) == held_before, "{place:?}");
        let stands = usize::from(place == Place::AtTheGate);
        assert_eq!(sources, stands, "{place:?}");
        assert_eq!(live(&kernel, Messages).len(), stands, "{place:?}");
        assert_eq!((pending(&own_key), pending(&other_key)), (stands as i64, 1));
        assert_eq!(runtime.block_on(failure.run()), stands, "{place:?}");
        assert_eq!(write_named_files(&handler, named), stands, "{place:?}");
        assert!(!handler.capture_commit_gate.lock().unwrap().contains("ses"));

        let again = answer_on(&handler, DELETING, delete_ses());
        assert_eq!(runtime.block_on(again), ANOTHER_ROOTS_SESSION);
        let theirs = answer_on(&handler, OTHER, delete_ses());
        assert!(runtime.block_on(theirs).contains("\"ok\":true"));
        assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()));
    }
}

/// Bob's first accepted pass marks the root during alice's delete: of a session that a route naming nobody made, which her
/// delete was let in to by its root, and of one that begins with his pass. Hers is refused, and his session stands. A pass
/// of her own refuses her nothing, nor does one of his a route that names nobody, as outside the race. Fails for a read
/// in either place that asks for the root alone, and for one that refuses for each row it finds.
#[test]
fn a_delete_that_another_persons_first_pass_overtakes_is_refused_and_takes_nothing_of_it() {
    for place in PLACES {
        for (deleting, passing, term, is_served) in [
            (HERS, HIS, BOBS_TERM, false),
            (HERS, HER_SECOND, ALICES_TERM, true),
            (NOBODYS, HIS, BOBS_TERM, true),
        ] {
            for is_made in [false, true] {
                let case = format!("{place:?}, {deleting} beside {passing}, {is_made}");
                let runtime = a_runtime();
                let (handler, store, _dir, root) = if is_made {
                    runtime.block_on(session_made_by(NOBODYS, default_test_config()))
                } else {
                    let producer = Arc::new(ProducerState::default());
                    let opened = handler_with_store(producer, default_test_config());
                    bind_persons(&opened.0, &opened.3, &default_test_config());
                    opened
                };
                let mut window = stored_window();
                let messages = window["messages"].as_array_mut().unwrap();
                messages.push(json!(ck("m6", 6, "a")));
                let mut before = None;
                let answer = deleted_beside(&runtime, &handler, (deleting, place), |_| {
                    first_pass(&runtime, &handler, passing, window);
                    before = Some((rows_of(&store, "ses"), held(&handler, &store)));
                });
                let (rows, held_before) = before.unwrap();
                assert_eq!(rows.2, root_values(&root, &[term]), "{case}");
                if is_served {
                    assert_eq!(answer["ok"], json!(true), "{case}: {answer}");
                    assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()), "{case}");
                    continue;
                }
                assert_eq!(
                    (answer, rows_of(&store, "ses")),
                    (json!("session_unresolved"), rows),
                    "{case}: the answer, and the other person's session"
                );
                assert!(held(&handler, &store) == held_before, "{case}");
            }
        }
    }
}

/// Alice's second delete asks while her first is under way, and bob's first pass begins a session of the id on the same
/// root behind the first. The second is refused, whether it asked ahead of the first one's end or in its wake, where the
/// first has let go of the gate and not yet dropped all that the process holds. Fails for a proof or a mark that outlives
/// the deletion of its session, and for roots that outlive the first delete's hold of the gate.
#[test]
fn a_delete_let_in_by_a_session_that_is_gone_takes_nothing_of_the_next_persons() {
    for is_in_its_wake in [false, true] {
        let runtime = a_runtime();
        let made = session_made_by(HERS, default_test_config());
        let (handler, store, _dir, _root) = runtime.block_on(made);
        let first = is_in_its_wake.then(|| {
            // The first delete waits here once it has let go of the gate.
            let stopped = handler.wrapup_sessions.lock().unwrap();
            let core = Arc::clone(&handler.core);
            let first = std::thread::spawn(move || {
                let delete = delete_ses();
                let first = core.handle_session_delete_value(test_route(HERS), &delete);
                a_runtime().block_on(first)
            });
            let deadline = Instant::now() + Duration::from_secs(20);
            while !handler.capture_commit_gate.lock().unwrap().contains("ses") {
                assert!(Instant::now() < deadline, "the first delete never ended");
                std::thread::yield_now();
            }
            (stopped, first)
        });
        let mut rows = None;
        let at_the_gate = (HERS, Place::AtTheGate);
        let answer = deleted_beside(&runtime, &handler, at_the_gate, |gate| {
            if let Some((stopped, first)) = first {
                drop(stopped);
                assert_eq!(tool_body(first.join().unwrap())["ok"], json!(true));
            } else {
                let hers = handler.facade_binding(test_route(HERS)).unwrap();
                let asked = memory_store::memory_capture::AskedLineage {
                    is_proven: true,
                    is_marked: true,
                };
                let own = [hers.reader().reader_key()];
                let first = store.delete_session_of("ses", "no-notes", &own, asked);
                let projects = first.unwrap().expect("hers").projects;
                let number = handler.source_capture.epoch() + 1;
                gate.unwrap().insert("ses", number, projects.clone());
                handler.source_capture.count_deletion();
                handler.purge_session_state("ses", "session_delete", &projects);
            }
            first_pass(&runtime, &handler, HIS, stored_window());
            rows = Some(rows_of(&store, "ses"));
        });
        assert_eq!(
            (answer, Some(rows_of(&store, "ses"))),
            (json!("session_unresolved"), rows),
            "in its wake: {is_in_its_wake}"
        );
    }
}

/// Where the delete's first read of the store fails, the delete says so and has changed nothing: its message waits, and a
/// failed command handed off ahead of it is recorded. Fails for a delete that goes on without that read's answer, and for
/// one that raises its fence first.
#[test]
fn a_delete_whose_read_behind_the_gate_fails_changes_nothing() {
    let runtime = a_runtime();
    let producer = Arc::new(ProducerState::default());
    let opened = handler_with_store_and_kernel(producer, default_test_config());
    let (handler, store, _dir, project) = runtime.block_on(opened);
    let own = failure_binding(&project, "pi", "ses");
    handler.bind_route(test_route(DELETING), own.clone());
    runtime.block_on(enqueue(
        &handler,
        DELETING,
        "ses",
        &[("u1", "user", THURSDAY)],
    ));
    let ran = [failed_run("call-1", "cargo test -p api", 1_000)];
    let failure = handler.failure_checkpoint(&own, &command_window("ses", &ran));
    let rename = |from: &str, to: &str| {
        let rename = format!("ALTER TABLE {from} RENAME TO {to}");
        store.execute_tag_sql_for_test(&rename).unwrap();
    };
    let at_the_gate = (DELETING, Place::AtTheGate);
    let answer = deleted_beside(&runtime, &handler, at_the_gate, |_| {
        rename("transform_session_roots", "unread");
    });
    rename("unread", "transform_session_roots");
    assert_eq!(answer, json!("store_unavailable"));
    let queue = store.memory_capture_status(&capture_key(&project));
    assert_eq!(queue.unwrap().pending, 1);
    assert_eq!(runtime.block_on(failure.unwrap().run()), 1);
}

/// A delete that nothing overtakes is served as it was without the two reads: of a session with no lineage; of one whose
/// root's row is gone and whose mark is left, whoever asks; and of one whose root and mark stand under an earlier spelling
/// of the directory, also beside another person's mark under today's. Fails for a mark that is read as another root or
/// counts without its root's row, for a comparison by value where the root is proven, and for one that passes over the
/// mark that the lineage rule saw.
#[cfg(unix)]
#[tokio::test(flavor = "current_thread")]
async fn a_delete_that_nothing_overtakes_is_served_as_before() {
    let at_a_restart = async |change: &dyn Fn(&MemoryStore, &Path)| {
        let (_, store, dir, root) = session_made_by(HERS, default_test_config()).await;
        change(&store, &root);
        let handler = restarted_with_persons(&store, &root);
        (handler, store, dir)
    };
    let assert_served = async |handler: &Handler, store: &MemoryStore, route: u16, case: &str| {
        let answer = answer_on(handler, route, delete_ses()).await;
        assert!(
            answer.contains("\"ok\":true"),
            "{case}, route {route}: {answer}"
        );
        assert_eq!(rows_of(store, "ses"), (None, 0, Vec::new()), "{case}");
    };
    for route in [HERS, HIS, NOBODYS] {
        let (handler, store, _dir) = at_a_restart(&|store, _| {
            store.delete_session("ses", "no-notes").unwrap();
        })
        .await;
        assert_served(&handler, &store, route, "no lineage").await;
        let mark_alone = |store: &MemoryStore, root: &Path| drop_lineage_rows(store, Some(root));
        let (handler, store, _dir) = at_a_restart(&mark_alone).await;
        assert_served(&handler, &store, route, "a mark alone").await;
    }
    for is_beside_his in [false, true] {
        let earlier = |store: &MemoryStore, root: &Path| {
            let link = root.with_file_name("earlier");
            std::os::unix::fs::symlink(root, &link).unwrap();
            let root = canonical_root(root);
            let [root, link] = [&root, &link].map(|path| path.to_str().unwrap().to_owned());
            let moved = format!(
                "UPDATE transform_session_roots SET project_root = replace(project_root, '{root}', '{link}');"
            );
            store.execute_tag_sql_for_test(&moved).unwrap();
            if is_beside_his {
                let own = format!(
                    "INSERT INTO transform_session_roots(session_id, project_root, observed_at) VALUES ('ses', '{root}', 1);"
                );
                store.execute_tag_sql_for_test(&own).unwrap();
                store_mark(store, Path::new(&root), BOBS_TERM);
            }
        };
        let (handler, store, _dir) = at_a_restart(&earlier).await;
        assert_served(&handler, &store, HERS, "an earlier spelling").await;
    }
}

/// A session with accepted passes on two roots is one session: the status on either root counts the passes of both, and a
/// delete on one takes the rows of both. Fails for a status or a delete that keeps to its route's root.
#[tokio::test(flavor = "current_thread")]
async fn a_session_on_two_roots_is_counted_and_deleted_on_either_for_both() {
    for deleting in [DELETING, OTHER] {
        let (handler, store, _dir, roots) = session_routed_at_a_second_root().await;
        let received = async |route: u16| {
            let status = json!({"method": "session.status", "session_id": "ses"});
            let status = call_dispatch_request_on_channel(&handler, route, status).await;
            status["pass_trace"]["receive_count"].as_u64().unwrap()
        };
        assert_eq!(received(DELETING).await, 1);
        pass_at_the_second_root(&handler).await;
        passes_settled(&handler).await;
        assert_eq!((received(DELETING).await, received(OTHER).await), (2, 2));
        let mut both = roots.map(|root| canonical_root(root).to_str().unwrap().to_owned());
        both.sort();
        assert_eq!(rows_of(&store, "ses").2, both);
        let deleted = call_dispatch_request_on_channel(&handler, deleting, delete_ses()).await;
        assert_eq!(deleted["ok"], json!(true), "{deleted}");
        assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()));
    }
}

/// Two projects hold sessions of one id. A served delete that was for its own project alone leaves what the process holds
/// of the other's: the reading of a message that waits, its end without an answer, a repeat that is still to be told, the
/// memo of what its passes handed in, a hand-in that is on its way, and its model usage, with a run that settles late and
/// new ones. Where the session is proven and has lineage on both, all of that goes. The routes name a person, whose queue
/// is not the project's. Fails for a drop by the id alone, for one by the route's own project alone, and for one that
/// takes a person's queue for a project.
#[tokio::test]
async fn a_served_delete_drops_the_capture_state_of_its_own_projects_and_of_no_other() {
    const ID: &str = "session";
    for is_for_both in [false, true] {
        let config = DaemonConfig {
            statement_reading: crate::config::StatementReadingConfig {
                enabled: true,
                ..Default::default()
            },
            ..capture_config()
        };
        let producer = Arc::new(ProducerState::default());
        let opened = handler_with_store_and_kernel(producer, default_test_config()).await;
        let (handler, store, _dir, project) = opened;
        let other = beside_the_project(&project);
        let [own, theirs] = [(DELETING, &project), (OTHER, &other)].map(|(route, root)| {
            let binding = SessionBinding {
                config: config.clone(),
                principal: Some("alice".to_owned()),
                ..binding_with_harness(root.to_str().unwrap(), "pi", ID)
            };
            handler.bind_route(test_route(route), binding.clone());
            binding
        });

        enqueue(&handler, OTHER, ID, &[("u1", "user", THURSDAY)]).await;
        let next = json!({"method": "memory.capture.next", "session_id": ID, "model": "custom-native/model"});
        let reading = handler.handle_native_capture_next(test_route(OTHER), &next);
        let reading = body(reading.await);
        assert_eq!(
            reading["system"],
            memory_capture::STATEMENT_READING_SYSTEM_PROMPT
        );
        let none = json!({"statements": []}).to_string();
        submit_capture(&handler, OTHER, ID, &reading, none).await;
        let (work, _) = issue(&handler, OTHER, ID).await;
        end_without_answer(&handler, OTHER, ID, &work, "provider_unavailable").await;
        for (binding, memory) in [(&own, "own"), (&theirs, "theirs")] {
            let mut native = handler.native_capture.lock().unwrap();
            native.hold_start_for_test(&binding.reader().reader_key(), memory);
        }
        let pass = |id: &str, text: &str| {
            capture_transform_request(&[capture_ingress(id, "assistant", text, 1)])
        };
        let handed_in = pass("m1", "Use port 4321 for staging.");
        let checkpoint = |request: &TransformRequest| {
            let reserve = metered_decode::unbounded_reserve();
            handler.capture_checkpoint(Arc::clone(&store), &theirs, request, 1, &reserve)
        };
        assert_eq!(checkpoint(&handed_in).unwrap().run().await, 1);
        let on_its_way = checkpoint(&pass("m2", "Use port 4322 for the canary.")).unwrap();
        let usage = &handler.model_usage;
        for binding in [&own, &theirs] {
            let run = usage.prepare_summary(binding).unwrap();
            assert!(run.observe(None).is_some());
        }
        let late = [&own, &theirs].map(|binding| usage.prepare_summary(binding).unwrap());

        if is_for_both {
            let (core, meta) = (CoreState::empty(), ModuleMeta::default());
            store.commit(ID, None, &core, &meta).unwrap();
            for root in [&project, &other] {
                let row = format!(
                    "INSERT INTO transform_session_roots(session_id,project_root,observed_at) VALUES ('{ID}','{}',1);",
                    canonical_root(root).display()
                );
                store.execute_tag_sql_for_test(&row).unwrap();
            }
        }
        delete_session(&handler, DELETING, ID).await;

        let stays = !is_for_both;
        {
            let native = handler.native_capture.lock().unwrap();
            let held = [
                ("the reading", native.held_readings_for_test() == 1),
                ("the end", native.unanswered_for_test() == 1),
                ("the repeat", native.held_repeats_for_test() == ["theirs"]),
                ("what was handed in", checkpoint(&handed_in).is_none()),
                ("the usage", usage.status(&theirs).is_some()),
            ];
            assert_eq!(held, held.map(|(name, _)| (name, stays)), "the other's");
            assert!(stays || native.held_repeats_for_test().is_empty());
        }
        assert_eq!(on_its_way.run().await, usize::from(stays));
        let late = late.map(|run| run.observe(None).is_some());
        assert_eq!(late, [false, stays], "late runs");
        let new = [&own, &theirs].map(|binding| usage.prepare_summary(binding).is_some());
        assert_eq!(new, [false, stays], "new runs");
        assert!(usage.status(&own).is_none());
    }
}
