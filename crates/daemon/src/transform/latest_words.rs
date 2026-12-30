//! The message that a person typed last stays in each request of its turn, also where a summary took it.

use memory_store::MemoryStore;

use super::tests::{assistant_tool_call, item, pctx, req, store, tool_result};
use super::*;

const SESSION: &str = "latest-words";
const NATIVE: [SerializerProfile; 2] = [SerializerProfile::OpencodeAiSdk, SerializerProfile::Pi];

fn request(profile: SerializerProfile, messages: &[IngressMessage]) -> TransformRequest {
    let mut request = req(SESSION, "cfg", messages.to_vec());
    request.serializer_profile = profile.wire_id().to_string();
    request.tool_present = true;
    request
}

fn pass(store: &MemoryStore, request: &TransformRequest) -> TransformResponse {
    transform(store, request, &pctx("git:proj", "/nonexistent-docs", 1)).unwrap()
}

/// The text of each tag row of the message `mid`, as the store has it.
fn stored_texts(store: &MemoryStore, mid: &str) -> Vec<String> {
    let rows = store.load_tags_for_session(SESSION).unwrap().into_iter();
    rows.filter(|row| split_block_id(&row.block_id).is_some_and(|(of, _)| of == mid))
        .map(|row| String::from_utf8(row.source_bytes).unwrap())
        .collect()
}

/// Behind two passes the session's tag rows hold the typed message, without its secret.
#[test]
fn the_tag_rows_hold_the_typed_message_behind_two_passes() {
    let (typed, kept) = crate::served_text::tests::older("Sort the pears, caf\u{e9} first,");
    for profile in NATIVE {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let mut messages = vec![item("u1", 1, &typed)];
        pass(&store, &request(profile, &messages));
        messages.push(assistant_tool_call("a2", 2, "call-2"));
        messages.push(tool_result("t3", 3, "call-2", "three pears"));
        pass(&store, &request(profile, &messages));
        let stored = stored_texts(&store, "u1");
        eprintln!("{}: {stored:?}", profile.wire_id());
        assert_eq!(stored, [kept.as_str()], "{}", profile.wire_id());
    }
}
