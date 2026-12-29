//! The outside seat h248's measurement: made-up texts that each hold a piece of one of the product's own frames,
//! brought in by the roads the daemon's handler serves, and what each surface hands on.
//!
//! `FRAME_TABLE_TEXTS` names the JSON file of the texts (`packages/e2e-tests/scripts/frame-table/texts.ts` writes it) and
//! `FRAME_TABLE_OUT` the file that takes one JSON line a text and road. Without both the test does nothing.
//!
//! Roads: `typed` (a user's message through capture, the extractor quoting the whole message as shown to it), `tool`
//! (the commit the memory tool sends), `note` (the note tool's write). Surfaces: the stored rows as `kernel.read`
//! serves them to the explicit search, the first message of a later session's request, the note tool's read, and
//! the request of the note's own session behind the write.

use super::*;

#[derive(serde::Deserialize)]
struct FrameText {
    id: String,
    text: String,
}

/// Every text part of a served response, in order.
fn texts_of(response: &Value) -> Vec<String> {
    let mut texts = Vec::new();
    for message in response["messages"].as_array().into_iter().flatten() {
        for part in message["content"].as_array().into_iter().flatten() {
            if let Some(text) = part["kind"]["text"].as_str() {
                texts.push(text.to_owned());
            }
        }
    }
    texts
}

/// The memory rows that the explicit search reads, whole.
async fn rows_of(handler: &Handler, channel: u16, session: &str, project: &Path) -> Vec<Value> {
    let request = kernel_route_fixtures::read_request(project, session, "explicit_search", None);
    let body = body(
        handler
            .dispatch_value_for_test(test_route(channel), request)
            .await,
    );
    body["rows"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|row| row["object"]["domain_id"] == "memory")
        .collect()
}

/// Queues `text` as a user's message and answers every capture request: each message is quoted whole, as the request
/// shows it, as a lasting statement of the user. Returns what the queue said and the messages as the requests showed
/// them.
async fn type_and_capture(handler: &Handler, text: &str) -> (Value, Vec<Value>) {
    let request = json!({
        "method": "memory.capture",
        "session_id": "s1",
        "model": "test/model",
        "messages": [{"id": "m1", "role": "user", "text": text}],
    });
    let accepted = match handler
        .handle_memory_capture(test_route(FIRST), &request)
        .await
    {
        PreparedOutcome::Error { code, message } => {
            return (json!({"error": code, "message": message}), Vec::new());
        }
        other => tool_body(other),
    };
    let mut shown = Vec::new();
    let next = json!({"method": "memory.capture.next", "session_id": "s1", "model": "custom-native/model"});
    for _ in 0..16 {
        let work = match handler
            .handle_native_capture_next(test_route(FIRST), &next)
            .await
        {
            PreparedOutcome::Error { code, message } => {
                shown.push(json!({"error": code, "message": message}));
                break;
            }
            other => tool_body(other),
        };
        if work["state"] != "work" {
            break;
        }
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let output = if work["system"] == memory_capture::STATEMENT_READING_SYSTEM_PROMPT {
            json!({"statements": []}).to_string()
        } else {
            let decisions: Vec<Value> = prompt["messages"]
                .as_array()
                .unwrap()
                .iter()
                .map(|message| {
                    shown.push(message.clone());
                    let quote = message["text"].as_str().unwrap();
                    json!({"message_id": message["id"], "memories": [{
                        "category": "PROJECT_RULES",
                        "content": format!("A project fact: {quote}"),
                        "quote": quote,
                        "speaker": "user",
                        "lifetime": "lasting",
                    }]})
                })
                .collect();
            json!({"version": 1, "decisions": decisions}).to_string()
        };
        let submission = json!({
            "method": "memory.capture.submit",
            "session_id": "s1",
            "lease": work["lease"],
            "model": work["model"],
            "output": output,
        });
        match handler
            .handle_native_capture_submit(test_route(FIRST), &submission)
            .await
        {
            PreparedOutcome::Error { code, message } => {
                shown.push(json!({"error": code, "message": message}));
                break;
            }
            other => {
                let state = tool_body(other);
                if state["state"] != "processed" {
                    shown.push(json!({"submit": state}));
                }
            }
        }
    }
    (accepted, shown)
}

/// The commit that the memory tool sends for a `create`.
async fn tool_write(handler: &Handler, project: &Path, id: &str, text: &str) -> Value {
    let operations = vec![json!({"op": "insert_decision", "spec": {
        "decision_id": format!("dec-{id}"),
        "object_id": format!("mem_{:0>32}", id.trim_start_matches('t')),
        "domain_id": "memory",
        "decision_kind": "PROJECT_RULES",
        "payload": {"summary": text, "rationale": ""},
        "source_id": "eidnara_memory",
        "source_revision": 1,
    }})];
    let request =
        kernel_route_fixtures::commit_request(project, "s1", "agent-write", operations, Vec::new());
    match handler
        .dispatch_value_for_test(test_route(FIRST), request)
        .await
    {
        PreparedOutcome::Error { code, message } => json!({"error": code, "message": message}),
        other => tool_body(other)["state"].clone(),
    }
}

fn facade_text(outcome: PreparedOutcome) -> Value {
    match outcome {
        PreparedOutcome::Error { code, message } => json!({"error": code, "message": message}),
        other => {
            let body = tool_body(other);
            json!({"text": body["content"][0]["text"], "is_error": body["isError"]})
        }
    }
}

#[tokio::test]
async fn frame_table() {
    let (Ok(texts), Ok(out)) = (
        std::env::var("FRAME_TABLE_TEXTS"),
        std::env::var("FRAME_TABLE_OUT"),
    ) else {
        return;
    };
    let texts: Vec<FrameText> =
        serde_json::from_str(&std::fs::read_to_string(texts).unwrap()).unwrap();
    let mut lines = String::new();
    for FrameText { id, text } in &texts {
        // Typed: a user's message through capture, then a later session.
        let (handler, _store, _dir, project) = delivery_handler(capture_config()).await;
        let (accepted, shown) = type_and_capture(&handler, text).await;
        let rows = rows_of(&handler, SECOND, "s2", &project).await;
        let later = texts_of(&serve(&handler, THIRD, "s3").await);
        lines.push_str(&json!({"id": id, "road": "typed", "accepted": accepted, "shown": shown, "rows": rows, "later": later}).to_string());
        lines.push('\n');

        // Tool: the memory tool's commit, then a later session.
        let (handler, _store, _dir, project) = delivery_handler(capture_config()).await;
        let written = tool_write(&handler, &project, id, text).await;
        let rows = rows_of(&handler, SECOND, "s2", &project).await;
        let later = texts_of(&serve(&handler, THIRD, "s3").await);
        lines.push_str(
            &json!({"id": id, "road": "tool", "accepted": written, "rows": rows, "later": later})
                .to_string(),
        );
        lines.push('\n');

        // Note: the note tool's write in a session, its read, and the session's next request.
        let (handler, _store, _dir, _project) = delivery_handler(capture_config()).await;
        serve(&handler, FIRST, "s1").await;
        let written = facade_text(
            call_facade_on_channel(
                &handler,
                FIRST,
                "eidnara_note",
                json!({"action": "write", "content": text}),
            )
            .await,
        );
        let read = facade_text(
            call_facade_on_channel(&handler, FIRST, "eidnara_note", json!({"action": "read"}))
                .await,
        );
        let next = texts_of(&serve(&handler, FIRST, "s1").await);
        lines.push_str(
            &json!({"id": id, "road": "note", "accepted": written, "read": read, "later": next})
                .to_string(),
        );
        lines.push('\n');
    }
    std::fs::write(out, lines).unwrap();
}
