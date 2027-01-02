//! The message that a person typed last stays in each request of its turn, also where a summary took it. It stays until a
//! later summary moves the end, and so it can stand beside the next one for a while.

use memory_store::MemoryStore;
use serde_json::json;

use super::tests::{
    assistant_tool_call, comp, item, listed, m0_bytes, pctx, req, store, switched, tool_result,
    with_usage,
};
use super::*;
use crate::tool_vocabulary::TODO_TOOL;

const SESSION: &str = "latest-words";
const NATIVE: [SerializerProfile; 2] = [SerializerProfile::OpencodeAiSdk, SerializerProfile::Pi];
const WORDS: &str = "Sort the pears by weight, caf\u{e9} first.";

/// A session of `profile` over a store of its own, in a window of `limit` tokens. Tag rows stand where it `has_reduce`,
/// the tool that names them, and in a session of OpenCode also without it.
struct Session {
    dir: tempfile::TempDir,
    store: MemoryStore,
    profile: SerializerProfile,
    limit: u64,
    has_reduce: bool,
}

impl Session {
    fn new(profile: SerializerProfile) -> Self {
        let dir = tempfile::tempdir().unwrap();
        Self {
            store: store(dir.path()),
            dir,
            profile,
            limit: 200_000,
            has_reduce: true,
        }
    }

    /// The session behind a restart of the daemon, over the same store file.
    fn restarted(self) -> Self {
        drop(self.store);
        Self {
            store: store(self.dir.path()),
            ..self
        }
    }

    fn request(&self, messages: &[IngressMessage]) -> TransformRequest {
        let mut request = with_usage(req(SESSION, "cfg", messages.to_vec()), 1_000, self.limit);
        request.serializer_profile = self.profile.wire_id().to_string();
        request.tool_present = self.has_reduce;
        // The read of the tag rows brings as many of the newest along, whatever they are of.
        request.protected_tags = 1;
        request
    }

    fn serve(&self, request: &TransformRequest) -> TransformResponse {
        let ctx = pctx("git:proj", "/nonexistent-docs", 1);
        transform(&self.store, request, &ctx).unwrap()
    }

    fn pass(&self, messages: &[IngressMessage]) -> TransformResponse {
        self.serve(&self.request(messages))
    }

    /// Stores a summary from the last one's end through `end`, for the next pass to render.
    fn summarize(&self, end: &IngressMessage) {
        let stored = self.store.load_history_segments(SESSION).unwrap();
        let start = stored.last().map_or(1, |last| last.end_message + 1);
        let (sequence, last) = (stored.len() as i64 + 1, end.ordinal as i64);
        let summary = comp(sequence, start, last, &end.mid, &format!("Sum {sequence}."));
        self.store
            .append_history_segments(SESSION, &[summary])
            .unwrap();
        self.store.arm_soft_refresh(SESSION).unwrap();
    }

    /// How many values of the store hold `words`, as they are or deflated.
    fn values_with(&self, words: &str) -> usize {
        let mut count = 0;
        let store = self.dir.path().join("store.db");
        crate::tests::transient_tests::each_cell(&store, |_, value| {
            count += usize::from(String::from_utf8_lossy(value).contains(words));
        });
        count
    }

    /// The text of each tag row of the message `mid`, as the store has it.
    fn stored_texts(&self, mid: &str) -> Vec<String> {
        let rows = self.store.load_tags_for_session(SESSION).unwrap();
        rows.into_iter()
            .filter(|row| split_block_id(&row.block_id).is_some_and(|(of, _)| of == mid))
            .map(|row| String::from_utf8(row.source_bytes).unwrap())
            .collect()
    }
}

fn said(mid: &str, ordinal: u64, text: &str) -> IngressMessage {
    let mut message = item(mid, ordinal, text);
    message.ck.role = "assistant".to_string();
    message
}

/// The numbers `first` and `first + 1`: a call and its result of some 1,500 tokens.
fn step(first: u64) -> [IngressMessage; 2] {
    let call = format!("call-{first}");
    let output = "three pears ".repeat(750);
    [
        assistant_tool_call(&format!("a{first}"), first, &call),
        tool_result(&format!("t{}", first + 1), first + 1, &call, &output),
    ]
}

/// An answered turn, then a turn that begins with `words` and is under way for one call.
fn window(words: &str) -> Vec<IngressMessage> {
    let mut messages = vec![
        item("u1", 1, "Which fruit is in the cellar?"),
        said("a2", 2, "Pears."),
        item("u3", 3, words),
    ];
    messages.extend(step(4));
    messages
}

fn json_of(messages: &[ServedMessage]) -> String {
    serde_json::to_string(messages).unwrap()
}

/// Where the one message of the answer stands that holds `words`. No other one may hold them, and it is a user's.
fn place_of(response: &TransformResponse, words: &str) -> Option<usize> {
    let messages = response.messages();
    let mut places = messages.iter().enumerate().flat_map(|(at, message)| {
        let count = serde_json::to_string(message)
            .unwrap()
            .matches(words)
            .count();
        std::iter::repeat_n(at, count)
    });
    let place = places.next()?;
    assert_eq!(places.next(), None, "the words stand once");
    assert_eq!(messages[place].role, "user");
    Some(place)
}

/// A block that holds `words`.
fn text(words: &str) -> WireBlock {
    WireBlock::bare(wire::BlockKind::Text { text: words.into() })
}

fn texts_of(message: &ServedMessage) -> Vec<&str> {
    let texts = message.content().iter().map(|block| match block.kind() {
        wire::BlockKind::Text { text } => text.as_str(),
        other => panic!("{other:?}"),
    });
    texts.collect()
}

fn ids_behind(response: &TransformResponse, place: usize) -> Vec<&str> {
    let behind = response.messages()[place + 1..].iter();
    behind
        .map(|message| message.meta.harness_id.as_deref().unwrap_or(""))
        .collect()
}

/// The case of the tag rows: behind two passes they hold the typed message, without its secret.
#[test]
fn the_tag_rows_hold_the_typed_message_behind_two_passes() {
    let (typed, kept) = crate::served_text::tests::older(WORDS);
    for profile in NATIVE {
        let session = Session::new(profile);
        let messages = window(&typed);
        session.pass(&messages[..3]);
        session.pass(&messages);
        let stored = session.stored_texts("u3");
        assert_eq!(stored, [kept.as_str()], "{}", profile.wire_id());
    }
}

/// Rejects an answer that begins behind the summary's end, and one that takes the message's tag away. The summary ends on
/// the message, as `a_summary_takes_the_message_typed_last_at_the_forced_level` shows of 85 percent.
#[test]
fn the_words_stand_in_each_request_behind_a_summary_that_ends_on_them() {
    for profile in NATIVE {
        let session = Session::new(profile);
        let mut messages = window(WORDS);
        let before = session.pass(&messages);
        let as_it_stood = json_of(&before.messages()[4..5]);
        assert!(as_it_stood.contains(WORDS));
        session.summarize(&messages[2]);
        let rendered = session.pass(&messages);
        assert_eq!(rendered.boundary_id, "u3#0");
        assert!(m0_bytes(&rendered).contains("Sum 1."));
        assert_eq!(place_of(&rendered, WORDS), Some(2));
        assert_eq!(json_of(&rendered.messages()[2..3]), as_it_stood);
        assert_eq!(ids_behind(&rendered, 2), ["a4", "t5"]);

        messages.extend(step(6));
        let next = session.pass(&messages);
        assert_eq!(place_of(&next, WORDS), Some(2));
        assert_eq!(ids_behind(&next, 2), ["a4", "t5", "a6", "t7"]);
        let kept = |response: &TransformResponse| json_of(&response.messages()[..5]);
        assert_eq!(kept(&next), kept(&rendered));
    }
}

/// Rejects a build that keeps the whole open turn, by the length, and one that serves the window's text in the pass that
/// renders and the stored one behind it, by the secret and by the bytes of the two answers. The last answer comes from a
/// row as a build stored it whose scanner did not know the secret.
#[test]
fn the_words_stand_as_the_store_has_them_where_the_summary_ends_behind_them() {
    let (typed, kept) = crate::served_text::tests::older(WORDS);
    let secret = crate::served_text::tests::secret();
    for profile in NATIVE {
        let session = Session::new(profile);
        let mut messages = window(&typed);
        messages.extend(step(6));
        let before = session.pass(&messages);
        assert!(json_of(before.messages()).contains(&secret));
        session.summarize(&messages[4]);
        let rendered = session.pass(&messages);
        assert_eq!(rendered.boundary_id, "t5#0");
        assert!(json_of(rendered.messages()).len() < json_of(before.messages()).len());
        let next = session.pass(&messages);
        let set_text = |tx: &storage::GuardedConn<'_>| {
            let sql = "UPDATE tags SET source_bytes = CAST(?1 AS BLOB) WHERE block_id = 'u3#0'";
            tx.execute(sql, [&typed])
        };
        let changed = session.store.with_fenced_conn_for_test(set_text);
        assert_eq!(changed.unwrap(), 1);
        let of_an_older_row = session.pass(&messages);
        for answer in [&rendered, &next, &of_an_older_row] {
            assert_eq!(place_of(answer, &kept), Some(2));
            let carried = &answer.messages()[2];
            assert_eq!(wire::text_from_message(carried), Some(kept.as_str()));
            // The daemon's own, so that no codec gives it the envelope of another message.
            assert!(carried.meta.synthetic && carried.meta.harness_id.is_none());
            assert_eq!(ids_behind(answer, 2), ["a6", "t7"]);
            assert!(!json_of(answer.messages()).contains(&secret));
            assert_eq!(json_of(answer.messages()), json_of(rendered.messages()));
        }
    }
}

/// Rejects a list of messages that grows, and a choice that each pass makes anew: a window that begins behind the message
/// shows none to choose.
#[test]
fn one_message_is_carried_and_the_next_summary_changes_which() {
    const NEWER: &str = "Now write the plums down as well.";
    let ahead = |response: &TransformResponse| json_of(&response.messages()[..3]);
    for profile in NATIVE {
        let mut session = Session::new(profile);
        let mut messages = window(WORDS);
        session.pass(&messages);
        session.summarize(&messages[4]);
        let first = session.pass(&messages);
        assert_eq!(place_of(&first, WORDS), Some(2));

        // The message of the next turn is in the request itself, and the carried one waits for the next summary.
        messages.extend([said("a6", 6, "Sorted."), item("u7", 7, NEWER)]);
        messages.extend(step(8));
        for _ in 0..2 {
            let between = session.pass(&messages);
            assert_eq!(ahead(&between), ahead(&first));
            assert_eq!(ids_behind(&between, 2), ["a6", "u7", "a8", "t9"]);
            session = session.restarted();
        }
        // A pass that renders and moves no end chooses nothing.
        let mut request = session.request(&messages);
        request.render_config = "another".to_string();
        let rendered = session.serve(&request);
        assert_eq!(rendered.action, "HARD");
        assert_eq!(place_of(&rendered, WORDS), Some(2));
        assert_eq!(ids_behind(&rendered, 2), ["a6", "u7", "a8", "t9"]);

        // Four summaries of one turn: the first ends ahead of its message, the second on it, and the window of the last
        // begins behind that.
        messages.extend(step(10));
        for (end, behind) in [(5, 4), (6, 4), (8, 2), (10, 0)] {
            session.summarize(&messages[end]);
            let rendered = session.pass(&messages);
            let next = session.pass(&messages);
            for answer in [&rendered, &next] {
                assert_eq!(place_of(answer, NEWER), Some(2), "{end}");
                assert_eq!(place_of(answer, WORDS), None, "{end}");
                assert_eq!(ids_behind(answer, 2).len(), behind, "{end}");
            }
            assert_eq!(ahead(&next), ahead(&rendered), "{end}");
        }
    }
}

fn pi_row(id: &str, message: Value) -> Value {
    json!({ "id": id, "message": message })
}

fn pi_text(id: &str, role: &str, text: &str) -> Value {
    let content = json!([{ "type": "text", "text": text }]);
    pi_row(
        id,
        json!({ "role": role, "content": content, "stopReason": "stop", "usage": {}, "timestamp": 1 }),
    )
}

fn opencode_row(id: &str, role: &str, parts: Value) -> Value {
    json!({ "info": { "id": id, "sessionID": SESSION, "role": role }, "parts": parts })
}

fn opencode_text(id: &str, role: &str, text: &str) -> Value {
    opencode_row(id, role, json!([{ "type": "text", "text": text }]))
}

/// The messages of `rows` as the codec of `profile` reads them. A synthetic one takes no number, as in a window.
fn decoded(profile: SerializerProfile, rows: Vec<Value>) -> Vec<IngressMessage> {
    let rows: Vec<_> = rows.into_iter().map(Arc::new).collect();
    let tools = crate::transient::TransientTools::none();
    let Ok(mut messages) = crate::derive_ck(profile, &rows, tools) else {
        panic!("the rows are read: {rows:?}");
    };
    let mut number = 0;
    for message in &mut messages {
        number += u64::from(!message.ck.meta.synthetic);
        message.ordinal = number;
    }
    messages
}

/// What stands behind a summary's end where a message of another kind came after the typed words.
#[derive(Debug, Clone, Copy)]
enum Carried {
    /// The typed words, since a user sent nothing of the later message.
    Words,
    /// The later message, which is typed as well or the prompt of an `opencode run`.
    Later,
    /// Nothing: the later message is the user's newest one, and nobody typed what it holds.
    Nothing,
}

/// Rejects a choice by the role alone, by the first text of a message, and by the codec's mark alone, which stands on a
/// part that a harness adds to typed words too.
#[test]
fn only_what_a_person_wrote_is_carried() {
    const OTHER: &str = "Peel each plum by hand.";
    let marker = crate::chunk_text::OMO_INTERNAL_INITIATOR_MARKER;
    let reminder = format!("<system-reminder>{OTHER}</system-reminder>");
    let injected = [
        reminder.clone(),
        format!("[SYSTEM DIRECTIVE: EIDNARA] {OTHER}"),
        format!("{OTHER}\n{marker}"),
        format!("{reminder}\n{marker}"),
    ];
    let entry = |role: &str, member: &str| {
        let mut message =
            json!({ "role": role, "customType": "note", "display": true, "timestamp": 1 });
        message[member] = json!(OTHER);
        pi_row(&format!("eidnara:{role}:c0ffee00"), message)
    };
    let shell = json!({ "role": "bashExecution", "command": "ls", "output": OTHER, "exitCode": 0,
        "cancelled": false, "truncated": false, "timestamp": 1 });
    let image = json!({ "type": "image", "data": "AAAA", "mimeType": "image/png" });
    let mut template = pi_text("x", "user", OTHER);
    template["userTyped"] = json!(false);
    let mut command = template.clone();
    command["typedLine"] = json!("Peel");
    let sent = |content: Value| {
        pi_row(
            "x",
            json!({ "role": "user", "content": content, "timestamp": 1 }),
        )
    };
    let with_text = json!([{ "type": "text", "text": OTHER }, image]);
    let mut pi = vec![
        (entry("custom", "content"), Carried::Words),
        (entry("branchSummary", "summary"), Carried::Words),
        (entry("compactionSummary", "summary"), Carried::Words),
        (pi_row("x", shell), Carried::Words),
        (template, Carried::Nothing),
        (command, Carried::Nothing),
        (sent(json!([image])), Carried::Nothing),
        (sent(with_text), Carried::Later),
        (pi_text("x", "user", OTHER), Carried::Later),
    ];

    let part = |marks: Value| {
        let mut part = json!({ "type": "text", "text": OTHER });
        (part.as_object_mut().unwrap()).extend(marks.as_object().unwrap().clone());
        part
    };
    let typed = part(json!({}));
    let added = json!({ "type": "text", "text": "The file is empty.", "synthetic": true });
    let file = json!({ "type": "file", "mime": "image/png", "url": "data:image/png;base64,AAAA" });
    let subtask =
        json!({ "type": "subtask", "prompt": OTHER, "description": "peel", "agent": "a" });
    let record = |record: Value| part(json!({ "metadata": { "eidnara-typed": record } }));
    let nudge = json!({ "metadata": { "marker": { "kind": "nudge" } } });
    let mut opencode: Vec<_> = [
        (json!([part(json!({ "synthetic": true }))]), Carried::Words),
        (json!([part(json!({ "ignored": true }))]), Carried::Words),
        (json!([part(nudge)]), Carried::Words),
        (
            json!([part(json!({ "metadata": { "eidnara-attachment": true } }))]),
            Carried::Words,
        ),
        (json!([record(json!(false))]), Carried::Later),
        (json!([record(json!("/peel plums"))]), Carried::Nothing),
        (json!([subtask]), Carried::Nothing),
        (json!([file]), Carried::Nothing),
        (json!([added, file]), Carried::Nothing),
        (json!([{ "type": "text", "text": " \n" }]), Carried::Words),
        (json!([typed]), Carried::Later),
        (json!([added, typed]), Carried::Later),
        (json!([typed, added]), Carried::Later),
        (json!([typed, file]), Carried::Later),
    ]
    .map(|(parts, carried)| (opencode_row("x", "user", parts), carried))
    .to_vec();
    for text in &injected {
        pi.push((pi_text("x", "user", text), Carried::Words));
        opencode.push((opencode_text("x", "user", text), Carried::Words));
    }

    for (profile, rows) in [
        (SerializerProfile::Pi, pi),
        (SerializerProfile::OpencodeAiSdk, opencode),
    ] {
        for (row, carried) in rows {
            let (words, later) = match carried {
                Carried::Words => (Some(2), None),
                Carried::Later => (None, Some(2)),
                Carried::Nothing => (None, None),
            };
            // A summary can also end on what a user sent, and a synthetic row is no message of the window.
            let ends = match carried {
                Carried::Words => &[3][..],
                Carried::Later | Carried::Nothing => &[2, 3],
            };
            for &end in ends {
                for answer in answers_behind(profile, row.clone(), end) {
                    assert_eq!(place_of(&answer, WORDS), words, "{carried:?} {end} {row}");
                    assert_eq!(place_of(&answer, OTHER), later, "{carried:?} {end} {row}");
                }
            }
        }
    }
}

/// `row` behind the typed words and their answer, and ahead of two answers of its own.
fn rows_around(profile: SerializerProfile, row: Value) -> Vec<Value> {
    let text = match profile {
        SerializerProfile::Pi => pi_text,
        _ => opencode_text,
    };
    vec![
        text("u1", "user", WORDS),
        text("a2", "assistant", "By weight, then."),
        row,
        text("a4", "assistant", "Noted."),
        text("a5", "assistant", "And done."),
    ]
}

/// The two answers behind a summary that ends on the message `end` of [`rows_around`].
fn answers_behind(profile: SerializerProfile, row: Value, end: usize) -> [TransformResponse; 2] {
    let messages = decoded(profile, rows_around(profile, row));
    let session = Session::new(profile);
    session.pass(&messages);
    session.summarize(&messages[end]);
    [session.pass(&messages), session.pass(&messages)]
}

/// The array that a plugin publishes. Rejects a carried message that goes out as another one of the window, or under an id
/// that the harness could take for one of its own.
#[test]
fn the_words_go_out_as_a_message_of_the_daemons_own() {
    for profile in NATIVE {
        let row = match profile {
            SerializerProfile::Pi => pi_text("u3", "user", "[SYSTEM DIRECTIVE: EIDNARA] Go on."),
            _ => opencode_text("u3", "user", "[SYSTEM DIRECTIVE: EIDNARA] Go on."),
        };
        let rows = rows_around(profile, row.clone());
        let mut request = Session::new(profile).request(&decoded(profile, rows.clone()));
        request.native_messages = Some(rows.into_iter().map(Arc::new).collect());
        let native = answers_behind(profile, row, 3).map(|mut answer| {
            let tags = BTreeMap::new();
            crate::attach_native_messages_with_tags(&mut answer, &request, 0, &tags, None, None);
            answer.native_messages.unwrap()
        });
        assert_eq!(native[0], native[1]);
        let carried = &native[0][2];
        if profile == SerializerProfile::Pi {
            let id = carried["id"].as_str().unwrap();
            assert!(id.starts_with("eidnara:synthetic:"), "{id}");
            assert_eq!(carried["message"]["role"], "user");
            let content = json!([{ "type": "text", "text": WORDS }]);
            assert_eq!(carried["message"]["content"], content);
        } else {
            let id = carried["info"]["id"].as_str().unwrap();
            assert!(id.starts_with("eidnara_"), "{id}");
            let time = json!({ "created": 0 });
            let info = json!({ "id": id, "role": "user", "sessionID": SESSION, "time": time });
            assert_eq!(carried["info"], info);
            let parts = json!([{ "type": "text", "text": WORDS, "synthetic": true }]);
            assert_eq!(carried["parts"], parts);
        }
    }
}

/// The array that a plugin publishes behind an edit. Rejects covered words that go out under the id of the message that
/// was edited, and an edited message that goes out as one of the daemon's own.
#[test]
fn the_edited_message_goes_out_under_its_own_id_behind_the_covered_words() {
    const COVERED: &str = "Sort the quinces.";
    const EDITED: &str = "Sort nothing.";
    for profile in NATIVE {
        let row = |words: &str| match profile {
            SerializerProfile::Pi => pi_text("u3", "user", words),
            _ => opencode_text("u3", "user", words),
        };
        let session = Session::new(profile);
        let messages = decoded(profile, rows_around(profile, row(COVERED)));
        session.pass(&messages);
        session.summarize(&messages[2]);
        session.pass(&messages);
        let rows = rows_around(profile, row(EDITED));
        let mut request = session.request(&decoded(profile, rows.clone()));
        let mut answer = session.serve(&request);
        request.native_messages = Some(rows.into_iter().map(Arc::new).collect());
        let tags = BTreeMap::new();
        crate::attach_native_messages_with_tags(&mut answer, &request, 0, &tags, None, None);
        let native = answer.native_messages.unwrap();
        let id_of = |row: &Value| match profile {
            SerializerProfile::Pi => row["id"].as_str().unwrap().to_owned(),
            _ => row["info"]["id"].as_str().unwrap().to_owned(),
        };
        assert!(id_of(&native[2]).starts_with("eidnara"));
        assert!(native[2].to_string().contains(COVERED));
        assert_eq!(id_of(&native[3]), "u3");
        assert!(native[3].to_string().contains(EDITED));
        let array = serde_json::to_string(&native).unwrap();
        assert_eq!(array.matches(COVERED).count(), 1);
        assert_eq!(array.matches(EDITED).count(), 1);
    }
}

/// Two fifths of 65 percent of a window of 20,000 tokens are 5,200 tokens. Rejects a build that carries each message.
#[test]
fn a_message_over_what_the_summarizer_keeps_goes_under_the_summary() {
    let fits = "plum".to_string() + &" plum".repeat(5_198);
    let over = fits.clone() + " plum";
    let counts = [&fits, &over].map(|text| tokenizer::estimate_tokens(text));
    assert_eq!(counts, [5_200, 5_201]);
    for (words, is_carried) in [(&fits, true), (&over, false)] {
        for end in [2, 4] {
            let session = Session {
                limit: 20_000,
                ..Session::new(SerializerProfile::Pi)
            };
            let messages = window(words);
            session.pass(&messages);
            session.summarize(&messages[end]);
            for _ in 0..2 {
                let answer = session.pass(&messages);
                assert_eq!(place_of(&answer, words).is_some(), is_carried, "{end}");
                let count = 2 + usize::from(is_carried) + (4 - end);
                assert_eq!(answer.messages().len(), count, "nothing in its place");
            }
        }

        // In a window that the message alone is over, it goes at once, and in one that holds it the message is back.
        for end in [2, 4] {
            let mut session = Session::new(SerializerProfile::Pi);
            let messages = window(words);
            session.pass(&messages);
            session.summarize(&messages[end]);
            for (limit, is_served) in [
                (200_000, true),
                (6_000, true),
                (5_000, false),
                (6_000, true),
            ] {
                session.limit = limit;
                for _ in 0..2 {
                    let answer = session.pass(&messages);
                    assert_eq!(answer.boundary_id, format!("{}#0", messages[end].mid));
                    assert_eq!(
                        place_of(&answer, words).is_some(),
                        is_served,
                        "{end} {limit}"
                    );
                    let count = 2 + usize::from(is_served) + (4 - end);
                    assert_eq!(answer.messages().len(), count, "{end} {limit}");
                }
            }
        }

        // The user goes over to a model with a smaller window within the turn, and the next summary asks for its bound.
        let mut session = Session::new(SerializerProfile::Pi);
        let mut messages = window(words);
        messages.extend(step(6));
        session.pass(&messages);
        session.summarize(&messages[4]);
        assert_eq!(place_of(&session.pass(&messages), words), Some(2));
        session.limit = 20_000;
        assert_eq!(place_of(&session.pass(&messages), words), Some(2));
        session.summarize(&messages[6]);
        let answer = session.pass(&messages);
        assert_eq!(place_of(&answer, words).is_some(), is_carried);
        assert_eq!(answer.messages().len(), 2 + usize::from(is_carried));
    }
}

/// The bound of a window of a million tokens is the cap. The count stands in the place of a text of that length.
#[test]
fn at_a_large_window_a_message_of_96_000_tokens_is_carried_and_one_more_is_not() {
    let bound = crate::boundary::derive_resting_tail_token_target(1_000_000.0, 65.0).ceiling_n;
    let request = Session::new(SerializerProfile::Pi).request(&window(WORDS));
    let meta = ModuleMeta {
        coverage_ordinal: Some(3),
        ..ModuleMeta::default()
    };
    let request = TransformIngress::original(&request);
    for (tokens, is_carried) in [(96_000, true), (96_001, false)] {
        let carried = message_to_carry(&request, &meta, &[], bound, |_| tokens);
        assert_eq!(carried.is_some(), is_carried, "{tokens}");
    }
}

/// A window ends at its cap while a newer message stands behind it. The newest one of the window is served beside its
/// summary, and the newer one stands in the next window as it is. Rejects a build that carries nothing out of such a window,
/// since what stands behind it can be the turn's tool work as well.
#[test]
fn a_window_that_a_suffix_follows_carries_the_newest_message_that_it_holds() {
    const NEWER: &str = "Now write the plums down as well.";
    for end in [2, 4] {
        let session = Session::new(SerializerProfile::Pi);
        let mut messages = window(WORDS);
        let mut capped = session.request(&messages);
        capped.suffix_follows = true;
        session.serve(&capped);
        session.summarize(&messages[end]);
        let folded = session.serve(&capped);
        assert_eq!(place_of(&folded, WORDS), Some(2), "{end}");
        messages.extend([said("a6", 6, "Sorted."), item("u7", 7, NEWER)]);
        let whole = session.pass(&messages);
        assert_eq!(place_of(&whole, WORDS), Some(2), "{end}");
        assert_eq!(place_of(&whole, NEWER), Some(whole.messages().len() - 1));
        assert_eq!(whole.boundary_id, folded.boundary_id);
    }
}

/// Rejects a second copy of the text, and one that stays behind its session.
#[test]
fn the_words_are_stored_once_and_go_with_their_session() {
    let session = Session::new(SerializerProfile::OpencodeAiSdk);
    let messages = window(WORDS);
    session.pass(&messages);
    assert_eq!(session.values_with(WORDS), 1);
    session.summarize(&messages[4]);
    assert_eq!(place_of(&session.pass(&messages), WORDS), Some(2));
    assert_eq!(session.values_with(WORDS), 1);
    session.store.delete_session(SESSION, "git:proj").unwrap();
    assert_eq!(session.values_with(WORDS), 0);
}

/// Rejects a stored text that is served whatever became of its message.
#[test]
fn an_undone_or_an_edited_message_is_not_served_by_its_stored_text() {
    for profile in NATIVE {
        let session = Session::new(profile);
        let mut messages = window(WORDS);
        session.pass(&messages);
        session.summarize(&messages[1]);
        session.pass(&messages);
        session.summarize(&messages[4]);
        assert_eq!(place_of(&session.pass(&messages), WORDS), Some(2));
        messages.truncate(2);
        messages.push(item("u6", 3, "Leave the pears."));
        // An undo that waits, as of a session that was switched, leaves the stored summary and the note as they are.
        let waiting = session.serve(&switched(session.request(&messages)));
        assert_eq!(waiting.action, "SOFT+");
        let noted = session.store.load(SESSION).unwrap().meta.carried_message;
        assert_eq!(
            noted.map(|carried| carried.message_id).as_deref(),
            Some("u3")
        );
        assert_eq!(place_of(&waiting, WORDS), None);
        for _ in 0..2 {
            let undone = session.pass(&messages);
            assert_eq!(undone.boundary_id, "a2#0");
            assert_eq!(place_of(&undone, WORDS), None);
        }

        // An undo that no message of the user's follows leaves the window without one, and the next summary ends behind
        // the number of the message that is gone.
        let session = Session::new(profile);
        let mut messages = window(WORDS);
        session.pass(&messages);
        session.summarize(&messages[1]);
        session.pass(&messages);
        session.summarize(&messages[4]);
        assert_eq!(place_of(&session.pass(&messages), WORDS), Some(2));
        messages.truncate(2);
        messages.extend(step(3));
        assert_eq!(session.pass(&messages).boundary_id, "a2#0");
        session.summarize(&messages[3]);
        for _ in 0..2 {
            let undone = session.pass(&messages);
            assert_eq!(undone.boundary_id, "t4#0");
            assert_eq!(undone.messages().len(), 2, "m0 and m1 alone");
        }

        let session = Session::new(profile);
        let mut messages = window(WORDS);
        session.pass(&messages);
        messages[2] = item("u3", 3, "Sort nothing.");
        session.pass(&messages);
        session.summarize(&messages[4]);
        for _ in 0..2 {
            let edited = session.pass(&messages);
            assert_eq!(edited.boundary_id, "t5#0");
            assert_eq!(place_of(&edited, WORDS), None);
            assert_eq!(edited.messages().len(), 2, "m0 and m1 alone");
        }
    }
}

/// The to-do pair stands behind m1 where the kept part holds no answer, and behind the kept answer that carries it
/// otherwise. Rejects a carried message that stands ahead of the pair where the summary ends on it and behind the pair
/// where it ends later, and one that stands behind the pair in each case.
#[test]
fn the_words_stand_behind_a_to_do_list_that_no_message_carries() {
    let todos =
        json!({ "todos": [{ "content": "Sort", "status": "pending", "priority": "high" }] });
    let mut plan = step(1);
    for (message, is_call) in plan.iter_mut().zip([true, false]) {
        match message.ck.content_mut()[0].kind_mut() {
            wire::BlockKind::ToolCall { name, input, .. } if is_call => {
                (*name, *input) = (TODO_TOOL.to_string(), todos.clone());
            }
            wire::BlockKind::ToolResult { tool_name, .. } => *tool_name = TODO_TOOL.to_string(),
            other => panic!("{other:?}"),
        }
    }
    for (end, is_answered) in [(2, false), (4, false), (4, true)] {
        let session = Session::new(SerializerProfile::OpencodeAiSdk);
        let mut messages = plan.to_vec();
        messages.push(item("u3", 3, WORDS));
        if end == 4 {
            messages.extend(step(4));
        }
        if is_answered {
            messages.extend(step(6));
        }
        session.pass(&messages);
        session.summarize(&messages[end]);
        for _ in 0..2 {
            let answer = session.pass(&messages);
            let roles = answer
                .messages()
                .iter()
                .map(|message| message.role.as_str());
            let roles: Vec<_> = roles.collect();
            let (expected, place) = if is_answered {
                let kept = ["assistant", "tool", "assistant", "tool"];
                ([&["user"; 3][..], &kept].concat(), 2)
            } else {
                (vec!["user", "user", "assistant", "tool", "user"], 4)
            };
            assert_eq!(roles, expected, "{end}");
            assert_eq!(place_of(&answer, WORDS), Some(place), "{end}");
        }
    }
}

/// Each text of the message has to stand in the tag rows, or none of it is served. Rejects a carried message that lacks a
/// part of what was typed, and one that brings a tool's result along whose call the summary took.
#[test]
fn a_message_of_two_texts_is_carried_whole_or_not_at_all() {
    const SECOND: &str = "Then sort the plums.";
    let mut messages = window(WORDS);
    messages[2]
        .ck
        .content_mut()
        .extend([text(" "), text(SECOND)]);
    let lose_text = "UPDATE tags SET source_bytes = x'' WHERE block_id = 'u3#2'";
    for (has_reduce, loses_a_text) in [(true, false), (true, true), (false, false)] {
        let session = Session {
            has_reduce,
            // OpenCode mints the rows without the tool as well, so the row without them is Pi's.
            ..Session::new(NATIVE[usize::from(!has_reduce)])
        };
        session.pass(&messages);
        if loses_a_text {
            let store = &session.store;
            let changed = store.with_fenced_conn_for_test(|tx| tx.execute(lose_text, []));
            assert_eq!(changed.unwrap(), 1);
        }
        session.summarize(&messages[4]);
        for _ in 0..2 {
            let answer = session.pass(&messages);
            let place = (has_reduce && !loses_a_text).then_some(2);
            for words in [WORDS, SECOND] {
                assert_eq!(
                    place_of(&answer, words),
                    place,
                    "{has_reduce} {loses_a_text}"
                );
            }
            let carried = answer.messages()[2..].iter();
            let carried: Vec<_> = carried.map(texts_of).collect();
            let whole = place.map(|_| vec![WORDS, SECOND]);
            assert_eq!(carried, Vec::from_iter(whole), "in order and no blank text");
        }
        // Rows that are lost behind the choice leave no message without a text.
        let lose_all = "UPDATE tags SET source_bytes = x'' WHERE block_id GLOB 'u3#*'";
        let store = &session.store;
        let changed = store.with_fenced_conn_for_test(|tx| tx.execute(lose_all, []));
        assert_eq!(changed.unwrap() > 0, has_reduce);
        assert_eq!(session.pass(&messages).messages().len(), 2);
    }

    let mut messages = vec![item("u1", 1, SECOND)];
    messages.extend(step(2));
    messages[2].ck.role = "user".to_string();
    messages[2].ck.content_mut().push(text(WORDS));
    let session = Session::new(SerializerProfile::ClaudeCodeAnthropic);
    session.pass(&messages);
    session.summarize(&messages[2]);
    let answer = session.pass(&messages);
    assert_eq!(answer.messages().len(), 2, "and no older words for them");

    // A result with a picture and no text of the user's is passed over, and the older words stay.
    let file = json!({ "type": "file", "mime": "image/png", "url": "data:image/png;base64,AAAA" });
    let row = opencode_row("x", "user", json!([file]));
    let picture = decoded(SerializerProfile::OpencodeAiSdk, vec![row]).remove(0);
    let mut messages = vec![item("u1", 1, WORDS)];
    messages.extend(step(2));
    messages[2].ck.role = "user".to_string();
    (messages[2].ck.content_mut()).extend(picture.ck.content().iter().cloned());
    let session = Session::new(SerializerProfile::ClaudeCodeAnthropic);
    session.pass(&messages);
    session.summarize(&messages[2]);
    assert_eq!(place_of(&session.pass(&messages), WORDS), Some(2));
}

/// The rows of the typed message, and the answer of the pass that renders a summary which ends past it with the answer
/// of the next pass.
fn behind_a_summary(
    profile: SerializerProfile,
    has_reduce: bool,
    is_subagent: bool,
) -> (Vec<String>, usize, [TransformResponse; 2]) {
    let session = Session {
        has_reduce,
        ..Session::new(profile)
    };
    let mut messages = window(WORDS);
    messages.extend(step(6));
    let pass = || {
        let mut request = session.request(&messages);
        request.is_subagent = is_subagent;
        session.serve(&request)
    };
    pass();
    session.summarize(&messages[4]);
    let answers = [pass(), pass()];
    let stored = session.store.load_tags_for_session(SESSION).unwrap().len();
    (session.stored_texts("u3"), stored, answers)
}

/// OpenCode's own configuration can take the tool from the user's session, and its plugin then reports it absent. The
/// rows are minted there as with the tool, so the words are carried, and no tag is rendered. Rejects a build that mints
/// no rows in OpenCode without the tool, one that renders a tag there, and one that mints them for Pi or for a
/// subagent, whose answers stay as they were.
#[test]
fn opencode_carries_the_words_where_its_configuration_took_the_tool() {
    let opencode = SerializerProfile::OpencodeAiSdk;
    let (with_the_tool, _, tagged) = behind_a_summary(opencode, true, false);
    assert!(json_of(tagged[0].messages()).contains('\u{a7}'));
    let (rows, _, answers) = behind_a_summary(opencode, false, false);
    assert_eq!(rows, [WORDS]);
    assert_eq!(
        rows, with_the_tool,
        "the store holds what it holds with the tool"
    );
    for answer in &answers {
        assert_eq!(place_of(answer, WORDS), Some(2));
        assert!(answer.messages()[2].meta.synthetic);
        assert!(!json_of(answer.messages()).contains('\u{a7}'));
    }
    // Pi and a subagent stay as they were, with no rows: Pi's words go under the summary, and a subagent's window is
    // served as it came, with the message that the harness sent.
    for (profile, is_subagent) in [(SerializerProfile::Pi, false), (opencode, true)] {
        let (_, stored, answers) = behind_a_summary(profile, false, is_subagent);
        assert_eq!(stored, 0, "{profile:?} {is_subagent}");
        for answer in &answers {
            let place = place_of(answer, WORDS);
            assert_eq!(place.is_some(), is_subagent, "{profile:?}");
            let own = place.map(|place| &answer.messages()[place].meta);
            let sent = own.and_then(|meta| meta.harness_id.as_deref());
            assert_eq!(sent, is_subagent.then_some("u3"), "{profile:?}");
        }
    }
}

/// The first text tells that the second one is a secret. Rejects texts that are masked each by itself alone.
#[test]
fn a_secret_across_two_texts_is_masked_in_each_answer() {
    // One that is cut in two shows only where the texts stand without a break, and no mark of one text covers it.
    let (cut, _) = crate::served_text::tests::older(WORDS);
    let at = cut.find("PHRASE=").unwrap();
    let mut messages = window(&cut[..at]);
    messages[2].ck.content_mut().push(text(&cut[at..]));
    let session = Session::new(SerializerProfile::OpencodeAiSdk);
    session.summarize(&messages[4]);
    for _ in 0..2 {
        let answer = session.pass(&messages);
        assert_eq!(answer.messages().len(), 2, "m0 and m1 alone");
    }

    let told = format!("{WORDS} The session token =");
    let value = "\"a plain part\"";
    assert_eq!(served_text::served(value), value);
    let mut messages = window(&told);
    messages[2].ck.content_mut().push(text(value));
    let mut session = Session::new(SerializerProfile::OpencodeAiSdk);
    session.summarize(&messages[4]);
    for _ in 0..3 {
        let answer = session.pass(&messages);
        let shown = [told.as_str(), "\"<REDACTED:token>\""];
        assert_eq!(texts_of(&answer.messages()[2]), shown);
        session = session.restarted();
    }
}

/// The rows of an OpenCode session without the tool are new with such a session, and the store scans each text by
/// itself. So there a message stores no text, and no pass carries it, where its texts as they came tell together of a
/// secret, with a break between them, or where the scan of one fails. A text that ends in its own secret tells nothing
/// of the next one: the rows keep both texts, and each pass serves the message as it does with the tool. Rejects a
/// build that stores the second text as it came, one that looks at the texts behind their masks, one that reads them
/// on without a break, and one that stores the text beside one whose scan fails.
#[test]
fn a_secret_across_two_texts_is_not_stored_without_the_tool() {
    let in_three_passes = |first: &str, second: &str, words: &str, has_reduce: bool| {
        let mut messages = window(first);
        messages[2].ck.content_mut().push(text(second));
        let mut session = Session::new(SerializerProfile::OpencodeAiSdk);
        session.has_reduce = has_reduce;
        session.summarize(&messages[4]);
        let places = [0; 3].map(|_| place_of(&session.pass(&messages), words));
        (session.stored_texts("u3"), places)
    };
    let texts = |texts: [&str; 2]| texts.map(String::from).to_vec();
    let nothing = (texts(["", ""]), [None; 3]);
    let (own, masked) = crate::served_text::tests::older(WORDS);
    let (ends, masked) = (
        own.trim_end_matches(" set"),
        masked.trim_end_matches(" set"),
    );
    let told = format!("{WORDS} The session token =");
    // The second text is a value by the word of the first, also where a part of it is a secret by itself.
    let inner = format!("\"correct {} horse\"", ends.rsplit(' ').next().unwrap());
    for value in ["\"a plain part\"", &inner] {
        assert_eq!(
            in_three_passes(&told, value, WORDS, false),
            nothing,
            "{value}"
        );
    }
    let as_before = (texts([&told, "\"a plain part\""]), [Some(2); 3]);
    assert_eq!(
        in_three_passes(&told, "\"a plain part\"", WORDS, true),
        as_before
    );
    // One secret can have another label in the whole than by itself: the store masks the key, and the sentence stays.
    let key = concat!("AKIA", "Q7RSTUVWXYZ23456");
    let labelled = in_three_passes(&told, key, WORDS, false);
    assert_eq!(labelled.0, texts([&told, "<AWS_ACCESS_KEY_ID_REDACTED>"]));
    assert_eq!(labelled, in_three_passes(&told, key, WORDS, true));
    // A break behind the passphrase is stored with it, and the pass that takes the texts in carries the message.
    let behind_a_break = in_three_passes(&format!("{ends}\n"), "And the plums.", "plums", false);
    assert_eq!(
        behind_a_break.0,
        texts([&format!("{masked}\n"), "And the plums."])
    );
    assert_eq!(behind_a_break.1[0], Some(2));
    for behind in ["And the plums.", "\"plumcakes\""] {
        let words = behind.trim_matches('"');
        let without = in_three_passes(ends, behind, words, false);
        assert_eq!(without.0, texts([masked, behind]), "{behind}");
        // The next text would run on from the secret, so the pass that takes the texts in carries none of them.
        assert_eq!(without.1[0], None, "{behind}");
        assert_eq!(
            without,
            in_three_passes(ends, behind, words, true),
            "{behind}"
        );
    }
    let fails = crate::served_text::tests::unscannable();
    assert_eq!(
        in_three_passes(&fails, "And the plums.", "plums", false),
        nothing
    );
}

/// Rejects a message that is served whole in the pass that takes its texts in, and without one of them behind it.
#[test]
fn a_text_that_the_store_does_not_keep_takes_its_message_along() {
    let long = "-".repeat(memory_store::MAX_DURABLE_TEXT_BYTES + 1);
    let (one, masked) = crate::served_text::tests::older("");
    let growth = 2_000 * (masked.len() - one.len());
    let filler = memory_store::MAX_DURABLE_TEXT_BYTES - 2_000 * one.len() - growth / 2;
    let grows = one.repeat(2_000) + &"-".repeat(filler);
    assert!(grows.len() < memory_store::MAX_DURABLE_TEXT_BYTES);
    for lost in [long, grows, crate::served_text::tests::unscannable()] {
        assert!(
            tokenizer::estimate_tokens(&lost) < 50_000,
            "within the bound"
        );
        let mut messages = window(WORDS);
        messages[2].ck.content_mut().push(text(&lost));
        let mut session = Session::new(SerializerProfile::OpencodeAiSdk);
        session.summarize(&messages[4]);
        for _ in 0..3 {
            let answer = session.pass(&messages);
            assert_eq!(answer.boundary_id, "t5#0");
            assert_eq!(answer.messages().len(), 2, "m0 and m1 alone");
            session = session.restarted();
        }
    }
}

/// A session can begin with the summaries that a harness brings, and its first pass renders them. Rejects a choice in a
/// pass alone that finds another end stored.
#[test]
fn the_words_stand_behind_a_summary_that_a_harness_brought() {
    let session = Session::new(SerializerProfile::OpencodeAiSdk);
    let messages = window(WORDS);
    let last = &messages[2];
    let brought = [comp(1, 1, last.ordinal as i64, &last.mid, "Sum 1.")];
    let boundary = format!("{}#0", last.mid);
    session
        .store
        .apply_authority_state_sync(memory_store::ModuleStateSyncRequest {
            session_id: SESSION,
            project_path: "git:proj",
            shadow_generation: 0,
            expected_shadow_seq: 0,
            seed_boundary_id: Some(&boundary),
            drop_seeds: &[],
            drop_seed_skipped: 0,
            strip_seeds: &[],
            strip_seed_skipped: 0,
            reasoning_cleared_through_tag: None,
            history_segments: &brought,
            workspace: None,
            workspace_present: true,
            last_todo_state: None,
            project_memory_epoch: None,
            pending_agent_drops: &[],
            pending_agent_drops_skipped: 0,
            user_hint_seeds: &[],
            auto_search_hint_skipped: 0,
            user_hints_replace_session: false,
            note_nudge_anchors: None,
            todo_synthetic_anchor: None,
            todo_synthetic_anchor_present: false,
            emergency_latches: None,
            pending_compaction_marker: None,
            deferred_execute_state: None,
            channel2_nudge_state: None,
            acked_watermarks: Value::Null,
        })
        .unwrap();
    let seeded = session.store.load(SESSION).unwrap().meta;
    assert_eq!(seeded.coverage_ordinal, Some(last.ordinal));
    for _ in 0..2 {
        let answer = session.pass(&messages);
        assert_eq!(answer.boundary_id, boundary);
        assert_eq!(place_of(&answer, WORDS), Some(2));
    }
}

/// Under a summary in use the words of the message that it ends on stay as it covered them, and what an edit gave the
/// message since comes behind them. Rejects a build that serves the edit in their place, one that serves them alone, one
/// that an edit takes them from, and one that shows an edit which nobody typed: the text of a command, a result whose
/// call the summary took, or a blank. The words go out behind the secret scan.
#[test]
fn an_edit_under_a_summary_in_use_comes_behind_the_words_that_it_covered() {
    const EDITED: &str = "Sort nothing.";
    const AGAIN: &str = "Sort the plums.";
    let (typed, kept) = crate::served_text::tests::older(WORDS);
    let edit = item("u3", 3, EDITED);
    let mut command = edit.clone();
    command.ck.content_mut()[0].not_typed = true;
    let mut result = tool_result("u3", 3, "call-0", "three pears");
    result.ck.role = "user".to_string();
    result.ck.content_mut().push(text(EDITED));
    let mut same_words = item("u3", 3, &typed);
    same_words.ck.content_mut()[0].not_typed = true;
    let edits = [
        (edit, Some(3)),
        (command, None),
        (result, None),
        (item("u3", 3, " "), None),
        (same_words, None),
    ];
    for (profile, (edit, place)) in NATIVE
        .into_iter()
        .flat_map(|profile| edits.clone().map(|edit| (profile, edit)))
    {
        let mut session = Session::new(profile);
        let mut messages = window(&typed);
        session.pass(&messages);
        session.summarize(&messages[2]);
        let covered = session.pass(&messages);
        assert_eq!(place_of(&covered, &typed), Some(2));
        messages[2] = edit;
        let behind: &[&str] = if place.is_some() {
            &["u3", "a4", "t5"]
        } else {
            &["a4", "t5"]
        };
        for _ in 0..3 {
            let answer = session.pass(&messages);
            assert_eq!(answer.boundary_id, "u3#0");
            assert_eq!(m0_bytes(&answer), m0_bytes(&covered));
            assert_eq!(place_of(&answer, &kept), Some(2));
            assert!(answer.messages()[2].meta.synthetic);
            assert_eq!(place_of(&answer, EDITED), place);
            assert_eq!(ids_behind(&answer, 2), behind);
            assert!(!json_of(answer.messages()).contains(&typed));
            session = session.restarted();
        }
        messages[2] = item("u3", 3, AGAIN);
        let answer = session.pass(&messages);
        assert_eq!(place_of(&answer, &kept), Some(2));
        assert_eq!(place_of(&answer, AGAIN), Some(3));
        assert_eq!(place_of(&answer, EDITED), None);
        messages[2] = item("u3", 3, &typed);
        let answer = session.pass(&messages);
        assert_eq!(json_of(answer.messages()), json_of(covered.messages()));
    }
}

/// An edit can bring a further text, which gets a row of its own, be it under the end of the summary or ahead of it in a
/// window from the first message. Rejects a build that takes such a text for one that the summary covered.
#[test]
fn a_text_that_an_edit_adds_is_none_of_the_covered_words() {
    const MORE: &str = "And the plums.";
    for (profile, end) in NATIVE.into_iter().flat_map(|of| [(of, 2), (of, 4)]) {
        let session = Session::new(profile);
        let mut messages = window(WORDS);
        session.pass(&messages);
        session.summarize(&messages[end]);
        session.pass(&messages);
        messages[2] = item("u3", 3, "Sort the apples.");
        messages[2].ck.content_mut().push(text(MORE));
        for _ in 0..3 {
            let answer = session.pass(&messages);
            assert_eq!(texts_of(&answer.messages()[2]), [WORDS]);
            let place = (end == 2).then_some(3);
            assert_eq!(place_of(&answer, "apples"), place);
            assert_eq!(place_of(&answer, MORE), place);
        }
    }
}

/// Rejects a build that serves an edited message as a pass had frozen the former one, and one that leaves the covered
/// words out with an edit that the window of the model cannot hold.
#[test]
fn an_edit_is_served_as_it_is_or_leaves_the_covered_words_alone() {
    for profile in NATIVE {
        let mut session = Session::new(profile);
        session.limit = 20_000;
        let mut messages = window(WORDS);
        session.pass(&messages);
        session.summarize(&messages[2]);
        session.pass(&messages);
        let loaded = session.store.load(SESSION).unwrap();
        let mut core = loaded.core.clone();
        (core.frozen_units).push(strip_unit("system_injected_block", "u3#0", "as it was"));
        (session.store)
            .commit(SESSION, loaded.row_version, &core, &loaded.meta)
            .unwrap();
        let frozen = session.pass(&messages);
        assert_eq!(place_of(&frozen, "as it was"), Some(2));

        messages[2] = item("u3", 3, "Sort the apples.");
        for _ in 0..2 {
            let answer = session.pass(&messages);
            assert_eq!(place_of(&answer, WORDS), Some(2));
            assert_eq!(place_of(&answer, "apples"), Some(3));
            assert_eq!(place_of(&answer, "as it was"), None);
        }
        messages[2] = item("u3", 3, &"plum ".repeat(21_000));
        let answer = session.pass(&messages);
        assert_eq!(place_of(&answer, WORDS), Some(2));
        assert_eq!(ids_behind(&answer, 2), ["a4", "t5"]);
    }
}

/// What the store holds of the carried message for it alone: the numbers and the texts.
fn own_words(session: &Session) -> Vec<(i64, String)> {
    let read = |tx: &storage::GuardedConn<'_>| {
        let sql = "SELECT tag_number, CAST(source_bytes AS TEXT) FROM tags
                    WHERE session_id = ?1 AND tag_number <= 0 ORDER BY tag_number DESC";
        let mut rows = tx.prepare(sql)?;
        let rows = rows.query_map([SESSION], |row| Ok((row.get(0)?, row.get(1)?)))?;
        rows.collect()
    };
    session.store.with_conn_for_test(read).unwrap()
}

/// No tag holds the covered words in Pi without the tool, nor those of a message that was edited between its first pass
/// and its summary: its row keeps the first text. Rejects a build that serves an edit alone there, one that serves such a
/// row as the covered words, one that stores them ahead of a summary, as they came, or beside the next summary, and one
/// whose tags count from another number for it.
#[test]
fn covered_words_that_no_tag_holds_are_stored_for_their_summary_alone() {
    const EDITED: &str = "Sort nothing.";
    let (covered, kept) = crate::served_text::tests::older("Sort the quinces.");
    for has_reduce in [false, true] {
        let mut session = Session::new(SerializerProfile::Pi);
        session.has_reduce = has_reduce;
        let mut messages = window(WORDS);
        session.pass(&messages);
        messages[2] = item("u3", 3, &covered);
        session.pass(&messages);
        assert_eq!(own_words(&session), []);
        session.summarize(&messages[2]);
        let rendered = session.pass(&messages);
        assert_eq!(place_of(&rendered, &covered), Some(2));
        assert_eq!(own_words(&session), [(0, kept.clone())]);
        messages[2] = item("u3", 3, EDITED);
        for _ in 0..3 {
            session = session.restarted();
            let answer = session.pass(&messages);
            assert_eq!(texts_of(&answer.messages()[2]), [&kept]);
            assert_eq!(place_of(&answer, EDITED), Some(3));
            assert_eq!(place_of(&answer, WORDS), None);
            assert_eq!(own_words(&session), [(0, kept.clone())]);
        }
        let tags = session.store.load_tags_for_session(SESSION).unwrap();
        let numbers = Vec::from_iter(tags.iter().map(|tag| tag.tag_number));
        let expected: &[i64] = if has_reduce { &[1, 2, 3, 4] } else { &[] };
        assert_eq!(numbers, expected);

        // The next summary ends behind the message, and an edit of it is none of a text that a tag holds.
        session.summarize(&messages[4]);
        let next = session.pass(&messages);
        assert_eq!(next.boundary_id, "t5#0");
        assert_eq!(next.messages().len(), 2, "m0 and m1 alone");
        assert_eq!(own_words(&session), []);
        assert_eq!(session.values_with("quinces"), 0);
    }
}

/// The stored words go with the folds and with the session, and a message of two texts has a row for each. Rejects a build
/// that leaves them behind a reset, an undo or a delete.
#[test]
fn the_stored_words_go_with_their_summary() {
    const MORE: &str = "And the plums.";
    for end in ["reset", "undo", "delete"] {
        let mut session = Session::new(SerializerProfile::Pi);
        session.has_reduce = false;
        let mut messages = window(WORDS);
        messages[2].ck.content_mut().push(text(MORE));
        session.pass(&messages);
        session.summarize(&messages[2]);
        session.pass(&messages);
        let stored = [(0, WORDS.to_string()), (-1, MORE.to_string())];
        assert_eq!(own_words(&session), stored);
        messages[2] = item("u3", 3, "Sort nothing.");
        let answer = session.pass(&messages);
        assert_eq!(texts_of(&answer.messages()[2]), [WORDS, MORE]);
        match end {
            "reset" => {
                let version = session.store.load(SESSION).unwrap().row_version;
                (session.store)
                    .reset_session_for_recomp(SESSION, version)
                    .unwrap();
            }
            "undo" => {
                messages.truncate(2);
                messages.push(item("u6", 3, "Leave the pears."));
                session.pass(&messages);
            }
            _ => {
                session.store.delete_session(SESSION, "git:proj").unwrap();
            }
        }
        assert_eq!(own_words(&session), [], "{end}");
        assert_eq!(session.values_with(MORE), 0, "{end}");
    }
}

/// Two texts of a message that tell of a secret together alone are not stored for it, and a session that gets the agent's
/// drops alone stores no text. There an edit goes out alone. Rejects a build that stores either.
#[test]
fn an_edit_stands_alone_where_the_store_may_not_have_the_covered_words() {
    const EDITED: &str = "Sort nothing.";
    for drops_alone in [false, true] {
        let mut session = Session::new(SerializerProfile::Pi);
        session.has_reduce = false;
        let first = match drops_alone {
            true => WORDS.to_string(),
            false => format!("{WORDS} The session token ="),
        };
        let mut messages = window(&first);
        if !drops_alone {
            messages[2].ck.content_mut().push(text("\"a plain part\""));
        }
        let serve = |messages: &[IngressMessage]| {
            let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
            ctx.agent_drops_alone = drops_alone;
            transform(&session.store, &session.request(messages), &ctx).unwrap()
        };
        serve(&messages);
        session.summarize(&messages[2]);
        assert_eq!(place_of(&serve(&messages), WORDS), Some(2));
        assert_eq!(own_words(&session), []);
        messages[2] = item("u3", 3, EDITED);
        let answer = serve(&messages);
        assert_eq!(place_of(&answer, EDITED), Some(2));
        assert_eq!(place_of(&answer, WORDS), None);
    }
}

/// A store of an earlier release names no carried message, though its summary covers one. Such a session is served as
/// before until its next summary, and one that carries nothing is stored as before. One of a build that noted no words
/// beside the message tells of none that the summary covered, so an edit goes out alone. Rejects a build that takes the
/// text of a tag for them.
#[test]
fn a_store_without_the_member_carries_nothing() {
    let stored_meta = |session: &Session| -> Value {
        let text: String = session
            .store
            .with_conn_for_test(|tx| {
                let sql = "SELECT CAST(meta AS TEXT) FROM cache_state WHERE session_id = ?1";
                tx.query_row(sql, [SESSION], |row| row.get(0))
            })
            .unwrap();
        serde_json::from_str(&text).unwrap()
    };
    let session = Session::new(SerializerProfile::Pi);
    let messages = window(WORDS);
    session.pass(&messages);
    assert!(stored_meta(&session).get("carried_message").is_none());
    session.summarize(&messages[4]);
    session.pass(&messages);
    let note = json!({ "message_id": "u3", "ordinal": 3, "stored_through": 4 });
    assert_eq!(stored_meta(&session)["carried_message"], note);
    session
        .store
        .with_fenced_conn_for_test(|tx| {
            tx.execute(
                "UPDATE cache_state SET meta = json_remove(meta, '$.carried_message') WHERE session_id = ?1",
                [SESSION],
            )
        })
        .unwrap();
    let session = session.restarted();
    for _ in 0..2 {
        let answer = session.pass(&messages);
        assert_eq!(place_of(&answer, WORDS), None);
        assert_eq!(answer.messages().len(), 2, "m0 and m1 alone");
    }

    let session = Session::new(SerializerProfile::Pi);
    let mut messages = window(WORDS);
    session.pass(&messages);
    session.summarize(&messages[2]);
    session.pass(&messages);
    let member =
        "UPDATE cache_state SET meta = json_remove(meta, '$.carried_message.stored_through')";
    (session.store)
        .with_fenced_conn_for_test(|tx| tx.execute(member, []))
        .unwrap();
    let session = session.restarted();
    assert_eq!(place_of(&session.pass(&messages), WORDS), Some(2));
    messages[2] = item("u3", 3, "Sort nothing.");
    let answer = session.pass(&messages);
    assert_eq!(place_of(&answer, "Sort nothing."), Some(2));
    assert_eq!(place_of(&answer, WORDS), None);
}

/// Behind a summary the row of a message is served, which holds the size of a given file where the list took `read`, also
/// once the list has changed. A rule that asks it for the window's own text, or for the cut one whatever the list is, carries
/// none. Where the summary ends on the message the window's own is served, so its whole text is counted. Nothing that stands
/// in the withheld file keeps the message out: not its length, in a model's smaller window either, not a mark that tells
/// of another writer, and not that it is blank, which in OpenCode leaves a part of white space alone.
#[test]
fn words_beside_a_withheld_file_are_carried_with_its_size() {
    let (small, large) = ("ten pears", &*"plum ".repeat(5_300));
    let marker = crate::chunk_text::OMO_INTERNAL_INITIATOR_MARKER;
    let size = |file: &str| Some(format!("[output withheld; bytes={}]", file.len()));
    let whole = || Some(small.to_owned());
    for (lists, file, end, holds) in [
        (["read", "read"], small, 4, size(small)),
        (["read", "bash"], small, 4, size(small)),
        (["bash", "bash"], small, 4, whole()),
        (["bash", "read"], small, 4, whole()),
        (["read", "read"], large, 2, None),
        (["bash", "bash"], large, 2, None),
        (["read", "read"], large, 4, size(large)),
        (["bash", "bash"], large, 4, None),
        (["read", "read"], marker, 4, size(marker)),
        (["read", "read"], marker, 2, Some(marker.to_owned())),
        (["read", "read"], "\n", 4, size("\n")),
        (["bash", "bash"], "\n", 4, Some(WORDS.to_owned())),
    ] {
        for profile in NATIVE {
            let row = if profile == SerializerProfile::Pi {
                let given = format!("<file name=\"/w/a.md\">\n{file}\n</file>\n{WORDS}");
                pi_text("u3", "user", &given)
            } else {
                let line = crate::codec::opencode::READ_OF_A_GIVEN_FILE;
                let part = |text: &str, is_own: bool| json!({ "type": "text", "text": text, "synthetic": is_own });
                let parts = [part(WORDS, false), part(line, true), part(file, true)];
                opencode_row("u3", "user", json!(parts))
            };
            let mut messages = window(WORDS);
            messages[2].ck = decoded(profile, vec![row]).remove(0).ck;
            let mut session = Session::new(profile);
            session.limit = 20_000;
            let serve = |session: &Session, name: &str| {
                let (mut request, tools) = (session.request(&messages), listed(name));
                request.transient_tools = tools.clone();
                let mut ctx = pctx("git:proj", "/nonexistent-docs", 1);
                ctx.transient_tools = &tools;
                transform(&session.store, &request, &ctx).unwrap()
            };
            serve(&session, lists[0]);
            session.summarize(&messages[end]);
            // The person goes over to a model whose window the large file is over, back, and over again.
            for limit in [5_000, 20_000, 5_000] {
                session.limit = limit;
                let answer = serve(&session, lists[1]);
                let case = format!("{profile:?} {lists:?} {} {end} {limit}", file.len());
                let place = holds.as_ref().map(|_| 2);
                assert_eq!(place_of(&answer, WORDS), place, "{case}");
                let answer = json_of(answer.messages());
                for (text, is_in) in [
                    (holds.as_deref().unwrap_or(""), true),
                    (small, holds == whole()),
                    ("plum plum", false),
                    (marker, end == 2 && file == marker),
                ] {
                    assert_eq!(answer.contains(text), is_in, "{case}: {answer}");
                }
            }
        }
    }
}
