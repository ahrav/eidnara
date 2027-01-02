//! Two persons, or two projects of one person, whose sessions have one id on one data root: each has a session of its own,
//! which the other neither sees nor stops. The routes are those of `bind_persons` and `bind_elsewhere`.

use super::*;

/// What `channel` is answered to a status of `ses` that lists the summaries: their contents.
async fn summaries_on(handler: &Handler, channel: u16) -> Vec<String> {
    let answer = answer_on(handler, channel, status_with_segments()).await;
    let status: Value = serde_json::from_str(&answer).expect(&answer);
    let segments = status["history_segments"].as_array().expect(&answer);
    let content = |segment: &Value| segment["content"].as_str().unwrap().to_owned();
    segments.iter().map(content).collect()
}

/// The name under which the daemon keeps the session that answers `channel`.
fn name_on(handler: &Handler, channel: u16) -> String {
    handler.facade_binding(test_route(channel)).unwrap().session
}

/// A pass of `said` on `channel` as that route's own harness sends it. The test client of the other helpers knows one
/// window for each id.
async fn says(handler: &Handler, channel: u16, said: &[&str]) -> String {
    let message = |(at, text): (usize, &&str)| ck(&format!("{text}-{at}"), at as u64 + 1, text);
    let window = request(said.iter().enumerate().map(message).collect());
    let passed = handler
        .dispatch_value_for_test(test_route(channel), window)
        .await;
    let passed = tool_body(passed);
    assert_eq!(passed["status"], "ok", "{channel}: {passed}");
    passes_settled(handler).await;
    passed.to_string()
}

/// A summary of the session that answers `channel`, behind a pass of it.
async fn with_a_summary(handler: &Handler, store: &MemoryStore, channel: u16, summary: &str) {
    says(handler, channel, &[summary, "behind"]).await;
    let folded = [stored_comp(1, 1, 1, &format!("{summary}-0"), summary)];
    let name = name_on(handler, channel);
    store.append_history_segments(&name, &folded).unwrap();
}

/// Bob opens the session id that alice's passes have used, on her root and on another: he is served a session of his own,
/// empty at first, and hers stands under the plain name, in the process and behind a restart. Rejects the build that refuses
/// him each request.
#[tokio::test(flavor = "current_thread")]
async fn a_second_person_of_one_session_id_is_served_a_session_of_their_own() {
    for his in [HIS, HIS_ELSEWHERE] {
        let config = default_test_config();
        let (handler, store, dir, root) = session_made_by(HERS, config.clone()).await;
        bind_elsewhere(&handler, dir.path(), &config);
        assert_eq!(summaries_on(&handler, his).await, [""; 0], "{his}");
        with_a_summary(&handler, &store, his, "his summary").await;
        let restarted = restarted_with_persons(&store, &root);
        bind_elsewhere(&restarted, dir.path(), &config);
        for handler in [&handler, &restarted] {
            assert_eq!(summaries_on(handler, his).await, ["his summary"], "{his}");
            assert_served_both_segments(handler, HERS).await;
            assert_eq!(name_on(handler, HERS), "ses");
        }
    }
}

/// A session of nobody's that is proven on bob's root, and of which the store holds alice's transform alone, on another root:
/// bob is served. Rejects the build that refuses him on his proven root.
#[tokio::test(flavor = "current_thread")]
async fn a_root_where_the_session_is_proven_serves_a_person_beside_anothers_mark_elsewhere() {
    let config = default_test_config();
    let (handler, store, dir, _root) = session_made_by(NOBODYS, config.clone()).await;
    bind_elsewhere(&handler, dir.path(), &config);
    accepted_pass(&handler, HERS_ELSEWHERE, stored_window()).await;
    for request in requests_of_the_session() {
        assert_apart(&handler, &store, HIS, request).await;
    }
}

/// Two organizations on one data root: a person of one name in two projects, with one session id and a pass of each. Each
/// has every request served by its own session, in the process and behind a restart, whichever passed first, and a request
/// of the second project ahead of its first pass is refused as ever: nothing tells yet that it is another conversation. A
/// discovery behind the restart, ahead of every other request, gives each project the anchors of its own. Rejects a build
/// that gives a session of its own to another person alone, one that gives the second project the first one's, and a
/// discovery that takes the person's first session that it finds.
#[tokio::test(flavor = "current_thread")]
async fn one_persons_sessions_of_one_id_in_two_projects_are_two() {
    let config = default_test_config();
    let (handler, store, dir, root) = session_made_by(HERS, config.clone()).await;
    bind_elsewhere(&handler, dir.path(), &config);
    assert_refused_to(&handler, &store, HERS_ELSEWHERE, status_with_segments()).await;
    with_a_summary(&handler, &store, HERS_ELSEWHERE, "the second project").await;
    says(&handler, HERS_ELSEWHERE, &["the second project", "behind"]).await;
    let restarted = restarted_with_persons(&store, &root);
    bind_elsewhere(&restarted, dir.path(), &config);
    let anchors = r#"{"anchors":[{"mid":"the second project-0","sequence":1}]}"#;
    for (channel, anchors) in [(HERS, ANCHORS), (HERS_ELSEWHERE, anchors)] {
        let answer = answer_on(&restarted, channel, boundary_of_ses()).await;
        assert_eq!(answer, anchors, "{channel}");
    }
    let mut requests = further_requests_of_the_session().to_vec();
    requests.extend(requests_of_the_session());
    requests.retain(|request| *request != delete_ses());
    for handler in [&handler, &restarted] {
        let second = summaries_on(handler, HERS_ELSEWHERE).await;
        assert_eq!(second, ["the second project"]);
        assert_served_both_segments(handler, HERS).await;
    }
    for handler in [&handler, &restarted] {
        for request in requests.clone() {
            let first = answer_on(handler, HERS, request.clone()).await;
            assert_ne!(first, ANOTHER_ROOTS_SESSION, "{request}");
            assert_apart(handler, &store, HERS_ELSEWHERE, request).await;
        }
    }
    assert_apart(&restarted, &store, HERS_ELSEWHERE, delete_ses()).await;
}

/// The checkout moves with a session of bob's own in it: the pass that shows its conversation on the new root goes on in it,
/// and a discovery ahead of that pass gives its anchors. Rejects a session of his own for each root that he comes to.
#[tokio::test(flavor = "current_thread")]
async fn a_persons_own_session_follows_its_conversation_to_another_root() {
    let config = default_test_config();
    let (handler, store, dir, _root) = session_made_by(HERS, config.clone()).await;
    bind_elsewhere(&handler, dir.path(), &config);
    with_a_summary(&handler, &store, HIS, "his summary").await;
    says(&handler, HIS, &["his summary", "behind"]).await;
    let anchors = answer_on(&handler, HIS_ELSEWHERE, boundary_of_ses()).await;
    assert_eq!(
        anchors,
        r#"{"anchors":[{"mid":"his summary-0","sequence":1}]}"#
    );
    assert_refused_to(&handler, &store, HIS_ELSEWHERE, status_with_segments()).await;
    says(&handler, HIS_ELSEWHERE, &["his summary", "behind"]).await;
    assert_eq!(name_on(&handler, HIS_ELSEWHERE), name_on(&handler, HIS));
    for channel in [HIS, HIS_ELSEWHERE] {
        assert_eq!(summaries_on(&handler, channel).await, ["his summary"]);
    }
}

/// Each person's delete takes that person's session alone, and one of bob's ahead of any session of his own is refused, so that
/// his harness can send it again under the earlier name. Bob's stays his own once alice's is gone, also behind a restart
/// and once a route that names nobody has made the plain one anew, and once both are gone he makes the next one under the
/// plain name. Rejects a delete that is answered for a session that it did not reach, one that leaves his route with
/// alice's session behind its refusal, and a choice that goes by the plain name ahead of the person's own session.
#[tokio::test(flavor = "current_thread")]
async fn a_delete_of_one_session_leaves_the_other_to_its_person() {
    let (handler, store, _dir, root) = session_made_by(HERS, default_test_config()).await;
    assert_refused_to(&handler, &store, HIS, delete_ses()).await;
    assert_eq!(summaries_on(&handler, HIS).await, [""; 0]);
    let own = name_on(&handler, HIS);
    assert_ne!(own, "ses");
    assert_refused_to(&handler, &store, HIS, delete_ses()).await;
    assert_eq!(name_on(&handler, HIS), own);
    with_a_summary(&handler, &store, HIS, "his summary").await;
    let deleted = answer_on(&handler, HERS, delete_ses()).await;
    assert!(deleted.contains("\"ok\":true"), "{deleted}");
    assert_eq!(rows_of(&store, "ses"), (None, 0, Vec::new()));
    for handler in [&handler, &restarted_with_persons(&store, &root)] {
        assert_eq!(summaries_on(handler, HIS).await, ["his summary"]);
    }
    says(&handler, NOBODYS, &["nobody's"]).await;
    let restarted = restarted_with_persons(&store, &root);
    assert_eq!(summaries_on(&restarted, HIS).await, ["his summary"]);
    assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[]));
    let gone = answer_on(&restarted, NOBODYS, delete_ses()).await;
    assert!(gone.contains("\"ok\":true"), "{gone}");
    let his = name_on(&restarted, HIS);
    let deleted = answer_on(&restarted, HIS, delete_ses()).await;
    assert!(deleted.contains("\"ok\":true"), "{deleted}");
    assert_eq!(rows_of(&store, &his), (None, 0, Vec::new()));
    assert!(says(&restarted, HIS, &["anew"]).await.contains("anew"));
    assert_eq!(name_on(&restarted, HIS), "ses");
    assert_eq!(rows_of(&store, "ses").2, root_values(&root, &[BOBS_TERM]));
}

/// Two persons fork their sessions of one id: each fork holds the summary of its own person's session. Rejects a descent
/// that takes the harness's id for the daemon's name.
#[tokio::test(flavor = "current_thread")]
async fn a_descent_goes_from_the_persons_own_session_of_the_prior_id() {
    let (handler, store, _dir, root) = session_made_by(HERS, default_test_config()).await;
    with_a_summary(&handler, &store, HIS, "his summary").await;
    for (channel, person, id) in [(31, "alice", "her-fork"), (32, "bob", "his-fork")] {
        let mut binding = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, id);
        binding.principal = Some(person.to_owned());
        handler.bind_route(test_route(channel), binding);
        let mut descent = fork_of("ses", json!([["ses", id, 3]]));
        descent["session_id"] = json!(id);
        let descended = accepted_pass(&handler, channel, descent).await;
        assert_eq!(
            descended["lineage_descent_disposition"], "descended",
            "{id}"
        );
        let summaries = store.load_history_segments(id).unwrap();
        let of = |text: &str| summaries.iter().any(|summary| summary.content == text);
        let hers = person == "alice";
        assert_eq!(
            [of("the first segment"), of("his summary")],
            [hers, !hers],
            "{id}"
        );
    }
}

/// Each person's session notes and to-do list are of their own session. Rejects notes that go by the harness's id.
#[tokio::test(flavor = "current_thread")]
async fn each_person_has_their_own_notes_and_todo_list() {
    let (handler, store, _dir, _root) = session_made_by(HERS, default_test_config()).await;
    let note = |arguments: Value| json!({ "name": "eidnara_note", "arguments": arguments });
    for (channel, text) in [(HERS, "her note"), (HIS, "his note")] {
        let write = note(json!({ "action": "write", "content": text }));
        let wrote = answer_on(&handler, channel, write).await;
        assert!(wrote.contains("Saved session note"), "{wrote}");
        let mut todo = todo_of_ses();
        todo["state_json"] = json!(format!(
            r#"[{{"content":"{text}","status":"in_progress","priority":"high"}}]"#
        ));
        let set = answer_on(&handler, channel, todo).await;
        assert!(set.contains("\"ok\":true"), "{set}");
    }
    for (channel, own, other) in [
        (HERS, "her note", "his note"),
        (HIS, "his note", "her note"),
    ] {
        let notes = answer_on(&handler, channel, note(json!({ "action": "read" }))).await;
        assert!(notes.contains(own) && !notes.contains(other), "{notes}");
        let todo = store.load(&name_on(&handler, channel)).unwrap().meta;
        let todo = format!("{:?}", todo.last_todo_state);
        assert!(todo.contains(own) && !todo.contains(other), "{todo}");
    }
}

/// The answers of a person's own session name it by the harness's id, and its window comes back in OpenCode's form with that
/// id on each message that the daemon adds. The id can be as long as a route takes one. Rejects an answer that holds the
/// daemon's name, and a bound that counts it.
#[tokio::test(flavor = "current_thread")]
async fn a_persons_own_session_is_told_under_the_harnesses_id() {
    let (handler, _store, _dir, root) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    for id in ["ses".to_owned(), "s".repeat(256)] {
        for (channel, person) in [(HERS, "alice"), (HIS, "bob")] {
            let mut binding = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, &id);
            binding.principal = Some(person.to_owned());
            handler.bind_route(test_route(channel), binding);
            let mut window = request(vec![ck("m1", 1, "a")]);
            window["session_id"] = json!(id);
            window["serializer_profile"] = json!("opencode-aisdk");
            window["native_messages"] = json!(opencode_native_window(&[ck("m1", 1, "a")]));
            window["messages"] = json!([]);
            let route = test_route(channel);
            let passed = tool_body(handler.dispatch_value_for_test(route, window).await);
            assert_eq!(passed["status"], "ok", "{passed}");
            passes_settled(&handler).await;
            let named = passed.to_string();
            assert!(
                named.contains(&format!("\"sessionID\":\"{id}\"")),
                "{named}"
            );
            assert!(!named.contains('\u{241E}'), "{named}");
            let status = json!({ "method": "session.status", "session_id": id });
            let status = answer_on(&handler, channel, status).await;
            assert!(
                status.contains("\"ok\":true") && !status.contains('\u{241E}'),
                "{status}"
            );
            assert_eq!(name_on(&handler, channel) == id, person == "alice");
        }
    }
}

/// What the door does with a request that goes by no session, or ahead of whose answer no store is read: `echo` gives the
/// request back as it came, and the classifier and the capture queue on a route whose memory is off read nothing. `kernel.commit` asks whether
/// the session waits for an answer, so it goes by the session too. Rejects a door that renames each request, one that asks
/// ahead of each, and one that takes each `kernel.` method for one without a session.
#[tokio::test(flavor = "current_thread")]
async fn the_door_opens_for_the_methods_that_go_by_a_session() {
    let (handler, store, _dir, root) = session_made_by(HERS, default_test_config()).await;
    says(&handler, HIS, &["his"]).await;
    let echo = json!({ "method": "echo", "session_id": "ses" });
    let answer = answer_on(&handler, HIS, echo.clone()).await;
    assert_eq!(answer, json!({ "ok": true, "echo": echo }).to_string());

    let handler = restarted_with_persons(&store, &root);
    let mut off = handler.facade_binding(test_route(HIS)).unwrap();
    off.config.memory_enabled = false;
    handler.bind_route(test_route(HIS), off);
    let [classify, ..] = further_requests_of_the_session();
    let waiting = json!({ "method": "memory.capture.status", "session_id": "ses" });
    for (request, told) in [
        (classify, "authority_not_module"),
        (waiting, "\"pending\":0"),
    ] {
        store.start_statement_work_ledger();
        let answer = answer_on(&handler, HIS, request).await;
        assert!(answer.contains(told), "{answer}");
        let work = store.take_statement_work();
        assert!(work.is_empty(), "{work:#?}");
    }

    let commit = json!({ "method": "kernel.commit", "session_id": "ses" });
    answer_on(&handler, HIS, commit).await;
    assert!(name_on(&handler, HIS).ends_with(BOBS_TERM));
}

/// A store that cannot say which session answers a route is `store_unavailable`, and no refusal. Rejects a door that goes
/// on with the session that the route had.
#[tokio::test(flavor = "current_thread")]
async fn a_question_that_fails_at_the_door_is_no_refusal() {
    let (_, store, _dir, root) = session_made_by(HERS, default_test_config()).await;
    let handler = restarted_with_persons(&store, &root);
    let set_aside = "ALTER TABLE transform_session_roots RENAME TO set_aside";
    store.execute_tag_sql_for_test(set_aside).unwrap();
    // The handler of the second reads no lineage itself.
    let waiting = json!({ "method": "memory.capture.status", "session_id": "ses" });
    for request in [status_with_segments(), waiting] {
        let answer = answer_on(&handler, HIS, request).await;
        assert!(answer.starts_with("store_unavailable"), "{answer}");
    }
}

/// Bob's open route is no second route of alice's session until it has taken a pass there. Rejects a route that counts by
/// the harness's id that it was bound with.
#[tokio::test(flavor = "current_thread")]
async fn a_route_of_another_person_is_no_sibling_ahead_of_its_first_request() {
    let (handler, _store, _dir, _root) = session_made_by(HERS, default_test_config()).await;
    for shared in [NOBODYS, HER_SECOND] {
        handler.unbind_route(test_route(shared));
    }
    let is_shared = || {
        let bindings = handler.bindings.lock().unwrap();
        let hers = &bindings.by_route[&test_route(HERS)];
        bindings.has_sibling(hers)
    };
    assert!(!is_shared());
    let second = handler.facade_binding(test_route(HERS)).unwrap();
    handler.bind_route(test_route(HER_SECOND), second);
    assert!(is_shared());
}

/// Bob writes a note ahead of his first pass, in a session of his own. It stays his once alice's session is gone and the id
/// is free. Of it and the first session of the id neither takes a model call from the other by a route with other keys than
/// the daemon's, whether the first one's route names alice or nobody. Rejects a choice that knows a session by its stored
/// state alone, a compare of two routes that goes by the harness's id alone, and one that takes nobody for anybody.
#[tokio::test(flavor = "current_thread")]
async fn a_persons_note_and_keys_are_of_their_own_session_ahead_of_a_pass() {
    let (handler, _store, _dir, _root) = session_made_by(HERS, default_test_config()).await;
    let note = |arguments: Value| json!({ "name": "eidnara_note", "arguments": arguments });
    let write = note(json!({ "action": "write", "content": "his note" }));
    let wrote = answer_on(&handler, HIS, write).await;
    assert!(wrote.contains("Saved session note"), "{wrote}");
    let deleted = answer_on(&handler, HERS, delete_ses()).await;
    assert!(deleted.contains("\"ok\":true"), "{deleted}");
    let notes = answer_on(&handler, HIS, note(json!({ "action": "read" }))).await;
    assert!(notes.contains("his note"), "{notes}");

    let calls = |channel| {
        let bindings = handler.bindings.lock().unwrap();
        let route = bindings.by_route[&test_route(channel)].seq;
        bindings.model_callers().any(|(seq, _)| seq == route)
    };
    let binds = |channel, has_other_keys| {
        let bound = handler.facade_binding(test_route(channel)).unwrap();
        let mut bindings = handler.bindings.lock().unwrap();
        match has_other_keys {
            true => bindings.insert_with_other_keys(test_route(channel), bound),
            false => bindings.insert(test_route(channel), bound),
        };
    };
    binds(NOBODYS, true);
    assert_eq!([HIS, HERS].map(calls), [true, false]);
    binds(NOBODYS, false);
    binds(HIS, true);
    assert_eq!([NOBODYS, HERS].map(calls), [true, true]);
    binds(HER_SECOND, true);
    assert!(!calls(HERS));
}

/// A route that names nobody has passed on an id that goes on behind `ses` with the character of the daemon's names, once as
/// bob's own session of `ses` is named. Bob opens `ses`, and the first session of it is his. Rejects a look at the sessions
/// of an id that takes each name which begins like one.
#[tokio::test(flavor = "current_thread")]
async fn a_session_of_a_longer_id_is_none_of_the_shorter_one() {
    let config = default_test_config();
    for spelled_like_his in [false, true] {
        let (handler, store, _dir, root) =
            handler_with_store(Arc::new(ProducerState::default()), config.clone());
        bind_persons(&handler, &root, &config);
        let reader = handler.facade_binding(test_route(HIS)).unwrap().reader();
        let longer = match spelled_like_his {
            true => memory_store::own_session("ses", &reader.reader_key()),
            false => "ses\u{241E}longer".to_owned(),
        };
        // As a bind names it.
        let name = memory_store::first_session(&longer);
        let nobodys = binding_with_harness(root.to_str().unwrap(), OPENCODE_HARNESS, &name);
        handler.bind_route(test_route(31), nobodys);
        let mut window = request(vec![ck("m1", 1, "of the longer id")]);
        window["session_id"] = json!(longer);
        accepted_pass(&handler, 31, window).await;
        let of_the_shorter = store.sessions_of_id("ses").unwrap();
        assert!(of_the_shorter.is_empty(), "{of_the_shorter:?}");
        assert_eq!(store.sessions_of_id(&longer).unwrap().len(), 1);
        says(&handler, HIS, &["his"]).await;
        assert_eq!(name_on(&handler, HIS), "ses");
    }
}
