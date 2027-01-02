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

/// The action of a pass of `session` on `channel`, and the m0 and the m1 that it is answered.
async fn passed(handler: &Handler, channel: u16, session: &str) -> (String, [String; 2]) {
    let mut window = request(vec![ck("m1", 1, "first prompt")]);
    window["session_id"] = json!(session);
    let answer = call_transform_request_on_channel(handler, channel, window).await;
    let units = [0, 1].map(|unit| synthetic_text(&answer, unit));
    assert!(units.iter().all(|unit| !unit.is_empty()), "{answer}");
    (answer["action"].as_str().unwrap().to_owned(), units)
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
    let (action, [m0, _]) = passed(&handler, 7, "ses").await;
    assert_eq!(action, "HARD");
    let section = |tag: &str, line: &str| format!("<{tag}>\n- {line}\n</{tag}>");
    let opening = format!("{}\n\n", section("user-profile", FRENCH));
    assert!(m0.starts_with(&opening), "{m0}");

    bring(DANISH, 2).await;
    assert!(store.arm_soft_refresh("ses").unwrap());
    let (action, [kept, m1]) = passed(&handler, 7, "ses").await;
    assert_eq!((&*action, kept), ("SOFT", m0));
    let changed = section("new-user-profile", DANISH);
    let changed = format!("<session-history-since>\n{changed}\n</session-history-since>");
    assert_eq!(m1, changed);

    let (_, [m0, _]) = passed(&handler, 8, "next").await;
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
            let (_, units) = passed(&handler, channel, &session).await;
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

/// A line that is few tokens can be many bytes. The daemon takes it, and m0 holds what the 32,000 bytes have room for.
/// Rejects a section that no m0 can be stored with, by which each pass of hers would fail.
#[tokio::test(flavor = "current_thread")]
async fn a_long_line_of_few_tokens_ends_no_session_of_hers() {
    let (handler, store, _dir) = daemon_with(&[(7, 0, "ses", Some("alice"))]);
    let blanks = " ".repeat(memory_store::MAX_DURABLE_TEXT_BYTES - FRENCH.len() - 2);
    let body = brings(&store, "ses", json!([blanks, FRENCH]), 1);
    let answer = call_dispatch_request_on_channel(&handler, 7, body).await;
    assert_eq!(answer["ok"], json!(true), "{answer}");
    let (_, [m0, _]) = passed(&handler, 7, "ses").await;
    let section = format!("<user-profile>\n- {FRENCH}\n</user-profile>\n\n");
    assert!(m0.starts_with(&section), "{m0}");
}

/// The batches of a paged seed can come on two routes of one session that no pass has marked yet. What the first brought of
/// a profile is its own person's, so neither it nor its version is taken for whoever sends the last; her own two batches
/// make one profile, with the version stated last. A batch is the same one again only on a route of the same person, and on
/// a route that names nobody also with other profile members. Rejects an assembly that goes by the last route alone, one
/// that keeps the last batch, and a digest of the bytes alone.
#[tokio::test(flavor = "current_thread")]
async fn a_seeds_batches_bring_a_profile_to_the_person_of_their_own_route() {
    for (last, late, stored, version) in [
        (Some("alice"), Some(3), vec![FRENCH, DANISH], 3),
        (Some("alice"), None, vec![FRENCH, DANISH], 2),
        (Some("bob"), Some(3), vec![DANISH], 3),
        (Some("bob"), None, vec![DANISH], 0),
        (None, Some(3), vec![], 0),
    ] {
        let case = format!("{last:?} {late:?}");
        let (handler, store, _dir) =
            daemon_with(&[(7, 0, "ses", Some("alice")), (8, 0, "ses", last)]);
        *handler.collector_now.lock().unwrap() = Some(Instant::now());
        let send = async |channel, batch: &Value| answer_on(&handler, channel, batch.clone()).await;
        let mut first = seed_batch(0, 2, 0, 0);
        first["user_profile"] = json!([FRENCH]);
        first["user_profile_version"] = json!(2);
        for _ in 0..2 {
            let staged = send(7, &first).await;
            assert!(staged.contains("\"staged\":true"), "{case}: {staged}");
        }
        let mut second = seed_batch(1, 2, 0, 0);
        second["user_profile"] = json!([DANISH]);
        if let Some(late) = late {
            second["user_profile_version"] = json!(late);
        }
        let applied = send(8, &second).await;
        assert!(applied.contains("\"shadow_seq\":1"), "{case}: {applied}");
        assert_eq!(send(8, &second).await, applied, "{case}");
        let other = send(7, &second).await;
        assert_eq!(other == applied, last == Some("alice"), "{case}: {other}");
        second["user_profile"] = json!([FRENCH]);
        let changed = send(8, &second).await;
        assert_eq!(changed == applied, last.is_none(), "{case}: {changed}");
        let term = if last == Some("bob") {
            BOBS_TERM
        } else {
            ALICES_TERM
        };
        let expected: Vec<_> = (stored.iter())
            .map(|line| (term.to_owned(), (*line).to_owned()))
            .collect();
        assert_eq!(rows(&store), expected, "{case}");
        let meta = store.load("ses").unwrap().meta;
        assert_eq!(meta.user_profile_version, version, "{case}");
    }
}

/// A first batch that his route hands in again is not hers: it would be acknowledged, and its lines left out behind his
/// last one. Short lines take their room in the list that is kept. Rejects a digest without the person, and a charge of
/// the body's bytes alone.
#[tokio::test(flavor = "current_thread")]
async fn a_staged_profile_is_its_senders_and_is_charged_as_it_is_kept() {
    let routes = [(7, 0, "ses", Some("alice")), (8, 0, "ses", Some("bob"))];
    let (handler, _store, _dir) = daemon_with(&routes);
    *handler.collector_now.lock().unwrap() = Some(Instant::now());
    let mut first = seed_batch(0, 2, 0, 0);
    first["user_profile"] = json!([FRENCH]);
    assert!(
        answer_on(&handler, 7, first.clone())
            .await
            .contains("\"staged\":true")
    );
    let his = answer_on(&handler, 8, first.clone()).await;
    assert!(
        his.starts_with("state_sync_seed_digest_mismatch: "),
        "{his}"
    );

    first["user_profile"] = json!(vec![""; 1_000]);
    let bytes = first.to_string().len();
    handler.state_sync_seeds.lock().unwrap().max_staged_bytes = 2 * bytes;
    let refused = answer_on(&handler, 7, first).await;
    assert!(
        refused.starts_with("state_sync_seed_buffer_overflow: "),
        "{refused}"
    );
}

/// An empty list ends her profile; a body without the member, or with `null` in its place, leaves it, and a version by
/// itself is taken. A member of another type, and lines past a bound, are refused with nothing written: the lines and
/// their bytes are counted ahead of the mask, and the bytes again behind it. A secret is stored masked, also one that
/// stands on several lines. Rejects an empty list that is read as none, a version that is taken with lines alone or reset
/// without one, a scan of each line alone, and a bound that is asked behind the write or behind the mask alone.
#[tokio::test(flavor = "current_thread")]
async fn an_empty_list_ends_a_profile_and_a_refused_one_changes_nothing() {
    let (handler, store, _dir) = daemon_with(&[(7, 0, "ses", Some("alice"))]);
    let send = async |members: Value| {
        let mut body = brings(&store, "ses", Value::Null, 0);
        let body_members = body.as_object_mut().unwrap();
        body_members.retain(|name, _| !name.starts_with("user_profile"));
        body_members.extend(members.as_object().unwrap().clone());
        answer_on(&handler, 7, body).await
    };
    let stands = |lines: &[&str], version: u64| {
        let stored = rows(&store).into_iter().map(|(_, line)| line);
        assert_eq!(stored.collect::<Vec<_>>(), lines);
        assert_eq!(
            store.load("ses").unwrap().meta.user_profile_version,
            version
        );
    };
    let secret = ["password=", "hunter-two"].concat();
    let accepted = async |members: Value| {
        let answer = send(members).await;
        assert!(
            answer.contains("\"ok\":true") && !answer.contains("user_profile"),
            "{answer}"
        );
    };
    accepted(json!({ "user_profile": [FRENCH, secret], "user_profile_version": 1 })).await;
    let kept = [FRENCH, "password=<REDACTED:password>"];
    stands(&kept, 1);

    let bound = memory_store::MAX_DURABLE_TEXT_BYTES;
    let half = "a ".repeat(bound / 4);
    let passphrase = ["GPG_PASSPHRASE=", &"Zx9!kq7".repeat(2_000)].concat();
    let shrinks = vec![&*passphrase; bound / passphrase.len() + 1];
    let grows = vec![&*secret; memory_store::MAX_USER_PROFILE_LINES];
    let fills = bound / grows.len() - secret.len() - 1;
    let grows: Vec<String> = grows
        .iter()
        .map(|line| format!("{} {line}", "b".repeat(fills - 1)))
        .collect();
    let before = store.load("ses").unwrap();
    for (profile, refusal) in [
        (json!({ "line": DANISH }), "invalid_params: "),
        (json!([DANISH, 7]), "invalid_params: "),
        (json!([half, half]), "state_sync_failed: "),
        (json!(shrinks), "state_sync_failed: "),
        (json!(grows), "state_sync_failed: "),
        (
            json!(vec![""; memory_store::MAX_USER_PROFILE_LINES + 1]),
            "state_sync_failed: ",
        ),
    ] {
        let refused = send(json!({ "user_profile": profile, "user_profile_version": 2 })).await;
        assert!(refused.starts_with(refusal), "{refused}");
        stands(&kept, 1);
        assert_eq!(store.load("ses").unwrap().row_version, before.row_version);
    }
    accepted(json!({})).await;
    stands(&kept, 1);
    accepted(json!({ "user_profile": null, "user_profile_version": null })).await;
    stands(&kept, 1);
    accepted(json!({ "user_profile_version": 5 })).await;
    stands(&kept, 5);
    accepted(json!({ "user_profile": [] })).await;
    stands(&[], 5);

    let key = [
        ["-----BEGIN RSA ", "PRIVATE KEY-----"].concat(),
        "MIIEowIBAAKCAQEA7bq0".repeat(3),
        "x1qT5cJ0aPz9LrV2kQ8s".repeat(3),
    ];
    accepted(json!({ "user_profile": key })).await;
    let stored = rows(&store);
    assert_eq!(stored.len(), key.len());
    for line in &key[1..] {
        assert!(
            stored.iter().all(|(_, kept)| !kept.contains(line.as_str())),
            "{stored:?}"
        );
    }
    accepted(json!({ "user_profile": [half, half[2..]] })).await;
    stands(&[&half, &half[2..]], 5);
}

/// While her route's memory is off the daemon takes no profile. Its answer says so, and the rest of the body is applied:
/// the to-do list and the summary. What the store holds of her stays, and the empty list ends nothing. Once memory is on,
/// her sessions are given what stood before, until the host sends the profile again. Rejects a build that stores it, one
/// that refuses the body, one that says nothing, and one that has the refused lines turn up later.
#[tokio::test(flavor = "current_thread")]
async fn a_profile_that_comes_while_memory_is_off_is_refused_by_a_word_and_the_rest_is_taken() {
    for before in [None, Some(DANISH)] {
        let (handler, store, dir) = daemon_with(&[
            (7, 0, "ses", Some("alice")),
            (8, 0, "next", Some("alice")),
            (9, 0, "later", Some("alice")),
        ]);
        let switch = |on: bool| {
            let root = dir.path().join("project-0");
            let mut bound = binding(root.to_str().unwrap(), "ses");
            bound.principal = Some("alice".to_owned());
            bound.config.memory_enabled = on;
            handler.bind_route(test_route(7), bound);
        };
        let send = async |body: Value| call_dispatch_request_on_channel(&handler, 7, body).await;
        if let Some(line) = before {
            send(brings(&store, "ses", json!([line]), 1)).await;
        }
        let stood: Vec<_> = before
            .map(|line| (ALICES_TERM.to_owned(), line.to_owned()))
            .into_iter()
            .collect();
        switch(false);
        for (sequence, profile) in [(1, json!([FRENCH])), (2, json!([]))] {
            let mut body = brings(&store, "ses", profile, 7);
            body["last_todo_state"] = json!(format!("to-do {sequence}"));
            body["history_segments"] = json!([{
                "sequence": sequence, "start_message": sequence, "end_message": sequence, "content": "Built the walls.",
            }]);
            let answer = send(body).await;
            assert_eq!(
                (&answer["ok"], &answer["user_profile"]),
                (&json!(true), &json!("disabled"))
            );
            assert_eq!(rows(&store), stood);
            let meta = store.load("ses").unwrap().meta;
            assert_eq!(meta.last_todo_state, Some(format!("to-do {sequence}")));
            assert_eq!(meta.user_profile_version, u64::from(before.is_some()));
            assert_eq!(store.load_history_segments("ses").unwrap().len(), sequence);
        }
        // A body that brings none is answered as ever.
        let mut body = brings(&store, "ses", Value::Null, 7);
        body.as_object_mut()
            .unwrap()
            .retain(|name, _| !name.starts_with("user_profile"));
        assert_eq!(send(body).await.get("user_profile"), None);

        switch(true);
        let (_, units) = passed(&handler, 8, "next").await;
        assert!(!units.concat().contains(FRENCH), "{units:?}");
        assert_eq!(
            units.concat().contains(DANISH),
            before.is_some(),
            "{units:?}"
        );
        let answer = send(brings(&store, "ses", json!([FRENCH]), 7)).await;
        assert_eq!(
            (&answer["ok"], answer.get("user_profile")),
            (&json!(true), None)
        );
        assert_eq!(rows(&store), [(ALICES_TERM.to_owned(), FRENCH.to_owned())]);
        let (_, [m0, _]) = passed(&handler, 9, "later").await;
        assert!(m0.contains(FRENCH) && !m0.contains(DANISH), "{m0}");
    }
}

/// A paged seed brings one profile. Where memory was off for a batch that held a part of it, or is off at the last, none of
/// it is taken, and the last answer says so, also when it is asked again. Rejects a profile that is stored in part, and a
/// switch that is asked at the last batch alone.
#[tokio::test(flavor = "current_thread")]
async fn a_seed_whose_profile_came_in_part_while_memory_was_off_brings_none() {
    for (on, taken) in [
        ([true, true], true),
        ([false, true], false),
        ([true, false], false),
    ] {
        let (handler, store, dir) = daemon_with(&[(7, 0, "ses", Some("alice"))]);
        *handler.collector_now.lock().unwrap() = Some(Instant::now());
        let mut answer = Value::Null;
        for (index, line) in [FRENCH, DANISH].into_iter().enumerate() {
            let root = dir.path().join("project-0");
            let mut bound = binding(root.to_str().unwrap(), "ses");
            bound.principal = Some("alice".to_owned());
            bound.config.memory_enabled = on[index];
            handler.bind_route(test_route(7), bound);
            let mut batch = seed_batch(index, 2, 0, 0);
            batch["user_profile"] = json!([line]);
            answer = call_dispatch_request_on_channel(&handler, 7, batch.clone()).await;
            assert_eq!(answer["ok"], json!(true), "{on:?}: {answer}");
            if index == 1 {
                let again = call_dispatch_request_on_channel(&handler, 7, batch).await;
                assert_eq!(again, answer, "{on:?}");
            }
        }
        let refused = (!taken).then(|| json!("disabled"));
        assert_eq!(
            answer.get("user_profile"),
            refused.as_ref(),
            "{on:?}: {answer}"
        );
        assert_eq!(rows(&store).len(), if taken { 2 } else { 0 }, "{on:?}");
    }
}

/// A route whose automatic injection is off stores her profile, and its sessions are not given it. So is an open session
/// whose memory goes off. It has the profile out at its next pass and in again once the switch is back. Rejects a switch of
/// the injection that is asked at the write, and one of either that the composition of m0 or the answer does not ask.
#[tokio::test(flavor = "current_thread")]
async fn a_profile_is_not_given_while_memory_or_its_injection_is_off() {
    let switches: [fn(&mut DaemonConfig); 2] = [
        |config| config.memory_enabled = false,
        |config| config.memory_auto_inject = false,
    ];
    for (at, turn_off) in switches.into_iter().enumerate() {
        let hers = Some("alice");
        let routes = [
            (7, 0, "ses", hers),
            (8, 0, "next", hers),
            (9, 0, "sends", hers),
        ];
        let (handler, store, dir) = daemon_with(&routes);
        // With a Kernel the read of the project's memory shows a pass that memory is on again.
        handler.kernel.set_expected(true);
        let (kernel, policy) = (dir.path().join("kernel"), StoreOpenPolicy::default());
        handler
            .kernel
            .open(kernel, policy, handler.cancel.clone())
            .await;
        let rebind = |channel, session, off: bool, turn_off: fn(&mut DaemonConfig)| {
            let root = dir.path().join("project-0");
            let mut bound = binding(root.to_str().unwrap(), session);
            bound.principal = hers.map(str::to_owned);
            if off {
                turn_off(&mut bound.config);
            }
            handler.bind_route(test_route(channel), bound);
        };
        rebind(9, "sends", true, switches[1]);
        let body = brings(&store, "sends", json!([FRENCH]), 1);
        let answer = call_dispatch_request_on_channel(&handler, 9, body).await;
        assert_eq!(
            (&answer["ok"], answer.get("user_profile")),
            (&json!(true), None)
        );
        let stored = [(ALICES_TERM.to_owned(), FRENCH.to_owned())];
        assert_eq!(rows(&store), stored, "{at}");
        rebind(8, "next", true, turn_off);
        let (_, units) = passed(&handler, 8, "next").await;
        assert!(!units.concat().contains("user-profile>"), "{at}: {units:?}");

        for (off, given) in [(false, true), (true, false), (false, true)] {
            rebind(7, "ses", off, turn_off);
            let (action, units) = passed(&handler, 7, "ses").await;
            assert_eq!(action, "HARD", "{at} {off}");
            assert_eq!(units.concat().contains(FRENCH), given, "{at}: {units:?}");
        }
    }
}

/// Whom `user_profile.give` is taken from and what follows: an operator's route that names a person gives that person the
/// lines of an earlier build, which a later session then opens with, and no other person's does. The route of a harness and
/// one that names nobody are refused, and give nobody anything, and so are more lines than a profile has.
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
    let (_, units) = passed(&handler, 8, "hers-before").await;
    assert!(!units.concat().contains("user-profile>"), "{units:?}");

    let most = memory_store::MAX_USER_PROFILE_LINES;
    let more = format!(
        "INSERT INTO user_memories (content, promoted_at) WITH RECURSIVE n(i) AS \
         (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < {most}) SELECT 'more', i FROM n"
    );
    store.execute_tag_sql_for_test(&more).unwrap();
    let refused = give(13).await;
    assert!(refused.starts_with("state_sync_failed: "), "{refused}");
    assert_eq!(rows(&store).len(), most + 1);
    store
        .execute_tag_sql_for_test("DELETE FROM user_memories WHERE content = 'more'")
        .unwrap();

    assert_eq!(give(13).await, r#"{"kind":"given","lines":1}"#);
    for (channel, session, given) in [
        (9, "hers", true),
        (10, "his", false),
        (11, "nobodys", false),
    ] {
        let (_, units) = passed(&handler, channel, session).await;
        assert_eq!(
            units.concat().contains(UNNAMED),
            given,
            "{session}: {units:?}"
        );
        assert_eq!(units.concat().contains("user-profile>"), given, "{session}");
    }
}
