//! Outside seat h545 (explore, fields): a prototype on the seat's own branch, not for landing as it stands.
//!
//! A claim of `memory.capture.next` may state its room, `room_bytes`: the bytes of a piece's system text and prompt
//! together that its caller can take in one call of its model. The piece is then cut to the room by the order that the
//! build has for its own bound of a prompt, and a source that does not fit alone waits with no dispatch and no failure
//! recorded for it.

use super::*;
use crate::memory_capture::CAPTURE_SYSTEM_PROMPT;

/// A message of exactly `bytes` bytes that no other `i` gives.
fn text(i: usize, bytes: usize) -> String {
    let mut text = format!("Rule {i} of the room test stands here.");
    while text.len() < bytes {
        text.push_str(" pad");
    }
    text.truncate(bytes);
    text
}

async fn offer(handler: &Handler, texts: &[String]) {
    let messages: Vec<Value> = (texts.iter().enumerate())
        .map(|(i, text)| json!({"id": format!("m{i}"), "role": "user", "text": text}))
        .collect();
    let capture = json!({"method":"memory.capture","session_id":"ses","model":"test/model","messages":messages});
    let offered = tool_body(handler.handle_memory_capture(test_route(7), &capture).await);
    assert_eq!(offered["state"], "accepted", "{offered}");
}

async fn next(handler: &Handler, room: Option<usize>) -> Value {
    let mut next =
        json!({"method":"memory.capture.next","session_id":"ses","model":"custom-native/model"});
    if let Some(room) = room {
        next["room_bytes"] = json!(room);
    }
    tool_body(
        handler
            .handle_native_capture_next(test_route(7), &next)
            .await,
    )
}

/// The texts of the messages of a piece, in its order.
fn texts_of(work: &Value) -> Vec<String> {
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    (prompt["messages"].as_array().unwrap().iter())
        .map(|message| message["text"].as_str().unwrap().to_owned())
        .collect()
}

/// Hands back an answer that holds no memory for any message of the piece, which settles its sources.
async fn answer(handler: &Handler, work: &Value) {
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let decisions: Vec<Value> = (prompt["messages"].as_array().unwrap().iter())
        .map(|message| json!({"message_id": message["id"], "memories": []}))
        .collect();
    let output = json!({"version": 1, "decisions": decisions}).to_string();
    let submit = json!({"method":"memory.capture.submit","session_id":"ses","lease":work["lease"],
        "model":work["model"],"output":output});
    let submitted = tool_body(
        handler
            .handle_native_capture_submit(test_route(7), &submit)
            .await,
    );
    assert_eq!(submitted["state"], "processed", "{submitted}");
}

fn bytes_of(work: &Value) -> usize {
    work["system"].as_str().unwrap().len() + work["prompt"].as_str().unwrap().len()
}

/// Twelve sources of 300 bytes and a room that leaves 2,048 bytes beside the system text, of which the sources of a
/// piece take at most half, 1,024. A message is rendered as `{"id":"…","role":"user","text":"…"}`, 33 bytes around its
/// id and its text, inside `{"existing_memories":[],"messages":[…]}`, 38 bytes: two of them take at most 843 bytes under
/// any id of 2 to 69 bytes, and three take at least 1,045. So every piece holds exactly two, and there are six pieces.
/// Rejects a cut that ignores the room (one piece of twelve), one that fills the room with sources and leaves the
/// stored rows none of it (five or six a piece), one that answers a room by handing the sources out one by one, one
/// that hands a source out twice or out of its order, and one that records a failure for a source that waited for the
/// next piece.
#[tokio::test]
async fn a_claim_that_states_its_room_is_handed_pieces_whose_sources_take_half_of_it() {
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    handler.bind_route(test_route(7), capture_binding(&project, "pi"));
    let texts: Vec<String> = (0..12).map(|i| text(i, 300)).collect();
    offer(&handler, &texts).await;
    let room = CAPTURE_SYSTEM_PROMPT.len() + 2048;
    let mut handed_out = Vec::new();
    let mut pieces = 0;
    loop {
        let work = next(&handler, Some(room)).await;
        if work["state"] != "work" {
            assert_eq!(work["state"], "ready", "{work}");
            break;
        }
        assert_eq!(work["system"], CAPTURE_SYSTEM_PROMPT);
        assert!(
            bytes_of(&work) <= room,
            "a piece of {} bytes",
            bytes_of(&work)
        );
        let held = texts_of(&work);
        assert_eq!(held.len(), 2, "a piece of {} sources", held.len());
        handed_out.extend(held);
        pieces += 1;
        answer(&handler, &work).await;
    }
    assert_eq!(handed_out, texts);
    assert_eq!(pieces, 6);
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!(
        (status.pending, status.failed, status.completed),
        (0, 0, 12)
    );
}

/// A source of 6,000 bytes between two of 300, and a room that leaves 2,048 bytes beside the system text: the large one
/// fits no piece of this caller. Rejects a cut that lets the large source hold back the one behind it, one that hands it
/// out over the room, and one that takes it for a source that can never be prepared, which would record a dispatch and
/// a counted failure for it. A claim that states no room is handed it, as before.
#[tokio::test]
async fn a_source_larger_than_the_room_waits_uncounted_and_the_ones_behind_it_have_their_turn() {
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    handler.bind_route(test_route(7), capture_binding(&project, "pi"));
    let texts = [text(0, 300), text(1, 6000), text(2, 300)];
    offer(&handler, &texts).await;
    let room = CAPTURE_SYSTEM_PROMPT.len() + 2048;
    let work = next(&handler, Some(room)).await;
    assert_eq!(work["state"], "work", "{work}");
    assert!(
        bytes_of(&work) <= room,
        "a piece of {} bytes",
        bytes_of(&work)
    );
    assert_eq!(texts_of(&work), [texts[0].clone(), texts[2].clone()]);
    answer(&handler, &work).await;

    let none = next(&handler, Some(room)).await;
    assert_eq!(none["state"], "pending", "{none}");
    let waits = store
        .pending_memory_captures(&capture_key(&project), "pi", now_ms())
        .unwrap();
    let of_the_large: Vec<_> = (waits.iter())
        .map(|job| (job.text.as_str(), job.attempts, job.failures))
        .collect();
    assert_eq!(of_the_large, [(texts[1].as_str(), 0, 0)]);
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.pending, status.failed, status.completed), (1, 0, 2));

    let work = next(&handler, None).await;
    assert_eq!(work["state"], "work", "{work}");
    assert_eq!(texts_of(&work), [texts[1].clone()]);
    answer(&handler, &work).await;
    let status = store.memory_capture_status(&capture_key(&project)).unwrap();
    assert_eq!((status.pending, status.failed, status.completed), (0, 0, 3));
}

/// A room is a count of bytes above 0. Rejects a claim that reads 0 as no room, which would hand a caller that can take
/// nothing the whole piece, and one that reads a room of another type as none.
#[tokio::test]
async fn a_room_of_zero_or_of_another_type_is_refused_ahead_of_any_lease() {
    let (handler, store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    handler.bind_route(test_route(7), capture_binding(&project, "pi"));
    offer(&handler, &[text(0, 300)]).await;
    for room in [json!(0), json!("16384"), json!(-1), json!(1.5), Value::Null] {
        let mut request = json!({"method":"memory.capture.next","session_id":"ses","model":"custom-native/model"});
        request["room_bytes"] = room.clone();
        let outcome = handler
            .handle_native_capture_next(test_route(7), &request)
            .await;
        assert!(
            matches!(outcome, PreparedOutcome::Error { ref code, .. } if code == "invalid_params"),
            "a room of {room} is answered {outcome:?}"
        );
    }
    let waits = store
        .pending_memory_captures(&capture_key(&project), "pi", now_ms())
        .unwrap();
    assert_eq!(waits.len(), 1);
    assert_eq!((waits[0].attempts, waits[0].failures), (0, 0));
}

/// One stored memory, then six sources of 300 bytes and a room that leaves 2,048 bytes beside the system text. The two
/// sources of a piece take at most 843 bytes of it, as the test above works out, so at least 1,205 are left for the one
/// stored row, a sentence of 38 bytes. Rejects a cut that gives the room to the sources first, which hands out five of
/// them, and one that drops the stored rows where it cuts the sources: a message that corrects the stored row could
/// then not name it.
#[tokio::test]
async fn a_piece_under_a_room_still_holds_the_stored_row_that_its_sources_are_compared_with() {
    let (handler, _store, _dir, project) =
        handler_with_store_and_kernel(Arc::default(), default_test_config()).await;
    handler.bind_route(test_route(7), capture_binding(&project, "pi"));
    const STATED: &str = "Rule 100 of the room test stands here.";
    let stored = text(100, 300);
    offer(&handler, std::slice::from_ref(&stored)).await;
    let work = next(&handler, None).await;
    assert_eq!(work["state"], "work", "{work}");
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let output = json!({"version": 1, "decisions": [{"message_id": prompt["messages"][0]["id"], "memories": [
        {"category": "PROJECT_RULES", "content": STATED, "quote": STATED, "speaker": "user", "lifetime": "lasting"}
    ]}]})
    .to_string();
    let submit = json!({"method":"memory.capture.submit","session_id":"ses","lease":work["lease"],
        "model":work["model"],"output":output});
    let submitted = tool_body(
        handler
            .handle_native_capture_submit(test_route(7), &submit)
            .await,
    );
    assert_eq!(submitted["state"], "processed", "{submitted}");

    let texts: Vec<String> = (0..6).map(|i| text(i, 300)).collect();
    offer(&handler, &texts).await;
    let room = CAPTURE_SYSTEM_PROMPT.len() + 2048;
    let work = next(&handler, Some(room)).await;
    assert_eq!(work["state"], "work", "{work}");
    assert!(
        bytes_of(&work) <= room,
        "a piece of {} bytes",
        bytes_of(&work)
    );
    assert_eq!(texts_of(&work), [texts[0].clone(), texts[1].clone()]);
    let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
    let rows: Vec<&str> = (prompt["existing_memories"].as_array().unwrap().iter())
        .map(|row| row["content"].as_str().unwrap())
        .collect();
    assert_eq!(rows.len(), 1, "{}", prompt["existing_memories"]);
    assert!(rows[0].contains(STATED), "{}", rows[0]);
}
