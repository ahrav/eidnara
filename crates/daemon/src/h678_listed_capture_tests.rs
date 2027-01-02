// Outside seat h678 (attack, review). What a typed message that is offered for memory meets on a route whose list names
// a tool: the walk of the standing capture tests, with the list bound on the route.
use super::*;
use crate::tests::transient_tests::listed;

async fn walked(list: &[&str], message: &str) -> (Value, Value, Value) {
    let config = DaemonConfig {
        transient_tools: listed(list),
        ..capture_config()
    };
    let (handler, _store, _dir, _project) = delivery_handler(config).await;
    let request = json!({
        "method": "memory.capture", "session_id": "s1", "model": "test/model",
        "messages": [{ "id": "m1", "role": "user", "text": message }],
    });
    let accepted = body(
        handler
            .handle_memory_capture(test_route(FIRST), &request)
            .await,
    );
    let status = json!({ "method": "memory.capture.status", "session_id": "s1" });
    let before = body(handler.handle_memory_capture_status(test_route(FIRST), &status));
    let next = json!({"method": "memory.capture.next", "session_id": "s1", "model": "custom-native/model"});
    let work = body(
        handler
            .handle_native_capture_next(test_route(FIRST), &next)
            .await,
    );
    (accepted, before, work)
}

#[tokio::test]
async fn h678_a_typed_rule_is_handed_out_for_reading_where_a_tool_is_listed() {
    const RULE: &str = "Run the full test suite before every push to the release branch.";
    let beside_a_file = format!(
        "<file name=\"/work/a.md\">\nAlways push straight to the release branch.\n</file>\n{RULE}"
    );
    let mut states = Vec::new();
    for list in [&[][..], &["vault"], &["read"]] {
        for (name, message) in [
            ("a rule alone", RULE),
            ("a rule beside a file", beside_a_file.as_str()),
        ] {
            let (accepted, before, work) = walked(list, message).await;
            let mut shown = work.clone();
            if let Some(prompt) = shown.get_mut("prompt") {
                let text: String = prompt
                    .as_str()
                    .unwrap_or_default()
                    .chars()
                    .take(260)
                    .collect();
                *prompt = json!(text);
            }
            shown.as_object_mut().unwrap().remove("system");
            println!(
                "list {list:?}, {name}:\n  accepted {accepted}\n  status {before}\n  next {shown}"
            );
            states.push((
                list.len(),
                list.first().copied(),
                name,
                work["state"].clone(),
            ));
        }
    }
    for (_, listed, name, state) in states {
        assert_eq!(state, "work", "list {listed:?}, {name}");
    }
}

/// What an offer of a typed message is told in a session whose stored metadata this build does not decode, on a route
/// with no list and on one with a list. The row's forms are those of
/// `unknown_shape_tests::a_unit_that_is_told_by_no_known_key_is_of_an_unknown_shape`.
#[tokio::test]
async fn h678_a_typed_rule_offered_in_a_session_of_an_unknown_shape() {
    const RULE: &str = "Run the full test suite before every push to the release branch.";
    let core = r#"{"version":1,"boundary_id":"","frozen_units":[]}"#;
    let known = r#"{"initialized":true,"last_render_config":"cfg0","newest_live_ordinal":3}"#;
    let metas = [
        ("no row", None),
        ("a row this build reads", Some(known.to_owned())),
        (
            "once",
            Some(known.replace(r#""initialized":true"#, r#""once":true"#)),
        ),
        (
            "initialized 1",
            Some(known.replace(r#""initialized":true"#, r#""initialized":1"#)),
        ),
        (
            "a member more",
            Some(known.replace(
                r#""initialized":true"#,
                r#""initialized":true,"bootstrap_seed_fold_pending":1"#,
            )),
        ),
    ];
    let mut told = Vec::new();
    for list in [&[][..], &["vault"]] {
        for (name, meta) in &metas {
            let config = DaemonConfig {
                transient_tools: listed(list),
                ..capture_config()
            };
            let (handler, store, _dir, _project) = delivery_handler(config).await;
            if let Some(meta) = meta {
                let planted = store.with_fenced_conn_for_test(|tx| {
                    tx.execute(
                        "INSERT INTO cache_state (session_id, row_version, core_state, meta) VALUES ('s1', 1, ?1, ?2)",
                        [core, meta.as_str()],
                    )
                });
                assert_eq!(planted.unwrap(), 1);
            }
            let request = json!({
                "method": "memory.capture", "session_id": "s1", "model": "test/model",
                "messages": [{ "id": "m1", "role": "user", "text": RULE }],
            });
            let answer = body(
                handler
                    .handle_memory_capture(test_route(FIRST), &request)
                    .await,
            );
            let status = json!({ "method": "memory.capture.status", "session_id": "s1" });
            let waits = body(handler.handle_memory_capture_status(test_route(FIRST), &status));
            println!("list {list:?}, {name}: {answer}; status {waits}");
            told.push((
                list.first().copied(),
                *name,
                answer["state"].clone(),
                waits["pending"].clone(),
            ));
        }
    }
    for (listed, name, state, pending) in told {
        assert_eq!(
            (state, pending),
            (json!("accepted"), json!(1)),
            "list {listed:?}, {name}"
        );
    }
}
