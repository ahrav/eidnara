//! Outside seat h382: readers of a window's content that do not ask the transient mark. Each planted value is made-up
//! text.

use super::transient_tests::{
    AT_MS, SESSION, VAULT, copy_each_retained_publication, found_below, hex, keeping, listed,
    opencode_row, opencode_turn, settled,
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
/// first pass served.
async fn played(
    rows: &[Value],
    needles: impl Fn(&str) -> Vec<(String, Vec<u8>)>,
) -> (BTreeSet<String>, String) {
    let producer = Arc::new(ProducerState::default());
    let unlisted = keeping(TransientTools::default());
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::clone(&producer), unlisted).await;
    let root = project.to_str().unwrap();
    let mut bound = binding_with_harness(root, "opencode", SESSION);
    bound.config = keeping(listed(&[VAULT]));
    handler.bind_route(test_route(7), bound);
    activate_module_authority(&store, "ctx-made", "git:made", root, "memories");
    (handler.memory_reviewer_status)
        .set_activation(memory_reviewer::lifecycle::ActivationState::Open);
    copy_each_retained_publication(&dir.path().join("data"));
    let later = opencode_turn().later;
    let request = |exchanges: u64, tokens: u64| {
        let window: Vec<Value> = (rows.iter().cloned())
            .chain((1..=exchanges).flat_map(later))
            .collect();
        json!({
            "kind": "transform", "boundary": null, "base_revision": "test-base",
            "serializer_profile": SerializerProfile::OpencodeAiSdk.wire_id(), "session_id": SESSION,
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
    *producer.next_fact.lock().unwrap() = Some("[s2:0-3] A rule of the session.".to_owned());
    let fired = source_capture_tests::pass(&handler, request(40, 48_000)).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    wait_for_count(&producer.starts, 1).await;
    wait_for_idle(&store).await;
    source_capture_tests::pass(&handler, request(41, 48_000)).await;
    settled(&handler).await;
    let mut found = found_below(dir.path(), &needles(&served));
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
