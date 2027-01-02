//! Provider codec adapters and sidecar metadata.

pub mod opencode;
pub(crate) mod pi;
pub mod sidecar;

mod json;

use std::borrow::Cow;

use crate::healing::SerializerProfile;
use crate::transient::TransientTools;

pub use opencode::MessageV2Json;
#[cfg(test)]
pub(crate) use opencode::{decode_opencode, encode_opencode, encode_opencode_with_session};
pub use sidecar::{DecodeSidecar, DecodedHarnessMessages, ExtractedBoundary};

/// The end of a path to which a harness saves a long result: OpenCode below its data directory, and Pi, for a shell, a
/// server's tool or a script, in the temporary directory.
pub(crate) const SAVED_RESULT: &str = r"/opencode/tool-output/tool_[0-9A-Za-z]+|/pi-(?:bash|powershell|mcp|codemode)-[0-9a-f]{16}\.[0-9a-z]+";

/// The words with which a harness names such a file in the result itself, as Pi's `[... Full output: <path>]` and OpenCode's
/// `Full output saved to: <path>`.
pub(crate) const SAVED_NOTICE: &str =
    r"[Ff]ull (?:output|content)(?::| saved to:?) (?<path>/[^\n]*)";

/// Whether `row`, a native row of the window of `profile`, is a summary that the harness made itself.
pub(crate) fn is_harness_summary(profile: SerializerProfile, row: &serde_json::Value) -> bool {
    match profile {
        SerializerProfile::Pi => pi::is_own_summary(row),
        SerializerProfile::OpencodeAiSdk => opencode::is_own_summary(row),
        SerializerProfile::OwnedLlmRunner
        | SerializerProfile::OwnedModelExecution
        | SerializerProfile::ClaudeCodeAnthropic => false,
    }
}

/// The id of `row`, a native row of the window of `profile`, as its codec gives it to the message, whatever other members
/// the row holds.
pub(crate) fn native_id<'r>(
    profile: SerializerProfile,
    row: &'r serde_json::Value,
    tools: &TransientTools,
) -> Option<Cow<'r, str>> {
    match profile {
        SerializerProfile::Pi => pi::row_id(row).map(Cow::Borrowed),
        _ => Some(opencode::message_key(row, tools)),
    }
}

/// The bytes a native window's CK derivation may allocate, its derived CK included, charged
/// to the pass before the derivation runs. `crates/daemon/tests/derivation_charge.rs` measures
/// the derivation's heap peak over text-, tool-, extras-, and structure-heavy windows of both
/// codecs and holds it under this bound.
///
/// The bound is linear in what the codecs copy: every native byte at most
/// [`DERIVATION_BYTES_PER_NATIVE_BYTE`] times (a reasoning signature is copied out of its
/// metadata, which is copied whole), a fixed cost per message and per block-producing element
/// (an OpenCode part or attachment, a Pi content block), and each message and tool-call id once
/// per copy the decoders keep of it.
///
/// The decoders clone values inside elements, so the native bytes of an element count each of
/// its objects as `retained_size::value_heap_bytes_leaf_floored` does.
pub fn derivation_charge(native: &[std::sync::Arc<serde_json::Value>]) -> usize {
    native
        .iter()
        .map(|message| {
            let elements = element_count(message);
            native_bytes(message)
                .saturating_mul(DERIVATION_BYTES_PER_NATIVE_BYTE)
                .saturating_add(DERIVATION_BYTES_PER_MESSAGE)
                .saturating_add(id_bytes(message).saturating_mul(DERIVATION_ID_COPIES))
                .saturating_add(elements.saturating_mul(DERIVATION_BYTES_PER_ELEMENT))
        })
        .fold(0usize, usize::saturating_add)
}

fn native_bytes(message: &serde_json::Value) -> usize {
    use crate::retained_size::{
        value_heap_bytes, value_heap_bytes_by, value_heap_bytes_leaf_floored,
    };
    let elements = |value: &serde_json::Value| {
        value_heap_bytes_by(value, |_, element| value_heap_bytes_leaf_floored(element))
    };
    let heap = value_heap_bytes_by(message, |key, field| match key {
        Some("parts") => elements(field),
        Some("message") => value_heap_bytes_by(field, |key, field| match key {
            Some("content") => elements(field),
            _ => value_heap_bytes(field),
        }),
        _ => value_heap_bytes(field),
    });
    std::mem::size_of::<serde_json::Value>().saturating_add(heap)
}

/// Copies of a native byte in the derived CK and the decode's transient values.
pub const DERIVATION_BYTES_PER_NATIVE_BYTE: usize = 2;
/// The fixed derived bytes of one message: its envelope, a hash id, and fixed summary text.
pub const DERIVATION_BYTES_PER_MESSAGE: usize = 2048;
/// The fixed derived bytes of one block-producing element: its block, opaque source, and ids.
pub const DERIVATION_BYTES_PER_ELEMENT: usize = 3072;
/// Copies the decoders keep of an id: a message's mid, harness id, and decode keys, or a tool
/// call's call, result, and native ids.
pub const DERIVATION_ID_COPIES: usize = 5;

/// OpenCode parts and their tool attachments, and Pi content blocks, of one native message.
fn element_count(message: &serde_json::Value) -> usize {
    let len = |value: Option<&serde_json::Value>| {
        value
            .and_then(serde_json::Value::as_array)
            .map_or(0, Vec::len)
    };
    let parts = message.get("parts").and_then(serde_json::Value::as_array);
    let attachments: usize = parts
        .into_iter()
        .flatten()
        .map(|part| {
            len(part.get("attachments"))
                + len(part.get("state").and_then(|state| state.get("attachments")))
        })
        .sum();
    parts.map_or(0, Vec::len)
        + attachments
        + len(message
            .get("message")
            .and_then(|message| message.get("content")))
}

/// The bytes of a message's ids, which the decoders copy several times: the message's own `id`
/// and `info.id`, a Pi tool result's `toolCallId`, and every `id`, `callID`, `callId`, and
/// `toolCallId` of the message's OpenCode parts and Pi content blocks.
///
/// A tool part or tool call name counts as an ID because `json::synth_tool_id` embeds the name
/// in the synthesized ID.
fn id_bytes(message: &serde_json::Value) -> usize {
    use serde_json::Value;
    let len = |value: Option<&Value>| value.and_then(Value::as_str).map_or(0, str::len);
    let element_ids = |element: &Value| -> usize {
        let names: &[&str] = match element.get("type").and_then(Value::as_str) {
            Some("tool" | "toolCall") => &["tool", "toolName", "name"],
            _ => &[],
        };
        ["id", "callID", "callId", "toolCallId"]
            .iter()
            .chain(names)
            .map(|key| len(element.get(*key)))
            .sum()
    };
    let pi_message = message.get("message");
    let elements: usize = [
        message.get("parts"),
        pi_message.and_then(|message| message.get("content")),
    ]
    .into_iter()
    .flatten()
    .filter_map(Value::as_array)
    .flatten()
    .map(element_ids)
    .sum();
    len(message.get("id"))
        + len(message.get("info").and_then(|info| info.get("id")))
        + len(pi_message.and_then(|message| message.get("toolCallId")))
        + elements
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::Arc;

    use serde::Deserialize;
    use serde_json::{Value, json};

    use crate::injection::build_synthetic_todo_pair;
    use crate::wire::{BlockKind, IngressMessage, WireBlock, WireMessage};

    use super::pi::{decode_pi_rows, encode_pi_rows, retained_rows_of};
    use super::{decode_opencode, encode_opencode, encode_opencode_with_session};

    #[derive(Deserialize)]
    struct OpenCodeGolden {
        coverage: Vec<String>,
        #[serde(default)]
        missing_capture_classes: Vec<String>,
        cases: Vec<OpenCodeCase>,
    }

    #[derive(Deserialize)]
    struct OpenCodeCase {
        messages: Vec<Value>,
    }

    #[derive(Deserialize)]
    struct PiGolden {
        coverage: Vec<String>,
        #[serde(default)]
        missing_capture_classes: Vec<String>,
        cases: Vec<PiCase>,
    }

    #[derive(Deserialize)]
    struct PiCase {
        rows: Vec<Value>,
    }

    #[test]
    fn opencode_golden_round_trips_wire_projected_parts_and_is_deterministic() {
        let golden: OpenCodeGolden =
            serde_json::from_str(include_str!("../../testdata/codec/opencode-golden.json"))
                .unwrap();
        assert_coverage_or_recorded_missing(
            &golden.coverage,
            &golden.missing_capture_classes,
            &[
                "text",
                "ignored_text",
                "empty_text",
                "reasoning_signature",
                "tool_completed",
                "tool_error",
                "file",
                "step_start",
                "compaction",
                "subtask",
                "step_finish",
                "patch",
            ],
        );

        for case in golden.cases {
            let decoded = decode_opencode(&case.messages);
            let decoded_again = decode_opencode(&case.messages);
            assert_eq!(decoded, decoded_again);
            assert!(decoded.boundary.is_some());

            let messages: Vec<_> = decoded.messages.iter().map(|msg| msg.ck.clone()).collect();
            let encoded = encode_opencode(&messages, &decoded.sidecar, None);
            let encoded_again = encode_opencode(&messages, &decoded.sidecar, None);
            assert_eq!(encoded, encoded_again);
            assert_eq!(encoded, strip_opencode_compaction(case.messages));
        }
    }

    #[test]
    fn serve_native_golden_preserves_ingress_and_pins_synthetic_shapes() {
        #[derive(Deserialize)]
        struct ServeNativeGolden {
            session_id: String,
            messages: Vec<Value>,
            m0: Value,
            m1: Value,
            synthetic_todo: Value,
        }

        let golden: ServeNativeGolden = serde_json::from_str(include_str!(
            "../../testdata/codec/serve-native-golden.json"
        ))
        .unwrap();
        let decoded = decode_opencode(&golden.messages);
        let todo = build_synthetic_todo_pair(
            r#"[{"content":"Ship it","status":"in_progress","priority":"high"}]"#,
        )
        .unwrap();
        let mut output = vec![
            WireMessage::synthetic_user_text("<session-history>\nP1\n</session-history>"),
            WireMessage::synthetic_user_text("session delta"),
            todo.assistant_msg,
            todo.tool_msg,
        ];
        output.extend(decoded.messages.iter().map(|message| message.ck.clone()));

        let encoded =
            encode_opencode_with_session(&output, &decoded.sidecar, Some(&golden.session_id), None);
        assert_eq!(encoded[0], golden.m0);
        assert_eq!(encoded[1], golden.m1);
        assert_eq!(encoded[2], golden.synthetic_todo);
        assert_eq!(&encoded[3..], golden.messages.as_slice());
    }

    /// A plugin behind Eidnara can take out a message without an id or a creation time, and one that
    /// keeps messages by their ids has to find each of the daemon's own under the same one in each pass.
    #[test]
    fn each_message_of_the_daemons_own_has_an_id_of_its_content_and_a_creation_time() {
        let stored = json!({
            "info": { "id": "msg_stored", "role": "user", "time": { "created": 1772558878300_u64 } },
            "parts": [{ "type": "text", "text": "a stored prompt" }]
        });
        let decoded = decode_opencode(std::slice::from_ref(&stored));
        let mut cut = decoded.messages[0].ck.clone();
        *cut.content_mut() = vec![WireBlock::bare(BlockKind::Text { text: "cut".into() })];
        let encode = |summary: Option<&str>, session_id: &str| {
            let todo = build_synthetic_todo_pair(
                r#"[{"content":"Ship it","status":"in_progress","priority":"high"}]"#,
            )
            .unwrap();
            let mut output = Vec::from_iter(summary.map(WireMessage::synthetic_user_text));
            output.extend([
                WireMessage::synthetic_user_text("the changes since"),
                WireMessage::synthetic_user_text("the changes since"),
                WireMessage::synthetic_user_text("the changes since"),
                decoded.messages[0].ck.clone(),
                todo.assistant_msg,
                todo.tool_msg,
            ]);
            encode_opencode_with_session(&output, &decoded.sidecar, Some(session_id), None)
        };
        let ids = |answer: &[Value]| -> Vec<String> {
            let id = |message: &Value| message["info"]["id"].as_str().unwrap().to_owned();
            answer.iter().map(id).collect()
        };

        let answer = encode(Some("a summary"), "ses_one");
        assert_eq!(answer.len(), 6);
        assert_eq!(
            answer[4], stored,
            "a stored message keeps its own id and time"
        );
        for own in [0, 1, 2, 3, 5] {
            let info = &answer[own]["info"];
            assert!(
                info["id"].as_str().unwrap().starts_with("eidnara_"),
                "{info}"
            );
            assert_eq!(info["time"], json!({ "created": 0 }), "{info}");
        }
        let served = encode_opencode_with_session(&[cut], &decoded.sidecar, Some("ses_one"), None);
        assert_eq!(served[0]["parts"][0]["text"], "cut");
        assert_eq!(
            served[0]["info"], stored["info"],
            "nor does one that the daemon cut lose them"
        );
        let first = ids(&answer);
        assert_eq!(first.iter().collect::<BTreeSet<_>>().len(), 6, "{first:?}");
        assert_eq!(encode(Some("a summary"), "ses_one"), answer);
        assert_eq!(ids(&encode(Some("a summary"), "ses_two")), first);

        let other = ids(&encode(Some("another summary"), "ses_one"));
        assert_ne!(other[0], first[0]);
        assert_eq!(other[1..], first[1..]);

        assert_eq!(
            ids(&encode(None, "ses_one")),
            first[1..],
            "no id is of the place"
        );
        let repeats = [2, 3].map(|number| format!("{}:{number}", first[1]));
        assert_eq!(first[2..4], repeats, "the second and the third of three");
    }

    /// The encoder takes an answer of 48 messages or more in parts where there are two cores, and the
    /// equal messages stand in different ones.
    #[test]
    fn a_repeat_is_counted_over_the_whole_answer_and_by_every_part_of_the_message() {
        let of_two_parts = |second: &str| {
            let mut message = WireMessage::synthetic_user_text("");
            *message.content_mut() = ["the same", second]
                .map(|text| WireBlock::bare(BlockKind::Text { text: text.into() }))
                .into();
            message
        };
        let rows = Vec::from_iter((0..48).map(|row| {
            json!({ "info": { "id": format!("msg_{row}"), "role": "user" },
                "parts": [{ "type": "text", "text": "a stored prompt" }] })
        }));
        let decoded = decode_opencode(&rows);
        let ids = |output: &[WireMessage]| {
            let answer = encode_opencode_with_session(output, &decoded.sidecar, Some("ses"), None);
            Vec::from_iter(
                answer
                    .into_iter()
                    .map(|message| message["info"]["id"].clone()),
            )
        };
        let [one, other] = ["one", "other"].map(|second| ids(&[of_two_parts(second)]).remove(0));
        assert_ne!(one, other);

        let mut output = vec![of_two_parts("one"), of_two_parts("other")];
        output.extend(decoded.messages.iter().map(|message| message.ck.clone()));
        output.push(of_two_parts("one"));
        let answer = ids(&output);
        let again = json!(format!("{}:2", one.as_str().unwrap()));
        assert_eq!(
            [&answer[0], &answer[1], &answer[50]],
            [&one, &other, &again]
        );
    }

    #[test]
    fn fresh_boundary_prefix_does_not_borrow_persisted_synthetic_meta() {
        let session_id = "ses_persisted_synthetic";
        let persisted_nudge = json!({
            "info": {
                "id": "msg_persisted_nudge",
                "sessionID": session_id,
                "role": "user"
            },
            "parts": [{
                "type": "text",
                "text": "Persisted channel-2 nudge",
                "synthetic": true
            }]
        });
        let input = vec![
            json!({
                "info": { "id": "msg_boundary", "sessionID": session_id, "role": "user" },
                "parts": [
                    { "type": "text", "text": "covered" },
                    { "type": "compaction", "auto": true }
                ]
            }),
            persisted_nudge.clone(),
            json!({
                "info": { "id": "msg_tail", "sessionID": session_id, "role": "assistant" },
                "parts": [{ "type": "text", "text": "tail" }]
            }),
        ];
        let decoded = decode_opencode(&input);
        assert!(decoded.boundary.is_some());
        let mut output = vec![
            WireMessage::synthetic_user_text("<session-history>m0</session-history>"),
            WireMessage::synthetic_user_text("m1"),
        ];
        output.extend(decoded.messages.iter().map(|message| message.ck.clone()));

        let encoded =
            encode_opencode_with_session(&output, &decoded.sidecar, Some(session_id), None);
        let m0 = &encoded[0];
        assert_eq!(m0["info"]["role"], "user");
        assert_eq!(m0["info"]["sessionID"], session_id);
        assert!(
            m0["parts"]
                .as_array()
                .is_some_and(|parts| parts.iter().all(|part| part["synthetic"] == true))
        );
        assert_ne!(m0["info"]["id"], "msg_persisted_nudge");
        assert_eq!(encoded[3], persisted_nudge);
    }

    #[test]
    fn pi_golden_round_trips_every_row_and_is_deterministic() {
        let golden: PiGolden =
            serde_json::from_str(include_str!("../../testdata/codec/pi-golden.json")).unwrap();
        assert_coverage_or_recorded_missing(
            &golden.coverage,
            &golden.missing_capture_classes,
            &[
                "text_signature",
                "thinking_signature",
                "redacted_thinking",
                "image",
                "tool_call_split_pipe",
                "thought_signature",
                "tool_result",
                "tool_result_details",
                "custom_message",
                "compaction",
                "branch_summary",
                "bash_execution",
                "aborted_assistant",
            ],
        );

        for case in golden.cases {
            let rows: Vec<_> = case.rows.iter().cloned().map(std::sync::Arc::new).collect();
            let decoded = decode_pi_rows(&rows).expect("golden rows use the closed role set");
            let decoded_again = decode_pi_rows(&rows).unwrap();
            assert_eq!(decoded, decoded_again);

            let messages: Vec<_> = decoded.messages.iter().map(|msg| msg.ck.clone()).collect();
            let encoded = encode_pi_rows(&messages, &retained_rows_of(&decoded), &[]);
            let encoded_again = encode_pi_rows(&messages, &retained_rows_of(&decoded), &[]);
            assert_eq!(encoded, encoded_again);
            assert_eq!(encoded, rows);
        }
    }

    #[test]
    fn codec_conformance_removes_leading_native_blocks_without_reindex_drift() {
        let opencode_raw = vec![json!({
            "info": { "id": "msg-tools", "role": "assistant" },
            "parts": [
                {
                    "type": "tool",
                    "callID": "call-a",
                    "tool": "first",
                    "state": { "status": "pending", "input": {} }
                },
                { "type": "text", "text": "survivor" }
            ]
        })];
        let opencode_decoded = decode_opencode(&opencode_raw);
        let mut opencode_message = opencode_decoded.messages[0].ck.clone();
        opencode_message.content_mut().remove(0);
        assert_eq!(
            encode_opencode(&[opencode_message], &opencode_decoded.sidecar, None,)[0]["parts"],
            json!([{ "type": "text", "text": "survivor" }])
        );

        let pi_raw = vec![std::sync::Arc::new(json!({ "id": "a1b2c3d4", "message": {
            "role": "assistant",
            "content": [
                { "type": "toolCall", "id": "call-a", "name": "first", "arguments": {} },
                { "type": "text", "text": "survivor" }
            ],
            "timestamp": 1
        } }))];
        let pi_decoded = decode_pi_rows(&pi_raw).unwrap();
        let mut pi_message = pi_decoded.messages[0].ck.clone();
        pi_message.content_mut().remove(0);
        assert_eq!(
            encode_pi_rows(&[pi_message], &retained_rows_of(&pi_decoded), &[])[0]["message"]["content"],
            json!([{ "type": "text", "text": "survivor" }])
        );
    }

    fn assert_coverage_or_recorded_missing(
        actual: &[String],
        recorded_missing: &[String],
        required: &[&str],
    ) {
        let actual: BTreeSet<&str> = actual.iter().map(String::as_str).collect();
        let recorded_missing: BTreeSet<&str> =
            recorded_missing.iter().map(String::as_str).collect();
        let unresolved: Vec<&str> = required
            .iter()
            .copied()
            .filter(|item| !actual.contains(item) && !recorded_missing.contains(item))
            .collect();
        assert!(
            unresolved.is_empty(),
            "codec golden neither covers nor records missing classes: {unresolved:?}"
        );
    }

    /// A text part or row the adapter says nobody typed carries the mark on its decoded block, and
    /// the first text block of a Pi row that names a typed line carries the line's length. The
    /// block keeps the bytes and the hash it has without them. A block decoded from JSON carries
    /// neither.
    #[test]
    fn a_block_nobody_typed_is_marked_and_keeps_its_bytes_and_hash() {
        let opencode = |rows: &[Arc<Value>]| {
            super::opencode::derive_opencode_window(rows, crate::transient::TransientTools::none())
                .unwrap()
        };
        let pi = |rows: &[Arc<Value>]| super::pi::derive_pi_window(rows).unwrap();
        let parts = |parts: Value| json!({ "info": { "id": "m", "role": "user" }, "parts": parts });
        let said = json!({ "type": "text", "text": "said" });
        let set = json!({ "type": "text", "text": "set" });
        let synthetic = json!({ "type": "text", "text": "set", "synthetic": true });
        let row = json!({ "id": "m", "type": "message", "parentId": null, "message": {
            "role": "user", "timestamp": 1, "content": [said, set]
        } });
        let user_typed = |value: Value| {
            let mut marked = row.clone();
            marked["userTyped"] = value;
            pi(&[Arc::new(marked)])
        };
        let typed_line = |value: Value| {
            let mut marked = row.clone();
            marked["userTyped"] = json!(false);
            marked["typedLine"] = value;
            pi(&[Arc::new(marked)])
        };
        let unmarked_parts = opencode(&[Arc::new(parts(json!([said, set])))]);
        let unmarked_row = pi(&[Arc::new(row.clone())]);
        let (marked, unmarked) = ((true, 0), (false, 0));
        let cases = [
            (
                unmarked_parts.clone(),
                &unmarked_parts,
                [unmarked, unmarked],
            ),
            (
                opencode(&[Arc::new(parts(json!([said, synthetic])))]),
                &unmarked_parts,
                [unmarked, marked],
            ),
            (unmarked_row.clone(), &unmarked_row, [unmarked, unmarked]),
            (user_typed(json!(false)), &unmarked_row, [marked, marked]),
            (user_typed(json!(true)), &unmarked_row, [marked, marked]),
            (user_typed(json!(null)), &unmarked_row, [marked, marked]),
            (typed_line(json!("sai")), &unmarked_row, [(true, 3), marked]),
            // A line that stands later in the first text is none it begins with.
            (typed_line(json!("aid")), &unmarked_row, [marked, marked]),
            // The start of the second text is no line of the first.
            (typed_line(json!("set")), &unmarked_row, [marked, marked]),
            (
                typed_line(json!("said\nset")),
                &unmarked_row,
                [marked, marked],
            ),
        ];
        let hashes = |messages: &[IngressMessage]| {
            let shared: Vec<_> = messages.iter().cloned().map(Arc::new).collect();
            let blocks = crate::wire::project_messages(&shared).unwrap().blocks;
            blocks
                .iter()
                .map(|block| block.content_hash)
                .collect::<Vec<_>>()
        };
        for (decoded, unmarked, marks) in cases {
            let content = decoded[0].ck.content();
            let record = |at: usize| (content[at].not_typed, content[at].typed_line_bytes);
            assert_eq!([0, 1].map(record), marks);
            assert_eq!(
                serde_json::to_string(content).unwrap(),
                r#"[{"kind":{"type":"text","text":"said"}},{"kind":{"type":"text","text":"set"}}]"#
            );
            assert_eq!(&decoded, unmarked);
            assert_eq!(hashes(&decoded), hashes(unmarked));
            // A codec that reads the members would take these.
            let mut json = serde_json::to_value(&content[1]).unwrap();
            json["not_typed"] = json!(true);
            json["is_added"] = json!(true);
            json["typed_line_bytes"] = json!(1);
            json["called_tools"] = json!(["vault"]);
            let block = serde_json::from_value::<WireBlock>(json).unwrap();
            assert_eq!((block.not_typed, block.typed_line_bytes), (false, 0));
            assert!(!block.is_added && block.called_tools.is_empty());
        }
    }

    fn strip_opencode_compaction(mut messages: Vec<Value>) -> Vec<Value> {
        for message in &mut messages {
            let Some(parts) = message.get_mut("parts").and_then(Value::as_array_mut) else {
                continue;
            };
            parts.retain(|part| part.get("type").and_then(Value::as_str) != Some("compaction"));
        }
        messages
    }
}
