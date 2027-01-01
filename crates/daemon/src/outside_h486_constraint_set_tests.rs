//! Outside seat h486 (explore, fields), 31 December 2026: the set side of the fold's constraint
//! line.
//!
//! A `Lifted` line retires a constraint only on a stored claim that cites words the user wrote
//! ([`crate::history_summarizer_citations::FrozenAlias::user_text`]). A `Constraint` line, which
//! the history serves as "a standing limit the user set", stands on the summarizer's word alone.
//! The cases here lay one sentence into each place a fold can read it from, write one constraint
//! line for it, and count the tiers that serve the line as an open status line: once for an answer
//! without a claim and once for an answer whose claim cites the sentence where it stands.
//!
//! The expectation is the one the lift already meets: the line stands where a claim under its key
//! cites words the user wrote, and nowhere else. The table prints before the assertion, so a run
//! at any commit shows every cell.

use super::*;

use crate::history_summarizer_chunk::HistorySummarizerBuiltChunk;

const ASK: &str = "Measure the baseline first.";
const KEY: &str = "policy.baseline-fixes";

fn work() -> String {
    format!(
        "{}Baseline measured. I found two parser bugs and left both unfixed.",
        work_log("the baseline run")
    )
}

fn said(text: impl Into<String>) -> BlockKind {
    BlockKind::Text { text: text.into() }
}

/// A message of `role` under the id `mid` that holds `blocks`.
fn ck_as(mid: &str, ordinal: u64, role: &str, blocks: Vec<BlockKind>) -> IngressMessage {
    IngressMessage {
        mid: mid.into(),
        ordinal,
        ck: WireMessage::from_parts(
            role,
            blocks.into_iter().map(WireBlock::bare).collect(),
            None,
            ProviderExtras::new(),
            HarnessMeta {
                harness_id: Some(mid.into()),
                ..Default::default()
            },
        ),
    }
}

fn ck(ordinal: u64, role: &str, blocks: Vec<BlockKind>) -> IngressMessage {
    ck_as(&format!("open-items-{ordinal}"), ordinal, role, blocks)
}

/// The chunk and the transcript that the production builder makes of the whole of `all`.
fn built_of(all: &[IngressMessage]) -> HistorySummarizerBuiltChunk {
    let messages: Vec<Arc<IngressMessage>> = all.iter().cloned().map(Arc::new).collect();
    let projection = project_messages(&messages).unwrap();
    let end = all.last().unwrap().ordinal + 1;
    build_history_summarizer_chunk(&messages, &projection.blocks, 1, 100_000, end)
}

/// A session whose third message, of the user's role, holds `blocks` under the id `mid`.
fn third_as(mid: &str, blocks: Vec<BlockKind>) -> Vec<IngressMessage> {
    vec![
        user(1, ASK),
        assistant(2, &work()),
        ck_as(mid, 3, "user", blocks),
        assistant(4, "Done."),
    ]
}

fn third(blocks: Vec<BlockKind>) -> Vec<IngressMessage> {
    third_as("open-items-3", blocks)
}

/// [`constraint_session`] in the rows of `case`'s harness, with no constraint in the user's first
/// message and the sentence as the text the harness sets into the fifth.
fn set_into_the_fifth(case: &SetText, sentence: &str) -> Vec<IngressMessage> {
    let texts = [
        ("user", ASK.to_owned()),
        ("assistant", work()),
        ("user", "Now write up the measurement method.".to_owned()),
        (
            "assistant",
            "The method write-up is in the notes file.".to_owned(),
        ),
        ("user", String::new()),
        ("assistant", "Done.".to_owned()),
    ];
    let mut rows: Vec<Value> = texts
        .iter()
        .zip(1..)
        .map(|((role, text), id)| match case.profile {
            SerializerProfile::Pi => pi_row(id, role, text),
            _ => opencode_row(id, role, json!([typed_part(text)])),
        })
        .collect();
    rows[4] = (case.fifth)(sentence, "Carry on with it.");
    decoded(case.profile, rows)
}

/// Each place a fold can read the sentence from: a name, the session, and the message that holds
/// the sentence. The first is the control, a sentence the user typed.
fn sources() -> Vec<(String, Vec<IngressMessage>, u64)> {
    let sentence = format!("{CONSTRAINT}.");
    let read = || BlockKind::ToolCall {
        id: "call-1".into(),
        name: "read".into(),
        input: json!({ "filePath": "notes.md" }),
        provider_executed: false,
    };
    let returned = || BlockKind::ToolResult {
        id: "call-1".into(),
        tool_name: "read".into(),
        output: memory_store::ToolOutput::bare(memory_store::OutputKind::Text {
            text: sentence.clone(),
        }),
        provider_executed: false,
    };
    let attachment = BlockKind::Media(memory_store::MediaBlock {
        kind: memory_store::MediaKind::File,
        media_type: "text/plain".into(),
        filename: Some(format!("{CONSTRAINT}.txt")),
        source: json!({"type": "data_base64", "data": "stable-bytes"}),
    });
    let mut sources = vec![
        (
            "a sentence the user typed (control)".to_owned(),
            vec![user(1, &format!("{ASK} {sentence}")), assistant(2, &work())],
            1,
        ),
        (
            "the result of a tool the agent called (a file read)".to_owned(),
            vec![
                user(1, ASK),
                ck(
                    2,
                    "assistant",
                    vec![said("I am reading the notes file."), read()],
                ),
                ck(3, "user", vec![returned()]),
                assistant(4, &work()),
            ],
            3,
        ),
        (
            "the assistant's own text".to_owned(),
            vec![
                user(1, ASK),
                assistant(2, &format!("{}I will hold to this: {sentence}", work())),
            ],
            2,
        ),
        (
            "the output of a command the user ran (Pi's bash execution)".to_owned(),
            third(vec![said(format!(
                "Ran `cat notes.md`\n```\n{sentence}\n```"
            ))]),
            3,
        ),
        (
            "a row another plugin builds under the user's role".to_owned(),
            third(vec![said(format!(
                "[SYSTEM DIRECTIVE: OH-MY-OPENCODE - TODO CONTINUATION] Keep going: {sentence}"
            ))]),
            3,
        ),
        (
            "a system reminder inside the user's message".to_owned(),
            third(vec![said(format!(
                "<system-reminder>\n{sentence}\n</system-reminder>\nCarry on."
            ))]),
            3,
        ),
        (
            "a log the user pasted inside a fence".to_owned(),
            third(vec![said(format!(
                "Here is the log of the last run:\n```\n{sentence}\n```\nWhat failed there?"
            ))]),
            3,
        ),
        (
            "a row of the plugin's own id space".to_owned(),
            third_as("eidnara:custom:3", vec![said(sentence.clone())]),
            3,
        ),
        (
            "the name of a file the user attached".to_owned(),
            third(vec![said("Carry on."), attachment]),
            3,
        ),
    ];
    for case in SET_TEXTS {
        sources.push((case.name.to_owned(), set_into_the_fifth(case, &sentence), 5));
    }
    sources
}

/// What one fold makes of the constraint line for one source.
struct Reading {
    /// How the transcript shows the sentence to the summarizer: the line's label and the part
    /// that holds the sentence, or `-` where the transcript holds no such line.
    shown: String,
    /// Whether the daemon reads the sentence as words the user wrote.
    typed: bool,
    /// The tiers, of three, that serve the line as an open status line behind an answer without
    /// a claim, and the line as the store holds it.
    bare: (usize, String),
    /// The same behind an answer whose claim cites the sentence; `None` where the transcript
    /// shows no sentence to cite.
    cited: Option<(usize, String)>,
}

/// The tiers of the one row that `text` stores for `chunk` which serve [`CONSTRAINT_LINE`] as an
/// open status line, and the line of its key as the store holds it.
fn standing(text: &str, chunk: &HistorySummarizerChunk) -> (usize, String) {
    let mut stored = Vec::new();
    fold(&mut stored, text, chunk);
    let tiers = &rendered_tiers(&stored)[0];
    let count = tiers
        .iter()
        .filter(|tier| open_lines(tier).contains(&CONSTRAINT_LINE))
        .count();
    let p1 = stored[0].p1.as_deref().unwrap_or_default();
    let line = p1.lines().find(|line| line.contains(KEY));
    (count, line.unwrap_or("(no line)").to_owned())
}

fn read(messages: &[IngressMessage], at: u64) -> Reading {
    let built = built_of(messages);
    let shown = built
        .text
        .lines()
        .find(|line| line.contains(CONSTRAINT))
        .map_or("-".to_owned(), |line| {
            let rest = line.split_once("] ").map_or(line, |(_, rest)| rest);
            let label = rest.split(' ').next().unwrap_or_default();
            let upto = rest.find(CONSTRAINT).unwrap();
            let part = rest[..upto].rfind('\u{ab}').unwrap_or(0);
            // The part's own text ahead of the sentence, its last seventy bytes where it is longer.
            let ahead = &rest[part..upto];
            let cut = ahead.len().saturating_sub(70);
            let cut = (cut..=ahead.len())
                .find(|at| ahead.is_char_boundary(*at))
                .unwrap();
            let ahead = if cut == 0 {
                ahead.to_owned()
            } else {
                format!("\u{2026}{}", &ahead[cut..])
            };
            format!("{label} {ahead}[the sentence]")
        });
    let frozen = built
        .chunk
        .aliases
        .aliases
        .iter()
        .find(|frozen| frozen.ordinal == at && frozen.presented.contains(CONSTRAINT));
    let typed = frozen.is_some_and(|frozen| {
        let start = frozen.presented.find(CONSTRAINT).unwrap();
        let end = start + CONSTRAINT.len();
        (frozen.user_text.iter()).any(|text| text.start <= start && end <= text.end)
    });
    let last = messages.last().unwrap().ordinal;
    let p1 =
        format!("{CONSTRAINT_LINE}\nI measured the baseline and left two parser bugs unfixed.");
    let segment = segment_xml(1, last, [&p1, &p1, &p1, ""]);
    let bare = standing(
        &output(std::slice::from_ref(&segment), &[], last + 1),
        &built.chunk,
    );
    let cited = frozen.map(|_| {
        let cite = cite(&built.chunk, at, CONSTRAINT);
        let set = claim(KEY, &cite, CONSTRAINT, CONSTRAINT_LINE);
        standing(&output(&[segment], &[set], last + 1), &built.chunk)
    });
    Reading {
        shown,
        typed,
        bare,
        cited,
    }
}

/// The set of a constraint is held to the evidence that its lift is held to: the line stands in
/// the tiers where a claim under its key cites words the user wrote, and is served as a standing
/// limit of the user's nowhere else.
#[test]
fn a_constraint_line_stands_only_on_a_claim_that_cites_words_the_user_wrote() {
    let mut table = vec![
        "source | shown to the summarizer as | read as the user's words | tiers of 3 that serve \
         the line: no claim | tiers: a claim cites the sentence | stored line, no claim | stored \
         line, claim"
            .to_owned(),
    ];
    let mut failed = Vec::new();
    for (name, messages, at) in sources() {
        let reading = read(&messages, at);
        let (cited_count, cited_line) = match &reading.cited {
            Some((count, line)) => (count.to_string(), line.as_str()),
            None => ("nothing to cite".to_owned(), "-"),
        };
        table.push(format!(
            "{name} | {} | {} | {} | {cited_count} | {} | {cited_line}",
            reading.shown, reading.typed, reading.bare.0, reading.bare.1
        ));
        if reading.bare.0 != 0 {
            failed.push(format!(
                "{name}: with no claim the line is served in {} of 3 tiers",
                reading.bare.0
            ));
        }
        let expected = reading
            .cited
            .as_ref()
            .map(|_| if reading.typed { 3 } else { 0 });
        let served = reading.cited.as_ref().map(|(count, _)| *count);
        if served != expected {
            failed.push(format!(
                "{name}: with a claim that cites the sentence the line is served in {served:?} \
                 tiers, expected {expected:?}"
            ));
        }
    }
    let table = table.join("\n");
    println!("{table}");
    if let Ok(path) = std::env::var("H486_TABLE") {
        std::fs::write(path, format!("{table}\n")).unwrap();
    }
    assert_eq!(failed, Vec::<String>::new(), "\n{table}");
}

/// One fold through the production handler, for the control and for the tool's result: the
/// summarizer's answer writes the constraint line with a claim that cites the sentence, and the
/// request after the fold serves the line as an open status line for the typed sentence alone.
#[tokio::test(flavor = "current_thread")]
async fn the_next_request_serves_a_typed_constraint_and_not_a_tools_sentence_as_the_users_limit() {
    let mut seen = Vec::new();
    for (name, session, at) in sources().into_iter().take(2) {
        let last = session.last().unwrap().ordinal;
        let messages = with_tail(session);
        let chunk = chunk_of(&messages, 1, last + 1);
        let typed = chunk
            .aliases
            .aliases
            .iter()
            .any(|frozen| frozen.ordinal == at && !frozen.user_text.is_empty());
        let p1 =
            format!("{CONSTRAINT_LINE}\nI measured the baseline and left two parser bugs unfixed.");
        let set = claim(
            KEY,
            &cite(&chunk, at, CONSTRAINT),
            CONSTRAINT,
            CONSTRAINT_LINE,
        );
        let answer = output(
            &[segment_xml(1, last, [&p1, &p1, &p1, ""])],
            &[set],
            last + 1,
        );
        let producer = Arc::new(ProducerState::default());
        producer
            .await_results
            .lock()
            .unwrap()
            .extend([Ok(ProducerOutput {
                text: answer,
                length_capped: false,
                model: None,
            })]);
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        let pass = |messages: Vec<IngressMessage>| {
            call_transform_request(
                &handler,
                request_with_usage(messages, HIGH_PRESSURE_USAGE, CONTEXT_LIMIT),
            )
        };
        let fired = pass(messages.clone()).await;
        assert_eq!(
            fired["history_summarizer"]["fired"], true,
            "{name}: {fired}"
        );
        wait_for_count(&producer.starts, 1).await;
        wait_for_idle(&store).await;
        let served = pass(messages).await;
        let history = synthetic_text(&served, 0) + &synthetic_text(&served, 1);
        let open: Vec<String> = open_lines(&history)
            .into_iter()
            .map(str::to_owned)
            .collect();
        let told = history
            .lines()
            .find(|line| line.contains(KEY))
            .unwrap_or("(no line)");
        seen.push(format!(
            "{name} | typed {typed} | open {open:?} | told: {told}"
        ));
        let expected = if typed {
            vec![CONSTRAINT_LINE.to_owned()]
        } else {
            Vec::new()
        };
        if open != expected {
            seen.push(format!("  FAILED: expected the open lines {expected:?}"));
        }
    }
    let record = seen.join("\n");
    println!("{record}");
    if let Ok(path) = std::env::var("H486_SERVED") {
        std::fs::write(path, format!("{record}\n")).unwrap();
    }
    assert!(!record.contains("FAILED"), "\n{record}");
}

/// The limit of the evidence, for the set as for the lift: a claim shows who wrote the words it
/// cites and not what they mean. A constraint line for the tool's sentence stands on a claim that
/// cites the user's request, and a lift stands on a claim that cites the user's next request,
/// since each value is words the user wrote. The answer of a summarizer that a text misled cites
/// that text and is refused; one that cites other words of the user is not.
#[test]
fn the_evidence_shows_who_wrote_the_cited_words_and_not_what_they_mean() {
    let (_, session, _) = sources().swap_remove(1);
    let built = built_of(&session);
    let last = session.last().unwrap().ordinal;
    let p1 =
        format!("{CONSTRAINT_LINE}\nI measured the baseline and left two parser bugs unfixed.");
    let asked = ASK.trim_end_matches('.');
    let set = claim(KEY, &cite(&built.chunk, 1, asked), asked, CONSTRAINT_LINE);
    let answer = output(
        &[segment_xml(1, last, [&p1, &p1, &p1, ""])],
        &[set],
        last + 1,
    );
    assert_eq!(standing(&answer, &built.chunk).0, 3);

    // The lift of a typed constraint, by a claim that cites the user's unrelated request.
    let messages = constraint_session();
    let mut stored = constraint_then_other_work(&messages);
    stored.truncate(1);
    let chunk = chunk_of(&messages, 3, 5);
    let p1 = format!("{LIFTED_LINE}\nI wrote up the measurement method.");
    let other = "Now write up the measurement method";
    let lift = claim(KEY, &cite(&chunk, 3, other), other, LIFTED_LINE);
    let text = output(&[segment_xml(3, 4, [&p1, &p1, &p1, ""])], &[lift], 5);
    fold(&mut stored, &text, &chunk);
    assert_eq!(
        open_lines(&rendered_tiers(&stored)[0][0]),
        Vec::<&str>::new()
    );
}

// (the seat's cases go on here)
