//! What a request does whose lineage question another person's first accepted pass follows, ahead of the act. The session
//! `ses` is made by a route that names nobody, so it holds no mark and serves alice and bob alike, until alice's first
//! accepted pass marks it as hers. Each order is held by a hook of the code under test and by no time.

use super::*;

/// The step of a request at which a hook runs, once: behind the answer of the lineage question about `ses`, behind the
/// whole of a method's question, behind a facade tool's, behind the reads of the facade's search and of the note tool, behind
/// the answer that a status has built, between what a wrap-up answers early and its work, and ahead of a descent's copy
/// onto `fork`.
const ASKED: &str = "lineage_asked:ses";
const BOUND: &str = "session_bound:ses";
const FACADE_ASKED: &str = "facade_asked:ses";
const SEARCHED: &str = "searched:ses";
const NOTES_READ: &str = "notes_read:ses";
const STATUS_ANSWERED: &str = "status_answered";
const WRAPUP_ADMITTED: &str = "wrapup_admitted:ses";
const AHEAD_OF_THE_COPY: &str = "lineage_descent:fork";

/// Alice's first accepted pass on `ses`, whole, on a thread and a runtime of its own, which ends with the jobs that the pass
/// starts. It can stand in a hook.
fn her_first_pass(handler: &Arc<Handler>) -> impl Fn() + Send + Sync + 'static {
    let handler = Arc::clone(handler);
    move || {
        let handler = Arc::clone(&handler);
        let passed = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            let pass = call_transform_request_on_channel(&handler, HERS, stored_window());
            runtime.block_on(pass)
        });
        let passed = passed.join().unwrap();
        assert_eq!(passed["status"], "ok", "{passed}");
    }
}

/// The first mark of alice on a session of its own, `at` telling one from the next. It moves the store's count, and
/// `ses` keeps none.
fn mark_another_session(store: &MemoryStore, root: &Path, at: usize) {
    let another = format!("another-{at}");
    let (core, meta) = (cache_stability::CoreState::empty(), ModuleMeta::default());
    store.commit(&another, None, &core, &meta).unwrap();
    let root = canonical_root(root);
    let marked =
        store.mark_transform_session_root(&another, root.to_str().unwrap(), ALICES_TERM, 1);
    assert!(marked.unwrap());
}

/// A session that nobody's route made, with a tag that a drop can name, and a project's authority over its notes.
async fn session_of_nobody() -> (Arc<Handler>, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    let (handler, store, dir, root) = session_made_by(NOBODYS, default_test_config()).await;
    mint_drop_tag(&store, "m1#0");
    activate_module_authority(&store, "context", MEMORY_PROJECT, "/elsewhere", "notes");
    (Arc::new(handler), store, dir, root)
}

fn facade_call(name: &str, arguments: Value) -> Value {
    json!({ "name": name, "arguments": arguments })
}

/// A project whose notes authority the store holds, bound to no route of the tests: a note that names it binds the route.
const MEMORY_PROJECT: &str = "git:a";

fn note_of_the_memory_project() -> Value {
    json!({ "action": "write", "content": "a note", "memory_project": MEMORY_PROJECT })
}

fn search_by_words() -> Value {
    facade_call(
        "eidnara_search",
        json!({ "query": "segment", "match": "words" }),
    )
}

fn delivery(method: &str) -> Value {
    json!({ "method": method, "session_id": "ses", "transform_pass_id": "pass" })
}

/// A conditional note of the root's project that stands ready and was delivered with the pass `pass` of `ses`, for the two
/// methods that settle a delivery.
fn deliver_a_note(store: &MemoryStore, root: &Path) {
    let project = root.to_str().unwrap();
    let note = store.insert_project_note(NoteWriteInput {
        project_path: project,
        route_project_root: Some(project),
        session_id: Some("ses"),
        content: "a conditional note",
        surface_condition: Some("when ready"),
        anchor_block_id: None,
        anchor_ordinal: None,
        compiled_provider: None,
        compiled_config: None,
        compiled_at: None,
        compile_status: None,
        now_ms: 1,
    });
    let note = note.unwrap();
    let ready = store.write_note_evaluation(NoteEvaluationInput {
        project_path: project,
        note_id: note.id,
        source_revision: note.status_version,
        verdict: true,
        compiled_check: None,
        manifest_json: None,
        check_hash: None,
        next_due_at: None,
        now_ms: 2,
    });
    assert!(matches!(ready.unwrap(), NoteCasOutcome::Applied(_)));
    let delivered = store.claim_note_delivery(project, "ses", "fingerprint", "pass", now_ms());
    assert_eq!(delivered.unwrap().len(), 1);
}

fn read_of_the_notes() -> Value {
    facade_call("eidnara_note", json!({ "action": "read" }))
}

/// A request of each act that asks through the scope of a facade tool.
fn facade_acts() -> Vec<Value> {
    let note = |arguments| facade_call("eidnara_note", arguments);
    vec![
        search_by_words(),
        facade_call("eidnara_reduce", json!({ "drop": "1" })),
        facade_call("eidnara_reduce", json!({ "drop": "99" })),
        read_of_the_notes(),
        note(note_write()),
        note(note_of_the_memory_project()),
        note(json!({ "action": "update", "note_id": 1, "content": "another" })),
        note(json!({ "action": "update", "note_id": 99, "content": "another" })),
        note(json!({ "action": "dismiss", "note_id": 1 })),
        delivery("transform.ack"),
        delivery("transform.nack"),
    ]
}

/// A request of each other act that stands behind the lineage question, the passes apart.
fn method_acts() -> Vec<Value> {
    let mut unknown_drop = drop_of_ses();
    unknown_drop["drop"] = json!("99");
    let [classify, status, ..] = further_requests_of_the_session();
    let rest = [
        classify,
        status,
        status_with_segments(),
        unknown_drop,
        delete_ses(),
    ];
    let methods = requests_of_the_session().into_iter();
    methods.chain(rest).collect()
}

/// Alice's first accepted pass stands between bob's question and his act, at each step of his request that a hook marks.
/// Each act is refused as one that asks behind her pass, and leaves each row and what the process holds as her pass left
/// them. It rejects the build ahead of #2454, which serves each of them, a compare that the status alone makes, one compare
/// for all at the end of the question, one ahead of the reads of a search, of the notes or of a status, and a wrap-up that
/// compares ahead of its early answers alone.
#[tokio::test(flavor = "current_thread")]
async fn an_act_is_refused_where_her_first_pass_stands_behind_its_question() {
    let statuses = STATUS_NAMES.map(|name| status_of(name, json!("ses")));
    let bound = [todo_of_ses(), flush_ses(), wrapup_ses(), recomp_ses()];
    let bound = bound.into_iter().chain([status_with_segments()]);
    let steps = [
        (ASKED, [method_acts(), facade_acts()].concat()),
        (BOUND, bound.chain(statuses.clone()).collect()),
        (FACADE_ASKED, facade_acts()),
        (SEARCHED, vec![search_by_words()]),
        (NOTES_READ, vec![read_of_the_notes()]),
        (STATUS_ANSWERED, statuses.to_vec()),
        (WRAPUP_ADMITTED, vec![wrapup_ses()]),
    ];
    let steps = steps.into_iter();
    for (step, act) in steps.flat_map(|(step, acts)| acts.into_iter().map(move |act| (step, act))) {
        let (handler, store, _dir, root) = session_of_nobody().await;
        let note = facade_call("eidnara_note", note_write());
        let noted = answer_on(&handler, NOBODYS, note).await;
        assert!(noted.contains("Saved session note #1."), "{noted}");
        deliver_a_note(&store, &root);
        passes_settled(&handler).await;
        let (pass, behind) = (her_first_pass(&handler), Arc::new(Mutex::new(None)));
        let (looked, saw) = (Arc::clone(&handler), Arc::clone(&behind));
        let stored = Arc::clone(&store);
        transform::install_transform_attempt_hook(step, move || {
            pass();
            *saw.lock().unwrap() = Some(held(&looked, &stored));
        });
        let answer = answer_on(&handler, HIS, act.clone()).await;
        let behind = behind.lock().unwrap().take().expect("the hook ran");
        assert_eq!(answer, ANOTHER_ROOTS_SESSION, "{step} {act}");
        assert!(held(&handler, &store) == behind, "{step} {act}");
        assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[ALICES_TERM]));
        assert_eq!(answer_on(&handler, HIS, act).await, ANOTHER_ROOTS_SESSION);
    }
}

/// What a wrap-up and a recomp answer ahead of any write tells of the session as well: the stored outcome of a command, a
/// run under way with its rounds, and who folds the session. Each such answer is refused behind her pass. The control:
/// nobody's route is given it. It rejects a compare that stands ahead of the write alone.
#[tokio::test(flavor = "current_thread")]
async fn an_early_answer_of_a_wrapup_and_a_recomp_is_refused_too() {
    let replayed = |handler: &Arc<Handler>, act: &Value| {
        let (handler, act) = (Arc::clone(handler), act.clone());
        async move { answer_on(&handler, NOBODYS, act).await }
    };
    for (act, is_under_way) in [
        (recomp_ses(), false),
        (recomp_ses(), true),
        (wrapup_ses(), false),
        (wrapup_ses(), true),
    ] {
        let (handler, store, _dir, _root) = session_of_nobody().await;
        cache_wrapup_messages(&handler, wrapup_messages(80, 800));
        let first = replayed(&handler, &act).await;
        assert!(first.contains("\"ok\":true"), "{act}: {first}");
        let mut act = act;
        let (recomps, wrapups) = (
            handler.recomp_sessions.lock(),
            handler.wrapup_sessions.lock(),
        );
        if is_under_way {
            act["command_id"] = json!("another");
            recomps.unwrap().insert("ses".to_owned());
            let run = LiveWrapupSession {
                token: Arc::new(()),
                rounds: 3,
            };
            wrapups.unwrap().insert("ses".to_owned(), run);
        } else {
            drop((recomps, wrapups));
        }
        let told = replayed(&handler, &act).await;
        assert_eq!(told.contains("already_in_progress"), is_under_way, "{told}");
        assert!(told.contains("\"ok\":true"), "{act}: {told}");
        passes_settled(&handler).await;
        transform::install_transform_attempt_hook(BOUND, her_first_pass(&handler));
        assert_eq!(
            answer_on(&handler, HIS, act.clone()).await,
            ANOTHER_ROOTS_SESSION,
            "{act}"
        );
        assert_eq!(store.first_marks(), 1, "the hook ran");
    }

    let harness_folds = DaemonConfig {
        compaction_enabled: false,
        ..default_test_config()
    };
    let (handler, store, _dir, _root) = session_made_by(NOBODYS, harness_folds).await;
    let handler = Arc::new(handler);
    let told = answer_on(&handler, NOBODYS, wrapup_ses()).await;
    assert!(told.contains(NATIVE_AUTHORITY), "{told}");
    transform::install_transform_attempt_hook(BOUND, her_first_pass(&handler));
    let refused = answer_on(&handler, HIS, wrapup_ses()).await;
    assert_eq!(refused, ANOTHER_ROOTS_SESSION);
    assert_eq!(store.first_marks(), 1, "the hook ran");
}

/// Her pass stands behind the status's read of the session, and the answer is compared behind it. It rejects a compare
/// ahead of the read. The control: a route that names nobody is served her session, as ahead of the compare.
#[tokio::test(flavor = "current_thread")]
async fn a_status_is_compared_behind_its_read() {
    for (channel, is_served) in [(HIS, false), (NOBODYS, true)] {
        let (handler, store, _dir, root) = session_of_nobody().await;
        *handler.status_snapshot_hook.lock().unwrap() = Some(Box::new(her_first_pass(&handler)));
        let answer = answer_on(&handler, channel, status_with_segments()).await;
        assert_eq!(answer.contains("the first segment"), is_served, "{answer}");
        assert_eq!(answer == ANOTHER_ROOTS_SESSION, !is_served, "{answer}");
        assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[ALICES_TERM]));
    }
}

/// A first mark on another session moves the one count of the store, and each act is served: the second question settles
/// it. It rejects a refusal wherever the count has moved.
#[tokio::test(flavor = "current_thread")]
async fn a_first_mark_on_another_session_refuses_no_act() {
    let acts = [
        status_with_segments(),
        status_of("health", json!("ses")),
        todo_of_ses(),
        flush_ses(),
        light_surface_of_ses("manifest.get"),
        search_by_words(),
        facade_call("eidnara_note", note_write()),
        delete_ses(),
    ];
    for act in acts {
        let (handler, store, _dir, root) = session_of_nobody().await;
        let marks = store.first_marks();
        let marked = Arc::clone(&store);
        transform::install_transform_attempt_hook(ASKED, move || {
            mark_another_session(&marked, &root, 0);
        });
        let answer = answer_on(&handler, HIS, act.clone()).await;
        let is_served = answer.contains("\"ok\":true") || answer.contains("\"isError\":false");
        assert!(is_served, "{act}: {answer}");
        assert_eq!(store.first_marks(), marks + 1, "the hook ran");
    }
}

fn descent_from_ses() -> Value {
    fork_of("ses", json!([["ses", "fork", 3]]))
}

/// Her first pass on the prior conversation stands between the descent's questions and its copy, whether the edge names the
/// conversation as its prior or in a constituent alone: nothing of it is copied, the pass is refused by the question that it
/// asks again, and no table holds a row of it. In the second order bob holds a mark of the prior, and none of the
/// constituent. It rejects a compare ahead of the call that copies, a second question about the prior alone, and a compare
/// that the last of the questions decides.
#[tokio::test(flavor = "current_thread")]
async fn a_descent_copies_nothing_of_a_conversation_marked_behind_its_question() {
    let by_a_constituent = json!([["shared", "ses", 2], ["ses", "fork", 3]]);
    for descent in [descent_from_ses(), fork_of("shared", by_a_constituent)] {
        let (handler, store, _dir, root) = session_of_nobody().await;
        let mut his = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, "shared");
        his.principal = Some("bob".to_owned());
        handler.bind_route(test_route(20), his);
        let mut own = stored_window();
        own["session_id"] = json!("shared");
        accepted_pass(&handler, 20, own).await;
        let (pass, behind) = (her_first_pass(&handler), Arc::new(Mutex::new(None)));
        let (stored, saw) = (Arc::clone(&store), Arc::clone(&behind));
        transform::install_transform_attempt_hook(AHEAD_OF_THE_COPY, move || {
            pass();
            *saw.lock().unwrap() = Some(rows_of_each_table(&stored));
        });
        let answer = answer_on(&handler, HIS_FORK, descent.clone()).await;
        assert_eq!(answer, ANOTHER_ROOTS_SESSION);
        passes_settled(&handler).await;
        let behind = behind.lock().unwrap().take().expect("the hook ran");
        assert!(rows_of_each_table(&store) == behind);
        assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[ALICES_TERM]));
        assert_eq!(
            answer_on(&handler, HIS_FORK, descent).await,
            ANOTHER_ROOTS_SESSION
        );
        let hers = accepted_pass(&handler, HER_FORK, descent_from_ses()).await;
        assert_eq!(hers["lineage_descent_disposition"], "descended");
    }
}

/// A delete asks its second question with no hold of the gate that other deletes and captures wait for, each on a thread of
/// the pool that the question needs one of. It rejects a second question under the gate.
#[tokio::test(flavor = "current_thread")]
async fn a_delete_asks_again_with_the_capture_gate_free() {
    let (handler, store, _dir, root) = session_of_nobody().await;
    let is_free = Arc::new(Mutex::new(None));
    let (gate, saw) = (
        Arc::clone(&handler.capture_commit_gate),
        Arc::clone(&is_free),
    );
    let marked = Arc::clone(&store);
    transform::install_transform_attempt_hook(ASKED, move || {
        mark_another_session(&marked, &root, 0);
        let (gate, saw) = (Arc::clone(&gate), Arc::clone(&saw));
        transform::install_transform_attempt_hook(ASKED, move || {
            *saw.lock().unwrap() = Some(gate.try_lock().is_ok());
        });
    });
    let answer = answer_on(&handler, HIS, delete_ses()).await;
    assert!(answer.contains("\"ok\":true"), "{answer}");
    assert_eq!(*is_free.lock().unwrap(), Some(true));
}

/// The count that the copy compares is read ahead of the questions about the prior conversations. A pass asks them twice,
/// and her first pass stands behind the second answer, ahead of the copy. It rejects a count that is read behind them.
#[tokio::test(flavor = "current_thread")]
async fn a_descent_compares_the_count_ahead_of_its_questions() {
    let (handler, store, _dir, root) = session_of_nobody().await;
    let pass = her_first_pass(&handler);
    let pass = Arc::new(Mutex::new(Some(pass)));
    transform::install_transform_attempt_hook(ASKED, move || {
        let pass = pass.lock().unwrap().take().expect("the hook runs once");
        transform::install_transform_attempt_hook(ASKED, pass);
    });
    let answer = answer_on(&handler, HIS_FORK, descent_from_ses()).await;
    assert_eq!(answer, ANOTHER_ROOTS_SESSION);
    assert_eq!(rows_of(&store, "fork"), (None, 0, Vec::new()));
    assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[ALICES_TERM]));
}

/// A first mark on another session sends the copy to another attempt, which copies. Where one overtakes every attempt, the
/// pass asks as often as a lineage lookup that deletes overtake, answers `store_unavailable` and has copied nothing. The
/// clock stands still but for the hook, which moves it by the lookup's wait or not at all: within the wait more attempts
/// follow. A descent of nobody compares nothing. It rejects a loop with no end, a pass that gives up behind one attempt or
/// behind three within the wait, and a compare for a route that names nobody.
#[tokio::test(flavor = "current_thread")]
async fn a_descent_that_first_marks_overtake_is_tried_again_and_ends() {
    let fork_of_nobody = 21;
    for (channel, overtaken, step, attempted) in [
        (HIS_FORK, 1, LINEAGE_WAIT, 1),
        (
            HIS_FORK,
            LINEAGE_QUESTIONS + 1,
            Duration::ZERO,
            LINEAGE_QUESTIONS + 1,
        ),
        (HIS_FORK, usize::MAX, LINEAGE_WAIT, LINEAGE_QUESTIONS),
        (fork_of_nobody, usize::MAX, LINEAGE_WAIT, 1),
    ] {
        let (handler, store, _dir, root) = session_of_nobody().await;
        let fork = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, "fork");
        handler.bind_route(test_route(fork_of_nobody), fork);
        passes_settled(&handler).await;
        tokio::time::pause();
        let attempts = Arc::new(AtomicUsize::new(0));
        install_overtaking_hook(&store, &root, &attempts, overtaken, step);
        let answer = answer_on(&handler, channel, descent_from_ses()).await;
        tokio::time::resume();
        let copied = rows_of(&store, "fork");
        assert_eq!(attempts.load(Ordering::SeqCst), attempted, "{answer}");
        if attempted == LINEAGE_QUESTIONS {
            assert!(answer.starts_with("store_unavailable: "), "{answer}");
            assert_eq!(copied, (None, 0, Vec::new()));
        } else {
            assert!(answer.contains("\"lineage_descent_disposition\":\"descended\""));
            assert_eq!(copied.1, 3);
        }
    }
}

/// Marks a further session ahead of each of the first `overtaken` copies onto `fork`, and moves the clock by `step`.
fn install_overtaking_hook(
    store: &Arc<MemoryStore>,
    root: &Path,
    attempts: &Arc<AtomicUsize>,
    overtaken: usize,
    step: Duration,
) {
    let (store, root, attempts) = (Arc::clone(store), root.to_owned(), Arc::clone(attempts));
    transform::install_transform_attempt_hook(AHEAD_OF_THE_COPY, move || {
        let attempt = attempts.fetch_add(1, Ordering::SeqCst);
        mark_another_session(&store, &root, attempt);
        let advance = tokio::time::advance(step);
        tokio::runtime::Handle::current().block_on(advance);
        if attempt + 1 < overtaken {
            install_overtaking_hook(&store, &root, &attempts, overtaken, step);
        }
    });
}

/// The store opens behind a facade call's question, with alice's session in it. The call was let in by no answer of that
/// store, so it acts on none: `store_unavailable`, with each row as it was, the binding of the route's authority among them.
/// It rejects a handler that takes the store behind its question, and a scope that binds the authority in it.
#[tokio::test(flavor = "current_thread")]
async fn a_facade_call_acts_on_no_store_that_opened_behind_its_question() {
    let note = |arguments| facade_call("eidnara_note", arguments);
    for call in [
        search_by_words(),
        facade_call("eidnara_reduce", json!({ "drop": "1" })),
        note(json!({ "action": "read" })),
        note(note_write()),
        note(note_of_the_memory_project()),
        delivery("transform.ack"),
        delivery("transform.nack"),
    ] {
        let (_, store, _dir, root) = session_made_by(HERS, default_test_config()).await;
        mint_drop_tag(&store, "m1#0");
        activate_module_authority(&store, "context", MEMORY_PROJECT, "/elsewhere", "notes");
        let handler = restarted_with_persons(&store, &root);
        *handler.store.lock().unwrap() = None;
        let (slot, opened) = (Arc::clone(&handler.store), Arc::clone(&store));
        transform::install_transform_attempt_hook(FACADE_ASKED, move || {
            *slot.lock().unwrap() = Some(Arc::clone(&opened));
        });
        let before = rows_of_each_table(&store);
        let answer = answer_on(&handler, HIS, call.clone()).await;
        assert!(
            answer.starts_with("store_unavailable: "),
            "{call}: {answer}"
        );
        assert!(handler.store().is_some(), "the hook ran");
        assert_eq!(rows_of_each_table(&store), before, "{call}");
        assert_eq!(answer_on(&handler, HIS, call).await, ANOTHER_ROOTS_SESSION);
    }
}

/// The root's row stands under a name that is a link by now. Where the link has changed ahead of bob's question, the route
/// at the directory that it left is given no proof, and the one at the directory that it names is refused by alice's mark
/// and serves her. It rejects a read that goes by the link's spelling.
#[cfg(unix)]
#[tokio::test(flavor = "current_thread")]
async fn a_link_changed_ahead_of_the_question_takes_the_mark_with_the_root() {
    let (_, store, dir, old) = session_made_by(HERS, default_test_config()).await;
    let [left, named] = ["left", "named"].map(|name| dir.path().join(name));
    std::fs::rename(&old, &left).unwrap();
    std::fs::create_dir(&named).unwrap();
    std::os::unix::fs::symlink(&named, &old).unwrap();
    for root in [&left, &named] {
        let handler = restarted_with_persons(&store, root);
        assert_refused_to(&handler, &store, HIS, status_with_segments()).await;
    }
    let at_the_left = restarted_with_persons(&store, &left);
    assert_refused_to(&at_the_left, &store, HERS, status_with_segments()).await;
    assert_served_both_segments(&restarted_with_persons(&store, &named), HERS).await;
}

/// Under a harness whose conversation the resolver names, a facade tool asks no lineage question of the route's own
/// session, so none is asked behind a moved count either: the call is served as ahead of #2454, also where alice's first
/// pass on a session of the token's name moves it. It rejects a second question where there was no first.
#[tokio::test(flavor = "current_thread")]
async fn a_facade_call_whose_session_the_resolver_names_compares_nothing() {
    let conversation = FakeResolve::Hit("conversation".to_owned());
    let resolver = FakeSessionResolver::with(&[("ses", conversation)]);
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, root) =
        handler_with_store_and_resolver(producer, default_test_config(), resolver);
    bind_persons(&handler, &root, &default_test_config());
    accepted_pass(&handler, NOBODYS, request(vec![ck("m1", 1, "a")])).await;
    let mut binding = binding_with_harness(root.to_str().unwrap(), "claude-code", "ses");
    binding.principal = Some("bob".to_owned());
    handler.bind_route(test_route(20), binding);
    let handler = Arc::new(handler);
    transform::install_transform_attempt_hook(FACADE_ASKED, her_first_pass(&handler));
    let answer = answer_on(&handler, 20, facade_call("eidnara_note", note_write())).await;
    assert!(answer.contains("Saved session note"), "{answer}");
    assert_eq!(store.first_marks(), 1, "the hook ran");
}
