// Outside seat h678 (attack, review). The seam of #2813 (each output of one OpenCode message stays under its own tag behind
// a dropped call) with #2739 (an agent's drop of an answer to the question tool is refused): one message of OpenCode's with
// a text, a read, the question with the person's typed answer, and a second read. #2813's test holds three reads, and
// #2739's tests hold each call in a message of its own.
use super::*;

fn say(id: &str) -> Value {
    json!({ "id": id, "type": "text", "text": format!("words of {id}") })
}

fn read(id: &str) -> Value {
    json!({ "id": id, "type": "tool", "callID": id, "tool": "read", "state": {
        "status": "completed", "title": "", "metadata": {}, "input": { "path": id },
        "output": format!("words of {id}"), "time": { "start": 2, "end": 3 } } })
}

const ANSWER: &str = "User has answered your questions: \"What comes before a merge?\"=\"Rebase onto wallaby-1013.\". You can now continue with the user's answers in mind.";

fn asked(id: &str) -> Value {
    json!({ "id": id, "type": "tool", "callID": id, "tool": "question", "sessionID": "ses", "messageID": "old", "state": {
        "status": "completed", "title": "", "input": { "questions": [{ "question": "What comes before a merge?", "header": "Merge", "options": [{ "label": "Squash", "description": "one commit" }] }] },
        "metadata": { "answers": [["Rebase onto wallaby-1013."]] },
        "output": ANSWER, "time": { "start": 2, "end": 3 } } })
}

fn row(id: &str, role: &str, parts: Value) -> Value {
    json!({ "parts": parts, "info": {
        "id": id, "sessionID": "ses", "role": role, "time": { "created": 1, "completed": 4 } } })
}

/// What the old message is served with: for each part its shown number, its id and its text.
async fn shown(handler: &Handler, body: &Value, config: &str) -> Vec<(i64, String, String)> {
    let mut body = body.clone();
    body["render_config"] = json!(config);
    let served = call_transform_request(handler, body).await;
    let served = served["native_messages"].as_array().unwrap();
    let old = served.iter().find(|row| row["info"]["id"] == "old");
    let parts = old.map_or(&[][..], |row| row["parts"].as_array().unwrap());
    parts
        .iter()
        .map(|part| {
            let text = match part["type"] == "tool" {
                true => &part["state"]["output"],
                false => &part["text"],
            };
            let text = text.as_str().unwrap_or_default();
            let id = part["id"].as_str().unwrap_or_default();
            let number = text
                .strip_prefix('§')
                .and_then(|rest| rest.split_once("§ "));
            let (number, words) = number.unwrap_or(("0", text));
            (
                number.parse().unwrap(),
                id.to_string(),
                words.chars().take(48).collect(),
            )
        })
        .collect()
}

async fn drop_of(handler: &Handler, drop: &str) -> Value {
    let drop = json!({ "method": "agent_drops.append", "session_id": "ses", "drop": drop,
        "command_id": format!("drop-{drop}") });
    tool_body(handler.handle_agent_drops_value(test_route(7), drop).await)
}

fn body_of(parts: Value) -> Value {
    let mut rows = vec![row("old", "assistant", parts)];
    rows.extend((1..=22).map(|n| {
        let text = json!([{ "type": "text", "text": format!("text {n}") }]);
        row(&format!("m{n}"), "user", text)
    }));
    let mut body = request(Vec::new());
    body["serializer_profile"] = json!("opencode-aisdk");
    body["tool_present"] = json!(true);
    body["native_messages"] = json!(rows);
    body
}

/// The agent drops a range that runs over the answer. Each read leaves, the answer stays in its place under its own number
/// and with its own id, and the queue is empty.
#[tokio::test(flavor = "current_thread")]
async fn h678_a_range_over_an_answer_in_one_message_of_opencodes() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) = handler_with_store(producer, default_test_config());
    let body = body_of(json!([
        say("ahead"),
        read("first"),
        asked("asked"),
        read("third")
    ]));
    shown(&handler, &body, "cfg0").await;
    let all = shown(&handler, &body, "cfg0").await;
    println!("all: {all:#?}");
    for tag in store.load_tags_for_session("ses").unwrap().iter().take(6) {
        println!("tag {} -> {} ({})", tag.tag_number, tag.block_id, tag.kind);
    }
    println!("queued: {}", drop_of(&handler, "2-4").await);
    let behind = shown(&handler, &body, "cfg1").await;
    println!("behind the range: {behind:#?}");
    println!(
        "pending: {:?}",
        store.load_pending_agent_drops("ses").unwrap().len()
    );
    let again = shown(&handler, &body, "cfg2").await;
    println!("one pass on: {again:#?}");
    assert!(
        behind
            .iter()
            .any(|(_, id, words)| id == "asked" && words.starts_with("User has answered")),
        "{behind:?}"
    );
    assert_eq!(
        behind
            .iter()
            .filter(|(_, id, _)| id == "first" || id == "third")
            .count(),
        0,
        "{behind:?}"
    );
    let number_of = |parts: &[(i64, String, String)], id: &str| {
        parts.iter().find(|part| part.1 == id).map(|part| part.0)
    };
    assert_eq!(number_of(&behind, "asked"), number_of(&all, "asked"));
    assert_eq!(number_of(&behind, "ahead"), number_of(&all, "ahead"));
    assert!(store.load_pending_agent_drops("ses").unwrap().is_empty());
}

/// The answer named alone, then the read ahead of it, then the read behind it.
#[tokio::test(flavor = "current_thread")]
async fn h678_the_answer_named_alone_and_then_its_neighbours() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) = handler_with_store(producer, default_test_config());
    let body = body_of(json!([
        say("ahead"),
        read("first"),
        say("between"),
        asked("asked"),
        read("third"),
        say("last")
    ]));
    shown(&handler, &body, "cfg0").await;
    let all = shown(&handler, &body, "cfg0").await;
    println!("all: {all:#?}");
    let number_of = |parts: &[(i64, String, String)], id: &str| {
        parts
            .iter()
            .find(|part| part.1 == id)
            .map(|part| part.0)
            .unwrap()
    };
    let answer = number_of(&all, "asked");
    println!(
        "queued the answer: {}",
        drop_of(&handler, &answer.to_string()).await
    );
    let behind_answer = shown(&handler, &body, "cfg1").await;
    println!("behind the answer's drop: {behind_answer:#?}");
    println!(
        "pending: {:?}",
        store.load_pending_agent_drops("ses").unwrap().len()
    );
    println!(
        "queued the first: {}",
        drop_of(&handler, &number_of(&all, "first").to_string()).await
    );
    let behind_first = shown(&handler, &body, "cfg2").await;
    println!("behind the first: {behind_first:#?}");
    println!(
        "queued the third: {}",
        drop_of(&handler, &number_of(&behind_first, "third").to_string()).await
    );
    let behind_third = shown(&handler, &body, "cfg3").await;
    println!("behind the third: {behind_third:#?}");
    for (name, parts) in [
        ("answer", &behind_answer),
        ("first", &behind_first),
        ("third", &behind_third),
    ] {
        assert!(
            parts.iter().any(|(number, id, words)| id == "asked"
                && *number == answer
                && words.starts_with("User has answered")),
            "{name}: {parts:?}"
        );
    }
    assert_eq!(
        behind_third
            .iter()
            .map(|part| part.1.as_str())
            .collect::<Vec<_>>(),
        ["ahead", "between", "asked", "last"]
    );
    assert!(store.load_pending_agent_drops("ses").unwrap().is_empty());
}

/// The seam of #2746 with a drop that was applied while the session had the tool: the person then turns `eidnara_reduce`
/// off in OpenCode's configuration, and the plugin reports the tool absent. The README: "Eidnara then summarizes as
/// before, and neither the tool nor its tags stand in a request."
#[tokio::test(flavor = "current_thread")]
async fn h678_a_drop_applied_with_the_tool_and_the_tool_then_taken_away() {
    let producer = Arc::new(ProducerState::default());
    let (handler, store, _dir, _project) = handler_with_store(producer, default_test_config());
    let messages = (1..=25u64)
        .map(|ordinal| {
            let mid = format!("m{ordinal}");
            let text = format!("output {ordinal}");
            let role = if ordinal <= 3 { "assistant" } else { "user" };
            wire_with_role(&mid, ordinal, role, &text)
        })
        .collect::<Vec<_>>();
    let mut transform_request = request(messages);
    transform_request["serializer_profile"] = json!("opencode-aisdk");
    transform_request["tool_present"] = json!(true);
    call_transform_request(&handler, transform_request.clone()).await;
    let tagged = call_transform_request(&handler, transform_request.clone()).await;
    let tagged = serde_json::to_string(&tagged["native_messages"]).unwrap();
    assert!(tagged.contains("§1§ output 1"), "{tagged}");
    println!("queued: {}", drop_of(&handler, "1-2").await);
    transform_request["render_config"] = json!("cfg1");
    let drained = call_transform_request(&handler, transform_request.clone()).await;
    let drained = serde_json::to_string(&drained["native_messages"]).unwrap();
    println!(
        "with the tool, behind the drop: {}",
        &drained[..drained.len().min(420)]
    );
    assert!(drained.contains("[dropped §1§]"), "{drained}");
    assert!(store.load_pending_agent_drops("ses").unwrap().is_empty());
    let mut told = Vec::new();
    for config in ["cfg1", "cfg2", "cfg3"] {
        transform_request["tool_present"] = json!(false);
        transform_request["render_config"] = json!(config);
        let served = call_transform_request(&handler, transform_request.clone()).await;
        let action = served["action"].clone();
        let served = serde_json::to_string(&served["native_messages"]).unwrap();
        let tags = served.matches('§').count();
        println!(
            "without the tool, {config}: action {action}, {tags} section signs: {}",
            &served[..served.len().min(420)]
        );
        told.push((config, tags));
    }
    for (config, tags) in told {
        assert_eq!(tags, 0, "{config}");
    }
}
