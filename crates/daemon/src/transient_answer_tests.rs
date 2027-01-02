//! The model's first answer to a transient result: which message it is, and that no row, summary, source, memory or note
//! keeps anything of it. Each planted value is made-up text.

use super::transient_tests::{
    AT_MS, SESSION, VAULT, copy_each_retained_publication, counts_in_host_status, digest_of,
    found_below, hex, keeping, listed, opencode_row, pi_row, settled, store_file,
};
use super::*;
use crate::injection::id_digest;
use crate::transform::tests::req;
use crate::transient::{LastWindow, TRANSIENT_DIGEST, TransientAnswers, place_of};
use memory_store::BlockIdentity;

/// One message of a window, in the words of the table below: `ask`, `say`, `call <tool>`, `say, call <tool>`, `result
/// <tool>`, `run <tool>` for one that the provider ran, OpenCode's own `summary`, and a step that ended ahead of its answer, `refused`, `aborted`, `killed` or `null`, each with the words that it had
/// come to. `denied` is a request that Pi's provider refused, and `replied` a step of the model behind the message ahead of it. `broke` ends one step and breaks off in the next, `line` or `subtask` and `ran` are what OpenCode writes of a
/// command that the person ran, and `bare` is a text of Pi's in the place of a list.
fn row(harness: &str, id: &str, shown: &str) -> Value {
    let text = |words: &str| json!({ "type": "text", "text": words });
    let (kind, rest) = shown.split_once(' ').unwrap_or((shown, ""));
    if harness == "pi" {
        let assistant = |stop: &str, content: Vec<Value>| json!({ "role": "assistant", "stopReason": stop, "timestamp": AT_MS, "content": content });
        return pi_row(
            id,
            match kind {
                "ask" => json!({ "role": "user", "content": "ask", "timestamp": AT_MS }),
                "result" => {
                    let call = format!("c-{rest}");
                    json!({ "role": "toolResult", "toolCallId": call, "toolName": rest, "isError": false,
                        "content": [text("made")], "timestamp": AT_MS })
                }
                "refused" => assistant("error", vec![text("half")]),
                "aborted" => assistant("aborted", vec![text("half")]),
                "nothing" => assistant("stop", vec![]),
                "denied" => assistant("error", vec![]),
                "bare" => {
                    json!({ "role": "assistant", "stopReason": "stop", "timestamp": AT_MS, "content": "made" })
                }
                _ => {
                    let part = |part: &str| match part.split_once(' ') {
                        Some((_, tool)) => {
                            json!({ "type": "toolCall", "id": format!("c-{tool}"), "name": tool, "arguments": { "command": "made" } })
                        }
                        None if part == "step" => json!({ "type": "step-start" }),
                        None => text(part),
                    };
                    assistant("stop", shown.split(", ").map(part).collect())
                }
            },
        );
    }
    let step = |part: &str| match part.split_once(' ') {
        None if part == "step" => json!({ "type": "step-start" }),
        None if part == "end" => json!({ "type": "step-finish", "reason": "stop" }),
        None => text(part),
        Some((kind, tool)) => {
            json!({ "type": "tool", "callID": format!("{id}-{tool}"), "tool": tool, "metadata": { "providerExecuted": kind == "run" }, "state": {
                "status": "completed", "title": "", "metadata": {}, "input": { "command": "made" }, "output": "made",
                "time": { "start": AT_MS, "end": AT_MS } } })
        }
    };
    let parts = |shown: &str| json!(shown.split(", ").map(step).collect::<Vec<_>>());
    let mut row = match kind {
        "ask" => return opencode_row(id, "user", AT_MS, parts("ask")),
        "compacted" => return opencode_row(id, "user", AT_MS, json!([{ "type": "compaction" }])),
        "line" => {
            let line = json!([{ "type": "text", "text": "ran by the user", "synthetic": true }]);
            return opencode_row(id, "user", AT_MS, line);
        }
        "subtask" => {
            let run = json!([{ "type": "subtask", "prompt": "made", "agent": "made", "description": "made" }]);
            return opencode_row(id, "user", AT_MS, run);
        }
        "ran" => opencode_row(id, "assistant", AT_MS, parts("call bash")),
        "nothing" => opencode_row(id, "assistant", AT_MS, json!([])),
        "replied" => opencode_row(id, "assistant", AT_MS, parts("step, say")),
        "broke_behind_a_call" => opencode_row(
            id,
            "assistant",
            AT_MS,
            parts("step, say, call lathe, end, step, half"),
        ),
        "broke" => opencode_row(id, "assistant", AT_MS, parts("step, say, end, step, half")),
        "refused" | "aborted" | "killed" | "null" => {
            opencode_row(id, "assistant", AT_MS, parts("step, half"))
        }
        _ => opencode_row(id, "assistant", AT_MS, parts(shown)),
    };
    let info = row["info"].as_object_mut().unwrap();
    match kind {
        "refused" | "broke" | "broke_behind_a_call" => {
            _ = info.insert("error".into(), json!({ "name": "APIError" }))
        }
        "ran" | "replied" => {
            let number: usize = id[1..].parse().unwrap();
            info.insert("parentID".into(), json!(format!("m{}", number - 1)));
        }
        "null" => {
            _ = info["time"]
                .as_object_mut()
                .unwrap()
                .insert("completed".into(), Value::Null)
        }
        "aborted" => _ = info.insert("error".into(), json!({ "name": "MessageAbortedError" })),
        "killed" => _ = info["time"].as_object_mut().unwrap().remove("completed"),
        "summary" => info.extend([
            ("summary".into(), json!(true)),
            ("finish".into(), json!("stop")),
        ]),
        _ => {}
    }
    row
}

/// The messages that the codec of `harness` makes of `rows`.
fn derived(harness: &str, rows: &[Arc<Value>]) -> Vec<Arc<IngressMessage>> {
    let messages = match harness {
        "pi" => codec::pi::derive_pi_window(rows).unwrap(),
        _ => {
            let none = transient::TransientTools::none();
            codec::opencode::derive_opencode_window(rows, none).unwrap()
        }
    };
    messages.into_iter().map(Arc::new).collect()
}

/// The window `shown` of `harness`, its messages named `m0`, `m1` and on from `first`.
fn window(
    harness: &str,
    first: usize,
    shown: &[&str],
) -> (Vec<Arc<IngressMessage>>, Vec<Arc<Value>>) {
    let named = shown.iter().zip(first..);
    let rows: Vec<_> = named
        .map(|(shown, number)| Arc::new(row(harness, &format!("m{number}"), shown)))
        .collect();
    (derived(harness, &rows), rows)
}

/// The ids of the blocks that `answers` withholds of `messages`.
fn withheld(answers: &TransientAnswers, messages: &[Arc<IngressMessage>]) -> Vec<String> {
    let blocks = messages.iter().flat_map(|message| {
        (0..message.ck.content().len()).map(|index| (message.mid.clone(), index))
    });
    blocks
        .filter(|(mid, index)| answers.hold(mid, *index))
        .map(|(mid, index)| format!("{mid}#{index}"))
        .collect()
}

/// Each window with the blocks of it that are transient answers, and whether a transient result waits for one at its end,
/// worked by hand from the rule: the first assistant message, or step, that the model made behind the result, and the
/// steps that broke off ahead of it.
#[test]
fn the_first_answer_behind_a_transient_result_is_transient_and_no_later_one() {
    // The case; its harness; the window; what is withheld; whether an answer is still to come.
    let table = "
        a tool that is not listed; pi; ask | call lathe | result lathe | say; ; false
        a listed result ahead of another one, and the person's message; pi; ask | call vault, call lathe | result vault | result lathe | ask | say | say; m5#0; false
        two listed results and one answer; pi; ask | call vault, call crane | result vault | result crane | say | say; m4#0; false
        an answer in a bare text, which has no block; pi; call vault | result vault | bare | say; ; false
        a refused request of Pi's, which leaves no part; pi; call vault | result vault | denied | ask | say; m4#0; false
        an answer of no part at all; pi; call vault | result vault | nothing | ask | say; ; false
        a part of Pi's under the name of a mark of OpenCode's; pi; call vault | result vault | say, step, say | say; m2#0 m2#1 m2#2; false
        a refused and an aborted step between; pi; ask | call vault | result vault | refused | ask | aborted | ask | say | ask | say; m3#0 m5#0 m7#0; false
        the answer calls a listed tool; pi; call vault | result vault | say, call vault | result vault | say | ask | say; m2#0 m2#1 m4#0; false
        the answer calls the to-do tool, which is listed; pi; call vault | result vault | call todowrite | result todowrite | say | say; m2#0 m3#0 m4#0; false
        the answer calls another tool; pi; call vault | result vault | say, call lathe | result lathe | say; m2#0 m2#1; false
        the text ahead of the call is of the step that made it; opencode; ask | step, say, call vault, call lathe; ; true
        two steps in one message; opencode; ask | step, say, call vault, step, say, step, say; m1#4 m1#5; false
        a call behind the listed one in the answer that makes both; opencode; step, call vault | step, say, call vault, call lathe | step, say | step, say; m1#0 m1#1 m1#2 m1#4 m2#0 m2#1; false
        a tool that the provider ran, alone and behind a call of the same step; opencode; step, run crane, say | step, say | step, call vault, run crane, say | step, say; m0#3 m2#5 m3#0 m3#1; false
        a tool that the provider ran, with nothing said behind it in its step; opencode; step, say, run crane, end | step, say; m0#4 m1#0 m1#1; false
        a killed step behind an earlier summary, which the window leaves out; opencode; ask | step, say | summary | step, call vault | killed | ask | step, say; m4#0 m4#1 m6#0 m6#1; false
        a step whose end is null; opencode; step, call vault | null | ask | step, say; m1#0 m1#1 m3#0 m3#1; false
        an answer with an end of its own, ahead of a step that broke off in the same message; opencode; step, call vault | broke | step, say; m1#0 m1#1 m1#2; false
        a command that the person ran behind a refused step; opencode; step, call vault | refused | line | ran | ask | step, say; m1#0 m1#1 m5#0 m5#1; false
        an unlisted call in a step with an end of its own, ahead of a step that broke off in the same message; opencode; ask | broke_behind_a_call | step, say; ; false
        a step of the model behind a command that the person ran; opencode; step, call vault | refused | line | replied | step, say; m1#0 m1#1 m3#0 m3#1; false
        a command that the person ran in a subagent; opencode; step, call vault | refused | subtask | ran | step, say; m1#0 m1#1 m4#0 m4#1; false
        a durable step that calls the to-do tool, which is listed; opencode; ask | step, say, call todowrite | step, say | step, say; m2#0 m2#1; false
        a refused request that left no part and no error; opencode; step, call vault | nothing | ask | step, say; m3#0 m3#1; false
        a refused and an aborted step, and no answer yet; opencode; step, call vault | refused | ask | aborted | ask; m1#0 m1#1 m3#0 m3#1; true
    ";
    let tools = listed(&[VAULT, "crane", "todowrite"]);
    for row in table.trim().lines() {
        let cells: Vec<&str> = row.split(';').map(str::trim).collect();
        let [case, harness, shown, expected, is_awaited] = cells[..] else {
            panic!("{row}");
        };
        let shown: Vec<&str> = shown.split(" | ").collect();
        let case = format!("{harness}: {case}");
        let (messages, native) = window(harness, 0, &shown);
        let walk = |known: &BTreeMap<String, Vec<BlockIdentity>>, tools| {
            TransientAnswers::of(&messages, &native, tools, known, LastWindow::default())
        };
        let answers = walk(&BTreeMap::new(), &tools);
        assert_eq!(withheld(&answers, &messages).join(" "), expected, "{case}");
        let newest = place_of(&messages.last().unwrap().mid);
        let waits_behind = (is_awaited == "true").then_some(newest);
        assert_eq!(answers.waits_behind, waits_behind, "{case}");
        if let Some(at) = shown.iter().position(|shown| *shown == "bare") {
            assert!(answers.include(&messages[at].mid), "{case}");
            let (cut, count) = answers.cut_from(native.clone(), SerializerProfile::Pi, &tools);
            assert_eq!(
                (&cut[at]["message"]["content"], count),
                (&Value::Null, 1),
                "{case}"
            );
        }
        // The rows that the pass stores give the same classes to the pass run again.
        let projection = wire::MessageProjection::new(&messages).with_answers(&answers);
        let known = projection.project(&tools).unwrap().identity_by_mid;
        assert_eq!(walk(&known, &tools), answers, "{case}, again");
        let none = listed(&[]);
        let emptied = walk(&known, &none);
        let words = messages.iter().flat_map(|message| {
            let blocks = known.get(&message.mid).into_iter().flatten();
            let blocks = blocks.take(message.ck.content().len());
            let words = blocks
                .enumerate()
                .filter(|(_, block)| block.byte_fingerprint == TRANSIENT_DIGEST);
            words
                .map(|(index, _)| format!("{}#{index}", message.mid))
                .collect::<Vec<_>>()
        });
        assert_eq!(
            withheld(&emptied, &messages),
            words.collect::<Vec<_>>(),
            "{case}, no list"
        );
        assert_eq!(
            emptied.waits_behind, answers.waits_behind,
            "{case}, no list"
        );
        // What a list that cannot be read leaves of the window comes back whole where the repaired list names no tool, and
        // what the table withholds stays out where it names these.
        let every = transient::TransientTools::every();
        let all = walk(&BTreeMap::new(), &every);
        let projection = wire::MessageProjection::new(&messages).with_answers(&all);
        let left = projection.project(&every).unwrap().identity_by_mid;
        let again = wire::MessageProjection::new(&messages).with_answers(&walk(&left, &every));
        assert_eq!(
            again.project(&every).unwrap().identity_by_mid,
            left,
            "{case}, again"
        );
        assert_eq!(walk(&left, &every).waits_behind, all.waits_behind, "{case}");
        for (repaired, expected, is_awaited) in
            [(&none, "", "false"), (&tools, expected, is_awaited)]
        {
            let first = id_digest("m0");
            let last = LastWindow {
                waits_behind: all.waits_behind.as_deref(),
                first: Some(&first),
                ..LastWindow::default()
            };
            let answers = TransientAnswers::of(&messages, &native, repaired, &left, last);
            assert_eq!(
                withheld(&answers, &messages).join(" "),
                expected,
                "{case}, repaired: {repaired:?}"
            );
            assert_eq!(
                answers.waits_behind.is_some(),
                is_awaited == "true",
                "{case}, repaired: {repaired:?}"
            );
            if let Some(at) = shown.iter().position(|shown| *shown == "bare") {
                let is_answer = answers.include(&messages[at].mid);
                assert_eq!(
                    is_answer,
                    !expected.is_empty() || repaired == &tools,
                    "{case}"
                );
            }
        }
        // A message that the harness or the daemon made in the model's place answers nothing.
        if case == "pi: two listed results and one answer" {
            for is_marked in [true, false] {
                let mut made = messages.clone();
                let message = &mut Arc::make_mut(&mut made[4]).ck;
                message.meta.synthetic = is_marked;
                if !is_marked {
                    let call = json!({ "kind": { "type": "tool_call", "id": "synthetic_todo_1", "name": "todowrite", "input": {} } });
                    *message.content_mut() = vec![serde_json::from_value(call).unwrap()];
                }
                let last = LastWindow::default();
                let answers = TransientAnswers::of(&made, &native, &tools, &BTreeMap::new(), last);
                assert_eq!(withheld(&answers, &made), ["m5#0"], "{is_marked}");
            }
        }
    }
}

/// What the pass ahead of this one left decides where the result itself is gone: a fold that ends on a result leaves the
/// answer to come, a turn that the user took back leaves none, and an answer that a pass has withheld stays one.
#[test]
fn an_answer_is_known_behind_a_fold_and_a_later_pass() {
    let tools = listed(&[VAULT]);
    let stored = |rows: &[[&str; 3]]| -> BTreeMap<String, Vec<BlockIdentity>> {
        let row = |[mid, kind_tag, word]: &[&str; 3]| {
            let (word, unread_list) = match word.strip_suffix(", unread") {
                Some(word) => (word, true),
                None => (*word, false),
            };
            let block = BlockIdentity {
                kind_tag: kind_tag.to_string(),
                byte_fingerprint: word.to_string(),
                unread_list,
            };
            (mid.to_string(), block)
        };
        let mut stored = BTreeMap::<_, Vec<_>>::new();
        for (mid, block) in rows.iter().map(row) {
            stored.entry(mid).or_default().push(block);
        }
        stored
    };
    let (kept, none) = (stored(&[["m3", "text", "a digest"]]), stored(&[]));
    let (digest, word) = ("a digest", TRANSIENT_DIGEST);
    let kinds = ["opaque", "tool_call", "tool_result", "opaque", "text"];
    let words = [digest, digest, word, word, word];
    let two_steps = stored(&[0, 1, 2, 3, 4].map(|at| ["m3", kinds[at], words[at]]));
    // The window from `m3` on, the stored identities, the message behind which the last pass left the answer to come, and the
    // first one of the array that it had.
    let table = [
        (
            "the fold ends on another tool's result of the run",
            ["pi", "m0"],
            "result lathe | say | ask | say",
            &kept,
            Some("m3"),
            "m4#0",
            false,
        ),
        (
            "the fold ends on a result, and none has answered",
            ["pi", "m0"],
            "result lathe | ask",
            &kept,
            Some("m3"),
            "",
            true,
        ),
        (
            "the fold ends on the result of an answer's to-do call",
            ["pi", "m0"],
            "result todowrite | say",
            &stored(&[["m3", "tool_result", TRANSIENT_DIGEST]]),
            None,
            "m3#0",
            false,
        ),
        (
            "an extension took the result out, behind an earlier step",
            ["pi", "m0"],
            "ask | call lathe | result lathe | say | ask",
            &stored(&[["m6", "text", TRANSIENT_DIGEST]]),
            None,
            "m6#0",
            false,
        ),
        (
            "an extension took the result out, behind an answer's to-do list",
            ["pi", "m0"],
            "call vault | result vault | call todowrite | result todowrite | say",
            &stored(&[
                ["m5", "tool_call", TRANSIENT_DIGEST],
                ["m6", "tool_result", TRANSIENT_DIGEST],
                ["m7", "text", TRANSIENT_DIGEST],
            ]),
            None,
            "m5#0 m6#0 m7#0",
            false,
        ),
        (
            "the tool is no longer listed, and the window shows its result",
            ["pi", "m0"],
            "ask | call lathe | result lathe | say",
            &stored(&[
                ["m5", "tool_result", TRANSIENT_DIGEST],
                ["m6", "text", TRANSIENT_DIGEST],
            ]),
            None,
            "m5#0 m6#0",
            false,
        ),
        (
            "the first block of the answer was taken out",
            ["pi", "m0"],
            "ask | say | say",
            &stored(&[
                ["m4", "reasoning", TRANSIENT_DIGEST],
                ["m4", "text", TRANSIENT_DIGEST],
            ]),
            None,
            "m4#0",
            false,
        ),
        (
            "a block was put behind the answer",
            ["pi", "m0"],
            "ask | say, call lathe | say",
            &stored(&[["m4", "text", TRANSIENT_DIGEST]]),
            None,
            "m4#0 m4#1",
            false,
        ),
        (
            "the answer is the second step of its message",
            ["opencode", "m0"],
            "step, say, step, say | step, say",
            &stored(&[
                ["m3", "opaque", "a digest"],
                ["m3", "text", "a digest"],
                ["m3", "opaque", TRANSIENT_DIGEST],
                ["m3", "text", TRANSIENT_DIGEST],
            ]),
            None,
            "m3#2 m3#3",
            false,
        ),
        (
            "the user took the very first turn back",
            ["pi", "m0"],
            "ask",
            &none,
            Some("m2"),
            "",
            false,
        ),
        (
            "the user took the turn back",
            ["pi", "m0"],
            "ask | say | ask | say",
            &kept,
            Some("m9"),
            "",
            false,
        ),
        (
            "the user took the turn back, and the harness folds",
            ["opencode", "m4"],
            "compacted | ask | step, say",
            &none,
            Some("m9"),
            "",
            false,
        ),
        (
            "the harness put its own summary in the place of the window",
            ["opencode", "m0"],
            "ask | summary | ask | step, say",
            &none,
            Some("m2"),
            "m6#0 m6#1",
            false,
        ),
        (
            "the step ahead of the answer was taken out of its message",
            ["opencode", "m0"],
            "step, say | ask",
            &two_steps,
            None,
            "m3#0 m3#1",
            false,
        ),
        (
            "a part ahead of a withheld result was taken out",
            ["opencode", "m0"],
            "step, call lathe | ask",
            &stored(&[
                ["m3", "opaque", digest],
                ["m3", "text", digest],
                ["m3", "tool_call", digest],
                ["m3", "tool_result", word],
            ]),
            None,
            "m3#2",
            true,
        ),
        (
            "a part was put ahead of a withheld result",
            ["opencode", "m0"],
            "step, say, call lathe | ask",
            &stored(&[
                ["m3", "opaque", digest],
                ["m3", "tool_call", digest],
                ["m3", "tool_result", word],
            ]),
            None,
            "m3#3",
            true,
        ),
        (
            "the text of an answer was taken out, and the result of its call is kept",
            ["opencode", "m0"],
            "step, call lathe | step, say",
            &stored(&[
                ["m3", "opaque", word],
                ["m3", "text", word],
                ["m3", "tool_call", word],
                ["m3", "tool_result", digest],
            ]),
            None,
            "m3#0 m3#1",
            false,
        ),
        (
            "the list was repaired once the result of a listed tool had left the window",
            ["pi", "m0"],
            "ask | say | say",
            &stored(&[["m4", "text", "transient, unread"]]),
            None,
            "m4#0",
            false,
        ),
        (
            "the list was repaired once a fold had taken the first of two results",
            ["pi", "m0"],
            "result lathe | say | ask | say",
            &stored(&[
                ["m3", "tool_result", "transient, unread"],
                ["m4", "text", "transient, unread"],
            ]),
            None,
            "m4#0",
            false,
        ),
        (
            "the list was repaired, and the window shows the result of a tool that it does not name",
            ["pi", "m0"],
            "ask | call lathe | result lathe | say",
            &stored(&[
                ["m5", "tool_result", "transient, unread"],
                ["m6", "text", "transient, unread"],
            ]),
            Some("m5"),
            "",
            false,
        ),
        (
            "the list was repaired, and the digest of the result had stood",
            ["pi", "m0"],
            "ask | call lathe | result lathe",
            &stored(&[["m5", "tool_result", "its own, unread"]]),
            Some("m5"),
            "",
            false,
        ),
        (
            "the list was repaired, and another result stands in the place of the one whose digest had stood",
            ["pi", "m3"],
            "ask | call lathe | result lathe | say",
            &stored(&[
                ["m5", "tool_result", "a digest, unread"],
                ["m6", "text", "transient, unread"],
            ]),
            None,
            "m6#0",
            false,
        ),
        (
            "the list was repaired, and the message has gone on by two steps behind the result that was waited on",
            ["opencode", "m3"],
            "step, say, call lathe, end, step, say, end, step, say, end | ask | step, say",
            &stored(&[
                ["m3", "opaque", "a digest"],
                ["m3", "text", "a digest"],
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_result", "transient, unread"],
                ["m3", "opaque", "a digest"],
            ]),
            Some("m3"),
            "",
            false,
        ),
        (
            "the list was repaired, and no pass has stored the answer behind a step one of whose results is gone",
            ["pi", "m3"],
            "call lathe, call crane | result lathe | say | say",
            &stored(&[["m4", "tool_result", "transient, unread"]]),
            Some("m4"),
            "m5#0",
            false,
        ),
        (
            "the list was repaired once the result had left the window, and the answer to it calls two tools",
            ["opencode", "m0"],
            "step, say, call lathe, call anvil | step, say",
            &stored(&[
                ["m3", "opaque", "transient, unread"],
                ["m3", "text", "transient, unread"],
                ["m3", "tool_call", "transient, unread"],
                ["m3", "tool_result", "transient, unread"],
                ["m3", "tool_call", "transient, unread"],
                ["m3", "tool_result", "transient, unread"],
                ["m4", "opaque", "transient, unread"],
                ["m4", "text", "transient, unread"],
            ]),
            None,
            "m3#0 m3#1 m3#2 m3#4",
            false,
        ),
        (
            "the list was repaired behind the harness's own compaction, and the answer is to a command of the person's too",
            ["opencode", "m4"],
            "compacted | summary | line | ran | step, say",
            &stored(&[
                ["m6", "tool_call", "a digest"],
                ["m6", "tool_result", "transient, unread"],
                ["m7", "opaque", "transient, unread"],
                ["m7", "text", "transient, unread"],
            ]),
            None,
            "m7#0 m7#1",
            false,
        ),
        (
            "the list was repaired, and the window shows the result of the first of two answers alone",
            ["pi", "m3"],
            "call lathe | result lathe | say | ask | say",
            &stored(&[
                ["m4", "tool_result", "transient, unread"],
                ["m5", "text", "transient, unread"],
                ["m7", "text", "transient, unread"],
            ]),
            None,
            "m7#0",
            false,
        ),
        (
            "the list was repaired, and the answer to come is to a result behind the one that the window shows",
            ["pi", "m3"],
            "call lathe | result lathe | say | ask",
            &stored(&[
                ["m4", "tool_result", "transient, unread"],
                ["m5", "text", "transient, unread"],
            ]),
            Some("m6"),
            "",
            true,
        ),
        (
            "the list was repaired behind a fold, and a message of no part stands ahead of a command of the person's",
            ["opencode", "m0"],
            "nothing | line | ran | step, say",
            &stored(&[
                ["m5", "tool_call", "a digest"],
                ["m5", "tool_result", "transient, unread"],
                ["m6", "opaque", "transient, unread"],
                ["m6", "text", "transient, unread"],
            ]),
            None,
            "m6#0 m6#1",
            false,
        ),
        (
            "the list was repaired behind a fold, and a step that says nothing stands ahead of a command of the person's",
            ["opencode", "m0"],
            "step, end | line | ran | step, say",
            &stored(&[
                ["m5", "tool_call", "a digest"],
                ["m5", "tool_result", "transient, unread"],
                ["m6", "opaque", "transient, unread"],
                ["m6", "text", "transient, unread"],
            ]),
            None,
            "m6#0 m6#1",
            false,
        ),
        (
            "the list was repaired, and the window has one of two results of the step",
            ["pi", "m3"],
            "call lathe, call crane | result lathe | say | say",
            &stored(&[
                ["m4", "tool_result", "transient, unread"],
                ["m5", "text", "transient, unread"],
            ]),
            None,
            "m5#0",
            false,
        ),
        (
            "the list was repaired, and the message has one of the two parts of tools that it had",
            ["opencode", "m3"],
            "step, call lathe | step, say | step, say",
            &stored(&[
                ["m3", "opaque", "a digest"],
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_result", "transient, unread"],
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_result", "transient, unread"],
                ["m4", "opaque", "transient, unread"],
                ["m4", "text", "transient, unread"],
            ]),
            None,
            "m4#0 m4#1",
            false,
        ),
        (
            "the list was repaired, the message has one of its two parts of tools, and no pass has stored the answer",
            ["opencode", "m3"],
            "step, call lathe | step, say | step, say",
            &stored(&[
                ["m3", "opaque", "a digest"],
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_result", "transient, unread"],
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_result", "transient, unread"],
            ]),
            Some("m3"),
            "m4#0 m4#1",
            false,
        ),
        (
            "the list was repaired, and texts stand in the place of one of the two parts of tools that the message had",
            ["opencode", "m3"],
            "step, call lathe, say, say | step, say | step, say",
            &stored(&[
                ["m3", "opaque", "a digest"],
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_result", "transient, unread"],
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_result", "transient, unread"],
                ["m4", "opaque", "transient, unread"],
                ["m4", "text", "transient, unread"],
            ]),
            None,
            "m4#0 m4#1",
            false,
        ),
        (
            "the list was repaired, and the message of the result shows fewer blocks than its row, each part of a tool among them",
            ["opencode", "m3"],
            "step, call lathe | step, say | step, say",
            &stored(&[
                ["m3", "opaque", "a digest"],
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_result", "transient, unread"],
                ["m3", "text", "a digest"],
                ["m4", "opaque", "transient, unread"],
                ["m4", "text", "transient, unread"],
            ]),
            None,
            "m4#0 m4#1",
            false,
        ),
        (
            "the list was repaired, and a part of a tool is gone ahead of a command of the person's",
            ["opencode", "m3"],
            "step, say | line | ran | step, say",
            &stored(&[
                ["m3", "opaque", "a digest"],
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_result", "transient, unread"],
                ["m5", "tool_call", "a digest"],
                ["m5", "tool_result", "transient, unread"],
                ["m6", "opaque", "transient, unread"],
                ["m6", "text", "transient, unread"],
            ]),
            None,
            "m6#0 m6#1",
            false,
        ),
        (
            "the list was repaired, and a command of the person's has lost one of its two parts",
            ["opencode", "m3"],
            "step, call lathe | line | ran | step, say",
            &stored(&[
                ["m3", "opaque", "a digest"],
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_result", "transient, unread"],
                ["m5", "tool_call", "a digest"],
                ["m5", "tool_result", "transient, unread"],
                ["m5", "tool_call", "a digest"],
                ["m5", "tool_result", "transient, unread"],
                ["m6", "opaque", "transient, unread"],
                ["m6", "text", "transient, unread"],
            ]),
            None,
            "m6#0 m6#1",
            false,
        ),
        (
            "the list was repaired, and a step that broke off has lost its part, ahead of a command of the person's",
            ["opencode", "m3"],
            "aborted | line | ran | step, say",
            &stored(&[
                ["m3", "opaque", "a digest"],
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_result", "transient, unread"],
                ["m5", "tool_call", "a digest"],
                ["m5", "tool_result", "transient, unread"],
                ["m6", "opaque", "transient, unread"],
                ["m6", "text", "transient, unread"],
            ]),
            None,
            "m6#0 m6#1",
            false,
        ),
        (
            "the list was repaired, and a text came ahead of the call",
            ["pi", "m3"],
            "say, call lathe | result lathe | say | say",
            &stored(&[
                ["m3", "tool_call", "a digest"],
                ["m4", "tool_result", "transient, unread"],
                ["m5", "text", "transient, unread"],
            ]),
            None,
            "",
            false,
        ),
        (
            "the list was repaired, and the text beside the call is gone",
            ["pi", "m3"],
            "call lathe | result lathe | say | say",
            &stored(&[
                ["m3", "text", "a digest"],
                ["m3", "tool_call", "a digest"],
                ["m4", "tool_result", "transient, unread"],
                ["m5", "text", "transient, unread"],
            ]),
            None,
            "",
            false,
        ),
        (
            "the list was repaired, and a call of an earlier step without a result has the id of the one that was answered",
            ["pi", "m3"],
            "call lathe | ask | call lathe | result lathe | say",
            &stored(&[
                ["m6", "tool_result", "transient, unread"],
                ["m7", "text", "transient, unread"],
            ]),
            None,
            "",
            false,
        ),
        (
            "the list was repaired, and a call of the step is gone with its result",
            ["pi", "m3"],
            "call lathe | result lathe | say | say",
            &stored(&[
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_call", "a digest"],
                ["m4", "tool_result", "transient, unread"],
                ["m5", "text", "transient, unread"],
            ]),
            None,
            "m5#0",
            false,
        ),
        (
            "the list was repaired, and both calls of a message are gone, one of them with its result",
            ["pi", "m3"],
            "nothing | result lathe | say | say",
            &stored(&[
                ["m3", "tool_call", "a digest"],
                ["m3", "tool_call", "a digest"],
                ["m4", "tool_result", "transient, unread"],
                ["m5", "text", "transient, unread"],
            ]),
            None,
            "m5#0",
            false,
        ),
        (
            "the list was repaired, and two calls of the step have one id and one result",
            ["pi", "m3"],
            "call lathe, call lathe | result lathe | say | say",
            &stored(&[
                ["m4", "tool_result", "transient, unread"],
                ["m5", "text", "transient, unread"],
            ]),
            None,
            "m5#0",
            false,
        ),
        (
            "the list was repaired, and a call came behind the answer since",
            ["pi", "m3"],
            "call lathe | result lathe | say, call lathe",
            &stored(&[
                ["m4", "tool_result", "transient, unread"],
                ["m5", "text", "transient, unread"],
            ]),
            None,
            "",
            false,
        ),
        (
            "the list was repaired, and a step broke off behind the answer to a listed result, which has its own end",
            ["opencode", "m3"],
            "step, call vault | broke_behind_a_call | step, say",
            &stored(&[
                ["m4", "opaque", "transient"],
                ["m4", "text", "transient"],
                ["m4", "tool_call", "transient"],
                ["m4", "tool_result", "transient, unread"],
            ]),
            None,
            "m4#0 m4#1 m4#2 m4#4",
            false,
        ),
        (
            "the list was repaired, and names the tool whose answer made a to-do list",
            ["pi", "m0"],
            "call vault | result vault | call todowrite | result todowrite | say",
            &stored(&[
                ["m4", "tool_result", "transient"],
                ["m5", "tool_call", "transient, unread"],
                ["m6", "tool_result", "transient, unread"],
                ["m7", "text", "transient, unread"],
            ]),
            None,
            "m5#0 m6#0",
            false,
        ),
        (
            "the list was repaired once the call of a to-do result had left the window",
            ["pi", "m0"],
            "result todowrite | say",
            &stored(&[["m3", "tool_result", "transient, unread"]]),
            None,
            "m3#0",
            false,
        ),
        (
            "the message that held the result has gone on to answer it",
            ["opencode", "m3"],
            "step, call vault, step, say | step, say",
            &none,
            Some("m3"),
            "m3#3 m3#4",
            false,
        ),
    ];
    for (case, [harness, first], shown, known, behind, expected, is_awaited) in table {
        let shown: Vec<&str> = shown.split(" | ").collect();
        let (messages, native) = window(harness, 3, &shown);
        let meta = ModuleMeta {
            transient_behind: behind.map(|mid| place_of(mid) + "+"),
            first_message_digest: Some(id_digest(first)),
            ..ModuleMeta::default()
        };
        let last = LastWindow::of(&meta);
        let mut known = known.clone();
        for message in &messages {
            let stored = known.get_mut(&message.mid).into_iter().flatten();
            for (stored, block) in stored.zip(message.ck.content()) {
                if stored.byte_fingerprint == "its own" {
                    stored.byte_fingerprint = hex(&digest_of(block));
                }
            }
        }
        let answers = TransientAnswers::of(&messages, &native, &tools, &known, last);
        assert_eq!(withheld(&answers, &messages).join(" "), expected, "{case}");
        assert_eq!(answers.waits_behind.is_some(), is_awaited, "{case}");
    }
    // An answer in a bare text has no block. It comes back beside a call that an earlier step left without a result, and stays
    // out behind a step of its own that did.
    for (shown, is_withheld) in [
        ("call crane | ask | call lathe | result lathe | bare", false),
        (
            "ask | ask | call lathe, call crane | result lathe | bare",
            true,
        ),
    ] {
        let shown: Vec<&str> = shown.split(" | ").collect();
        let (messages, native) = window("pi", 3, &shown);
        let known = stored(&[
            ["m6", "tool_result", "transient, unread"],
            ["m7", "opaque", "transient, unread"],
        ]);
        let begins = id_digest("m3");
        let last = LastWindow {
            first: Some(&begins),
            ..LastWindow::default()
        };
        let answers = TransientAnswers::of(&messages, &native, &listed(&[]), &known, last);
        assert_eq!(answers.include("m7"), is_withheld, "{shown:?}");
    }
    // A step that broke off has lost one of its two calls with the result. The result that is left ends its own call alone,
    // also where its id is empty.
    for id in ["", "c-lathe"] {
        let mut rows = ["call lathe", "result lathe", "say"];
        let mut rows = rows.each_mut().map(|shown| row("pi", "", shown));
        for (row, mid) in rows.iter_mut().zip(["m3", "m4", "m5"]) {
            row["id"] = json!(mid);
        }
        rows[0]["message"]["stopReason"] = json!("aborted");
        rows[0]["message"]["content"][0]["id"] = json!(id);
        rows[1]["message"]["toolCallId"] = json!(id);
        let rows = rows.map(Arc::new);
        let messages = derived("pi", &rows);
        let known = stored(&[
            ["m3", "tool_call", "a digest"],
            ["m3", "tool_call", "a digest"],
            ["m4", "tool_result", "transient, unread"],
            ["m5", "text", "transient, unread"],
        ]);
        let begins = id_digest("m3");
        let last = LastWindow {
            first: Some(&begins),
            ..LastWindow::default()
        };
        let answers = TransientAnswers::of(&messages, &rows, &listed(&[]), &known, last);
        assert_eq!(withheld(&answers, &messages), ["m5#0"], "{id:?}");
    }
    // A window that is empty, or that holds the summary of Pi's own compaction alone, leaves the answer to come.
    let summary = json!({ "role": "compactionSummary", "summary": "made", "tokensBefore": 1, "timestamp": AT_MS });
    let summary = [Arc::new(pi_row("eidnara:made", summary))];
    for native in [&[][..], &summary] {
        let messages = derived("pi", native);
        let last = LastWindow {
            waits_behind: Some("made"),
            ..LastWindow::default()
        };
        let answers = TransientAnswers::of(&messages, native, &tools, &none, last);
        assert!(answers.waits_behind.is_some(), "{}", native.len());
    }
    // Behind a reset, with an earlier summary of the harness's at the front: the array's first message tells a turn that was
    // taken back, where it was known, and the message of the wait is found as ever.
    for (first, waits_behind, expected) in [
        (&*place_of("m3"), "m9", ""),
        ("", "m9", "m4#0 m4#1"),
        // No build cuts the beginning so short, and it tells of no message that was seen.
        (&place_of("m3")[..7], "m9", "m4#0 m4#1"),
        ("", "m5", "m6#0 m6#1"),
    ] {
        let (messages, native) =
            window("opencode", 3, &["summary", "step, say", "ask", "step, say"]);
        let meta = ModuleMeta {
            transient_behind: Some(format!("{first}@{}", place_of(waits_behind))),
            ..ModuleMeta::default()
        };
        let answers =
            TransientAnswers::of(&messages, &native, &tools, &none, LastWindow::of(&meta));
        assert_eq!(withheld(&answers, &messages).join(" "), expected);
    }
    // Of a message whose parts are gone the word of what the model said makes an answer, and that of a result does not.
    let (messages, native) = window("opencode", 3, &["nothing"]);
    for (kind_tag, is_an_answer) in [("text", true), ("tool_result", false)] {
        let known = stored(&[["m3", kind_tag, TRANSIENT_DIGEST]]);
        let last = LastWindow::default();
        let answers = TransientAnswers::of(&messages, &native, &tools, &known, last);
        assert_eq!(answers.is_an_answer("m3"), is_an_answer, "{kind_tag}");
    }
}

/// What a pass under `tools` stores of the window `shown`, whose messages are named from `m3` on, over what `stored` holds.
fn stored_behind(
    harness: &str,
    first: usize,
    shown: &str,
    tools: &transient::TransientTools,
    stored: &BTreeMap<String, Vec<BlockIdentity>>,
) -> BTreeMap<String, Vec<BlockIdentity>> {
    let shown: Vec<&str> = shown.split(" | ").collect();
    let (messages, native) = window(harness, first, &shown);
    let begins = id_digest("m3");
    let last = LastWindow {
        first: Some(&begins),
        ..LastWindow::default()
    };
    let answers = TransientAnswers::of(&messages, &native, tools, stored, last);
    let projection = wire::MessageProjection::new(&messages).with_answers(&answers);
    let projection = projection.with_covered_head().project(tools);
    let rows = projection.unwrap().identity_by_mid;
    stored.clone().into_iter().chain(rows).collect()
}

/// The words and the marks of an answer whose result leaves the window while the list cannot be read, or ahead of the pass
/// behind the repair. Each pass run again stores the same, and a later pass that takes the result up takes both up, unless the
/// repaired list names the tool. An earlier word with the mark is no reason of its own, so a rule by which it is makes the
/// answer stay out for good behind the second pass. So does a list that takes the mark away from an answer whose result it
/// has not seen.
#[test]
fn an_answer_keeps_its_mark_until_a_pass_shows_its_result() {
    let (every, none) = (transient::TransientTools::every(), listed(&[]));
    let marks = |rows: &BTreeMap<String, Vec<BlockIdentity>>, mid: &str| -> Vec<(bool, bool)> {
        assert!(!rows[mid].is_empty(), "{rows:?}");
        let blocks = rows[mid].iter();
        let marks = blocks.map(|block| {
            (
                block.byte_fingerprint == TRANSIENT_DIGEST,
                block.unread_list,
            )
        });
        marks.collect()
    };
    for (harness, whole, first, later) in [
        (
            "pi",
            "ask | call lathe | result lathe | say | ask",
            6,
            "say | ask",
        ),
        (
            "pi",
            "ask | call lathe | result lathe | say | ask",
            5,
            "result lathe | say | ask",
        ),
        (
            "pi",
            "ask | call lathe | result lathe | nothing | ask",
            6,
            "nothing | ask",
        ),
        (
            "opencode",
            "ask | step, call lathe | ask | step, say | ask",
            6,
            "step, say | ask",
        ),
    ] {
        let case = format!("{harness}: {later}");
        let begun = stored_behind(harness, 3, whole, &every, &BTreeMap::new());
        assert!(
            marks(&begun, "m6")
                .iter()
                .all(|marks| *marks == (true, true)),
            "{case}"
        );
        // The harness's compaction takes the front, under the same list and then ahead of the repair's first pass.
        let again = stored_behind(harness, first, later, &every, &begun);
        assert_eq!(again, begun, "{case}");
        assert_eq!(
            stored_behind(harness, first, later, &every, &again),
            begun,
            "{case}"
        );
        let part = stored_behind(harness, first, later, &none, &begun);
        assert!(
            marks(&part, "m6")
                .iter()
                .all(|marks| *marks == (true, true)),
            "{case}: {part:?}"
        );
        assert_eq!(
            stored_behind(harness, first, later, &none, &part),
            part,
            "{case}"
        );
        if first == 6 {
            let back = stored_behind(harness, 3, whole, &none, &part);
            assert!(
                back.values().flatten().all(|block| *block
                    != BlockIdentity {
                        byte_fingerprint: TRANSIENT_DIGEST.to_owned(),
                        ..block.clone()
                    }),
                "{case}: {back:?}"
            );
        }
        let named = stored_behind(harness, 3, whole, &listed(&["lathe"]), &part);
        assert!(
            marks(&named, "m6")
                .iter()
                .all(|marks| *marks == (true, false)),
            "{case}"
        );
    }
    // A step that grows while the list cannot be read has the mark at each of its blocks.
    let (begun, grown) = (
        "ask | step, call lathe | ask | step, say",
        "ask | step, call lathe | ask | step, say, call anvil",
    );
    let begun = stored_behind("opencode", 3, begun, &every, &BTreeMap::new());
    let grown = stored_behind("opencode", 3, grown, &every, &begun);
    assert!(
        marks(&grown, "m6")
            .iter()
            .all(|marks| *marks == (true, true)),
        "{grown:?}"
    );
    // The result of a to-do call whose call has left the window keeps its mark behind the repair, as an answer does whose
    // result is gone: nothing there tells whether the call was of an answer. So a pass that shows the call again takes the
    // result up. A walk that counts the marked word of such a result as a reason of its own takes the mark away, and the
    // word stands for good.
    let whole = "call todowrite | result todowrite | say";
    let begun = stored_behind("pi", 3, whole, &every, &BTreeMap::new());
    let part = stored_behind("pi", 4, "result todowrite | say", &none, &begun);
    assert_eq!(marks(&part, "m4"), [(true, true)], "{part:?}");
    let back = stored_behind("pi", 3, whole, &none, &part);
    let words = back.values().flatten();
    let words: Vec<_> = words
        .filter(|block| block.byte_fingerprint == TRANSIENT_DIGEST)
        .collect();
    assert!(words.is_empty(), "{back:?}");
}

/// The ids by which a walk finds the native rows are those of the whole list, by which the codec named the messages. A read
/// of the file to which OpenCode saved a new result stays out for good, also where the result's row has no id. A walk that
/// names the rows by the readable part of the list does not find the result's row, and marks the read.
#[test]
fn a_row_without_an_id_is_found_by_the_name_that_the_list_gave_it() {
    let every = transient::TransientTools::every();
    let mut made = row("opencode", "m1", "step, call lathe");
    let state = &mut made["parts"][1]["state"];
    state["metadata"] = json!({ "truncated": true, "outputPath": "/made/saved/tool_1" });
    let mut read = row("opencode", "m3", "step, call read");
    read["parts"][1]["state"]["input"] = json!({ "filePath": "/made/saved/tool_1" });
    for has_an_id in [true, false] {
        if !has_an_id {
            made["info"].as_object_mut().unwrap().remove("id");
        }
        let rows = [
            row("opencode", "m0", "ask"),
            made.clone(),
            row("opencode", "m2", "step, say"),
            read.clone(),
        ];
        let rows = rows.map(Arc::new);
        let messages = codec::opencode::derive_opencode_window(&rows, &every).unwrap();
        let messages: Vec<_> = messages.into_iter().map(Arc::new).collect();
        let answers = TransientAnswers::of(
            &messages,
            &rows,
            &every,
            &BTreeMap::new(),
            LastWindow::default(),
        );
        let projection = wire::MessageProjection::new(&messages).with_answers(&answers);
        let stored = projection.project(&every).unwrap().identity_by_mid;
        let of_the_read = &stored["m3"][2];
        assert_eq!(
            (&*of_the_read.byte_fingerprint, of_the_read.unread_list),
            (TRANSIENT_DIGEST, false),
            "{has_an_id}"
        );
        // Behind the repair the read stays out, also where its result has left the window.
        let none = listed(&[]);
        let later = codec::opencode::derive_opencode_window(&rows[3..], &none).unwrap();
        let later: Vec<_> = later.into_iter().map(Arc::new).collect();
        let last = LastWindow::default();
        let answers = TransientAnswers::of(&later, &rows[3..], &none, &stored, last);
        assert_eq!(withheld(&answers, &later), ["m3#2"], "{has_an_id}");
    }
}

/// A native row belongs to the message that its codec makes of it: Pi's by the row's own id, and OpenCode's by the id
/// beside its `info` where that has none.
#[test]
fn a_native_row_is_told_by_the_id_that_its_codec_gives() {
    let mut pi = window("pi", 0, &["call vault", "result vault", "aborted", "say"]);
    Arc::make_mut(&mut pi.1[2])["info"] = json!({ "id": "another" });
    let mut opencode = window("opencode", 0, &["step, call vault", "killed", "step, say"]);
    let row = Arc::make_mut(&mut opencode.1[1]);
    row["id"] = row["info"]["id"].take();
    for ((messages, rows), expected) in [(pi, "m2#0 m3#0"), (opencode, "m1#0 m1#1 m2#0 m2#1")] {
        let last = LastWindow::default();
        let answers =
            TransientAnswers::of(&messages, &rows, &listed(&[VAULT]), &BTreeMap::new(), last);
        assert_eq!(withheld(&answers, &messages).join(" "), expected);
    }
}

/// Pi's codec gives two parallel calls one id where only the ends of their own ids differ, and a later turn can use an id
/// again. A to-do result, and that of a tool named `question`, is withheld by the call that it answers: neither the result of
/// the call beside it nor the list of a later durable call. A mark that the first result takes leaves the list. Where the
/// record of the to-do result names a listed tool, the next step answers it and is withheld too, with its own list. Rejects
/// a walk that takes such a result for one that its call alone withholds.
#[test]
fn a_to_do_result_goes_with_its_own_call() {
    let call = |id: &str, name: &str| json!({ "type": "toolCall", "id": id, "name": name, "arguments": {} });
    let step = |id: &str, calls: Value| {
        pi_row(
            id,
            json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": AT_MS, "content": calls }),
        )
    };
    let result = |id: &str, call: &str, name: &str| {
        pi_row(
            id,
            json!({ "role": "toolResult", "toolCallId": call, "toolName": name, "isError": false,
            "content": [{ "type": "text", "text": "made" }], "timestamp": AT_MS }),
        )
    };
    let mut rows = [
        step("a1", json!([call("c1", VAULT)])),
        result("r1", "c1", VAULT),
        step(
            "a2",
            json!([
                call("c2|one", "bash"),
                call("c2|two", "todowrite"),
                call("c3", "question")
            ]),
        ),
        result("r2", "c2|one", "bash"),
        result("r3", "c2|two", "todowrite"),
        result("q3", "c3", "question"),
        step("a3", json!([call("c2|two", "todowrite")])),
        result("r4", "c2|two", "todowrite"),
    ];
    let of = |rows: &[Value]| {
        let rows: Vec<_> = rows.iter().cloned().map(Arc::new).collect();
        let messages = derived("pi", &rows);
        let last = LastWindow::default();
        let answers =
            TransientAnswers::of(&messages, &rows, &listed(&[VAULT]), &BTreeMap::new(), last);
        withheld(&answers, &messages)
    };
    let expected = ["a2#0", "a2#1", "a2#2", "r3#0", "q3#0"];
    assert_eq!(of(&rows), expected);
    rows[4]["message"]["nestedCalls"] = json!({ "calls": [{ "name": VAULT }], "complete": true });
    assert_eq!(of(&rows), [&expected[..], &["a3#0", "r4#0"]].concat());
}

const RESULT: &str = "amber lantern folds seven quiet maps";
const REASONING: &str = "velvet orchard counts nine pale ferries";
const VALUE: &str = "copper kettle hums beside the north stair";
const TODO: &str = "granite whistle borrows a slow umbrella";
const COMMAND: &str = "tin sparrows mend the evening clock";
/// What the command gives, with the last line that Pi's shell tool writes of one that failed.
const FAILED: &str = "error: nothing made\n\nCommand exited with code 2";
/// What stands beside a reminder in a second text of the answer.
const REMINDED: &str = "hazel compass turns under the pale bridge";
/// A hash of a commit, which the summarizer is shown beside a durable text.
const COMMIT: &str = "4f1c9abd07e3";

/// The text of the answer: long enough to be shortened, and with a commit in it.
fn said() -> String {
    format!(
        "Committed {COMMIT}: {VALUE}. {}",
        "It is really just a very long word. ".repeat(20)
    )
}

/// A turn of `harness` in its messages: the user asks, the model calls the tool, its result, the answer with a reasoning,
/// two texts, a list of tasks and a command that fails, the results of these two, the first of which repeats the list, and what the model says next. In Pi the
/// command stands in the answer to a second result, since each of its results is a message of its own.
fn turn(harness: &str) -> Vec<Value> {
    let todos =
        json!([{ "id": "1", "content": TODO, "status": "in_progress", "priority": "high" }]);
    let listed = todos.to_string();
    let reminded = json!({ "type": "text", "text": format!("<system-reminder>made</system-reminder>\n{REMINDED}") });
    if harness == "opencode" {
        let step = || json!({ "type": "step-start" });
        let tool = |call: &str, name: &str, input: Value, mut state: Value| {
            state["input"] = input;
            state["time"] = json!({ "start": AT_MS, "end": AT_MS + 1 });
            json!({ "type": "tool", "callID": call, "tool": name, "state": state })
        };
        let done = |output: &str| json!({ "status": "completed", "title": "", "metadata": {}, "output": output });
        let failed = json!({ "status": "error", "error": FAILED });
        return vec![
            opencode_row(
                "u1",
                "user",
                AT_MS,
                json!([{ "type": "text", "text": "count the coins" }]),
            ),
            opencode_row(
                "a1",
                "assistant",
                AT_MS + 1,
                json!([
                    step(),
                    tool(
                        "c1",
                        VAULT,
                        json!({ "command": "make coins" }),
                        done(RESULT)
                    ),
                ]),
            ),
            opencode_row(
                "a2",
                "assistant",
                AT_MS + 2,
                json!([
                    step(), { "type": "reasoning", "text": REASONING }, { "type": "text", "text": said() }, reminded,
                    tool("c2", "todowrite", json!({ "todos": todos }), done(&listed)),
                    tool("c3", "bash", json!({ "command": COMMAND }), failed),
                ]),
            ),
            opencode_row(
                "a3",
                "assistant",
                AT_MS + 3,
                json!([step(), { "type": "text", "text": "plain words" }]),
            ),
        ];
    }
    let assistant = |id: &str, at: u64, content: Value| {
        pi_row(
            id,
            json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": AT_MS + at, "content": content }),
        )
    };
    let call = |id: &str, name: &str, arguments: Value| json!({ "type": "toolCall", "id": id, "name": name, "arguments": arguments });
    let result = |id: &str, at: u64, [call, name]: [&str; 2], is_error: bool, text: &str| {
        pi_row(
            id,
            json!({ "role": "toolResult", "toolCallId": call, "toolName": name, "isError": is_error,
            "content": [{ "type": "text", "text": text }], "timestamp": AT_MS + at }),
        )
    };
    vec![
        pi_row(
            "u1",
            json!({ "role": "user", "content": "count the coins", "timestamp": AT_MS }),
        ),
        assistant(
            "a1",
            1,
            json!([call("c1", VAULT, json!({ "command": "make coins" }))]),
        ),
        result("r1", 2, ["c1", VAULT], false, RESULT),
        assistant(
            "a2",
            3,
            json!([
                { "type": "thinking", "thinking": REASONING }, { "type": "text", "text": said() }, reminded,
                call("c2", "todowrite", json!({ "todos": todos })),
            ]),
        ),
        result("r2", 4, ["c2", "todowrite"], false, &listed),
        assistant(
            "b1",
            5,
            json!([call("c3", VAULT, json!({ "command": "make coins" }))]),
        ),
        result("r3", 6, ["c3", VAULT], false, RESULT),
        assistant(
            "b2",
            7,
            json!([call("c4", "bash", json!({ "command": COMMAND }))]),
        ),
        result("r4", 8, ["c4", "bash"], true, FAILED),
        assistant("a3", 9, json!([{ "type": "text", "text": "plain words" }])),
    ]
}

/// A request over `rows`, behind which `exchanges` later ones stand.
fn request(harness: &str, rows: &[Value], exchanges: u64, tokens: u64) -> Value {
    let turn = match harness {
        "pi" => super::transient_tests::pi_turn(),
        _ => super::transient_tests::opencode_turn(),
    };
    let mut request = turn.request(0, tokens);
    let later = (1..=exchanges).flat_map(turn.later);
    request["native_messages"] = rows.iter().cloned().chain(later).collect();
    request
}

/// A request over a window in the words of [`row`], each beside the id of its message.
fn shown_as(harness: &str, shown: &[(&str, &str)]) -> Value {
    let rows = shown.iter().map(|(id, shown)| row(harness, id, shown));
    request(harness, &rows.collect::<Vec<_>>(), 0, 1_000)
}

/// What no place may hold of the answer: each planted text, and the SHA-256 of each, of the answer's whole text and of
/// each of its blocks, in hex and raw, by a run of its first bytes.
fn needles(harness: &str) -> Vec<(String, Vec<u8>)> {
    let texts = [REASONING, VALUE, REMINDED, TODO, COMMAND, COMMIT];
    let rows: Vec<_> = turn(harness).into_iter().map(Arc::new).collect();
    let messages = derived(harness, &rows);
    let answers = messages
        .iter()
        .filter(|message| ["a2", "b2"].contains(&&*message.mid));
    let blocks = answers
        .flat_map(|message| message.ck.content())
        .filter(|block| {
            !matches!(
                block.kind(),
                wire::BlockKind::ToolResult { .. } | wire::BlockKind::Opaque(_)
            )
        });
    let blocks = blocks.map(|block| {
        let sorted = serde_json::to_value(block).unwrap();
        (
            format!("the {} block", block.kind().tag()),
            serde_json::to_vec(&sorted).unwrap(),
        )
    });
    // Each text by itself, the two of the answer as capture joins them, and what each call was given.
    let reminded = format!("<system-reminder>made</system-reminder>\n{REMINDED}");
    let todos =
        json!([{ "id": "1", "content": TODO, "status": "in_progress", "priority": "high" }]);
    let whole = [
        REASONING.to_owned(),
        said(),
        said() + "\n" + &reminded,
        reminded,
        TODO.to_owned(),
        COMMAND.to_owned(),
        json!({ "todos": todos }).to_string(),
        json!({ "command": COMMAND }).to_string(),
    ];
    let named = |text: &str| format!("{:?} of {} bytes", &text[..12], text.len());
    let whole = whole.map(|text| (named(&text), text.into_bytes()));
    let digests = whole.into_iter().chain(blocks).flat_map(|(of, bytes)| {
        let half = sha2::Sha256::digest(&bytes)[1..16].to_vec();
        [
            (format!("the hex digest of {of}"), hex(&half).into_bytes()),
            (format!("the raw digest of {of}"), half),
        ]
    });
    let texts = texts.map(|text| (format!("{text:?}"), text.as_bytes().to_vec()));
    texts.into_iter().chain(digests).collect()
}

/// A daemon with a route of `harness` whose list is `tools`.
async fn bound(
    producer: Arc<ProducerState>,
    harness: &str,
    tools: &[&str],
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, PathBuf) {
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(producer, keeping(listed(&[]))).await;
    bind(&handler, 7, &project, harness, tools);
    (handler, store, dir, project)
}

fn bind(handler: &Handler, route: u16, project: &Path, harness: &str, tools: &[&str]) {
    let mut bound = binding_with_harness(project.to_str().unwrap(), harness, SESSION);
    bound.config = keeping(listed(tools));
    handler.bind_route(test_route(route), bound);
}

async fn pass(handler: &Handler, request: Value) -> Value {
    let served = source_capture_tests::pass(handler, request).await;
    settled(handler).await;
    served
}

/// Offers `messages` through `memory.capture` and gives the count of the jobs that the answer names.
async fn offer(handler: &Handler, messages: Value) -> usize {
    offer_on(handler, 7, messages).await
}

async fn offer_on(handler: &Handler, route: u16, messages: Value) -> usize {
    offer_in(handler, route, SESSION, messages).await
}

async fn offer_in(handler: &Handler, route: u16, session: &str, messages: Value) -> usize {
    let request =
        json!({ "method": "memory.capture", "session_id": session, "messages": messages });
    let answer = tool_body(
        handler
            .handle_memory_capture(test_route(route), &request)
            .await,
    );
    settled(handler).await;
    assert_eq!(answer["state"], "accepted", "{answer}");
    answer["jobs"].as_array().unwrap().len()
}

fn assistant(id: &str, text: &str) -> Value {
    json!({ "id": id, "role": "assistant", "text": text })
}

/// The ids of the messages in the queue, in the order they came.
fn queued(dir: &tempfile::TempDir) -> Vec<String> {
    let store = rusqlite::Connection::open(store_file(&dir.path().join("data"))).unwrap();
    let mut rows = store
        .prepare("SELECT message_id FROM memory_capture_jobs ORDER BY rowid")
        .unwrap();
    let ids = rows.query_map([], |row| row.get(0)).unwrap();
    ids.map(Result::unwrap).collect()
}

fn text_of(dir: &tempfile::TempDir, id: &str) -> String {
    let store = rusqlite::Connection::open(store_file(&dir.path().join("data"))).unwrap();
    let text = "SELECT text FROM memory_capture_jobs WHERE message_id=?1";
    store.query_row(text, [id], |row| row.get(0)).unwrap()
}

/// The ids of what the route holds.
fn held(handler: &Handler, route: u16) -> Vec<String> {
    let hold = handler.route_hold(test_route(route));
    hold.map_or_else(Vec::new, |hold| memory_capture::lock_hold(&hold).held_ids())
}

/// Behind a pass over a listed tool's result and the model's answer to it, and the answer offered for memory under its
/// own id, no file, no cell and no write-ahead log holds a planted text of the answer or a digest of it: not of its text,
/// its reasoning or the arguments of its calls. The pass that brings the answer comes on another route, as from a
/// harness that was started again while its request waited. A daemon that marks the result alone, or that leaves the
/// answer to the plugin, keeps one. Unlisted, each stands where it stood before, which also shows that the scan sees it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_answer_to_a_listed_tools_result_is_stored_in_no_row() {
    for (harness, answered) in [("pi", 9), ("opencode", 3)] {
        let (rows, needles) = (turn(harness), needles(harness));
        for is_listed in [true, false] {
            let case = format!("{harness}, listed: {is_listed}");
            let tools: &[&str] = if is_listed { &[VAULT] } else { &[] };
            let (handler, store, dir, project) = bound(Arc::default(), harness, tools).await;
            let calls = if harness == "pi" { 3 } else { 2 };
            pass(&handler, request(harness, &rows[..calls], 0, 1_000)).await;
            let waits = || {
                let meta = store.load(SESSION).unwrap().meta;
                let meta = serde_json::to_string(&meta).unwrap();
                meta.contains("transient_behind")
            };
            assert_eq!(waits(), is_listed, "{case}");

            handler.unbind_route(test_route(7));
            bind(&handler, 7, &project, harness, tools);
            let answer = json!([assistant("a2", &said())]);
            // Ahead of the pass that shows it, behind that, and once more.
            let mut jobs = vec![offer(&handler, answer.clone()).await];
            for _ in 0..2 {
                let served = pass(&handler, request(harness, &rows[..answered], 0, 1_000)).await;
                assert!(
                    served.to_string().contains(VALUE),
                    "the model gets it: {case}"
                );
                jobs.push(offer(&handler, answer.clone()).await);
            }
            assert_eq!(jobs, [usize::from(!is_listed); 3], "{case}");
            assert!(!waits(), "{case}");

            let log = store_file(&dir.path().join("data")).with_extension("db-wal");
            assert!(
                std::fs::metadata(&log).unwrap().len() > 0,
                "{case}: no log to read"
            );
            let found = found_below(dir.path(), &needles);
            if is_listed {
                assert_eq!(found, BTreeSet::new(), "{case}");
                assert_eq!(queued(&dir), [""; 0], "{case}");
                let tags = store.load_tags_for_session(SESSION).unwrap();
                let tag = tags.iter().find(|tag| tag.block_id.starts_with("a2#"));
                assert!(
                    tag.is_some_and(|tag| tag.source_bytes.is_empty()),
                    "{case}: {tag:?}"
                );
                continue;
            }
            for place in [
                "store.db:tags.source_bytes: \"copper",
                "store.db:block_identities.identities: the hex digest of the text block",
                "store.db:block_identities.identities: the hex digest of the reasoning block",
                "store.db:block_identities.identities: the hex digest of the tool_call block",
                "store.db:memory_capture_jobs.text: \"copper",
                "store.db-wal: \"copper",
                "kernel.sqlite:evidence_meta.artifact_digest: the hex digest of \"Committed",
            ] {
                assert!(
                    found.iter().any(|found| found.contains(place)),
                    "{case}: {place}: {found:#?}"
                );
            }
        }
    }
}

/// The harness is started again while a listed result waits for its answer, and the list is empty by then. The answer is
/// stored in no row all the same: offered ahead of the first pass of the new route it waits, and the pass that shows it
/// drops it. A daemon whose door asks the new list alone queues its text at once.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_that_comes_behind_an_emptied_list_is_stored_in_no_row() {
    for (harness, calls, answered) in [("pi", 3, 5), ("opencode", 2, 3)] {
        let rows = turn(harness);
        let (handler, _store, dir, project) = bound(Arc::default(), harness, &[VAULT]).await;
        pass(&handler, request(harness, &rows[..calls], 0, 1_000)).await;
        handler.unbind_route(test_route(7));
        bind(&handler, 7, &project, harness, &[]);
        let answer = json!([assistant("a2", &said())]);
        assert_eq!(offer(&handler, answer.clone()).await, 0, "{harness}");
        assert_eq!(held(&handler, 7), ["a2"], "{harness}");
        for _ in 0..2 {
            pass(&handler, request(harness, &rows[..answered], 0, 1_000)).await;
            assert_eq!(offer(&handler, answer.clone()).await, 0, "{harness}");
        }
        assert_eq!(held(&handler, 7), [""; 0], "{harness}");
        assert_eq!(queued(&dir), [""; 0], "{harness}");
        assert_eq!(
            found_below(dir.path(), &needles(harness)),
            BTreeSet::new(),
            "{harness}"
        );
    }
}

/// Behind a pass that rewrites what it serves, a fold and one more pass, nothing of the answer stands in any place, and
/// no line that the summarizer is shown holds it: not its text, the hash of the commit in it, the task list of its
/// `todowrite` call or the command of its failing shell call. The summarizer is shown its size and each call by the tool's
/// name. A cut that misses the frozen text, the task list, the command on the result's line or the failed-command fact
/// leaves one, and the same turn unlisted shows each of them.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fold_over_a_transient_answer_is_shown_its_size_and_its_tools_alone() {
    for harness in ["pi", "opencode"] {
        let (rows, needles) = (turn(harness), needles(harness));
        for is_listed in [true, false] {
            let case = format!("{harness}, listed: {is_listed}");
            let producer = Arc::new(ProducerState::default());
            let tools: &[&str] = if is_listed { &[VAULT] } else { &[] };
            let (handler, store, dir, project) = bound(Arc::clone(&producer), harness, tools).await;
            // With an owner on record and the review's gate open, a fold that finds a fact retains its publication.
            let root = project.to_str().unwrap();
            activate_module_authority(&store, "ctx-made", "git:made", root, "memories");
            (handler.memory_reviewer_status)
                .set_activation(memory_reviewer::lifecycle::ActivationState::Open);
            copy_each_retained_publication(&dir.path().join("data"));
            pass(&handler, request(harness, &rows, 0, 1_000)).await;
            let mut rewriting = request(harness, &rows, 1, 1_000);
            rewriting["render_config"] = json!("cfg1");
            rewriting["protected_tags"] = json!(0);
            rewriting["todo_tool_present"] = json!(true);
            rewriting["terse_text_compression_enabled"] = json!(true);
            rewriting["terse_text_compression_min_chars"] = json!(100);
            pass(&handler, rewriting).await;
            let mut found = found_below(dir.path(), &needles);
            let meta = store.load(SESSION).unwrap().meta;
            assert_eq!(meta.last_todo_state.is_some(), !is_listed, "{case}");
            // A failed command of Pi's window becomes a fact, which holds the command's first word and a digest of it.
            let kernel = handler.kernel.kernel_store().unwrap();
            let facts: i64 = rusqlite::Connection::open(kernel.db_path_for_test())
                .unwrap()
                .query_row(
                    "SELECT COUNT(*) FROM decisions WHERE decision_kind='TOOL_FAILURE'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(facts, i64::from(!is_listed && harness == "pi"), "{case}");
            let counts = counts_in_host_status(&handler).await;
            // At each of the two passes each result and each answer, and in Pi the message of the to-do list's result and the
            // failed command of an answer.
            let left_out = |count: u64| if is_listed { 2 * count } else { 0 };
            let of_a_pass = if harness == "pi" { 5 } else { 2 };
            assert_eq!(
                counts["transient_source_capture"],
                left_out(of_a_pass),
                "{case}: {counts}"
            );
            let failed = left_out(u64::from(harness == "pi"));
            assert_eq!(
                counts["transient_failed_command"], failed,
                "{case}: {counts}"
            );

            *producer.next_fact.lock().unwrap() =
                Some("[s2:0-3] A rule of the session.".to_owned());
            let fired = pass(&handler, request(harness, &rows, 40, 48_000)).await;
            assert_eq!(
                fired["history_summarizer"]["fired"], true,
                "{case}: {fired}"
            );
            wait_for_count(&producer.starts, 1).await;
            wait_for_idle(&store).await;
            pass(&handler, request(harness, &rows, 41, 48_000)).await;
            assert!(
                !store.load_history_segments(SESSION).unwrap().is_empty(),
                "{case}"
            );
            found.extend(found_below(dir.path(), &needles));
            let prompts = producer.prompts.lock().unwrap().concat();
            assert!(prompts.contains("plain words"), "{case}: {prompts}");
            let bytes =
                said().len() + REMINDED.len() + "<system-reminder>made</system-reminder>\n".len();
            let withheld = format!("[answer withheld; bytes={bytes}] / TC: todowrite / ");
            // One size stands for all texts of the answer.
            let sizes = prompts.matches("[answer withheld").count();
            assert_eq!(sizes, prompts.matches(&*withheld).count(), "{case}");
            let failed = format!("TC: bash; error; bytes={}", FAILED.len());
            let shown = [
                &*withheld,
                "TC: bash / ",
                &*failed,
                "TC: todowrite; completed; bytes=",
            ];
            if is_listed {
                assert_eq!(found, BTreeSet::new(), "{case}");
                for text in shown {
                    assert!(prompts.contains(text), "{case}: {text}: {prompts}");
                }
                // The to-do result goes with the call that it repeats, and the shell's is of a tool that is not listed.
                let (_, todo) = prompts.split_once(shown[3]).unwrap();
                let behind = todo.trim_start_matches(|size: char| size.is_ascii_digit());
                assert!(behind.starts_with("; output withheld"), "{case}: {prompts}");
                let kept = format!("{failed}; output=\"");
                assert_eq!(
                    prompts.matches(&failed).count(),
                    prompts.matches(&kept).count(),
                    "{case}: {prompts}"
                );
                for text in [REASONING, VALUE, REMINDED, TODO, COMMAND, COMMIT] {
                    assert!(!prompts.contains(text), "{case}: {text}: {prompts}");
                }
                // The result of the answer's shell call is a source as any other tool's is.
                let digest = hex(&sha2::Sha256::digest(FAILED)[1..16]).into_bytes();
                let of_the_result = found_below(dir.path(), &[("it".to_owned(), digest)]);
                let is_source = |place: &String| place.contains("kernel.sqlite:evidence_meta");
                assert!(
                    of_the_result.iter().any(is_source),
                    "{case}: {of_the_result:#?}"
                );
                continue;
            }
            assert!(!prompts.contains("withheld"), "{case}: {prompts}");
            for text in [VALUE, COMMAND, COMMIT] {
                assert!(prompts.contains(text), "{case}: {text}: {prompts}");
            }
            let places = [
                "store.db:cache_state.meta: \"granite",
                "store.db:cache_state.core_state: \"4f1c9ab",
                "store.db:cache_state.core_state: \"hazel",
                "store.db:made_copies.payload inflated: \"copper",
                "store.db:made_copies.payload inflated: \"tin",
            ];
            for place in places {
                assert!(
                    found.iter().any(|found| found.contains(place)),
                    "{case}: {place}: {found:#?}"
                );
            }
        }
    }
}

/// An answer without a text has no mark. The summarizer is shown a call by its tool's name, and of an answer that is a
/// reasoning or a file alone nothing, while the messages around it stand. Unlisted, the file has its placeholder.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_without_a_text_is_shown_by_its_calls_alone() {
    let answers = [
        json!({ "type": "tool", "callID": "c", "tool": "bash", "state": { "status": "completed", "title": "", "metadata": {},
            "input": { "command": COMMAND }, "output": "made", "time": { "start": AT_MS, "end": AT_MS } } }),
        json!({ "type": "reasoning", "text": REASONING }),
        json!({ "type": "file", "mime": "image/png", "filename": "made.png", "url": "data:image/png;base64,bWFkZQ==" }),
    ];
    let said = |id: String, role: &str, text: String| {
        opencode_row(&id, role, AT_MS, json!([{ "type": "text", "text": text }]))
    };
    let rows = answers.iter().enumerate().flat_map(|(at, answer)| {
        let id = format!("a{at}");
        [
            said(format!("u{at}"), "user", format!("neighbor {at} asks")),
            row("opencode", &format!("c{at}"), "step, call vault"),
            opencode_row(
                &id,
                "assistant",
                AT_MS,
                json!([{ "type": "step-start" }, answer]),
            ),
            said(format!("s{at}"), "assistant", format!("neighbor {at} says")),
        ]
    });
    let rows: Vec<_> = rows.collect();
    for is_listed in [true, false] {
        let producer = Arc::new(ProducerState::default());
        let tools: &[&str] = if is_listed { &[VAULT] } else { &[] };
        let (handler, _store, _dir, _project) =
            bound(Arc::clone(&producer), "opencode", tools).await;
        pass(&handler, request("opencode", &rows, 40, 48_000)).await;
        wait_for_count(&producer.starts, 1).await;
        let prompts = producer.prompts.lock().unwrap().concat();
        for text in [
            "neighbor 0 asks",
            "neighbor 1 says",
            "neighbor 2 says",
            "TC: bash",
        ] {
            assert!(prompts.contains(text), "{text}: {prompts}");
        }
        // A listed tool's own line ends in these words, and nothing else in the prompts says that an answer was withheld.
        let beside_tool_lines = prompts.replace("; output withheld", "");
        assert!(!beside_tool_lines.contains("withheld"), "{prompts}");
        assert!(!prompts.contains(REASONING), "{prompts}");
        for text in ["[media:", COMMAND] {
            assert_eq!(prompts.contains(text), !is_listed, "{text}: {prompts}");
        }
    }
}

/// The result of OpenCode's `question` call says again what it asked, so in a transient answer it is withheld with the call:
/// no table and no source unit holds the question's words, and the summarizer is shown its size. What the person typed into
/// it is the person's own, so the daemon still takes it for memory, unless `question` is on the list: then it goes with the
/// result, and the next message is an answer too. Unlisted, each of these holds the question.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_result_of_a_question_in_an_answer_is_withheld_and_the_typed_reply_is_kept() {
    let typed = "a pale silver one";
    let output = format!(
        "User has answered your questions: \"{VALUE}\"=\"{typed}\". You can now continue with the user's answers in mind."
    );
    let asked = json!({ "id": "prt_1", "sessionID": SESSION, "messageID": "a2", "type": "tool", "callID": "c2", "tool": "question", "state": {
        "status": "completed", "title": "", "input": { "questions": [{ "question": VALUE, "options": [{ "label": "copper" }] }] },
        "metadata": { "answers": [[typed]] }, "output": output, "time": { "start": now_ms() - 2, "end": now_ms() - 1 } } });
    let rows = [
        row("opencode", "u1", "ask"),
        row("opencode", "a1", "step, call vault"),
        opencode_row(
            "a2",
            "assistant",
            AT_MS,
            json!([{ "type": "step-start" }, asked]),
        ),
        opencode_row(
            "a3",
            "assistant",
            AT_MS,
            json!([{ "type": "step-start" }, { "type": "text", "text": TODO }]),
        ),
    ];
    let digest = |text: &str| hex(&sha2::Sha256::digest(text)[1..16]).into_bytes();
    let planted = [
        ("the question".to_owned(), VALUE.as_bytes().to_vec()),
        ("its digest".to_owned(), digest(&output)),
    ];
    let reply = [
        ("the reply".to_owned(), typed.as_bytes().to_vec()),
        ("its digest".to_owned(), digest(typed)),
    ];
    let next = [("the next text".to_owned(), TODO.as_bytes().to_vec())];
    for tools in [&[VAULT][..], &[VAULT, "question"], &[]] {
        let (is_listed, takes_it) = (!tools.is_empty(), !tools.contains(&"question"));
        let producer = Arc::new(ProducerState::default());
        let (handler, _store, dir, _project) =
            bound(Arc::clone(&producer), "opencode", tools).await;
        let served = pass(&handler, request("opencode", &rows, 0, 1_000)).await;
        assert!(served.to_string().contains(VALUE), "the model gets it");
        let offered =
            json!([{ "id": "opencode-question-answer#prt_1#0#0", "role": "user", "text": typed }]);
        assert_eq!(offer(&handler, offered).await, usize::from(takes_it));
        pass(&handler, request("opencode", &rows, 40, 48_000)).await;
        wait_for_count(&producer.starts, 1).await;
        let prompts = producer.prompts.lock().unwrap().concat();
        assert_eq!(prompts.contains(VALUE), !is_listed, "{prompts}");
        let shown = format!("TC: question; completed; bytes={}", output.len());
        assert!(prompts.contains(&shown), "{prompts}");
        let is_said = prompts.contains(&format!("{shown}; output withheld"));
        assert_eq!(is_said, is_listed, "{prompts}");
        let found = found_below(dir.path(), &planted);
        assert_eq!(found.is_empty(), is_listed, "{found:#?}");
        let kept = found_below(dir.path(), &reply);
        let is_source = |place: &String| place.contains("kernel.sqlite:evidence_meta");
        assert_eq!(kept.iter().any(is_source), takes_it, "{kept:#?}");
        assert_eq!(kept.is_empty(), !takes_it, "{kept:#?}");
        assert_eq!(
            found_below(dir.path(), &next).is_empty(),
            !takes_it,
            "{tools:?}"
        );
    }
}

/// The harness can take the result out of the window and keep the answer, as Pi's own compaction does: it cuts at an
/// assistant message and never at a result. The daemon still keeps nothing of the answer then, also where the harness
/// folds the session and its passes store no other identity, and where no pass has seen the answer behind a message of its
/// own. A daemon that knows the answer by what stands ahead of it takes it for any other message. Where no pass has shown the
/// daemon the result, or the answer beside it, the answer is any other message.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_stays_withheld_once_its_result_has_left_the_window() {
    let needles = needles("pi");
    for (is_native, seen) in [(true, 5), (true, 3), (false, 5), (false, 0)] {
        for is_listed in [true, false] {
            let case = format!("native: {is_native}, seen: {seen}, listed: {is_listed}");
            let (handler, store, dir, project) =
                handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
            let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
            bound.config = keeping(listed(if is_listed { &[VAULT] } else { &[] }));
            if is_native {
                bound.config.model_chain.clear();
            }
            handler.bind_route(test_route(7), bound);
            let rows = &turn("pi")[..5];
            let mut first = request("pi", &rows[..seen], 0, 1_000);
            first["mid_turn"] = json!(true);
            first["suffix_follows"] = json!(seen == 3);
            if seen > 0 {
                pass(&handler, first).await;
            }
            let is_withheld = is_listed && seen > 0;
            let kept = [
                &[row("pi", "s1", "ask")],
                &rows[3..],
                &[row("pi", "u2", "ask")],
            ]
            .concat();
            for _ in 0..2 {
                pass(&handler, request("pi", &kept, 0, 1_000)).await;
            }
            let found = found_below(dir.path(), &needles);
            assert_eq!(found.is_empty(), is_withheld, "{case}: {found:#?}");
            let tagged = "store.db:tags.source_bytes: \"copper";
            let is_tagged = !is_native && !is_withheld;
            assert_eq!(
                found.iter().any(|found| found.contains(tagged)),
                is_tagged,
                "{case}"
            );
            let stored = store.all_block_identities_for_test(SESSION).into_keys();
            let withheld: &[&str] = if is_listed { &["a2", "r1", "r2"] } else { &[] };
            assert!(!is_native || stored.eq(withheld.iter().copied()), "{case}");
            assert_eq!(
                queued(&dir).contains(&"a2".to_owned()),
                !is_withheld,
                "{case}"
            );
        }
    }
}

/// Under a list that cannot be read a pass shows a result and the answer to it, and the harness's compaction takes the result
/// ahead of the repair. Nothing tells then whose result the answer is to, so it stays withheld: under a list that names the
/// result's tool, and under an empty one. A daemon that takes up each answer that has the cause beside its word, at its first
/// pass under a list that can be read, stores the answer to a listed result.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_whose_result_was_compacted_ahead_of_the_repair_stays_withheld() {
    let compacted = [
        &[row("pi", "s1", "ask")],
        &turn("pi")[3..5],
        &[row("pi", "u2", "ask")],
    ]
    .concat();
    for is_native in [false, true] {
        for repaired in [&[VAULT][..], &[]] {
            let case = format!("native: {is_native}, {repaired:?}");
            let producer = Arc::new(ProducerState::default());
            let (handler, store, dir, project) = bound(Arc::clone(&producer), "pi", &[]).await;
            let bind = |tools: transient::TransientTools| {
                let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
                bound.config = keeping(tools);
                if is_native {
                    bound.config.model_chain.clear();
                }
                handler.bind_route(test_route(7), bound);
            };
            bind(transient::TransientTools::every());
            pass(&handler, request("pi", &turn("pi")[..5], 0, 1_000)).await;
            bind(listed(repaired));
            for _ in 0..2 {
                pass(&handler, request("pi", &compacted, 0, 1_000)).await;
                let answer = &store.all_block_identities_for_test(SESSION)["a2"];
                let is_word = |block: &BlockIdentity| block.byte_fingerprint == TRANSIENT_DIGEST;
                assert!(answer.iter().all(is_word), "{case}: {answer:?}");
            }
            let folding = pass(&handler, request("pi", &compacted, 40, 48_000)).await;
            assert_eq!(folding["history_summarizer"]["fired"], !is_native, "{case}");
            if !is_native {
                wait_for_count(&producer.starts, 1).await;
                wait_for_idle(&store).await;
            }
            pass(&handler, request("pi", &compacted, 41, 48_000)).await;
            assert_eq!(
                found_below(dir.path(), &needles("pi")),
                BTreeSet::new(),
                "{case}"
            );
            let prompts = producer.prompts.lock().unwrap().concat();
            assert_eq!(
                prompts.contains("[answer withheld; bytes="),
                !is_native,
                "{case}"
            );
            for text in [VALUE, REASONING, REMINDED, TODO, COMMIT] {
                assert!(!prompts.contains(text), "{case}: {prompts}");
            }
        }
    }
}

/// A session `ses` of `harness` that the harness folds, bound on a root of its own at each of the routes 7, 8 and 9.
async fn three_roots(harness: &str) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    let (handler, store, dir, first) = bound(Arc::default(), harness, &[]).await;
    let [second, third] = ["second", "third"].map(|root| dir.path().join(root));
    for (route, root) in [(7, &first), (8, &second), (9, &third)] {
        std::fs::create_dir_all(root).unwrap();
        let mut bound = binding_with_harness(root.to_str().unwrap(), harness, SESSION);
        bound.config = keeping(listed(&[VAULT]));
        bound.config.compaction_enabled = false;
        handler.bind_route(test_route(route), bound);
    }
    (handler, store, dir)
}

async fn is_refused(handler: &Handler, route: u16, request: Value) -> bool {
    let asked = handler.handle_transform_for_test(test_route(route), request);
    matches!(asked.await, PreparedOutcome::Error { code, .. } if code == "session_unresolved")
}

/// A session that the harness folds holds the rows of its transient answers alone, and they are no content that a second
/// root would have to show: it joins by the ids of the session's row, as without a listed tool. One without them is refused,
/// one beside an ordinary row of a message outside the window too, and each behind a reset, which leaves the row no id.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_second_root_joins_a_session_that_holds_rows_of_transient_answers_alone() {
    let (handler, store, _dir) = three_roots("pi").await;
    let turn = [("u1", "ask"), ("a1", "call vault"), ("r1", "result vault")];
    let shown = [&turn[..], &[("a2", "say"), ("u2", "ask")]].concat();
    let window = |shown: &[(&str, &str)]| shown_as("pi", shown);
    pass(&handler, window(&shown)).await;
    let stored = store.all_block_identities_for_test(SESSION).into_keys();
    assert!(stored.eq(["a2", "r1"]));
    assert!(is_refused(&handler, 8, window(&shown[..2])).await);
    source_capture_tests::pass_on(&handler, test_route(8), window(&shown)).await;
    let ordinary = json!({ "outside": [{ "kind_tag": "text", "byte_fingerprint": "a digest" }] });
    let ordinary: BTreeMap<String, Vec<BlockIdentity>> = serde_json::from_value(ordinary).unwrap();
    store.upsert_block_identities_for_test(SESSION, ordinary);
    assert!(is_refused(&handler, 9, window(&shown)).await);
    let version = store.load(SESSION).unwrap().row_version;
    store.reset_session_for_recomp(SESSION, version).unwrap();
    assert!(is_refused(&handler, 9, window(&shown)).await);
}

/// A digest that stands beside the mark of an unreadable list is of the message all the same, so a second root that shows it
/// joins, and one that shows other words under its id does not. A comparison of whole identities refuses both.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_second_root_joins_by_a_digest_that_has_the_mark_of_an_unreadable_list() {
    let (handler, store, _dir, project) = bound(Arc::default(), "pi", &[]).await;
    let turn = [
        ("u1", "ask"),
        ("a1", "call lathe"),
        ("r1", "result lathe"),
        ("u2", "ask"),
    ];
    let turn = shown_as("pi", &turn);
    pass(&handler, turn.clone()).await;
    let mut unread = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
    unread.config = keeping(transient::TransientTools::every());
    handler.bind_route(test_route(7), unread);
    pass(&handler, turn.clone()).await;
    let stored = store.all_block_identities_for_test(SESSION);
    let result = &stored["r1"][0];
    assert!(result.unread_list && result.byte_fingerprint != TRANSIENT_DIGEST);
    let of_the_result = |request: &Value| {
        let rows = request["native_messages"].as_array().unwrap()[1..3].iter();
        let rows: Vec<_> = rows.cloned().map(Arc::new).collect();
        derived("pi", &rows)
    };
    // The call beside it is in no row here, so the result alone decides.
    store.upsert_block_identities_for_test(SESSION, BTreeMap::from([("a1".to_owned(), vec![])]));
    let shows = |messages: Vec<Arc<IngressMessage>>| {
        crate::transform::window_shows_session(&store, SESSION, messages.into_iter().collect())
    };
    assert!(shows(of_the_result(&turn)).unwrap());
    let mut other = turn;
    other["native_messages"][2]["message"]["content"][0]["text"] = json!("other words");
    assert!(!shows(of_the_result(&other)).unwrap());
}

/// On a root that holds no lineage of the session `memory.capture` answers the same whether or not the session has withheld
/// something, and whether or not its state decodes: an offer waits for a pass there. A daemon that reads the mark by the
/// session's id alone queues the one, holds the other, and fails the third.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_offer_on_another_root_tells_nothing_of_the_session() {
    for (tools, broken) in [(&[][..], false), (&[VAULT], false), (&[VAULT], true)] {
        let (handler, store, dir, _project) = bound(Arc::default(), "pi", tools).await;
        let turn = [("u1", "ask"), ("a1", "call vault"), ("r1", "result vault")];
        pass(&handler, shown_as("pi", &turn)).await;
        if broken {
            let foreign = "UPDATE cache_state SET meta=json_remove(meta,'$.initialized'), row_version=row_version+1";
            let changed = store.with_fenced_conn_for_test(|conn| conn.execute(foreign, []));
            assert_eq!(changed.unwrap(), 1);
        }
        let elsewhere = dir.path().join("elsewhere");
        std::fs::create_dir(&elsewhere).unwrap();
        bind(&handler, 8, &elsewhere, "pi", &[]);
        let offers = json!([assistant("m5", "say")]);
        assert_eq!(offer_on(&handler, 8, offers).await, 0);
        assert_eq!(held(&handler, 8), ["m5"], "{tools:?}, {broken}");
        assert_eq!(queued(&dir), [""; 0], "{tools:?}, {broken}");
    }
    // Nor does it on the session's own root for another person than the one whose route made the session.
    for (tools, person, is_held) in [
        (&[][..], "bob", true),
        (&[VAULT], "bob", true),
        (&[], "alice", false),
        (&[VAULT], "alice", true),
    ] {
        let (handler, _store, _dir, project) = bound(Arc::default(), "pi", &[]).await;
        let bind = |route: u16, tools: &[&str], person: &str| {
            let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
            bound.config = keeping(listed(tools));
            bound.principal = Some(person.to_owned());
            handler.bind_route(test_route(route), bound);
        };
        bind(7, tools, "alice");
        let turn = [("u1", "ask"), ("a1", "call vault"), ("r1", "result vault")];
        pass(&handler, shown_as("pi", &turn)).await;
        bind(8, &[], person);
        let jobs = offer_on(&handler, 8, json!([assistant("m5", "say")])).await;
        assert_eq!(jobs, usize::from(!is_held), "{tools:?}, {person}");
        assert_eq!(
            held(&handler, 8).len(),
            usize::from(is_held),
            "{tools:?}, {person}"
        );
    }
    // So it goes by the mark that the store alone holds, behind a restart.
    for (tools, person, is_held) in [
        (&[][..], "bob", true),
        (&[], "alice", false),
        (&[VAULT], "alice", true),
    ] {
        let (handler, store, dir, project) = bound(Arc::default(), "pi", &[]).await;
        let bind = |handler: &Handler, tools: &[&str], person: &str| {
            let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
            bound.config = keeping(listed(tools));
            bound.principal = Some(person.to_owned());
            handler.bind_route(test_route(8), bound);
        };
        bind(&handler, tools, "alice");
        let turn = [("u1", "ask"), ("a1", "call vault"), ("r1", "result vault")];
        source_capture_tests::pass_on(&handler, test_route(8), shown_as("pi", &turn)).await;
        settled(&handler).await;
        drop((handler, store));
        let (handler, _store) = fold_authority_handler_tests::restarted(&dir).await;
        bind(&handler, &[], person);
        offer_on(&handler, 8, json!([assistant("m5", "say")])).await;
        assert_eq!(
            held(&handler, 8).len(),
            usize::from(is_held),
            "{tools:?}, {person}"
        );
    }
    // Where the store's rows of the roots are gone, a root on which this process serves the session is another's all the same.
    let (handler, store, dir, _project) = bound(Arc::default(), "pi", &[]).await;
    pass(&handler, shown_as("pi", &[("u1", "ask")])).await;
    let gone = store
        .with_fenced_conn_for_test(|conn| conn.execute("DELETE FROM transform_session_roots", []));
    assert_eq!(gone.unwrap(), 1);
    let elsewhere = dir.path().join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    bind(&handler, 8, &elsewhere, "pi", &[]);
    offer_on(&handler, 8, json!([assistant("m5", "say")])).await;
    assert_eq!(held(&handler, 8), ["m5"]);
    // Once a pass on that root shows the message, what waited there is queued, also where no list names a tool, and where the
    // pass comes on another route.
    let (handler, _store, dir, _project) = bound(Arc::default(), "pi", &[]).await;
    let turn = [("u1", "ask")];
    pass(&handler, shown_as("pi", &turn)).await;
    let elsewhere = dir.path().join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    bind(&handler, 8, &elsewhere, "pi", &[]);
    let later = [&turn[..], &[("a2", "say")]].concat();
    assert_eq!(
        offer_on(&handler, 8, json!([assistant("a2", "other words")])).await,
        0
    );
    bind(&handler, 9, &elsewhere, "pi", &[]);
    source_capture_tests::pass_on(&handler, test_route(9), shown_as("pi", &later)).await;
    settled(&handler).await;
    assert_eq!(held(&handler, 8), [""; 0]);
    // The pass queues the message by its own words too.
    let store = rusqlite::Connection::open(store_file(&dir.path().join("data"))).unwrap();
    let offered =
        "SELECT count(*) FROM memory_capture_jobs WHERE message_id='a2' AND text='other words'";
    let count: i64 = store.query_row(offered, [], |row| row.get(0)).unwrap();
    assert_eq!(count, 1);
}

/// Another person's offer is answered the same, byte for byte, whether or not a pass of the session's own person has shown its
/// message, and no later pass of hers queues it: neither the answer nor the queue tells him which messages she has. It is so on
/// a route that he opened ahead of her pass and behind it. Her own offer of a message that her pass has shown is queued at
/// once, on a second route of hers too, and one that no pass has shown waits for her next one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_one_persons_pass_has_shown_is_told_to_no_other_person() {
    let (handler, _store, dir, project) = bound(Arc::default(), "pi", &[]).await;
    let bind = |route: u16, tools: &[&str], person: &str| {
        let mut bound = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
        bound.config = keeping(listed(tools));
        bound.principal = Some(person.to_owned());
        handler.bind_route(test_route(route), bound);
    };
    let turn = [
        ("u1", "ask"),
        ("a1", "call vault"),
        ("r1", "result vault"),
        ("a2", "say"),
        ("u2", "ask"),
        ("a3", "say"),
    ];
    bind(7, &[VAULT], "alice");
    pass(&handler, shown_as("pi", &turn[..3])).await;
    bind(7, &[], "alice");
    bind(8, &[], "bob");
    pass(&handler, shown_as("pi", &turn)).await;
    for (route, tools, person) in [(9, &[][..], "bob"), (10, &[], "alice")] {
        bind(route, tools, person);
    }
    let answers = async |route: u16, id: &str| {
        let offer = json!({ "method": "memory.capture", "session_id": SESSION, "messages": [assistant(id, "say")] });
        let PreparedOutcome::Response(answer) = handler
            .handle_memory_capture(test_route(route), &offer)
            .await
        else {
            panic!("{route}, {id}");
        };
        settled(&handler).await;
        answer.to_vec()
    };
    for route in [8, 9] {
        assert_eq!(
            answers(route, "a3").await,
            answers(route, "m9").await,
            "{route}"
        );
        assert_eq!(held(&handler, route), ["a3", "m9"]);
    }
    for route in [7, 10] {
        assert_ne!(
            answers(route, "a3").await,
            answers(route, "m9").await,
            "{route}"
        );
        assert_eq!(held(&handler, route), ["m9"]);
    }
    let before = queued(&dir);
    let later = [&turn[..], &[("u3", "ask"), ("m9", "say")]].concat();
    pass(&handler, shown_as("pi", &later)).await;
    assert_eq!([7, 10].map(|route| held(&handler, route)), [[""; 0]; 2]);
    assert_eq!([8, 9].map(|route| held(&handler, route)), [["a3", "m9"]; 2]);
    let count = |ids: Vec<String>| ids.iter().filter(|id| *id == "m9").count();
    assert_eq!((count(before), count(queued(&dir))), (0, 1));
}

/// A root whose directory is gone is the session's by the name that it had at the bind, over a route through a link above it,
/// so an offer there is queued at once. Once the link leads elsewhere, to where no such directory stands either, it waits. It
/// rejects an offer that asks for the resolved root alone, and one that does not ask whether the link still leads there.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_offer_through_a_link_above_a_removed_root_goes_by_where_the_link_leads() {
    let (handler, _store, dir, _project) = bound(Arc::default(), "pi", &[]).await;
    let above = canonical_root(dir.path());
    let (root, link) = (above.join("a/p"), above.join("l"));
    std::fs::create_dir_all(&root).unwrap();
    std::os::unix::fs::symlink(above.join("a"), &link).unwrap();
    bind(&handler, 7, &root, "pi", &[]);
    pass(&handler, shown_as("pi", &[("u1", "ask")])).await;
    handler.unbind_route(test_route(7));
    std::fs::remove_dir(&root).unwrap();
    bind(&handler, 8, &link.join("p"), "pi", &[]);
    for (id, leads_elsewhere) in [("m5", false), ("m6", true)] {
        if leads_elsewhere {
            std::fs::remove_file(&link).unwrap();
            std::os::unix::fs::symlink(above.join("b"), &link).unwrap();
        }
        let offer = json!({ "method": "memory.capture", "session_id": SESSION, "messages": [assistant(id, "say")] });
        handler.handle_memory_capture(test_route(8), &offer).await;
        settled(&handler).await;
        assert_eq!(
            held(&handler, 8).contains(&id.to_owned()),
            leads_elsewhere,
            "{id}"
        );
    }
}

/// One message of OpenCode's can hold a durable step and the answer, so its row holds digests and the word. It is no content
/// either, and the ids alone let a second root join, also with other words in the durable step.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_second_root_joins_beside_a_message_that_is_withheld_in_part() {
    let (handler, store, _dir) = three_roots("opencode").await;
    let steps = "step, say, call vault, step, say";
    let shown = [("u1", "ask"), ("a1", steps), ("u2", "ask")];
    pass(&handler, shown_as("opencode", &shown)).await;
    let stored = store.all_block_identities_for_test(SESSION);
    assert!(stored.keys().eq(["a1"]));
    let mut words = stored["a1"]
        .iter()
        .map(|block| block.byte_fingerprint == TRANSIENT_DIGEST);
    assert!(words.next() == Some(false) && words.next_back() == Some(true));
    assert!(is_refused(&handler, 8, shown_as("opencode", &shown[..2])).await);
    let mut other = shown_as("opencode", &shown);
    other["native_messages"][1]["parts"][1]["text"] = json!("other words");
    source_capture_tests::pass_on(&handler, test_route(8), other).await;
}

/// A bare text of Pi's has no block, so no block's row says that it is an answer. It is a source once unlisted alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_in_a_bare_text_stays_withheld_once_its_result_has_left_the_window() {
    let digest = hex(&sha2::Sha256::digest("made")[1..16]).into_bytes();
    let shown = [("r1", "result vault"), ("a2", "bare"), ("u2", "ask")];
    let ahead = [("u1", "ask"), ("a1", "call vault")];
    for tools in [&[VAULT][..], &[]] {
        let (handler, _store, dir, _project) = bound(Arc::default(), "pi", tools).await;
        for shown in [&[&ahead[..], &shown].concat(), &shown[1..]] {
            pass(&handler, shown_as("pi", shown)).await;
        }
        let found = found_below(dir.path(), &[("the text".to_owned(), digest.clone())]);
        assert_eq!(found.is_empty(), !tools.is_empty(), "{found:#?}");
    }
}

/// Neither a reset of the session's folds nor a conversation that goes on under a new key takes from the daemon which
/// message is an answer. A daemon that knows it by the rows of the folds alone keeps it once its result has left the window.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_stays_withheld_behind_a_reset_and_under_a_new_key() {
    let needles = needles("pi");
    let rows = &turn("pi")[..5];
    let kept = [
        &[row("pi", "s1", "ask")],
        &rows[3..],
        &[row("pi", "u2", "ask")],
    ]
    .concat();
    for (is_moved, is_reset, seen) in [
        (false, true, 5),
        (true, false, 5),
        (true, false, 3),
        (true, true, 3),
    ] {
        let (handler, store, dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
        pass(&handler, request("pi", &rows[..seen], 0, 1_000)).await;
        let mut later = request("pi", &kept, 0, 1_000);
        if is_moved {
            let mut moved = binding_with_harness(project.to_str().unwrap(), "pi", "moved");
            moved.config = keeping(listed(&[VAULT]));
            handler.bind_route(test_route(7), moved);
            later["session_id"] = json!("moved");
            later["lineage_switched"] = json!(true);
            later["prior_conversation_key"] = json!(SESSION);
            (later["descent_edge_id"], later["new_epoch"]) = (json!(1), json!(1));
        }
        if is_reset {
            let version = store.load(SESSION).unwrap().row_version;
            store.reset_session_for_recomp(SESSION, version).unwrap();
        }
        let served = pass(&handler, later).await;
        assert_ne!(served["action"], "PASSTHROUGH", "{served}");
        let found = found_below(dir.path(), &needles);
        assert_eq!(found, BTreeSet::new(), "moved: {is_moved}, seen: {seen}");
        assert_eq!(queued(&dir), [""; 0]);
        // Once a pass under the new key has taken the state over, an emptied list lets go of nothing.
        if is_moved {
            let mut moved = binding_with_harness(project.to_str().unwrap(), "pi", "moved");
            moved.config = keeping(listed(&[]));
            handler.bind_route(test_route(7), moved);
            let mut again = request("pi", &kept, 0, 1_000);
            again["session_id"] = json!("moved");
            pass(&handler, again).await;
            assert_eq!(found_below(dir.path(), &needles), BTreeSet::new(), "{seen}");
        }
    }
}

/// A list of tasks that the harness hands over by itself can be an argument of a transient answer, and no pass has shown its
/// call by then. So a route with a listed tool takes none, whatever its passes have shown, and neither does a session that has
/// withheld something once its list is empty. A session that withheld nothing takes it on a route without a listed tool.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_route_with_a_transient_tool_takes_no_task_list_from_the_harness() {
    let (handler, store, _dir, project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let rows = turn("opencode");
    let set = async |call: &str| {
        let state =
            json!([{ "id": "1", "content": TODO, "status": "in_progress", "priority": "high" }]);
        let request = json!({ "method": "todo_state.set", "session_id": SESSION,
            "state_json": state.to_string(), "owner_message_id": call });
        let answer = handler.handle_todo_state_set_value(test_route(7), &request);
        assert_eq!(tool_body(answer.await)["ok"], true);
        store.load(SESSION).unwrap().meta.last_todo_state
    };
    for shown in [1, 2, rows.len()] {
        pass(&handler, request("opencode", &rows[..shown], 0, 1_000)).await;
        assert_eq!(set("c2").await, None, "{shown}");
    }
    // Nor does the harness's copy of its state give one, or a frozen pair of it, and what is stored of both stays.
    let state = |words: &str| {
        json!([{ "id": "1", "content": words, "status": "in_progress", "priority": "high" }])
            .to_string()
    };
    let sync = async |words: &str, number: u64| {
        let pair = injection::build_synthetic_todo_pair(&state(words)).unwrap();
        let request = json!({ "method": "state_sync", "session_id": SESSION, "shadow_generation": 0, "expected_shadow_seq": number,
            "last_todo_state": state(words), "project_memory_epoch": number + 5,
            "todo_synthetic_anchor": { "call_id": pair.call_id, "message_id": "m0", "state_json": state(words) } });
        let answer = handler.dispatch_value(test_route(7), request).await;
        assert_eq!(tool_body(answer)["ok"], true);
        let meta = store.load(SESSION).unwrap().meta;
        assert_eq!(meta.project_memory_epoch, number + 5);
        (
            meta.last_todo_state,
            meta.synthetic_todo.map(|pair| pair.call_id),
        )
    };
    assert_eq!(sync(TODO, 0).await, (None, None));
    bind(&handler, 7, &project, "opencode", &[]);
    assert_eq!(sync(TODO, 1).await, (None, None));
    assert_eq!(set("c2").await, None);
    // The same session as one that has withheld nothing.
    let forget =
        "UPDATE cache_state SET meta=json_remove(meta,'$.has_withheld'), row_version=row_version+1";
    let forgotten = store.with_fenced_conn_for_test(|conn| conn.execute(forget, []));
    assert_eq!(forgotten.unwrap(), 1);
    let kept = sync("plain words", 2).await;
    assert!(kept.0.is_some() && kept.1.is_some());
    // A list that cannot be read lists each tool. An anchor that does not rebuild is refused there too.
    let mut unread = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
    unread.config = keeping(transient::TransientTools::every());
    handler.bind_route(test_route(7), unread);
    assert_eq!(sync(TODO, 3).await, kept);
    let anchor = async |anchor: Value| {
        let request = json!({ "method": "state_sync", "session_id": SESSION, "shadow_generation": 0, "expected_shadow_seq": 4,
            "todo_synthetic_anchor": anchor });
        handler.dispatch_value(test_route(7), request).await
    };
    let another = json!({ "call_id": "another", "message_id": "m0", "state_json": state(TODO) });
    assert_eq!(
        error_code(anchor(another).await),
        "state_sync_todo_anchor_invalid"
    );
    assert_eq!(tool_body(anchor(Value::Null).await)["ok"], true);
    let meta = store.load(SESSION).unwrap().meta;
    let stands = meta.synthetic_todo.map(|pair| pair.call_id);
    assert_eq!((meta.last_todo_state, stands), kept);
    bind(&handler, 7, &project, "opencode", &[]);
    assert!(set("c9").await.is_some_and(|state| state.contains(TODO)));
}

/// A pass reads the list that the door of the harness did not take, from the newest durable to-do call of its window: one
/// that renders anew, of a session that Eidnara folds, whose window goes to the end of the array.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_later_pass_reads_the_task_list_of_a_durable_call() {
    // Without the first call no result of the listed tool stands in the window.
    let mut rows = turn("opencode");
    rows.remove(1);
    for (is_native, is_followed) in [(false, false), (false, true), (true, false)] {
        let (handler, store, _dir, project) = bound(Arc::default(), "opencode", &[VAULT]).await;
        if is_native {
            let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
            bound.config = keeping(listed(&[VAULT]));
            bound.config.model_chain.clear();
            handler.bind_route(test_route(7), bound);
        }
        let list = || store.load(SESSION).unwrap().meta.last_todo_state;
        pass(&handler, request("opencode", &rows, 0, 1_000)).await;
        let state =
            json!([{ "id": "1", "content": TODO, "status": "in_progress", "priority": "high" }]);
        let set = json!({ "method": "todo_state.set", "session_id": SESSION, "owner_message_id": "c2", "state_json": state.to_string() });
        let answer = handler
            .handle_todo_state_set_value(test_route(7), &set)
            .await;
        assert_eq!((&tool_body(answer)["ok"], list()), (&json!(true), None));
        let mut hard = request("opencode", &rows, 0, 1_000);
        hard["render_config"] = json!("cfg1");
        hard["todo_tool_present"] = json!(true);
        hard["suffix_follows"] = json!(is_followed);
        let served = pass(&handler, hard).await;
        assert_eq!(served["action"], "HARD", "{served}");
        let is_read = list().is_some_and(|list| list.contains(TODO));
        assert_eq!(
            is_read,
            !is_native && !is_followed,
            "{is_native}, {is_followed}"
        );
    }
}

/// A list that a newer to-do call has superseded is shown to nobody, also where that call stands in a transient answer and
/// the daemon does not know what it says. A pass that renders anew places no pair behind it, asks for no further rebuild and
/// leaves a pair that an earlier pass placed where it is. A selection that skips the call shows the older list as the newest.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_pass_shows_a_list_that_a_withheld_call_has_superseded() {
    let list = |id: &str, status: &str| {
        let todos =
            json!([{ "id": "1", "content": "plain words", "status": status, "priority": "high" }]);
        let state = json!({ "status": "completed", "title": "", "metadata": {}, "input": { "todos": todos },
            "output": todos.to_string(), "time": { "start": AT_MS, "end": AT_MS } });
        opencode_row(
            id,
            "assistant",
            AT_MS,
            json!([{ "type": "step-start" },
            { "type": "tool", "callID": id, "tool": "todowrite", "state": state }]),
        )
    };
    let rows = [
        row("opencode", "u1", "ask"),
        list("a1", "in_progress"),
        row("opencode", "u2", "ask"),
        row("opencode", "a2", "step, call vault"),
        list("a3", "completed"),
        row("opencode", "u3", "ask"),
    ];
    // The pair goes where the to-do tool is gone, and where a fold takes the message that it stands behind.
    for (has_a_pair, is_gone) in [(false, false), (true, true), (true, false)] {
        let (handler, store, _dir, _project) = bound(Arc::default(), "opencode", &[VAULT]).await;
        let hard = async |rows: &[Value], config: &str| {
            let mut hard = request("opencode", rows, 0, 1_000);
            hard["render_config"] = json!(config);
            hard["todo_tool_present"] = json!(!is_gone || config != "cfg3");
            let served = pass(&handler, hard).await;
            let meta = store.load(SESSION).unwrap().meta;
            let place = meta.synthetic_todo.map(|pair| pair.anchor_mid);
            (
                served["committed"] == true,
                meta.last_todo_state.is_some(),
                place,
            )
        };
        let mut placed = None;
        if has_a_pair {
            placed = hard(&rows[..3], "cfg1").await.2;
            assert!(placed.is_some());
        }
        assert_eq!(hard(&rows, "cfg2").await, (true, true, placed.clone()));
        assert_eq!(hard(&rows, "cfg2").await, (false, true, placed));
        if !is_gone {
            let fold = stored_comp(1, 1, 3, "u2", "a segment");
            store.append_history_segments(SESSION, &[fold]).unwrap();
        }
        assert_eq!(hard(&rows, "cfg3").await.2, None, "{is_gone}");
    }
}

/// The rows of a to-do call of the model whose one open item is `words`, with the call's result.
fn to_do(harness: &str, id: &str, words: &str) -> Vec<Value> {
    let todos =
        json!([{ "id": "1", "content": words, "status": "in_progress", "priority": "high" }]);
    if harness == "pi" {
        let call = json!({ "type": "toolCall", "id": id, "name": "todowrite", "arguments": { "todos": todos } });
        let step = json!({ "role": "assistant", "stopReason": "toolUse", "timestamp": AT_MS, "content": [call] });
        let result = json!({ "role": "toolResult", "toolCallId": id, "toolName": "todowrite", "isError": false,
            "content": [{ "type": "text", "text": todos.to_string() }], "timestamp": AT_MS });
        return vec![pi_row(id, step), pi_row(&format!("{id}-result"), result)];
    }
    let state = json!({ "status": "completed", "title": "", "metadata": {}, "input": { "todos": todos },
        "output": todos.to_string(), "time": { "start": AT_MS, "end": AT_MS } });
    let call = json!({ "type": "tool", "callID": id, "tool": "todowrite", "state": state });
    let step = json!([{ "type": "step-start" }, call]);
    vec![opencode_row(id, "assistant", AT_MS, step)]
}

/// A turn with a to-do call of the older list, and a turn that calls the listed tool and makes a to-do call of the newer
/// list in its answer.
fn two_lists(harness: &str) -> [Vec<Value>; 2] {
    let ask = |id: &str| vec![row(harness, id, "ask")];
    let step = match harness {
        "pi" => vec![
            row(harness, "a2", "call vault"),
            row(harness, "a2-result", "result vault"),
        ],
        _ => vec![row(harness, "a2", "step, call vault")],
    };
    [
        [ask("u1"), to_do(harness, "a1", "the older list")].concat(),
        [ask("u2"), step, to_do(harness, "a3", "the newer list")].concat(),
    ]
}

/// A request over `rows` under `config`, with the to-do tool there.
fn configured(harness: &str, rows: &[Value], config: &str) -> Value {
    let mut request = request(harness, rows, 0, 1_000);
    request["render_config"] = json!(config);
    request["todo_tool_present"] = json!(true);
    request
}

/// What a pass over `rows` serves that renders anew under `config`.
async fn rendered(handler: &Handler, harness: &str, rows: &[Value], config: &str) -> String {
    let served = pass(handler, configured(harness, rows, config)).await;
    assert_eq!(served["action"], "HARD", "{served}");
    served.to_string()
}

/// The first item of each to-do pair of the daemon's own in what a pass serves.
fn pairs(served: &Value) -> Vec<String> {
    let rows = served["native_messages"].as_array().unwrap().iter();
    let blocks = rows.flat_map(|row| {
        row["parts"]
            .as_array()
            .or(row["message"]["content"].as_array())
    });
    let calls = blocks.flatten().filter_map(|block| {
        let id = block["callID"].as_str().or(block["id"].as_str())?;
        let input = block.pointer("/state/input").or(block.get("arguments"))?;
        id.starts_with("synthetic_todo_")
            .then(|| input["todos"][0]["content"].as_str())?
    });
    calls.map(str::to_owned).collect()
}

/// Brings the session's state to one that a hook or an edit leaves behind.
fn edit_state(store: &MemoryStore, edit: impl FnOnce(&mut memory_store::ModuleMeta)) {
    let mut loaded = store.load(SESSION).unwrap();
    edit(&mut loaded.meta);
    let (version, core) = (loaded.row_version, &loaded.core);
    store.commit(SESSION, version, core, &loaded.meta).unwrap();
}

/// Folds the messages of `rows` behind the first `folded`.
fn fold(store: &MemoryStore, rows: &[Value], folded: usize) {
    let last = rows.last().unwrap();
    let id = last.pointer("/info/id").unwrap_or(&last["id"]);
    let (first, end) = (folded as i64 + 1, rows.len() as i64);
    let number = if folded == 0 { 1 } else { 2 };
    let segment = stored_comp(number, first, end, id.as_str().unwrap(), "a segment");
    store.append_history_segments(SESSION, &[segment]).unwrap();
}

/// A fold that takes the withheld call does not bring the older list back: no pass behind it shows the model a pair of the
/// list that the call superseded. Unlisted, the same passes show the newer list. Rejects a daemon that knows a list for
/// superseded only while the withheld call stands behind the last fold.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn no_pass_behind_a_fold_shows_a_list_that_a_withheld_call_superseded() {
    for (harness, is_listed) in [
        ("opencode", false),
        ("pi", false),
        ("opencode", true),
        ("pi", true),
    ] {
        let tools: &[&str] = if is_listed { &[VAULT] } else { &[] };
        let (handler, store, _dir, _project) = bound(Arc::default(), harness, tools).await;
        let turns = two_lists(harness).concat();
        let window = [&turns[..], &[row(harness, "u3", "ask")]].concat();
        rendered(&handler, harness, &window, "cfg1").await;
        fold(&store, &turns, 0);
        for config in ["cfg2", "cfg3"] {
            let served = rendered(&handler, harness, &window, config).await;
            let of = format!("{harness}, listed: {is_listed}: {served}");
            assert!(!served.contains("the older list"), "{of}");
            assert_eq!(served.contains("the newer list"), !is_listed, "{of}");
        }
        let version = || store.load(SESSION).unwrap().row_version;
        let settled = version();
        let again = pass(&handler, configured(harness, &window, "cfg3")).await;
        assert_eq!(version(), settled, "{again}");
        let shown: &[&str] = if is_listed { &[] } else { &["the newer list"] };
        assert_eq!(pairs(&again), shown, "{again}");
    }
}

/// A to-do call that wrote no list is no newer list. The result of a withheld one tells it: where the harness refused the
/// call, the list that stands stays, and where it took the call, the older list is superseded, also by a list that the
/// daemon cannot read. A durable call without a list hides no withheld one behind it. Rejects a selection that counts each
/// call by its name, and one that goes by what the daemon can read.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_to_do_call_that_wrote_no_list_supersedes_none_and_hides_no_withheld_one() {
    for (harness, words, input, is_refused) in [
        // The harness refused the withheld call, whether the daemon can read its list or not.
        ("opencode", "", Some(json!({})), true),
        ("opencode", "the newer list", None, true),
        ("pi", "the newer list", None, true),
        // It took the call, also where the daemon cannot read the list, and where the list is empty.
        ("opencode", "", Some(json!({})), false),
        ("pi", "", Some(json!({ "todos": "text" })), false),
        ("opencode", "", Some(json!({ "todos": [] })), false),
    ] {
        let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
        let pair = || store.load(SESSION).unwrap().meta.synthetic_todo;
        let [older, newer] = two_lists(harness);
        let mut call = to_do(harness, "a3", words);
        if let Some(input) = input {
            let at = match harness {
                "pi" => "/message/content/0/arguments",
                _ => "/parts/1/state/input",
            };
            *call[0].pointer_mut(at).unwrap() = input;
        }
        let result = call.last_mut().unwrap();
        if is_refused && harness == "pi" {
            result["message"]["isError"] = json!(true);
        } else if is_refused {
            result["parts"][1]["state"]["status"] = json!("error");
            result["parts"][1]["state"]["error"] = json!("refused");
        }
        let step = if harness == "pi" { 3 } else { 2 };
        let turns = [&older[..], &newer[..step], &call].concat();
        rendered(&handler, harness, &turns, "cfg1").await;
        assert_eq!(pair().is_some(), is_refused, "{harness}, {words}");
        fold(&store, &turns, 0);
        let window = [&turns[..], &[row(harness, "u4", "ask")]].concat();
        let served = rendered(&handler, harness, &window, "cfg2").await;
        assert_eq!(served.contains("the older list"), is_refused, "{served}");
        assert_eq!(
            pair().map(|pair| pair.anchor_mid),
            is_refused.then_some(None)
        );
    }
    // A durable call without a list behind the withheld one.
    let harness = "opencode";
    let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
    let mut unread = to_do(harness, "a4", "");
    unread[0]["parts"][1]["state"]["input"] = json!({});
    let turns = [
        &two_lists(harness).concat()[..],
        &[row(harness, "u3", "ask")],
        &unread,
    ]
    .concat();
    rendered(&handler, harness, &turns, "cfg1").await;
    assert_eq!(store.load(SESSION).unwrap().meta.synthetic_todo, None);
}

/// The older list is stored on while the withheld call stands in the tail, and a fold over the older call places its pair
/// where the person takes the turn of the withheld call back. A later durable call is read as well, and a window that ends
/// between the two takes nothing of its list, with a fold over the withheld call or with none. Rejects a list that the
/// sight of a withheld call takes, and one that each fold over such a call takes, not that of an older list alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_list_is_read_again_once_the_withheld_call_behind_it_is_taken_back() {
    let harness = "opencode";
    let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
    let meta = || store.load(SESSION).unwrap().meta;
    let holds = |words: &str| meta().last_todo_state.unwrap_or_default().contains(words);
    let [older, newer] = two_lists(harness);
    rendered(&handler, harness, &older, "cfg1").await;
    let window = [&older[..], &newer].concat();
    pass(&handler, configured(harness, &window, "cfg1")).await;
    assert!(holds("the older list"));
    let ask = [row(harness, "u3", "ask")];
    let undone = [&older[..], &ask].concat();
    rendered(&handler, harness, &undone, "cfg2").await;
    assert!(holds("the older list"));
    fold(&store, &older, 0);
    let served = rendered(&handler, harness, &undone, "cfg3").await;
    assert!(served.contains("the older list"), "{served}");
    assert_eq!(meta().synthetic_todo.unwrap().anchor_mid, None);
    let later = [&window[..], &ask, &to_do(harness, "a4", "the third list")].concat();
    rendered(&handler, harness, &later, "cfg4").await;
    assert!(holds("the third list"));
    let mut request = configured(harness, &window, "cfg4");
    request["suffix_follows"] = json!(true);
    pass(&handler, request.clone()).await;
    assert!(holds("the third list"));
    fold(&store, &window, older.len());
    assert_eq!(pass(&handler, request).await["action"], "HARD");
    assert!(holds("the third list") && meta().synthetic_todo.is_some());
}

/// Where a fold has covered the older call by the time that the person takes the turn of the withheld call back, the agent
/// has the older list again, and the withheld call's list stands in no answer and no file. Rejects a pass that stores it in
/// the place of the older one, which the look at the files finds.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_withheld_list_that_is_taken_back_behind_a_fold_stands_nowhere() {
    let harness = "opencode";
    let (handler, store, dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
    let [older, newer] = two_lists(harness);
    let found = |words: &str| found_below(dir.path(), &[(words.into(), words.into())]);
    rendered(&handler, harness, &older, "cfg1").await;
    let hash = |words: &str| {
        let list = store.load(SESSION).unwrap().meta.last_todo_state.unwrap();
        let id = injection::synthetic_call_id(&list.replace("the older list", words));
        id.rsplit('_').next().unwrap().to_owned()
    };
    let (older_hash, newer_hash) = (hash("the older list"), hash("the newer list"));
    for stored in ["the older list", &older_hash] {
        assert_ne!(found(stored), BTreeSet::new(), "{stored}");
    }
    fold(&store, &older, 0);
    let window = [&older[..], &newer].concat();
    rendered(&handler, harness, &window, "cfg2").await;
    for withheld in ["the newer list", &newer_hash] {
        assert_eq!(found(withheld), BTreeSet::new(), "{withheld}");
    }
    let window = [&older[..], &[row(harness, "u3", "ask")]].concat();
    let served = rendered(&handler, harness, &window, "cfg3").await;
    assert!(served.contains("the older list"), "{served}");
    assert!(!served.contains("the newer list"), "{served}");
    for withheld in ["the newer list", &newer_hash] {
        assert_eq!(found(withheld), BTreeSet::new(), "{withheld}");
    }
}

/// A fold over a placed pair's message and the withheld call takes the pair away, since the daemon holds no list then to
/// place it by. So it is for a pair that stands ahead of the tail, where an earlier fold left the tail no message of the
/// model, also with a durable and another withheld call behind the fold, and where the pass of the fold is the only one to
/// see the call and a suffix follows its window or the to-do tool is gone. Rejects a pass that leaves the pair and fails for
/// its missing message, and one that goes on showing the older list or shows it once the tool is back.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fold_over_a_placed_list_and_the_withheld_call_drops_the_pair() {
    for (harness, is_ahead, member, has_another) in [
        ("opencode", false, None, false),
        ("pi", false, None, false),
        ("pi", true, None, false),
        ("opencode", true, None, true),
        ("opencode", true, Some(("suffix_follows", true)), true),
        ("opencode", false, Some(("suffix_follows", true)), false),
        ("opencode", true, Some(("suffix_follows", true)), false),
        ("opencode", false, Some(("todo_tool_present", false)), false),
    ] {
        let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
        let pair = || store.load(SESSION).unwrap().meta.synthetic_todo;
        let [older, newer] = two_lists(harness);
        let turns = [&older[..], &newer].concat();
        let folded = if is_ahead { older.len() } else { 0 };
        rendered(&handler, harness, &older, "cfg1").await;
        if is_ahead {
            fold(&store, &older, 0);
            rendered(&handler, harness, &turns[..=folded], "cfg2").await;
        }
        assert_eq!(pair().unwrap().anchor_mid.is_none(), is_ahead, "{harness}");
        let mut window = [&turns[..], &[row(harness, "u3", "ask")]].concat();
        if has_another {
            window.extend(to_do(harness, "a4", "some words"));
            window.push(row(harness, "a5", "step, call vault"));
            window.extend(to_do(harness, "a6", "other words"));
        }
        if member.is_none() || has_another {
            rendered(&handler, harness, &window, "cfg3").await;
            assert!(pair().is_some(), "{harness}, ahead: {is_ahead}");
        }
        fold(&store, &turns, folded);
        if let Some((name, value)) = member {
            let mut request = configured(harness, &turns, "cfg3");
            request[name] = json!(value);
            let served = pass(&handler, request).await;
            assert!(!served.to_string().contains(" list"), "{served}");
        }
        for config in ["cfg4", "cfg5"] {
            let served = rendered(&handler, harness, &window, config).await;
            let of = format!("{harness}, {is_ahead}, {member:?}, {has_another}: {served}");
            assert!(!served.contains(" list"), "{of}");
            let meta = store.load(SESSION).unwrap().meta;
            assert_eq!(meta.last_todo_state.is_some(), has_another);
            assert_eq!(meta.synthetic_todo, None);
        }
    }
}

/// A list that the agent wrote behind the withheld call is its current one, and a fold over that call leaves it: the same
/// pass serves its pair, whether the fold takes its call too or the call stands in the tail, also in a step that was
/// aborted, behind which no pair has a place. A window that a suffix follows reads no list, so its fold over both calls
/// leaves none, and not the older one. Rejects a fold that takes each list or each pair, and one that looks at its newest
/// call alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fold_over_a_withheld_call_leaves_the_list_that_was_written_behind_it() {
    let harness = "opencode";
    for (is_folded, was_aborted, is_followed) in [
        (true, false, false),
        (false, false, false),
        (false, true, false),
        (true, false, true),
    ] {
        let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
        let [older, newer] = two_lists(harness);
        let superseded = [&older[..], &newer].concat();
        let mut third = to_do(harness, "a4", "the third list");
        if was_aborted {
            third[0]["info"]["error"] = json!({ "name": "MessageAbortedError" });
        }
        let turns = [&superseded[..], &[row(harness, "u3", "ask")], &third].concat();
        rendered(&handler, harness, &older, "cfg1").await;
        fold(&store, if is_folded { &turns } else { &superseded }, 0);
        if is_followed {
            let mut followed = configured(harness, &turns, "cfg2");
            followed["suffix_follows"] = json!(true);
            assert_eq!(pass(&handler, followed).await["action"], "HARD");
        }
        let window = [&turns[..], &[row(harness, "u4", "ask")]].concat();
        let served = pass(&handler, configured(harness, &window, "cfg3")).await;
        assert!(!served.to_string().contains("the older list"), "{served}");
        let shown: &[&str] = if is_followed {
            &[]
        } else {
            &["the third list"]
        };
        assert_eq!(pairs(&served), shown, "{served}");
        let anchor = store.load(SESSION).unwrap().meta.synthetic_todo;
        let has_a_place = anchor.is_some_and(|pair| pair.anchor_mid.is_some());
        assert_eq!(has_a_place, !is_folded && !was_aborted);
        // The window still shows the folded call to a pass that defers, which takes nothing more.
        let again = pass(&handler, configured(harness, &window, "cfg3")).await;
        assert_eq!(again["action"], "SOFT+", "{again}");
        let meta = store.load(SESSION).unwrap().meta;
        assert_eq!(meta.synthetic_todo.is_some(), !is_followed);
        edit_state(&store, |meta| {
            meta.last_todo_state_owner_message_id = None;
            meta.last_todo_state_place = None;
        });
        pass(&handler, configured(harness, &window, "cfg3")).await;
        let kept = store.load(SESSION).unwrap().meta.last_todo_state;
        assert_eq!(kept, meta.last_todo_state);
    }
}

/// One message of OpenCode can hold several steps: a list, the listed tool, a withheld list in the answer, and a later one.
/// A fold over the message leaves the later list where a pass has read it, and no list where none has. Rejects a comparison
/// of messages, and one that takes the newest call of the message for the one that wrote the stored list.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fold_over_the_steps_of_one_message_tells_their_lists_apart() {
    let harness = "opencode";
    let (older, newer, third) = ("the older list", "the newer list", "the third list");
    let parts = |row: Value| row["parts"].as_array().unwrap().clone();
    let list = |id: String, words: &str| parts(to_do(harness, &id, words).remove(0));
    let message = |steps: &[Value]| opencode_row("a1", "assistant", AT_MS, json!(steps));
    let ask = |id: &str| row(harness, id, "ask");
    // The lists behind the listed tool, of which the first stands in the answer, and what the pair shows in the end.
    for (behind, is_read, shown) in [
        (&[newer, third][..], true, Some(third)),
        (&[newer, third], false, None),
        (&[newer, older, third], false, None),
        (&[newer], true, None),
        (&[older], true, None),
    ] {
        let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
        let mut steps = list("c0".into(), older);
        let first = [ask("u1"), message(&steps)];
        steps.extend(parts(row(harness, "a1", "step, call vault")));
        for (number, words) in (1..).zip(behind) {
            steps.extend(list(format!("c{number}"), words));
        }
        let whole = [ask("u1"), message(&steps)];
        rendered(&handler, harness, &first, "cfg1").await;
        pass(&handler, configured(harness, &whole, "cfg1")).await;
        assert!(store.load(SESSION).unwrap().meta.last_todo_state.is_some());
        fold(&store, &whole, 0);
        let mut request = configured(harness, &whole, "cfg2");
        request["suffix_follows"] = json!(!is_read);
        assert_eq!(pass(&handler, request).await["action"], "HARD");
        let window = [&whole[..], &[ask("u2")]].concat();
        let served = pass(&handler, configured(harness, &window, "cfg3")).await;
        assert_eq!(pairs(&served), shown.as_slice(), "{behind:?}: {served}");
    }
}

/// As a plugin sends it, the window behind a fold begins at the message that the fold ends on, so the call that wrote the
/// older list is not in it. Rejects a pass that takes a list whose call it does not see for a newer one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_window_from_the_last_fold_on_loses_the_list_that_a_withheld_call_superseded() {
    let harness = "opencode";
    let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
    let [mut older, newer] = two_lists(harness);
    older.extend([row(harness, "u5", "ask"), row(harness, "a5", "step, say")]);
    let turns = [&older[..], &newer].concat();
    rendered(&handler, harness, &older, "cfg1").await;
    fold(&store, &older, 0);
    let begun = pass(&handler, configured(harness, &turns, "cfg2")).await;
    let window = [&turns[older.len() - 1..], &[row(harness, "u3", "ask")]].concat();
    fold(&store, &turns, older.len());
    store.arm_soft_refresh(SESSION).unwrap();
    for (config, action) in [("cfg2", "SOFT"), ("cfg3", "HARD")] {
        let mut request = configured(harness, &window, config);
        request["boundary"] = begun["boundary"].clone();
        let served = pass(&handler, request).await;
        assert_eq!(served["action"], action, "{served}");
        assert!(!served.to_string().contains(" list"), "{served}");
    }
}

/// What a list past the window, a repeated list and an owner of another form ask of the fold over a withheld call, in a
/// window that a suffix follows. Rejects an owner that is looked up by its message alone, a place that is compared with the
/// withheld call alone, a pair that goes though its list stays, and one that goes while its message is not in the window.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_followed_fold_over_a_withheld_call_goes_by_what_the_window_shows_of_the_list() {
    let harness = "opencode";
    let ask = |id: &str| row(harness, id, "ask");
    let [older, newer] = two_lists(harness);
    let superseded = [&older[..], &newer].concat();
    let folds = async |handler: &Handler, rows: &[Value], config: &str| {
        let mut request = configured(harness, rows, config);
        request["suffix_follows"] = json!(true);
        let served = pass(handler, request).await;
        assert_eq!(served["action"], "HARD", "{served}");
        served
    };

    // The harness's hook named the call of the current list and not its message, and no whole window came since.
    let (handler, store, _dir, project) = bound(Arc::default(), harness, &[]).await;
    let third = to_do(harness, "c4", "the third list").remove(0);
    let state = third["parts"][1]["state"]["output"].clone();
    let third = opencode_row("a4", "assistant", AT_MS, third["parts"].clone());
    let turns = [&superseded[..], &[ask("u3"), third]].concat();
    pass(&handler, configured(harness, &older[..1], "cfg1")).await;
    let set = json!({ "method": "todo_state.set", "session_id": SESSION, "owner_message_id": "c4", "state_json": state });
    let answer = handler.handle_todo_state_set_value(test_route(7), &set);
    assert_eq!(tool_body(answer.await)["ok"], true);
    bind(&handler, 7, &project, harness, &[VAULT]);
    fold(&store, &turns, 0);
    folds(&handler, &turns, "cfg2").await;
    let window = [&turns[..], &[ask("u4")]].concat();
    let served = pass(&handler, configured(harness, &window, "cfg3")).await;
    assert_eq!(pairs(&served), ["the third list"], "{served}");

    // An edit took the messages up to the older list, so the place of that list is a number of another message now. Where
    // that is the last message of the window, it is empty and has no block.
    for is_empty in [false, true] {
        let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
        let ahead = ["u6", "u7", "u8"]
            .map(|id| [ask(id), row(harness, &id.replace('u', "a"), "step, say")]);
        let whole = [&ahead.concat()[..], &superseded].concat();
        rendered(&handler, harness, &whole[..8], "cfg1").await;
        pass(&handler, configured(harness, &whole, "cfg1")).await;
        let behind = ["u3", "u4", "u5", "u9"]
            .map(|id| [ask(id), row(harness, &id.replace('u', "b"), "step, say")]);
        let mut edited = [&newer[..], &behind.concat()].concat();
        if is_empty {
            edited.truncate(7);
            edited.push(row(harness, "b7", "nothing"));
        }
        fold(&store, &newer, 0);
        folds(&handler, &edited, "cfg2").await;
        assert_eq!(store.load(SESSION).unwrap().meta.last_todo_state, None);
    }

    // The current list repeats the older one, whose pair stands ahead of the tail, also where the store masks the text.
    let secret = ["Rotate password", "=", "hunter-two"].concat();
    for words in ["the older list", &secret] {
        let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
        let older = [&older[..1], &to_do(harness, "a1", words)].concat();
        let again = to_do(harness, "a4", words);
        let turns = [&older[..], &newer, &[ask("u3")], &again].concat();
        rendered(&handler, harness, &older, "cfg1").await;
        fold(&store, &older, 0);
        rendered(&handler, harness, &turns[..=older.len()], "cfg2").await;
        rendered(&handler, harness, &turns, "cfg3").await;
        let meta = store.load(SESSION).unwrap().meta;
        assert_eq!(meta.synthetic_todo.unwrap().anchor_mid, None);
        assert_eq!(meta.last_todo_state_owner_message_id.as_deref(), Some("a4"));
        fold(&store, &turns, older.len());
        let served = folds(&handler, &turns, "cfg3").await;
        assert_eq!(pairs(&served).len(), 1, "{served}");
    }

    // The owner is known by its message, and a call of another message has the same id.
    let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
    let mut named = [&superseded[..], &[ask("u3")]].concat();
    named.extend(to_do(harness, "m4", "the third list"));
    named[1]["parts"][1]["callID"] = json!("m4");
    named[6]["parts"][1]["callID"] = json!("c4");
    rendered(&handler, harness, &named, "cfg1").await;
    fold(&store, &superseded, 0);
    folds(&handler, &named[..6], "cfg2").await;
    let list = store.load(SESSION).unwrap().meta.last_todo_state;
    assert!(list.is_some_and(|list| list.contains("the third list")));

    // The tool was listed in the middle of the session, and the pair waits for a message past the window.
    let (handler, store, _dir, project) = bound(Arc::default(), harness, &[]).await;
    let said = row(harness, "a5", "step, say");
    let turns = [&superseded[..], &[ask("u3"), said]].concat();
    rendered(&handler, harness, &turns, "cfg1").await;
    let anchor = || store.load(SESSION).unwrap().meta.synthetic_todo?.anchor_mid;
    assert_eq!(anchor().as_deref(), Some("a5"));
    bind(&handler, 7, &project, harness, &[VAULT]);
    fold(&store, &superseded, 0);
    let served = folds(&handler, &turns[..=superseded.len()], "cfg2").await;
    assert_eq!(pairs(&served).len(), 0, "{served}");
    assert_eq!(store.load(SESSION).unwrap().meta.last_todo_state, None);
    assert_eq!(anchor().as_deref(), Some("a5"));
}

/// Pi's calls lose what stands behind the bar of their id, so two calls of one step can share one, and a later step can use
/// one again. Rejects a pass that takes the result of another call, and one that asks each result for its tool's name.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_withheld_call_goes_by_its_own_result() {
    let harness = "pi";
    let [older, newer] = two_lists(harness);
    let made = |id: &str| {
        let mut rows = to_do(harness, "a3", "the newer list");
        rows[0]["message"]["content"][0]["id"] = json!(id);
        rows[1]["message"]["toolCallId"] = json!(id);
        rows
    };
    let shared = |is_refused: bool| {
        let (mut rows, mut ran) = (made("c|two"), row(harness, "b3", "result bash"));
        let bash = json!({ "type": "toolCall", "id": "c|one", "name": "bash", "arguments": { "command": "made" } });
        rows[0]["message"]["content"] = json!([bash, rows[0]["message"]["content"][0]]);
        rows[1]["message"]["isError"] = json!(is_refused);
        ran["message"]["toolCallId"] = json!("c|one");
        ran["message"]["isError"] = json!(!is_refused);
        rows.insert(1, ran);
        rows
    };
    let mut unnamed = made("c");
    unnamed[1]["message"]["toolName"] = Value::Null;
    unnamed[1]["message"]["isError"] = json!(true);
    // The withheld call has no result, and a later step uses its id again.
    let mut again = made("c");
    (again[0]["id"], again[1]["id"]) = (json!("a4"), json!("a4-result"));
    again[0]["message"]["content"][0]["arguments"] = json!({});
    again[1]["message"]["isError"] = json!(true);
    let reused = [&made("c")[..1], &[row(harness, "u5", "ask")], &again].concat();
    for (answer, is_refused) in [
        (shared(true), true),
        (shared(false), false),
        (unnamed, true),
        (reused, false),
    ] {
        let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
        let turns = [&older[..], &newer[..3], &answer].concat();
        rendered(&handler, harness, &older, "cfg1").await;
        fold(&store, &turns, 0);
        let window = [&turns[..], &[row(harness, "u4", "ask")]].concat();
        let served = pass(&handler, configured(harness, &window, "cfg2")).await;
        assert_eq!(pairs(&served).len(), usize::from(is_refused), "{served}");
    }
}

/// The newest withheld call that a fold takes decides, and the list between two of them is superseded as well. Rejects a fold
/// that goes by the first one.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fold_over_two_withheld_calls_takes_the_list_that_was_written_between_them() {
    let harness = "opencode";
    let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
    let list = || store.load(SESSION).unwrap().meta.last_todo_state;
    let ask = |id: &str| row(harness, id, "ask");
    let mut turns = [&two_lists(harness).concat()[..], &[ask("u3")]].concat();
    turns.extend(to_do(harness, "a4", "the third list"));
    rendered(&handler, harness, &turns, "cfg1").await;
    assert!(list().is_some_and(|list| list.contains("the third list")));
    turns.extend([ask("u5"), row(harness, "a5", "step, call vault")]);
    turns.extend(to_do(harness, "a6", "the last list"));
    fold(&store, &turns, 0);
    turns.push(ask("u7"));
    let served = rendered(&handler, harness, &turns, "cfg2").await;
    assert!(!served.contains(" list"), "{served}");
    assert_eq!(list(), None);
}

/// In Pi the result of a call is a message of its own, and a fold can end between the two. The pair behind the call then
/// stands behind the result. Rejects a pass that drops it for the folded call alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pair_whose_call_is_folded_stays_behind_the_result_that_is_not() {
    let harness = "pi";
    let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[]).await;
    let [older, _] = two_lists(harness);
    let step = [("u2", "ask"), ("a2", "call bash"), ("b2", "result bash")];
    let step = step.map(|(id, shown)| row(harness, id, shown));
    let turns = [&older[..], &step].concat();
    rendered(&handler, harness, &turns, "cfg1").await;
    fold(&store, &older, 0);
    rendered(&handler, harness, &turns, "cfg2").await;
    let pair = store.load(SESSION).unwrap().meta.synthetic_todo.unwrap();
    assert_eq!(pair.anchor_mid.as_deref(), Some("a2"));
    edit_state(&store, |meta| meta.last_todo_state = None);
    let call = turns.len() - 1;
    fold(&store, &turns[..call], older.len());
    let served = pass(&handler, configured(harness, &turns, "cfg3")).await;
    assert_eq!(served["action"], "HARD", "{served}");
    assert_eq!(pairs(&served), ["the older list"], "{served}");
}

/// A fold that took the withheld call goes with the turn that it ended on. The older list is read again, and no pass shows
/// it while the call stands in the tail. Rejects a pass that asks for a withheld call behind the old fold alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_undo_past_the_fold_shows_no_list_ahead_of_the_withheld_call_that_it_uncovers() {
    let harness = "opencode";
    let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
    let list = || store.load(SESSION).unwrap().meta.last_todo_state;
    let ask = |id: &str| row(harness, id, "ask");
    let first = [ask("u0"), row(harness, "a0", "step, say")];
    let [older, newer] = two_lists(harness);
    let called = [&first[..], &older, &newer].concat();
    let folded = [&called[..], &[ask("u4"), row(harness, "a4", "step, say")]].concat();
    rendered(&handler, harness, &folded, "cfg1").await;
    assert!(list().is_some());
    fold(&store, &first, 0);
    fold(&store, &folded, first.len());
    rendered(&handler, harness, &folded, "cfg2").await;
    assert_eq!(list(), None);
    for (kept, config, shown) in [
        (called.len(), "cfg2", &[][..]),
        (called.len() - newer.len(), "cfg3", &["the older list"]),
    ] {
        let undone = [&called[..kept], &[ask("u5")]].concat();
        let served = pass(&handler, configured(harness, &undone, config)).await;
        assert_eq!(pairs(&served), shown, "{served}");
        assert!(list().is_some_and(|list| list.contains("the older list")));
    }
}

/// A pass whose session holds no list drops a pair with its message, on a route with no listed tool as well: the person took
/// the turn of a newer list back while the pair of the older one stood, and a fold then covers the pair's message. Rejects
/// a pass that fails for the missing message.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fold_over_the_pair_of_a_session_that_holds_no_list_drops_it() {
    let harness = "opencode";
    let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[]).await;
    let ask = |id: &str| row(harness, id, "ask");
    let [older, _] = two_lists(harness);
    let pair = [&older[..], &[ask("u2"), row(harness, "a2", "step, say")]].concat();
    rendered(&handler, harness, &pair, "cfg1").await;
    fold(&store, &older, 0);
    rendered(&handler, harness, &pair, "cfg2").await;
    let newer = to_do(harness, "a3", "the newer list");
    let state = newer[0]["parts"][1]["state"]["output"].clone();
    let whole = [&pair[..], &[ask("u3")], &newer].concat();
    let set = json!({ "method": "todo_state.set", "session_id": SESSION, "owner_message_id": "a3", "state_json": state });
    let answer = handler.handle_todo_state_set_value(test_route(7), &set);
    assert_eq!(tool_body(answer.await)["ok"], true);
    pass(&handler, configured(harness, &whole, "cfg2")).await;
    let undone = [&pair[..], &[ask("u4")]].concat();
    pass(&handler, configured(harness, &undone, "cfg2")).await;
    let meta = store.load(SESSION).unwrap().meta;
    let anchor = meta.synthetic_todo.and_then(|pair| pair.anchor_mid);
    assert_eq!((meta.last_todo_state, anchor), (None, Some("a2".into())));
    fold(&store, &pair, older.len());
    let served = rendered(&handler, harness, &undone, "cfg3").await;
    assert!(!served.contains(" list"), "{served}");
}

/// A window that a suffix follows clears the list and the pair ahead of every message where its fold takes the withheld call,
/// and touches neither where it does not, also where nobody knows the place of the list. Rejects a pass that takes an unknown
/// place for one behind its window.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_followed_window_clears_a_list_of_no_known_place_and_the_pair_with_its_fold() {
    let harness = "opencode";
    let (handler, store, _dir, _project) = bound(Arc::default(), harness, &[VAULT]).await;
    let [older, newer] = two_lists(harness);
    let turns = [&older[..], &newer].concat();
    rendered(&handler, harness, &older, "cfg1").await;
    fold(&store, &older, 0);
    rendered(&handler, harness, &turns[..=older.len()], "cfg2").await;
    edit_state(&store, |meta| {
        meta.last_todo_state_owner_message_id = None;
        meta.last_todo_state_place = None;
    });
    let mut followed = configured(harness, &turns, "cfg2");
    followed["suffix_follows"] = json!(true);
    let served = pass(&handler, followed.clone()).await.to_string();
    assert!(served.contains("synthetic_todo_"), "{served}");
    assert!(store.load(SESSION).unwrap().meta.last_todo_state.is_some());
    fold(&store, &turns, older.len());
    let served = pass(&handler, followed).await.to_string();
    assert!(!served.contains("synthetic_todo_"), "{served}");
    let meta = store.load(SESSION).unwrap().meta;
    assert_eq!((meta.last_todo_state, meta.synthetic_todo), (None, None));
}

/// Behind a reset of the folds the answer that waits is still withheld, and no other is: where the next window ends ahead
/// of the result, as the first of a long session does, and where the user has taken the turn back.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reset_withholds_no_answer_but_the_one_that_waits() {
    let ahead = [("m0", "ask"), ("m1", "step, say"), ("m2", "ask")];
    let turn = [
        ("m3", "step, call vault"),
        ("m4", "step, say"),
        ("m5", "ask"),
    ];
    let whole = [&ahead[..], &turn].concat();
    let undone = [&ahead[..2], &[("m6", "ask")]].concat();
    let compacted = [("c0", "compacted"), ("c1", "summary"), turn[1], turn[2]];
    // An earlier summary of the harness's own can stand at the front ever since.
    let older = [&compacted[..2], &whole[1..4]].concat();
    let older_undone = [&older[..3], &[("m6", "ask")]].concat();
    // Where each pass was capped the session never had the first message of the array. Of what is expected to be withheld,
    // `m4` is the answer that waits, and `c1` is OpenCode's own summary, which is withheld by its row wherever it stands.
    let (turn, long) = (&whole[..4], [(&whole[..3], true), (&whole, false)]);
    for (was_capped, before, windows, expected) in [
        (false, turn, &long[..], &["m4"][..]),
        (true, turn, &long, &["m4"]),
        (false, turn, &[(&undone, false)], &[]),
        (true, turn, &[(&undone, false)], &[]),
        (false, turn, &[(&compacted, false)], &["c1", "m4"]),
        (true, turn, &[(&compacted, false)], &["c1", "m4"]),
        (false, &older, &[(&older_undone, false)], &["c1"]),
    ] {
        let (handler, store, _dir, _project) = bound(Arc::default(), "opencode", &[VAULT]).await;
        let passed = async |shown: &[(&str, &str)], is_capped: bool| {
            let mut request = shown_as("opencode", shown);
            request["suffix_follows"] = json!(is_capped);
            pass(&handler, request).await;
        };
        passed(before, was_capped).await;
        for _reset_again in 0..2 {
            let version = store.load(SESSION).unwrap().row_version;
            store.reset_session_for_recomp(SESSION, version).unwrap();
        }
        for (shown, is_capped) in windows {
            passed(shown, *is_capped).await;
        }
        let mut stored = store.all_block_identities_for_test(SESSION);
        stored.retain(|_, blocks| {
            let mut said = blocks.iter().filter(|block| block.kind_tag == "text");
            said.any(|block| block.byte_fingerprint == TRANSIENT_DIGEST)
        });
        assert!(stored.keys().eq(expected), "{was_capped}: {stored:?}");
    }
}

/// A note of a turn that the user takes back behind a reset of the folds says so, also where it was written behind a
/// transient answer. The row of the answer stays at a reset, and one that keeps its old place in the order of the passes looks
/// older than the message that the undo left. So does one with the place of the next commit, where that is a flush or a pass
/// that ends ahead of both. Where the undo comes at once, the first pass behind the reset lacks the answer and shows no undo,
/// so the note whose message is gone forgets it, and no undo behind that gives it the word.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_note_behind_an_answer_is_undone_with_its_turn_behind_a_reset_that_a_pass_followed() {
    let shown = [
        ("m0", "ask"),
        ("m1", "step, say"),
        ("m2", "ask"),
        ("m3", "step, call vault"),
        ("m4", "step, say, call bash"),
    ];
    for (tools, between) in [
        (&[VAULT][..], ""),
        (&[VAULT], "a flush"),
        (&[VAULT], "a capped pass"),
        (&[VAULT], "the undo at once"),
        (&[], ""),
    ] {
        let (handler, store, dir, _project) = bound(Arc::default(), "opencode", tools).await;
        pass(&handler, shown_as("opencode", &shown[..4])).await;
        pass(&handler, shown_as("opencode", &shown)).await;
        let write = json!({ "name": "eidnara_note", "arguments": { "content": "count again" } });
        let written = tool_body(handler.dispatch_value(test_route(7), write).await);
        assert_eq!(written["isError"], false, "{written}");
        let asked = |sql: &str| {
            let store = rusqlite::Connection::open(store_file(&dir.path().join("data"))).unwrap();
            store
                .query_row(sql, [], |row| row.get::<_, Option<String>>(0))
                .unwrap()
        };
        let anchor = || asked("SELECT anchor_block_id FROM notes");
        let at_the_write = anchor().unwrap();
        assert!(at_the_write.starts_with("m4#"), "{at_the_write}");
        let version = store.load(SESSION).unwrap().row_version;
        store.reset_session_for_recomp(SESSION, version).unwrap();
        if between == "a flush" {
            let flush = json!({ "method": "session.flush", "session_id": SESSION });
            let flushed = tool_body(handler.dispatch_value(test_route(7), flush).await);
            assert_eq!(flushed["ok"], true, "{flushed}");
        } else if between == "a capped pass" {
            let mut capped = shown_as("opencode", &shown[..1]);
            capped["suffix_follows"] = json!(true);
            pass(&handler, capped).await;
        }
        let passed = async |rows: &[&[(&str, &str)]]| {
            pass(&handler, shown_as("opencode", &rows.concat())).await;
        };
        // Where the undo comes at once no pass behind the reset shows the answer, and none shows an undo of its turn.
        if between != "the undo at once" {
            passed(&[&shown]).await;
            // The row has its place again, or a fold of the message would read as an undo later.
            let oldest = "SELECT CAST(MIN(scan_version) > 0 AS TEXT) FROM block_identities";
            assert_eq!(asked(oldest).as_deref(), Some("1"), "{tools:?} {between}");
        }
        passed(&[&shown[..2], &[("m5", "ask")]]).await;
        if between == "the undo at once" {
            assert_eq!(anchor(), None, "{tools:?} {between}");
            // The undo of the next turn is of no turn of the note's.
            passed(&[&shown[..2], &[("m6", "ask")]]).await;
            assert_eq!(anchor(), None, "{tools:?} {between}");
            continue;
        }
        assert_eq!(anchor().as_deref(), Some("undone"), "{tools:?} {between}");
    }
}

/// Pi's window door: with a transient tool on the list, an assistant's message is a source once a pass that holds it has
/// committed, and a transient answer is none. With an empty list the door takes a message ahead of the pass.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_window_door_takes_no_transient_answer_and_waits_for_the_pass() {
    let shown = [
        ("m0", "ask"),
        ("m1", "say"),
        ("m2", "call vault"),
        ("m3", "result vault"),
        ("m4", "refused"),
        ("m5", "say"),
        ("m6", "say"),
    ];
    for (tools, behind_a_failed_pass, behind_a_pass, left_out) in [
        (&[VAULT][..], &[][..], &["m1", "m6"][..], 6),
        (&[], &["m1", "m5", "m6"], &["m1", "m5", "m6"], 0),
    ] {
        let (handler, _store, dir, _project) = bound(Arc::default(), "pi", tools).await;
        // Two messages of one id fail the pass.
        let doubled = shown_as("pi", &[&shown[..], &shown[..1]].concat());
        let failed = handler
            .handle_transform_for_test(test_route(7), doubled)
            .await;
        assert!(
            matches!(failed, PreparedOutcome::Error { .. }),
            "{failed:?}"
        );
        settled(&handler).await;
        assert_eq!(queued(&dir), behind_a_failed_pass, "{tools:?}");
        for _ in 0..2 {
            pass(&handler, shown_as("pi", &shown)).await;
            assert_eq!(queued(&dir), behind_a_pass, "{tools:?}");
        }
        // At each of the two passes the result, the step that broke off and the answer.
        let counts = counts_in_host_status(&handler).await;
        assert_eq!(counts["transient_source_capture"], left_out, "{counts}");
    }
}

/// The door of capture on a route with a transient tool: an assistant's fragment waits until a committed pass has shown
/// its message, then it is queued, or passed over where the message is a transient answer. One that comes a second time is
/// taken the same way and queued once. The hold ends with the route. With an empty list each is queued as it comes, but for
/// a session that has withheld something: its message can be an answer that no pass of the new list has shown. A
/// door that queues ahead of the class puts the answer into the queue, and one that waits for no pass never empties.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fragment_is_queued_once_a_pass_has_shown_its_message_to_be_durable() {
    let (handler, _store, dir, project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let rows = |shown: &[(&str, &str)]| shown_as("opencode", shown);
    let turn = [
        ("m0", "ask"),
        ("m1", "step, say"),
        ("m2", "ask"),
        ("m3", "step, call vault"),
        ("m4", "step, say"),
        ("m5", "step, say"),
        ("m6", "ask"),
    ];
    assert_eq!(
        offer(
            &handler,
            json!([assistant("m1", "say"), { "id": "m0", "role": "user", "text": "ask" }])
        )
        .await,
        1
    );
    assert_eq!(
        offer(&handler, json!([assistant("m1", "say more")])).await,
        0
    );
    assert_eq!(held(&handler, 7), ["m1"], "the later offer takes the place");
    assert_eq!(
        queued(&dir),
        ["m0"],
        "the user's own words wait for nothing"
    );
    // A pass that hands its window through commits nothing, and shows nothing.
    let mut handed_through = rows(&turn[..3]);
    handed_through["is_subagent"] = json!(true);
    handed_through["lineage_switched"] = json!(true);
    let answer = pass(&handler, handed_through).await;
    assert_eq!(answer["action"], "PASSTHROUGH", "{answer}");
    assert_eq!(queued(&dir), ["m0"]);
    // A step that has not ended can still come to answer.
    let mut unended = turn[..3].to_vec();
    unended[1].1 = "killed";
    pass(&handler, rows(&unended)).await;
    assert_eq!(queued(&dir), ["m0"]);
    pass(&handler, rows(&turn[..3])).await;
    assert_eq!(queued(&dir), ["m0", "m1"]);
    assert_eq!(text_of(&dir, "m1"), "say more");

    pass(&handler, rows(&turn[..4])).await;
    // A long answer comes in parts, under a hash of its id. The user's own words wait for nothing here either.
    let part = format!("{}:0", sha256_hex(b"m4"));
    let said = json!([
        assistant("m4", "say"),
        assistant(&part, "say"),
        assistant("m5", "say"),
        { "id": "m6", "role": "user", "text": "ask" }
    ]);
    assert_eq!(offer(&handler, said.clone()).await, 1);
    pass(&handler, rows(&turn[..5])).await;
    assert_eq!(queued(&dir), ["m0", "m1", "m6"], "the answer");
    pass(&handler, rows(&turn)).await;
    assert_eq!(queued(&dir), ["m0", "m1", "m6", "m5"]);
    // Behind the pass each has its class, and the queue has the others already.
    assert_eq!(offer(&handler, said).await, 2);
    assert_eq!(queued(&dir), ["m0", "m1", "m6", "m5"]);
    // The class goes ahead of the role that an offer states, and it holds once the message has left the window.
    let as_the_users = json!([{ "id": "m4", "role": "user", "text": "say" }]);
    assert_eq!(offer(&handler, as_the_users).await, 0);
    // A message can have an id in the form of a part's. The answer among the two counts.
    pass(&handler, rows(&[turn[6], (&part, "step, say"), turn[2]])).await;
    let both = json!([
        assistant("m4", "say"),
        assistant(&part, "say"),
        assistant("m1", "say more")
    ]);
    assert_eq!(offer(&handler, both).await, 1);
    // The newest class counts, where a pass shows only later that a message answered a result.
    let late = [
        ("m2", "ask"),
        ("n0", "step, call vault"),
        ("n1", "step, say"),
        ("n2", "ask"),
    ];
    pass(&handler, rows(&[late[0], late[2], late[3]])).await;
    pass(&handler, rows(&late)).await;
    assert_eq!(offer(&handler, json!([assistant("n1", "say")])).await, 0);
    assert_eq!(held(&handler, 7), [""; 0]);

    assert_eq!(offer(&handler, json!([assistant("m7", "say")])).await, 0);
    handler.unbind_route(test_route(7));
    bind(&handler, 7, &project, "opencode", &[VAULT]);
    pass(
        &handler,
        rows(&[&turn[..], &[("m7", "step, say"), ("m8", "ask")]].concat()),
    )
    .await;
    assert_eq!(
        queued(&dir),
        ["m0", "m1", "m6", "m5"],
        "the hold ended with its route"
    );

    bind(&handler, 7, &project, "opencode", &[]);
    assert_eq!(offer(&handler, json!([assistant("m9", "say")])).await, 0);
    assert_eq!(
        held(&handler, 7),
        ["m9"],
        "the session has withheld something"
    );
    let (handler, _store, _dir, _project) = bound(Arc::default(), "opencode", &[]).await;
    assert_eq!(offer(&handler, json!([assistant("m9", "say")])).await, 1);
}

/// What a pass shows holds for each route of its session that has the same list, whichever route it came in on, and for no
/// route with another one, by which the same message can be an answer. It queues by the word that the offering route
/// has. An id that has the form of a part's is a message's own all the same, and so its class is not another's.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_a_pass_shows_holds_for_the_routes_of_its_list() {
    let hash = "a".repeat(64);
    let [answer, durable] = [0, 16_384].map(|at| format!("{hash}:{at}"));
    let shown = shown_as(
        "opencode",
        &[
            ("m0", "step, call vault"),
            (&answer, "step, say"),
            (&durable, "step, say"),
            ("m3", "ask"),
        ],
    );
    let (handler, _store, dir, project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    bind(&handler, 8, &project, "opencode", &["crane"]);
    let mut other_keys = binding_with_harness(project.to_str().unwrap(), "opencode", SESSION);
    other_keys.config = keeping(listed(&[VAULT]));
    other_keys.config.session_keys.held = true;
    handler.bind_route(test_route(9), other_keys);
    let said = json!([assistant(&answer, "say"), assistant(&durable, "say")]);
    assert_eq!(offer(&handler, said.clone()).await, 0);
    source_capture_tests::pass_on(&handler, test_route(8), shown.clone()).await;
    settled(&handler).await;
    assert_eq!(held(&handler, 7).len(), 2, "by another list");
    source_capture_tests::pass_on(&handler, test_route(9), shown).await;
    settled(&handler).await;
    assert_eq!(queued(&dir), [&*durable]);
    assert_eq!(held(&handler, 7), [""; 0]);
    bind(&handler, 10, &project, "opencode", &[VAULT]);
    assert_eq!(offer_on(&handler, 10, said).await, 1);
    assert_eq!(held(&handler, 10), [""; 0]);
}

/// Between a pass that shows a fragment durable and its write, the queue's drain says that something is on its way, and an
/// end of the route takes the fragment back. A pass that fails behind its commit has shown its messages all the same. One
/// that wrote nothing shows nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_fragment_is_on_its_way_until_its_write() {
    let (handler, _store, dir, project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let shown = [("m0", "step, say"), ("m1", "ask"), ("m2", "ask")];
    for is_closed in [true, false] {
        let window = shown_as("opencode", &shown[..if is_closed { 2 } else { 3 }]);
        assert_eq!(offer(&handler, json!([assistant("m0", "say")])).await, 0);
        let gate = Arc::clone(&handler.capture_commit_gate);
        let (release, released) = std::sync::mpsc::channel::<()>();
        let (enter, entered) = std::sync::mpsc::channel();
        let holder = std::thread::spawn(move || {
            let _held = gate.lock().unwrap();
            enter.send(()).unwrap();
            let _ = released.recv();
        });
        entered.recv().unwrap();
        source_capture_tests::pass(&handler, window.clone()).await;
        let waits = |handler: &Handler| {
            let memo = handler.capture_memo.lock().unwrap();
            memo.outstanding(&capture_key(&project))
        };
        assert_eq!(waits(&handler), 1);
        if is_closed {
            handler.unbind_route(test_route(7));
        }
        drop(release);
        holder.join().unwrap();
        settled(&handler).await;
        assert_eq!(waits(&handler), 0);
        assert_eq!(queued(&dir).is_empty(), is_closed);
        handler.unbind_route(test_route(7));
        bind(&handler, 7, &project, "opencode", &[VAULT]);
    }
    let mut window = shown_as("opencode", &shown);
    assert_eq!(offer(&handler, json!([assistant("m0", "say")])).await, 0);
    let repeated = pass(&handler, window.clone()).await;
    assert_eq!(repeated["committed"], false, "{repeated}");
    assert_eq!(held(&handler, 7), ["m0"]);

    // The hook stands under the session's name for the whole process, so a session of its own keeps it for this test's pass.
    let session = "shown-behind-a-failed-read";
    window["session_id"] = json!(session);
    for row in window["native_messages"].as_array_mut().unwrap() {
        row["info"]["sessionID"] = json!(session);
    }
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
    let mut own = binding_with_harness(project.to_str().unwrap(), "opencode", session);
    own.config = keeping(listed(&[VAULT]));
    handler.bind_route(test_route(7), own);
    let path = store_file(&dir.path().join("data"));
    transform::install_transform_attempt_hook(&format!("rendered_boundary:{session}"), move || {
        let moved = "ALTER TABLE history_segments RENAME TO moved";
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute(moved, [])
            .unwrap();
    });
    let said = json!([assistant("m0", "say")]);
    assert_eq!(offer_in(&handler, 7, session, said).await, 0);
    let failed = handler
        .handle_transform_for_test(test_route(7), window)
        .await;
    assert!(
        matches!(failed, PreparedOutcome::Error { .. }),
        "{failed:?}"
    );
    settled(&handler).await;
    assert!(store.load(session).unwrap().row_version.is_some());
    assert_eq!(queued(&dir), ["m0"]);
}

/// All holds share one budget: what comes behind it is dropped, and a pass that finds no room in it shows nothing, so what
/// is held waits on.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_holds_of_all_routes_share_one_budget() {
    let (mut handler, _store, dir, _project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let core = Arc::get_mut(&mut handler.core).unwrap();
    core.hold_budget = host_runtime::wire::ByteBudget::new(1_100);
    for id in ["m0", "m1"] {
        assert_eq!(
            offer(&handler, json!([assistant(id, &"say ".repeat(120))])).await,
            0
        );
    }
    assert_eq!(held(&handler, 7), ["m0"]);
    let shown: Vec<_> = (0..20).map(|number| format!("m{number}")).collect();
    let shown: Vec<_> = shown.iter().map(|id| (id.as_str(), "step, say")).collect();
    pass(&handler, shown_as("opencode", &shown)).await;
    assert_eq!(queued(&dir), [""; 0]);
    pass(&handler, shown_as("opencode", &shown[..2])).await;
    assert_eq!(
        (queued(&dir), held(&handler, 7)),
        (vec!["m0".to_owned()], vec![])
    );
}

/// An erase of a project drops what each route holds for it, of whatever session and principal, and nothing of another
/// project's. It keeps no identity of that, so the same message is captured again behind it. Nothing was published from what
/// is held, so an erase that finds nothing else is done, though the claim consumer has yet to pass its commit.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_erase_of_a_project_ends_what_each_route_holds_for_it() {
    let (handler, _store, dir, project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let elsewhere = dir.path().join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    let offer = async |route: u16, session: &str| {
        let request = json!({ "method": "memory.capture", "session_id": session, "messages": [assistant("m0", "say")] });
        let answer = handler.handle_memory_capture(test_route(route), &request);
        assert_eq!(tool_body(answer.await)["jobs"], json!([]));
    };
    let routes = [
        (8, &project, "other", None),
        (9, &project, "third", Some("made")),
        (10, &elsewhere, "fourth", None),
    ];
    for (route, root, session, principal) in routes {
        let mut bound = binding_with_harness(root.to_str().unwrap(), "opencode", session);
        bound.config = keeping(listed(&[VAULT]));
        bound.principal = principal.map(str::to_owned);
        handler.bind_route(test_route(route), bound);
        offer(route, session).await;
        assert_eq!(held(&handler, route), ["m0"]);
    }
    let home = dir.path().join("data");
    handler.memory_reviewer_home.set(home).unwrap();
    let kernel = handler.kernel.kernel_store().unwrap();
    crate::claim_sources::ClaimMaterializer::register(&kernel, now_ms()).unwrap();
    let erased = erase_the_project(&handler, &project).await;
    assert_eq!(erased["erase"], json!({ "state": "done", "joined": [] }));
    assert_eq!(
        [8, 9, 10].map(|route| held(&handler, route).len()),
        [0, 0, 1]
    );
    offer(8, "other").await;
    let mut shown = shown_as("opencode", &[("m0", "step, say")]);
    shown["session_id"] = json!("other");
    source_capture_tests::pass_on(&handler, test_route(8), shown).await;
    settled(&handler).await;
    assert_eq!(queued(&dir), ["m0"]);
}

async fn erase_the_project(handler: &Handler, project: &Path) -> Value {
    let erase = json!({ "method": "kernel.commit", "session_id": SESSION, "project_root": project,
        "intent": { "producer": "plugin", "operation_key": "made", "request_digest": "a".repeat(64), "actor": "user", "cause": "made" },
        "tokens": [], "operations": [{ "op": "erase_project", "operator_id": "made" }], "source_kind": "user" });
    let erased = tool_body(handler.dispatch_value(test_route(7), erase).await);
    assert_eq!(erased["state"]["kind"], "available", "{erased}");
    erased
}

/// Whether a held fragment is in the queue behind the pass that shows its message, and behind a later one that leaves the
/// message out: what the first has shown still counts. It is
/// dropped where the user's word, its time or a row of its session in another person's queue of the project keeps capture
/// from it, and with a deletion of the session, a new
/// bind of the route and a restart. That row leaves a record in its queue, the one row of the message there, without text. A row of its session in another project's queue keeps it out no more, since the pass
/// has put the session's lineage on this one. Where the queue, the store or the user's file does not answer, it waits for the later
/// pass. A queue that asks once, at the offer, stores a message behind the user's no, and one that asks for the project's
/// last restore at the offer alone stores a message from ahead of that restore.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_is_held_goes_by_what_capture_says_at_the_pass_that_shows_it() {
    let ahead_and_behind = [("u0", "ask"), ("m0", "step, say"), ("u1", "ask")];
    let shown = shown_as("opencode", &ahead_and_behind);
    let without = shown_as("opencode", &[ahead_and_behind[0], ahead_and_behind[2]]);
    for (behind, first, later) in [
        ("nothing", true, true),
        ("a no", false, false),
        ("a no and a yes", false, false),
        ("a pass with memory off", false, false),
        ("an erase of the project", false, false),
        ("a restore of the project", false, false),
        ("a deletion", false, false),
        ("a deletion that has yet to reach the hold", false, false),
        ("a bind", false, false),
        ("a restart", false, false),
        ("another person's queue", true, true),
        ("another project's queue", true, true),
        ("a full queue", false, true),
        ("no word", false, true),
        ("a mark that is not kept", false, true),
    ] {
        let (mut handler, mut store, dir, project) =
            bound(Arc::default(), "opencode", &[VAULT]).await;
        let is_silent = super::capture_consent_tests::holds_the_file(&mut handler);
        // One that an hour ahead of the clock is said to be made is no message from before a yes.
        let is_ahead = ["a no", "a mark that is not kept"].contains(&behind);
        let mut said = assistant("m0", "say");
        said["created_at_ms"] = json!(now_ms() + if is_ahead { 3_600_000 } else { 0 });
        assert_eq!(offer(&handler, json!([said])).await, 0);
        let (yeses, changed_ms) = (
            handler.capture_yeses.clone(),
            handler.capture_changed_ms.clone(),
        );
        let no = async |handler: &Handler| {
            yeses.store(0, Ordering::SeqCst);
            let offered =
                json!({ "method": "memory.capture", "session_id": SESSION, "messages": [said] });
            let refused = handler.handle_memory_capture(test_route(7), &offered).await;
            assert_eq!(tool_body(refused)["state"], "disabled");
        };
        let yes = async || {
            tokio::time::sleep(Duration::from_millis(5)).await;
            changed_ms.store(now_ms(), Ordering::SeqCst);
            yeses.store(usize::MAX, Ordering::SeqCst);
            tokio::time::sleep(Duration::from_millis(40)).await;
        };
        let wait = |store: &MemoryStore, project: &str, session: &str, count: usize| {
            for number in 0..count {
                let source = memory_store::memory_capture::CaptureSource {
                    project,
                    harness: "opencode",
                    session_id: session,
                    message_id: &format!("w{number}"),
                    role: "user",
                    text: "ask",
                };
                let beside = memory_store::memory_capture::BesideFragment { lead: "", tail: "" };
                store
                    .enqueue_memory_capture_fragment(source, beside, None, now_ms())
                    .unwrap();
            }
        };
        match behind {
            "a no" => no(&handler).await,
            "a no and a yes" => {
                no(&handler).await;
                yes().await;
            }
            "a deletion" => {
                let delete = json!({ "method": "session.delete", "session_id": SESSION });
                handler.dispatch_value(test_route(7), delete).await;
                assert_eq!(held(&handler, 7), [""; 0]);
            }
            "a deletion that has yet to reach the hold" => {
                let hold = handler.route_hold(test_route(7)).unwrap();
                let held = std::mem::take(&mut *memory_capture::lock_hold(&hold));
                let delete = json!({ "method": "session.delete", "session_id": SESSION });
                handler.dispatch_value(test_route(7), delete).await;
                *memory_capture::lock_hold(&hold) = held;
            }
            "an erase of the project" => {
                erase_the_project(&handler, &project).await;
                assert_eq!(held(&handler, 7), [""; 0]);
            }
            "a restore of the project" => {
                super::memory_off_tests::restore_anew(&handler, &project).await;
            }
            "a bind" => bind(&handler, 7, &project, "opencode", &[VAULT]),
            "a restart" => {
                drop((handler, store));
                (handler, store) = fold_authority_handler_tests::restarted(&dir).await;
                bind(&handler, 7, &project, "opencode", &[VAULT]);
            }
            "another person's queue" => {
                wait(
                    &store,
                    &format!("{}:made", capture_key(&project)),
                    SESSION,
                    1,
                );
            }
            "another project's queue" => wait(&store, "made", SESSION, 1),
            "a full queue" => wait(&store, &capture_key(&project), "other", 1_024),
            "no word" => is_silent.store(true, Ordering::SeqCst),
            "a mark that is not kept" => {
                no(&handler).await;
                let refuse = "CREATE TRIGGER made BEFORE INSERT ON cache_state WHEN hex(NEW.session_id) LIKE '%'||hex('capture-mark')
                    BEGIN SELECT RAISE(ABORT, 'made'); END";
                store.execute_tag_sql_for_test(refuse).unwrap();
                yes().await;
            }
            _ => {}
        }
        let mut showing = shown.clone();
        showing["memory_enabled"] = json!(behind != "a pass with memory off");
        pass(&handler, showing).await;
        let is_queued = || queued(&dir).contains(&"m0".to_owned());
        assert_eq!(is_queued(), first, "{behind}");
        // The first pass without the message has a change to store, and the next one has none.
        if behind == "a full queue" {
            pass(&handler, without.clone()).await;
            assert!(!is_queued());
        }
        is_silent.store(false, Ordering::SeqCst);
        yeses.store(usize::MAX, Ordering::SeqCst);
        let restore = "DELETE FROM memory_capture_jobs WHERE message_id LIKE 'w%'; DROP TRIGGER IF EXISTS made";
        store.execute_tag_sql_for_test(restore).unwrap();
        let served = pass(&handler, without.clone()).await;
        if behind == "a full queue" {
            assert_eq!(served["committed"], false, "{served}");
            assert_ne!(served["action"], "PASSTHROUGH", "{served}");
        }
        let queued = queued(&dir);
        let times = queued.iter().filter(|id| *id == "m0").count();
        assert_eq!(times, usize::from(later), "{behind}, later");
        if behind == "another person's queue" {
            let record =
                "SELECT project||text||last_error FROM memory_capture_jobs WHERE message_id='m0'";
            let kept: String = store
                .with_conn_for_test(|conn| conn.query_row(record, [], |row| row.get(0)))
                .unwrap();
            let holding = format!("{}:made", capture_key(&project));
            assert_eq!(kept, format!("{holding}refused_for_principal"));
            assert_eq!(held(&handler, 7), [""; 0]);
        }
    }
}

/// A session of another person's queue goes on under no name, on a route with a transient tool. What the user types is
/// refused and leaves its record there. The answer to it is held for a pass, and the route ends ahead of one: it leaves
/// no row. A record for each message of the request, held or not, would keep a digest of an answer that can be transient.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_that_is_held_until_its_route_ends_leaves_no_record_of_a_refusal() {
    let (handler, store, dir, project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let source = memory_store::memory_capture::CaptureSource {
        project: &format!("{}:made", capture_key(&project)),
        harness: "opencode",
        session_id: SESSION,
        message_id: "w0",
        role: "user",
        text: "ask",
    };
    store.enqueue_memory_capture(source, now_ms()).unwrap();
    let typed = json!({ "id": "u0", "role": "user", "text": "ask" });
    let request = json!({ "method": "memory.capture", "session_id": SESSION, "messages": [typed, assistant("m0", "say")] });
    let refused = handler.handle_memory_capture(test_route(7), &request).await;
    let mismatch = json!({ "state": "project_mismatch", "accepted": [] });
    assert_eq!(tool_body(refused), mismatch);
    assert_eq!(held(&handler, 7), ["m0"]);
    handler.unbind_route(test_route(7));
    settled(&handler).await;
    assert_eq!(queued(&dir), ["w0", "u0"]);
    assert_eq!(text_of(&dir, "u0"), "");
}

/// A deletion that one project's route sent for a session with no lineage is for that project alone. A fragment that a
/// route of another project offers under the same id behind it waits as any other, and the pass that shows its message
/// durable queues it. A road that asks the list of deleted sessions by the id alone drops it there.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_deletion_on_one_project_keeps_no_held_fragment_of_another_out() {
    let (handler, _store, dir, _project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let other = dir.path().join("other-project");
    std::fs::create_dir_all(&other).unwrap();
    bind(&handler, 8, &other, "opencode", &[VAULT]);
    let delete = json!({ "method": "session.delete", "session_id": SESSION });
    let deleted = tool_body(handler.dispatch_value(test_route(7), delete).await);
    assert_eq!(deleted["ok"], true, "{deleted}");

    // The first project's own later offer is kept out, held or not: the answer names no job, and nothing waits.
    assert_eq!(offer(&handler, json!([assistant("m0", "say")])).await, 0);
    assert_eq!(held(&handler, 7), [""; 0]);
    assert_eq!(
        offer_on(&handler, 8, json!([assistant("m0", "say")])).await,
        0
    );
    assert_eq!(held(&handler, 8), ["m0"]);
    handler.unbind_route(test_route(7));
    let shown = shown_as(
        "opencode",
        &[("u0", "ask"), ("m0", "step, say"), ("u1", "ask")],
    );
    source_capture_tests::pass_on(&handler, test_route(8), shown).await;
    settled(&handler).await;
    // The mark of the deletion stands ahead of it, with no message id.
    assert_eq!(queued(&dir), ["", "m0"]);
    assert_eq!(held(&handler, 8), [""; 0]);
}

/// What a route's agent says behind the delete of its session waits in the hold as any other answer, and the pass that
/// shows it durable queues it. What it said ahead of the delete, or at that very time, is not held. Fails for a road from
/// the hold that drops what the list of deleted sessions names.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_held_fragment_said_behind_a_deletion_is_queued() {
    let (handler, store, dir, project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let delete = json!({ "method": "session.delete", "session_id": SESSION });
    let deleted = tool_body(handler.dispatch_value(test_route(7), delete).await);
    assert_eq!(deleted["ok"], true, "{deleted}");
    let marked = store.session_deleted_at(SESSION, &[capture_key(&project)]);
    let marked = marked.unwrap().unwrap();
    let said = [("m0", marked), ("m1", marked + 1)].map(|(id, at)| {
        let mut message = assistant(id, "say");
        message["created_at_ms"] = json!(at);
        message
    });
    assert_eq!(offer(&handler, json!(said)).await, 0);
    assert_eq!(held(&handler, 7), ["m1"]);
    let shown = [
        ("u0", "ask"),
        ("m0", "step, say"),
        ("u1", "ask"),
        ("m1", "step, say"),
        ("u2", "ask"),
    ];
    pass(&handler, shown_as("opencode", &shown)).await;
    settled(&handler).await;
    assert_eq!(queued(&dir), ["", "m1"]);
    assert_eq!(held(&handler, 7), [""; 0]);
}

/// A deletion empties what its routes hold under its gate, with its mark, and its purge behind the gate leaves the holds
/// alone. The deletion here has let its gate go and waits ahead of its purge, for a lock that the test holds. What the
/// route's agent said behind the mark is handed in meanwhile and held. The purge leaves it there, and the pass that shows
/// it durable queues it. Fails for a deletion that empties the holds behind its gate's release: the hand-in was answered
/// `accepted`, so no harness offers the message again, and it is lost.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_is_held_behind_a_deletions_gate_stays_through_its_purge() {
    let (handler, store, dir, project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    // Behind its gate's release and ahead of its purge, the deletion takes this lock.
    let (holds, held_it) = std::sync::mpsc::channel();
    let (let_go, waits) = std::sync::mpsc::channel::<()>();
    let holder = std::thread::spawn({
        let reattached = Arc::clone(&handler.reattaching_sessions);
        move || {
            let _reattached = reattached.lock().unwrap();
            holds.send(()).unwrap();
            // Ends where the test lets go, and where it fails and drops its end.
            let _ = waits.recv();
        }
    });
    held_it.recv().unwrap();
    let delete = json!({ "method": "session.delete", "session_id": SESSION });
    let deletion = handler.dispatch_value(test_route(7), delete);
    let meanwhile = async {
        // The store's delete lays the mark under the gate, so a hand-in from here on waits for the gate's release.
        let mut marked = None;
        for _ in 0..3_000 {
            let read = store.session_deleted_at(SESSION, &[capture_key(&project)]);
            marked = read.unwrap();
            if marked.is_some() {
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        let marked = marked.expect("the deletion came to its mark");
        let mut said = assistant("m1", "say");
        said["created_at_ms"] = json!(marked + 1);
        let request =
            json!({ "method": "memory.capture", "session_id": SESSION, "messages": [said] });
        let answer = handler.handle_memory_capture(test_route(7), &request);
        assert_eq!(
            tool_body(answer.await),
            json!({ "state": "accepted", "jobs": [] })
        );
        assert_eq!(held(&handler, 7), ["m1"]);
        drop(let_go);
    };
    let (deleted, ()) = tokio::join!(deletion, meanwhile);
    holder.join().unwrap();
    assert_eq!(tool_body(deleted)["ok"], true);
    assert_eq!(held(&handler, 7), ["m1"], "behind the purge");
    pass(&handler, shown_as("opencode", &HELD_AND_SHOWN)).await;
    settled(&handler).await;
    assert_eq!(queued(&dir), ["", "m1"]);
    assert_eq!(held(&handler, 7), [""; 0]);
}

/// What a route holds waits where the store cannot say when its session was deleted, and is queued once it can. Where the
/// user's file says no, it is dropped with no look at the mark. Fails for a hold that queues behind a failed read, one
/// that drops what it could not judge, and one that a failed read keeps from the user's no.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_hold_whose_read_of_the_mark_fails_waits_and_still_goes_by_a_no() {
    for says_no in [false, true] {
        let (handler, store, dir, marked) = a_hold_behind_a_failed_read(says_no).await;
        assert_eq!(queued(&dir), [""], "no: {says_no}");
        assert_eq!(held(&handler, 7).is_empty(), says_no);
        super::capture_consent_tests::damage_the_mark(&store, &marked.to_string());
        handler.capture_yeses.store(usize::MAX, Ordering::SeqCst);
        pass(&handler, shown_as("opencode", &HELD_AND_SHOWN)).await;
        settled(&handler).await;
        let queued_then: &[&str] = if says_no { &[""] } else { &["", "m1"] };
        assert_eq!(queued(&dir), queued_then, "no: {says_no}");
        assert_eq!(held(&handler, 7), [""; 0]);
    }
}

const HELD_AND_SHOWN: [(&str, &str); 3] = [("u0", "ask"), ("m1", "step, say"), ("u1", "ask")];

/// Deletes the session, lets a route hold a fragment said behind the delete, damages the mark and runs the pass that
/// shows the fragment durable, with the user's file at no where `says_no`. Gives the mark's time.
async fn a_hold_behind_a_failed_read(
    says_no: bool,
) -> (Handler, Arc<MemoryStore>, tempfile::TempDir, i64) {
    let (handler, store, dir, project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let delete = json!({ "method": "session.delete", "session_id": SESSION });
    let deleted = tool_body(handler.dispatch_value(test_route(7), delete).await);
    assert_eq!(deleted["ok"], true, "{deleted}");
    let marked = store.session_deleted_at(SESSION, &[capture_key(&project)]);
    let marked = marked.unwrap().unwrap();
    let mut said = assistant("m1", "say");
    said["created_at_ms"] = json!(marked + 1);
    assert_eq!(offer(&handler, json!([said])).await, 0);
    assert_eq!(held(&handler, 7), ["m1"]);
    super::capture_consent_tests::damage_the_mark(&store, "'damaged'");
    if says_no {
        handler.capture_yeses.store(0, Ordering::SeqCst);
    }
    pass(&handler, shown_as("opencode", &HELD_AND_SHOWN)).await;
    settled(&handler).await;
    (handler, store, dir, marked)
}

/// A read of a mark that fails is one line of the daemon's log at the checkpoint and one at the hold, in
/// fixed words. The log is the standard error of the daemon's process, so the lines are read from a child of
/// this test binary. Fails for a daemon that passes over a failed read in silence.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_failed_read_of_a_mark_is_logged_at_the_checkpoint_and_at_the_hold() {
    const CHILD: &str = "EIDNARA_TEST_MARK_READ_LOG_CHILD";
    const END: &str = "end of the child's reports";
    if std::env::var_os(CHILD).is_some() {
        // The bound of the child: its parent reads until the last report below or the end of the child.
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(60));
            std::process::exit(1);
        });
        super::capture_consent_tests::a_pass_behind_a_failed_read().await;
        a_hold_behind_a_failed_read(false).await;
        // The writer's queue keeps order. The process stays until the parent has read the line: an exit drops what is
        // still queued.
        reportln!("{END}");
        std::io::stdin().read_line(&mut String::new()).unwrap();
        return;
    }
    // libtest names tests without the crate segment that `module_path!` includes.
    let (_, module) = module_path!().split_once("::").unwrap();
    let name = stringify!(a_failed_read_of_a_mark_is_logged_at_the_checkpoint_and_at_the_hold);
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", &format!("{module}::{name}"), "--nocapture"])
        .env(CHILD, "1")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut log = std::io::BufReader::new(child.stderr.take().unwrap());
    let mut logged = String::new();
    while !logged.ends_with(&format!("{END}\n")) {
        if std::io::BufRead::read_line(&mut log, &mut logged).unwrap() == 0 {
            break;
        }
    }
    // `wait_with_output` closes the child's standard input first.
    let child = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&child.stdout);
    assert!(
        child.status.success() && stdout.contains("1 passed"),
        "{stdout}\n{logged}"
    );
    let of_a_mark: Vec<&str> = logged
        .lines()
        .filter_map(|line| line.split_once("could not read a deletion's mark; "))
        .map(|(_, what_waits)| what_waits)
        .collect();
    let waits = [
        "the checkpoint waits for the next pass",
        "what a route holds waits for the next pass",
    ];
    assert_eq!(of_a_mark, waits, "{logged}");
}

/// Two routes of one session and one list can serve two projects, and a pass on one shows what the other holds. A held
/// fragment goes by the last restore of its own project. Where that project was archived and restored behind the message,
/// a pass on the other project's route queues nothing; where the project of the pass was, and the fragment's own never,
/// the fragment is queued, and no hold keeps it. Rejects a pass that takes the last restore of its own route for all that
/// it shows: it reads what was said ahead of a restore, and it drops a person's words for a restore of another project.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_is_held_goes_by_the_last_restore_of_its_own_project() {
    for (restored, is_queued) in [
        ("the fragment's project", false),
        ("the pass's project", true),
    ] {
        let (handler, store, dir, project) = bound(Arc::default(), "opencode", &[VAULT]).await;
        let other = dir.path().join("other");
        std::fs::create_dir(&other).unwrap();
        bind(&handler, 8, &other, "opencode", &[VAULT]);
        let mut said = assistant("m0", "say");
        said["created_at_ms"] = json!(now_ms());
        assert_eq!(offer_on(&handler, 8, json!([said])).await, 0);
        let acted_on = if is_queued { &project } else { &other };
        super::memory_off_tests::restore_anew(&handler, acted_on).await;
        assert_eq!(held(&handler, 8), ["m0"], "{restored}");
        pass(&handler, shown_as("opencode", &[("m0", "step, say")])).await;
        let waits = store.memory_capture_status(&capture_key(&other)).unwrap();
        assert_eq!(waits.pending, i64::from(is_queued), "{restored}");
        assert_eq!(held(&handler, 8), [""; 0], "{restored}");
    }
}

/// A route bound through a link, behind its directory's removal, queues under the link's spelling, and its session is the
/// one of the directory's own name too. A deletion sent on the directory's own name is for that project. Where that
/// deletion's end of the holds has not reached the link's route, a pass on that route behind it queues nothing that the
/// route holds: the hold asks the list of deleted sessions with both queues of its route, as the hand-in does. A hold that
/// asks with the link's queue alone stores the fragment behind the deletion, one with a time by the store's mark and one with
/// none by the list.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_deletion_on_a_directorys_own_name_keeps_out_what_a_links_route_holds() {
    for said_at_ms in [None, Some(1)] {
        what_a_links_route_holds_is_kept_out(said_at_ms).await;
    }
}

#[cfg(unix)]
async fn what_a_links_route_holds_is_kept_out(said_at_ms: Option<i64>) {
    let (handler, dir) = a_links_route_holds_a_fragment(said_at_ms).await;

    // The hold as the deletion's end of the holds has not reached it: it is out of the route for the delete and back behind it.
    let hold = handler.route_hold(test_route(8)).unwrap();
    let held_there = std::mem::take(&mut *memory_capture::lock_hold(&hold));
    let delete = json!({ "method": "session.delete", "session_id": SESSION });
    let deleted = tool_body(handler.dispatch_value(test_route(7), delete).await);
    assert_eq!(deleted["ok"], true, "{deleted}");
    *memory_capture::lock_hold(&hold) = held_there;
    assert_eq!(held(&handler, 8), ["m0"]);

    let shown = shown_as(
        "opencode",
        &[("u0", "ask"), ("m0", "step, say"), ("u1", "ask")],
    );
    pass(&handler, shown).await;
    // The mark of the deletion alone.
    assert_eq!(queued(&dir), [""]);
    assert_eq!(held(&handler, 8), [""; 0]);
}

/// Route 7 on a directory's own name, and route 8 bound through a link behind that directory's removal, which holds a
/// fragment of the same session under the link's spelling, said at `said_at_ms` where that is a time.
#[cfg(unix)]
async fn a_links_route_holds_a_fragment(said_at_ms: Option<i64>) -> (Handler, tempfile::TempDir) {
    let (handler, _store, dir, project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    std::os::unix::fs::symlink(dir.path(), dir.path().join("home")).unwrap();
    std::fs::remove_dir_all(&project).unwrap();
    let spelled = dir.path().join("home").join(project.file_name().unwrap());
    bind(&handler, 8, &spelled, "opencode", &[VAULT]);
    assert_ne!(capture_key(&spelled), capture_key(&project));
    let mut said = assistant("m0", "say");
    if let Some(at) = said_at_ms {
        said["created_at_ms"] = json!(at);
    }
    assert_eq!(offer_on(&handler, 8, json!([said])).await, 0);
    assert_eq!(held(&handler, 8), ["m0"]);
    (handler, dir)
}

/// The delete's own end of the holds reaches the link's route as well: behind a deletion sent on the directory's own
/// name that route holds nothing of the session. Fails for an end of the holds that asks for the queue of the link's
/// spelling alone, which leaves the fragment held.
#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_deletion_on_a_directorys_own_name_empties_what_a_links_route_holds() {
    let (handler, _dir) = a_links_route_holds_a_fragment(None).await;
    let delete = json!({ "method": "session.delete", "session_id": SESSION });
    let deleted = tool_body(handler.dispatch_value(test_route(7), delete).await);
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(held(&handler, 8), [""; 0]);
}

/// A deletion that one project's route sent for a session with no lineage takes what that project's routes hold of it and
/// no more: a fragment that a route of another project held under the same id ahead of it still waits, and the pass that
/// shows its message durable queues it, with no hold left on the checkpoints' memo. Fails for a deletion that empties each
/// hold of the id, and for a road into the queue that pins another entry of the memo than it lets go of.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_deletion_on_one_project_leaves_what_another_ones_route_holds() {
    let (handler, _store, dir, _project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let other = dir.path().join("other-project");
    std::fs::create_dir_all(&other).unwrap();
    bind(&handler, 8, &other, "opencode", &[VAULT]);
    for route in [7, 8] {
        offer_on(&handler, route, json!([assistant("m0", "say")])).await;
        assert_eq!(held(&handler, route), ["m0"]);
    }
    let delete = json!({ "method": "session.delete", "session_id": SESSION });
    let deleted = tool_body(handler.dispatch_value(test_route(7), delete).await);
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert_eq!(held(&handler, 7), [""; 0]);
    assert_eq!(held(&handler, 8), ["m0"]);

    handler.unbind_route(test_route(7));
    let shown = shown_as(
        "opencode",
        &[("u0", "ask"), ("m0", "step, say"), ("u1", "ask")],
    );
    source_capture_tests::pass_on(&handler, test_route(8), shown).await;
    settled(&handler).await;
    // Beside the mark that the deletion left in the first project.
    assert_eq!(queued(&dir), ["", "m0"]);
    let pins = handler.capture_memo.lock().unwrap().pins_for_test();
    assert!(
        !pins.is_empty() && pins.iter().all(|pins| *pins == 0),
        "{pins:?}"
    );
}

/// The hold's bounds, in fragments and in bytes with what stands beside a fragment: the one that arrives past them is
/// dropped, and what was there stays. What stands behind the session's window, which no pass shows any more, gives way.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_full_hold_drops_the_fragment_that_arrives() {
    let window = |ids: &[String]| {
        let shown: Vec<_> = ids.iter().map(|id| (id.as_str(), "step, say")).collect();
        shown_as("opencode", &shown)
    };
    let ids = |of: &str, count: usize| -> Vec<String> {
        (0..count).map(|number| format!("{of}{number}")).collect()
    };
    let hold = async |handler: &Handler, ids: &[String], said_at_ms: u64| {
        for ids in ids.chunks(32) {
            let batch = ids.iter().map(|id| {
                let mut message = assistant(id, "say");
                message["created_at_ms"] = json!(said_at_ms);
                message
            });
            assert_eq!(offer(handler, batch.collect()).await, 0);
        }
    };
    let (handler, _store, dir, _project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let many = ids("m", 65);
    hold(&handler, &many, AT_MS - 5).await;
    // A queue that takes nothing leaves the hold as it is, and one that arrives behind the pass takes the place of none,
    // also not of what was said before the window's oldest message: a pass has classed that.
    let store = rusqlite::Connection::open(store_file(&dir.path().join("data"))).unwrap();
    let refuse = "CREATE TRIGGER made BEFORE INSERT ON memory_capture_jobs BEGIN SELECT RAISE(ABORT, 'made'); END";
    store.execute(refuse, []).unwrap();
    pass(&handler, window(&many)).await;
    hold(&handler, &ids("late", 1), AT_MS + 5).await;
    store.execute("DROP TRIGGER made", []).unwrap();
    assert_eq!(queued(&dir), [""; 0]);
    pass(&handler, window(&many)).await;
    assert_eq!(queued(&dir), many[..64]);

    // 64 KiB on each side of a part of 16 KiB: seven of them stay below 1 MiB.
    let (handler, _store, dir, _project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let long = ids("long", 1);
    let side = "word ".repeat(13_107);
    let parts: Vec<String> = (0..8)
        .map(|part| format!("{}:{}", sha256_hex(long[0].as_bytes()), part * 16_384))
        .collect();
    for id in &parts {
        let part = json!({ "id": id, "role": "assistant", "text": "word ".repeat(3_276), "lead": side, "tail": side });
        assert_eq!(offer(&handler, json!([part])).await, 0);
    }
    pass(&handler, window(&long)).await;
    assert_eq!(queued(&dir), parts[..7]);

    let (handler, _store, dir, _project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    let (gone, new, kept) = (ids("gone", 64), ids("new", 1), ids("kept", 64));
    pass(&handler, window(&many)).await;
    hold(&handler, &gone, AT_MS - 5).await;
    hold(&handler, &new, AT_MS + 5).await;
    pass(&handler, window(&new)).await;
    assert_eq!(queued(&dir), new);
    // What was said in the window's time can still be shown, so it stays and the one that arrives does not.
    hold(&handler, &kept, AT_MS).await;
    hold(&handler, &ids("late", 1), AT_MS + 5).await;
    assert_eq!(held(&handler, 7), kept);
    // An offer that is made again takes one place.
    for _ in 0..65 {
        hold(&handler, &kept[..1], AT_MS).await;
    }
    // A full hold still takes the later form of what it has.
    let mut later = assistant("kept1", "say more");
    later["created_at_ms"] = json!(AT_MS);
    assert_eq!(offer(&handler, json!([later])).await, 0);
    pass(&handler, window(&kept)).await;
    assert_eq!(queued(&dir).len(), 65);
    assert_eq!(text_of(&dir, "kept1"), "say more");
}

/// What the user types into a listed `question` call stands in its result, and the plugin offers it under an id of its
/// own, a long one in parts under a hash of that. None of it is queued. The user's own messages are, a long one as soon as
/// a pass has shown it. A part of a long line comment, or of the long line of a command that runs in a subagent, has a hash
/// that no pass shows, so it is not queued there. Where the tool is not listed, each is queued as it comes.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_the_user_types_into_a_listed_question_is_never_queued() {
    let user = |id: &str| json!({ "id": id, "role": "user", "text": "a pale silver one" });
    let part = |of: &str| {
        let text = "a pale silver one ".repeat(900);
        json!({ "id": format!("{}:0", sha256_hex(of.as_bytes())), "role": "user", "text": text, "tail": text })
    };
    let typed = "opencode-question-answer#prt_1#0#0";
    let command = "opencode-command-3f0c8a52-6d1e-4b7a-9c2f-5e8d7a6b4c31";
    let unshown = json!([part("opencode-line-comment#prt_2"), part(command)]);
    let window = |ids: &[&str]| {
        let rows: Vec<Value> = ids.iter().map(|id| row("opencode", id, "ask")).collect();
        request("opencode", &rows, 0, 1_000)
    };
    let (handler, _store, dir, _project) = bound(Arc::default(), "opencode", &["question"]).await;
    let offered = json!([user(typed), user("m0"), user("opencode-line-comment#prt_2")]);
    assert_eq!(offer(&handler, offered).await, 2);
    assert_eq!(offer(&handler, json!([part(typed)])).await, 0);
    assert_eq!(offer(&handler, json!([part("m1")])).await, 0);
    assert_eq!(offer(&handler, unshown.clone()).await, 0);
    for ids in [&["m0", "m1"][..], &["m0", "m1", "m2"]] {
        pass(&handler, window(ids)).await;
    }
    let long = part("m1")["id"].as_str().unwrap().to_owned();
    assert_eq!(queued(&dir), ["m0", "opencode-line-comment#prt_2", &long]);

    let (handler, _store, dir, _project) = bound(Arc::default(), "opencode", &[VAULT]).await;
    assert_eq!(offer(&handler, json!([user(typed)])).await, 1);
    assert_eq!(offer(&handler, json!([part(typed)])).await, 1);
    assert_eq!(offer(&handler, unshown).await, 2);
    assert_eq!(queued(&dir).len(), 4);

    // A list that cannot be read holds each tool, also in Pi, which has no such tool of its own.
    let (handler, _store, dir, project) = bound(Arc::default(), "pi", &[]).await;
    let mut unread = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
    unread.config = keeping(transient::TransientTools::every());
    handler.bind_route(test_route(7), unread);
    assert_eq!(offer(&handler, json!([part("m1")])).await, 0);
    pass(&handler, shown_as("pi", &[("m0", "ask"), ("m1", "ask")])).await;
    assert_eq!(queued(&dir), [long]);
}

/// Beside a transient result that no message answers both operations on a host's reference are refused as any write is, and
/// the reference stands behind the refusals. Rejects a retirement that passes there as an erase does.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reference_is_kept_and_none_is_handed_in_beside_a_transient_result() {
    let (handler, _store, _dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
    let mut hers = binding_with_harness(project.to_str().unwrap(), "pi", SESSION);
    hers.config = keeping(listed(&[VAULT]));
    hers.principal = Some("alice".to_owned());
    handler.bind_route(test_route(7), hers);
    let commit = async |key: &str, operation: &Value| {
        let request = json!({ "method": "kernel.commit", "session_id": SESSION, "project_root": project,
            "intent": { "producer": "host", "operation_key": key, "request_digest": sha256_hex(key.as_bytes()),
                "actor": "host", "cause": "made" },
            "tokens": [], "operations": [operation], "source_kind": "assistant" });
        tool_body(Box::pin(handler.dispatch_value(test_route(7), request)).await)
    };
    let refer = |order: i64| json!({ "op": "refer_reference", "key": "k", "revision": 1, "order": order, "fields": ["one"] });
    let retire = json!({ "op": "retire_reference", "key": "k", "revision": 1, "order": 4 });
    let stands = json!({ "outcome": "done", "revision": 1, "order": 4 });
    assert_eq!(commit("first", &refer(4)).await["reference"], stands);
    let shown = [
        ("m0", "ask"),
        ("m1", "call vault"),
        ("m2", "result vault"),
        ("m3", "say"),
    ];
    pass(&handler, shown_as("pi", &shown[..3])).await;
    let refusal = json!({ "state": { "kind": "invalid", "reason": "unsupported_retention", "path": "memory_write" } });
    for operation in [&refer(5), &retire] {
        assert_eq!(commit("beside", operation).await, refusal);
    }
    pass(&handler, shown_as("pi", &shown)).await;
    assert_eq!(commit("behind", &refer(4)).await["reference"], stands);
}

/// While the newest committed window ends on a transient result, a write of the memory tool and one of the note tool are
/// refused in the same bytes for any content, also for one that no check would pass, and when sent again, also one that
/// was applied earlier. Nothing is written. The user's own mark, an erase and a read pass. A step that the provider
/// refused is no answer, so the refusal holds behind it, and once an answer stands the writes are taken. A refusal
/// behind the look-up of the receipt, or behind a check of the content, answers other bytes.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_memory_or_note_write_beside_a_transient_result_is_refused_whatever_it_holds() {
    let (handler, store, dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
    let route = test_route(7);
    let commit_of = async |route, session: &str, key: &str, kind: &str, operation: Value| {
        let digest = sha256_hex(operation.to_string().as_bytes());
        let request = json!({ "method": "kernel.commit", "session_id": session, "project_root": project,
            "intent": { "producer": "plugin", "operation_key": key, "request_digest": digest, "actor": "assistant", "cause": "made" },
            "tokens": [], "operations": [operation], "source_kind": kind });
        tool_body(Box::pin(handler.dispatch_value(route, request)).await)
    };
    let commit = async |key: &str, kind: &str, operation: Value| {
        commit_of(route, SESSION, key, kind, operation).await
    };
    let create = |id: &str, summary: &str| {
        json!({ "op": "insert_decision", "spec": { "decision_id": format!("dec-{id}"), "object_id": format!("mem-{id}"),
            "domain_id": "memory", "decision_kind": "CONSTRAINTS", "payload": { "summary": summary, "rationale": "" },
            "source_id": "eidnara_memory", "source_revision": 1 } })
    };
    let mark =
        |event: &str| json!({ "op": "disposition", "object_id": "mem-kept", "event": event });
    let note = async |arguments: Value| {
        let request = json!({ "name": "eidnara_note", "arguments": arguments });
        tool_body(Box::pin(handler.dispatch_value(route, request)).await)
    };
    let applied = commit("kept", "assistant", create("kept", "keep the coins")).await;
    assert_eq!(applied["state"]["kind"], "available", "{applied}");
    let written =
        note(json!({ "action": "write", "content": "count again", "command_id": "made-1" })).await;
    assert_eq!(written["isError"], false, "{written}");

    let shown = [
        ("m0", "ask"),
        ("m1", "call vault"),
        ("m2", "result vault"),
        ("m3", "refused"),
        ("m4", "ask"),
        ("m5", "say"),
    ];
    let window = |shown: &[(&str, &str)]| shown_as("pi", shown);
    let sequence = || {
        let kernel = handler.kernel.kernel_store().unwrap();
        rusqlite::Connection::open(kernel.db_path_for_test())
            .unwrap()
            .query_row(
                "SELECT COUNT(*) FROM commit_log WHERE producer='plugin'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap()
    };
    let before = sequence();
    let refusal = json!({ "state": { "kind": "invalid", "reason": "unsupported_retention", "path": "memory_write" } });
    let send = async |operations: Value, is_preview: bool, kind: &str| {
        let request = json!({ "method": "kernel.commit", "session_id": SESSION, "project_root": project,
            "intent": { "producer": "plugin", "operation_key": "made", "request_digest": "a".repeat(64), "actor": "assistant", "cause": "made" },
            "tokens": [], "operations": operations, "source_kind": kind, "preview": is_preview });
        tool_body(Box::pin(handler.dispatch_value(route, request)).await)
    };
    let said = "Error: unsupported_retention (note_write). Nothing was written, because this request holds the result of a tool whose results the user's configuration keeps out of Eidnara; answer first, then make the write in a later turn and leave out everything that this result told you.";
    let read = note(json!({ "action": "read" })).await;
    for shown in [&shown[..3], &shown[..4], &shown[..5]] {
        pass(&handler, window(shown)).await;
        for (key, kind, operation) in [
            ("one", "assistant", create("one", VALUE)),
            ("two", "assistant", create("two", &"another ".repeat(500))),
            ("kept", "assistant", create("kept", "keep the coins")),
            ("three", "user", create("three", VALUE)),
            (
                "five",
                "assistant",
                json!({ "op": "retire_decision", "object_id": "no-such" }),
            ),
            (
                "six",
                "assistant",
                json!({ "op": "disposition", "object_id": "mem-kept", "event": "mark_disputed",
                "evidence_ref": { "path": VALUE, "git_object_id": "a".repeat(40) } }),
            ),
            // An operator's order that is no erase is refused as a write is.
            (
                "seven",
                "user",
                json!({ "op": "archive_project", "operator_id": "made", "archived": true }),
            ),
        ] {
            for _ in 0..2 {
                assert_eq!(commit(key, kind, operation.clone()).await, refusal, "{key}");
            }
        }
        for arguments in [
            json!({ "action": "write", "content": VALUE }),
            json!({ "action": "write", "content": "another ".repeat(100_000) }),
            json!({ "action": "write", "content": "count again", "command_id": "made-1" }),
            json!({ "content": VALUE }),
            json!({ "action": "update", "note_id": "none" }),
            json!({ "action": "dismiss", "note_id": 1 }),
        ] {
            for _ in 0..2 {
                let answer = note(arguments.clone()).await;
                let whole =
                    json!({ "content": [{ "type": "text", "text": said }], "isError": true });
                assert_eq!(answer, whole);
            }
        }
        // A preview is refused as its commit is, but for the user's own mark. A commit of nothing is no mark, and one
        // that writes beside a mark or an erase is neither.
        assert_eq!(
            send(json!([mark("mark_disputed")]), true, "assistant").await,
            refusal
        );
        let judged = send(json!([mark("mark_stale")]), true, "user").await;
        assert_eq!(judged["previews"].as_array().unwrap().len(), 1, "{judged}");
        assert_eq!(send(json!([]), false, "user").await, refusal);
        let erase =
            json!({ "op": "erase_decision", "object_id": "mem-kept", "operator_id": "made" });
        for beside in [erase, mark("mark_stale")] {
            let both = json!([beside, create("ten", VALUE)]);
            assert_eq!(send(both, false, "user").await, refusal);
        }
        assert_eq!(note(json!({ "action": "read" })).await, read);
    }
    assert_eq!(sequence(), before);
    // A reset of the folds shows no answer.
    let version = store.load(SESSION).unwrap().row_version;
    store.reset_session_for_recomp(SESSION, version).unwrap();
    assert_eq!(
        commit("one", "assistant", create("one", VALUE)).await,
        refusal
    );
    // Of a session of another root the note tool tells that alone.
    let elsewhere = project.join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    bind(&handler, 11, &elsewhere, "pi", &[VAULT]);
    let write = json!({ "name": "eidnara_note", "arguments": { "content": VALUE } });
    let refused = handler.dispatch_value(test_route(11), write).await;
    assert_eq!(error_code(refused), "session_unresolved");
    // Nor does a write there where the list is empty by now, and the memory tool's is taken as in any session.
    bind(&handler, 11, &elsewhere, "pi", &[]);
    let write = json!({ "name": "eidnara_note", "arguments": { "content": VALUE } });
    let refused = handler.dispatch_value(test_route(11), write).await;
    assert_eq!(error_code(refused), "session_unresolved");
    assert!(!handler.transient_result_waits(test_route(11)).await);
    // A wait that is told counts where nobody can say whose session it is.
    let named = async |from: &str, to: &str| {
        let rename = format!("ALTER TABLE {from} RENAME TO {to}");
        let file = store_file(&dir.path().join("data"));
        let store = rusqlite::Connection::open(file).unwrap();
        store.execute(&rename, []).unwrap();
    };
    named("transform_session_roots", "aside").await;
    let waits = handler.transient_result_waits(test_route(11)).await;
    named("aside", "transform_session_roots").await;
    assert!(waits);
    handler.unbind_route(test_route(11));
    // Where later messages followed the window, the step under way answers one of those.
    let mut capped = window(&shown[..3]);
    capped["suffix_follows"] = json!(true);
    pass(&handler, capped).await;
    let eight = create("eight", REMINDED);
    let digest = sha256_hex(eight.to_string().as_bytes()).into_bytes();
    let taken = commit("eight", "assistant", eight).await;
    assert_eq!(taken["state"]["kind"], "available", "{taken}");
    let taken = note(json!({ "action": "write", "content": REMINDED })).await;
    assert_eq!(taken["isError"], false, "{taken}");
    // Each stores what it wrote, as any such write does.
    let text = ("the text".to_owned(), REMINDED.as_bytes().to_vec());
    let found = found_below(dir.path(), &[text, ("the digest".to_owned(), digest)]);
    for place in [
        "decisions.decision_payload: the text",
        "notes.content: the text",
        "commit_log.request_digest: the digest",
    ] {
        assert!(
            found.iter().any(|found| found.contains(place)),
            "{place}: {found:#?}"
        );
    }
    // A to-do list can be an argument of the answer there, and a later pass reads it.
    let listed_there = json!({ "method": "todo_state.set", "session_id": SESSION, "owner_message_id": "c9",
        "state_json": json!([{ "id": "1", "content": TODO, "status": "pending", "priority": "high" }]).to_string() });
    let answer = handler.handle_todo_state_set_value(test_route(7), &listed_there);
    assert_eq!(tool_body(answer.await)["ok"], true);
    assert_eq!(store.load(SESSION).unwrap().meta.last_todo_state, None);
    pass(&handler, window(&shown[..3])).await;
    // Another session with the same list is not refused.
    let mut other = binding_with_harness(project.to_str().unwrap(), "pi", "other");
    other.config = keeping(listed(&[VAULT]));
    handler.bind_route(test_route(9), other);
    let plain = create("nine", "plain words");
    let taken = commit_of(test_route(9), "other", "nine", "assistant", plain).await;
    assert_eq!(taken["state"]["kind"], "available", "{taken}");
    let value = [("the value".to_owned(), VALUE.as_bytes().to_vec())];
    assert_eq!(found_below(dir.path(), &value), BTreeSet::new());

    let marked = commit("mark", "user", mark("mark_stale")).await;
    assert_eq!(marked["state"]["kind"], "available", "{marked}");
    let erase = json!({ "op": "erase_decision", "object_id": "mem-kept", "operator_id": "made" });
    let erased = commit("erase", "user", erase).await;
    assert_eq!(erased["state"]["kind"], "available", "{erased}");
    let erase = json!({ "op": "erase_project", "operator_id": "made" });
    let erased = commit("erase-all", "user", erase).await;
    assert_eq!(erased["state"]["kind"], "available", "{erased}");

    pass(&handler, window(&shown)).await;
    let taken = commit("one", "assistant", create("one", "plain words")).await;
    assert_eq!(taken["state"]["kind"], "available", "{taken}");
    let taken = note(json!({ "action": "write", "content": "plain words" })).await;
    assert_eq!(taken["isError"], false, "{taken}");

    // A result that waits is told behind an emptied list too. The answer to it is taken by no door.
    pass(&handler, window(&shown[..3])).await;
    bind(&handler, 7, &project, "pi", &[]);
    let later = async |key: &str| commit(key, "assistant", create(key, "plain words")).await;
    let write = async || note(json!({ "action": "write", "content": "plain words" })).await;
    assert_eq!(later("eleven").await, refusal);
    // So is each write of the note tool, ahead of what its answer would tell of the session's notes.
    let mut told = Vec::new();
    for arguments in [
        json!({ "action": "write", "content": "plain words" }),
        json!({ "action": "update", "note_id": "none" }),
        json!({ "action": "dismiss", "note_id": 1 }),
    ] {
        told.push(note(arguments).await["content"][0]["text"].clone());
    }
    assert_eq!(told, [said; 3]);
    pass(&handler, window(&shown)).await;
    assert_eq!(later("eleven").await["state"]["kind"], "available");
    assert_eq!(write().await["isError"], false);
    bind(&handler, 7, &project, "pi", &[VAULT]);

    // A state that cannot be read may hide a result that waits, where a tool is listed.
    rusqlite::Connection::open(dir.path().join("data/eidnara/context/store.db"))
        .unwrap()
        .execute(
            "UPDATE cache_state SET meta='[', row_version=row_version+1",
            [],
        )
        .unwrap();
    assert_eq!(
        commit("one", "assistant", create("one", "plain words")).await,
        refusal
    );
    bind(&handler, 8, Path::new(&project), "pi", &[]);
    let plain = create("seven", "plain words");
    let taken = commit_of(test_route(8), SESSION, "seven", "assistant", plain).await;
    assert_eq!(taken["state"]["kind"], "available", "{taken}");
    // It may hide that the session has withheld something too, so nothing of it is queued: not by an offer, which comes
    // again, and not by a pass.
    let before = queued(&dir);
    let offered = json!({ "method": "memory.capture", "session_id": SESSION, "messages": [assistant("m5", "say")] });
    let answer = handler.handle_memory_capture(test_route(8), &offered).await;
    assert_eq!(
        tool_body(answer),
        json!({ "state": "store_failed", "accepted": [] })
    );
    let asked = handler.handle_transform_for_test(test_route(8), window(&shown));
    assert!(matches!(asked.await, PreparedOutcome::Error { .. }));
    settled(&handler).await;
    assert_eq!(queued(&dir), before);
}

/// On a plugin's route of an archived project whose newest committed window ends on a transient result, a commit and a
/// preview of `mark_stale` under the source kind `assistant` are refused as a write beside that result is, and the same
/// two under `user` as every commit of an archived project is. None of the four writes anything. Rejects a daemon whose
/// check of the archive stands ahead of its check of a waiting result.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_waiting_result_is_told_ahead_of_the_archive() {
    let (handler, _store, _dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
    let shown = [("m0", "ask"), ("m1", "call vault"), ("m2", "result vault")];
    pass(&handler, shown_as("pi", &shown)).await;
    let archived = super::memory_off_tests::set_archive(&handler, &project, true).await;
    assert_eq!(archived["archive"]["state"], "archived", "{archived}");
    let kernel = handler.kernel.kernel_store().unwrap();
    let tip = kernel.tip().unwrap();
    let waits = json!({ "state": { "kind": "invalid", "reason": "unsupported_retention", "path": "memory_write" } });
    let archive = json!({ "state": { "kind": "invalid", "reason": "admission_policy" } });
    for (kind, refusal) in [("assistant", &waits), ("user", &archive)] {
        for is_preview in [false, true] {
            let mark =
                json!({ "op": "disposition", "object_id": "mem-kept", "event": "mark_stale" });
            let request = json!({ "method": "kernel.commit", "session_id": SESSION, "project_root": project,
                "intent": { "producer": "plugin", "operation_key": "made", "request_digest": "a".repeat(64), "actor": "assistant", "cause": "made" },
                "tokens": [], "operations": [mark], "source_kind": kind, "preview": is_preview });
            let answer = tool_body(Box::pin(handler.dispatch_value(test_route(7), request)).await);
            assert_eq!(&answer, refusal, "{kind}, preview {is_preview}");
            assert_eq!(kernel.tip().unwrap(), tip, "{kind}, preview {is_preview}");
        }
    }
}

/// The boundary of a fold counts of an answer what the summarizer is shown of it.
#[test]
fn the_boundary_counts_an_answer_by_what_is_shown_of_it() {
    let rows: Vec<_> = turn("opencode").into_iter().map(Arc::new).collect();
    let none = transient::TransientTools::none();
    let messages = codec::opencode::derive_opencode_window(&rows, none).unwrap();
    let (mut request, tools) = (req(SESSION, "cfg0", messages), listed(&[VAULT]));
    let last = LastWindow::default();
    request.transient_answers =
        TransientAnswers::of(&request.messages, &rows, &tools, &BTreeMap::new(), last);
    let projection = transform::window_projection(&request)
        .project(&tools)
        .unwrap();
    let counted = cached_boundary_messages(
        &request,
        &projection,
        &Mutex::new(BoundaryTokenCache::new(BOUNDARY_TOKEN_CACHE_BUDGET_BYTES)),
        false,
    );
    let estimate = boundary::chunked_message_estimate(&counted.messages, 0, None, 1e9);
    let shown = estimate.formatted_blocks.join("\n");
    assert!(shown.contains("] / TC: todowrite / TC: bash / "), "{shown}");
    for text in [VALUE, REMINDED, TODO, COMMAND] {
        assert!(!shown.contains(text), "{text}: {shown}");
    }
}

/// A kept output of a shell line is counted without its mark, and what a reminder takes from the whole line is counted for neither
/// site.
#[test]
fn the_boundary_counts_a_kept_shell_line_without_its_mark() {
    for (command, output, line) in [
        (
            "cat a",
            "Use \"four\".",
            "[1] U: Ran `cat a` ``` Use \"four\". ```",
        ),
        (
            "grep '<system-reminder>' a",
            "b</system-reminder>c",
            "[1] U: Ran `grep 'c ```",
        ),
    ] {
        let row = json!({ "id": "a", "message": {
            "role": "bashExecution", "command": command, "output": output, "timestamp": 1,
        } });
        let messages = codec::pi::decode_pi_rows(&[Arc::new(row)])
            .unwrap()
            .messages;
        let request = req(SESSION, "cfg0", messages);
        let projection = transform::window_projection(&request)
            .project(transient::TransientTools::none())
            .unwrap();
        let cache = Mutex::new(BoundaryTokenCache::new(BOUNDARY_TOKEN_CACHE_BUDGET_BYTES));
        let counted = cached_boundary_messages(&request, &projection, &cache, false);
        let estimate = boundary::chunked_message_estimate(&counted.messages, 0, None, 1e9);
        assert_eq!(estimate.formatted_blocks, [line]);
        assert_eq!(estimate.tokens, tokenizer::estimate_tokens(line) as f64);
    }
}

/// What a handoff to source capture is charged does not tell how long an answer was: neither its texts, the arguments of
/// its calls nor the to-do list that Pi keeps beside the result, or in the record of what the to-do tool called.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_handoff_is_charged_nothing_of_an_answer() {
    let (handler, _store, _dir, project) = bound(Arc::default(), "pi", &[VAULT]).await;
    for (harness, profile) in [("pi", "pi"), ("opencode", "opencode-aisdk")] {
        let charged = |size: usize| {
            let (mut rows, big) = (turn(harness), json!("a".repeat(size)));
            if harness == "pi" {
                rows[3]["message"]["content"][1]["text"] = big.clone();
                rows[3]["message"]["content"][3]["arguments"] = json!({ "todos": big });
                rows[4]["message"]["details"] = json!({ "todos": big });
                let call = json!({ "name": big, "arguments": { "todos": big }, "error": big });
                rows[4]["message"]["nestedCalls"] =
                    json!({ "calls": [call], "complete": true, "note": big });
            } else {
                rows[2]["parts"][2]["text"] = big.clone();
                rows[2]["parts"][5]["state"]["input"] = json!({ "command": big });
            }
            let rows: Vec<_> = rows.into_iter().map(Arc::new).collect();
            let messages = derived(harness, &rows);
            let (tools, last) = (listed(&[VAULT]), LastWindow::default());
            let answers = TransientAnswers::of(&messages, &rows, &tools, &BTreeMap::new(), last);
            let held = handler.source_capture.offer(source_capture::Offer {
                profile: healing::SerializerProfile::parse(profile).unwrap(),
                session_id: SESSION.to_owned(),
                project: kernel_routes::ProjectBinding::new(&project),
                window: rows,
                epoch: handler.source_capture.epoch(),
                documents: None,
                candidates: false,
                transient_tools: tools,
                transient_answers: answers,
            });
            held.map(|_held| {
                handler.source_capture.report(false, now_ms())["retained_bytes"].clone()
            })
        };
        let small = charged(1);
        assert!(small.is_some());
        assert_eq!(charged(100_000), small, "{harness}");
    }
}

/// A pass of a conversation that goes on under a new key, over a stored fold. One that hands its window through shows
/// nothing, also where it commits. One that asks nothing of the folds still stores the word of an answer whose number a
/// fold has, or a later pass does not know it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_switched_pass_keeps_the_word_of_an_answer_and_shows_nothing_where_it_hands_through() {
    let ahead = [("m0", "ask"), ("m1", "step, say"), ("m2", "ask")];
    let turn = [
        ("m3", "step, call vault"),
        ("m4", "step, say"),
        ("m5", "ask"),
    ];
    let shown = [&ahead[..], &turn, &[("m9", "step, say"), ("m10", "ask")]].concat();
    for (from, end, action) in [(2, 9, "HARD"), (6, 3, "PASSTHROUGH")] {
        let (handler, store, dir, _project) = bound(Arc::default(), "opencode", &[VAULT]).await;
        pass(&handler, shown_as("opencode", &shown[..3])).await;
        let fold = stored_comp(1, 1, end, "m2", "a segment");
        store.append_history_segments(SESSION, &[fold]).unwrap();
        let hands_through = action == "PASSTHROUGH";
        if hands_through {
            let mut folding = shown_as("opencode", &shown[..3]);
            folding["render_config"] = json!("cfg1");
            pass(&handler, folding).await;
        }
        assert_eq!(offer(&handler, json!([assistant("m9", "say")])).await, 0);
        let mut switched = shown_as("opencode", &shown[from..]);
        switched["render_config"] = json!("cfg1");
        switched["lineage_switched"] = json!(true);
        switched["prior_conversation_key"] = json!("earlier");
        (switched["descent_edge_id"], switched["new_epoch"]) = (json!(1), json!(1));
        let served = pass(&handler, switched).await;
        assert_eq!(served["action"], action);
        assert_eq!(served["committed"], true, "{action}");
        let queued = queued(&dir);
        assert_eq!(queued.is_empty(), hands_through, "{queued:?}");
        let stored = store.all_block_identities_for_test(SESSION);
        let newest = if hands_through { "m9" } else { "m4" };
        assert_eq!(stored.contains_key(newest), !hands_through);
    }
}

const CHILD: &str = "child";

/// The parent's turn in OpenCode: a call of `tool` whose result repeats [`RESULT`] and names `session` as its subagent's,
/// and what the model says of it.
fn reported(tool: &str, session: Option<&str>) -> [Value; 3] {
    let mut asked = row("opencode", "m1", &format!("step, call {tool}"));
    let state = &mut asked["parts"][1]["state"];
    (state["output"], state["metadata"]) = (json!(RESULT), json!({ "sessionId": session }));
    let said = opencode_row(
        "m2",
        "assistant",
        AT_MS,
        json!([{ "type": "step-start" }, { "type": "text", "text": VALUE }]),
    );
    [row("opencode", "m0", "ask"), asked, said]
}

/// What no place may hold of a withheld report ([`reported`]) and of what the parent says of it: each text, its digest, and
/// that of each of the two blocks as an identity row has it.
fn report_needles(tool: &str, session: Option<&str>) -> Vec<(String, Vec<u8>)> {
    let half = |digest: &[u8]| hex(&digest[1..16]).into_bytes();
    let of_texts = [RESULT, VALUE].into_iter().flat_map(|text| {
        let digest = half(&sha2::Sha256::digest(text));
        [
            (text.to_owned(), text.as_bytes().to_vec()),
            (format!("the digest of {text}"), digest),
        ]
    });
    let messages = crate::codec::decode_opencode(&reported(tool, session)).messages;
    let of_blocks = [(1, 2), (2, 1)].map(|(message, index)| {
        let digest = half(&digest_of(&messages[message].ck.content()[index]));
        (format!("the digest of block {index} of m{message}"), digest)
    });
    of_texts.chain(of_blocks).collect()
}

/// The window of a subagent that has run the listed tool, and one of a subagent that took a further step behind it.
const WAITING: &[(&str, &str)] = &[("c0", "ask"), ("c1", "step, call vault")];
const GONE_ON: &[(&str, &str)] = &[WAITING[0], WAITING[1], ("c2", "step, say, call lathe")];

/// A daemon with the parent's route and one of the subagent's session, both of which list [`VAULT`].
async fn with_a_child(is_native: bool) -> (Handler, Arc<MemoryStore>, tempfile::TempDir) {
    let (handler, store, dir, project) =
        handler_with_store_and_kernel(Arc::default(), keeping(listed(&[]))).await;
    for (route, session) in [(7, SESSION), (8, CHILD)] {
        let mut bound = binding_with_harness(project.to_str().unwrap(), "opencode", session);
        bound.config = keeping(listed(&[VAULT]));
        if is_native {
            bound.config.model_chain.clear();
        }
        handler.bind_route(test_route(route), bound);
    }
    (handler, store, dir)
}

async fn child_pass(handler: &Handler, shown: &[(&str, &str)]) {
    let mut request = shown_as("opencode", shown);
    request["session_id"] = json!(CHILD);
    request["is_subagent"] = json!(true);
    source_capture_tests::pass_on(handler, test_route(8), request).await;
    settled(handler).await;
}

/// The result by which OpenCode's `task` brings a subagent's answer is withheld where the subagent's session still waits for
/// the answer to a listed result, and so is what the parent says of it. The model gets it all the same. One whose subagent
/// took a further step is kept, and so is one that names no session, one whose session the store does not hold, and that of
/// another tool. A rule by a listed tool anywhere in the subagent's session takes the second along, and one for every `task`
/// the next two.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_subagents_direct_answer_to_a_listed_result_is_withheld_in_its_parent() {
    let planted = [RESULT, VALUE];
    for (child, tool, session, is_withheld) in [
        (WAITING, "task", Some(CHILD), true),
        (GONE_ON, "task", Some(CHILD), false),
        (WAITING, "task", None, false),
        (WAITING, "task", Some("another"), false),
        (WAITING, "lathe", Some(CHILD), false),
    ] {
        let case = format!("{child:?}, {tool}, {session:?}");
        let (handler, store, dir) = with_a_child(false).await;
        child_pass(&handler, child).await;
        let rows = reported(tool, session);
        for shown in [2, 3, 3] {
            let served = pass(&handler, request("opencode", &rows[..shown], 0, 1_000)).await;
            assert!(served.to_string().contains(RESULT), "{case}: {served}");
            let waits = store.load(SESSION).unwrap().meta.transient_behind.is_some();
            assert_eq!(waits, is_withheld && shown == 2, "{case}");
        }
        let found = found_below(dir.path(), &report_needles(tool, session));
        assert_eq!(found.is_empty(), is_withheld, "{case}: {found:#?}");
        let identities = "store.db:block_identities.identities: the digest of block";
        let of_blocks = |found: &&String| found.contains(identities);
        let count = found.iter().filter(of_blocks).count();
        assert_eq!(count, if is_withheld { 0 } else { 2 }, "{case}: {found:#?}");
        for text in planted.iter().filter(|_| !is_withheld) {
            let place = format!("store.db:tags.source_bytes: {text}");
            assert!(
                found.iter().any(|found| found.ends_with(&place)),
                "{case}: {found:#?}"
            );
        }
    }
    // A state of the subagent's session that cannot be read counts as one that waits.
    let (handler, store, dir) = with_a_child(false).await;
    child_pass(&handler, GONE_ON).await;
    rusqlite::Connection::open(store_file(&dir.path().join("data")))
        .unwrap()
        .execute(
            "UPDATE cache_state SET meta='[]' WHERE session_id=?1",
            [CHILD],
        )
        .unwrap();
    assert!(store.load_transient_wait(CHILD).is_err());
    let needles = report_needles("task", Some(CHILD));
    let rows = reported("task", Some(CHILD));
    pass(&handler, request("opencode", &rows, 0, 1_000)).await;
    assert_eq!(found_below(dir.path(), &needles), BTreeSet::new());
    // Under a list that cannot be read the report is withheld for its subagent's wait too, so the repair does not bring it back.
    // Each such pass asks for that wait once, so that its two walks are told the same.
    let (handler, store, dir) = with_a_child(false).await;
    child_pass(&handler, WAITING).await;
    let root = dir.path().join("project");
    for tools in [
        transient::TransientTools::every(),
        listed(&[VAULT]),
        listed(&[]),
    ] {
        let mut bound = binding_with_harness(root.to_str().unwrap(), "opencode", SESSION);
        bound.config = keeping(tools);
        let is_unread = bound.config.transient_tools.is_unread();
        handler.bind_route(test_route(7), bound);
        store.start_statement_work_ledger();
        pass(&handler, request("opencode", &rows, 0, 1_000)).await;
        let work = store.take_statement_work();
        // The path of the member is a parameter of the one statement that reads a member of a state.
        let asked = work
            .iter()
            .filter(|work| work.sql.contains("json_type(meta, ?2)"));
        if is_unread {
            assert_eq!(asked.count(), 1, "{work:#?}");
        }
        assert_eq!(found_below(dir.path(), &needles), BTreeSet::new());
    }
}

/// The parent has withheld a listed result of its own, and its list is empty by the time that the report of a subagent comes
/// whose session still waits for the answer to a listed one. The report and what the parent says of it are found nowhere. A
/// daemon that asks for the subagent's wait only while the route lists a tool stores both.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_report_that_comes_behind_an_emptied_list_is_withheld_for_its_subagents_wait() {
    let needles = [RESULT, VALUE].iter().flat_map(|text| {
        let half = hex(&sha2::Sha256::digest(text.as_bytes())[1..16]).into_bytes();
        let digest = (format!("the digest of {text}"), half);
        [(text.to_string(), text.as_bytes().to_vec()), digest]
    });
    let needles: Vec<_> = needles.collect();
    // One whose subagent took a further step is kept there, as with a listed tool.
    for (is_native, child) in [(false, WAITING), (true, WAITING), (false, GONE_ON)] {
        let is_withheld = child == WAITING;
        let (handler, store, dir) = with_a_child(is_native).await;
        child_pass(&handler, child).await;
        let own = [
            ("p0", "ask"),
            ("p1", "step, call vault"),
            ("p2", "step, say"),
        ];
        let own = own.map(|(id, shown)| row("opencode", id, shown));
        pass(&handler, request("opencode", &own, 0, 1_000)).await;
        let root = dir.path().join("project");
        let mut bound = binding_with_harness(root.to_str().unwrap(), "opencode", SESSION);
        bound.config = keeping(listed(&[]));
        if is_native {
            bound.config.model_chain.clear();
        }
        handler.bind_route(test_route(7), bound);
        let rows = [&own[..], &reported("task", Some(CHILD))].concat();
        for shown in [5, 6, 6] {
            let served = pass(&handler, request("opencode", &rows[..shown], 0, 1_000)).await;
            assert!(
                served.to_string().contains(RESULT),
                "native: {is_native}: {served}"
            );
            let waits = store.load(SESSION).unwrap().meta.transient_behind.is_some();
            assert_eq!(waits, is_withheld && shown == 5, "native: {is_native}");
        }
        let words = |mid: &str| {
            let rows = store.all_block_identities_for_test(SESSION);
            rows[mid].last().unwrap().byte_fingerprint == TRANSIENT_DIGEST
        };
        assert_eq!(
            [words("m1"), words("m2")],
            [is_withheld; 2],
            "native: {is_native}"
        );
        let found = found_below(dir.path(), &needles);
        assert_eq!(
            found.is_empty(),
            is_withheld,
            "native: {is_native}: {found:#?}"
        );
    }
}

/// Under the id of a message that a pass has stored with other blocks, a report can stand where a text stood. The subagent's
/// session is asked of it as of any new one. A daemon that takes each stored block at that place for the report's own keeps
/// it unasked.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_report_that_comes_in_the_place_of_another_block_is_asked_about() {
    for (child, is_withheld) in [(WAITING, true), (GONE_ON, false)] {
        let (handler, store, _dir) = with_a_child(false).await;
        child_pass(&handler, child).await;
        let rows = reported("task", Some(CHILD));
        let mut before = rows.clone();
        let text = json!({ "type": "text", "text": "I look." });
        before[1]["parts"] = json!([{ "type": "step-start" }, text, text]);
        pass(&handler, request("opencode", &before[..2], 0, 1_000)).await;
        let kinds = |stored: &[BlockIdentity]| -> Vec<String> {
            stored.iter().map(|block| block.kind_tag.clone()).collect()
        };
        let stored = store.all_block_identities_for_test(SESSION);
        assert_eq!(kinds(&stored["m1"]), ["opaque", "text", "text"]);
        pass(&handler, request("opencode", &rows, 0, 1_000)).await;
        let stored = store.all_block_identities_for_test(SESSION);
        assert_eq!(kinds(&stored["m1"])[2], "tool_result");
        let is_the_word = stored["m1"][2].byte_fingerprint == TRANSIENT_DIGEST;
        assert_eq!(is_the_word, is_withheld, "{child:?}");
    }
}

/// A report whose own tool is listed as well stays withheld once `task` is off the list, though its subagent has gone on by
/// then, also where the harness folds. So does one that was withheld as a listed tool's result alone.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_listed_tasks_direct_report_stays_withheld_once_its_tool_is_off_the_list() {
    let rows = reported("task", Some(CHILD));
    for is_native in [false, true] {
        for child in [WAITING, GONE_ON] {
            let (handler, store, dir) = with_a_child(is_native).await;
            let list = |tools: &[&str]| {
                let bindings = handler.bindings.lock().unwrap();
                let mut bound = bindings.get(&test_route(7)).unwrap().clone();
                drop(bindings);
                bound.config = keeping(listed(tools));
                if is_native {
                    bound.config.model_chain.clear();
                }
                handler.bind_route(test_route(7), bound);
            };
            list(&[VAULT, "task"]);
            child_pass(&handler, child).await;
            pass(&handler, request("opencode", &rows, 0, 1_000)).await;
            child_pass(&handler, GONE_ON).await;
            list(&[VAULT]);
            pass(&handler, request("opencode", &rows, 0, 1_000)).await;
            let stored = store.all_block_identities_for_test(SESSION);
            let report = stored.get("m1").map(|blocks| &blocks[2]);
            let is_the_word = report.is_some_and(|one| one.byte_fingerprint == TRANSIENT_DIGEST);
            let found = found_below(dir.path(), &report_needles("task", Some(CHILD)));
            assert_eq!(found, BTreeSet::new(), "{is_native}, {child:?}");
            assert!(is_the_word, "{is_native}, {child:?}");
        }
    }
}

/// The class of a report is the one that its first stored row has, whatever its subagent's session does later. A kept one
/// that was the turn's newest message has no row yet, so the next pass decides. A reset deletes the row of a kept one, and a
/// session that the harness folds has none, so there each pass asks again. A daemon that asks at each pass, or that never asks
/// twice, fails here.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_stored_report_keeps_its_class_when_its_subagent_goes_on() {
    let rows = reported("task", Some(CHILD));
    // Who folds; what the subagent has done at the first pass; whether the report was the turn's newest message then, and
    // whether the folds are reset behind it; whether the report is withheld at the first pass and at the second.
    for (is_native, child, is_newest, is_reset, withheld) in [
        (false, WAITING, false, false, [true, true]),
        (false, WAITING, true, false, [true, true]),
        (false, WAITING, false, true, [true, true]),
        (true, WAITING, false, false, [true, true]),
        (false, GONE_ON, false, false, [false, false]),
        (false, GONE_ON, true, false, [false, true]),
        (false, GONE_ON, false, true, [false, true]),
        (true, GONE_ON, false, false, [false, true]),
    ] {
        let case = format!("{is_native}, {child:?}, {is_newest}, {is_reset}");
        let (handler, store, _dir) = with_a_child(is_native).await;
        let is_withheld = || {
            let stored = store.all_block_identities_for_test(SESSION);
            let report = stored.get("m1").map(|blocks| &blocks[2]);
            report.is_some_and(|report| report.byte_fingerprint == TRANSIENT_DIGEST)
        };
        child_pass(&handler, child).await;
        let mut first = request("opencode", &rows[..2], 0, 1_000);
        first["mid_turn"] = json!(is_newest);
        pass(&handler, first).await;
        assert_eq!(is_withheld(), withheld[0], "{case}");
        if is_reset {
            let version = store.load(SESSION).unwrap().row_version;
            store.reset_session_for_recomp(SESSION, version).unwrap();
        }
        // The other way round now: a waiting subagent has gone on, and one that had gone on waits again.
        let again = [GONE_ON, &[("c3", "step, call vault")]].concat();
        let next = if withheld[0] { GONE_ON } else { &again };
        child_pass(&handler, next).await;
        assert_eq!(store.load_transient_wait(CHILD).unwrap(), !withheld[0]);
        for _ in 0..2 {
            pass(&handler, request("opencode", &rows, 0, 1_000)).await;
            assert_eq!(is_withheld(), withheld[1], "{case}");
        }
        child_pass(&handler, &[&again[..], &[("c4", "step, say")]].concat()).await;
        pass(&handler, request("opencode", &rows, 0, 1_000)).await;
        assert_eq!(is_withheld(), withheld[1], "{case}, later");
    }
}

/// A file that the person gave with a message of Pi stands in the text that the plugin offers for memory. Where the list
/// takes `read`, the queue holds the size of what was read of it and none of it, and what was typed: ahead of a pass and
/// behind one, and behind a restart that offers it again, also where the plugin offers the message in parts, of which one
/// that lies within the file is not queued. Words that only begin as such a file does are typed, and so is all that OpenCode
/// offers, or the model said. A part whose lead does not begin where the message does shows no opening, so an example in the
/// form of a file amid a long message is kept. A rule that takes the message for an answer queues none of it, and one that
/// finds the place in a part alone keeps the next part's lines, as one does that learns of a file from the part that opens it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn what_is_read_for_memory_holds_no_line_of_a_file_that_the_person_gave() {
    const OPENS: &str = "<file name=\"/w/notes.md\">\n";
    const TYPED: &str = "\n</file>\ncount the coins";
    // The parts of a text, as `captureFragments` of the plugin makes them.
    let parts = |text: &str| -> Vec<Value> {
        let source = crate::sha256_hex(b"u1");
        let cut = |from: usize, to: usize| &text[from.min(text.len())..to.min(text.len())];
        let part = |start: usize| {
            let (end, ahead) = (start + 16_384, start.saturating_sub(65_536));
            json!({ "id": format!("{source}:{start}"), "role": "user", "text": cut(start, end),
                "lead": cut(ahead, start), "tail": cut(end, end + 65_536) })
        };
        (0..text.len()).step_by(16_384).map(part).collect()
    };
    let size = |bytes: usize| format!("[output withheld; bytes={bytes}]");
    let line = "granite whistle borrows a slow umbrella\n";
    let (long, longer) = (line.repeat(512), line.repeat(2_500));
    let short = format!("{OPENS}ten{TYPED}");
    let whole = || vec![json!({ "id": "u1", "role": "user", "text": short })];
    let numbered = vec![json!({ "id": "turn:7", "role": "user", "text": short })];
    let first = OPENS.to_owned() + &size(16_384 - OPENS.len());
    let second = size(OPENS.len() + long.len() - 16_384) + TYPED;
    let kept = OPENS.to_owned() + &size(3) + TYPED;
    let unclosed = OPENS.to_owned() + &long;
    let (ahead, behind) = unclosed.split_at(16_384);
    let halves = vec![ahead.to_owned(), behind.to_owned()];
    let in_two = parts(&format!("{OPENS}{long}{TYPED}"));
    // A tail that is within three bytes of its bound can go on behind it.
    let id = format!("{}:0", crate::sha256_hex(b"u1"));
    let (open, full) = (OPENS.to_owned() + "ten", OPENS.to_owned() + &size(3));
    let tailed = |bytes: usize| {
        vec![json!({ "id": id, "role": "user", "text": open, "tail": "x".repeat(bytes) })]
    };
    let in_seven = parts(&format!("{OPENS}{longer}{TYPED}"));
    // What was typed behind a file begins as another does, and goes on for more than a part shows.
    let begun = format!(
        "\n</file>\n<file name=\"/example is mine{}",
        " and so on".repeat(9_000)
    );
    let begun = parts(&format!("{OPENS}ten{begun}")).swap_remove(0);
    let begun_as = begun["text"].as_str().unwrap().replace("ten", &size(3));
    // The sixth part's lead begins with the example.
    let example = parts(&format!("{}{OPENS}{longer}{TYPED}", "x".repeat(16_384))).swap_remove(5);
    let example_as = example["text"].as_str().unwrap().to_owned();
    let broken = [&short, &kept].map(|text| text.replace("notes", "no\ntes"));
    let [broken, broken_as] = broken;
    let broken = vec![json!({ "id": "u1", "role": "user", "text": broken })];

    // The plugin keeps what was acknowledged, so a daemon that was started again can get the next part alone.
    let (handler, store, dir, project) = bound(Arc::default(), "pi", &["read"]).await;
    assert_eq!(offer(&handler, json!([in_two[0]])).await, 1);
    drop((handler, store));
    let (handler, _store) = fold_authority_handler_tests::restarted(&dir).await;
    bind(&handler, 7, &project, "pi", &["read"]);
    assert_eq!(offer(&handler, json!([in_two[1]])).await, 1);
    let texts = Vec::from_iter(queued(&dir).iter().map(|id| text_of(&dir, id)));
    assert_eq!(texts, [first.clone(), second.clone()]);
    // What the model said in the form of a file is no file of the person's.
    let said = json!({ "role": "assistant", "stopReason": "stop", "timestamp": AT_MS,
        "content": [{ "type": "text", "text": short }] });
    pass(&handler, request("pi", &[pi_row("a1", said)], 0, 1_000)).await;
    assert_eq!(offer(&handler, json!([assistant("a1", &short)])).await, 1);
    assert_eq!(text_of(&dir, "a1"), short);
    assert_eq!(queued(&dir).len(), 3);

    for (harness, tool, offered, queue) in [
        ("pi", "read", whole(), vec![kept.clone()]),
        ("pi", "rea*", whole(), vec![kept.clone()]),
        ("pi", "read", numbered, vec![kept]),
        ("pi", "read", broken, vec![broken_as]),
        ("pi", "read", vec![begun], vec![begun_as]),
        ("pi", "read", vec![example], vec![example_as]),
        ("pi", "bash", whole(), vec![short.clone()]),
        ("opencode", "read", whole(), vec![short.clone()]),
        ("pi", "read", in_two, vec![first.clone(), second]),
        ("pi", "read", in_seven[..5].to_vec(), vec![first]),
        ("pi", "read", tailed(65_533), vec![full]),
        ("pi", "read", tailed(65_532), vec![open.clone()]),
        ("pi", "read", parts(&unclosed), halves),
    ] {
        for is_behind in [false, true] {
            let case = format!("{harness} {tool} {} {is_behind}", offered.len());
            let (handler, store, dir, project) = bound(Arc::default(), harness, &[tool]).await;
            if is_behind {
                let mut typed = vec![json!({ "type": "text", "text": short })];
                if harness == "opencode" {
                    typed.extend(transient_tests::read_parts("/w/a", "1: ten"));
                }
                let said = json!({ "role": "user", "content": typed, "timestamp": AT_MS });
                let row = match harness {
                    "pi" => pi_row("u1", said),
                    _ => opencode_row("u1", "user", AT_MS, json!(typed)),
                };
                pass(&handler, request(harness, &[row], 0, 1_000)).await;
            }
            let offer = async |handler: &Handler| {
                let mut jobs = 0;
                for part in &offered {
                    jobs += offer(handler, json!([part])).await;
                }
                jobs
            };
            let texts = || Vec::from_iter(queued(&dir).iter().map(|id| text_of(&dir, id)));
            assert_eq!(offer(&handler).await, queue.len(), "{case}");
            assert_eq!(texts(), queue, "{case}");
            drop((handler, store));
            let (handler, _store) = fold_authority_handler_tests::restarted(&dir).await;
            bind(&handler, 7, &project, harness, &[tool]);
            assert_eq!(offer(&handler).await, queue.len(), "{case}");
            assert_eq!(texts(), queue, "{case}");
        }
    }
}
