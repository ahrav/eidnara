//! Whose the user's profile is that a host's `state_sync` brings: the sessions of the person whom its route names are given
//! it in each project, and no other session is. Each route here is opened by hand; the tests of the transform hold where
//! the profile stands in m0 and m1.

use super::*;

const FRENCH: &str = "Answers in French.";
const DANISH: &str = "Answers in Danish.";
const UNNAMED: &str = "Answers in Latin.";

/// A daemon over one store with a route for each `(channel, project, session, person)`, and the two projects.
fn daemon_with(
    routes: &[(u16, usize, &str, Option<&str>)],
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    let (handler, store, dir, _project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    for &(channel, project, session, person) in routes {
        let root = dir.path().join(format!("project-{project}"));
        std::fs::create_dir_all(&root).unwrap();
        let mut bound = binding(root.to_str().unwrap(), session);
        bound.principal = person.map(str::to_owned);
        handler.bind_route(test_route(channel), bound);
    }
    (handler, store, dir)
}

/// The body by which the host of `session` brings `profile` as the version `version`.
fn brings(store: &MemoryStore, session: &str, profile: Value, version: u64) -> Value {
    json!({
        "method": "state_sync",
        "session_id": session,
        "shadow_generation": 0,
        "expected_shadow_seq": store.load(session).unwrap().meta.shadow_seq,
        "user_profile": profile,
        "user_profile_version": version,
    })
}

/// The stored m0 and m1 of `session` behind a pass on `channel`, and that pass's action.
async fn passed(
    handler: &Handler,
    store: &MemoryStore,
    channel: u16,
    session: &str,
) -> (String, [String; 2]) {
    let mut window = request(vec![ck("m1", 1, "first prompt")]);
    window["session_id"] = json!(session);
    let answer = call_transform_request_on_channel(handler, channel, window).await;
    let units = store.load(session).unwrap().core.frozen_units;
    let text = |key| units.iter().find(|unit| unit.key == key).unwrap();
    let action = answer["action"].as_str().unwrap().to_owned();
    (
        action,
        ["m0", "m1"].map(|key| text(key).frozen_payload.clone()),
    )
}

/// Each row of the table of profiles: whose it is by its `status`, and its line.
fn rows(store: &MemoryStore) -> Vec<(String, String)> {
    store
        .with_fenced_conn_for_test(|tx| {
            tx.prepare(
                "SELECT status, content FROM user_memories ORDER BY status, promoted_at, id",
            )?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect()
        })
        .unwrap()
}

fn lay_unnamed(store: &MemoryStore) {
    let row = format!("INSERT INTO user_memories (content, promoted_at) VALUES ('{UNNAMED}', 0)");
    store.execute_tag_sql_for_test(&row).unwrap();
}

/// The run of the release: her host brings a profile, then another. The open session is told the change behind its next
/// `SOFT`, and a later session opens with it. Rejects the build that passes the members over, and one that composes a
/// profile and no change of it.
#[tokio::test(flavor = "current_thread")]
async fn a_persons_changed_profile_reaches_her_open_session_and_her_next_one() {
    let hers = Some("alice");
    let (handler, store, _dir) = daemon_with(&[(7, 0, "ses", hers), (8, 0, "next", hers)]);
    store
        .append_history_segments("ses", &[stored_comp(1, 1, 1, "m1", "seed")])
        .unwrap();
    let bring = async |line: &str, version| {
        let body = brings(&store, "ses", json!([line]), version);
        let answer = call_dispatch_request_on_channel(&handler, 7, body).await;
        assert_eq!(answer["ok"], json!(true), "{answer}");
    };
    bring(FRENCH, 1).await;
    let (action, [m0, _]) = passed(&handler, &store, 7, "ses").await;
    assert_eq!(action, "HARD");
    let section = |tag: &str, line: &str| format!("<{tag}>\n- {line}\n</{tag}>");
    let opening = format!("{}\n\n", section("user-profile", FRENCH));
    assert!(m0.starts_with(&opening), "{m0}");

    bring(DANISH, 2).await;
    assert!(store.arm_soft_refresh("ses").unwrap());
    let (action, [kept, m1]) = passed(&handler, &store, 7, "ses").await;
    assert_eq!((&*action, kept), ("SOFT", m0));
    let changed = section("new-user-profile", DANISH);
    let changed = format!("<session-history-since>\n{changed}\n</session-history-since>");
    assert_eq!(m1, changed);

    let (_, [m0, _]) = passed(&handler, &store, 8, "next").await;
    let opening = format!("{}\n\n", section("user-profile", DANISH));
    assert!(m0.starts_with(&opening), "{m0}");
}

/// Her line, his line, one that a route with no name brings, and one that an earlier build stored with none: behind each
/// call a new session of each person in each of two projects. Hers holds her line in both, his his, and that of nobody
/// none. Rejects a write that replaces another person's rows or the unnamed ones, a read that is not of the route's
/// person, one that is of the project as well, and a route with no name that stores a line or is given one.
#[tokio::test(flavor = "current_thread")]
async fn a_profile_is_given_to_its_own_person_alone_in_each_project() {
    let people = [Some("alice"), Some("bob"), None];
    let opens = |project: usize, person: usize, round: usize| {
        let channel = (100 + 10 * round + 3 * project + person) as u16;
        (channel, format!("opens-{round}-{project}-{person}"))
    };
    let places = (0..2).flat_map(|project| (0..3).map(move |person| (project, person)));
    let places: Vec<(usize, usize)> = places.collect();
    let mut routes = vec![
        (7, 0, "hers".to_owned(), people[0]),
        (8, 0, "his".to_owned(), people[1]),
        (9, 0, "nobodys".to_owned(), people[2]),
    ];
    for round in 0..4 {
        for &(project, person) in &places {
            let (channel, session) = opens(project, person, round);
            routes.push((channel, project, session, people[person]));
        }
    }
    let routes: Vec<_> = (routes.iter())
        .map(|(channel, project, session, person)| (*channel, *project, &**session, *person))
        .collect();
    let (handler, store, _dir) = daemon_with(&routes);
    lay_unnamed(&store);
    let row = |whose: &str, line: &str| (whose.to_owned(), line.to_owned());
    let unnamed = row("active", UNNAMED);
    let (hers, his) = (row(ALICES_TERM, FRENCH), row(BOBS_TERM, DANISH));
    for (round, sender, given, stored) in [
        (0, None, [None, None], vec![unnamed.clone()]),
        (
            1,
            Some((7, "hers", json!([FRENCH]))),
            [Some(FRENCH), None],
            vec![unnamed.clone(), hers.clone()],
        ),
        (
            2,
            Some((8, "his", json!([DANISH]))),
            [Some(FRENCH), Some(DANISH)],
            vec![unnamed.clone(), his.clone(), hers.clone()],
        ),
        (
            3,
            Some((9, "nobodys", json!(["Answers in Greek."]))),
            [Some(FRENCH), Some(DANISH)],
            vec![unnamed, his, hers],
        ),
    ] {
        if let Some((channel, session, profile)) = sender {
            let body = brings(&store, session, profile, 1);
            let answer = call_dispatch_request_on_channel(&handler, channel, body).await;
            assert_eq!(answer["ok"], json!(true), "{round}: {answer}");
        }
        assert_eq!(rows(&store), stored, "{round}");
        for &(project, person) in &places {
            let (channel, session) = opens(project, person, round);
            let (_, units) = passed(&handler, &store, channel, &session).await;
            let given = given.get(person).copied().flatten();
            for line in [FRENCH, DANISH, UNNAMED, "Answers in Greek."] {
                let holds = units.concat().contains(line);
                assert_eq!(holds, given == Some(line), "{session}: {line}: {units:?}");
            }
            let has_section = units.concat().contains("user-profile>");
            assert_eq!(has_section, given.is_some(), "{session}: {units:?}");
        }
    }
}

/// The batches of a paged seed can come on two routes of one session that no pass has marked yet. What the first brought of
/// a profile is its own person's, so it is not stored for whoever sends the last; her own two batches make one profile, with
/// the version that came last. Rejects an assembly that goes by the last route alone, and one that keeps the last batch.
#[tokio::test(flavor = "current_thread")]
async fn a_seeds_batches_bring_a_profile_to_the_person_of_their_own_route() {
    for (last, stored, version) in [
        (Some("alice"), vec![FRENCH, DANISH], 3),
        (Some("bob"), vec![DANISH], 3),
        (None, vec![], 0),
    ] {
        let (handler, store, _dir) =
            daemon_with(&[(7, 0, "ses", Some("alice")), (8, 0, "ses", last)]);
        let mut first = seed_batch(0, 2, 0, 0);
        first["user_profile"] = json!([FRENCH]);
        first["user_profile_version"] = json!(2);
        let staged = call_dispatch_request_on_channel(&handler, 7, first).await;
        assert_eq!(staged["staged"], json!(true), "{last:?}: {staged}");
        let mut second = seed_batch(1, 2, 0, 0);
        second["user_profile"] = json!([DANISH]);
        second["user_profile_version"] = json!(3);
        let applied = call_dispatch_request_on_channel(&handler, 8, second).await;
        assert_eq!(applied["shadow_seq"], json!(1), "{last:?}: {applied}");
        let term = if last == Some("bob") {
            BOBS_TERM
        } else {
            ALICES_TERM
        };
        let expected: Vec<_> = (stored.iter())
            .map(|line| (term.to_owned(), (*line).to_owned()))
            .collect();
        assert_eq!(rows(&store), expected, "{last:?}");
        let meta = store.load("ses").unwrap().meta;
        assert_eq!(meta.user_profile_version, version, "{last:?}");
    }
}

/// An empty list ends her profile, and a body without the member leaves it. A member of another type, and lines past the
/// store's bound, are refused with nothing written. A secret in a line is stored masked. Rejects an empty list that is read
/// as none, and a bound that is asked behind the write.
#[tokio::test(flavor = "current_thread")]
async fn an_empty_list_ends_a_profile_and_a_refused_one_changes_nothing() {
    let (handler, store, _dir) = daemon_with(&[(7, 0, "ses", Some("alice"))]);
    let send = async |profile: Option<Value>| {
        let mut body = brings(&store, "ses", Value::Null, 1);
        match profile {
            Some(profile) => body["user_profile"] = profile,
            None => drop(body.as_object_mut().unwrap().remove("user_profile")),
        }
        answer_on(&handler, 7, body).await
    };
    let lines = || -> Vec<String> { rows(&store).into_iter().map(|(_, line)| line).collect() };
    let secret = ["password=", "hunter-two"].concat();
    assert!(
        send(Some(json!([FRENCH, secret])))
            .await
            .contains("\"ok\":true")
    );
    let kept = [FRENCH, "password=<REDACTED:password>"];
    assert_eq!(lines(), kept);

    let long = "a ".repeat(memory_store::MAX_DURABLE_TEXT_BYTES / 4);
    let before = store.load("ses").unwrap();
    for (profile, refusal) in [
        (json!({ "line": DANISH }), "invalid_params: "),
        (json!([DANISH, 7]), "invalid_params: "),
        (json!([long, long, DANISH]), "state_sync_failed: "),
    ] {
        let refused = send(Some(profile)).await;
        assert!(refused.starts_with(refusal), "{refused}");
        assert_eq!(lines(), kept, "{refused}");
        assert_eq!(store.load("ses").unwrap().row_version, before.row_version);
    }
    assert!(send(None).await.contains("\"ok\":true"));
    assert_eq!(lines(), kept);
    assert!(send(Some(json!([]))).await.contains("\"ok\":true"));
    assert_eq!(lines(), Vec::<String>::new());
}

/// A route whose memory, or its automatic injection alone, is off stores her profile, and its sessions are not given it. The
/// open session has it out at its next pass and in again once the switch is back. Rejects a switch that is asked at the
/// write, and one that the composition of m0 or the answer does not ask.
#[tokio::test(flavor = "current_thread")]
async fn a_profile_is_stored_and_not_given_while_memory_or_its_injection_is_off() {
    let switches: [fn(&mut DaemonConfig); 2] = [
        |config| config.memory_enabled = false,
        |config| config.memory_auto_inject = false,
    ];
    for (at, turn_off) in switches.into_iter().enumerate() {
        let hers = Some("alice");
        let (handler, store, dir) = daemon_with(&[(7, 0, "ses", hers), (8, 0, "next", hers)]);
        // With a Kernel the read of the project's memory shows a pass that memory is on again.
        handler.kernel.set_expected(true);
        let (kernel, policy) = (dir.path().join("kernel"), StoreOpenPolicy::default());
        handler
            .kernel
            .open(kernel, policy, handler.cancel.clone())
            .await;
        let rebind = |channel, session, off: bool| {
            let root = dir.path().join("project-0");
            let mut bound = binding(root.to_str().unwrap(), session);
            bound.principal = hers.map(str::to_owned);
            if off {
                turn_off(&mut bound.config);
            }
            handler.bind_route(test_route(channel), bound);
        };
        rebind(8, "next", true);
        let body = brings(&store, "next", json!([FRENCH]), 1);
        let answer = call_dispatch_request_on_channel(&handler, 8, body).await;
        assert_eq!(answer["ok"], json!(true), "{at}: {answer}");
        let stored = [(ALICES_TERM.to_owned(), FRENCH.to_owned())];
        assert_eq!(rows(&store), stored, "{at}");
        let (_, units) = passed(&handler, &store, 8, "next").await;
        assert!(!units.concat().contains("user-profile>"), "{at}: {units:?}");

        for (off, given) in [(false, true), (true, false), (false, true)] {
            rebind(7, "ses", off);
            let (action, units) = passed(&handler, &store, 7, "ses").await;
            assert_eq!(action, "HARD", "{at} {off}");
            assert_eq!(units.concat().contains(FRENCH), given, "{at}: {units:?}");
        }
    }
}

/// Whom `user_profile.give` is taken from and what follows: an operator's route that names a person gives that person the
/// lines of an earlier build, which a later session then opens with, and no other person's does. The route of a harness and
/// one that names nobody are refused, and give nobody anything.
#[tokio::test(flavor = "current_thread")]
async fn an_operator_gives_the_unnamed_lines_to_the_person_that_the_route_names() {
    let (hers, his) = (Some("alice"), Some("bob"));
    let (handler, store, dir) = daemon_with(&[
        (7, 0, "operator", hers),
        (8, 0, "hers-before", hers),
        (9, 1, "hers", hers),
        (10, 0, "his", his),
        (11, 0, "nobodys", None),
    ]);
    for (channel, person) in [(12, None), (13, hers)] {
        let root = dir.path().join("project-0");
        let mut operator = binding_with_harness(root.to_str().unwrap(), "cli", "operator");
        operator.principal = person.map(str::to_owned);
        handler.bind_route(test_route(channel), operator);
    }
    lay_unnamed(&store);
    let unnamed = rows(&store);
    let give = async |channel| {
        let body = json!({ "method": "user_profile.give", "session_id": "operator" });
        answer_on(&handler, channel, body).await
    };
    for channel in [7, 12] {
        let refused = give(channel).await;
        assert!(refused.starts_with("invalid_params: "), "{refused}");
        assert_eq!(rows(&store), unnamed, "{channel}");
    }
    let (_, units) = passed(&handler, &store, 8, "hers-before").await;
    assert!(!units.concat().contains("user-profile>"), "{units:?}");

    assert_eq!(give(13).await, r#"{"kind":"given","lines":1}"#);
    for (channel, session, given) in [
        (9, "hers", true),
        (10, "his", false),
        (11, "nobodys", false),
    ] {
        let (_, units) = passed(&handler, &store, channel, session).await;
        assert_eq!(
            units.concat().contains(UNNAMED),
            given,
            "{session}: {units:?}"
        );
        assert_eq!(units.concat().contains("user-profile>"), given, "{session}");
    }
}
