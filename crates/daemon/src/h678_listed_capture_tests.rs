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
