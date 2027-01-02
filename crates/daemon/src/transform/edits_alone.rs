//! What leaves a request where nobody but the harness summarizes the session: what the agent named, and nothing else.
//! And what a pass still takes where Eidnara summarizes and the user's `compaction.own_cuts` is `false`.

use std::collections::BTreeSet;

use serde_json::json;

use super::tests::{assistant_tool_call, comp, item, pctx, req, store, tool_result, with_usage};
use super::*;

const MINUTE_MS: i64 = 60_000;

fn message(mid: &str, ordinal: u64, role: &str, blocks: Vec<wire::BlockKind>) -> IngressMessage {
    let blocks = blocks.into_iter().map(WireBlock::bare).collect();
    let meta = wire::HarnessMeta {
        harness_id: Some(mid.to_string()),
        ..Default::default()
    };
    let extras = wire::ProviderExtras::new();
    IngressMessage {
        mid: mid.to_string(),
        ordinal,
        ck: WireMessage::from_parts(role, blocks, None, extras, meta),
    }
}

fn text(text: &str) -> wire::BlockKind {
    wire::BlockKind::Text {
        text: text.to_string(),
    }
}

fn thought(text: &str) -> wire::BlockKind {
    wire::BlockKind::Reasoning {
        text: text.to_string(),
        signature: Some(format!("sig-{text}")),
    }
}

/// One message for each kind of cut that a folding pass makes by itself, and a short end that none reaches.
fn window() -> Vec<IngressMessage> {
    let image = wire::BlockKind::Media(wire::MediaBlock {
        kind: wire::MediaKind::Image,
        media_type: "image/png".to_string(),
        filename: None,
        source: json!({"type": "data_base64", "data": "x".repeat(300)}),
    });
    let call = |mid: &str, ordinal, name: &str, input| {
        let call = wire::BlockKind::ToolCall {
            id: format!("c-{mid}"),
            name: name.to_string(),
            input,
            provider_executed: false,
        };
        message(mid, ordinal, "assistant", vec![call])
    };
    let output = |mid: &str, ordinal, call: &str, tool_name: &str, text: &str| {
        let output = wire::BlockKind::ToolResult {
            id: format!("c-{call}"),
            tool_name: tool_name.to_string(),
            output: wire::ToolOutput::bare(wire::OutputKind::Text {
                text: text.to_string(),
            }),
            provider_executed: false,
        };
        message(mid, ordinal, "tool", vec![output])
    };
    let long =
        "I would really just like you to make sure that all of the tests are run. ".repeat(20);
    vec![
        item("long", 1, &long),
        item(
            "reminded",
            2,
            "Do it.\n\n<system-reminder>of the host</system-reminder>",
        ),
        message(
            "thought",
            3,
            "assistant",
            vec![thought("old"), text("said")],
        ),
        message("pictured", 4, "user", vec![text("look"), image]),
        assistant_tool_call("call", 5, "c-old"),
        tool_result("out", 6, "c-old", &"spent output ".repeat(400)),
        call("reduce", 7, "eidnara_reduce", json!({ "drop": "1" })),
        output("ack", 8, "reduce", "eidnara_reduce", "Queued."),
        call("built", 9, "bash", json!({ "command": "make" })),
        output(
            "log",
            10,
            "built",
            "bash",
            &"compiled one more file\n".repeat(600),
        ),
        call("listed", 11, "eidnara_note", json!({ "action": "read" })),
        output("notes", 12, "listed", "eidnara_note", "None."),
        message("emptied", 13, "assistant", vec![text("[dropped]")]),
        message(
            "merged",
            14,
            "assistant",
            vec![text("then"), thought("in a run")],
        ),
        item("prompt", 15, "Go on."),
        message("answer", 16, "assistant", vec![text("done")]),
        item("last", 17, "Thanks."),
    ]
}

/// The messages that the pass serves otherwise than they came, their tags apart.
fn changed(response: &TransformResponse, came: &[IngressMessage]) -> BTreeSet<String> {
    let known = |served: &WireMessage| {
        let mid = served.meta.harness_id.as_deref();
        came.iter().position(|came| Some(came.mid.as_str()) == mid)
    };
    let places: Vec<usize> = response
        .messages()
        .iter()
        .filter_map(|served| known(served))
        .collect();
    assert!(
        places.is_sorted_by(|before, behind| before < behind),
        "{places:?}"
    );
    came.iter()
        .filter(|came| content_of(response, &came.mid).as_ref() != Some(&content(&came.ck)))
        .map(|came| came.mid.clone())
        .collect()
}

/// The role and the blocks of a message, without the tag that opens a block.
fn content(message: &WireMessage) -> String {
    let tag = regex::Regex::new("\"§[0-9]+§ ").unwrap();
    let json = serde_json::to_string(&(&message.role, message.content())).unwrap();
    tag.replace_all(&json, "\"").into_owned()
}

fn content_of(response: &TransformResponse, mid: &str) -> Option<String> {
    let served = response.messages().iter();
    served
        .filter(|served| served.meta.harness_id.as_deref() == Some(mid))
        .map(|served| content(served))
        .next()
}

/// Serves `messages` at their start and twice in a full window behind a pause, with each switch on that lets a pass cut more.
fn serve(
    store: &MemoryStore,
    messages: &[IngressMessage],
    agent_drops_alone: bool,
) -> Vec<BTreeSet<String>> {
    served(store, messages, agent_drops_alone)
        .iter()
        .map(|response| changed(response, messages))
        .collect()
}

fn served(
    store: &MemoryStore,
    messages: &[IngressMessage],
    agent_drops_alone: bool,
) -> [TransformResponse; 3] {
    let full = [(0, 10_000), (7, 96_000), (14, 97_000)];
    let alone = |ctx: &mut ProducerContext<'_>| ctx.agent_drops_alone = agent_drops_alone;
    let passes = served_at(store, messages, &full, alone);
    passes.try_into().ok().unwrap()
}

/// Serves `messages` once for each minute of `passes`, at its count of tokens in a window of 100,000, with each switch on
/// that lets a pass cut more.
fn served_at(
    store: &MemoryStore,
    messages: &[IngressMessage],
    passes: &[(i64, u64)],
    set: impl Fn(&mut ProducerContext<'_>),
) -> Vec<TransformResponse> {
    let mut request = req("ses", "cfg0", messages.to_vec());
    request.serializer_profile = SerializerProfile::OpencodeAiSdk.wire_id().to_string();
    request.provider_id = Some("anthropic".to_string());
    request.tool_present = true;
    request.protected_tags = 0;
    request.clear_reasoning_age = 1;
    request.terse_text_compression_enabled = true;
    request.terse_text_compression_min_chars = 100;
    let mut ctx = pctx("git:proj", "/nonexistent-docs", 0);
    ctx.temporal_awareness = false;
    ctx.smart_drops = true;
    set(&mut ctx);
    let served = passes.iter().map(|&(minute, tokens)| {
        ctx.now_ms = minute * MINUTE_MS;
        ctx.observed_last_response_at_ms = Some(1);
        let request = with_usage(request.clone(), tokens, 100_000);
        transform(store, &request, &ctx).unwrap()
    });
    served.collect()
}

/// The messages of an answer, whole.
fn whole(pass: &TransformResponse) -> Vec<WireMessage> {
    let served = pass.messages().iter();
    served.map(|served| served.clone().into_message()).collect()
}

fn named(mids: &[&str]) -> BTreeSet<String> {
    mids.iter().map(ToString::to_string).collect()
}

#[test]
fn a_pass_with_the_agents_drops_alone_takes_out_what_the_agent_named_and_nothing_else() {
    let folds = tempfile::tempdir().unwrap();
    let cuts = serve(&store(folds.path()), &window(), false);
    // The window holds something for each of a folding pass's own cuts, and the three passes each reach another rule for
    // old outputs: a look at the notes that nobody needs, the largest one of a full window, and what an earlier full window held.
    let texts = [
        "long", "reminded", "thought", "pictured", "reduce", "ack", "emptied", "merged",
    ];
    let mut own_cuts = named(&texts);
    for (cut, outputs) in cuts
        .iter()
        .zip([["listed", "notes"], ["built", "log"], ["call", "out"]])
    {
        own_cuts.extend(named(&outputs));
        assert_eq!(cut, &own_cuts);
    }

    let edits = tempfile::tempdir().unwrap();
    let edits = store(edits.path());
    assert_eq!(serve(&edits, &window(), true), vec![named(&[]); 3]);
    // With the user's `false` beside them the agent's drops alone still decide: a full window evicts nothing, and the
    // message that came behind another assistant message keeps its reasoning.
    let both = tempfile::tempdir().unwrap();
    let set = |ctx: &mut ProducerContext<'_>| {
        ctx.agent_drops_alone = true;
        ctx.cuts_at_the_limit_alone = true;
    };
    let full = [(0, 10_000), (7, 96_000), (14, 97_000)];
    let passes = served_at(&store(both.path()), &window(), &full, set);
    let cut = passes.iter().map(|pass| changed(pass, &window()));
    assert_eq!(cut.collect::<Vec<_>>(), vec![named(&[]); 3]);

    let drops = ["out#0".to_string()];
    edits.append_pending_agent_drops("ses", &drops, 1).unwrap();
    let behind = serve(&edits, &window(), true);
    assert_eq!(behind.last(), Some(&named(&["call", "out"])));
    assert!(edits.load_pending_agent_drops("ses").unwrap().is_empty());
}

/// The provider reads neighboring assistant messages as one turn, and refuses one with two runs of reasoning. OpenCode
/// keeps the output of a call in the message of its step, and a marked output leaves its placeholder there, so the two
/// steps stay apart and the later one keeps its reasoning. Rejects a build that takes the exchange out whole.
#[test]
fn a_drop_between_two_steps_leaves_its_placeholder_and_the_later_step_its_reasoning() {
    let said = |mid: &str| vec![text(mid), thought(&format!("why {mid}"))];
    let step = |mid: &str, ordinal| {
        let blocks = [said(mid), read(mid, false)].concat();
        message(mid, ordinal, "assistant", blocks)
    };
    // The provider ran a search of its own in the marked step, whose result is no message between the two.
    let searched = [said("marked"), read("marked", false), read("own", true)].concat();
    let messages = vec![
        item("prompt", 1, "Look."),
        message("marked", 2, "assistant", searched),
        message("between", 3, "assistant", vec![text("between")]),
        step("behind", 4),
        step("later", 5),
        item("more", 6, "Go on."),
        message("neighbor", 7, "assistant", said("neighbor")),
        message("its neighbor", 8, "assistant", said("its neighbor")),
        item("still more", 9, "And on."),
        message(
            "ran",
            10,
            "assistant",
            [said("ran"), read("ran", true)].concat(),
        ),
        message("behind it", 11, "assistant", said("behind it")),
        item("even more", 12, "And on."),
        step("newest", 13),
        item("last", 14, "Thanks."),
    ];
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    assert_eq!(serve(&store, &messages, true), vec![named(&[]); 3]);

    let drops = ["marked#3".to_string()];
    store.append_pending_agent_drops("ses", &drops, 1).unwrap();
    let passes = served(&store, &messages, true);
    let alone = named(&["marked"]);
    let each = passes.each_ref().map(|pass| changed(pass, &messages));
    assert!(
        each.iter().all(|pass| *pass == alone || pass.is_empty()),
        "{each:?}"
    );
    assert_eq!(each[2], alone);
    let left =
        |blocks: Vec<wire::BlockKind>| Some(content(&message("left", 1, "assistant", blocks).ck));
    let short =
        json!({ "path": "notes.txt", "reduced": true, "summary": r#"{"path":"notes.txt"}"# });
    let placeholder = exchange("marked", "read", short, "[dropped §3§]", false);
    let marked = [said("marked"), placeholder, read("own", true)].concat();
    assert_eq!(content_of(&passes[2], "marked"), left(marked));
    // With the user's `false` and under the eviction's band the same drop leaves the same. The repair of messages
    // that stand beside each other as they came stays, as without the key: the whole answer is the one above, but
    // for the reasoning of the three that stand behind a neighbor with no output between them.
    let dir = tempfile::tempdir().unwrap();
    let limit_alone = self::store(dir.path());
    (limit_alone.append_pending_agent_drops("ses", &drops, 1)).unwrap();
    let set = |ctx: &mut ProducerContext<'_>| ctx.cuts_at_the_limit_alone = true;
    let joined = served_at(&limit_alone, &messages, &[(7, 70_000)], set);
    let mut repaired = whole(&passes[2]);
    for served in &mut repaired {
        if let Some("behind" | "its neighbor" | "behind it") = served.meta.harness_id.as_deref() {
            let blocks = served.content_mut().iter_mut();
            let reasoning = blocks.filter(|block| is_reasoning_block(block));
            reasoning.for_each(|block| *block = WireBlock::bare(text("")));
        }
    }
    assert_eq!(whole(&joined[0]), repaired);
}

/// A call and its output in the message of one step, as OpenCode keeps them.
fn read(mid: &str, provider_executed: bool) -> Vec<wire::BlockKind> {
    let input = json!({ "path": "notes.txt" });
    exchange(mid, "read", input, "an output", provider_executed)
}

fn exchange(
    mid: &str,
    name: &str,
    input: serde_json::Value,
    output: &str,
    provider_executed: bool,
) -> Vec<wire::BlockKind> {
    vec![
        wire::BlockKind::ToolCall {
            id: format!("c-{mid}"),
            name: name.to_string(),
            input,
            provider_executed,
        },
        wire::BlockKind::ToolResult {
            id: format!("c-{mid}"),
            tool_name: name.to_string(),
            output: wire::ToolOutput::bare(wire::OutputKind::Text {
                text: output.to_string(),
            }),
            provider_executed,
        },
    ]
}

/// A provider can refuse reasoning that stands alone, so the output of a step without a text waits.
#[test]
fn a_marked_output_of_a_step_of_reasoning_and_calls_alone_stays() {
    let messages = vec![
        item("prompt", 1, "Look."),
        message(
            "silent",
            2,
            "assistant",
            [vec![thought("why")], read("silent", false)].concat(),
        ),
        item("more", 3, "Go on."),
        message(
            "said",
            4,
            "assistant",
            [vec![text("I look.")], read("said", false)].concat(),
        ),
        item("still more", 5, "And on."),
        message("newest", 6, "assistant", vec![text("done")]),
        item("last", 7, "Thanks."),
    ];
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    let drops = ["silent#2", "said#2"].map(str::to_string);
    store.append_pending_agent_drops("ses", &drops, 1).unwrap();
    let served = serve(&store, &messages, true);
    assert_eq!(served.last(), Some(&named(&["said"])));
}

/// A session that gets the agent's drops alone is not summarized, so nothing is carried behind a summary and its rows
/// serve the tool alone. Rejects a build that stores rows for such a session of OpenCode without the tool.
#[test]
fn a_session_with_the_agents_drops_alone_and_no_tool_stores_no_row() {
    for (tool_present, stores) in [(true, true), (false, false)] {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let mut request = req("ses", "cfg0", window());
        request.serializer_profile = SerializerProfile::OpencodeAiSdk.wire_id().to_string();
        request.tool_present = tool_present;
        let mut ctx = pctx("git:proj", "/nonexistent-docs", 0);
        ctx.agent_drops_alone = true;
        transform(&store, &request, &ctx).unwrap();
        let rows = store.load_tags_for_session("ses").unwrap();
        assert_eq!(!rows.is_empty(), stores, "{tool_present}");
    }
}

/// The user's `compaction.own_cuts` at `false` in a session that Eidnara summarizes. Under pressure, where a pass with
/// its own cuts takes every message of the window but its short end, each is served as it came until the agent marks it or a
/// summary covers it, but for the reasoning of a message that stands behind another assistant message with no output
/// between them: that repair is no cut. From 85 percent of the window on the pass still evicts tool output. Rejects
/// a build that makes a cut by any rule of its own there, one that evicts from 95 percent alone or not at all, one that
/// holds the agent's drops back, and one that leaves the two neighbours both their reasoning.
#[test]
fn with_the_users_false_a_pass_evicts_from_a_nearly_full_window_and_makes_no_other_cut() {
    let threshold = std::cell::Cell::new(65);
    let answers = |store: &MemoryStore, passes: &[(i64, u64)], limit_alone: bool| {
        let set = |ctx: &mut ProducerContext<'_>| {
            ctx.cuts_at_the_limit_alone = limit_alone;
            ctx.execute_threshold_percentage = threshold.get() as f64;
        };
        served_at(store, &window(), passes, set)
    };
    let cut = |store: &MemoryStore, passes: &[(i64, u64)], limit_alone: bool| {
        let served = answers(store, passes, limit_alone);
        let cut = served.iter().map(|pass| changed(pass, &window()));
        cut.collect::<Vec<_>>()
    };
    let under_pressure = [(0, 10_000), (7, 70_000), (14, 70_000)];
    let [cutting, kept, earlier] = [(); 3].map(|()| tempfile::tempdir().unwrap());
    let every_kind: BTreeSet<String> = window().into_iter().map(|came| came.mid).collect();
    let short_end = named(&["prompt", "answer", "last"]);
    let own_cuts = cut(&store(cutting.path()), &under_pressure, false);
    assert_eq!(own_cuts[2], &every_kind - &short_end);
    // A cut that a pass made without the key stays as it is behind the user's `false`, block for block, and none is
    // added to it.
    let earlier = store(earlier.path());
    let made = answers(&earlier, &under_pressure[..2], false);
    let sets = made.iter().map(|pass| changed(pass, &window()));
    assert_eq!(sets.collect::<Vec<_>>(), own_cuts[..2]);
    let stays = answers(&earlier, &under_pressure[2..], true);
    assert_eq!(whole(&stays[0]), whole(&made[1]));
    let kept = store(kept.path());
    let repaired = named(&["merged"]);
    assert_eq!(cut(&kept, &under_pressure, true), vec![repaired.clone(); 3]);

    // What the agent marked still leaves, as in any session that Eidnara serves.
    let marked = ["log#0".to_string()];
    kept.append_pending_agent_drops("ses", &marked, 1).unwrap();
    let dropped = &named(&["built", "log"]) | &repaired;
    assert_eq!(cut(&kept, &[(21, 70_000)], true), vec![dropped.clone()]);

    // A summary takes the six messages that it covers, and the rest is as it was.
    let summary = comp(1, 1, 6, "out", "A summary.");
    kept.replace_history_segments("ses", &[summary]).unwrap();
    let covered = named(&["long", "reminded", "thought", "pictured", "call", "out"]);
    assert_eq!(cut(&kept, &[(28, 70_000)], true), vec![&covered | &dropped]);

    // The eviction goes by tier and age, as without the key: the look at the notes, then the log of the build, which is
    // enough. No text, image or reasoning goes with them. Over a threshold of 90 it begins at 92 percent.
    let evicted = &named(&["listed", "notes", "built", "log"]) | &repaired;
    for (over, nearly_full) in [(65, 86_000), (65, 96_000), (90, 92_000)] {
        threshold.set(over);
        let under = (over + 1) * 1_000;
        let dir = tempfile::tempdir().unwrap();
        let cuts = cut(&store(dir.path()), &[(0, under), (7, nearly_full)], true);
        assert_eq!(
            cuts,
            vec![repaired.clone(), evicted.clone()],
            "{nearly_full}"
        );
    }

    // A pass that chose the eviction and deferred it, one minute behind the first pass and ahead of the first summary,
    // leaves the sample open: the next rewrite at the same count applies it.
    threshold.set(65);
    let dir = tempfile::tempdir().unwrap();
    let passes = [(0, 66_000), (1, 86_000), (8, 86_000)];
    let deferred = cut(&store(dir.path()), &passes, true);
    assert_eq!(deferred[1..], [repaired.clone(), evicted.clone()]);

    // A pass with the agent's drops alone evicts nothing and leaves the sample of the full window open: the first
    // pass with the user's `false` behind it, at the same count, evicts.
    let dir = tempfile::tempdir().unwrap();
    let switched = store(dir.path());
    let alone = |ctx: &mut ProducerContext<'_>| ctx.agent_drops_alone = true;
    let before = served_at(&switched, &window(), &[(0, 66_000), (7, 86_000)], alone);
    assert_eq!(changed(&before[1], &window()), named(&[]));
    assert_eq!(cut(&switched, &[(14, 86_000)], true), vec![evicted.clone()]);
}

/// The newest assistant message is exempt from the age rule, also where the cutoff has passed its tag. Rejects a build
/// whose stored cutoff clears that message's reasoning for the first time once a newer answer has come and the user's
/// `compaction.own_cuts` is `false`.
#[test]
fn a_stored_cutoff_clears_no_reasoning_for_the_first_time_behind_the_users_false() {
    let answer = |mid: &str, ordinal| {
        let blocks = vec![thought(mid), text(mid)];
        message(mid, ordinal, "assistant", blocks)
    };
    let mut messages = vec![item("asked", 1, "Look."), answer("first", 2)];
    messages.extend([item("more", 3, "Go on."), item("still more", 4, "And on.")]);
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    // Two tags stand behind the answer, so with an age of one the cutoff of a cutting pass has passed it.
    let cutting = served_at(&store, &messages, &[(0, 10_000), (7, 10_000)], |_| {});
    assert_eq!(changed(&cutting[1], &messages), named(&[]));
    messages.extend([answer("second", 5), item("last", 6, "Thanks.")]);
    let set = |ctx: &mut ProducerContext<'_>| ctx.cuts_at_the_limit_alone = true;
    for pass in served_at(&store, &messages, &[(14, 10_000), (21, 10_000)], set) {
        assert_eq!(changed(&pass, &messages), named(&[]));
    }
}

/// OpenCode's marks of a step are structure that a pass with its own cuts empties for Anthropic, and so does a pass
/// with the agent's drops alone, with the key and without it. Rejects a build that empties them in a summarized
/// session with the user's `compaction.own_cuts` at `false`, where each message is to go out as it came, and one that
/// empties them nowhere.
#[test]
fn with_the_users_false_the_marks_of_a_step_stay_as_they_came() {
    let mark = |kind: &str| {
        wire::BlockKind::Opaque(wire::OpaqueBlock {
            source: json!("opencode"),
            kind: kind.to_string(),
            raw: json!({ "type": kind }),
            arc: None,
        })
    };
    let step = |mid: &str, ordinal| {
        let said = vec![mark("step-start"), thought(mid), text(mid)];
        let blocks = [said, read(mid, false), vec![mark("step-finish")]].concat();
        message(mid, ordinal, "assistant", blocks)
    };
    let messages = vec![
        item("asked", 1, "Look."),
        step("first", 2),
        step("second", 3),
        item("more", 4, "Go on."),
        step("newest", 5),
        item("last", 6, "Thanks."),
    ];
    let rows = [
        (false, false, true),
        (false, true, false),
        (true, true, true),
    ];
    for (alone, limit_alone, emptied) in rows {
        let dir = tempfile::tempdir().unwrap();
        let set = |ctx: &mut ProducerContext<'_>| {
            ctx.agent_drops_alone = alone;
            ctx.cuts_at_the_limit_alone = limit_alone;
        };
        let passes = served_at(
            &store(dir.path()),
            &messages,
            &[(0, 10_000), (7, 10_000)],
            set,
        );
        for pass in &passes {
            let cut = changed(pass, &messages);
            assert_eq!(!cut.is_empty(), emptied, "{alone} {limit_alone}: {cut:?}");
            let served = serde_json::to_string(&whole(pass)).unwrap();
            let marks = ["step-start", "step-finish"].map(|mark| served.contains(mark));
            assert_eq!(marks, [!emptied; 2], "{alone} {limit_alone}");
        }
    }
}

/// The help text of `eidnara_reduce` says that released content becomes a short placeholder. The agent marks each output
/// by the tag that it shows. At its release the output reads `[dropped §N§]` with that tag, also behind a summary, and
/// its call stays with its name and its id and with its input in the short form of a recent exchange: whole up to 500
/// bytes, and of a longer one each string cut to five characters, with the path of a file that the tool names. Rejects a
/// build that takes the exchange out whole, one that leaves a call its file, one whose placeholder names no tag or
/// another one, and one that loses the path.
#[test]
fn a_marked_output_leaves_a_placeholder_with_its_tag_and_its_call_in_its_short_form() {
    let file = "const value = compute(input);\n".repeat(100);
    let typed = format!("cat > notes.txt <<'END'\n{file}END");
    let cut = "...[truncated]";
    let calls = [
        (
            "shell",
            "bash",
            json!({ "command": "make" }),
            json!({ "reduced": true, "summary": r#"{"command":"make"}"# }),
        ),
        (
            "written",
            "write",
            json!({ "path": "src/value.ts", "content": file }),
            json!({ "path": "src/value.ts", "reduced": true, "summary": format!(r#"{{"content":"const{cut}","path":"src/v{cut}"}}"#) }),
        ),
        (
            "typed",
            "bash",
            json!({ "command": typed }),
            json!({ "reduced": true, "summary": format!(r#"{{"command":"cat >{cut}"}}"#) }),
        ),
    ];
    let step = |mid: &str, name: &str, input: &serde_json::Value, output: &str| {
        let blocks = [
            vec![text(mid)],
            exchange(mid, name, input.clone(), output, false),
        ];
        message(mid, 0, "assistant", blocks.concat())
    };
    let log = "a line of the build's log\n".repeat(100);
    let mut messages = vec![item("prompt", 0, "Look.")];
    messages.extend(
        calls
            .iter()
            .map(|(mid, name, input, _)| step(mid, name, input, &log)),
    );
    messages.extend([item("more", 0, "Go on."), item("last", 0, "Thanks.")]);
    (1..)
        .zip(&mut messages)
        .for_each(|(ordinal, message)| message.ordinal = ordinal);
    // The tag that a message's output shows in an answer, and the mark of it as the tool's handler queues it.
    let shown = |pass: &TransformResponse, mid: &str| {
        let blocks = whole(pass)
            .into_iter()
            .flat_map(|served| served.content().to_vec());
        let output = blocks.into_iter().find_map(|block| match block.kind() {
            wire::BlockKind::ToolResult { id, output, .. } if *id == format!("c-{mid}") => {
                Some(serde_json::to_string(&output.kind).unwrap())
            }
            _ => None,
        });
        let output = output.unwrap();
        output.split('§').nth(1).unwrap().parse::<i64>().unwrap()
    };
    let mark = |store: &MemoryStore, tag: i64| {
        let tags = store.load_tags_for_session("ses").unwrap();
        let row = tags.iter().find(|row| row.tag_number == tag).unwrap();
        let marked = std::slice::from_ref(&row.block_id);
        store.append_pending_agent_drops("ses", marked, 1).unwrap();
    };
    for (alone, limit_alone) in [(true, false), (false, false), (false, true)] {
        let dir = tempfile::tempdir().unwrap();
        let store = store(dir.path());
        let set = |ctx: &mut ProducerContext<'_>| {
            ctx.agent_drops_alone = alone;
            ctx.cuts_at_the_limit_alone = limit_alone;
        };
        let first = &served_at(&store, &messages, &[(0, 10_000)], set)[0];
        let tags = calls.each_ref().map(|(mid, ..)| shown(first, mid));
        assert_eq!(tags, [3, 5, 7]);
        tags[..2].iter().for_each(|tag| mark(&store, *tag));
        let mut minute = 7;
        if !alone {
            // A summary takes the first step; the third is marked behind it, by the tag that it shows there.
            let released = &served_at(&store, &messages, &[(minute, 10_000)], set)[0];
            assert_eq!(shown(released, "shell"), 3);
            let summary = comp(1, 1, 2, "shell", "A summary.");
            store.replace_history_segments("ses", &[summary]).unwrap();
            minute += 7;
        }
        let behind = &served_at(&store, &messages, &[(minute, 10_000)], set)[0];
        let tags = [tags[0], tags[1], shown(behind, "typed")];
        mark(&store, tags[2]);
        let last = &served_at(&store, &messages, &[(minute + 7, 10_000)], set)[0];
        for ((mid, name, _, short), tag) in calls.iter().zip(tags).skip(usize::from(!alone)) {
            let placeholder = exchange(
                mid,
                name,
                short.clone(),
                &format!("[dropped §{tag}§]"),
                false,
            );
            let left = message(mid, 0, "assistant", [vec![text(mid)], placeholder].concat());
            assert_eq!(
                content_of(last, mid),
                Some(content(&left.ck)),
                "{alone} {limit_alone}"
            );
        }
    }
}
