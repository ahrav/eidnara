//! A `session.delete` that is overtaken by the first pass of another project's session of the same id, or of another
//! person on the same root or a second one, and what a served delete drops of this process.

use super::super::named_files_tests::{NOTES, observed_use, write as write_named_files};
use super::super::question_and_act_tests::{AHEAD_OF_THE_PROOF, ASKED, a_runtime, leave_at};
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
    /// Its Kernel step has run, or was passed over where the daemon expects no Kernel, and its delete in the memory store
    /// has not.
    BehindTheKernelStep,
}

const PLACES: [Place; 2] = [Place::AtTheGate, Place::BehindTheKernelStep];

/// The delete of `ses` on `route` with `beside` run at `place` of it, which is handed what a held gate guards: the
/// delete's answer, or its error's text. A delete that is refused at the gate has not come as far as the other place. One
/// that fails has counted no deletion, and the process holds the roots that it held of the session behind `beside`.
fn deleted_beside(
    runtime: &tokio::runtime::Runtime,
    handler: &Handler,
    (route, place): (u16, Place),
    beside: impl FnOnce(Option<&mut memory_capture::DeletedSessions>),
) -> Value {
    let core = &handler.core;
    let idle = Arc::strong_count(core);
    let counted = || core.source_capture.epoch();
    let roots = || {
        core.transform_session_roots
            .lock()
            .unwrap()
            .get("ses")
            .cloned()
    };
    let ahead = counted();
    let (there, arrived) = std::sync::mpsc::channel();
    let (go, gone) = std::sync::mpsc::channel::<()>();
    let gone = Mutex::new(gone);
    let mut gate = (place == Place::AtTheGate).then(|| core.capture_commit_gate.lock().unwrap());
    let ahead_of_the_sweep = &core.source_capture.before_session_sweep;
    *ahead_of_the_sweep.lock().unwrap() = Some(Arc::new(move || {
        there.send(()).unwrap();
        if place == Place::BehindTheKernelStep {
            let _ = gone.lock().unwrap().recv();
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
    assert_eq!(
        counted(),
        ahead,
        "a deletion that has not come to its sweep"
    );
    beside(gate.as_deref_mut());
    let stands = (counted(), roots());
    drop((gate, go));
    let answer = runtime.block_on(deleting).unwrap();
    *ahead_of_the_sweep.lock().unwrap() = None;
    match answer {
        PreparedOutcome::Error { code, message } => {
            assert!(arrived.try_recv().is_err(), "refused behind the Kernel");
            assert_eq!((counted(), roots()), stands, "{code}");
            json!(format!("{code}: {message}"))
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

/// The first pass of `ses` on `route`, whose rows go from the store as it commits. From here on the session is proven by
/// that live route alone, and for the person that the route names: the process holds its root, and the store nothing.
fn proven_by_its_route_alone(
    runtime: &tokio::runtime::Runtime,
    handler: &Handler,
    store: &Arc<MemoryStore>,
    route: u16,
) {
    let pruned = Arc::clone(store);
    *handler.after_transform_commit.lock().unwrap() = Some(Box::new(move || {
        pruned.delete_session("ses", "no-notes").unwrap();
    }));
    first_pass(runtime, handler, route, request(vec![ck("m1", 1, "a")]));
    runtime.block_on(passes_settled(handler));
    assert_eq!(rows_of(store, "ses"), (None, 0, Vec::new()));
    let bound = handler.facade_binding(test_route(route)).unwrap();
    assert!(handler.process_serves("ses", &bound.reader(), false));
}

/// Another delete of `ses`, sent on `route` and proven there, from its sweep to its purge, under the gate that the test
/// holds.
fn another_delete_ends(
    handler: &Handler,
    store: &MemoryStore,
    route: u16,
    gate: &mut memory_capture::DeletedSessions,
) {
    let own = handler.facade_binding(test_route(route)).unwrap();
    let asked = memory_store::memory_capture::AskedLineage {
        is_proven: true,
        is_marked: true,
    };
    let own = [own.reader().reader_key()];
    let ended = store.delete_session_of("ses", "no-notes", &own, asked, BTreeSet::new(), now_ms());
    let projects = ended.unwrap().expect("its own session").projects;
    let number = handler.source_capture.epoch() + 1;
    gate.insert("ses", number, projects.clone());
    handler.source_capture.count_deletion();
    handler.purge_session_state("ses", "session_delete", &projects);
}

/// A message of `ses` that waits in `queue`, as an earlier build queued it: it gave the session no lineage.
fn a_message_waits(store: &MemoryStore, queue: &str) {
    let message = memory_store::memory_capture::CaptureSource {
        project: queue,
        harness: OPENCODE_HARNESS,
        session_id: "ses",
        message_id: "u1",
        role: "user",
        text: TUESDAY,
    };
    store.enqueue_memory_capture(message, now_ms()).unwrap();
}

/// The texts that wait in `queue`.
fn waiting(store: &MemoryStore, queue: &str) -> Vec<String> {
    let waits = store.pending_memory_captures(queue, OPENCODE_HARNESS, now_ms());
    waits.unwrap().into_iter().map(|job| job.text).collect()
}

/// Project B's first accepted pass for a session id commits during project A's delete of its own session of that id. The
/// delete is refused, and each row of the memory store stands as that pass left it. At the gate nothing has changed: the
/// session's source in the Kernel is live, its message waits, and a failed command and a named file handed off ahead of
/// the delete are recorded. Behind the Kernel step the source is retired, the message that waited has ended, and neither
/// hand-off writes. Without a Kernel there is no such step: the source and the message stand, and the hand-offs still
/// write nothing. Fails for a delete with no read of its own, for a first read behind the fence, for a second one ahead of
/// the Kernel step's end, and for a message that a delete without a Kernel ends ahead of its sweep. That the second stands
/// in the store's transaction is held by the store's own test of what the lineage refuses.
#[test]
fn a_delete_that_another_projects_first_pass_overtakes_is_refused_and_takes_nothing_of_it() {
    for (place, has_a_kernel) in [
        (Place::AtTheGate, true),
        (Place::BehindTheKernelStep, true),
        (Place::BehindTheKernelStep, false),
    ] {
        let runtime = a_runtime();
        let producer = Arc::new(ProducerState::default());
        let opened = handler_with_store_and_kernel(producer, default_test_config());
        let (handler, store, _dir, project) = runtime.block_on(opened);
        let other = beside_the_project(&project);
        let own = failure_binding(&project, "pi", "ses");
        handler.bind_route(test_route(DELETING), own.clone());
        bind_ses(&handler, OTHER, &other);

        // A source in the Kernel of a session that the memory store holds nothing of.
        runtime.block_on(pass_with_a_source(&handler));
        store.delete_session("ses", "no-notes").unwrap();
        handler.purge_session_state("ses", "route_teardown", &BTreeSet::new());
        handler.transform_route_channels.lock().unwrap().clear();

        // A message of the session that waits, as an earlier build queued it with no lineage, and what a failed command and a
        // named file hand off ahead of the delete.
        let waits = [("u1", "user", THURSDAY)];
        runtime.block_on(enqueue(&handler, DELETING, "ses", &waits));
        drop_lineage_rows(&store, None);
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
        // The Kernel stays open, so that the hand-offs could write.
        handler.kernel.set_expected(has_a_kernel);
        let answer = deleted_beside(&runtime, &handler, (DELETING, place), |_| {
            first_pass(&runtime, &handler, OTHER, request(vec![ck("m1", 1, "a")]));
            // The queue takes none of theirs beside the row that waits here, so theirs stands as an earlier build left it.
            let theirs = format!(
                "INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms)
                 VALUES ('theirs','{other_key}','opencode','ses','u1','user','{TUESDAY}',{});",
                now_ms()
            );
            store.execute_tag_sql_for_test(&theirs).unwrap();
            let rows = rows_of(&store, "ses");
            before = Some((rows, held(&handler, &store), live(&kernel, Messages).len()));
        });
        let (rows, held_before, sources) = before.unwrap();
        let root = canonical_root(&other).to_str().unwrap().to_owned();
        assert_eq!((rows.0.is_some(), &rows.2), (true, &vec![root]));
        assert_eq!(
            (answer, rows_of(&store, "ses")),
            (json!(ANOTHER_ROOTS_SESSION), rows),
            "{place:?}: the answer, and the other project's cache row and lineage"
        );
        assert!(held(&handler, &store) == held_before, "{place:?}");
        handler.kernel.set_expected(true);
        let writes = usize::from(place == Place::AtTheGate);
        let stands = usize::from(place == Place::AtTheGate || !has_a_kernel);
        assert_eq!(sources, stands, "{place:?}");
        assert_eq!(live(&kernel, Messages).len(), stands, "{place:?}");
        assert_eq!((pending(&own_key), pending(&other_key)), (stands as i64, 1));
        assert_eq!(runtime.block_on(failure.run()), writes, "{place:?}");
        assert_eq!(write_named_files(&handler, named), writes, "{place:?}");
        assert!(!handler.capture_commit_gate.lock().unwrap().contains("ses"));

        let again = answer_on(&handler, DELETING, delete_ses());
        assert_eq!(runtime.block_on(again), ANOTHER_ROOTS_SESSION);
        let theirs = answer_on(&handler, OTHER, delete_ses());
        assert!(runtime.block_on(theirs).contains("\"ok\":true"));
        assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()));
    }
}

/// A delete that is refused behind its Kernel step has marked the session's live use-outcome record deleted. Fails for a
/// Kernel step that leaves the mark to the sweep, and for a refusal in other words than the ones ahead of the gate.
#[test]
fn a_delete_refused_behind_the_kernel_step_has_marked_the_use_outcome_records() {
    let runtime = a_runtime();
    let recorded = super::super::use_outcome_lifecycle_tests::served_handler();
    let (handler, store, _dir, project) = runtime.block_on(recorded);
    store.delete_session("ses", "no-notes").unwrap();
    handler.purge_session_state("ses", "route_teardown", &BTreeSet::new());
    handler.transform_route_channels.lock().unwrap().clear();
    bind_ses(&handler, OTHER, &beside_the_project(&project));
    let is_marked = || {
        let records = super::super::use_outcome_writer_tests::served(&handler, &project);
        assert_eq!(records.len(), 1);
        records[0].serve.deleted_at.is_some()
    };
    assert!(!is_marked());
    let behind = (DELETING, Place::BehindTheKernelStep);
    let answer = deleted_beside(&runtime, &handler, behind, |_| {
        first_pass(&runtime, &handler, OTHER, request(vec![ck("m1", 1, "a")]));
    });
    assert_eq!((answer, is_marked()), (json!(ANOTHER_ROOTS_SESSION), true));
}

/// A session that a live route alone proves, with nothing stored, and in which another project's or another person's user has
/// typed meanwhile, also with a pass behind it, is that one's: the delete on the live route is refused, and what the other
/// has stands. Fails for a delete that takes the other's lineage row or stored state for what is stored behind its own proof,
/// and for one that asks for the root alone.
#[test]
fn a_delete_let_in_by_its_live_route_alone_takes_nothing_of_the_sessions_later_owner() {
    for (is_another_project, has_passed) in
        [(true, false), (true, true), (false, false), (false, true)]
    {
        let case = format!("another project: {is_another_project}, with a pass: {has_passed}");
        let runtime = a_runtime();
        let producer = Arc::new(ProducerState::default());
        let opened = handler_with_store_and_kernel(producer, default_test_config());
        let (handler, store, _dir, project) = runtime.block_on(opened);
        let bind = |route: u16, root: &Path, person: &str| {
            let binding = SessionBinding {
                principal: Some(person.to_owned()),
                ..failure_binding(root, "pi", "ses")
            };
            handler.bind_route(test_route(route), binding.clone());
            binding.reader().reader_key()
        };
        bind(DELETING, &project, "alice");
        proven_by_its_route_alone(&runtime, &handler, &store, DELETING);
        let theirs = if is_another_project {
            bind(OTHER, &beside_the_project(&project), "alice")
        } else {
            bind(OTHER, &project, "bob")
        };
        // The queue refuses what the other offers while the first route's proof stands, so the message is put there.
        let reader = handler.facade_binding(test_route(OTHER)).unwrap().reader();
        let route = route_lineage(&reader, None).unwrap();
        let route = store.capture_route("ses", route, || false).unwrap();
        let source = memory_store::memory_capture::CaptureSource {
            project: &theirs,
            harness: "pi",
            session_id: "ses",
            message_id: "u1",
            role: "user",
            text: TUESDAY,
        };
        let beside = Default::default();
        let typed =
            store.enqueue_memory_capture_fragment(source, beside, None, Some(&route), now_ms());
        typed.unwrap();
        if has_passed {
            first_pass(&runtime, &handler, OTHER, request(vec![ck("x1", 1, "b")]));
            runtime.block_on(passes_settled(&handler));
        }
        let rows = rows_of(&store, "ses");
        assert_eq!((rows.0.is_some(), rows.2.len()), (has_passed, 2), "{case}");

        // At the gate, so ahead of the Kernel's step: a refusal behind it fails in the helper.
        let gate = (DELETING, Place::AtTheGate);
        let answer = deleted_beside(&runtime, &handler, gate, |_| {});
        assert_eq!(answer, json!(ANOTHER_ROOTS_SESSION), "{case}");
        assert_eq!(rows_of(&store, "ses"), rows, "{case}");
        let waits = store.memory_capture_status(&theirs).unwrap().pending;
        assert_eq!(waits, 1, "{case}");
    }
}

/// A delete that asks while its route is live, of a session whose rows have gone from the store, and of one whose last pass a
/// delete overtook. The first is let in by that route alone; of the second the process holds no proof, and nothing refuses
/// it. The route closes, and another project's first pass commits: the delete is refused, and that session stands with its
/// waiting message. A first pass of its own project refuses it nothing, and the delete then takes the messages of its own
/// route and leaves the other project's. Fails for a proof that settles the root with no row behind it, at either read, and
/// for one that lets the write ahead of the Kernel's step, or the sweep, take every queue.
#[test]
fn a_proof_with_nothing_stored_behind_it_takes_nothing_of_another_projects_session() {
    for place in PLACES {
        for (is_overtaken, passing) in [
            (false, OTHER),
            (true, OTHER),
            (false, DELETING),
            (true, DELETING),
        ] {
            let case = format!("{place:?}, overtaken: {is_overtaken}, beside {passing}");
            let runtime = a_runtime();
            let producer = Arc::new(ProducerState::default());
            let opened = handler_with_store_and_kernel(producer, default_test_config());
            let (handler, store, _dir, project) = runtime.block_on(opened);
            let other = beside_the_project(&project);
            bind_ses(&handler, DELETING, &project);
            let window = || request(vec![ck("m1", 1, "a")]);
            let (deleting, pruned) = (Arc::clone(&handler.core), Arc::clone(&store));
            *handler.after_transform_commit.lock().unwrap() = Some(Box::new(move || {
                if is_overtaken {
                    let deleted = std::thread::spawn(move || {
                        let delete = delete_ses();
                        let deleted =
                            deleting.handle_session_delete_value(test_route(DELETING), &delete);
                        a_runtime().block_on(deleted)
                    });
                    assert_eq!(tool_body(deleted.join().unwrap())["ok"], json!(true));
                } else {
                    pruned.delete_session("ses", "no-notes").unwrap();
                }
            }));
            first_pass(&runtime, &handler, DELETING, window());
            runtime.block_on(passes_settled(&handler));
            assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()), "{case}");
            let own = canonical_root(&project);
            let is_proven = handler.process_proves_session("ses", &own, false);
            assert_eq!(is_proven, !is_overtaken, "{case}");
            let queue = capture_key(&other);
            a_message_waits(&store, &queue);

            let mut rows = None;
            let answer = deleted_beside(&runtime, &handler, (DELETING, place), |_| {
                if passing == OTHER {
                    handler.unbind_route(test_route(DELETING));
                    bind_ses(&handler, OTHER, &other);
                }
                first_pass(&runtime, &handler, passing, window());
                rows = Some(rows_of(&store, "ses"));
            });
            if passing == OTHER {
                assert_eq!(
                    (answer, Some(rows_of(&store, "ses"))),
                    (json!(ANOTHER_ROOTS_SESSION), rows),
                    "{case}"
                );
            } else {
                assert_eq!(answer["ok"], json!(true), "{case}: {answer}");
                assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()), "{case}");
            }
            assert_eq!(waiting(&store, &queue), [TUESDAY], "{case}");
        }
    }
}

/// A live route alone proves the session, and the first passes of its project and of another one both commit while the
/// delete waits, the other's let in by a window that shows the stored message. The store then holds lineage of the
/// session on both roots, and the delete carries no proof into its sweep: it answers `ok`, takes the shared rows and its
/// own project's queue, and is for its own project alone. The other project's message still waits, and a later
/// `memory.capture` names a job for the other project and none for the route's own. Fails for a delete that carries the
/// bare proof, which takes that message, and for one that counts a project by its stored lineage though it has not
/// taken every queue, which keeps the other project's later message out.
#[test]
fn a_delete_with_nothing_stored_behind_its_proof_is_for_its_own_project_beside_two_first_passes() {
    for place in PLACES {
        let runtime = a_runtime();
        let producer = Arc::new(ProducerState::default());
        let opened = handler_with_store_and_kernel(producer, default_test_config());
        let (handler, store, _dir, project) = runtime.block_on(opened);
        let other = beside_the_project(&project);
        for (route, root) in [(DELETING, &project), (OTHER, &other)] {
            let binding = SessionBinding {
                config: capture_config(),
                ..binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, "ses")
            };
            handler.bind_route(test_route(route), binding);
        }
        proven_by_its_route_alone(&runtime, &handler, &store, DELETING);
        let queue = capture_key(&other);
        a_message_waits(&store, &queue);

        let answer = deleted_beside(&runtime, &handler, (DELETING, place), |_| {
            let begins = request(vec![ck("m1", 1, "a")]);
            first_pass(&runtime, &handler, DELETING, begins);
            let shows_it = request(vec![ck("m1", 1, "a"), ck("m2", 2, "b")]);
            first_pass(&runtime, &handler, OTHER, shows_it);
            assert_eq!(rows_of(&store, "ses").2.len(), 2, "{place:?}");
        });
        assert_eq!(answer["ok"], json!(true), "{place:?}: {answer}");
        assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()), "{place:?}");
        assert_eq!(waiting(&store, &queue), [TUESDAY], "{place:?}");
        let later = [("u2", "user", THURSDAY)];
        let named = [OTHER, DELETING].map(|route| {
            let jobs = runtime.block_on(enqueue(&handler, route, "ses", &later));
            jobs.len()
        });
        assert_eq!(named, [1, 0], "{place:?}: the other project's, the route's");
    }
}

/// Alice's live route alone proves the session, with her mark. While her delete waits, that route closes, and bob's
/// first pass on the root commits: his pass is refused for as long as the process holds her mark. Her delete carries
/// neither the root nor her mark into its two reads, answers `session_unresolved`, and his rows stand. Fails for a delete
/// that carries a proof with nothing stored behind it, which takes his session.
#[test]
fn a_delete_with_nothing_stored_behind_its_mark_is_refused_by_another_persons_first_pass() {
    for place in PLACES {
        let runtime = a_runtime();
        let producer = Arc::new(ProducerState::default());
        let (handler, store, _dir, root) = handler_with_store(producer, default_test_config());
        let bind = |route: u16, person: &str| {
            let mut binding = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, "ses");
            binding.principal = Some(person.to_owned());
            handler.bind_route(test_route(route), binding);
        };
        bind(HERS, "alice");
        proven_by_its_route_alone(&runtime, &handler, &store, HERS);

        let mut rows = None;
        let answer = deleted_beside(&runtime, &handler, (HERS, place), |_| {
            handler.unbind_route(test_route(HERS));
            bind(HIS, "bob");
            first_pass(&runtime, &handler, HIS, request(vec![ck("m1", 1, "a")]));
            rows = Some(rows_of(&store, "ses"));
        });
        let rows = rows.unwrap();
        assert_eq!(rows.2, root_values(&root, &[BOBS_TERM]), "{place:?}");
        assert_eq!(
            (answer, rows_of(&store, "ses")),
            (json!(ANOTHER_ROOTS_SESSION), rows),
            "{place:?}: the answer, and his session"
        );
    }
}

/// Bob's first accepted pass marks the session during alice's delete, on her root or on a second one: of a session that a
/// route naming nobody made, which her
/// delete was let in to by its root, and of one that begins with his pass. Hers is refused, and his session stands. A pass
/// of her own refuses her nothing, nor does one of his a route that names nobody, as outside the race. Fails for a read
/// in either place that asks for the root alone or for the marks on her root alone, and for one that refuses for each row
/// it finds. It runs with no Kernel;
/// `a_delete_refused_for_another_persons_pass_ends_the_routes_own_messages_alone` runs with one.
#[test]
fn a_delete_that_another_persons_first_pass_overtakes_is_refused_and_takes_nothing_of_it() {
    for place in PLACES {
        for (deleting, passing, term, is_served) in [
            (HERS, HIS, BOBS_TERM, false),
            (HERS, HIS_ELSEWHERE, BOBS_TERM, false),
            (HERS, HER_SECOND, ALICES_TERM, true),
            (NOBODYS, HIS, BOBS_TERM, true),
        ] {
            for is_made in [false, true] {
                let case = format!("{place:?}, {deleting} beside {passing}, {is_made}");
                let runtime = a_runtime();
                let (handler, store, dir, root) = if is_made {
                    runtime.block_on(session_made_by(NOBODYS, default_test_config()))
                } else {
                    let producer = Arc::new(ProducerState::default());
                    let opened = handler_with_store(producer, default_test_config());
                    bind_persons(&opened.0, &opened.3, &default_test_config());
                    opened
                };
                let second = bind_elsewhere(&handler, dir.path(), &default_test_config());
                let window = longer_window();
                let mut before = None;
                let answer = deleted_beside(&runtime, &handler, (deleting, place), |_| {
                    first_pass(&runtime, &handler, passing, window);
                    before = Some((rows_of(&store, "ses"), held(&handler, &store)));
                });
                let (rows, held_before) = before.unwrap();
                let mut expected = match passing {
                    HIS_ELSEWHERE if is_made => {
                        [root_values(&second, &[term]), root_values(&root, &[])].concat()
                    }
                    HIS_ELSEWHERE => root_values(&second, &[term]),
                    _ => root_values(&root, &[term]),
                };
                expected.sort();
                assert_eq!(rows.2, expected, "{case}");
                if is_served {
                    assert_eq!(answer["ok"], json!(true), "{case}: {answer}");
                    assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()), "{case}");
                    continue;
                }
                assert_eq!(
                    (answer, rows_of(&store, "ses")),
                    (json!(ANOTHER_ROOTS_SESSION), rows),
                    "{case}: the answer, and the other person's session"
                );
                assert!(held(&handler, &store) == held_before, "{case}");
            }
        }
    }
}

/// A session that a route naming nobody made, on a handler with a Kernel, and four messages of its id that wait: alice's,
/// nobody's and bob's in her project, and one of another project, whose route is `OTHER_PROJECTS`, with a frozen plan.
/// `HERS` has no mark, but where `is_hers`.
async fn four_messages_wait(
    is_hers: bool,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, [String; 2]) {
    let producer = Arc::new(ProducerState::default());
    let opened = handler_with_store_and_kernel(producer, default_test_config()).await;
    let (handler, store, dir, project) = opened;
    bind_persons(&handler, &project, &capture_config());
    let other = beside_the_project(&project);
    let binding = SessionBinding {
        config: capture_config(),
        ..binding_with_harness(other.to_str().unwrap(), OPENCODE_HARNESS, "ses")
    };
    handler.bind_route(test_route(OTHER_PROJECTS), binding);
    let maker = if is_hers { HERS } else { NOBODYS };
    accepted_pass(&handler, maker, request(vec![ck("m1", 1, "a")])).await;
    assert_eq!(rows_of(&store, "ses").2.len(), 1 + usize::from(is_hers));
    let [own, theirs] = [&project, &other].map(|root| capture_key(root));
    let his = format!("{own}:{BOBS_TERM}");
    let hers = format!("{own}:{ALICES_TERM}");
    for (id, queue) in [
        ("hers", &hers),
        ("nobodys", &own),
        ("his", &his),
        ("theirs", &theirs),
    ] {
        let row = format!(
            "INSERT INTO memory_capture_jobs(job_id,project,harness,session_id,message_id,role,text,created_at_ms)
             VALUES ('{}','{queue}','{OPENCODE_HARNESS}','ses','{id}','user','{THURSDAY}',{});",
            crate::sha256_hex(id.as_bytes()),
            now_ms()
        );
        store.execute_tag_sql_for_test(&row).unwrap();
    }
    let waits = store.pending_memory_captures(&theirs, OPENCODE_HARNESS, now_ms());
    let frozen = store.prepare_memory_capture(waits.unwrap()[0].row(), PLAN);
    assert_eq!(frozen.unwrap().as_deref(), Some(PLAN));
    (handler, store, dir, [his, theirs])
}

/// The route of the other project in the tests of persons.
const OTHER_PROJECTS: u16 = 12;
const PLAN: &str = r#"{"version":3,"model":"custom-native/model","existing":[],"memories":[]}"#;
/// The four rows of [`four_messages_wait`] behind a write that took the first two of them.
fn two_are_spared() -> String {
    let ended = "hers|||dropped_by_user\nnobodys|||dropped_by_user";
    format!("{ended}\nhis|{THURSDAY}||waits\ntheirs|{THURSDAY}|{PLAN}|waits")
}

/// The messages that the queue holds. The marks that a deletion leaves are none.
fn messages_left(store: &MemoryStore) -> i64 {
    let rows = "SELECT COUNT(*) FROM memory_capture_jobs WHERE message_id<>''";
    let left = store.with_conn_for_test(|conn| conn.query_row(rows, [], |row| row.get(0)));
    left.unwrap()
}

/// Bob's message is handed out, and the other project's plan is published at the next request for work.
async fn assert_the_spared_go_on(handler: &Handler, store: &MemoryStore, theirs: &str) {
    let (_, prompt) = issue(handler, HIS, "ses").await;
    assert_eq!(prompt_texts(&prompt), [THURSDAY]);
    let next = json!({"method": "memory.capture.next", "session_id": "ses", "model": "custom-native/model"});
    let next = handler.handle_native_capture_next(test_route(OTHER_PROJECTS), &next);
    assert_eq!(body(next.await)["state"], "ready");
    let status = store.memory_capture_status(theirs).unwrap();
    assert_eq!((status.pending, status.completed), (0, 1));
}

/// Alice deletes a session of which she has no mark, so bob's first pass can still have her refused behind the Kernel's
/// step. Where it does, the write ahead of that step has ended her message and nobody's, and bob's and the other
/// project's go on. With no pass those two stand until the store's delete, which then takes all four and counts each
/// once, and one that is handed out between the two writes stores nothing. Fails for a write that takes what only the
/// store's delete may, and for a served delete that forgets the project of a message that the write spared.
#[test]
fn a_delete_refused_for_another_persons_pass_ends_the_routes_own_messages_alone() {
    for beside in ["his pass", "nothing", "his claim"] {
        let runtime = a_runtime();
        let (handler, store, _dir, [_, theirs]) = runtime.block_on(four_messages_wait(false));
        let messages = || super::super::source_capture_tests::queued_messages(&store);
        let ended = || {
            let overview = store.memory_capture_overview(now_ms(), &HashSet::new());
            overview.unwrap().ended_since_open
        };
        let ended_before = ended();
        let mut claimed = None;
        let behind = (HERS, Place::BehindTheKernelStep);
        let answer = deleted_beside(&runtime, &handler, behind, |_| {
            assert_eq!(messages(), two_are_spared(), "{beside}");
            match beside {
                "his pass" => {
                    let window = request(vec![ck("m1", 1, "a"), ck("m2", 2, "b")]);
                    first_pass(&runtime, &handler, HIS, window);
                }
                "his claim" => claimed = Some(runtime.block_on(issue(&handler, HIS, "ses")).0),
                _ => {}
            }
        });
        if beside == "his pass" {
            assert_eq!(answer, json!(ANOTHER_ROOTS_SESSION));
            assert_eq!(messages(), two_are_spared());
            assert!(!handler.capture_commit_gate.lock().unwrap().contains("ses"));
            runtime.block_on(assert_the_spared_go_on(&handler, &store, &theirs));
            continue;
        }
        assert_eq!(answer["ok"], json!(true), "{beside}: {answer}");
        assert_eq!(
            (messages_left(&store), ended() - ended_before),
            (0, 4),
            "{beside}"
        );
        let later = [("u2", "user", TUESDAY)];
        let later = runtime.block_on(enqueue(&handler, OTHER_PROJECTS, "ses", &later));
        assert_eq!(later, [""; 0], "{beside}");
        if let Some(work) = claimed {
            let kernel = handler.kernel.kernel_store().unwrap();
            let tip = kernel.tip().unwrap();
            let fact = json!({"category": "PROJECT_RULES", "content": THURSDAY, "quote": THURSDAY, "speaker": "user"});
            let decision = json!({"message_id": "source_1", "memories": [fact]});
            let output = json!({"version": 1, "decisions": [decision]}).to_string();
            let submission = json!({"method": "memory.capture.submit", "session_id": "ses",
                "lease": work["lease"], "model": work["model"], "output": output});
            let submitted = handler.handle_native_capture_submit(test_route(HIS), &submission);
            runtime.block_on(submitted);
            assert_eq!(kernel.tip().unwrap(), tip, "the answer stores nothing");
        }
    }
}

/// A delete that is cut between the stores leaves waiting what only the store's delete may take, unless alice's own mark
/// stands on the deleting route's root, under its present name or an earlier spelling: bob's message is handed out and the
/// other project's plan is published. The delete sent again takes what is left of them. With that mark the cut delete has
/// ended all four. Where her mark stands on another root alone nobody can have her refused either, and the cut delete spares
/// the two all the same, as the comment at `takes_all` says, also where bob's mark stands on the deleting route's root under
/// an earlier spelling. Fails for a write that goes by the proof of the root alone,
/// for one that always spares them, for one that takes a mark of any root for one on the route's, for one that looks for
/// her mark under the root's present name alone, and for one that takes another person's mark on the root for hers.
#[cfg(unix)]
#[tokio::test]
async fn a_cut_delete_leaves_other_queues_messages_without_her_mark_on_its_root() {
    let his_too = "on another root, and his under an earlier spelling";
    for (her_mark, go_on) in [
        ("none", true),
        ("none", false),
        ("on another root", true),
        ("on another root", false),
        (his_too, false),
        ("under an earlier spelling", false),
        ("on this root", false),
    ] {
        let is_hers = ["under an earlier spelling", "on this root"].contains(&her_mark);
        let (handler, store, _dir, [_, theirs]) = four_messages_wait(is_hers).await;
        let binding = handler.facade_binding(test_route(HERS)).unwrap();
        let root = binding.reader().root().to_path_buf();
        if ["on another root", his_too].contains(&her_mark) {
            store_mark(&store, &beside_the_project(&root), ALICES_TERM);
        }
        if her_mark == his_too {
            store_mark(&store, &root, BOBS_TERM);
        }
        if ["under an earlier spelling", his_too].contains(&her_mark) {
            stand_under_an_earlier_spelling(&store, &root);
            handler.transform_session_roots.lock().unwrap().clear();
        }
        let messages = || super::super::source_capture_tests::queued_messages(&store);
        let stop = &handler.source_capture.stop_after_retirement;
        stop.store(true, Ordering::Release);
        let stopped = answer_on(&handler, HERS, delete_ses()).await;
        assert!(
            stopped.starts_with("injected_stop"),
            "{her_mark}: {stopped}"
        );
        if is_hers {
            let ended =
                ["hers", "nobodys", "his", "theirs"].map(|id| format!("{id}|||dropped_by_user"));
            assert_eq!(messages(), ended.join("\n"), "{her_mark}");
            continue;
        }
        assert_eq!(messages(), two_are_spared(), "{her_mark}");
        if go_on {
            assert_the_spared_go_on(&handler, &store, &theirs).await;
            continue;
        }
        let again = answer_on(&handler, HERS, delete_ses()).await;
        assert!(again.contains("\"ok\":true"), "{her_mark}: {again}");
        assert_eq!(messages_left(&store), 0, "{her_mark}");
    }
}

/// A refused delete that is sent again is refused ahead of any change for as long as the rule refuses it, and served once
/// the route's own root has lineage, or the route's person a mark of theirs on whatever root, beside the other rows that
/// refused it. Fails for a rule by which the other root's row or the other person's mark alone decides.
#[tokio::test(flavor = "current_thread")]
async fn a_refused_deletes_repeat_goes_by_what_stands_then() {
    for (made_by, deleting) in [(NOBODYS, NOBODYS_ELSEWHERE), (HIS, HERS)] {
        let (handler, store, dir, root) = session_made_by(made_by, default_test_config()).await;
        let second = bind_elsewhere(&handler, dir.path(), &default_test_config());
        for _ in 0..2 {
            assert_refused_to(&handler, &store, deleting, delete_ses()).await;
        }
        if deleting == HERS {
            store_mark(&store, &second, ALICES_TERM);
        } else {
            accepted_pass(&handler, deleting, longer_window()).await;
        }
        let rows = rows_of(&store, "ses").2;
        let term = (made_by == HIS).then_some(BOBS_TERM);
        let stands = root_values(&root, term.as_slice());
        assert!(stands.iter().all(|row| rows.contains(row)), "{rows:?}");
        let deleted = answer_on(&handler, deleting, delete_ses()).await;
        assert!(deleted.contains("\"ok\":true"), "{deleting}: {deleted}");
        assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()));
    }
}

/// Moves the session's lineage rows of `root` to the name of a link beside it that leads there.
#[cfg(unix)]
fn stand_under_an_earlier_spelling(store: &MemoryStore, root: &Path) {
    let link = root.with_file_name("earlier");
    std::os::unix::fs::symlink(root, &link).unwrap();
    let root = canonical_root(root);
    let [root, link] = [&root, &link].map(|path| path.to_str().unwrap().to_owned());
    let moved = format!(
        "UPDATE transform_session_roots SET project_root = replace(project_root, '{root}', '{link}');"
    );
    store.execute_tag_sql_for_test(&moved).unwrap();
}

/// Alice's second delete asks while her first is under way, and bob's first pass begins a session of the id on the same
/// root behind the first. The second is refused, whether it asked ahead of the first one's end or in its wake, where the
/// first has let go of the gate and not yet dropped all that the process holds. Fails for a mark that outlives the deletion
/// of its session, and for roots that outlive the first delete's hold of the gate. On one root a proof that outlives it
/// changes no answer: `a_deletion_let_in_ahead_of_another_one_takes_no_message_of_a_session_begun_between_them` fails for
/// that.
#[test]
fn a_delete_let_in_by_a_session_that_is_gone_takes_nothing_of_the_next_persons() {
    for is_in_its_wake in [false, true] {
        let runtime = a_runtime();
        let made = session_made_by(HERS, default_test_config());
        let (handler, store, _dir, _root) = runtime.block_on(made);
        let first = is_in_its_wake.then(|| {
            // The first delete waits here once it has let go of the gate.
            let stopped = handler.reattaching_sessions.lock().unwrap();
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
                another_delete_ends(&handler, &store, HERS, gate.unwrap());
            }
            first_pass(&runtime, &handler, HIS, stored_window());
            rows = Some(rows_of(&store, "ses"));
        });
        assert_eq!(
            (answer, Some(rows_of(&store, "ses"))),
            (json!(ANOTHER_ROOTS_SESSION), rows),
            "in its wake: {is_in_its_wake}"
        );
    }
}

/// A delete of a stored session that is proven on its route's project waits at the gate. Another delete of the session
/// ends, and behind it the route's own project begins a session of the id with a pass, and a message of another project
/// under the id waits. The first delete carries no proof of the session that is gone: it answers `ok`, takes the rows
/// that its own project has made since, and the other project's message still waits. Fails for a delete that carries its
/// proof past another deletion's end, which takes every queue of the id.
#[test]
fn a_delete_behind_another_ones_end_takes_its_own_projects_queue_alone() {
    let runtime = a_runtime();
    let producer = Arc::new(ProducerState::default());
    let opened = handler_with_store_and_kernel(producer, default_test_config());
    let (handler, store, _dir, project) = runtime.block_on(opened);
    bind_ses(&handler, DELETING, &project);
    let window = || request(vec![ck("m1", 1, "a")]);
    first_pass(&runtime, &handler, DELETING, window());
    runtime.block_on(passes_settled(&handler));
    assert!(rows_of(&store, "ses").0.is_some());
    let queue = capture_key(&beside_the_project(&project));
    let at_the_gate = (DELETING, Place::AtTheGate);
    let answer = deleted_beside(&runtime, &handler, at_the_gate, |gate| {
        another_delete_ends(&handler, &store, DELETING, gate.unwrap());
        first_pass(&runtime, &handler, DELETING, window());
        assert!(rows_of(&store, "ses").0.is_some());
        a_message_waits(&store, &queue);
    });
    assert_eq!(answer["ok"], json!(true), "{answer}");
    assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()));
    assert_eq!(waiting(&store, &queue), [TUESDAY]);
}

/// Where a read by which the delete goes on fails, the delete says so and takes no row of the session. At the gate it has
/// changed nothing: the source in the Kernel is live, its message waits, and a failed command handed off ahead of it is
/// recorded. In the memory store's delete the Kernel step stands: the source is retired, the message has ended, and the
/// failed command is not recorded. Fails for a delete that goes on without that read's answer, for one that raises its
/// fence ahead of the first, and for one that answers for the second as for the first.
#[test]
fn a_delete_whose_read_fails_takes_no_row_of_the_session() {
    for place in PLACES {
        let runtime = a_runtime();
        let producer = Arc::new(ProducerState::default());
        let opened = handler_with_store_and_kernel(producer, default_test_config());
        let (handler, store, _dir, project) = runtime.block_on(opened);
        let own = failure_binding(&project, "pi", "ses");
        handler.bind_route(test_route(DELETING), own.clone());
        runtime.block_on(pass_with_a_source(&handler));
        let waits = [("u1", "user", THURSDAY)];
        runtime.block_on(enqueue(&handler, DELETING, "ses", &waits));
        let ran = [failed_run("call-1", "cargo test -p api", 1_000)];
        let failure = handler.failure_checkpoint(&own, &command_window("ses", &ran));
        let rename = |from: &str, to: &str| {
            let rename = format!("ALTER TABLE {from} RENAME TO {to}");
            store.execute_tag_sql_for_test(&rename).unwrap();
        };
        let rows = rows_of(&store, "ses");
        assert!(rows.0.is_some() && rows.2.len() == 1, "{rows:?}");
        let answer = deleted_beside(&runtime, &handler, (DELETING, place), |_| {
            rename("transform_session_roots", "unread");
        });
        rename("unread", "transform_session_roots");
        let (code, stands) = match place {
            Place::AtTheGate => ("store_unavailable: ", 1),
            Place::BehindTheKernelStep => ("store_write_failed: ", 0),
        };
        assert!(answer.as_str().unwrap().starts_with(code), "{answer}");
        assert_eq!(rows_of(&store, "ses"), rows, "{place:?}");
        let queue = store.memory_capture_status(&capture_key(&project));
        assert_eq!(queue.unwrap().pending, stands, "{place:?}");
        let kernel = handler.kernel.kernel_store().unwrap();
        let stands = stands as usize;
        assert_eq!(live(&kernel, Messages).len(), stands, "{place:?}");
        assert_eq!(runtime.block_on(failure.unwrap().run()), stands);
    }
}

/// A pass of the session on `DELETING` whose message is a source in the Kernel.
async fn pass_with_a_source(handler: &Handler) {
    let said = json!({"id": "pi-u1", "type": "message", "parentId": null, "message": {
        "role": "user", "content": "list the files", "timestamp": 1_000}});
    let said = pi_request(&[said], "base-1");
    super::super::source_capture_tests::pass_on(handler, test_route(DELETING), said).await;
    settle(handler).await;
    passes_settled(handler).await;
}

/// A delete that nothing overtakes goes by the lineage rule's answer alone, which the two reads change nothing of: of a session with no lineage; of one whose
/// root's row is gone and whose mark is left, but for another person's route, which the lineage rule refuses; of one whose
/// root and mark stand under an earlier spelling
/// of the directory, also beside another person's mark under today's; and of one whose directory was gone at the route's
/// bind, whose root and mark stand under the directory's own name. Fails for a mark that is read as another root, and for a
/// comparison by value where the root is proven.
#[cfg(unix)]
#[tokio::test(flavor = "current_thread")]
async fn a_delete_that_nothing_overtakes_is_answered_by_the_lineage_rule_alone() {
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
        if route == HIS {
            assert_refused_to(&handler, &store, route, delete_ses()).await;
            continue;
        }
        assert_served(&handler, &store, route, "a mark alone").await;
    }
    for is_beside_his in [false, true] {
        let earlier = |store: &MemoryStore, root: &Path| {
            stand_under_an_earlier_spelling(store, root);
            if is_beside_his {
                let root = canonical_root(root);
                let own = format!(
                    "INSERT INTO transform_session_roots(session_id, project_root, observed_at) VALUES ('ses', '{}', 1);",
                    root.display()
                );
                store.execute_tag_sql_for_test(&own).unwrap();
                store_mark(store, &root, BOBS_TERM);
            }
        };
        let (handler, store, _dir) = at_a_restart(&earlier).await;
        assert_served(&handler, &store, HERS, "an earlier spelling").await;

        let (_, store, dir, root) = session_made_by(HERS, default_test_config()).await;
        if is_beside_his {
            store_mark(&store, &root, BOBS_TERM);
        }
        std::os::unix::fs::symlink(dir.path(), dir.path().join("home")).unwrap();
        std::fs::remove_dir_all(&root).unwrap();
        let gone = dir.path().join("home").join(root.file_name().unwrap());
        let handler = restarted_with_persons(&store, &gone);
        assert_served(&handler, &store, HERS, "a root that was gone").await;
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
/// new ones. The other's messages were queued by an earlier build, so nothing refuses the delete. Where the session is proven
/// and has lineage on both, all of that goes. The routes name a person, whose queue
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
        // The first checkpoint has let go of the memo, and this one holds it.
        let pins = || handler.capture_memo.lock().unwrap().pins_for_test();
        assert_eq!(pins(), [1]);
        let usage = &handler.model_usage;
        for binding in [&own, &theirs] {
            let run = usage.prepare_summary(binding).unwrap();
            assert!(run.observe(None).is_some());
        }
        let late = [&own, &theirs].map(|binding| usage.prepare_summary(binding).unwrap());

        let earlier = "DELETE FROM transform_session_roots";
        store.execute_tag_sql_for_test(earlier).unwrap();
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
                (
                    "the usage",
                    json!(usage.status(&theirs))["session"].is_array(),
                ),
            ];
            assert_eq!(held, held.map(|(name, _)| (name, stays)), "the other's");
            assert!(stays || native.held_repeats_for_test().is_empty());
        }
        assert_eq!(on_its_way.run().await, usize::from(stays));
        assert_eq!(pins(), [0]);
        let queued = queued_texts(&store, &theirs.reader().reader_key());
        let is_queued = (queued.iter()).any(|text| text == "Use port 4322 for the canary.");
        assert_eq!(is_queued, stays, "{queued:?}");
        let late = late.map(|run| run.observe(None).is_some());
        assert_eq!(late, [false, stays], "late runs");
        let new = [&own, &theirs].map(|binding| usage.prepare_summary(binding).is_some());
        assert_eq!(new, [false, stays], "new runs");
        assert!(usage.status(&own).is_none());
    }
}

type Beside = Box<dyn FnOnce(&tokio::runtime::Runtime, &Handler) + Send>;

/// `beside` as a hook, which runs it on a thread and a runtime of its own.
fn on_its_own_thread(handler: &Arc<Handler>, beside: Beside) -> Box<dyn FnOnce() + Send> {
    let core = Arc::clone(handler);
    Box::new(move || {
        let beside = std::thread::spawn(move || beside(&a_runtime(), &core));
        beside.join().unwrap();
    })
}

fn answered_ok(runtime: &tokio::runtime::Runtime, handler: &Handler, route: u16, request: Value) {
    let answer = runtime.block_on(answer_on(handler, route, request));
    assert!(answer.contains("\"ok\":true"), "{answer}");
}

fn holds_a_root(handler: &Handler) -> bool {
    let roots = handler.transform_session_roots.lock().unwrap();
    roots.get("ses").is_some_and(|roots| !roots.is_empty())
}

/// A pass is held while a delete takes the session, its route closes and a call of another project, which takes no turn in
/// the session's lane as a pass would, begins a session of the id. It ends behind them, and the process holds no root of its
/// project then: that project's next status and delete are refused, and the rows and the message that waits stand. It is so
/// too where the process held the root ahead of the pass, by an earlier one: the delete was of that session. A pass that
/// commits is held behind its commit, and also directly ahead of its hold of the process's map, behind everything else
/// that it does with the count of deletes. A pass that commits nothing is held behind its last lineage question. There it
/// is refused, also on a route that names a person, whose mark such a pass writes by itself; and where no other session
/// has begun, it is accepted and leaves no root. It rejects a root that is written with no look at the count of deletes,
/// by which that delete takes both, a count of deletes that is read behind the question, one that is read ahead of the
/// hold of the map, and a proof held ahead of the pass that is written back behind it.
#[test]
fn a_pass_that_a_delete_overtook_leaves_no_proof() {
    let (behind_its_commit, ahead_of_the_map) = (false, true);
    for (is_held, commits, begins, person, held_at) in [
        (false, true, true, None, behind_its_commit),
        (true, true, true, None, behind_its_commit),
        (false, true, true, None, ahead_of_the_map),
        (false, false, true, None, behind_its_commit),
        (false, false, true, Some("alice"), behind_its_commit),
        (false, false, false, None, behind_its_commit),
    ] {
        let runtime = a_runtime();
        let (handler, store, _dir, project) =
            handler_with_store(Arc::new(ProducerState::default()), default_test_config());
        let handler = Arc::new(handler);
        let other = beside_the_project(&project);
        let queue = capture_key(&other);
        let mut binding = binding_with_harness(project.to_str().unwrap(), OPENCODE_HARNESS, "ses");
        binding.principal = person.map(str::to_owned);
        handler.bind_route(test_route(DELETING), binding.clone());
        let mut window = request(vec![ck("m1", 1, "a")]);
        if is_held {
            runtime.block_on(accepted_pass(&handler, DELETING, window));
            assert!(holds_a_root(&handler));
            window = request(vec![ck("m1", 1, "a"), ck("m2", 2, "b")]);
        }
        let (stored, root, waits_in) = (Arc::clone(&store), other.clone(), queue.clone());
        let beside: Beside = Box::new(move |runtime, handler| {
            answered_ok(runtime, handler, DELETING, delete_ses());
            if !begins {
                return;
            }
            handler.unbind_route(test_route(DELETING));
            bind_ses(handler, OTHER, &root);
            answered_ok(runtime, handler, OTHER, todo_of_ses());
            a_message_waits(&stored, &waits_in);
        });
        let beside = on_its_own_thread(&handler, beside);
        if held_at == ahead_of_the_map {
            leave_at(&handler, AHEAD_OF_THE_PROOF, beside);
        } else if commits {
            *handler.after_transform_commit.lock().unwrap() = Some(beside);
        } else {
            window["lineage_switched"] = json!(true);
            window["is_subagent"] = json!(true);
            // A pass asks ahead of its turn in the lane, and again once it has it.
            let core = Arc::clone(&handler.core);
            leave_at(&handler, ASKED, move || leave_at(&core, ASKED, beside));
        }
        let passed = runtime.block_on(answer_on(&handler, DELETING, window));
        runtime.block_on(passes_settled(&handler));
        if begins && !commits {
            assert_eq!(passed, ANOTHER_ROOTS_SESSION, "{person:?}");
        } else {
            let committed = format!("\"committed\":{commits}");
            assert!(passed.contains(&committed), "{passed}");
        }
        assert!(
            !holds_a_root(&handler),
            "held: {is_held}, commits: {commits}, begins: {begins}, {person:?}, ahead of the map: {held_at}"
        );
        if !begins {
            continue;
        }
        assert_eq!(
            rows_of(&store, "ses").2,
            root_values(&other, &[]),
            "{person:?}"
        );
        let stands = held(&handler, &store);
        handler.bind_route(test_route(DELETING), binding);
        for act in [status_with_segments(), delete_ses()] {
            let answer = runtime.block_on(answer_on(&handler, DELETING, act));
            assert_eq!(answer, ANOTHER_ROOTS_SESSION, "commits: {commits}");
        }
        assert!(held(&handler, &store) == stands, "commits: {commits}");
        assert_eq!(waiting(&store, &queue), [TUESDAY]);
    }
}

/// A delete of another session runs beside an accepted pass. A session that the process held proven ahead of the pass stays
/// proven, also with its lineage gone from the store, and one whose first pass has stored its lineage is served by that at
/// the next question. With neither, the session is unproven until its next accepted pass, as behind a restart, and a facade
/// tool has no session to act on. It rejects a look that drops a proof held before, and a root that is written with no
/// look.
#[test]
fn a_delete_of_another_session_leaves_unproven_only_what_nothing_else_proves() {
    let without_memory = DaemonConfig {
        memory_auto_inject: false,
        ..default_test_config()
    };
    let read_notes = json!({"name": "eidnara_note", "arguments": {"action": "read"}});
    // Whether the pass is the session's first, whether the process holds the root behind it, and whether a tool is served.
    for (is_first, holds, is_served) in [
        (false, true, true),
        (true, false, true),
        (false, false, false),
    ] {
        let runtime = a_runtime();
        let (handler, store, _dir, root) = if is_first {
            let producer = Arc::new(ProducerState::default());
            let opened = handler_with_store(producer, without_memory.clone());
            bind_persons(&opened.0, &opened.3, &without_memory);
            opened
        } else {
            runtime.block_on(session_made_by(NOBODYS, without_memory.clone()))
        };
        let handler = Arc::new(handler);
        let another = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, "another");
        handler.bind_route(test_route(20), another);
        if !is_first {
            drop_lineage_rows(&store, None);
            if !holds {
                handler.transform_session_roots.lock().unwrap().clear();
            }
        }
        let beside: Beside = Box::new(|runtime, handler| {
            let delete = json!({"method": "session.delete", "session_id": "another"});
            answered_ok(runtime, handler, 20, delete);
        });
        let beside = on_its_own_thread(&handler, beside);
        *handler.after_transform_commit.lock().unwrap() = Some(beside);
        for (at, (holds, is_served)) in [(holds, is_served), (true, true)].into_iter().enumerate() {
            let passed = runtime.block_on(accepted_pass(&handler, NOBODYS, stored_window()));
            assert_eq!(passed["committed"], json!(is_first && at == 0), "{passed}");
            assert_eq!(holds_a_root(&handler), holds, "first: {is_first}");
            let notes = runtime.block_on(answer_on(&handler, NOBODYS, read_notes.clone()));
            if is_served {
                assert!(notes.contains("\"isError\":false"), "{notes}");
            } else {
                let unresolved = format!("session_unresolved: {SESSION_UNRESOLVED_MESSAGE}");
                assert_eq!(notes, unresolved);
            }
        }
    }
}
