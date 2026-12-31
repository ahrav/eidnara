//! Outside seat h382: readers of a window's content that do not ask the transient mark. Each planted value is made-up
//! text.

use super::transient_tests::{
    AT_MS, SESSION, VAULT, copy_each_retained_publication, found_below, hex, keeping, listed,
    opencode_row, opencode_turn, pi_row, pi_turn, settled,
};
use super::*;
use crate::transient::{TRANSIENT_DIGEST, TransientTools};

/// One OpenCode window: the user asks, the model calls the listed tool, and a second assistant row answers its result
/// with `words`. The answering row has no id.
fn window_with_an_unnamed_answer(words: &str) -> Value {
    let tool = json!({ "type": "tool", "callID": "c1", "tool": VAULT, "state": {
        "status": "completed", "title": "", "metadata": {}, "output": "amber lantern folds seven quiet maps",
        "input": { "command": "make coins" }, "time": { "start": AT_MS + 2, "end": AT_MS + 3 },
    } });
    let mut answer = opencode_row(
        "a2",
        "assistant",
        AT_MS + 10,
        json!([{ "type": "text", "text": words }]),
    );
    answer["info"].as_object_mut().unwrap().remove("id");
    let rows = vec![
        opencode_row(
            "u1",
            "user",
            AT_MS,
            json!([{ "type": "text", "text": "count the coins" }]),
        ),
        opencode_row("a1", "assistant", AT_MS + 1, json!([tool])),
        answer,
    ];
    json!({
        "kind": "transform", "boundary": null, "base_revision": "test-base",
        "serializer_profile": SerializerProfile::OpencodeAiSdk.wire_id(), "session_id": SESSION,
        "render_config": "cfg0", "tool_present": true,
        "usage": ModuleUsage {
            current_total_input_tokens: 1_000,
            context_limit_tokens: 50_000,
            ..ModuleUsage::default()
        },
        "native_messages": rows,
    })
}

/// A row of OpenCode without an id gets one from a hash of what it holds (`codec::opencode::message_key`), and that
/// name is a key of the session's rows. The tree holds that no part of the name comes of a transient result
/// (`a_message_without_an_id_is_named_by_nothing_of_a_transient_result`). The row that answers such a result is
/// withheld whole: its one block keeps the fixed word in the place of its digest. So nothing of its name may come of
/// what it says either, or the store holds a digest of a transient answer as a key.
///
/// Rejects: a name hashed over the whole row but for the results of listed tools.
#[tokio::test]
async fn a_message_without_an_id_is_named_by_nothing_of_a_transient_answer() {
    let stored = async |words: &str, tools: TransientTools| {
        let (handler, store, _dir, project) =
            handler_with_store(Arc::default(), default_test_config());
        let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
        bound.config = keeping(tools);
        handler.bind_route(test_route(7), bound);
        let served = call_transform_request(&handler, window_with_an_unnamed_answer(words)).await;
        assert!(served.to_string().contains(words), "{served}");
        let rows = store.all_block_identities_for_test(SESSION);
        let named: Vec<_> = rows
            .into_iter()
            .filter(|(mid, _)| mid.starts_with("opencode-hash-"))
            .collect();
        assert_eq!(named.len(), 1, "{served}");
        named.into_iter().next().unwrap()
    };
    // Equal lengths, so that a size tells the two apart nowhere.
    let (ours, others) = (
        stored("amber maps", listed(&[VAULT])).await,
        stored("silver map", listed(&[VAULT])).await,
    );
    // The answer is withheld: its row keeps the fixed word.
    for (_, blocks) in [&ours, &others] {
        let digests: Vec<_> = blocks
            .iter()
            .map(|block| block.byte_fingerprint.as_str())
            .collect();
        assert_eq!(digests, [TRANSIENT_DIGEST], "{blocks:?}");
    }
    assert_eq!(
        ours.0, others.0,
        "the key of a withheld answer's row is a function of what the answer says"
    );
    // With no tool listed the two rows are two messages, and their names differ.
    let (ours, others) = (
        stored("amber maps", listed(&[])).await,
        stored("silver map", listed(&[])).await,
    );
    assert_ne!(ours.0, others.0);
}

/// The ids that begin with `prefix` in `served`, each without the prefix.
fn ids_in(served: &str, prefix: &str) -> BTreeSet<String> {
    let ends = |character: char| !(character.is_ascii_alphanumeric() || "-_".contains(character));
    served
        .match_indices(prefix)
        .map(|(at, _)| {
            let rest = &served[at + prefix.len()..];
            rest[..rest.find(ends).unwrap_or(rest.len())].to_owned()
        })
        .collect()
}

/// Where `needles(served)` stand below the data home of an OpenCode session that played `rows` with `vault` listed,
/// then forty exchanges, a fold and one more pass, with every consent on under which something is kept; and what the
/// first pass served. The data home is searched behind the turn and once more at the end.
async fn played(
    rows: &[Value],
    needles: impl Fn(&str) -> Vec<(String, Vec<u8>)>,
) -> (BTreeSet<String>, String) {
    played_in("opencode", rows, needles).await
}

/// As [`played`], in the harness `harness`, `pi` or `opencode`.
async fn played_in(
    harness: &'static str,
    rows: &[Value],
    needles: impl Fn(&str) -> Vec<(String, Vec<u8>)>,
) -> (BTreeSet<String>, String) {
    let producer = Arc::new(ProducerState::default());
    let unlisted = keeping(TransientTools::default());
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), unlisted).await;
    let root = project.to_str().unwrap();
    let mut bound = binding_with_harness(root, harness, SESSION);
    bound.config = keeping(listed(&[VAULT]));
    handler.bind_route(test_route(7), bound);
    activate_module_authority(&store, "ctx-made", "git:made", root, "memories");
    (handler.memory_reviewer_status)
        .set_activation(memory_reviewer::lifecycle::ActivationState::Open);
    copy_each_retained_publication(&dir.path().join("data"));
    let (profile, later) = match harness {
        "pi" => (SerializerProfile::Pi, pi_turn().later),
        _ => (SerializerProfile::OpencodeAiSdk, opencode_turn().later),
    };
    let request = |exchanges: u64, tokens: u64| {
        let window: Vec<Value> = (rows.iter().cloned())
            .chain((1..=exchanges).flat_map(later))
            .collect();
        json!({
            "kind": "transform", "boundary": null, "base_revision": "test-base",
            "serializer_profile": profile.wire_id(), "session_id": SESSION,
            "render_config": "cfg0", "tool_present": true,
            "usage": ModuleUsage {
                current_total_input_tokens: tokens,
                context_limit_tokens: 50_000,
                ..ModuleUsage::default()
            },
            "native_messages": window,
        })
    };
    let served = source_capture_tests::pass(&handler, request(0, 1_000)).await;
    let served = served.to_string();
    settled(&handler).await;
    let mut found = found_below(dir.path(), &needles(&served));
    *producer.next_fact.lock().unwrap() = Some("[s2:0-3] A rule of the session.".to_owned());
    let fired = source_capture_tests::pass(&handler, request(40, 48_000)).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    wait_for_count(&producer.starts, 1).await;
    wait_for_idle(&store).await;
    source_capture_tests::pass(&handler, request(41, 48_000)).await;
    settled(&handler).await;
    found.extend(found_below(dir.path(), &needles(&served)));
    let prompts = producer.prompts.lock().unwrap().concat();
    for (name, needle) in needles(&served) {
        if prompts.contains(std::str::from_utf8(&needle).unwrap_or("\u{0}")) {
            found.insert(format!("a request to the summarizer: {name}"));
        }
    }
    (found, served)
}

fn vault_call() -> Value {
    json!({ "type": "tool", "callID": "c1", "tool": VAULT, "state": {
        "status": "completed", "title": "", "metadata": {}, "output": "amber lantern folds seven quiet maps",
        "input": { "command": "make coins" }, "time": { "start": AT_MS + 2, "end": AT_MS + 3 },
    } })
}

fn asks() -> Value {
    opencode_row(
        "u1",
        "user",
        AT_MS,
        json!([{ "type": "text", "text": "count the coins" }]),
    )
}

/// The text of the answer, its SHA-256 in hex, and each id of `served` that begins with `prefix`, by its last part.
fn needles_of(words: &str, prefix: &'static str) -> impl Fn(&str) -> Vec<(String, Vec<u8>)> {
    use sha2::{Digest, Sha256};
    let said = [
        ("what the answer says".to_owned(), words.as_bytes().to_vec()),
        (
            "the SHA-256 of what the answer says".to_owned(),
            hex(&Sha256::digest(words.as_bytes())).into_bytes(),
        ),
    ];
    move |served: &str| {
        let ids = ids_in(served, prefix).into_iter().map(|id| {
            let hash = id.rsplit('-').next().unwrap().to_owned();
            (
                format!("the hash in the id {prefix}{id}"),
                hash.into_bytes(),
            )
        });
        said.iter().cloned().chain(ids).collect()
    }
}

/// The same row as in the test above, behind a fold: every place below the data home that holds a name which was
/// hashed from the withheld answer. A name that stays as it is when the answer says something else is no digest of
/// it. With an id of its own the row leaves nothing of the answer anywhere, which also shows that the scan looks for
/// nothing that stands for another reason.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_name_of_an_unnamed_answer_stands_nowhere_below_the_data_home() {
    let words = "the vault holds nine pale ferries";
    let said = |id: Option<&str>, words: &str| {
        let mut answer = opencode_row(
            id.unwrap_or("a2"),
            "assistant",
            AT_MS + 10,
            json!([{ "type": "text", "text": words }]),
        );
        if id.is_none() {
            answer["info"].as_object_mut().unwrap().remove("id");
        }
        vec![
            asks(),
            opencode_row("a1", "assistant", AT_MS + 1, json!([vault_call()])),
            answer,
        ]
    };
    let answer = |id: Option<&str>| said(id, words);
    let (found, served) = played(&answer(Some("a2")), needles_of(words, "opencode-hash-")).await;
    assert!(served.contains(words), "{served}");
    assert_eq!(found, BTreeSet::new(), "with an id of its own");
    let (mut found, served) = played(&answer(None), needles_of(words, "opencode-hash-")).await;
    let name = ids_in(&served, "opencode-hash-");
    assert_eq!(name.len(), 1, "{served}");
    let other = "the vault holds four tin sparrows";
    let (_, served) = played(&said(None, other), needles_of(other, "opencode-hash-")).await;
    if name == ids_in(&served, "opencode-hash-") {
        found.retain(|place| !place.contains("the hash in the id"));
    }
    assert_eq!(found, BTreeSet::new(), "without an id");
}

/// A call of the answer whose part names no call id gets one from a hash of its arguments (`codec::json::synth_tool_id`).
/// The arguments of a transient answer's call are withheld, so the hash may stand nowhere below the data home.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_id_of_an_unnamed_call_of_an_answer_stands_nowhere_below_the_data_home() {
    let words = "curl made.example --header nine-pale-ferries";
    let rows = |call: Option<&str>| {
        let mut tool = json!({ "type": "tool", "tool": "shell", "state": {
            "status": "completed", "title": "", "metadata": {}, "output": "done",
            "input": { "command": words }, "time": { "start": AT_MS + 12, "end": AT_MS + 13 },
        } });
        if let Some(call) = call {
            tool["callID"] = json!(call);
        }
        vec![
            asks(),
            opencode_row("a1", "assistant", AT_MS + 1, json!([vault_call()])),
            opencode_row("a2", "assistant", AT_MS + 10, json!([tool])),
        ]
    };
    let (found, served) = played(&rows(Some("c2")), needles_of(words, "synth-tool-")).await;
    assert!(served.contains(words), "{served}");
    assert_eq!(found, BTreeSet::new(), "with a call id of its own");
    let (found, served) = played(&rows(None), needles_of(words, "synth-tool-")).await;
    assert_eq!(ids_in(&served, "synth-tool-").len(), 1, "{served}");
    assert_eq!(found, BTreeSet::new(), "without a call id");
}

/// Two rows of the model without ids, made at two times, are two messages under one list as under none: each has a
/// name of its own, and the pass is served. A name made of the row's role alone would give them one, and the daemon
/// refuses a window in which a message id stands twice.
#[tokio::test]
async fn two_unnamed_rows_of_the_model_have_two_names() {
    for tools in [listed(&[]), listed(&[VAULT])] {
        let (handler, store, _dir, project) =
            handler_with_store(Arc::default(), default_test_config());
        let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
        bound.config = keeping(tools);
        handler.bind_route(test_route(7), bound);
        let mut request = window_with_an_unnamed_answer("amber maps");
        let rows = request["native_messages"].as_array_mut().unwrap();
        let mut later = rows[2].clone();
        later["parts"][0]["text"] = json!("silver map");
        later["info"]["time"] = json!({ "created": AT_MS + 20, "completed": AT_MS + 25 });
        rows.push(later);
        let served = call_transform_request(&handler, request).await;
        let names = store.all_block_identities_for_test(SESSION);
        let names: Vec<_> = names
            .keys()
            .filter(|mid| mid.starts_with("opencode-hash-"))
            .collect();
        assert_eq!(names.len(), 2, "{served}");
    }
}

/// Sets a marker of its own in the place of each `@@name` of `rows`, and gives each marker under its name.
fn planted(rows: &mut [Value]) -> Vec<(String, Vec<u8>)> {
    fn walk(value: &mut Value, markers: &mut Vec<(String, Vec<u8>)>) {
        match value {
            Value::Array(items) => items.iter_mut().for_each(|item| walk(item, markers)),
            Value::Object(fields) => fields.values_mut().for_each(|field| walk(field, markers)),
            Value::String(text) => {
                while let Some(at) = text.find("@@") {
                    let name: String = text[at + 2..]
                        .chars()
                        .take_while(|c| c.is_ascii_alphanumeric() || "._".contains(*c))
                        .collect();
                    let marker = format!("h382mark{0:04}made{0:04}up", markers.len());
                    text.replace_range(at..at + 2 + name.len(), &marker);
                    markers.push((name, marker.into_bytes()));
                }
            }
            _ => {}
        }
    }
    let mut markers = Vec::new();
    rows.iter_mut().for_each(|row| walk(row, &mut markers));
    markers
}

/// The harness's own rows are a second form of the window, and they are cut by the names of the fields that hold a
/// result (`TransientTools::without_results`) and an answer (`TransientAnswers::cut_from`), while the blocks are
/// marked by their kind. Here a marker of its own stands in every leaf of a listed tool's part and of the row that
/// answers it, also under names that no harness writes and that the decoders read or the cuts leave: behind a turn,
/// a fold and a pass none of them stands below the data home or in a request to the summarizer. The two controls,
/// what the user typed and the result of the answer's own call, are kept by rule and are found, so the scan sees.
/// Two more windows of OpenCode hold an answer in the row of its result, as a second step, and a step that broke off
/// with an error of the provider's ahead of the row that answers.
///
/// Rejects: a reader of the cut rows that takes a field the cut leaves, and a cut that leaves a field a reader takes.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_leaf_of_a_listed_tools_part_or_of_its_answer_stands_below_the_data_home() {
    let opencode = vec![
        opencode_row(
            "u1",
            "user",
            AT_MS,
            json!([{ "type": "text", "text": "count the coins @@control.user.text" }]),
        ),
        opencode_row(
            "a1",
            "assistant",
            AT_MS + 1,
            json!([{ "type": "tool", "callID": "c1", "tool": VAULT,
                "output": "@@oc.result.part.output", "error": "@@oc.result.part.error",
                "result": "@@oc.result.part.result", "text": "@@oc.result.part.text",
                "title": "@@oc.result.part.title", "content": "@@oc.result.part.content",
                "details": { "x": "@@oc.result.part.details" }, "data": "@@oc.result.part.data",
                "metadata": { "x": "@@oc.result.part.metadata" },
                "attachments": [{ "type": "file", "mime": "text/plain", "filename": "@@oc.result.part.attachment.filename",
                    "url": "data:text/plain;base64,@@oc.result.part.attachment.url" }],
                "state": {
                    "status": "completed", "input": { "command": "make coins" },
                    "time": { "start": AT_MS + 2, "end": AT_MS + 3, "note": "@@oc.result.state.time.note" },
                    "output": "@@oc.result.state.output", "title": "@@oc.result.state.title",
                    "metadata": { "output": "@@oc.result.state.metadata.output", "preview": "@@oc.result.state.metadata.preview",
                        "deep": { "er": ["@@oc.result.state.metadata.deep"] } },
                    "attachments": [{ "type": "file", "mime": "image/png", "filename": "@@oc.result.state.attachment.filename",
                        "url": "data:image/png;base64,@@oc.result.state.attachment.url" }],
                    "raw": "@@oc.result.state.raw", "result": "@@oc.result.state.result",
                    "stdout": "@@oc.result.state.stdout", "content": "@@oc.result.state.content",
                    "details": "@@oc.result.state.details", "error": "@@oc.result.state.error",
                } }]),
        ),
        {
            let mut answer = opencode_row(
                "a2",
                "assistant",
                AT_MS + 10,
                json!([
                    { "type": "text", "text": "@@oc.answer.text", "metadata": { "x": "@@oc.answer.text.metadata" } },
                    { "type": "reasoning", "text": "@@oc.answer.reasoning", "metadata": { "x": "@@oc.answer.reasoning.metadata" } },
                    { "type": "file", "mime": "text/plain", "filename": "@@oc.answer.file.filename",
                        "url": "data:text/plain;base64,@@oc.answer.file.url" },
                    { "type": "patch", "hash": "@@oc.answer.patch.hash", "files": ["@@oc.answer.patch.file"] },
                    { "type": "made", "note": "@@oc.answer.unknown.note" },
                    { "type": "tool", "callID": "c2", "tool": "shell",
                        "input": { "x": "@@oc.answer.call.part.input" }, "args": { "x": "@@oc.answer.call.part.args" },
                        "state": {
                            "status": "completed", "input": { "command": "@@oc.answer.call.state.input" },
                            "raw": "@@oc.answer.call.state.raw", "title": "@@oc.answer.call.state.title",
                            "metadata": { "description": "@@oc.answer.call.state.metadata" },
                            "time": { "start": AT_MS + 12, "end": AT_MS + 13 }, "output": "@@control.answer.call.output",
                        } },
                ]),
            );
            answer["info"]["note"] = json!("@@oc.answer.info.note");
            answer
        },
    ];
    let pi = vec![
        pi_row(
            "u1",
            json!({ "role": "user", "content": "count the coins @@control.user.text", "timestamp": AT_MS }),
        ),
        pi_row(
            "a1",
            json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": AT_MS + 1,
            "content": [{ "type": "toolCall", "id": "c1", "name": VAULT, "arguments": { "command": "make coins" } }] }),
        ),
        pi_row(
            "r1",
            json!({ "role": "toolResult", "toolCallId": "c1", "toolName": VAULT, "isError": false,
            "timestamp": AT_MS + 3,
            "content": [
                { "type": "text", "text": "@@pi.result.content.text", "note": "@@pi.result.content.text.note" },
                { "type": "image", "mimeType": "image/png", "data": "@@pi.result.content.image.data" },
                { "type": "made", "note": "@@pi.result.content.unknown.note" },
            ],
            "details": { "x": "@@pi.result.details", "truncation": { "truncated": true, "content": "@@pi.result.details.truncation" } },
            "output": "@@pi.result.output", "text": "@@pi.result.text", "result": "@@pi.result.result",
            "summary": "@@pi.result.summary", "error": "@@pi.result.error", "title": "@@pi.result.title",
            "display": "@@pi.result.display" }),
        ),
        pi_row(
            "a2",
            json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": AT_MS + 10,
            "errorMessage": "@@pi.answer.errorMessage", "details": { "x": "@@pi.answer.details" },
            "content": [
                { "type": "text", "text": "@@pi.answer.text", "textSignature": "@@pi.answer.textSignature" },
                { "type": "thinking", "thinking": "@@pi.answer.thinking", "thinkingSignature": "@@pi.answer.thinkingSignature" },
                { "type": "made", "note": "@@pi.answer.unknown.note" },
                { "type": "toolCall", "id": "c2", "name": "shell", "arguments": { "command": "@@pi.answer.call.arguments" },
                    "note": "@@pi.answer.call.note" },
            ] }),
        ),
        pi_row(
            "r2",
            json!({ "role": "toolResult", "toolCallId": "c2", "toolName": "shell", "isError": false,
            "timestamp": AT_MS + 13, "content": [{ "type": "text", "text": "@@control.answer.call.output" }] }),
        ),
    ];
    let step = |kind: &str| json!({ "type": kind });
    let shell = |call: &str, input: &str, output: &str| {
        json!({ "type": "tool", "callID": call, "tool": "shell", "state": {
            "status": "completed", "title": "", "metadata": {}, "output": output,
            "input": { "command": input }, "time": { "start": AT_MS + 12, "end": AT_MS + 13 },
        } })
    };
    let user = || {
        opencode_row(
            "u1",
            "user",
            AT_MS,
            json!([{ "type": "text", "text": "count the coins @@control.user.text" }]),
        )
    };
    // The answer is the second step of the row that holds the result.
    let steps = vec![
        user(),
        opencode_row(
            "a1",
            "assistant",
            AT_MS + 1,
            json!([
                step("step-start"),
                { "type": "text", "text": "I look. @@control.calling.step.text" },
                { "type": "tool", "callID": "c1", "tool": VAULT, "state": {
                    "status": "completed", "title": "", "metadata": {}, "output": "@@steps.result.output",
                    "input": { "command": "make coins" }, "time": { "start": AT_MS + 2, "end": AT_MS + 3 },
                } },
                step("step-finish"),
                step("step-start"),
                { "type": "reasoning", "text": "@@steps.answer.reasoning" },
                { "type": "text", "text": "@@steps.answer.text" },
                shell("c2", "@@steps.answer.call.input", "@@control.answer.call.output"),
                step("step-finish"),
            ]),
        ),
    ];
    // A step breaks off with the provider's error, and the next row answers.
    let mut broken = opencode_row(
        "a2",
        "assistant",
        AT_MS + 10,
        json!([{ "type": "text", "text": "@@broken.step.text" }]),
    );
    broken["info"]["error"] = json!({ "name": "APIError", "data": {
        "message": "@@broken.info.error.message", "responseBody": "@@broken.info.error.responseBody",
        "statusCode": 400,
    } });
    let broken = vec![
        user(),
        opencode_row(
            "a1",
            "assistant",
            AT_MS + 1,
            json!([{ "type": "tool", "callID": "c1", "tool": VAULT, "state": {
                "status": "completed", "title": "", "metadata": {}, "output": "@@broken.result.output",
                "input": { "command": "make coins" }, "time": { "start": AT_MS + 2, "end": AT_MS + 3 },
            } }]),
        ),
        broken,
        opencode_row(
            "a3",
            "assistant",
            AT_MS + 20,
            json!([
                { "type": "text", "text": "@@broken.answer.text" },
                shell("c3", "@@broken.answer.call.input", "@@control.answer.call.output"),
            ]),
        ),
    ];
    let windows = [
        ("opencode", opencode, 43),
        ("pi", pi, 24),
        ("opencode", steps, 7),
        ("opencode", broken, 8),
    ];
    for (harness, mut rows, planted_count) in windows {
        let markers = planted(&mut rows);
        assert_eq!(markers.len(), planted_count, "{harness}");
        let (found, _) = played_in(harness, &rows, move |_| markers.clone()).await;
        let (kept, withheld): (Vec<_>, Vec<_>) =
            found.iter().partition(|place| place.contains(": control."));
        assert_eq!(withheld, Vec::<&String>::new(), "{harness}");
        for control in ["control.user.text", "control.answer.call.output"] {
            let places = kept.iter().filter(|place| place.ends_with(control)).count();
            assert!(
                places >= 3,
                "{harness}: {control} stands in {places} places: {kept:#?}"
            );
        }
    }
}

/// A transient answer is the step that answers, and not every step of the message that holds it. A row of OpenCode
/// with three steps, the call of a listed tool, its answer, and a step behind the answer: the texts of the first and
/// of the third step are kept as any text is, and source capture publishes each as a source, as it does with no tool
/// listed. Nothing of the answer and nothing of the listed result is kept anywhere.
///
/// Rejects: a cut of the row that source capture is given which takes every text of a row that holds an answer.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_other_steps_of_an_answers_row_are_published_as_sources() {
    let step = |kind: &str| json!({ "type": kind });
    let shell = json!({ "type": "tool", "callID": "c2", "tool": "shell", "state": {
        "status": "completed", "title": "", "metadata": {}, "output": "@@control.answer.call.output",
        "input": { "command": "@@steps.answer.call.input" }, "time": { "start": AT_MS + 12, "end": AT_MS + 13 },
    } });
    let mut rows = vec![
        asks(),
        opencode_row(
            "a1",
            "assistant",
            AT_MS + 1,
            json!([
                step("step-start"),
                { "type": "text", "text": "I look. @@control.calling.step.text" },
                { "type": "tool", "callID": "c1", "tool": VAULT, "state": {
                    "status": "completed", "title": "", "metadata": {}, "output": "@@steps.result.output",
                    "input": { "command": "make coins" }, "time": { "start": AT_MS + 2, "end": AT_MS + 3 },
                } },
                step("step-finish"),
                step("step-start"),
                { "type": "reasoning", "text": "@@steps.answer.reasoning" },
                { "type": "text", "text": "@@steps.answer.text" },
                shell,
                step("step-finish"),
                step("step-start"),
                { "type": "text", "text": "@@control.later.step.text" },
                step("step-finish"),
            ]),
        ),
    ];
    let markers = planted(&mut rows);
    let (found, _) = played_in("opencode", &rows, move |_| markers.clone()).await;
    let (kept, withheld): (Vec<_>, Vec<_>) =
        found.iter().partition(|place| place.contains(": control."));
    assert_eq!(withheld, Vec::<&String>::new());
    for control in [
        "control.calling.step.text",
        "control.later.step.text",
        "control.answer.call.output",
    ] {
        let is_a_source = |place: &&&String| {
            place.starts_with("kernel/artifacts/objects/") && place.ends_with(control)
        };
        assert_eq!(
            kept.iter().filter(is_a_source).count(),
            1,
            "{control}: {kept:#?}"
        );
    }
}
