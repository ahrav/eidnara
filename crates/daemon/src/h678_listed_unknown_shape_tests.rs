// Outside seat h678 (attack, review). The seam of the refusal by name of a stored state that this build does not know
// (`session_state_unsupported`, docs/host-wire-protocol.md Section 7.10.4) with the look for transient answers ahead of a
// pass, whose lines #2664 rewrote on 1 January: on a route whose list names a tool the look reads the session's row, and
// the row of the conversation that a session goes on from, and answers `transform_failed` with the store's own error.
// Each test states what the same pass answers on a route with no list.
use super::*;
use crate::tests::transient_tests::listed;

/// As `on`, with `list` as the route's `retention.transient_tools`.
fn on_a_route_that_lists(
    road: &Road,
    list: &[&str],
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, Value) {
    let (handler, store, dir, project) =
        handler_with_store(Arc::new(ProducerState::default()), default_test_config());
    let mut bound = binding(project.to_str().unwrap(), "ses");
    if road.native {
        bound.config = native_config();
    }
    bound.config.transient_tools = listed(list);
    handler.bind_route(test_route(7), bound);
    let covered = if road.boundary.is_empty() {
        json!({})
    } else {
        let newest = road.folds.last().unwrap();
        json!({
            "coverage_ordinal": newest.end_message,
            "coverage_history_segment_seq": newest.sequence,
            "folded_history_segment_seq": newest.sequence,
        })
    };
    let meta = merged(
        merged(json!({ "eidnara_folds": !road.native }), &covered),
        &road.meta,
    );
    plant(&store, "ses", false, road.boundary, &meta);
    store.replace_history_segments("ses", &road.folds).unwrap();
    let body = merged(request(road.messages.clone()), &road.body);
    (handler, store, dir, body)
}

/// What a pass of `body` is told: the code of a refusal with its message, or the answer's action.
async fn told(handler: &Handler, body: &Value) -> (String, String) {
    match call_transform_outcome(handler, body.clone()).await {
        PreparedOutcome::Error { code, message } => (code, message),
        PreparedOutcome::Response(bytes) => {
            let answer: Value = serde_json::from_slice(&bytes).unwrap();
            let action = answer["action"].as_str().unwrap_or_default();
            (action.to_owned(), String::new())
        }
        other => panic!("{other:?}"),
    }
}

/// How many passes of the session the store's trace has taken in and refused.
fn traced(store: &MemoryStore) -> (u64, u64) {
    let trace = store.load_pass_trace("ses").unwrap();
    trace.map_or((0, 0), |trace| (trace.receive_count, trace.reject_count))
}

/// The session's own row holds metadata that this build does not decode, in the three forms of
/// `a_unit_that_is_told_by_no_known_key_is_of_an_unknown_shape`. The wire document's table names one code for it, the
/// health answer counts the session, and the plugins tell the person by that code alone.
#[tokio::test(flavor = "current_thread")]
async fn h678_a_state_of_an_unknown_shape_is_refused_by_its_name_where_a_tool_is_listed() {
    let initialized = r#""initialized":true"#;
    let damages: [Damage; 3] = [
        ("meta", initialized, r#""once":true"#),
        ("meta", initialized, r#""initialized":1"#),
        (
            "meta",
            initialized,
            r#""initialized":true,"bootstrap_seed_fold_pending":1"#,
        ),
    ];
    let mut answers = Vec::new();
    for list in [&[][..], &["vault"]] {
        for done in damages {
            let road = changing_authority();
            let (handler, store, _dir, body) = on_a_route_that_lists(&road, list);
            damage(&store, "ses", done);
            let (code, message) = told(&handler, &body).await;
            let counted = unsupported_sessions(&handler.health().await);
            let trace = traced(&store);
            println!(
                "list {list:?}, {}: {code}: {message} (counted {counted}, traced {trace:?})",
                done.2
            );
            answers.push((list.len(), done.2, code, message, counted));
        }
    }
    for (listed, damage, code, message, counted) in answers {
        assert_eq!(
            code, "session_state_unsupported",
            "list of {listed}, {damage}: {message}"
        );
        assert_eq!(counted, 1, "list of {listed}, {damage}");
    }
}

/// A session goes on from a conversation whose row this build does not read: its metadata has a number where a text
/// stands, or a text of it is no UTF-8. With no list the pass is served as it came and the descent is left for a build
/// that knows the row.
#[tokio::test(flavor = "current_thread")]
async fn h678_a_descent_from_an_unknown_shape_is_left_pending_where_a_tool_is_listed() {
    let mut answers = Vec::new();
    for list in [&[][..], &["vault"]] {
        for change in [
            "meta = replace(meta, 'cfg0', CAST(x'ff' AS TEXT))",
            "a number",
        ] {
            let road = Road {
                boundary: "",
                folds: vec![comp(1, 1, 1, "s1", "history of ses")],
                messages: vec![lineage_summary_user(), ck("m2", 2, "turn m2")],
                body: switched(),
                ..Road::default()
            };
            let (handler, store, _dir, body) = on_a_route_that_lists(&road, list);
            plant_conversation(&store, "prior", false, json!({}));
            if change == "a number" {
                damage(&store, "prior", UNDECODABLE_META);
            } else {
                let sql = format!("UPDATE cache_state SET {change} WHERE session_id = 'prior'");
                let changed = store.with_fenced_conn_for_test(|tx| tx.execute(&sql, []));
                assert_eq!(changed.unwrap(), 1);
            }
            let first = told(&handler, &body).await;
            let second = told(&handler, &body).await;
            println!("list {list:?}, {change}: {first:?}, then {second:?}");
            answers.push((list.len(), change, first, second));
        }
    }
    for (listed, change, first, second) in answers {
        for (code, message) in [first, second] {
            assert_eq!(code, "PASSTHROUGH", "list of {listed}, {change}: {message}");
        }
    }
}

const STORED_WORDS: &str = "amber lantern folds seven quiet maps";

/// A text stands in the session's metadata where this build reads a number. Whatever the pass is told, the message
/// holds none of the row's words, as `refuses` asks of the refusal by name.
#[tokio::test(flavor = "current_thread")]
async fn h678_no_refusal_of_a_pass_quotes_what_the_row_holds() {
    let a_text: &'static str = format!(r#""newest_live_ordinal":"{STORED_WORDS}""#).leak();
    let mut answers = Vec::new();
    for list in [&[][..], &["vault"]] {
        let road = changing_authority();
        let (handler, store, _dir, body) = on_a_route_that_lists(&road, list);
        damage(
            &store,
            "ses",
            ("meta", r#""newest_live_ordinal":3"#, a_text),
        );
        let (code, message) = told(&handler, &body).await;
        println!("list {list:?}: {code}: {message}");
        answers.push((list.len(), code, message));
    }
    for (listed, code, message) in answers {
        assert!(
            !message.contains(STORED_WORDS),
            "list of {listed}: {code}: {message}"
        );
    }
}

/// The seam of the refusal by name with #2746: a session of OpenCode whose plugin reports no `eidnara_reduce` has its rows
/// minted all the same. A pass of such a session over a frozen set of a newer build is refused by name and writes no row,
/// as with the tool and as under the daemon's own profile.
#[tokio::test(flavor = "current_thread")]
async fn h678_a_refused_pass_of_opencode_without_the_tool_writes_no_row() {
    for (profile, has_the_tool) in [
        ("owned-llmrunner", false),
        ("opencode-aisdk", true),
        ("opencode-aisdk", false),
    ] {
        for done in [FOREIGN_UNIT, KEYLESS_UNIT, POSITIONAL_UNIT] {
            let road = Road::default();
            let (handler, store, _dir, mut body) = on_a_route_that_lists(&road, &[]);
            body["serializer_profile"] = json!(profile);
            body["tool_present"] = json!(has_the_tool);
            damage(&store, "ses", done);
            println!("{profile}, tool {has_the_tool}, {}", done.2);
            refuses(&handler, &store, body).await;
        }
    }
}

/// The same row beside a write of the note tool on a route that lists a tool. The write is refused, as beside any state
/// that cannot be read there, and the daemon's log line names the store's error. This test prints what the tool is
/// told; the line itself stands in the run's error output.
#[tokio::test(flavor = "current_thread")]
async fn h678_a_refused_write_beside_a_row_that_holds_a_text_for_a_number() {
    let a_text: &'static str = format!(r#""newest_live_ordinal":"{STORED_WORDS}""#).leak();
    let road = changing_authority();
    let (handler, store, _dir, _body) = on_a_route_that_lists(&road, &["vault"]);
    damage(
        &store,
        "ses",
        ("meta", r#""newest_live_ordinal":3"#, a_text),
    );
    let write = json!({ "action": "write", "content": "a note" });
    let told = tool_body(call_facade(&handler, "eidnara_note", write).await);
    println!("the note tool is told: {told}");
    assert!(!told.to_string().contains(STORED_WORDS), "{told}");
}

/// A write of the note tool in a session whose metadata this build does not decode, in the three forms of the standing
/// test, on a route with no list and on one with a list, asked twice as in two turns. The refusal on the listed route
/// names a listed tool's result as its cause and advises a later turn.
#[tokio::test(flavor = "current_thread")]
async fn h678_a_note_write_in_a_session_of_an_unknown_shape_asked_in_two_turns() {
    let initialized = r#""initialized":true"#;
    let damages: [Damage; 3] = [
        ("meta", initialized, r#""once":true"#),
        ("meta", initialized, r#""initialized":1"#),
        (
            "meta",
            initialized,
            r#""initialized":true,"bootstrap_seed_fold_pending":1"#,
        ),
    ];
    let mut told = Vec::new();
    for list in [&[][..], &["vault"]] {
        for done in damages {
            let road = changing_authority();
            let (handler, store, _dir, _body) = on_a_route_that_lists(&road, list);
            damage(&store, "ses", done);
            let mut answers = Vec::new();
            for turn in 1..=2 {
                let write =
                    json!({ "action": "write", "content": format!("a note of turn {turn}") });
                let answer = match call_facade(&handler, "eidnara_note", write).await {
                    PreparedOutcome::Error { code, message } => {
                        json!({ "content": [{ "text": format!("error {code}: {message}") }] })
                    }
                    answer => tool_body(answer),
                };
                let text = answer["content"][0]["text"]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned();
                answers.push(text);
            }
            println!(
                "list {list:?}, {}:\n  turn 1: {}\n  turn 2: {}",
                done.2, answers[0], answers[1]
            );
            told.push((list.first().copied(), done.2, answers));
        }
    }
    for (listed, damage, answers) in told {
        for answer in answers {
            assert!(
                !answer.contains("make the write in a later turn"),
                "list {listed:?}, {damage}: {answer}"
            );
        }
    }
}
