//! What leaves a request where nobody but the harness summarizes the session: what the agent named, and nothing else.

use std::collections::BTreeSet;

use serde_json::json;

use super::tests::{assistant_tool_call, item, pctx, req, store, tool_result, with_usage};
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
        call("polled", 11, "bash_status", json!({ "id": "1" })),
        output("state", 12, "polled", "bash_status", "running"),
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
    let tag = regex::Regex::new("§[0-9]+§ ").unwrap();
    let content = |message: &WireMessage| {
        let json = serde_json::to_string(message.content()).unwrap();
        tag.replace_all(&json, "").into_owned()
    };
    let is_whole = |came: &&IngressMessage| {
        response.messages().iter().any(|served| {
            served.meta.harness_id.as_deref() == Some(came.mid.as_str())
                && content(served) == content(&came.ck)
        })
    };
    came.iter()
        .filter(|came| !is_whole(came))
        .map(|came| came.mid.clone())
        .collect()
}

/// Serves `messages` at their start and twice in a full window behind a pause, with each switch on that lets a pass cut more.
fn serve(
    store: &MemoryStore,
    messages: &[IngressMessage],
    agent_drops_alone: bool,
) -> Vec<BTreeSet<String>> {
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
    ctx.agent_drops_alone = agent_drops_alone;
    [
        (0, 10_000),
        (7 * MINUTE_MS, 96_000),
        (14 * MINUTE_MS, 97_000),
    ]
    .map(|(now_ms, tokens)| {
        ctx.now_ms = now_ms;
        ctx.observed_last_response_at_ms = Some(1);
        let request = with_usage(request.clone(), tokens, 100_000);
        changed(&transform(store, &request, &ctx).unwrap(), messages)
    })
    .into()
}

fn named(mids: &[&str]) -> BTreeSet<String> {
    mids.iter().map(ToString::to_string).collect()
}

#[test]
fn a_pass_with_the_agents_drops_alone_takes_out_what_the_agent_named_and_nothing_else() {
    let folds = tempfile::tempdir().unwrap();
    let cuts = serve(&store(folds.path()), &window(), false);
    // The window holds something for each of a folding pass's own cuts, and the three passes each reach another rule for
    // old outputs: a poll that nobody needs, the largest one of a full window, and what an earlier full window held.
    let texts = [
        "long", "reminded", "thought", "pictured", "reduce", "ack", "emptied", "merged",
    ];
    let mut own_cuts = named(&texts);
    for (cut, outputs) in cuts
        .iter()
        .zip([["polled", "state"], ["built", "log"], ["call", "out"]])
    {
        own_cuts.extend(named(&outputs));
        assert_eq!(cut, &own_cuts);
    }

    let edits = tempfile::tempdir().unwrap();
    let edits = store(edits.path());
    assert_eq!(serve(&edits, &window(), true), vec![named(&[]); 3]);

    let drops = ["call#0", "out#0"].map(str::to_string);
    edits.append_pending_agent_drops("ses", &drops, 1).unwrap();
    let behind = serve(&edits, &window(), true);
    assert_eq!(behind.last(), Some(&named(&["call", "out"])));
    assert!(edits.load_pending_agent_drops("ses").unwrap().is_empty());
}

/// The provider reads neighboring assistant messages as one turn, and refuses one with two runs of reasoning. OpenCode
/// keeps the output of a call in the message of its step, so two steps are neighbors of the provider's once it is gone.
#[test]
fn a_drop_between_two_steps_takes_the_later_ones_reasoning_and_no_other_steps_lose_theirs() {
    let call = |mid: &str| wire::BlockKind::ToolCall {
        id: format!("c-{mid}"),
        name: "read".to_string(),
        input: json!({ "path": "notes.txt" }),
        provider_executed: false,
    };
    let output = |mid: &str| wire::BlockKind::ToolResult {
        id: format!("c-{mid}"),
        tool_name: "read".to_string(),
        output: wire::ToolOutput::bare(wire::OutputKind::Text {
            text: "an output".to_string(),
        }),
        provider_executed: false,
    };
    let said = |mid: &str| vec![text(mid), thought(&format!("why {mid}"))];
    let step = |mid: &str, ordinal| {
        let blocks = [said(mid), vec![call(mid), output(mid)]].concat();
        message(mid, ordinal, "assistant", blocks)
    };
    let messages = vec![
        item("prompt", 1, "Look."),
        step("marked", 2),
        step("behind", 3),
        step("later", 4),
        item("more", 5, "Go on."),
        message("neighbor", 6, "assistant", said("neighbor")),
        message("its neighbor", 7, "assistant", said("its neighbor")),
        item("still more", 8, "And on."),
        step("newest", 9),
        item("last", 10, "Thanks."),
    ];
    let dir = tempfile::tempdir().unwrap();
    let store = store(dir.path());
    assert_eq!(serve(&store, &messages, true), vec![named(&[]); 3]);

    let drops = ["marked#2", "marked#3"].map(str::to_string);
    store.append_pending_agent_drops("ses", &drops, 1).unwrap();
    let served = serve(&store, &messages, true);
    assert_eq!(served.last(), Some(&named(&["marked", "behind"])));
}
