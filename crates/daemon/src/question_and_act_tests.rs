//! What a request does whose lineage question another person's first accepted pass follows, or another project's first row,
//! ahead of the act. In the tests of persons the session `ses` is made by a route that names nobody, so it holds no mark and
//! serves alice and bob alike, until alice's first accepted pass marks it as hers. Each order is held by a hook of the code
//! under test and by no time.

use super::*;

/// The steps of a request at which a hook of its handler runs, once: behind the answer of the lineage question about `ses`,
/// behind the whole of a method's question and of a facade tool's, behind the look for the authority of the project that a
/// note names, behind the look for a step that answers a listed tool, behind the reads that an answer or a write is made of,
/// behind the answer that a status has built, between what a wrap-up answers early and its work, behind its look for the
/// window, once that is settled, and behind the rows that it reads by it, behind its plan, where a
/// delete has let go of its gate and has its purge ahead of it, and ahead of each run of the transform for `fork`, which
/// holds the copy. The
/// last is a step of the transform's own, behind its projection and ahead of what it reads for the copy: its hooks are of the
/// process, so the session is named by one test alone.
pub(super) const ASKED: &str = "lineage_asked:ses";
const BOUND: &str = "session_bound:ses";
const FACADE_ASKED: &str = "facade_asked:ses";
const AUTHORITY_LOOKED: &str = "authority_looked:ses";
const SEARCHED: &str = "searched:ses";
const NOTES_READ: &str = "notes_read:ses";
const TAGS_READ: &str = "tags_read:ses";
const BOUNDARY_READ: &str = "boundary_read:ses";
const RECOMP_READ: &str = "recomp_read:ses";
const WRAPUP_READ: &str = "wrapup_read:ses";
const STATUS_ANSWERED: &str = "status_answered";
const WRAPUP_ADMITTED: &str = "wrapup_admitted:ses";
const WRAPUP_PLANNED: &str = "wrapup_planned:ses";
const WRAPUP_WINDOW: &str = "wrapup_window:ses";
const WRAPUP_ASSEMBLED: &str = "wrapup_assembled:ses";
const TRANSIENT_LOOKED: &str = "transient_looked:ses";
const MARKS_DELETED: &str = "marks_deleted:ses";
const AHEAD_OF_THE_COPY: &str = "transform_run:fork";
const IN_THE_TRANSFORM: &str = "lineage_descent:marked-behind";
/// Behind the first transform of a pass on `ses` that is accepted, directly ahead of the hold of the process's map under
/// which the pass looks at the count of deletes and writes its proof.
pub(super) const AHEAD_OF_THE_PROOF: &str = "ahead_of_proof:ses";
pub(super) const AHEAD_OF_THE_BIND: &str = "ahead_of_bind:ses";

/// Leaves `hook` at `step` for the next request of `handler` that comes there. A hook can leave another.
pub(super) fn leave_at(handler: &HandlerCore, step: &str, hook: impl FnOnce() + Send + 'static) {
    let mut hooks = handler.step_hooks.lock().unwrap();
    hooks.insert(step.to_owned(), Box::new(hook));
}
/// A runtime for one thread of a test's own.
pub(super) fn a_runtime() -> tokio::runtime::Runtime {
    tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .unwrap()
}

/// Alice's first accepted pass on `ses`, whole, on a thread and a runtime of its own, which ends with the jobs that the pass
/// starts. It can stand in a hook.
fn her_first_pass(handler: &Arc<Handler>) -> impl Fn() + Send + Sync + 'static {
    her_first_pass_behind(handler, None)
}

/// `her_first_pass`, on the same thread behind the request `ahead` of its route, which is answered `ok`.
fn her_first_pass_behind(
    handler: &Arc<Handler>,
    ahead: Option<(u16, Value)>,
) -> impl Fn() + Send + Sync + 'static {
    let handler = Arc::clone(handler);
    move || {
        let (handler, ahead) = (Arc::clone(&handler), ahead.clone());
        let passed = std::thread::spawn(move || {
            let runtime = a_runtime();
            if let Some((channel, request)) = ahead {
                let answer = runtime.block_on(answer_on(&handler, channel, request));
                assert!(answer.contains("\"ok\":true"), "{answer}");
            }
            let pass = call_transform_request_on_channel(&handler, HERS, stored_window());
            runtime.block_on(pass)
        });
        let passed = passed.join().unwrap();
        assert_eq!(passed["status"], "ok", "{passed}");
    }
}

/// The first row of a session of its own and alice's first mark on it, `at` telling one from the next. The two move the
/// store's count by two, and `ses` keeps none.
fn mark_another_session(store: &MemoryStore, root: &Path, at: usize) {
    let another = format!("another-{at}");
    let (core, meta) = (cache_stability::CoreState::empty(), ModuleMeta::default());
    store.commit(&another, None, &core, &meta).unwrap();
    let root = canonical_root(root);
    let marked =
        store.mark_transform_session_root(&another, root.to_str().unwrap(), ALICES_TERM, 1, None);
    assert!(marked.unwrap());
}

/// A session that nobody's route made, with a tag that a drop can name, and a project's authority over its notes.
async fn session_of_nobody() -> (Arc<Handler>, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    let (handler, store, dir, root) = session_made_by(NOBODYS, default_test_config()).await;
    mint_drop_tag(&store, "m1#0");
    raise_a_project_of_no_root(&store);
    (Arc::new(handler), store, dir, root)
}

/// Raises the notes authority of [`MEMORY_PROJECT`] and leaves no root bound to it, so a note that names it binds its route.
fn raise_a_project_of_no_root(store: &MemoryStore) {
    activate_module_authority(store, "context", MEMORY_PROJECT, "/elsewhere", "notes");
    let unbind = "DELETE FROM authority_route_bindings WHERE route_project_root = '/elsewhere'";
    store.execute_tag_sql_for_test(unbind).unwrap();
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

fn update_of_note(id: i64) -> Value {
    let update = json!({ "action": "update", "note_id": id, "content": "another" });
    facade_call("eidnara_note", update)
}

/// A write, an update and a dismissal of notes that name a project with no authority over them, so that nothing is bound.
fn notes_of_an_unmanaged_project() -> Vec<Value> {
    let acts = [
        note_write(),
        json!({ "action": "update", "note_id": 1, "content": "another" }),
        json!({ "action": "dismiss", "note_id": 1 }),
    ];
    let named = acts.map(|mut act| {
        act["memory_project"] = json!("git:unmanaged");
        facade_call("eidnara_note", act)
    });
    named.to_vec()
}

fn reduce(drop: &str) -> Value {
    facade_call("eidnara_reduce", json!({ "drop": drop }))
}

/// A request of each act that asks through the scope of a facade tool.
fn facade_acts() -> Vec<Value> {
    let note = |arguments| facade_call("eidnara_note", arguments);
    vec![
        search_by_words(),
        reduce("1"),
        reduce("99"),
        read_of_the_notes(),
        note(note_write()),
        note(note_of_the_memory_project()),
        update_of_note(1),
        update_of_note(99),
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
/// for all at the end of the question, one ahead of the reads that an act answers or writes by, a wrap-up that compares ahead
/// of its early answers alone, and a note that counts as settled by a bind of its project's authority that bound nothing.
#[tokio::test(flavor = "current_thread")]
async fn an_act_is_refused_where_her_first_pass_stands_behind_its_question() {
    let statuses = STATUS_NAMES.map(|name| status_of(name, json!("ses")));
    let bound = [todo_of_ses(), flush_ses(), wrapup_ses(), recomp_ses()];
    let bound = bound.into_iter().chain([status_with_segments()]);
    let steps = [
        (
            ASKED,
            [method_acts(), facade_acts(), vec![boundary_of_ses()]].concat(),
        ),
        (BOUND, bound.chain(statuses.clone()).collect()),
        (FACADE_ASKED, facade_acts()),
        (SEARCHED, vec![search_by_words()]),
        (NOTES_READ, vec![read_of_the_notes(), update_of_note(1)]),
        (TAGS_READ, vec![drop_of_ses(), reduce("1")]),
        (BOUNDARY_READ, vec![boundary_of_ses()]),
        (RECOMP_READ, vec![recomp_ses()]),
        (AUTHORITY_LOOKED, notes_of_an_unmanaged_project()),
        (STATUS_ANSWERED, statuses.to_vec()),
        (WRAPUP_ADMITTED, vec![wrapup_ses()]),
        (WRAPUP_PLANNED, vec![wrapup_ses()]),
    ];
    let steps = steps.into_iter();
    for (step, act) in steps.flat_map(|(step, acts)| acts.into_iter().map(move |act| (step, act))) {
        let (handler, store, _dir, root) = session_of_nobody().await;
        if step == WRAPUP_PLANNED {
            cache_wrapup_messages(&handler, wrapup_messages(80, 800));
        }
        let note = facade_call("eidnara_note", note_write());
        let noted = answer_on(&handler, NOBODYS, note).await;
        assert!(noted.contains("Saved session note #1."), "{noted}");
        deliver_a_note(&store, &root);
        passes_settled(&handler).await;
        let (pass, behind) = (her_first_pass(&handler), Arc::new(Mutex::new(None)));
        let (looked, saw) = (Arc::clone(&handler), Arc::clone(&behind));
        let stored = Arc::clone(&store);
        leave_at(&handler, step, move || {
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
        leave_at(&handler, BOUND, her_first_pass(&handler));
        assert_eq!(
            answer_on(&handler, HIS, act.clone()).await,
            ANOTHER_ROOTS_SESSION,
            "{act}"
        );
        assert_eq!(store.first_marks(), 2, "the hook ran");
    }

    let harness_folds = DaemonConfig {
        compaction_enabled: false,
        ..default_test_config()
    };
    let (handler, store, _dir, _root) = session_made_by(NOBODYS, harness_folds).await;
    let handler = Arc::new(handler);
    let told = answer_on(&handler, NOBODYS, wrapup_ses()).await;
    assert!(told.contains(NATIVE_AUTHORITY), "{told}");
    leave_at(&handler, WRAPUP_READ, her_first_pass(&handler));
    let refused = answer_on(&handler, HIS, wrapup_ses()).await;
    assert_eq!(refused, ANOTHER_ROOTS_SESSION);
    assert_eq!(store.first_marks(), 2, "the hook ran");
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
/// it. A note that names a project with an authority that no root is bound to binds the route to it. A discovery at a root
/// with no lineage is served as well, since its second question goes by the person alone. It rejects a refusal wherever the
/// count has moved, and one of a new root's discovery by the root.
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
        facade_call("eidnara_note", note_of_the_memory_project()),
        delete_ses(),
    ];
    for act in acts {
        let (handler, store, _dir, root) = session_of_nobody().await;
        let bound = || {
            let bound = store.authority_project_for_route(root.to_str().unwrap(), "notes");
            bound.unwrap()
        };
        assert_eq!(bound(), None);
        let marks = store.first_marks();
        let (marked, at) = (Arc::clone(&store), root.clone());
        leave_at(&handler, ASKED, move || {
            mark_another_session(&marked, &at, 0)
        });
        let answer = answer_on(&handler, HIS, act.clone()).await;
        let is_served = answer.contains("\"ok\":true") || answer.contains("\"isError\":false");
        assert!(is_served, "{act}: {answer}");
        assert_eq!(store.first_marks(), marks + 2, "the hook ran");
        let names_the_project = act["arguments"].get("memory_project").is_some();
        let project = names_the_project.then(|| MEMORY_PROJECT.to_owned());
        assert_eq!(bound(), project, "{act}");
    }
    let (handler, store, dir, root) = session_of_nobody().await;
    bind_elsewhere(&handler, dir.path(), &default_test_config());
    let (marks, marked) = (store.first_marks(), Arc::clone(&store));
    leave_at(&handler, BOUNDARY_READ, move || {
        mark_another_session(&marked, &root, 0)
    });
    let answer = answer_on(&handler, HIS_ELSEWHERE, boundary_of_ses()).await;
    assert_eq!((answer.as_str(), store.first_marks()), (ANCHORS, marks + 2));
}

/// Alice's first mark lands on the session at its first root behind the page of bob's discovery, which he asks for at that
/// root and at a second one that has no lineage: he is refused and given no page. Her mark comes by her pass, which this
/// process holds too, and to the store alone, as another process leaves it. It rejects a discovery that asks again where
/// the root is proven alone, and one whose second question goes by what the process holds.
#[tokio::test(flavor = "current_thread")]
async fn a_discovery_is_refused_where_her_first_mark_lands_behind_its_page() {
    for (route, by_her_pass) in [
        (HIS, true),
        (HIS, false),
        (HIS_ELSEWHERE, true),
        (HIS_ELSEWHERE, false),
    ] {
        let case = format!("route {route}, by her pass: {by_her_pass}");
        let (handler, store, dir, root) = session_of_nobody().await;
        bind_elsewhere(&handler, dir.path(), &default_test_config());
        passes_settled(&handler).await;
        let marks = store.first_marks();
        let (pass, marked) = (her_first_pass(&handler), Arc::clone(&store));
        let at = canonical_root(&root).to_str().unwrap().to_owned();
        let looked = Arc::clone(&handler);
        leave_at(&handler, BOUNDARY_READ, move || {
            if by_her_pass {
                return pass();
            }
            let marked = marked.mark_transform_session_root("ses", &at, ALICES_TERM, 1, None);
            assert!(marked.unwrap() && looked.process_marks("ses").is_empty());
        });
        let answer = answer_on(&handler, route, boundary_of_ses()).await;
        assert_eq!(answer, ANOTHER_ROOTS_SESSION, "{case}");
        assert_eq!(store.first_marks(), marks + 1, "{case}: the hook ran");
    }
}

/// Alice's first pass makes the session hers behind the question of bob's discovery, and her delete takes it behind the
/// page that was read of it. Nothing refuses bob by then, and he is given the page of what stands: none. It rejects a
/// discovery that asks again and answers what it had read ahead of that.
#[tokio::test(flavor = "current_thread")]
async fn a_discovery_gives_no_page_of_a_session_that_was_hers_and_is_deleted() {
    let (handler, store, _dir, _root) = session_of_nobody().await;
    passes_settled(&handler).await;
    leave_at(&handler, ASKED, her_first_pass(&handler));
    let core = Arc::clone(&handler.core);
    leave_at(&handler, BOUNDARY_READ, move || {
        let deleted = std::thread::spawn(move || {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .unwrap();
            let delete = delete_ses();
            runtime.block_on(core.handle_session_delete_value(test_route(HERS), &delete))
        });
        assert_eq!(tool_body(deleted.join().unwrap())["ok"], json!(true));
    });
    let answer = answer_on(&handler, HIS, boundary_of_ses()).await;
    assert_eq!(answer, r#"{"anchors":[]}"#);
    assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()));
}

/// Bob's pass at a second root, whose window shows the messages of a session that nobody marked, waits for its turn in the
/// session's lane, and alice's first pass marks the session at the first root meanwhile: his is refused and leaves her rows
/// as they are. Her pass runs in a second handler over the same store, whose lanes are its own. It rejects a second
/// question in the lane that asks for the root and the window alone.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_that_waited_behind_her_first_pass_elsewhere_is_refused_in_its_lane() {
    let (hers, store, dir, root) = session_of_nobody().await;
    let his = restarted_with_persons(&store, &root);
    bind_elsewhere(&his, dir.path(), &default_test_config());
    let active = his.transform_session_lanes.join("ses").unwrap();
    let mut waiting = Box::pin(answer_on(&his, HIS_ELSEWHERE, stored_window()));
    let waits = || his.transform_session_lanes.0.lock().unwrap()["ses"].is_some();
    while !waits() {
        tokio::select! {
            biased;
            answer = &mut waiting => panic!("answered ahead of the lane: {answer}"),
            () = tokio::task::yield_now() => {}
        }
    }
    accepted_pass(&hers, HERS, stored_window()).await;
    let rows = rows_of(&store, "ses");
    drop(active);
    assert_eq!(waiting.await, ANOTHER_ROOTS_SESSION);
    passes_settled(&his).await;
    assert_eq!(rows_of(&store, "ses"), rows);
    assert_eq!(rows.2, root_values(&root, &[ALICES_TERM]));
}

fn descent_from_ses() -> Value {
    fork_of("ses", json!([["ses", "fork", 3]]))
}

/// Her first pass on the prior conversation stands between the descent's questions and its copy, whether the edge names the
/// conversation as its prior or in a constituent alone: nothing of it is copied, the pass is refused by the question that it
/// asks again, and no table holds a row of it. In the second order bob holds a mark of the prior, and none of the
/// constituent. It rejects a compare ahead of the transform's work on the descent, a second question about the prior alone,
/// and a compare that the last of the questions decides.
#[tokio::test(flavor = "current_thread")]
async fn a_descent_copies_nothing_of_a_conversation_marked_behind_its_question() {
    let by_a_constituent = json!([["shared", "ses", 2], ["ses", "fork", 3]]);
    let onto_its_own = |descent: Value| -> Value {
        let named = descent.to_string().replace("\"fork\"", "\"marked-behind\"");
        serde_json::from_str(&named).unwrap()
    };
    let (his, hers) = (22, 23);
    for descent in [descent_from_ses(), fork_of("shared", by_a_constituent)] {
        let descent = onto_its_own(descent);
        let (handler, store, _dir, root) = session_of_nobody().await;
        for (channel, person) in [(his, "bob"), (hers, "alice")] {
            let root = root.to_str().unwrap();
            let mut binding = binding_with_harness(root, OPENCODE_HARNESS, "marked-behind");
            binding.principal = Some(person.to_owned());
            handler.bind_route(test_route(channel), binding);
        }
        bobs_pass_on_a_second_prior(&handler, &root).await;
        let (pass, behind) = (her_first_pass(&handler), Arc::new(Mutex::new(None)));
        let (stored, saw) = (Arc::clone(&store), Arc::clone(&behind));
        transform::install_transform_attempt_hook(IN_THE_TRANSFORM, move || {
            pass();
            *saw.lock().unwrap() = Some(rows_of_each_table(&stored));
        });
        let answer = answer_on(&handler, his, descent.clone()).await;
        assert_eq!(answer, ANOTHER_ROOTS_SESSION);
        passes_settled(&handler).await;
        let behind = behind.lock().unwrap().take().expect("the hook ran");
        assert!(rows_of_each_table(&store) == behind);
        assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[ALICES_TERM]));
        assert_eq!(
            answer_on(&handler, his, descent).await,
            ANOTHER_ROOTS_SESSION
        );
        let hers = accepted_pass(&handler, hers, onto_its_own(descent_from_ses())).await;
        assert_eq!(hers["lineage_descent_disposition"], "descended");
    }
}

/// This process holds bob's mark on the prior conversation when his descent asks. Ahead of the copy the prior is deleted and
/// alice's first pass makes it anew: nothing of hers is copied, and he is refused. It rejects a copy that compares nothing
/// where the person's mark stood at the question.
#[tokio::test(flavor = "current_thread")]
async fn a_descent_copies_nothing_of_a_conversation_deleted_and_made_anew_ahead_of_the_copy() {
    let (handler, store, _dir, root) = session_of_nobody().await;
    accepted_pass(&handler, HIS, stored_window()).await;
    let marks = store.first_marks();
    let deleted_and_made_anew = her_first_pass_behind(&handler, Some((HIS, delete_ses())));
    let (stored, behind) = (Arc::clone(&store), Arc::new(Mutex::new(None)));
    let saw = Arc::clone(&behind);
    leave_at(&handler, AHEAD_OF_THE_COPY, move || {
        deleted_and_made_anew();
        *saw.lock().unwrap() = Some(rows_of_each_table(&stored));
    });
    let answer = answer_on(&handler, HIS_FORK, descent_from_ses()).await;
    assert_eq!(answer, ANOTHER_ROOTS_SESSION);
    assert_eq!(store.first_marks(), marks + 2, "the hook ran");
    passes_settled(&handler).await;
    assert!(Some(rows_of_each_table(&store)) == *behind.lock().unwrap());
    assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[ALICES_TERM]));
}

/// A delete asks its second question with no hold of the gate that other deletes and captures wait for, each on a thread of
/// the pool that the question needs one of, and from no such thread. It rejects a second question under the gate, and one
/// that a thread of the pool waits for.
#[tokio::test(flavor = "current_thread")]
async fn a_delete_asks_again_with_the_capture_gate_free() {
    let (handler, store, _dir, root) = session_of_nobody().await;
    let is_free = Arc::new(Mutex::new(None));
    let (gate, saw) = (
        Arc::clone(&handler.capture_commit_gate),
        Arc::clone(&is_free),
    );
    let marked = Arc::clone(&store);
    let core = Arc::clone(&handler.core);
    let own = std::thread::current().id();
    leave_at(&handler, ASKED, move || {
        mark_another_session(&marked, &root, 0);
        let (gate, saw) = (Arc::clone(&gate), Arc::clone(&saw));
        leave_at(&core, ASKED, move || {
            let is_own = std::thread::current().id() == own;
            *saw.lock().unwrap() = Some((gate.try_lock().is_ok(), is_own));
        });
    });
    let answer = answer_on(&handler, HIS, delete_ses()).await;
    assert!(answer.contains("\"ok\":true"), "{answer}");
    assert_eq!(*is_free.lock().unwrap(), Some((true, true)));
}

/// The count that the copy compares is read ahead of the first question about the prior conversations. A pass asks them
/// twice, `ses` and then `shared`, on which bob holds a mark; her first pass stands behind the second answer about `ses`. It
/// rejects a count that is read behind the questions or between two of them.
#[tokio::test(flavor = "current_thread")]
async fn a_descent_compares_the_count_ahead_of_its_questions() {
    let (handler, store, _dir, root) = session_of_nobody().await;
    bobs_pass_on_a_second_prior(&handler, &root).await;
    let (pass, core) = (her_first_pass(&handler), Arc::clone(&handler.core));
    leave_at(&handler, ASKED, move || leave_at(&core, ASKED, pass));
    let descent = fork_of("shared", json!([["shared", "ses", 2], ["ses", "fork", 3]]));
    let answer = answer_on(&handler, HIS_FORK, descent).await;
    assert_eq!(answer, ANOTHER_ROOTS_SESSION);
    assert_eq!(rows_of(&store, "fork"), (None, 0, Vec::new()));
    assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[ALICES_TERM]));
}

/// Bob's accepted pass on a session `shared`, which marks it as his.
async fn bobs_pass_on_a_second_prior(handler: &Handler, root: &Path) {
    let mut his = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, "shared");
    his.principal = Some("bob".to_owned());
    handler.bind_route(test_route(20), his);
    let mut own = stored_window();
    own["session_id"] = json!("shared");
    accepted_pass(handler, 20, own).await;
}

/// A first mark on another session sends the copy to another attempt, which copies. Where one overtakes every attempt, the
/// pass asks as often as a lineage lookup that deletes overtake, answers `store_unavailable` and has copied nothing. The
/// clock stands still but for the hook, which moves it by the lookup's wait, by two fifths of it or not at all: behind an
/// attempt that began within the wait another follows. A person who holds a mark of the prior in this process is tried again
/// as well, and so is a route of nobody, whose copies the first rows of other sessions overtake. It rejects a loop with no
/// end, a pass that gives up behind one attempt, behind three within the wait or behind the third that ends past it, and a
/// copy that compares for a person alone. The writes are bounded, so that a loop with no end copies and fails here.
#[tokio::test(flavor = "current_thread")]
async fn a_descent_that_first_marks_overtake_is_tried_again_and_ends() {
    let fork_of_nobody = 21;
    let (two_fifths, no_end) = (LINEAGE_WAIT * 2 / 5, LINEAGE_QUESTIONS + 3);
    for (channel, overtaken, step, attempted) in [
        (HIS_FORK, 1, LINEAGE_WAIT, 1),
        (
            HIS_FORK,
            LINEAGE_QUESTIONS + 1,
            Duration::ZERO,
            LINEAGE_QUESTIONS + 1,
        ),
        (
            HIS_FORK,
            LINEAGE_QUESTIONS + 2,
            LINEAGE_WAIT,
            LINEAGE_QUESTIONS,
        ),
        (HIS_FORK, no_end, two_fifths, LINEAGE_QUESTIONS + 1),
        (fork_of_nobody, 2, LINEAGE_WAIT, 2),
        (
            fork_of_nobody,
            LINEAGE_QUESTIONS + 2,
            LINEAGE_WAIT,
            LINEAGE_QUESTIONS,
        ),
        (HER_FORK, 2, LINEAGE_WAIT, 2),
    ] {
        let (handler, store, _dir, root) = session_of_nobody().await;
        let fork = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, "fork");
        handler.bind_route(test_route(fork_of_nobody), fork);
        if channel == HER_FORK {
            accepted_pass(&handler, HERS, stored_window()).await;
        }
        passes_settled(&handler).await;
        tokio::time::pause();
        let attempts = Arc::new(AtomicUsize::new(0));
        let core = Arc::clone(&handler.core);
        let write = if channel == fork_of_nobody {
            row_of_another_session
        } else {
            mark_another_session
        };
        overtake(
            AHEAD_OF_THE_COPY,
            core,
            &store,
            &root,
            &attempts,
            (overtaken, step, write),
        );
        let answer = answer_on(&handler, channel, descent_from_ses()).await;
        tokio::time::resume();
        let copied = rows_of(&store, "fork");
        assert_eq!(attempts.load(Ordering::SeqCst), attempted, "{answer}");
        if attempted < overtaken {
            assert!(answer.starts_with("store_unavailable: "), "{answer}");
            assert_eq!(copied, (None, 0, Vec::new()));
            passes_settled(&handler).await;
            let mut rows = rows_of_each_table(&store).into_iter();
            let of_the_fork = |(_, rows): (_, Vec<String>)| {
                rows.into_iter().find(|row| row.contains("Text(\"fork\")"))
            };
            assert_eq!(rows.find_map(of_the_fork), None);
        } else {
            assert!(answer.contains("\"lineage_descent_disposition\":\"descended\""));
            assert_eq!(copied.1, 3);
            let rows = rows_of_each_table(&store);
            let mut rows = rows.iter().flat_map(|(_, rows)| rows);
            assert!(rows.any(|row| row.contains("Text(\"fork\")")), "the look");
        }
    }
}

/// Writes for a further session at each of the first `overtaken` runs that come to the step `at`, and moves the clock by `step`.
fn overtake(
    at: &'static str,
    core: Arc<HandlerCore>,
    store: &Arc<MemoryStore>,
    root: &Path,
    attempts: &Arc<AtomicUsize>,
    (overtaken, step, write): (usize, Duration, fn(&MemoryStore, &Path, usize)),
) {
    let (store, root, attempts) = (Arc::clone(store), root.to_owned(), Arc::clone(attempts));
    let handler = Arc::clone(&core);
    leave_at(&handler, at, move || {
        let attempt = attempts.fetch_add(1, Ordering::SeqCst);
        write(&store, &root, attempt);
        let advance = tokio::time::advance(step);
        tokio::runtime::Handle::current().block_on(advance);
        if attempt + 1 < overtaken {
            overtake(at, core, &store, &root, &attempts, (overtaken, step, write));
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
        reduce("1"),
        note(json!({ "action": "read" })),
        note(note_write()),
        note(note_of_the_memory_project()),
        delivery("transform.ack"),
        delivery("transform.nack"),
    ] {
        let (_, store, _dir, root) = session_made_by(HERS, default_test_config()).await;
        mint_drop_tag(&store, "m1#0");
        raise_a_project_of_no_root(&store);
        let handler = restarted_with_persons(&store, &root);
        *handler.store.lock().unwrap() = None;
        let (slot, opened) = (Arc::clone(&handler.store), Arc::clone(&store));
        leave_at(&handler, FACADE_ASKED, move || {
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
/// at the directory that it left is given no proof, her own there too, and the one at the directory that it names serves
/// her. Alice's mark refuses bob at both, also the discovery, which no root refuses. It rejects a read that goes by the
/// link's spelling, and one that gives the marks of the route's root alone.
#[cfg(unix)]
#[tokio::test(flavor = "current_thread")]
async fn a_link_changed_ahead_of_the_question_takes_the_proof_and_leaves_the_mark() {
    let (_, store, dir, old) = session_made_by(HERS, default_test_config()).await;
    let [left, named] = ["left", "named"].map(|name| dir.path().join(name));
    std::fs::rename(&old, &left).unwrap();
    std::fs::create_dir(&named).unwrap();
    std::os::unix::fs::symlink(&named, &old).unwrap();
    for root in [&left, &named] {
        for request in [boundary_of_ses(), status_with_segments()] {
            let handler = restarted_with_persons(&store, root);
            assert_refused_to(&handler, &store, HIS, request).await;
        }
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
    leave_at(&handler, FACADE_ASKED, her_first_pass(&handler));
    let answer = answer_on(&handler, 20, facade_call("eidnara_note", note_write())).await;
    assert!(answer.contains("Saved session note"), "{answer}");
    assert_eq!(store.first_marks(), 2, "the hook ran");
}

/// A status asks once where no first mark is written during it, and once more behind each one, here of another session: the
/// last question, behind which none is written, lets it answer what it has read since. It rejects a status that takes its second
/// answer whatever the count says, one that asks again in every call, and one whose turns each stand on the last one's
/// stack, which 200 of them end.
#[tokio::test(flavor = "current_thread")]
async fn a_status_asks_once_more_for_each_first_mark_behind_its_question() {
    for marked in [0, 1, 5, 200] {
        let (handler, store, _dir, root) = session_of_nobody().await;
        let asked = Arc::new(AtomicUsize::new(0));
        let core = Arc::clone(&handler.core);
        count_and_mark(core, ASKED, &store, &root, &asked, marked);
        let marks = store.first_marks();
        assert_served_both_segments(&handler, HIS).await;
        assert_eq!(asked.load(Ordering::SeqCst), marked + 1);
        assert_eq!(store.first_marks(), marks + 2 * marked as u64);
    }
}

/// Comes to `step` once in each turn of a request on `ses`: counts that up to one more than is expected, and marks a session
/// of its own behind each of the first `marked`.
fn count_and_mark(
    core: Arc<HandlerCore>,
    step: &'static str,
    store: &Arc<MemoryStore>,
    root: &Path,
    asked: &Arc<AtomicUsize>,
    marked: usize,
) {
    let (store, root, asked) = (Arc::clone(store), root.to_owned(), Arc::clone(asked));
    let handler = Arc::clone(&core);
    leave_at(&handler, step, move || {
        let at = asked.fetch_add(1, Ordering::SeqCst);
        if at < marked {
            mark_another_session(&store, &root, at);
            count_and_mark(core, step, &store, &root, &asked, marked);
        } else {
            leave_at(&core, step, move || {
                asked.fetch_add(1, Ordering::SeqCst);
            });
        }
    });
}

/// The status of a Pi session loads the configuration for the models that Pi does not have, and that load writes its
/// warnings to the log. It reads the configuration's files as often with three first marks behind its question as with none.
/// It rejects a status that loads the configuration in a turn that a first mark overtakes.
#[tokio::test(flavor = "current_thread")]
async fn a_status_loads_the_configuration_once_whatever_the_number_of_its_turns() {
    let mut read = Vec::new();
    for marked in [0, 3] {
        let producer = Arc::new(ProducerState::default());
        let (_, store, _dir, root) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        let reads = Arc::new(AtomicUsize::new(0));
        let mut handler = Handler::with_producer_factory_and_config(
            Arc::new(TestProducerFactory { state: producer }),
            default_test_config(),
        );
        let core = Arc::get_mut(&mut handler.core).expect("the handler is not shared yet");
        core.fixed_config = None;
        let counted = Arc::clone(&reads);
        core.tier_reader = Arc::new(move |project_root, held| {
            counted.fetch_add(1, Ordering::SeqCst);
            project_root.and_then(|root| config::read_tier(Some(root), held))
        });
        handler.install_store_for_test(Arc::clone(&store));
        let refused = host_runtime::model_execution::pi::RefusedModels::default();
        refused.record("made-up/absent", "made-up/present");
        let handler = handler.with_refused_models(refused);
        let mut his = binding_with_harness(root.to_str().unwrap(), PI_HARNESS, "ses");
        his.principal = Some("bob".to_owned());
        handler.bind_route(test_route(HIS), his);
        let asked = Arc::new(AtomicUsize::new(0));
        let core = Arc::clone(&handler.core);
        count_and_mark(core, ASKED, &store, &root, &asked, marked);
        let answer = answer_on(&handler, HIS, status_with_segments()).await;
        assert!(answer.contains("\"ok\":true"), "{answer}");
        assert_eq!(asked.load(Ordering::SeqCst), marked + 1, "its turns");
        read.push(reads.load(Ordering::SeqCst));
    }
    assert!(read[0] > 0, "the status read the configuration");
    assert_eq!(read[0], read[1]);
}

/// The bind of the route's authority is the first write of a note that names the project, so her first pass behind it
/// refuses the request no more: a refused request has written nothing. It rejects a refusal behind the bind.
#[tokio::test(flavor = "current_thread")]
async fn a_note_that_bound_its_routes_authority_is_refused_no_more() {
    let (handler, store, _dir, root) = session_of_nobody().await;
    leave_at(&handler, AUTHORITY_LOOKED, her_first_pass(&handler));
    let note = facade_call("eidnara_note", note_of_the_memory_project());
    let answer = answer_on(&handler, HIS, note).await;
    assert!(answer.contains("Saved session note"), "{answer}");
    assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[ALICES_TERM]));
}

/// `manifest.get` needs no store, so with none open it is served by what the process holds. Where the store opens behind its
/// question and her first pass commits, it is refused and leaves the session's selection as her pass froze it. The control:
/// with the store still closed it is served. It rejects a count that reads "no store" as nothing to compare.
#[tokio::test(flavor = "current_thread")]
async fn a_manifest_asks_again_where_the_store_opened_behind_its_question() {
    for opens in [false, true] {
        let (_, store, _dir, root) = session_made_by(NOBODYS, default_test_config()).await;
        let handler = Arc::new(restarted_with_persons(&store, &root));
        *handler.store.lock().unwrap() = None;
        let (slot, opened) = (Arc::clone(&handler.store), Arc::clone(&store));
        let pass = her_first_pass(&handler);
        if opens {
            leave_at(&handler, ASKED, move || {
                *slot.lock().unwrap() = Some(opened);
                pass();
            });
        }
        let answer = answer_on(&handler, HIS, light_surface_of_ses("manifest.get")).await;
        assert_eq!(answer == ANOTHER_ROOTS_SESSION, opens, "{answer}");
        let held = handler.prompt_surface_epochs.lock().unwrap();
        let held = format!("{:?}", held.get("ses"));
        assert_eq!(held.to_lowercase().contains("light"), !opens, "{held}");
    }
}

/// Her pass has committed and is held ahead of what the process learns of it, so the store alone holds her mark. Bob's
/// second question finds it there. It rejects a second question that goes by what the process holds.
#[tokio::test(flavor = "current_thread")]
async fn an_act_is_refused_by_a_mark_that_the_store_alone_holds() {
    for act in [status_with_segments(), todo_of_ses()] {
        let (handler, store, _dir, root) = session_of_nobody().await;
        let (committed, is_committed) = std::sync::mpsc::channel::<()>();
        let (release, released) = std::sync::mpsc::channel::<()>();
        *handler.after_transform_commit.lock().unwrap() = Some(Box::new(move || {
            committed.send(()).unwrap();
            let _ = released.recv();
        }));
        let (pass, running) = (her_first_pass(&handler), Arc::new(Mutex::new(None)));
        let (started, core) = (Arc::clone(&running), Arc::clone(&handler.core));
        let of_ses = |core: &HandlerCore| {
            let roots = core.transform_session_roots.lock().unwrap();
            let held = roots.get("ses").cloned().unwrap_or_default();
            held.iter()
                .filter(|root| root.to_string_lossy().contains('\0'))
                .count()
        };
        let marks_held = Arc::new(Mutex::new(None));
        let saw = Arc::clone(&marks_held);
        leave_at(&handler, BOUND, move || {
            *started.lock().unwrap() = Some(std::thread::spawn(pass));
            is_committed.recv().unwrap();
            *saw.lock().unwrap() = Some(of_ses(&core));
        });
        let answer = answer_on(&handler, HIS, act.clone()).await;
        let rows = rows_of(&store, "ses");
        let todo = store.load("ses").unwrap().meta.last_todo_state;
        drop(release);
        let pass = running.lock().unwrap().take().expect("the hook ran");
        pass.join().unwrap();
        assert_eq!(answer, ANOTHER_ROOTS_SESSION, "{act}");
        assert_eq!(*marks_held.lock().unwrap(), Some(0));
        assert_eq!(rows.2, root_values(&root, &[ALICES_TERM]));
        assert!(!format!("{todo:?}").contains("in_progress"), "{todo:?}");
    }
}

/// What the process holds of any session's lineage goes, as at a restart.
fn forget_lineage(handler: &HandlerCore) {
    handler.transform_session_roots.lock().unwrap().clear();
    handler.transform_route_channels.lock().unwrap().clear();
}

/// A seed of the session is pending. Bob's batch that does not decode, or whose envelope lacks a member, would discard it:
/// behind her first pass it is refused, also where the store opens behind his question, and the last batch applies with what
/// the first one held. It rejects a compare behind the discard, and a count that reads "no store" as nothing to compare.
#[tokio::test(flavor = "current_thread")]
async fn an_overtaken_state_sync_discards_no_pending_seed() {
    let mut broken = seed_batch(1, 2, 0, 0);
    broken["shadow_generation"] = json!("no number");
    let mut partial = seed_batch(1, 2, 0, 0);
    partial.as_object_mut().unwrap().remove("seed_id");
    for (request, opens) in [(broken.clone(), false), (partial, false), (broken, true)] {
        let (handler, store, _dir, _root) = session_of_nobody().await;
        let mut first = seed_batch(0, 2, 0, 0);
        first["pending_agent_drops"] = json!([{ "block_id": "m1#0", "queued_at_ms": 1 }]);
        let staged = answer_on(&handler, NOBODYS, first).await;
        assert!(staged.contains("\"staged\":true"), "{staged}");
        let (slot, opened) = (Arc::clone(&handler.store), Arc::clone(&store));
        if opens {
            *slot.lock().unwrap() = None;
            forget_lineage(&handler);
        }
        let pass = her_first_pass(&handler);
        leave_at(&handler, ASKED, move || {
            *slot.lock().unwrap() = Some(opened);
            pass();
        });
        let answer = answer_on(&handler, HIS, request).await;
        assert_eq!(answer, ANOTHER_ROOTS_SESSION);
        assert_eq!(store.first_marks(), 2, "the hook ran");
        let last = answer_on(&handler, HERS, seed_batch(1, 2, 0, 0)).await;
        assert!(last.contains("\"shadow_seq\":1"), "{last}");
        let drops = store.load_pending_agent_drops("ses").unwrap();
        let drops: Vec<&str> = drops.iter().map(|drop| &*drop.target_id).collect();
        assert_eq!(drops, ["m1#0"]);
    }
}

/// The rule asked again behind an overtaken copy stands behind the pass's checkpoints. With capture on, the refused
/// descent has handed the new assistant message of its own window to capture, and its route stays registered as a live
/// transform route of its session until it closes: until then a route of that session at another root is refused, and
/// behind it served, but where the message that was handed in has given the session its route's lineage. Nothing of the prior
/// is written, and the descent gives the target no lineage row. It rejects a refusal that copies,
/// and holds what the wire document says of the last check. On a route with a transient tool nothing is handed to capture
/// until a pass has committed, so there the refused descent has handed none.
#[tokio::test(flavor = "current_thread")]
async fn a_descent_refused_at_its_copy_has_handed_its_window_to_capture() {
    for (transient_tools, pending) in [(&[][..], 1), (&["vault_read"][..], 0)] {
        refuse_a_descent_that_captures(transient_tests::listed(transient_tools), pending).await;
    }
}

async fn refuse_a_descent_that_captures(transient_tools: transient::TransientTools, pending: i64) {
    let captures = DaemonConfig {
        memory_auto_capture: true,
        transient_tools,
        ..default_test_config()
    };
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir, root) = handler_with_store(producer, captures.clone());
    bind_persons(&handler, &root, &captures);
    accepted_pass(&handler, NOBODYS, request(vec![ck("m1", 1, "a")])).await;
    let segments = [stored_comp(1, 1, 2, "m2", "the first segment")];
    store.append_history_segments("ses", &segments).unwrap();
    let handler = Arc::new(handler);
    let mut his = binding_with_harness(root.to_str().unwrap(), PI_HARNESS, "fork");
    his.principal = Some("bob".to_owned());
    his.config = captures;
    let queue = his.reader().reader_key();
    let given = [
        canonical_root(&root).display().to_string(),
        memory_store::marked_root(
            canonical_root(&root),
            his.reader().principal_term().unwrap(),
        )
        .display()
        .to_string(),
    ];
    let given = if pending == 1 {
        given.to_vec()
    } else {
        Vec::new()
    };
    handler.bind_route(test_route(20), his);
    let elsewhere = dir.path().join("other-project");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let beside = binding_with_harness(elsewhere.to_str().unwrap(), PI_HARNESS, "fork");
    handler.bind_route(test_route(21), beside);

    let said = |id: &str, role: &str, text: &str| {
        let content = json!([{ "type": "text", "text": text }]);
        json!({ "id": id, "message": { "role": role, "content": content } })
    };
    let window = [
        said("u1", "user", "go on"),
        said("a1", "assistant", "Use port 4321 for staging."),
    ];
    let mut descent = source_capture_tests::pi_request(&window, "test-base");
    let of_the_edge = descent_from_ses();
    for (member, value) in of_the_edge.as_object().unwrap() {
        if !["messages", "serializer_profile"].contains(&member.as_str()) {
            descent[member] = value.clone();
        }
    }
    let (pass, behind) = (her_first_pass(&handler), Arc::new(Mutex::new(None)));
    let (stored, saw) = (Arc::clone(&store), Arc::clone(&behind));
    leave_at(&handler, AHEAD_OF_THE_COPY, move || {
        pass();
        *saw.lock().unwrap() = Some((rows_of(&stored, "ses"), stored.load("ses").unwrap().meta));
    });
    let answer = answer_on(&handler, 20, descent).await;
    assert_eq!(answer, ANOTHER_ROOTS_SESSION);
    passes_settled(&handler).await;
    let (rows, meta) = behind.lock().unwrap().take().expect("the hook ran");
    assert_eq!(rows_of(&store, "ses"), rows);
    assert_eq!(store.load("ses").unwrap().meta, meta);
    assert_eq!(rows_of(&store, "fork"), (None, 0, given));
    assert_eq!(
        store.memory_capture_status(&queue).unwrap().pending,
        pending
    );

    let mut status = status_with_segments();
    status["session_id"] = json!("fork");
    let refused = answer_on(&handler, 21, status.clone()).await;
    assert_eq!(refused, ANOTHER_ROOTS_SESSION);
    handler.unbind_route(test_route(20));
    let behind = answer_on(&handler, 21, status).await;
    if pending == 1 {
        assert_eq!(behind, ANOTHER_ROOTS_SESSION);
    } else {
        assert!(behind.contains("\"ok\":true"), "{behind}");
    }
}

/// Her note is the first thing that is stored of the session, as where her first pass failed and the model calls the note
/// tool in that turn: the session is hers. Another person's read, update, dismissal and write are refused, and so is a route
/// of another project; her own read answers her note, she writes another, and her first pass behind them is accepted. Fails for a note that leaves the session with no owner, whose text he then reads.
#[tokio::test(flavor = "current_thread")]
async fn a_note_ahead_of_any_pass_gives_the_session_to_who_wrote_it() {
    const HER_NOTE: &str = "the vault code is under the blue stone";
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir, root) = handler_with_store(producer, default_test_config());
    bind_persons(&handler, &root, &default_test_config());
    let elsewhere = dir.path().join("other-project");
    std::fs::create_dir_all(&elsewhere).unwrap();
    bind_ses(&handler, 21, &elsewhere);
    let on = async |channel, arguments| {
        answer_on(&handler, channel, facade_call("eidnara_note", arguments)).await
    };
    let counted = store.first_marks();
    let noted = on(HERS, json!({"action": "write", "content": HER_NOTE})).await;
    assert!(noted.contains("Saved session note #1."), "{noted}");
    let discovered = answer_on(&handler, HIS, boundary_of_ses()).await;
    assert_eq!(discovered, ANOTHER_ROOTS_SESSION);
    for arguments in [
        json!({"action": "read"}),
        json!({"action": "update", "note_id": 1, "content": "his words"}),
        json!({"action": "dismiss", "note_id": 1}),
        json!({"action": "write", "content": "his note"}),
    ] {
        for channel in [HIS, 21] {
            let answer = on(channel, arguments.clone()).await;
            assert_eq!(answer, ANOTHER_ROOTS_SESSION, "{channel}: {arguments}");
        }
    }
    assert_eq!(store.first_marks(), counted + 2);
    let (version, _, roots) = rows_of(&store, "ses");
    let own = canonical_root(&root).display().to_string();
    assert_eq!((version, roots.len(), &roots[0]), (None, 2, &own));
    let noted = on(HERS, json!({"action": "write", "content": "a second one"})).await;
    assert!(noted.contains("Saved session note #2."), "{noted}");
    let read = on(HERS, json!({"action": "read"})).await;
    assert!(read.contains(HER_NOTE), "{read}");
    accepted_pass(&handler, HERS, request(vec![ck("m1", 1, "a")])).await;
}

/// Only a stored note of the session gives it its owner: not words that an earlier build's note holds already, nor a note
/// with a condition. The row is of the bound root, also where the opened link leads elsewhere since. Where another directory
/// has taken that root's name there is none, as of a typed message: it would refuse the route itself. Fails for lineage by
/// any write of the tool, for the opened path resolved anew, and for a row ahead of a look at the bound root.
#[tokio::test(flavor = "current_thread")]
async fn a_note_gives_the_session_its_routes_bound_root_and_person() {
    for person in [None, Some("alice")] {
        let producer = Arc::new(ProducerState::default());
        let (handler, store, dir, root) = handler_with_store(producer, default_test_config());
        let (link, other) = (dir.path().join("link"), dir.path().join("other"));
        std::fs::create_dir(&other).unwrap();
        std::os::unix::fs::symlink(&root, &link).unwrap();
        let mut binding = binding_with_harness(link.to_str().unwrap(), PI_HARNESS, "ses");
        binding.principal = person.map(str::to_owned);
        handler.bind_route(test_route(21), binding);
        activate_notes_module_authority_via_finish_prepare(&store, link.to_str().unwrap());
        register_note_evaluator(&handler, 21, "eval-a", false).await;
        let write = async |content: &str, condition: &str| {
            let note =
                json!({"action": "write", "content": content, "surface_condition": condition});
            let answer = answer_on(&handler, 21, facade_call("eidnara_note", note)).await;
            assert!(answer.contains("\"isError\":false"), "{content}: {answer}");
            rows_of(&store, "ses").2
        };
        let term = person.map(|_| ALICES_TERM);
        let own = root_values(&root, term.as_slice());
        assert_eq!(write("older", "").await, own, "a blank condition");
        forget_owners(&handler);
        assert_eq!(write("older", "").await, [""; 0], "nothing was stored");
        assert_eq!(write("the project's", "once it rains").await, [""; 0]);
        assert_eq!(write("newer", "").await, own);

        forget_owners(&handler);
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&other, &link).unwrap();
        assert_eq!(write("through the link", "").await, own);
        forget_owners(&handler);
        std::fs::rename(&root, dir.path().join("moved")).unwrap();
        std::os::unix::fs::symlink(&other, &root).unwrap();
        assert_eq!(write("at a replaced root", "").await, [""; 0]);
        let status = answer_on(&handler, 21, status_of("session.status", json!("ses"))).await;
        assert!(status.contains("\"ok\":true"), "{status}");
    }
}

/// A session of an earlier build has stored state and no owner, and a pass alone gives it one. The first project's message
/// lands between the other project's read of it and its commit: the pass commits and gives the session its own project, and
/// the first project is refused from there on. Fails for a message that gives such a session its route: what the pass had
/// written ahead of its commit is then another's.
#[tokio::test(flavor = "current_thread")]
async fn a_message_gives_an_earlier_builds_session_no_owner_and_the_pass_does() {
    const OLD: &str = "stored-by-an-earlier-build";
    let (handler, store, _dir, root) = two_projects_of_one_id();
    let other = handler
        .facade_binding(test_route(OTHER))
        .unwrap()
        .project_root;
    for (channel, root) in [(21, &root), (22, &other)] {
        let binding = binding_with_harness(root.to_str().unwrap(), PI_HARNESS, OLD);
        handler.bind_route(test_route(channel), binding);
    }
    let (core, meta) = (cache_stability::CoreState::empty(), ModuleMeta::default());
    store.commit(OLD, None, &core, &meta).unwrap();
    let typed_at = root.clone();
    let stored = Arc::clone(&store);
    transform::install_transform_attempt_hook(OLD, move || typed_first(&stored, OLD, &typed_at));
    let mut window = request(vec![ck("x1", 1, "another conversation")]);
    window["session_id"] = json!(OLD);
    let passed = answer_on(&handler, 22, window).await;
    assert!(passed.contains("\"committed\":true"), "{passed}");
    assert_eq!(rows_of(&store, OLD).2, root_values(&other, &[]));
    let queue = kernel_routes::ProjectBinding::new(&root).reader_key();
    let waits = store.memory_capture_status(&queue).unwrap().pending;
    assert_eq!(waits, 1, "the message landed beside the pass");
    let status = json!({"method": "session.status", "session_id": OLD});
    let served = answer_on(&handler, 22, status.clone()).await;
    assert!(served.contains("\"ok\":true"), "{served}");
    assert_eq!(answer_on(&handler, 21, status).await, ANOTHER_ROOTS_SESSION);
}

/// The session is deleted while its project's pass runs, and another project's first to-do list makes it anew with the same
/// version of stored state. The pass is refused and leaves that state as it is. Fails for a commit that goes by the version
/// alone: it writes onto the other project's session and gives it a second owner.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_commits_nothing_onto_a_session_that_was_made_anew_at_the_same_version() {
    const AGAIN: &str = "deleted-and-made-anew-beside-a-pass";
    let (handler, store, _dir, root) = two_projects_of_one_id();
    let other = handler.facade_binding(test_route(OTHER)).unwrap();
    let binding = SessionBinding {
        session: AGAIN.to_owned(),
        ..other.clone()
    };
    handler.bind_route(test_route(22), binding);
    first_row(&store, AGAIN, &other.project_root);
    let (core, stored, at) = (Arc::clone(&handler.core), Arc::clone(&store), root.clone());
    transform::install_transform_attempt_hook(&format!("fold_authority:{AGAIN}"), move || {
        let core = Arc::clone(&core);
        let deleted = std::thread::spawn(move || {
            let delete = json!({"method": "session.delete", "session_id": AGAIN});
            let deleted = core.handle_session_delete_value(test_route(22), &delete);
            tool_body(a_runtime().block_on(deleted))
        });
        assert_eq!(deleted.join().unwrap()["ok"], json!(true));
        first_row(&stored, AGAIN, &at);
    });
    let mut window = request(vec![ck("x1", 1, "a")]);
    window["session_id"] = json!(AGAIN);
    assert_eq!(answer_on(&handler, 22, window).await, ANOTHER_ROOTS_SESSION);
    assert_eq!(
        rows_of(&store, AGAIN),
        (Some(1), 0, root_values(&root, &[]))
    );
}

/// A pass with no descent asks again where first rows of other sessions overtake it, and is served once they stop. Else it
/// ends in `store_unavailable`, with nothing of the session stored. It rejects a loop with no end, and one attempt alone.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_that_first_rows_overtake_is_tried_again_and_ends() {
    for (overtaken, is_served) in [(1, true), (LINEAGE_QUESTIONS + 2, false)] {
        let (handler, store, _dir, root) = two_projects_of_one_id();
        tokio::time::pause();
        let writes = (
            overtaken,
            LINEAGE_WAIT,
            row_of_another_session as fn(&MemoryStore, &Path, usize),
        );
        overtake(
            "transform_run:ses",
            Arc::clone(&handler.core),
            &store,
            &root,
            &Arc::default(),
            writes,
        );
        let answer = answer_on(&handler, OTHER, request(vec![ck("m1", 1, "a")])).await;
        tokio::time::resume();
        passes_settled(&handler).await;
        assert_eq!(answer.contains("\"committed\":true"), is_served, "{answer}");
        assert_eq!(
            answer.starts_with("store_unavailable: "),
            !is_served,
            "{answer}"
        );
        let (version, _, roots) = rows_of(&store, "ses");
        let trace = store.load_pass_trace("ses").unwrap();
        let stored = (version.is_some(), !roots.is_empty(), trace.is_some());
        assert_eq!(stored, (is_served, is_served, is_served));
    }
}

/// Ahead of the commit behind his descent's copy, her first pass marks the prior and another write moves the fork's row: the
/// next attempt asks again and he is refused. The copy stands, with nothing of the pass behind it. It rejects an attempt
/// that goes on by the answer of the first.
#[tokio::test(flavor = "current_thread")]
async fn a_descent_refused_behind_its_copy_leaves_the_copy_and_nothing_of_the_pass() {
    const FORK: &str = "refused-behind-its-copy";
    let (handler, store, _dir, root) = session_of_nobody().await;
    let mut his = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, FORK);
    his.principal = Some("bob".to_owned());
    handler.bind_route(test_route(22), his);
    let (pass, behind) = (her_first_pass(&handler), Arc::new(Mutex::new(None)));
    let (stored, saw) = (Arc::clone(&store), Arc::clone(&behind));
    transform::install_transform_attempt_hook(FORK, move || {
        pass();
        first_row_by(&stored, FORK, Path::new("/unused"), None);
        let trace = stored.load_pass_trace(FORK).unwrap();
        *saw.lock().unwrap() = Some((rows_of(&stored, FORK), trace));
    });
    let descent = descent_from_ses()
        .to_string()
        .replace("\"fork\"", &format!("\"{FORK}\""));
    let answer = answer_on(&handler, 22, serde_json::from_str(&descent).unwrap()).await;
    assert_eq!(answer, ANOTHER_ROOTS_SESSION);
    passes_settled(&handler).await;
    let (rows, trace) = behind.lock().unwrap().take().expect("the hook ran");
    assert_eq!((rows.1, &rows.2), (3, &root_values(&root, &[])), "the copy");
    assert_eq!(rows_of(&store, FORK), rows);
    assert_eq!(store.load_pass_trace(FORK).unwrap(), trace);
}

/// A pass that commits nothing: a subagent's pass that names a switched lineage goes through as it came.
fn window_that_commits_nothing() -> Value {
    let mut window = request(vec![ck("m1", 1, "a")]);
    window["lineage_switched"] = json!(true);
    window["is_subagent"] = json!(true);
    window
}

/// Runs `hook` behind the last lineage question of the next pass on `ses`, which asks ahead of its turn in the lane, and
/// again once it has it.
fn leave_behind_the_last_question(handler: &Arc<Handler>, hook: impl FnOnce() + Send + 'static) {
    let core = Arc::clone(&handler.core);
    leave_at(handler, ASKED, move || leave_at(&core, ASKED, hook));
}

/// A primary pass on a Pi route with capture on names a descent with no edge, so it commits nothing, and another project's
/// first row stands behind its last question. It is refused behind its checkpoints, and the route stays registered as a live
/// transform route until it closes. The assistant message of its own window was handed to capture, which refuses it as it
/// refuses the pass, so it waits nowhere. It rejects a queue that takes what such a pass hands in.
#[tokio::test(flavor = "current_thread")]
async fn a_refused_pass_that_commits_nothing_leaves_nothing_of_its_window_in_capture() {
    // Behind the first row of another session the same pass is accepted, and its message waits.
    for (made, pending) in [("ses", 0), ("another", 1)] {
        let (handler, store, _dir, root) = two_projects_of_one_id();
        let mut binding = handler.facade_binding(test_route(OTHER)).unwrap();
        binding.harness = PI_HARNESS.into();
        binding.config = DaemonConfig {
            memory_auto_capture: true,
            ..default_test_config()
        };
        let queue = binding.reader().reader_key();
        handler.bind_route(test_route(OTHER), binding);
        let said = |id: &str, role: &str, text: &str| {
            let content = json!([{ "type": "text", "text": text }]);
            json!({ "id": id, "message": { "role": role, "content": content } })
        };
        let window = [
            said("u1", "user", "go on"),
            said("a1", "assistant", "Use port 4321 for staging."),
        ];
        let mut window = source_capture_tests::pi_request(&window, "test-base");
        window["session_id"] = json!("ses");
        window["lineage_switched"] = json!(true);
        let stored = Arc::clone(&store);
        leave_behind_the_last_question(&handler, move || first_row(&stored, made, &root));
        let answer = answer_on(&handler, OTHER, window).await;
        passes_settled(&handler).await;
        if pending == 0 {
            assert_eq!(answer, ANOTHER_ROOTS_SESSION);
        } else {
            assert!(answer.contains("\"committed\":false"), "{answer}");
        }
        let waits = store.memory_capture_status(&queue).unwrap().pending;
        assert_eq!(waits, pending, "{made}");
        let is_registered = || {
            let routes = handler.transform_route_channels.lock().unwrap();
            routes.contains_key(&test_route(OTHER))
        };
        assert!(is_registered());
        handler.unbind_route(test_route(OTHER));
        assert!(!is_registered());
    }
}

/// A pass that is accepted and stores nothing gives the session its project in this process alone, and no person. What is
/// typed then in another project is refused and waits nowhere, as a pass there is; what is typed in the first project gives
/// the session who typed it, and another person of the project, whose the pass was, is refused from there on. Fails for a
/// queue that asks the store's rows alone: both projects are then served the one conversation.
#[tokio::test(flavor = "current_thread")]
async fn what_is_typed_beside_a_pass_that_stored_nothing_is_refused() {
    for is_another_project in [true, false] {
        let (handler, store, _dir, root) = two_projects_of_one_id();
        let mut first = handler.facade_binding(test_route(OTHER)).unwrap();
        first.config.memory_auto_capture = true;
        first.principal = Some("alice".to_owned());
        let mut second = first.clone();
        if is_another_project {
            second = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, "ses");
            second.config.memory_auto_capture = true;
            second.principal = Some("alice".to_owned());
        } else {
            second.principal = Some("bob".to_owned());
        }
        let waits = |binding: &SessionBinding| {
            let queue = binding.reader().reader_key();
            store.memory_capture_status(&queue).unwrap().pending
        };
        handler.bind_route(test_route(OTHER), first.clone());
        handler.bind_route(test_route(21), second.clone());
        let passed = answer_on(&handler, OTHER, window_that_commits_nothing()).await;
        assert!(passed.contains("\"committed\":false"), "{passed}");
        passes_settled(&handler).await;
        let typed = |id: &str| {
            json!({
                "method": "memory.capture", "session_id": "ses", "model": "test/model",
                "messages": [{"id": id, "role": "user", "text": "Use port 4321 for staging."}],
            })
        };
        // The first pass leaves its root in the process, and no mark of its person: nobody's stored state is there to be read.
        let (owner, other) = if is_another_project {
            ((OTHER, &first), (21, &second))
        } else {
            ((21, &second), (OTHER, &first))
        };
        if is_another_project {
            let offered = handler
                .handle_memory_capture(test_route(21), &typed("u1"))
                .await;
            assert_eq!(tool_body(offered)["state"], "project_mismatch");
        }
        let offered = handler
            .handle_memory_capture(test_route(owner.0), &typed("u2"))
            .await;
        assert_eq!(
            tool_body(offered)["state"],
            "accepted",
            "{is_another_project}"
        );
        let offered = handler
            .handle_memory_capture(test_route(other.0), &typed("u3"))
            .await;
        let mismatch = json!({"state": "project_mismatch", "accepted": []});
        assert_eq!(tool_body(offered), mismatch, "{is_another_project}");
        assert_eq!(
            (waits(owner.1), waits(other.1)),
            (1, 0),
            "{is_another_project}"
        );
        assert_eq!(rows_of(&store, "ses").2.len(), 2, "{is_another_project}");
        let pass = answer_on(&handler, other.0, request(vec![ck("x1", 1, "b")])).await;
        assert_eq!(pass, ANOTHER_ROOTS_SESSION, "{is_another_project}");
        accepted_pass(&handler, owner.0, request(vec![ck("m1", 1, "a")])).await;
        if is_another_project {
            // Once the store has the session on the other project too, as of a moved folder, its route is taken: the store's
            // word goes ahead of what this process holds.
            let gone = "DELETE FROM memory_capture_jobs";
            store.execute_tag_sql_for_test(gone).unwrap();
            let moved = format!(
                "INSERT INTO transform_session_roots(session_id,project_root,observed_at)
                 VALUES ('ses','{0}',1),('ses','{0}'||char(0)||'{ALICES_TERM}',1)",
                canonical_root(&root).display()
            );
            store.execute_tag_sql_for_test(&moved).unwrap();
            let offered = handler
                .handle_memory_capture(test_route(21), &typed("u4"))
                .await;
            assert_eq!(tool_body(offered)["state"], "accepted");
        }
    }
}

/// Another route's first message lands behind the question of a write and ahead of the write's own transaction, or its first
/// to-do list does, which stores state: the write is answered as one that asks behind it, and stores nothing. The owner's
/// own write at that place is served. Fails for a write that asks nothing in its transaction, and for one whose refusal is
/// answered as a conflict, which a further try then ends on the owner's state.
#[tokio::test(flavor = "current_thread")]
async fn a_write_is_refused_where_anothers_first_row_lands_behind_its_question() {
    for act in [
        todo_of_ses(),
        flush_ses(),
        state_sync_of_ses(),
        facade_call("eidnara_note", note_write()),
    ] {
        for (stores_state, is_owner) in [(false, false), (true, false), (false, true), (true, true)]
        {
            let case = format!("{act}, stored state: {stores_state}, the owner: {is_owner}");
            let (handler, store, _dir, root) = two_projects_of_one_id();
            bind_ses(&handler, 21, &root);
            let (stored, at) = (Arc::clone(&store), root.clone());
            leave_at(&handler, "asked_again:ses", move || {
                if stores_state {
                    first_row(&stored, "ses", &at);
                } else {
                    typed_first(&stored, "ses", &at);
                }
            });
            let route = if is_owner { 21 } else { OTHER };
            let answer = answer_on(&handler, route, act.clone()).await;
            if is_owner {
                let is_served =
                    answer.contains("\"ok\":true") || answer.contains("\"isError\":false");
                assert!(is_served, "{case}: {answer}");
                continue;
            }
            assert_eq!(answer, ANOTHER_ROOTS_SESSION, "{case}");
            let rows = (stores_state.then_some(1), 0, root_values(&root, &[]));
            assert_eq!(rows_of(&store, "ses"), rows, "{case}");
        }
    }
}

/// Behind the bind of a note's authority, which is the request's first write, a pass of the other project is accepted and
/// stores nothing, and a first mark elsewhere moves the count. The note's own look then says that the session is the other
/// project's. It is refused no more and is stored, and it gives no owner, so the other project's next pass is served. It
/// rejects a note that gives the session its route's root there.
#[tokio::test(flavor = "current_thread")]
async fn a_note_that_has_written_gives_no_owner_beside_what_the_process_holds() {
    let (handler, store, _dir, root) = two_projects_of_one_id();
    bind_ses(&handler, 21, &root);
    raise_a_project_of_no_root(&store);
    let (passing, stored, at) = (Arc::clone(&handler), Arc::clone(&store), root.clone());
    leave_at(&handler, AUTHORITY_LOOKED, move || {
        let passed = std::thread::spawn(move || {
            a_runtime().block_on(answer_on(&passing, OTHER, window_that_commits_nothing()))
        });
        let passed = passed.join().unwrap();
        assert!(passed.contains("\"committed\":false"), "{passed}");
        mark_another_session(&stored, &at, 0);
    });
    let note = facade_call("eidnara_note", note_of_the_memory_project());
    let answer = answer_on(&handler, 21, note).await;
    assert!(answer.contains("Saved session note"), "{answer}");
    assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()));
    let next = answer_on(&handler, OTHER, request(vec![ck("m1", 1, "a")])).await;
    assert!(next.contains("\"committed\":true"), "{next}");
    let other = handler.facade_binding(test_route(OTHER)).unwrap();
    let others = root_values(&other.project_root, &[]);
    assert_eq!(rows_of(&store, "ses").2, others);
}

/// A first typed message of `session` on a route at `root` that names nobody, by the store's own calls.
pub(super) fn typed_first(store: &MemoryStore, session: &str, root: &Path) {
    let reader = kernel_routes::ProjectBinding::new(root);
    let route = route_lineage(&reader, None).unwrap();
    let route = store.capture_route(session, route, || false).unwrap();
    let source = memory_store::memory_capture::CaptureSource {
        project: &reader.reader_key(),
        harness: OPENCODE_HARNESS,
        session_id: session,
        message_id: "typed-first",
        role: "user",
        text: "Use port 4321 for staging.",
    };
    let typed = store.enqueue_memory_capture_fragment(
        source,
        Default::default(),
        None,
        Some(&route),
        now_ms(),
    );
    assert!(matches!(
        typed.unwrap(),
        memory_store::memory_capture::CaptureEnqueue::Accepted { .. }
    ));
}

/// A pass of a moved session is let in by a message of its window that a stored fold covers, and the run goes on without that
/// message. Where another session's first row moves the count, the second question reads the window as it was sent, and the
/// pass is served. Fails for a question about the window that is left: it shows nothing of the session.
#[tokio::test(flavor = "current_thread")]
async fn a_moved_sessions_pass_is_asked_about_again_by_the_window_it_sent() {
    let (handler, store, dir, root) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let second = dir.path().join("other-project");
    std::fs::create_dir_all(&second).unwrap();
    bind_ses(&handler, 7, &root);
    bind_ses(&handler, 8, &second);
    let window = |from: u64, rest: &str| {
        let text = |at| if at <= 2 { "a" } else { rest };
        request(
            (from..=5)
                .map(|at| ck(&format!("m{at}"), at, text(at)))
                .collect(),
        )
    };
    accepted_pass(&handler, 7, window(1, "b")).await;
    let segments = [
        stored_comp(1, 1, 2, "m2", "the first segment"),
        stored_comp(2, 3, 4, "m4", "the second segment"),
    ];
    store.append_history_segments("ses", &segments).unwrap();
    accepted_pass(&handler, 7, window(1, "b")).await;
    let (stored, root, ran) = (
        Arc::clone(&store),
        root.clone(),
        Arc::new(AtomicU64::new(0)),
    );
    let count = Arc::clone(&ran);
    leave_at(&handler, "transform_run:ses", move || {
        row_of_another_session(&stored, &root, 0);
        count.fetch_add(1, Ordering::SeqCst);
    });
    // The plugin there knows the older fold alone, so its window begins at that one's end.
    let mut moved = window(2, "another text");
    moved["boundary"] = json!({"mid": "m2", "sequence": 1});
    let passed = answer_on(&handler, 8, moved).await;
    assert_eq!(ran.load(Ordering::SeqCst), 1);
    assert!(passed.contains("\"committed\":true"), "{passed}");
}

/// Behind the first run of a pass its session is deleted, and another project's first to-do list begins it anew ahead of the
/// rerun. The pass ends with no answer of the store and leaves that row as it stands, and no word in its trace, and the next
/// one is refused. Fails for a rerun that compares no count: it reads the other project's row and commits onto it, and for one
/// whose refusal is written as a rejection of the other project's session.
#[tokio::test(flavor = "current_thread")]
async fn a_rerun_is_refused_where_its_session_has_become_another_projects() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir, _root) = handler_with_store(producer, default_test_config());
    let other = dir.path().join("other-project");
    std::fs::create_dir_all(&other).unwrap();
    let (core, stored, at) = (Arc::clone(&handler.core), Arc::clone(&store), other.clone());
    let ran = Arc::new(Mutex::new(None));
    let saw = Arc::clone(&ran);
    leave_at(&handler, "transform_run:ses", {
        let first = Arc::clone(&core);
        move || {
            leave_at(&first, "transform_run:ses", move || {
                let deleted = std::thread::spawn(move || {
                    let delete = delete_ses();
                    let deleted = core.handle_session_delete_value(test_route(7), &delete);
                    a_runtime().block_on(deleted)
                });
                assert_eq!(tool_body(deleted.join().unwrap())["ok"], json!(true));
                first_row(&stored, "ses", &at);
                let trace = stored.load_pass_trace("ses").unwrap();
                *saw.lock().unwrap() = Some((rows_of(&stored, "ses"), trace));
            });
        }
    });
    let pass = request_with_usage(big_messages(), 48_000, 50_000);
    let answer = answer_on(&handler, 7, pass.clone()).await;
    let begun = ran.lock().unwrap().take().expect("the pass ran twice");
    assert!(answer.starts_with("store_unavailable: "), "{answer}");
    assert_eq!(answer_on(&handler, 7, pass).await, ANOTHER_ROOTS_SESSION);
    passes_settled(&handler).await;
    let trace = store.load_pass_trace("ses").unwrap();
    assert_eq!((rows_of(&store, "ses"), trace), begun);
}

/// The stored state is out of reach where a pass that commits nothing asks once more: it ends in `store_unavailable`, with
/// no root in the process and none in the store beside the other project's. It rejects a pass that goes on without the
/// answer.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_whose_last_question_cannot_be_read_ends_with_no_answer_of_the_store() {
    for person in [None, Some("alice")] {
        let (handler, store, _dir, root) = two_projects_of_one_id();
        let mut binding = handler.facade_binding(test_route(OTHER)).unwrap();
        binding.principal = person.map(str::to_owned);
        handler.bind_route(test_route(OTHER), binding);
        let (stored, at) = (Arc::clone(&store), root.clone());
        *handler.after_transform_commit.lock().unwrap() = Some(Box::new(move || {
            first_row(&stored, "ses", &at);
            let away = "ALTER TABLE cache_state RENAME TO unread";
            stored.execute_tag_sql_for_test(away).unwrap();
        }));
        let answer = answer_on(&handler, OTHER, window_that_commits_nothing()).await;
        let back = "ALTER TABLE unread RENAME TO cache_state";
        store.execute_tag_sql_for_test(back).unwrap();
        passes_settled(&handler).await;
        assert!(answer.starts_with("store_unavailable: "), "{answer}");
        assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[]));
        let roots = handler.transform_session_roots.lock().unwrap();
        assert!(roots.get("ses").is_none_or(HashSet::is_empty), "{person:?}");
    }
}

/// The first project's first row stands behind the last question of a pass of the other project that commits nothing, ahead
/// of the pass's run or behind it: the pass is refused, leaves neither a proof in the process nor, on a route that names a person, a root and a mark in the
/// store, and the session's pass trace stands whole as it was ahead of the pass, and the other project's next status and
/// delete are refused. So is a pass of
/// `alice` on her route's own root where bob's first mark stands there. The controls: behind the first row of another
/// session, and behind one that her own call or nobody's makes on her root, the pass is accepted and proves its root; and
/// so is, behind the first row of another session, a pass that only its window let in, which shows the conversation that the
/// first project's pass made. It rejects a pass that asks no more, one that is refused wherever the count has moved, also
/// by a last check that asks the plain rule without the window, and a refusal that leaves a receipt or the
/// observation of the refused pass.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_that_commits_nothing_is_refused_where_a_first_row_stands_behind_its_question() {
    const MAKING: u16 = 7;
    let (elsewhere, own) = (false, true);
    let cases = [
        (None, "ses", (elsewhere, None), true, false),
        (Some("alice"), "ses", (elsewhere, None), true, false),
        (None, "another", (elsewhere, None), false, false),
        (Some("alice"), "another", (elsewhere, None), false, false),
        (Some("alice"), "ses", (own, Some(BOBS_TERM)), true, false),
        (Some("alice"), "ses", (own, Some(ALICES_TERM)), false, false),
        (Some("alice"), "ses", (own, None), false, false),
        (None, "another", (elsewhere, None), false, true),
        (Some("alice"), "another", (elsewhere, None), false, true),
    ];
    let runs = cases
        .iter()
        .flat_map(|case| [(false, *case), (true, *case)]);
    for (has_run, (person, made, (at_root, maker), is_refused, is_let_in_by_its_window)) in runs {
        let case = format!(
            "{person:?}, {made}, own root: {at_root}, by {maker:?}, by its window: {is_let_in_by_its_window}, behind the run: {has_run}"
        );
        let (handler, store, _dir, mut root) = two_projects_of_one_id();
        if is_let_in_by_its_window {
            bind_ses(&handler, MAKING, &root);
            let passed = accepted_pass(&handler, MAKING, stored_window()).await;
            assert_eq!(passed["committed"], json!(true), "{case}");
            passes_settled(&handler).await;
        }
        let mut binding = handler.facade_binding(test_route(OTHER)).unwrap();
        binding.principal = person.map(str::to_owned);
        if at_root == own {
            root = binding.project_root.clone();
        }
        handler.bind_route(test_route(OTHER), binding);
        let (stored, at) = (Arc::clone(&store), root.clone());
        let ahead = Arc::new(Mutex::new(None));
        let saw = Arc::clone(&ahead);
        let first_row = move || {
            // No pass of `ses` ran ahead, but for the one whose conversation the window shows.
            let trace = stored.load_pass_trace("ses").unwrap();
            assert_eq!(trace.is_some(), is_let_in_by_its_window);
            first_row_by(&stored, made, &at, maker);
            stored.trace_pass_received(made, 1).unwrap();
            *saw.lock().unwrap() = stored.load_pass_trace(made).unwrap();
        };
        if has_run {
            *handler.after_transform_commit.lock().unwrap() = Some(Box::new(first_row));
        } else {
            leave_behind_the_last_question(&handler, first_row);
        }
        let answer = answer_on(&handler, OTHER, window_that_commits_nothing()).await;
        passes_settled(&handler).await;
        assert_ne!(store.first_marks(), 0, "the hook ran");
        assert!(rows_of(&store, made).0.is_some(), "{case}: the hook ran");
        let reader = handler.facade_binding(test_route(OTHER)).unwrap().reader();
        if !is_refused {
            assert!(answer.contains("\"committed\":false"), "{case}: {answer}");
            let is_proven = handler.process_proves_session("ses", reader.root(), true);
            assert!(is_proven, "{case}");
            continue;
        }
        assert_eq!(answer, ANOTHER_ROOTS_SESSION, "{case}");
        assert!(!handler.process_serves("ses", &reader, true), "{case}");
        let marks: Vec<_> = maker.into_iter().collect();
        assert_eq!(
            rows_of(&store, "ses").2,
            root_values(&root, &marks),
            "{case}"
        );
        let trace = store.load_pass_trace("ses").unwrap();
        assert!(trace.is_some(), "{case}");
        assert_eq!(trace, *ahead.lock().unwrap(), "{case}");
        let stands = held(&handler, &store);
        for act in [status_with_segments(), delete_ses()] {
            assert_eq!(answer_on(&handler, OTHER, act).await, ANOTHER_ROOTS_SESSION);
        }
        assert!(held(&handler, &store) == stands, "{case}");
    }
}

/// Another project's first to-do list lands between the last question of alice's pass, which stores nothing, and the mark
/// that the pass leaves at its end: the session is the other project's, with no row or mark of hers, and her pass is refused. Where the row is of
/// another session, or her own, her mark is written. Fails for a mark that goes by the session's stored state alone: the
/// store then holds two owners.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_that_stored_nothing_leaves_no_mark_on_a_session_that_was_taken_since() {
    for (made, is_hers, maker) in [
        ("ses", false, None),
        ("ses", true, None),
        ("ses", true, Some(BOBS_TERM)),
        ("another", false, None),
    ] {
        let (handler, store, _dir, mut root) = two_projects_of_one_id();
        let mut binding = handler.facade_binding(test_route(OTHER)).unwrap();
        binding.principal = Some("alice".to_owned());
        let her_root = binding.project_root.clone();
        handler.bind_route(test_route(OTHER), binding);
        if is_hers {
            root = her_root.clone();
        }
        let (stored, at, hers) = (Arc::clone(&store), root.clone(), her_root.clone());
        leave_at(&handler, "marks:ses", move || {
            first_row_by(&stored, made, &at, maker);
            if made == "another" {
                first_row(&stored, "ses", &hers);
            }
        });
        let passed = answer_on(&handler, OTHER, window_that_commits_nothing()).await;
        passes_settled(&handler).await;
        let is_taken = made == "ses" && (!is_hers || maker.is_some());
        let owned = if is_taken {
            root_values(&root, maker.as_slice())
        } else {
            root_values(&her_root, &[ALICES_TERM])
        };
        assert_eq!(rows_of(&store, "ses").2, owned, "{made}, {is_hers}");
        assert_eq!(passed == ANOTHER_ROOTS_SESSION, is_taken, "{passed}");
        let is_served = passed.contains("\"committed\":false");
        assert_eq!(is_served, !is_taken, "{passed}");
        // One pass further the same holds, and the store has the one owner still.
        let next = answer_on(&handler, OTHER, request(vec![ck("m1", 1, "a")])).await;
        assert_eq!(next == ANOTHER_ROOTS_SESSION, is_taken, "{next}");
        assert_eq!(rows_of(&store, "ses").2, owned, "{made}, {is_hers}");
    }
}

/// Another project's first to-do list or message lands behind the mark of a pass that stored nothing, as the last thing ahead
/// of the proof that the pass would leave in the process: the pass and the next one are refused, for a route that names a
/// person and for one that names nobody, and the store holds the other project alone. Fails for a proof that compares no
/// count: the next pass is served by it and commits onto the other project's session.
#[tokio::test(flavor = "current_thread")]
async fn a_pass_leaves_no_proof_of_a_session_that_was_taken_since_its_last_question() {
    let people = [None, Some("alice")].into_iter();
    for (person, is_typed) in people.flat_map(|person| [(person, false), (person, true)]) {
        let (handler, store, _dir, root) = two_projects_of_one_id();
        let mut binding = handler.facade_binding(test_route(OTHER)).unwrap();
        binding.principal = person.map(str::to_owned);
        handler.bind_route(test_route(OTHER), binding);
        let (stored, at) = (Arc::clone(&store), root.clone());
        let ahead = Arc::new(Mutex::new(None));
        let saw = Arc::clone(&ahead);
        leave_at(&handler, AHEAD_OF_THE_PROOF, move || {
            let lands = if is_typed { typed_first } else { first_row };
            lands(&stored, "ses", &at);
            stored.trace_pass_received("ses", 1).unwrap();
            *saw.lock().unwrap() = stored.load_pass_trace("ses").unwrap();
        });
        for window in [
            window_that_commits_nothing(),
            request(vec![ck("m1", 1, "a")]),
        ] {
            let answer = answer_on(&handler, OTHER, window).await;
            assert_eq!(answer, ANOTHER_ROOTS_SESSION, "{person:?}, {is_typed}");
            passes_settled(&handler).await;
            let owned = root_values(&root, &[]);
            assert_eq!(rows_of(&store, "ses").2, owned, "{person:?}, {is_typed}");
            let trace = store.load_pass_trace("ses").unwrap();
            assert_eq!(trace, *ahead.lock().unwrap(), "{person:?}, {is_typed}");
        }
    }
}

/// A hand-in of another project has begun and waits for the capture gate while a pass that stores nothing is accepted whole.
/// The message is refused behind it, and the next pass is served. Fails for a hand-in that asks what the process holds ahead
/// of its wait: the session is then the other project's in the store and the pass's in the process.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_hand_in_that_waited_beside_a_pass_asks_what_the_process_holds_then() {
    let (handler, store, _dir, root) = two_projects_of_one_id();
    let mut second = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, "ses");
    second.config.memory_auto_capture = true;
    handler.bind_route(test_route(21), second);
    let typed = json!({
        "method": "memory.capture", "session_id": "ses", "model": "test/model",
        "messages": [{"id": "u1", "role": "user", "text": "Use port 4321 for staging."}],
    });
    let gate = handler.capture_commit_gate.lock().unwrap();
    let mut offered = Box::pin(handler.handle_memory_capture(test_route(21), &typed));
    let mut context = std::task::Context::from_waker(std::task::Waker::noop());
    assert!(offered.as_mut().poll(&mut context).is_pending());
    let passing = Arc::clone(&handler);
    let passed = std::thread::spawn(move || {
        a_runtime().block_on(answer_on(&passing, OTHER, window_that_commits_nothing()))
    });
    let passed = passed.join().unwrap();
    assert!(passed.contains("\"committed\":false"), "{passed}");
    drop(gate);
    let mismatch = json!({"state": "project_mismatch", "accepted": []});
    assert_eq!(tool_body(offered.await), mismatch);
    assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()));
    accepted_pass(&handler, OTHER, request(vec![ck("m1", 1, "a")])).await;
}

/// A route that names nobody, and whose session this process holds proven on the root, asks no second question, whatever
/// moves the count: the stored state that a second question reads first is out of reach by then, and the status is served.
/// It is so by the session's stored state too, with no live transform route of the root left: the route is closed and bound
/// anew. Where the process has forgotten the lineage, as behind a delete, the second question finds it on another root and
/// the status is refused. It rejects a compare for every route, one for each route without a live transform route, and one
/// for a route alone that names a person.
#[tokio::test(flavor = "current_thread")]
async fn a_route_that_names_nobody_asks_again_only_where_its_session_is_not_held_proven() {
    for (is_held, is_live) in [(true, true), (true, false), (false, true)] {
        let (handler, store, _dir, root) = session_of_nobody().await;
        if !is_live {
            let bound_anew = handler.facade_binding(test_route(NOBODYS)).unwrap();
            handler.unbind_route(test_route(NOBODYS));
            handler.bind_route(test_route(NOBODYS), bound_anew);
            let routes = handler.transform_route_channels.lock().unwrap();
            assert!(routes.values().all(|(session, _)| session != "ses"));
        }
        let (core, moved) = (Arc::clone(&handler.core), Arc::clone(&store));
        *handler.status_snapshot_hook.lock().unwrap() = Some(Box::new(move || {
            mark_another_session(&moved, &root, 0);
            let change = if is_held {
                "ALTER TABLE cache_state RENAME TO unread"
            } else {
                forget_lineage(&core);
                "UPDATE transform_session_roots SET project_root = '/elsewhere' WHERE session_id = 'ses'"
            };
            moved.execute_tag_sql_for_test(change).unwrap();
        }));
        if is_held {
            assert_served_both_segments(&handler, NOBODYS).await;
            // The control: a question reads what is out of reach, so a second one would have been seen.
            let asks = answer_on(&handler, NOBODYS, status_with_segments()).await;
            assert!(asks.starts_with("store_unavailable: "), "{asks}");
        } else {
            let answer = answer_on(&handler, NOBODYS, status_with_segments()).await;
            assert_eq!(answer, ANOTHER_ROOTS_SESSION);
        }
    }
}

/// A route is bound to the project's authority already, through the project's memories, and each note that names the project
/// binds it again. Where nothing is left under the route's root, that changes no row: her first pass behind the bind refuses
/// the note, and each row is as her pass left it. Where an earlier note still stands under the root, the bind moves it to the
/// project, so the request has written, and it is served. It rejects a request that counts as settled by a bind that changed
/// no row, and a refusal behind one that did.
#[tokio::test(flavor = "current_thread")]
async fn a_note_on_a_bound_route_is_refused_only_where_the_bind_changed_nothing() {
    for is_left_under_the_root in [false, true] {
        let (handler, store, _dir, root) = session_made_by(NOBODYS, default_test_config()).await;
        let handler = Arc::new(handler);
        let root = root.to_str().unwrap();
        activate_module_authority(&store, "context", MEMORY_PROJECT, root, "memories");
        if is_left_under_the_root {
            let earlier = json!({ "action": "write", "content": "an earlier note" });
            let noted = answer_on(&handler, NOBODYS, facade_call("eidnara_note", earlier)).await;
            assert!(noted.contains("Saved session note"), "{noted}");
        }
        activate_module_authority(&store, "context", MEMORY_PROJECT, "/elsewhere", "notes");
        passes_settled(&handler).await;
        let under_the_root = || {
            let count = "SELECT count(*) FROM notes WHERE project_path = ?1";
            let rows =
                store.with_conn_for_test(|conn| conn.query_row(count, [root], |row| row.get(0)));
            let rows: i64 = rows.unwrap();
            rows
        };
        assert_eq!(under_the_root(), i64::from(is_left_under_the_root));
        let (pass, behind) = (her_first_pass(&handler), Arc::new(Mutex::new(None)));
        let (stored, saw) = (Arc::clone(&store), Arc::clone(&behind));
        let bindings = |store: &MemoryStore| {
            let tables = rows_of_each_table(store).into_iter();
            let bindings = tables.filter(|(name, _)| name == "authority_route_bindings");
            bindings.collect::<Vec<_>>()
        };
        let bound = bindings(&store);
        leave_at(&handler, AUTHORITY_LOOKED, move || {
            pass();
            *saw.lock().unwrap() = Some(rows_of_each_table(&stored));
        });
        let note = facade_call("eidnara_note", note_of_the_memory_project());
        let answer = answer_on(&handler, HIS, note).await;
        let behind = behind.lock().unwrap().take().expect("the hook ran");
        assert_eq!(store.first_marks(), 2);
        assert_eq!(bindings(&store), bound);
        assert_eq!(under_the_root(), 0);
        if is_left_under_the_root {
            assert!(answer.contains("Saved session note"), "{answer}");
        } else {
            assert_eq!(answer, ANOTHER_ROOTS_SESSION);
            assert!(rows_of_each_table(&store) == behind);
        }
    }
}

/// On a route with a transient tool `todo_state.set` stores nothing and answers `ok`. Behind her first pass it is refused
/// there as on each other route. The control: ahead of her pass it is answered `ok`. It rejects a compare behind that answer.
#[tokio::test(flavor = "current_thread")]
async fn a_todo_list_on_a_route_with_a_transient_tool_is_refused_too() {
    let (handler, store, _dir, root) = session_of_nobody().await;
    let mut his = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, "ses");
    his.principal = Some("bob".to_owned());
    his.config.transient_tools = transient_tests::listed(&["vault_read"]);
    handler.bind_route(test_route(20), his);
    let served = answer_on(&handler, 20, todo_of_ses()).await;
    assert!(served.contains("\"ok\":true"), "{served}");
    leave_at(&handler, BOUND, her_first_pass(&handler));
    let refused = answer_on(&handler, 20, todo_of_ses()).await;
    assert_eq!(refused, ANOTHER_ROOTS_SESSION);
    assert_eq!(store.first_marks(), 2, "the hook ran");
}

/// The routes of the project that finds the session `ses` made by another one, for `ses` and for `fork`. Neither names a
/// person.
const OTHER: u16 = 8;
const OTHERS_FORK: u16 = 21;

/// Two projects under one store: the root of the one that makes sessions there, and the routes of the other. `ses` has no row
/// yet.
fn two_projects_of_one_id() -> (Arc<Handler>, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir, made) = handler_with_store(producer, default_test_config());
    let other = dir.path().join("other-project");
    std::fs::create_dir_all(&other).unwrap();
    bind_ses(&handler, OTHER, &other);
    let fork = binding_with_harness(other.to_str().unwrap(), OPENCODE_HARNESS, "fork");
    handler.bind_route(test_route(OTHERS_FORK), fork);
    (Arc::new(handler), store, dir, made)
}

/// A `todo_state.set` of a route at `root` that names nobody makes the row of `session`, by the store's own call.
fn first_row(store: &MemoryStore, session: &str, root: &Path) {
    first_row_by(store, session, root, None);
}

fn first_row_by(store: &MemoryStore, session: &str, root: &Path, person: Option<&str>) {
    let root = canonical_root(root);
    let route = memory_store::RouteLineage {
        asked: None,
        bound: &root,
        root: root.to_str().unwrap(),
        person,
    };
    let list = r#"[{"content":"a","status":"in_progress","priority":"high"}]"#;
    let set = store.set_todo_state_by_route(session, list, "m1", "hash", Some(route));
    set.unwrap();
}

fn row_of_another_session(store: &MemoryStore, root: &Path, at: usize) {
    first_row(store, &format!("another-{at}"), root);
}

/// The question of the other project's call finds no session, and behind it a call of the first project makes the
/// session's row. The act is refused, and each row stands as that call left it: for the status and `todo_state.set`
/// with the first project's root in the process as well, as behind that project's next question, and for the rest in
/// the store alone. Where the project's root stands without the session's stored state, the first question refuses the act
/// already. The control: where the row is of another session, the act is served.
/// It rejects the build ahead of #2528, which serves the first project's state and writes onto its row, a count that
/// moves with a pass or with a person's mark alone, a compare for a route alone that names a person, one that a proof
/// on any root settles, and a refusal wherever the count has moved. The delete was refused ahead of #2528 as well, by
/// its look under the capture gate.
#[tokio::test(flavor = "current_thread")]
async fn an_act_is_refused_where_another_projects_first_row_stands_behind_its_question() {
    for (step, act) in [
        (BOUND, status_with_segments()),
        (FACADE_ASKED, search_by_words()),
        (BOUND, todo_of_ses()),
        (FACADE_ASKED, facade_call("eidnara_note", note_write())),
        (ASKED, delete_ses()),
    ] {
        for (made, is_kept) in [("ses", false), ("ses", true), ("another", false)] {
            let (handler, store, _dir, root) = two_projects_of_one_id();
            if is_kept {
                first_row(&store, made, &root);
                let lost = "DELETE FROM cache_state WHERE session_id = 'ses'";
                store.execute_tag_sql_for_test(lost).unwrap();
            }
            let behind = Arc::new(Mutex::new(None));
            let (looked, stored) = (Arc::clone(&handler), Arc::clone(&store));
            let (saw, at) = (Arc::clone(&behind), root.clone());
            leave_at(&handler, step, move || {
                first_row(&stored, made, &at);
                if step == BOUND {
                    let mut held = looked.transform_session_roots.lock().unwrap();
                    held.insert(made.to_owned(), [canonical_root(&at)].into());
                }
                *saw.lock().unwrap() = Some(held(&looked, &stored));
            });
            let answer = answer_on(&handler, OTHER, act.clone()).await;
            if is_kept {
                assert_eq!(answer, ANOTHER_ROOTS_SESSION, "{act}");
                assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[]));
                continue;
            }
            let behind = behind.lock().unwrap().take().expect("the hook ran");
            if made == "another" {
                let is_served =
                    answer.contains("\"ok\":true") || answer.contains("\"isError\":false");
                assert!(is_served, "{act}: {answer}");
                continue;
            }
            assert_eq!(answer, ANOTHER_ROOTS_SESSION, "{act}");
            assert!(held(&handler, &store) == behind, "{act}");
            assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[]));
        }
    }
}

/// A descent's prior conversation is made by another project's first pass, with a history segment, between the descent's
/// question and its copy: a prior that had no row, and one that this process held proven for the descent's own project
/// until its delete there. Nothing of it is copied, and the pass is refused by the question that it asks again. It is so
/// too where the first row of another session overtakes the first copy and the prior is made behind the question that
/// follows, ahead of the second copy. It rejects a copy that carries the count for a person's route alone, one that
/// carries none where the prior was proven at the question, and a count that is read behind the questions of a retry.
#[tokio::test(flavor = "current_thread")]
async fn a_descent_copies_nothing_of_a_conversation_whose_row_another_project_made() {
    const MAKING: u16 = 7;
    for (is_own_at_the_question, behind_a_retry) in [(false, false), (true, false), (false, true)] {
        let case = format!("own: {is_own_at_the_question}, behind a retry: {behind_a_retry}");
        let (handler, store, _dir, root) = two_projects_of_one_id();
        bind_ses(&handler, MAKING, &root);
        if is_own_at_the_question {
            accepted_pass(&handler, OTHER, stored_window()).await;
        }
        let (beside, stored) = (Arc::clone(&handler), Arc::clone(&store));
        let behind = Arc::new(Mutex::new(None));
        let saw = Arc::clone(&behind);
        let made = move || {
            let made = std::thread::spawn(move || {
                let runtime = a_runtime();
                if is_own_at_the_question {
                    let deleted = runtime.block_on(answer_on(&beside, OTHER, delete_ses()));
                    assert!(deleted.contains("\"ok\":true"), "{deleted}");
                    beside.unbind_route(test_route(OTHER));
                }
                runtime.block_on(accepted_pass(&beside, MAKING, stored_window()))
            });
            assert_eq!(made.join().unwrap()["committed"], json!(true));
            let segments = [stored_comp(1, 1, 2, "m2", "the first segment")];
            stored.append_history_segments("ses", &segments).unwrap();
            *saw.lock().unwrap() = Some(rows_of_each_table(&stored));
        };
        if behind_a_retry {
            let core = Arc::clone(&handler.core);
            let (overtaken, at) = (Arc::clone(&store), root.clone());
            leave_at(&handler, AHEAD_OF_THE_COPY, move || {
                row_of_another_session(&overtaken, &at, 0);
                leave_at(&core, ASKED, made);
            });
        } else {
            leave_at(&handler, AHEAD_OF_THE_COPY, made);
        }
        let answer = answer_on(&handler, OTHERS_FORK, descent_from_ses()).await;
        assert_eq!(answer, ANOTHER_ROOTS_SESSION, "{case}");
        passes_settled(&handler).await;
        let behind = behind.lock().unwrap().take().expect("the hook ran");
        assert!(rows_of_each_table(&store) == behind, "{case}");
        let (_, segments, roots) = rows_of(&store, "ses");
        assert_eq!((segments, roots), (1, root_values(&root, &[])));
    }
}

/// An accepted pass that commits nothing gives its root lineage in this process alone and moves no count. It is the first
/// pass of the id, on the first project's route, and stands behind the question of the other project's call: the call is
/// refused and makes no row. It rejects a compare by the count alone.
#[tokio::test(flavor = "current_thread")]
async fn an_act_is_refused_where_a_pass_that_commits_nothing_stands_behind_its_question() {
    const MAKING: u16 = 7;
    for (step, act) in [
        (BOUND, todo_of_ses()),
        (BOUND, status_with_segments()),
        (FACADE_ASKED, facade_call("eidnara_note", note_write())),
    ] {
        let (handler, store, _dir, root) = two_projects_of_one_id();
        bind_ses(&handler, MAKING, &root);
        let window = window_that_commits_nothing();
        let (beside, behind) = (Arc::clone(&handler), Arc::new(Mutex::new(None)));
        let (stored, saw) = (Arc::clone(&store), Arc::clone(&behind));
        leave_at(&handler, step, move || {
            let pass = std::thread::spawn(move || {
                a_runtime().block_on(accepted_pass(&beside, MAKING, window))
            });
            assert_eq!(pass.join().unwrap()["committed"], json!(false));
            *saw.lock().unwrap() = Some(rows_of_each_table(&stored));
        });
        let answer = answer_on(&handler, OTHER, act.clone()).await;
        let behind = behind.lock().unwrap().take().expect("the hook ran");
        assert_eq!(store.first_marks(), 0);
        assert_eq!(answer, ANOTHER_ROOTS_SESSION, "{act}");
        assert!(rows_of_each_table(&store) == behind, "{act}");
        assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()));
    }
}

/// The made-up words of alice's summary and of her note.
const HER_WORDS: &str = "nine lanterns beside the heron pond";

/// The table in which a `session.delete` leaves the mark that no message of the session is captured any more.
const DELETION_MARKS: &str = "memory_capture_jobs";

/// The `state_sync` that makes `ses` with one history segment of her words.
fn her_state_sync() -> Value {
    json!({
        "method": "state_sync",
        "session_id": "ses",
        "shadow_generation": 0,
        "expected_shadow_seq": 0,
        "acked_watermarks": {},
        "history_segments": [{
            "sequence": 1,
            "start_message": 1,
            "end_message": 2,
            "end_message_id": "m2",
            "title": "a summary",
            "content": HER_WORDS,
        }],
    })
}

fn her_request(handler: &Arc<Handler>, request: Value) {
    request_of(HERS, handler, request);
}

/// Sends a request on a person's route and is served.
fn request_of(channel: u16, handler: &Arc<Handler>, request: Value) {
    let answer = answer_apart(channel, handler, request);
    let served = ["\"ok\":true", "\"isError\":false", "\"status\":\"ok\""];
    assert!(served.iter().any(|word| answer.contains(word)), "{answer}");
}

/// The answer to a request on a thread and a runtime of its own, so that it can stand in a hook.
fn answer_apart(channel: u16, handler: &Arc<Handler>, request: Value) -> String {
    let handler = Arc::clone(handler);
    let answered = std::thread::spawn(move || {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap();
        runtime.block_on(answer_on(&handler, channel, request))
    });
    answered.join().unwrap()
}

/// Alice deletes the session and closes her route, so that neither the store nor the process knows lineage of it.
fn her_delete(handler: &Arc<Handler>) {
    her_request(handler, delete_ses());
    handler.unbind_route(test_route(HERS));
}

/// The routes of the persons over a store that holds nothing of `ses`. Alice's configuration leaves the folding of her
/// session to the harness, and bob's leaves it to the daemon.
fn persons_over_an_empty_store() -> (Arc<Handler>, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    let config = default_test_config();
    let producer = Arc::new(ProducerState::default());
    let (handler, store, dir, root) = handler_with_store(producer, config.clone());
    bind_persons(&handler, &root, &config);
    let mut hers = handler.facade_binding(test_route(HERS)).unwrap();
    hers.config.compaction_enabled = false;
    handler.bind_route(test_route(HERS), hers);
    (Arc::new(handler), store, dir, root)
}

/// Alice's `state_sync` makes the session behind bob's first question, and her `session.delete` takes it behind his read:
/// nothing refuses him by then, and he is given none of her words. It rejects a status that asks again and answers what it
/// had read ahead of that.
#[tokio::test(flavor = "current_thread")]
async fn a_status_gives_nothing_of_a_session_made_and_deleted_behind_its_question() {
    let (handler, store, _dir, root) = persons_over_an_empty_store();
    let (hers, stored) = (Arc::clone(&handler), Arc::clone(&store));
    leave_at(&handler, ASKED, move || {
        her_request(&hers, her_state_sync());
        let (version, segments, roots) = rows_of(&stored, "ses");
        assert!(version.is_some());
        assert_eq!(
            (segments, roots),
            (1, root_values(&root, &[ALICES_TERM])),
            "her call made the session"
        );
    });
    let hers = Arc::clone(&handler);
    *handler.status_snapshot_hook.lock().unwrap() = Some(Box::new(move || her_delete(&hers)));
    let answer = answer_on(&handler, HIS, status_with_segments()).await;
    assert!(!answer.contains(HER_WORDS), "{answer}");
    let (empty, _, _empty_dir, _) = persons_over_an_empty_store();
    assert_eq!(answer, answer_on(&empty, HIS, status_with_segments()).await);
    assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()));
    assert_eq!(store.first_marks(), 2, "the hook ran");
}

/// The same order on a session that nobody's route made, which her first accepted pass makes hers.
#[tokio::test(flavor = "current_thread")]
async fn a_status_gives_nothing_of_a_session_marked_and_deleted_behind_its_question() {
    let (handler, store, _dir, _root) = session_of_nobody().await;
    passes_settled(&handler).await;
    leave_at(&handler, ASKED, her_first_pass(&handler));
    let hers = Arc::clone(&handler);
    *handler.status_snapshot_hook.lock().unwrap() = Some(Box::new(move || her_delete(&hers)));
    let answer = answer_on(&handler, HIS, status_with_segments()).await;
    let (empty, _, _empty_dir, _) = persons_over_an_empty_store();
    assert_eq!(answer, answer_on(&empty, HIS, status_with_segments()).await);
    assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()));
    assert_eq!(store.first_marks(), 2, "the hook ran");
}

/// The same order between two projects whose routes name nobody: the one makes the session's first row and deletes it. It
/// rejects a compare for a route alone that names a person.
#[tokio::test(flavor = "current_thread")]
async fn a_status_gives_nothing_of_another_projects_session_deleted_behind_its_question() {
    let (handler, store, _dir, root) = two_projects_of_one_id();
    bind_ses(&handler, HERS, &root);
    let hers = Arc::clone(&handler);
    leave_at(&handler, ASKED, move || {
        her_request(&hers, her_state_sync())
    });
    let hers = Arc::clone(&handler);
    *handler.status_snapshot_hook.lock().unwrap() = Some(Box::new(move || her_delete(&hers)));
    let answer = answer_on(&handler, OTHER, status_with_segments()).await;
    let (empty, _, _empty_dir, _) = two_projects_of_one_id();
    assert_eq!(
        answer,
        answer_on(&empty, OTHER, status_with_segments()).await
    );
    assert_eq!(store.first_marks(), 1, "the hook ran");
}

/// Alice makes the session `ses` at the step `made_at` of bob's request, with a summary, an accepted pass, a note and a
/// tag, and deletes it at the later step `deleted_at`, which stands between what the method reads and what it answers or
/// writes by it. Bob is answered as by a daemon whose store never held the session, and no table names the session that
/// does not name it there, but for the mark of her delete. It rejects a method that asks again and goes on with what it had
/// read ahead of that.
async fn assert_answered_as_for_no_session(act: Value, made_at: &str, deleted_at: &'static str) {
    let named_in = |store: &MemoryStore| {
        let tables = rows_of_each_table(store).into_iter();
        let of_ses = |row: &&String| row.contains("\"ses\"");
        let named = tables.map(|(name, rows)| (name, rows.iter().filter(of_ses).count()));
        named
            .filter(|(name, rows)| name != DELETION_MARKS && *rows > 0)
            .collect::<Vec<_>>()
    };
    let (empty, held_nothing, _empty_dir, _) = persons_over_an_empty_store();
    let (handler, store, _dir, _root) = persons_over_an_empty_store();
    if deleted_at == TRANSIENT_LOOKED {
        list_a_tool_for_him(&empty);
        list_a_tool_for_him(&handler);
    }
    let absent = answer_on(&empty, HIS, act.clone()).await;
    let pass = her_first_pass_behind(&handler, Some((HERS, her_state_sync())));
    let (hers, stored) = (Arc::clone(&handler), Arc::clone(&store));
    leave_at(&handler, made_at, move || {
        pass();
        let note = json!({ "action": "write", "content": HER_WORDS });
        her_request(&hers, facade_call("eidnara_note", note));
        mint_drop_tag(&stored, "m1#0");
        if deleted_at == TRANSIENT_LOOKED {
            stored.execute_tag_sql_for_test(HER_STEP_WAITS).unwrap();
        }
        let at = Arc::clone(&hers);
        leave_at(&at, deleted_at, move || her_delete(&hers));
    });
    let answer = answer_on(&handler, HIS, act.clone()).await;
    assert_eq!(store.first_marks(), 2, "{act}: she made the session");
    let waits = handler.step_hooks.lock().unwrap().contains_key(deleted_at);
    assert!(!waits, "{act}: she deleted it");
    assert_eq!(answer, absent, "{act}");
    assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()), "{act}");
    assert_eq!(named_in(&store), named_in(&held_nothing), "{act}");
}

#[tokio::test(flavor = "current_thread")]
async fn each_status_name_answers_as_for_no_session_behind_her_delete() {
    for name in STATUS_NAMES {
        let act = status_of(name, json!("ses"));
        assert_answered_as_for_no_session(act, BOUND, STATUS_ANSWERED).await;
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_search_answers_as_for_no_session_behind_her_delete() {
    for arguments in [
        json!({ "query": "lanterns" }),
        json!({ "query": "lanterns", "match": "words" }),
    ] {
        let act = facade_call("eidnara_search", arguments);
        assert_answered_as_for_no_session(act, FACADE_ASKED, SEARCHED).await;
    }
}

#[tokio::test(flavor = "current_thread")]
async fn a_reduce_answers_as_for_no_session_behind_her_delete() {
    assert_answered_as_for_no_session(reduce("1"), FACADE_ASKED, TAGS_READ).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_read_of_the_notes_answers_as_for_no_session_behind_her_delete() {
    assert_answered_as_for_no_session(read_of_the_notes(), FACADE_ASKED, NOTES_READ).await;
}

#[tokio::test(flavor = "current_thread")]
async fn an_agents_drop_answers_as_for_no_session_behind_her_delete() {
    assert_answered_as_for_no_session(drop_of_ses(), ASKED, TAGS_READ).await;
}

#[tokio::test(flavor = "current_thread")]
async fn an_update_of_a_note_answers_as_for_no_session_behind_her_delete() {
    assert_answered_as_for_no_session(update_of_note(1), FACADE_ASKED, NOTES_READ).await;
}

#[tokio::test(flavor = "current_thread")]
async fn a_recomp_answers_as_for_no_session_behind_her_delete() {
    assert_answered_as_for_no_session(recomp_ses(), BOUND, RECOMP_READ).await;
}

/// What the wrap-up reads of hers is that her harness folds the session.
#[tokio::test(flavor = "current_thread")]
async fn a_wrapup_answers_as_for_no_session_behind_her_delete() {
    assert_answered_as_for_no_session(wrapup_ses(), BOUND, WRAPUP_READ).await;
}

/// Bob's note is anchored at the newest message of the session as it stands. Alice's first pass stands behind his question,
/// and her delete behind the turn that read that message, where his request has yet to ask anew. It rejects a write that
/// stores the anchor which it had read ahead of its last question: a build that asks once more waits for the held pool
/// there, and her delete comes ahead of its answer too.
#[test]
fn a_note_keeps_no_anchor_of_a_session_deleted_behind_its_read() {
    runtime_with_a_small_pool().block_on(async {
        let (handler, store, _dir, _root) = persons_over_an_empty_store();
        leave_at(&handler, FACADE_ASKED, her_first_pass(&handler));
        let act = facade_call("eidnara_note", note_write());
        let mut call = Box::pin(answer_on(&handler, HIS, act));
        let release = hold_the_pool();
        let mut idle = std::task::Context::from_waker(std::task::Waker::noop());
        let polled = call.as_mut().poll(&mut idle);
        assert!(polled.is_pending(), "{polled:?}");
        assert!(
            store
                .load("ses")
                .unwrap()
                .meta
                .newest_live_block_id
                .is_some()
        );
        her_delete(&handler);
        drop(release);
        let answer = call.await;
        assert!(answer.contains("Saved session note"), "{answer}");
        assert_eq!(
            store.first_marks(),
            4,
            "the hook ran, and his note made the session his"
        );
        let anchor = "SELECT anchor_block_id FROM notes WHERE session_id = 'ses'";
        let anchor = store.with_conn_for_test(|conn| conn.query_row(anchor, [], |row| row.get(0)));
        let anchor: Option<String> = anchor.unwrap();
        assert_eq!(anchor, None);
    });
}

/// Her first pass leaves a window behind bob's look at the session's state, and his route lists a tool that hers does not,
/// so the wrap-up answers by that window ahead of its last compare. It rejects a wrap-up that compares there alone.
#[tokio::test(flavor = "current_thread")]
async fn a_wrapup_tells_nothing_of_the_window_that_her_pass_left_behind_its_look() {
    let (handler, store, _dir, _root) = session_of_nobody().await;
    list_a_tool_for_him(&handler);
    leave_at(&handler, WRAPUP_ADMITTED, her_first_pass(&handler));
    let refused = answer_on(&handler, HIS, wrapup_ses()).await;
    assert_eq!(refused, ANOTHER_ROOTS_SESSION);
    assert_eq!(store.first_marks(), 2, "the hook ran");
}

/// The time that a wrap-up may take is over at its entry, and a longer one is set behind its question. First marks have it run
/// anew, behind its claim or, as often as the daemon has leases, behind the lease on its window. It rejects a turn that
/// takes a deadline of its own, and one that keeps the claim or the lease of the turn ahead of it.
#[tokio::test(flavor = "current_thread")]
async fn a_wrapup_that_runs_anew_keeps_its_deadline_and_no_claim_or_lease() {
    let leases = MAX_ACTIVE_SNAPSHOT_LEASES;
    for (step, marked) in [(BOUND, 0), (BOUND, 1), (WRAPUP_ADMITTED, leases)] {
        let (handler, store, _dir, root) = session_of_nobody().await;
        cache_wrapup_messages(&handler, wrapup_messages(80, 800));
        *handler.wrapup_operation_budget.lock().unwrap() = Some(Duration::ZERO);
        let core = Arc::clone(&handler.core);
        leave_at(&handler, ASKED, move || {
            *core.wrapup_operation_budget.lock().unwrap() = None;
        });
        let (core, turns) = (Arc::clone(&handler.core), Arc::new(AtomicUsize::new(0)));
        count_and_mark(core, step, &store, &root, &turns, marked);
        let answer = answer_on(&handler, HIS, wrapup_ses()).await;
        assert!(answer.contains("budget_exhausted"), "{step}: {answer}");
        assert_eq!(turns.load(Ordering::SeqCst), marked + 1, "{step}");
        let budget = *handler.wrapup_operation_budget.lock().unwrap();
        assert_eq!(budget, None, "the hook ran");
    }
}

/// A first mark of another session has the recomp run anew behind its claim. It rejects one that answers by its own claim
/// that it is under way.
#[tokio::test(flavor = "current_thread")]
async fn a_recomp_that_runs_anew_meets_no_claim_of_its_own() {
    let (handler, store, _dir, root) = session_of_nobody().await;
    let (core, turns) = (Arc::clone(&handler.core), Arc::new(AtomicUsize::new(0)));
    count_and_mark(core, RECOMP_READ, &store, &root, &turns, 1);
    let answer = answer_on(&handler, HIS, recomp_ses()).await;
    assert_eq!(answer, r#"{"disposition":"started","ok":true}"#);
    assert_eq!(turns.load(Ordering::SeqCst), 2);
}

/// Behind bob's read of her session she deletes it and his own pass makes it anew, so this process holds it proven for him, and
/// his mark where he is named, when the status compares. In the last case both stand in the compare itself, where it asks for
/// the proof. It rejects a compare that leaves out a route whose session stands proven by then, as the second question does,
/// and one that looks at the deletes ahead of the proof.
#[tokio::test(flavor = "current_thread")]
async fn a_status_runs_anew_also_where_his_own_session_stands_by_then() {
    for (is_of_persons, is_in_the_compare) in [(true, false), (false, false), (false, true)] {
        let (handler, store, _dir, _root) = if is_of_persons {
            persons_over_an_empty_store()
        } else {
            let made = two_projects_of_one_id();
            bind_ses(&made.0, HERS, &made.3);
            made
        };
        let hers = Arc::clone(&handler);
        leave_at(&handler, ASKED, move || {
            her_request(&hers, her_state_sync())
        });
        let (both, arms) = (Arc::clone(&handler), Arc::clone(&handler));
        let delete_and_pass = move || {
            her_delete(&both);
            request_of(HIS, &both, stored_window());
            let his = both.facade_binding(test_route(HIS)).unwrap();
            assert!(both.process_serves("ses", &his.reader(), true));
        };
        *handler.status_snapshot_hook.lock().unwrap() = Some(Box::new(move || {
            if is_in_the_compare {
                leave_at(&arms, "proof_asked", delete_and_pass);
            } else {
                delete_and_pass();
            }
        }));
        let answer = answer_on(&handler, HIS, status_with_segments()).await;
        assert!(answer.contains("\"ok\":true"), "{answer}");
        assert!(!answer.contains(HER_WORDS), "{answer}");
        let moves = if is_of_persons { 4 } else { 2 };
        assert_eq!(store.first_marks(), moves, "both made it");
    }
}

/// Her first pass stands behind bob's question, and what it wrote cannot be read, or is of another window than the cached
/// one. He is refused and told no error. The control: nobody's route is told it, for a row her words in it. It rejects an
/// error that is answered ahead of the compare, also behind the wrap-up's settled look for its window and behind the rows
/// that it reads by it, where the compare of each such step is the first one behind her pass.
#[tokio::test(flavor = "current_thread")]
async fn an_error_of_a_read_behind_her_first_pass_is_not_told() {
    let stored = |epoch: &str| {
        let set = format!("json_set(meta, '$.revert_epoch', {epoch})");
        format!("UPDATE cache_state SET meta = {set} WHERE session_id = 'ses'")
    };
    let unreadable = stored(&format!("'{HER_WORDS}'"));
    let gone = |table: &str| format!("ALTER TABLE {table} RENAME TO moved_away");
    let (folds, mut told_him) = ("history_summarizer_pending_publications", Vec::new());
    for (act, step, fault) in [
        (status_with_segments(), BOUND, unreadable.clone()),
        (recomp_ses(), BOUND, unreadable.clone()),
        (wrapup_ses(), BOUND, unreadable.clone()),
        (wrapup_ses(), WRAPUP_ADMITTED, unreadable.clone()),
        (wrapup_ses(), WRAPUP_ADMITTED, stored("7")),
        (wrapup_ses(), WRAPUP_WINDOW, unreadable),
        (wrapup_ses(), WRAPUP_WINDOW, stored("7")),
        (wrapup_ses(), WRAPUP_ASSEMBLED, gone("history_segments")),
        (wrapup_ses(), BOUND, gone(folds)),
        (wrapup_ses(), BOUND, gone("wrapup_commands")),
        (status_with_segments(), BOUND, gone("history_segments")),
        (status_with_segments(), BOUND, gone("notes")),
        (recomp_ses(), BOUND, gone("recomp_commands")),
        (recomp_ses(), BOUND, gone("history_segments")),
        (drop_of_ses(), ASKED, gone("tags")),
        (reduce("1"), FACADE_ASKED, gone("tags")),
        (reduce("1"), FACADE_ASKED, gone("pending_agent_drops")),
        (read_of_the_notes(), FACADE_ASKED, gone("notes")),
        (update_of_note(1), FACADE_ASKED, gone("notes")),
    ] {
        let (handler, store, _dir, _root) = session_of_nobody().await;
        passes_settled(&handler).await;
        let (pass, broken) = (her_first_pass(&handler), Arc::clone(&store));
        let broken_by = fault.clone();
        leave_at(&handler, step, move || {
            pass();
            broken.execute_tag_sql_for_test(&broken_by).unwrap();
        });
        let refused = answer_on(&handler, HIS, act.clone()).await;
        if refused != ANOTHER_ROOTS_SESSION {
            told_him.push(format!("{act} {fault}: {refused}"));
        }
        assert_eq!(store.first_marks(), 2, "{act}: the hook ran");
        let told = answer_on(&handler, NOBODYS, act.clone()).await;
        let is_told =
            ["no such table", HER_WORDS, "snapshot_stale"].map(|word| told.contains(word));
        assert!(is_told.contains(&true), "{act} {fault}: {told}");
    }
    assert!(told_him.is_empty(), "{told_him:#?}");
}

/// A run begins behind the status's first read, so it reads once more, and the row cannot be read by then. Behind her first
/// pass bob is refused and told no error. The control: with no pass, nobody's route is told the error of that second read. It
/// rejects a second read whose error is answered ahead of the compare.
#[tokio::test(flavor = "current_thread")]
async fn an_error_of_a_statuss_second_read_behind_her_first_pass_is_not_told() {
    let unreadable = format!(
        "UPDATE cache_state SET meta = json_set(meta, '$.revert_epoch', '{HER_WORDS}')
         WHERE session_id = 'ses'"
    );
    for (is_hers, channel) in [(true, HIS), (false, NOBODYS)] {
        let (handler, store, _dir, _root) = session_of_nobody().await;
        passes_settled(&handler).await;
        let marks = store.first_marks();
        let (pass, runs) = (her_first_pass(&handler), Arc::clone(&handler));
        let (broken, fault) = (Arc::clone(&store), unreadable.clone());
        *handler.status_snapshot_hook.lock().unwrap() = Some(Box::new(move || {
            if is_hers {
                pass();
            }
            begin_both_runs(&runs);
            broken.execute_tag_sql_for_test(&fault).unwrap();
        }));
        let answer = answer_on(&handler, channel, status_with_segments()).await;
        if is_hers {
            assert_eq!(answer, ANOTHER_ROOTS_SESSION);
        } else {
            assert!(answer.contains("store_load_failed"), "{answer}");
            assert!(answer.contains(HER_WORDS), "{answer}");
        }
        assert_eq!(
            store.first_marks(),
            marks + u64::from(is_hers),
            "the hook ran"
        );
    }
}

/// Alice leaves the stored outcome of a command, a run under way or a window behind bob's question, and holds the pool, so
/// that the next question of his request waits. Her delete takes the session meanwhile. He is answered as by a daemon that
/// never held it. It rejects an early answer that is settled by a second question alone.
#[test]
fn what_a_run_and_a_command_of_hers_left_is_not_told_behind_her_delete() {
    let mut told_him = Vec::new();
    for (act, step, is_under_way) in [
        (recomp_ses(), BOUND, false),
        (recomp_ses(), BOUND, true),
        (wrapup_ses(), BOUND, false),
        (wrapup_ses(), BOUND, true),
        (wrapup_ses(), WRAPUP_ADMITTED, false),
    ] {
        let case = format!("{act} at {step}, under way: {is_under_way}");
        runtime_with_a_small_pool().block_on(async {
            let (empty, _, _empty_dir, _) = persons_over_an_empty_store();
            let (handler, store, _dir, _root) = persons_over_an_empty_store();
            list_a_tool_for_him(&empty);
            list_a_tool_for_him(&handler);
            let absent = answer_on(&empty, HIS, act.clone()).await;
            let pass = her_first_pass_behind(&handler, Some((HERS, her_state_sync())));
            let (hers, stored) = (Arc::clone(&handler), Arc::clone(&store));
            let (held, recomps) = (Arc::new(Mutex::new(None)), act == recomp_ses());
            let holds = Arc::clone(&held);
            leave_at(&handler, step, move || {
                pass();
                if is_under_way {
                    begin_both_runs(&hers);
                } else if recomps {
                    her_request(&hers, recomp_ses());
                } else if step == BOUND {
                    let row =
                        stored.record_wrapup_command("ses", "wrapup", "completed", 3, HER_WORDS, 1);
                    row.unwrap();
                }
                *holds.lock().unwrap() = Some(hold_the_pool());
            });
            let mut call = Box::pin(answer_on(&handler, HIS, act.clone()));
            while held.lock().unwrap().is_none() {
                tokio::select! {
                    biased;
                    answer = &mut call => panic!("{case}: answered ahead of her delete: {answer}"),
                    () = tokio::task::yield_now() => {}
                }
            }
            her_delete(&handler);
            drop(held.lock().unwrap().take());
            let answer = call.await;
            if answer != absent {
                told_him.push(format!("{case}: {answer}"));
            }
            assert_eq!(store.first_marks(), 2, "{case}: the hook ran");
        });
    }
    assert!(told_him.is_empty(), "{told_him:#?}");
}

/// A note tool's read of a session that this process proves for bob waits for nothing, so behind a turn that is overtaken the
/// request gives the runtime its time. It rejects a loop that holds its thread for as long as first marks overtake it.
#[tokio::test(flavor = "current_thread")]
async fn the_runtime_has_its_time_between_two_turns() {
    let (handler, store, _dir, root) = session_of_nobody().await;
    accepted_pass(&handler, HIS, stored_window()).await;
    let marks = store.first_marks();
    let marked = Arc::clone(&store);
    leave_at(&handler, FACADE_ASKED, move || {
        mark_another_session(&marked, &root, 0)
    });
    let mut call = Box::pin(answer_on(&handler, HIS, read_of_the_notes()));
    let mut idle = std::task::Context::from_waker(std::task::Waker::noop());
    assert!(call.as_mut().poll(&mut idle).is_pending());
    assert_eq!(store.first_marks(), marks + 2, "the hook ran");
    let answer = call.await;
    assert!(answer.contains("\"isError\":false"), "{answer}");
}

/// Has the newest window of `ses` say that its step answers a listed tool, as a pass of such a window leaves it.
const HER_STEP_WAITS: &str = "UPDATE cache_state
     SET meta = json_set(meta, '$.transient_behind', 'm5') WHERE session_id = 'ses'";

fn list_a_tool_for_him(handler: &Handler) {
    let mut his = handler.facade_binding(test_route(HIS)).unwrap();
    his.config.transient_tools = transient_tests::listed(&["vault_read"]);
    handler.bind_route(test_route(HIS), his);
}

/// The step of her session answers a listed tool, and bob's route lists one: his update is not refused for her step.
#[tokio::test(flavor = "current_thread")]
async fn a_note_beside_her_waiting_step_answers_as_for_no_session_behind_her_delete() {
    assert_answered_as_for_no_session(update_of_note(1), ASKED, TRANSIENT_LOOKED).await;
}

/// Her session stands ahead of bob's request, with such a step, and her delete takes it behind the first thing that his
/// request asks the store. It rejects a note tool that looks for the step ahead of its question, which then refuses nothing.
#[test]
fn a_note_is_refused_for_no_step_of_a_session_that_is_gone() {
    runtime_with_a_small_pool().block_on(async {
        let (handler, store, _dir, _root) = persons_over_an_empty_store();
        list_a_tool_for_him(&handler);
        her_first_pass(&handler)();
        store.execute_tag_sql_for_test(HER_STEP_WAITS).unwrap();
        let act = facade_call("eidnara_note", note_write());
        let mut call = Box::pin(answer_on(&handler, HIS, act));
        let wakes = Arc::new(Wakes(Default::default()));
        let polled = poll_behind_a_held_pool(&mut call, &wakes);
        assert!(polled.is_pending(), "{polled:?}");
        her_delete(&handler);
        let answer = call.await;
        assert!(answer.contains("Saved session note #1."), "{answer}");
    });
}

/// Bob asks where her delete has let go of its gate, with its purge ahead of it: her marks are gone, so nothing refuses him.
/// He is told no count of her window's messages, no run of hers and nothing of her last one, and no end of a round that he
/// began over them. The purge leaves the claims of the runs that he begins then. It rejects a delete that leaves one of these
/// to its purge, and a purge that takes the claims as well.
#[tokio::test(flavor = "current_thread")]
async fn a_delete_takes_her_window_and_her_runs_ahead_of_its_purge() {
    let mut wrapup = wrapup_ses();
    wrapup.as_object_mut().unwrap().remove("command_id");
    for (act, window, is_under_way) in [
        (wrapup.clone(), 5, false),
        (wrapup.clone(), 80, false),
        (wrapup, 0, true),
        (recomp_ses(), 0, true),
        (status_with_segments(), 0, true),
    ] {
        let case = format!("{act}, window: {window}, under way: {is_under_way}");
        let (empty, _, _empty_dir, _) = persons_over_an_empty_store();
        let absent = answer_on(&empty, HIS, act.clone()).await;
        let (handler, _store, _dir, _root) = persons_over_an_empty_store();
        her_first_pass(&handler)();
        if is_under_way {
            begin_both_runs(&handler);
            (handler.summarizer_failures.admit("pi", "ses")).gave_way(false);
            let mut followed = handler.reattaching_sessions.lock().unwrap();
            followed.insert("ses".to_owned(), CancellationToken::new());
        } else {
            cache_wrapup_messages(&handler, wrapup_messages(window, 800));
        }
        let (asked, told) = (Arc::clone(&handler), Arc::new(Mutex::new(None)));
        let saw = Arc::clone(&told);
        leave_at(&handler, MARKS_DELETED, move || {
            *saw.lock().unwrap() = Some(answer_apart(HIS, &asked, act));
            begin_both_runs(&asked);
        });
        her_delete(&handler);
        assert_eq!(*told.lock().unwrap(), Some(absent), "{case}");
        let wrapups = handler.wrapup_sessions.lock().unwrap();
        let recomps = handler.recomp_sessions.lock().unwrap();
        let stand = wrapups.contains_key("ses") && recomps.contains("ses");
        assert!(stand, "{case}: his own runs");
    }
}

fn begin_both_runs(handler: &HandlerCore) {
    let (token, ses) = (Arc::new(()), "ses".to_owned());
    handler.recomp_sessions.lock().unwrap().insert(ses.clone());
    let run = LiveWrapupSession { token, rounds: 3 };
    handler.wrapup_sessions.lock().unwrap().insert(ses, run);
}

/// Her delete waits for the recomp claim that the test holds, behind what it took ahead of it. It rejects a delete that takes
/// her marks first, in the same hold of the gate, and one that counts itself done ahead of the wait.
#[tokio::test(flavor = "current_thread")]
async fn her_marks_stand_until_her_window_and_her_wrapup_are_gone() {
    let (handler, _store, _dir, _root) = persons_over_an_empty_store();
    her_first_pass(&handler)();
    cache_wrapup_messages(&handler, wrapup_messages(5, 1));
    begin_both_runs(&handler);
    let held = handler.recomp_sessions.lock().unwrap();
    let hers = Arc::clone(&handler);
    let deletes = std::thread::spawn(move || her_delete(&hers));
    let deadline = Instant::now() + Duration::from_secs(120);
    while handler.wrapup_sessions.lock().unwrap().contains_key("ses") {
        assert!(Instant::now() < deadline, "the delete takes the wrap-up");
        std::thread::yield_now();
    }
    let windows = handler.transform_snapshots.lock().unwrap();
    assert!(!windows.entries.contains_key("ses"));
    assert!(!handler.process_marks("ses").is_empty());
    let begun_here = handler.named_files.deletes();
    drop((windows, held));
    deletes.join().unwrap();
    assert!(handler.named_files.deletes() > begun_here);
}

/// Bob's own first pass leaves a window whose step answers a listed tool behind the look for one. It rejects a look that is
/// compared with nothing where it finds none.
#[tokio::test(flavor = "current_thread")]
async fn a_note_waits_for_the_answer_of_a_step_that_comes_behind_its_look() {
    let act = |action: &str| json!({ "action": action, "note_id": 1, "content": "another" });
    for action in ["write", "update", "dismiss"] {
        let (handler, store, _dir, _root) = persons_over_an_empty_store();
        list_a_tool_for_him(&handler);
        let (his, stored) = (Arc::clone(&handler), Arc::clone(&store));
        leave_at(&handler, "note_looked", move || {
            request_of(HIS, &his, stored_window());
            stored.execute_tag_sql_for_test(HER_STEP_WAITS).unwrap();
        });
        let answer = answer_on(&handler, HIS, facade_call("eidnara_note", act(action))).await;
        assert!(
            answer.contains("unsupported_retention"),
            "{action}: {answer}"
        );
    }
}

/// Her delete stands behind the read of her note, where a question refuses nobody, so the update reads again and finds none.
/// It rejects an update that asks behind such a bind and goes on with the note of its first read.
#[tokio::test(flavor = "current_thread")]
async fn an_update_that_bound_its_routes_authority_reads_again_behind_her_delete() {
    let (handler, store, _dir, _root) = persons_over_an_empty_store();
    raise_a_project_of_no_root(&store);
    let (hers, pass) = (Arc::clone(&handler), her_first_pass(&handler));
    leave_at(&handler, AUTHORITY_LOOKED, move || {
        pass();
        her_request(&hers, note_act("write", 1, HER_WORDS, "c1"));
        let deletes = Arc::clone(&hers);
        leave_at(&hers, NOTES_READ, move || her_delete(&deletes));
    });
    let mut act = update_of_note(1);
    act["arguments"]["memory_project"] = json!(MEMORY_PROJECT);
    let answer = answer_on(&handler, HIS, act).await;
    assert!(answer.contains("Note #1 not found"), "{answer}");
    assert!(handler.step_hooks.lock().unwrap().is_empty(), "she deleted");
}

/// Another session's first mark stands behind the bind, so the update asks anew, and her first pass and her note stand
/// behind the answer of that question: its next read finds her note. It rejects a read that is compared with the count as it
/// stood behind the new question, and not ahead of it.
#[tokio::test(flavor = "current_thread")]
async fn an_update_that_bound_its_routes_authority_counts_from_ahead_of_its_new_question() {
    let (handler, store, _dir, root) = persons_over_an_empty_store();
    raise_a_project_of_no_root(&store);
    let (hers, pass) = (Arc::clone(&handler), her_first_pass(&handler));
    let marked = Arc::clone(&store);
    leave_at(&handler, AUTHORITY_LOOKED, move || {
        mark_another_session(&marked, &root, 0);
        let asks = Arc::clone(&hers);
        leave_at(&asks, ASKED, move || {
            pass();
            her_request(&hers, note_act("write", 1, HER_WORDS, "c1"));
        });
    });
    let mut act = update_of_note(1);
    act["arguments"]["memory_project"] = json!(MEMORY_PROJECT);
    let answer = answer_on(&handler, HIS, act).await;
    assert!(answer.contains("Note #1 not found"), "{answer}");
    assert_eq!(notes_of(&store), format!("{HER_WORDS} active m5#0"));
    assert!(handler.step_hooks.lock().unwrap().is_empty(), "she passed");
}

/// Her pass and her note stand behind a bind that changed a row, so bob's request is refused no more. It changes nothing of
/// her note, and answers by none of her receipts, her words or her anchor. The control: behind another session's mark his own
/// note is changed, and a new one has its anchor. It rejects a bind that settles what is read behind it, an answer that no
/// note stands wherever the count has moved, and an anchor that is dropped there.
#[tokio::test(flavor = "current_thread")]
async fn a_note_that_bound_its_routes_authority_uses_nothing_read_across_a_first_mark() {
    let hers_stands = format!("{HER_WORDS} active m5#0");
    let both_stand = format!("{hers_stands}, {HER_WORDS} active none");
    for (act, words, is_hers, told, notes) in [
        ("update", "b", true, "#1 not found", &*hers_stands),
        ("update", "b", false, "Updated note #1", "b active m5#0"),
        ("dismiss", "", true, "#1 not found", &*hers_stands),
        ("dismiss", "", false, "#1 dismissed", "a dismissed m5#0"),
        ("write", HER_WORDS, true, "note #2.", &*both_stand),
        ("write", "b", false, "#2.", "a active m5#0, b active m5#0"),
    ] {
        let (handler, store, _dir, root) = persons_over_an_empty_store();
        raise_a_project_of_no_root(&store);
        if !is_hers {
            request_of(HIS, &handler, stored_window());
            request_of(HIS, &handler, note_act("write", 1, "a", "c0"));
        }
        let (hers, marked) = (Arc::clone(&handler), Arc::clone(&store));
        let pass = her_first_pass(&handler);
        leave_at(&handler, AUTHORITY_LOOKED, move || {
            if is_hers {
                pass();
                her_request(&hers, note_act("write", 1, HER_WORDS, "c1"));
                answer_apart(HERS, &hers, note_act("dismiss", 99, "", "c1"));
            } else {
                mark_another_session(&marked, &root, 0);
            }
        });
        let mut his = note_act(act, 1, words, "c1");
        his["arguments"]["memory_project"] = json!(MEMORY_PROJECT);
        let answer = answer_on(&handler, HIS, his).await;
        assert!(answer.contains(told), "{act}: {answer}");
        assert_eq!(notes_of(&store), notes, "{act}");
        let receipts = "SELECT count(*) FROM facade_mutation_ledger";
        let receipts =
            store.with_conn_for_test(|conn| conn.query_row(receipts, [], |row| row.get(0)));
        let receipts: i64 = receipts.unwrap();
        assert_eq!(receipts, 2, "{act}: two of hers, or two of his");
    }
}

fn note_act(action: &str, id: i64, content: &str, command: &str) -> Value {
    let act = json!({ "action": action, "note_id": id, "content": content, "command_id": command });
    facade_call("eidnara_note", act)
}

/// Each note by its words, its state and its anchor.
fn notes_of(store: &MemoryStore) -> String {
    let notes = "SELECT group_concat(content || ' ' || status || ' ' || ifnull(anchor_block_id, 'none'), ', ')
                 FROM (SELECT * FROM notes ORDER BY id)";
    let notes = store.with_conn_for_test(|conn| conn.query_row(notes, [], |row| row.get(0)));
    notes.unwrap()
}

/// The store's rows of sessions cannot be read behind a bind that changed a row and another session's mark. It rejects an
/// update and a dismissal that take this for a session that is another's, and one that keeps a receipt of it.
#[tokio::test(flavor = "current_thread")]
async fn a_note_that_bound_its_routes_authority_tells_a_question_that_failed() {
    for (act, told) in [
        ("update", "Updated note #1"),
        ("dismiss", "Note #1 dismissed"),
    ] {
        let (handler, store, _dir, root) = persons_over_an_empty_store();
        raise_a_project_of_no_root(&store);
        request_of(HIS, &handler, note_act("write", 1, "his own", "c0"));
        let marked = Arc::clone(&store);
        leave_at(&handler, AUTHORITY_LOOKED, move || {
            mark_another_session(&marked, &root, 0);
            let away = "ALTER TABLE cache_state RENAME TO away";
            marked.execute_tag_sql_for_test(away).unwrap();
        });
        let mut his = note_act(act, 1, "another", "c1");
        his["arguments"]["memory_project"] = json!(MEMORY_PROJECT);
        let answer = answer_on(&handler, HIS, his.clone()).await;
        assert!(answer.contains("store_unavailable"), "{act}: {answer}");
        assert_eq!(notes_of(&store), "his own active none", "{act}");
        let back = "ALTER TABLE away RENAME TO cache_state";
        store.execute_tag_sql_for_test(back).unwrap();
        let answer = answer_on(&handler, HIS, his).await;
        assert!(answer.contains(told), "{act}: {answer}");
    }
}

/// The pass commits nothing, so it moves no count and leaves its root and its window in this process alone. In the second case
/// her delete takes both while the wrap-up asks. It rejects a wrap-up that answers by the window ahead of the question about
/// that root, and one that goes on with a window which a delete has taken.
#[tokio::test(flavor = "current_thread")]
async fn a_wrapup_tells_nothing_of_a_window_that_another_projects_pass_left_without_a_row() {
    let (empty, _, _empty_dir, _) = two_projects_of_one_id();
    let absent = answer_on(&empty, OTHER, wrapup_ses()).await;
    for (is_deleted, told) in [(false, ANOTHER_ROOTS_SESSION), (true, &absent)] {
        let (handler, store, _dir, root) = two_projects_of_one_id();
        bind_ses(&handler, HERS, &root);
        list_a_tool_for_him(&handler);
        let (hers, deletes) = (Arc::clone(&handler), Arc::clone(&handler));
        leave_at(&handler, WRAPUP_ADMITTED, move || {
            request_of(HERS, &hers, window_that_commits_nothing());
        });
        if is_deleted {
            leave_at(&handler, "wrapup_leased:ses", move || her_delete(&deletes));
        }
        let answer = answer_on(&handler, OTHER, wrapup_ses()).await;
        assert_eq!(answer, told);
        assert_eq!(store.first_marks(), 0);
    }
}

/// Her delete has taken the rows and waits for the recomp claim that the test holds, so the process still holds the proof and
/// the marks of the session that is gone. Alice makes the session anew there, and the second person, who had the first session
/// too, is given nothing of it, by a status and by a page of anchors. Of two projects her own call is refused there as well,
/// since the other's old root still stands, so that case makes no session anew: it shows that the other project's old proof
/// serves no status. It rejects a proof, and a mark of his own, that serve behind the rows they stood for.
#[tokio::test(flavor = "current_thread")]
async fn the_proof_of_a_session_serves_nobody_while_its_delete_waits() {
    for is_of_persons in [true, false] {
        let (handler, _store, _dir, _root) = if is_of_persons {
            persons_over_an_empty_store()
        } else {
            let made = two_projects_of_one_id();
            bind_ses(&made.0, HERS, &made.3);
            made
        };
        her_first_pass(&handler)();
        let his = handler.facade_binding(test_route(HIS)).unwrap().reader();
        let own = (his.principal_term()).map(|term| marked_root(his.root(), term));
        let proof = [Some(his.root().to_path_buf()), own];
        let mut roots = handler.transform_session_roots.lock().unwrap();
        roots
            .get_mut("ses")
            .unwrap()
            .extend(proof.into_iter().flatten());
        drop(roots);
        assert!(handler.process_serves("ses", &his, true));
        begin_both_runs(&handler);
        let held = handler.recomp_sessions.lock().unwrap();
        let hers = Arc::clone(&handler);
        let deletes = std::thread::spawn(move || answer_apart(HERS, &hers, delete_ses()));
        let deadline = Instant::now() + Duration::from_secs(120);
        while handler.wrapup_sessions.lock().unwrap().contains_key("ses") {
            assert!(Instant::now() < deadline, "the delete takes the wrap-up");
            std::thread::yield_now();
        }
        let anew = answer_apart(HERS, &handler, her_state_sync());
        let status = answer_apart(HIS, &handler, status_with_segments());
        let page = answer_apart(HIS, &handler, boundary_of_ses());
        drop(held);
        assert!(deletes.join().unwrap().contains("\"ok\":true"));
        assert_eq!(anew != ANOTHER_ROOTS_SESSION, is_of_persons, "{anew}");
        assert_eq!(status, ANOTHER_ROOTS_SESSION);
        assert_eq!(page == ANOTHER_ROOTS_SESSION, is_of_persons, "{page}");
    }
}
