//! The user's `compaction.own_cuts` through the daemon, in sessions that Eidnara summarizes: `true` leaves
//! a pass its own cuts, and `false` leaves it the eviction from a nearly full window alone. `compaction.edits` changes
//! nothing of either there. The key's default is a case of `config.rs`.

use std::collections::BTreeSet;

use super::*;

/// Two steps that read a file, ahead of them a picture with a reminder of the host and behind them a short end. Pi holds
/// the output of a step as a message of its own, and OpenCode in the step's message.
fn window(profile: &str) -> Vec<IngressMessage> {
    let text = |text: &str| BlockKind::Text { text: text.into() };
    let picture = BlockKind::Media(crate::wire::MediaBlock {
        kind: crate::wire::MediaKind::Image,
        media_type: "image/png".to_string(),
        filename: None,
        source: json!({"type": "data_base64", "data": "x".repeat(300)}),
    });
    let shown = text("Look.\n\n<system-reminder>of the host</system-reminder>");
    let mut messages = vec![("shown".to_string(), "user", vec![shown, picture])];
    for step in ["first", "second"] {
        let id = format!("call-{step}");
        let call = BlockKind::ToolCall {
            id: id.clone(),
            name: "read".to_string(),
            input: json!({ "path": step }),
            provider_executed: false,
        };
        let output = BlockKind::ToolResult {
            id,
            tool_name: "read".to_string(),
            output: ToolOutput::bare(OutputKind::Text {
                text: format!("a line of {step}\n").repeat(400),
            }),
            provider_executed: false,
        };
        let why = BlockKind::Reasoning {
            text: format!("why {step}"),
            signature: None,
        };
        let mut blocks = vec![why, text(&format!("I read {step}.")), call];
        if profile == "pi" {
            messages.push((step.to_string(), "assistant", blocks));
            messages.push((format!("{step}-output"), "tool", vec![output]));
        } else {
            blocks.push(output);
            messages.push((step.to_string(), "assistant", blocks));
        }
    }
    messages.push(("asked".to_string(), "user", vec![text("Go on.")]));
    messages.push(("answered".to_string(), "assistant", vec![text("Done.")]));
    messages.push(("last".to_string(), "user", vec![text("Thanks.")]));
    let numbered = messages.into_iter().zip(1..);
    numbered
        .map(|((mid, role, blocks), ordinal)| IngressMessage {
            ck: WireMessage::from_parts(
                role,
                blocks.into_iter().map(WireBlock::bare).collect(),
                None,
                ProviderExtras::new(),
                HarnessMeta {
                    harness_id: Some(mid.clone()),
                    ..Default::default()
                },
            ),
            mid,
            ordinal,
        })
        .collect()
}

/// A daemon whose routes 7 and 8 serve the sessions `ses` and `fork` of one harness under the two keys, with a summarizer
/// that is named and gives no answer while the test runs.
struct Served {
    handler: Handler,
    store: Arc<MemoryStore>,
    profile: &'static str,
    _dir: tempfile::TempDir,
}

fn served(profile: &'static str, own_cuts: bool, edits: bool) -> Served {
    let producer = Arc::new(ProducerState::default());
    producer.block_output.store(true, Ordering::SeqCst);
    let config = DaemonConfig {
        compaction_edits: edits,
        compaction_own_cuts: own_cuts,
        temporal_awareness: false,
        ..default_test_config()
    };
    let (handler, store, _dir, project) = handler_with_store(producer, config.clone());
    let harness = if profile == "pi" {
        PI_HARNESS
    } else {
        OPENCODE_HARNESS
    };
    for (channel, session) in [(7, "ses"), (8, "fork")] {
        let mut bound = binding_with_harness(project.to_str().unwrap(), harness, session);
        bound.config = config.clone();
        handler.bind_route(test_route(channel), bound);
    }
    Served {
        handler,
        store,
        profile,
        _dir,
    }
}

impl Served {
    /// One request of `session` with the window, at `tokens` of 100,000 and under a render configuration of its own, so
    /// that the pass rewrites. Returns the array that the harness is to send.
    async fn pass(&self, session: &str, pass: u64, tokens: u64, is_subagent: bool) -> Vec<Value> {
        let window = window(self.profile);
        self.send(session, pass, tokens, is_subagent, window).await
    }

    async fn send(
        &self,
        session: &str,
        pass: u64,
        tokens: u64,
        is_subagent: bool,
        window: Vec<IngressMessage>,
    ) -> Vec<Value> {
        let mut request = request_with_usage(window, tokens, 100_000);
        for (member, value) in [
            ("session_id", json!(session)),
            ("serializer_profile", json!(self.profile)),
            ("render_config", json!(format!("cfg{pass}"))),
            ("provider_id", json!("anthropic")),
            ("protected_tags", json!(0)),
            ("clear_reasoning_age", json!(1)),
            ("is_subagent", json!(is_subagent)),
        ] {
            request[member] = value;
        }
        let channel = if session == "fork" { 8 } else { 7 };
        let response = call_transform_request_on_channel(&self.handler, channel, request).await;
        assert_eq!(response["status"], "ok", "{response}");
        response["native_messages"].as_array().unwrap().clone()
    }

    /// The messages of the window that `sent` holds otherwise than they came, and those that it does not hold.
    fn cut_and_gone(&self, sent: &[Value]) -> [BTreeSet<String>; 2] {
        let messages = window(self.profile);
        let came = if self.profile == "pi" {
            pi_native_window(&messages)
        } else {
            opencode_native_window(&messages)
        };
        fn id(message: &Value) -> Option<&str> {
            message["id"].as_str().or(message["info"]["id"].as_str())
        }
        let is_sent = |mid: &str| sent.iter().any(|sent| id(sent) == Some(mid));
        // Each of the window's messages is sent once at most, and in the order in which it came.
        let place = |mid| messages.iter().position(|came| came.mid == mid);
        let places = sent.iter().filter_map(id).filter_map(place);
        assert!(places.is_sorted_by(|a, b| a < b));
        let differs = |(message, came): &(&IngressMessage, &Value)| {
            is_sent(&message.mid) && !sent.contains(came)
        };
        let both = messages.iter().zip(&came);
        let cut = both
            .clone()
            .filter(differs)
            .map(|(message, _)| message.mid.clone());
        let gone = messages.iter().filter(|message| !is_sent(&message.mid));
        [
            cut.collect(),
            gone.map(|message| message.mid.clone()).collect(),
        ]
    }
}

fn named(mids: &[&str]) -> BTreeSet<String> {
    mids.iter().map(ToString::to_string).collect()
}

/// In Pi and in OpenCode, through the daemon: with its own cuts a pass under pressure takes the answered picture with its
/// reminder and the output of the first step, and `compaction.edits` at `true` sends the same bytes. With
/// `compaction.own_cuts` at `false` every message is sent as it came, pass for pass, until a summary covers it. Rejects
/// a build that takes no cut with the key at `true`, one that does not hand the key to the pass, and one in which
/// `compaction.edits` at `true` gives the cuts back.
#[tokio::test(flavor = "current_thread")]
async fn false_keeps_a_pass_from_its_own_cuts_and_true_leaves_them() {
    for profile in ["pi", "opencode-aisdk"] {
        let output_of_first = if profile == "pi" {
            "first-output"
        } else {
            "first"
        };
        let mut sent_under = Vec::new();
        for edits in [false, true] {
            let daemon = served(profile, true, edits);
            let mut sent = Vec::new();
            for pass in 0..3 {
                sent.push(daemon.pass("ses", pass, 70_000, false).await);
            }
            let [cut, gone] = daemon.cut_and_gone(&sent[2]);
            let by_the_rules = named(&["shown", output_of_first]);
            assert!(
                cut.is_superset(&by_the_rules),
                "{profile} {edits:?}: {cut:?}"
            );
            assert_eq!(gone, named(&[]), "{profile} {edits:?}");
            sent_under.push(sent);
        }
        assert_eq!(sent_under[0], sent_under[1], "{profile}");

        // The two keys are two switches: `compaction.edits` at `true` gives no cut back.
        for edits in [true, false] {
            let daemon = served(profile, false, edits);
            for pass in 0..3 {
                let sent = daemon.pass("ses", pass, 70_000, false).await;
                let as_it_came = [named(&[]), named(&[])];
                let told = format!("{profile} {edits} {pass}");
                assert_eq!(daemon.cut_and_gone(&sent), as_it_came, "{told}");
            }
            // A summary of the picture and the first step takes them, and what stands behind it is still as it came.
            let covered = ["shown", "first", output_of_first];
            let end = if profile == "pi" { 3 } else { 2 };
            let summary = stored_comp(1, 1, end, output_of_first, "A summary.");
            (daemon.store.append_history_segments("ses", &[summary])).unwrap();
            let sent = daemon.pass("ses", 3, 70_000, false).await;
            let taken = [named(&[]), named(&covered)];
            assert_eq!(daemon.cut_and_gone(&sent), taken, "{profile} {edits}");
        }
    }
}

/// From 85 percent of the window on a pass with `false` still takes the output of a step, and the picture, the reminder
/// and the reasoning of both steps stay. A subagent's session, and one that was forked from the first and holds the same
/// messages under its own id, go by the key as the user's own does. Rejects a build that evicts nothing with `false`,
/// and one that takes the key for the user's first session alone.
#[tokio::test(flavor = "current_thread")]
async fn false_leaves_the_eviction_of_a_nearly_full_window_and_holds_for_a_subagent_and_a_fork() {
    for profile in ["pi", "opencode-aisdk"] {
        let daemon = served(profile, false, false);
        daemon.pass("ses", 0, 10_000, false).await;
        let sent = daemon.pass("ses", 1, 90_000, false).await;
        let [evicted, gone] = daemon.cut_and_gone(&sent);
        let steps = named(&["first", "first-output", "second", "second-output"]);
        assert!(
            !evicted.is_empty() && evicted.is_subset(&steps),
            "{profile}: {evicted:?}"
        );
        assert_eq!(gone, named(&[]), "{profile}");
        let sent = json!(sent).to_string();
        for kept in ["why first", "why second", "of the host", "xxxxxxxx"] {
            assert!(sent.contains(kept), "{profile}: {kept}");
        }

        for (session, is_subagent) in [("fork", false), ("ses", true)] {
            for cuts in [true, false] {
                let daemon = served(profile, cuts, false);
                if session == "fork" {
                    for pass in 0..3 {
                        daemon.pass("ses", pass, 70_000, false).await;
                    }
                }
                let mut sent = Vec::new();
                for pass in 0..3 {
                    sent = daemon.pass(session, pass, 70_000, is_subagent).await;
                }
                let [cut, gone] = daemon.cut_and_gone(&sent);
                let told = format!("{profile} {session} {is_subagent} {cuts}: {cut:?}");
                assert_eq!((!cut.is_empty(), gone), (cuts, named(&[])), "{told}");
            }
        }
    }
}

/// The summaries go on with `false`: under the eviction's band a long window starts a run as it does with `true`,
/// and the next request holds the run's summary for what it covers. Rejects a build that makes no summary with `false`.
#[tokio::test(flavor = "current_thread")]
async fn false_leaves_the_summaries_to_be_made_as_true_does() {
    let harnesses = [Some(PI_HARNESS), Some(OPENCODE_HARNESS), None];
    for (profile, harness) in ["pi", "opencode-aisdk", "owned-llmrunner"]
        .into_iter()
        .zip(harnesses)
    {
        for own_cuts in [true, false] {
            let mut config = default_test_config();
            config.compaction_own_cuts = own_cuts;
            let (handler, _store, _dir, project) =
                handler_with_store(Arc::default(), config.clone());
            // The serializer's profile decides where the window stands: `owned-llmrunner` gets it in `messages`,
            // under the test's own harness name, and the two harnesses' profiles in `native_messages`.
            let mut bound = binding(project.to_str().unwrap(), "ses");
            let mut member = "messages";
            if let Some(harness) = harness {
                bound = binding_with_harness(project.to_str().unwrap(), harness, "ses");
                member = "native_messages";
            }
            bound.config = config;
            handler.bind_route(test_route(7), bound);
            let request = || {
                let mut request = request_with_usage(big_messages(), 70_000, 100_000);
                request["serializer_profile"] = json!(profile);
                request
            };
            let first = call_transform_request(&handler, request()).await;
            let fired = first["history_summarizer"]["fired"] == true;
            join_transform_firing(&handler).await;
            let next = call_transform_request(&handler, request()).await;
            let next = next[member].to_string();
            let texts = ["autonomous summary", "message 1 word", "message 80 word"];
            let held = texts.map(|text| next.contains(text));
            let told = format!("{profile} {own_cuts}");
            assert_eq!((fired, held), (true, [true, false, true]), "{told}");
        }
    }
}

/// OpenCode's own array takes a message's ordinal for its age where the message shows no tag. Rejects a build in which
/// a stored cutoff so clears the reasoning of a step of reasoning alone with `compaction.own_cuts` at `false`.
#[tokio::test(flavor = "current_thread")]
async fn false_keeps_a_stored_cutoff_from_a_step_that_shows_no_tag() {
    let daemon = served("opencode-aisdk", false, false);
    let mut messages = window(daemon.profile);
    let mut alone = messages[1].clone();
    alone.mid = "alone".to_string();
    alone.ck.meta.harness_id = Some(alone.mid.clone());
    let why = BlockKind::Reasoning {
        text: "why alone".to_string(),
        signature: None,
    };
    *alone.ck.content_mut() = vec![WireBlock::bare(why)];
    messages.insert(3, alone);
    (1..)
        .zip(&mut messages)
        .for_each(|(ordinal, message)| message.ordinal = ordinal);
    daemon.send("ses", 0, 10_000, false, messages.clone()).await;
    // A cutoff as an earlier pass with its own cuts stored it, past every tag and ordinal of the window.
    let mut stored = daemon.store.load("ses").unwrap();
    stored.meta.reasoning_cleared_through_tag = 50;
    let (row, core, meta) = (stored.row_version, &stored.core, &stored.meta);
    daemon.store.commit("ses", row, core, meta).unwrap();
    let sent = daemon.send("ses", 1, 10_000, false, messages).await;
    let sent = json!(sent).to_string();
    assert!(
        sent.contains("why alone") && !sent.contains("why first"),
        "{sent}"
    );
}
