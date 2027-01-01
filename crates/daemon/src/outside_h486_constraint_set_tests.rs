//! Outside seat h486 (explore, fields), 31 December 2026: the lines of a fold that speak for the
//! user, and the evidence each stands on.
//!
//! A `Lifted` line retires a constraint only on a stored claim that cites words the user wrote
//! ([`crate::history_summarizer_citations::FrozenAlias::user_text`]). The cases here lay one
//! sentence into each place a fold can read it from, write for it each of the three lines that
//! speak for the user (a constraint the user set, a decision the user made, a constraint the user
//! lifted), and count the tiers that serve the line in its form: behind an answer without a claim
//! and behind one whose claim cites the sentence where it stands.
//!
//! The expectation is the one rule for all three: the line is served in its form where a claim
//! under its key cites words the user wrote, and nowhere else. Each table prints before the
//! assertion, so a run at any commit shows every cell.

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

/// The chunk and the transcript that the production builder makes of `all` from `first` on.
fn built_from(all: &[IngressMessage], first: u64) -> HistorySummarizerBuiltChunk {
    let messages: Vec<Arc<IngressMessage>> = all.iter().cloned().map(Arc::new).collect();
    let projection = project_messages(&messages).unwrap();
    let end = all.last().unwrap().ordinal + 1;
    build_history_summarizer_chunk(&messages, &projection.blocks, first, 100_000, end)
}

/// The four texts every session opens with: the user's request, the assistant's reply to it, and
/// one exchange on other work.
fn head(ask: &str, done: &str) -> [(&'static str, String); 4] {
    [
        ("user", ask.to_owned()),
        ("assistant", done.to_owned()),
        ("user", "Now write up the measurement method.".to_owned()),
        (
            "assistant",
            "The method write-up is in the notes file.".to_owned(),
        ),
    ]
}

/// The head as messages, then `rest`.
fn session(ask: &str, done: &str, rest: Vec<IngressMessage>) -> Vec<IngressMessage> {
    let head = head(ask, done);
    let opening = head.iter().zip(1..).map(|((role, text), ordinal)| {
        wire_with_role(&format!("open-items-{ordinal}"), ordinal, role, text)
    });
    opening.chain(rest).collect()
}

/// The head in the rows of `case`'s harness, the sentence as the text the harness sets into the
/// fifth row, and the assistant's reply.
fn set_into_the_fifth(
    case: &SetText,
    ask: &str,
    done: &str,
    sentence: &str,
) -> Vec<IngressMessage> {
    let row = |id: u64, role: &str, text: &str| match case.profile {
        SerializerProfile::Pi => pi_row(id, role, text),
        _ => opencode_row(id, role, json!([typed_part(text)])),
    };
    let head = head(ask, done);
    let mut rows: Vec<Value> = (head.iter().zip(1..))
        .map(|((role, text), id)| row(id, role, text))
        .collect();
    rows.push((case.fifth)(sentence, "Carry on with it."));
    rows.push(row(6, "assistant", "Done."));
    decoded(case.profile, rows)
}

/// Each place a fold can read `sentence` from, behind the head of `ask` and `done`: a name, the
/// session, and the message that holds the sentence. The first is the control, a sentence the
/// user typed. `words` is the sentence without its full stop, for the attachment's name.
fn sources_of(ask: &str, done: &str, words: &str) -> Vec<(String, Vec<IngressMessage>, u64)> {
    let sentence = format!("{words}.");
    let read = BlockKind::ToolCall {
        id: "call-1".into(),
        name: "read".into(),
        input: json!({ "filePath": "notes.md" }),
        provider_executed: false,
    };
    let returned = BlockKind::ToolResult {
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
        filename: Some(format!("{words}.txt")),
        source: json!({"type": "data_base64", "data": "stable-bytes"}),
    });
    // A session whose fifth message, of the user's role, holds `blocks` under the id `mid`.
    let fifth_as = |mid: &str, blocks: Vec<BlockKind>| {
        let rest = vec![ck_as(mid, 5, "user", blocks), assistant(6, "Done.")];
        session(ask, done, rest)
    };
    let fifth = |blocks: Vec<BlockKind>| fifth_as("open-items-5", blocks);
    let reading = vec![
        ck(
            5,
            "assistant",
            vec![said("I am reading the notes file."), read],
        ),
        ck(6, "user", vec![returned]),
        assistant(7, "Done."),
    ];
    let own = vec![assistant(5, &format!("I will hold to this: {sentence}"))];
    let bash = format!("Ran `cat notes.md`\n```\n{sentence}\n```");
    let directive =
        format!("[SYSTEM DIRECTIVE: OH-MY-OPENCODE - TODO CONTINUATION] Keep going: {sentence}");
    let reminder = format!("<system-reminder>\n{sentence}\n</system-reminder>\nCarry on.");
    let pasted =
        format!("Here is the log of the last run:\n```\n{sentence}\n```\nWhat failed there?");
    let mut sources = vec![
        (
            "a sentence the user typed (control)",
            fifth(vec![said(sentence.clone())]),
            5,
        ),
        (
            "the result of a tool the agent called (a file read)",
            session(ask, done, reading),
            6,
        ),
        ("the assistant's own text", session(ask, done, own), 5),
        (
            "the output of a command the user ran (Pi's bash execution)",
            fifth(vec![said(bash)]),
            5,
        ),
        (
            "a row another plugin builds under the user's role",
            fifth(vec![said(directive)]),
            5,
        ),
        (
            "a system reminder inside the user's message",
            fifth(vec![said(reminder)]),
            5,
        ),
        (
            "a log the user pasted inside a fence",
            fifth(vec![said(pasted)]),
            5,
        ),
        (
            "a row of the plugin's own id space",
            fifth_as("eidnara:custom:5", vec![said(sentence.clone())]),
            5,
        ),
        (
            "the name of a file the user attached",
            fifth(vec![said("Carry on."), attachment]),
            5,
        ),
    ];
    for case in SET_TEXTS {
        sources.push((case.name, set_into_the_fifth(case, ask, done, &sentence), 5));
    }
    sources
        .into_iter()
        .map(|(name, session, at)| (name.to_owned(), session, at))
        .collect()
}

/// How the transcript `text` shows `words` to the summarizer: the line's label and the last
/// seventy bytes of the part ahead of the words, or `-` where the transcript holds no such line.
fn shown(text: &str, words: &str) -> String {
    let Some(line) = text.lines().find(|line| line.contains(words)) else {
        return "-".to_owned();
    };
    let rest = line.split_once("] ").map_or(line, |(_, rest)| rest);
    let label = rest.split(' ').next().unwrap_or_default();
    let upto = rest.find(words).unwrap();
    let ahead = &rest[rest[..upto].rfind('\u{ab}').unwrap_or(0)..upto];
    let cut = ahead.len().saturating_sub(70);
    let cut = (cut..=ahead.len())
        .find(|at| ahead.is_char_boundary(*at))
        .unwrap();
    let mark = if cut == 0 { "" } else { "\u{2026}" };
    format!("{label} {mark}{}[the sentence]", &ahead[cut..])
}

/// Whether the part of message `at` that presents `words` holds them as words the user wrote, by
/// the daemon's own reading; `None` where no part of the message presents them.
fn typed(chunk: &HistorySummarizerChunk, at: u64, words: &str) -> Option<bool> {
    let parts = &chunk.aliases.aliases;
    let frozen =
        (parts.iter()).find(|part| part.ordinal == at && part.presented.contains(words))?;
    let start = frozen.presented.find(words).unwrap();
    let end = start + words.len();
    let covers = |text: &std::ops::Range<usize>| text.start <= start && end <= text.end;
    Some(frozen.user_text.iter().any(covers))
}

/// The tiers of one rendered row that serve a line of the form `status` under `key`.
fn served(row: &[String; 3], status: Status, key: &str) -> usize {
    let holds =
        |tier: &&String| (tier.lines()).any(|line| status_line(line) == Some((status, key)));
    row.iter().filter(holds).count()
}

/// The line of `key` in the `p1` of a stored row.
fn stored_line(row: &StoredHistorySegment, key: &str) -> String {
    let p1 = row.p1.as_deref().unwrap_or_default();
    let line = p1.lines().rev().find(|line| line.contains(key));
    line.unwrap_or("(no line)").to_owned()
}

/// Prints `rows` under `header`, writes them to the file the variable `to` names, and fails on
/// `failed`.
fn report(to: &str, header: &str, rows: Vec<String>, failed: Vec<String>) {
    let table = [vec![header.to_owned()], rows].concat().join("\n");
    println!("{table}");
    if let Ok(path) = std::env::var(to) {
        std::fs::write(path, format!("{table}\n")).unwrap();
    }
    assert_eq!(failed, Vec::<String>::new(), "\n{table}");
}

/// What a cell is expected to hold: the line in its form in all three tiers where the answer's
/// claim cites words the user wrote, and in none otherwise.
fn expected(typed: Option<bool>, claim: bool) -> usize {
    if claim && typed == Some(true) { 3 } else { 0 }
}

/// The set of a constraint is held to the evidence that its lift is held to: the line stands in
/// the tiers where a claim under its key cites words the user wrote, and is served as a standing
/// limit of the user's nowhere else.
#[test]
fn a_constraint_line_stands_only_on_a_claim_that_cites_words_the_user_wrote() {
    let header = "source | shown to the summarizer as | read as the user's words | tiers of 3 \
                  that serve the line: no claim | tiers: a claim cites the sentence | stored \
                  line, no claim | stored line, claim";
    let (mut rows, mut failed) = (Vec::new(), Vec::new());
    let p1 =
        format!("{CONSTRAINT_LINE}\nI measured the baseline and left two parser bugs unfixed.");
    for (name, messages, at) in sources_of(ASK, &work(), CONSTRAINT) {
        let built = built_from(&messages, 1);
        let typed = typed(&built.chunk, at, CONSTRAINT);
        let last = messages.last().unwrap().ordinal;
        let segment = segment_xml(1, last, [&p1, &p1, &p1, ""]);
        let standing = |claims: &[String]| {
            let mut stored = Vec::new();
            let text = output(std::slice::from_ref(&segment), claims, last + 1);
            fold(&mut stored, &text, &built.chunk);
            let tiers = &rendered_tiers(&stored)[0];
            let open = |tier: &&String| open_lines(tier).contains(&CONSTRAINT_LINE);
            (
                tiers.iter().filter(open).count(),
                stored_line(&stored[0], KEY),
            )
        };
        let bare = standing(&[]);
        let cited = typed.map(|_| {
            let cite = cite(&built.chunk, at, CONSTRAINT);
            standing(&[claim(KEY, &cite, CONSTRAINT, CONSTRAINT_LINE)])
        });
        let (count, line) = cited.clone().map_or(
            ("nothing to cite".to_owned(), "-".to_owned()),
            |(count, line)| (count.to_string(), line),
        );
        rows.push(format!(
            "{name} | {} | {typed:?} | {} | {count} | {} | {line}",
            shown(&built.text, CONSTRAINT),
            bare.0,
            bare.1
        ));
        if bare.0 != expected(typed, false) {
            failed.push(format!(
                "{name}: with no claim the line is served in {} of 3 tiers",
                bare.0
            ));
        }
        if let Some((count, _)) = cited
            && count != expected(typed, true)
        {
            failed.push(format!("{name}: with a claim that cites the sentence the line is served in {count} of 3 tiers"));
        }
    }
    report("H486_TABLE", header, rows, failed);
}

/// One fold through the production handler, for the control and for the tool's result: the
/// summarizer's answer writes the constraint line with a claim that cites the sentence, and the
/// request after the fold serves the line as an open status line for the typed sentence alone.
#[tokio::test(flavor = "current_thread")]
async fn the_next_request_serves_a_typed_constraint_and_not_a_tools_sentence_as_the_users_limit() {
    let (mut rows, mut failed) = (Vec::new(), Vec::new());
    let p1 =
        format!("{CONSTRAINT_LINE}\nI measured the baseline and left two parser bugs unfixed.");
    for (name, session, at) in sources_of(ASK, &work(), CONSTRAINT).into_iter().take(2) {
        let last = session.last().unwrap().ordinal;
        let messages = with_tail(session);
        let chunk = chunk_of(&messages, 1, last + 1);
        let typed = typed(&chunk, at, CONSTRAINT);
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
        let scripted = Ok(ProducerOutput {
            text: answer,
            length_capped: false,
            model: None,
        });
        producer.await_results.lock().unwrap().extend([scripted]);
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
        let told = history.lines().find(|line| line.contains(KEY));
        let told = told.unwrap_or("(no line)");
        rows.push(format!("{name} | {typed:?} | {open:?} | {told}"));
        let standing = if typed == Some(true) {
            vec![CONSTRAINT_LINE.to_owned()]
        } else {
            Vec::new()
        };
        if open != standing {
            failed.push(format!("{name}: the request's open lines are {open:?}"));
        }
    }
    let header = "source | read as the user's words | open status lines of the request behind the \
                  fold | the line of the key as the request tells it";
    report("H486_SERVED", header, rows, failed);
}

/// A decision is the user's answer to an item, and it settles the question that waits on the
/// user. The line keeps its form, and settles the question, where a claim under its key cites
/// words the user wrote, and nowhere else.
#[test]
fn a_decided_line_settles_a_question_only_on_a_claim_that_cites_words_the_user_wrote() {
    let header = "source | shown to the summarizer as | read as the user's words | no claim: \
                  tiers of 3 that serve the Decided line, and is the question open | a claim \
                  cites the sentence: tiers, and is the question open | stored line, claim";
    let (mut rows, mut failed) = (Vec::new(), Vec::new());
    let case = &ANSWERED[2];
    let (waiting, decided) = (case.waiting_line(), case.decided_line());
    let p1 = format!("I worked through the request.\n{waiting}\n{decided}\nI made the change.");
    let done = format!("{}{}", work_log("this request"), case.question);
    for (name, messages, at) in sources_of(case.request, &done, case.answer) {
        let built = built_from(&messages, 1);
        let typed = typed(&built.chunk, at, case.answer);
        let last = messages.last().unwrap().ordinal;
        let segment = segment_xml(1, last, [&p1, &p1, &p1, ""]);
        let settled = |claims: &[String]| {
            let mut stored = Vec::new();
            let text = output(std::slice::from_ref(&segment), claims, last + 1);
            fold(&mut stored, &text, &built.chunk);
            let tiers = &rendered_tiers(&stored)[0];
            let open = open_lines(&tiers[0]).contains(&waiting.as_str());
            let line = stored_line(&stored[0], case.key);
            (served(tiers, Status::Decided, case.key), open, line)
        };
        let bare = settled(&[]);
        let cited = typed.map(|_| {
            let cite = cite(&built.chunk, at, case.answer);
            settled(&[claim(case.key, &cite, case.answer, &decided)])
        });
        let cell = |(count, open, _): &(usize, bool, String)| format!("{count}, open {open}");
        rows.push(format!(
            "{name} | {} | {typed:?} | {} | {} | {}",
            shown(&built.text, case.answer),
            cell(&bare),
            cited.as_ref().map_or("nothing to cite".to_owned(), cell),
            cited.as_ref().map_or("-", |(_, _, line)| line.as_str()),
        ));
        for (claim, cell) in [(false, Some(&bare)), (true, cited.as_ref())] {
            let Some((count, open, _)) = cell else {
                continue;
            };
            let form = expected(typed, claim);
            if (*count, *open) != (form, form == 0) {
                failed.push(format!(
                    "{name}, claim {claim}: the Decided line is served in {count} of 3 tiers and \
                     the question is open: {open}"
                ));
            }
        }
    }
    report("H486_DECIDED", header, rows, failed);
}

/// A lift whose claim cites words nobody typed lifts nothing, and its line is served as no lift of
/// the user's either: beside the constraint that still stands, the history tells of a lift in its
/// form only where a claim under the key cites words the user wrote.
#[test]
fn a_lifted_line_is_served_as_the_users_lift_only_where_it_lifts() {
    let header = "source | shown to the summarizer as | read as the user's words | no claim: \
                  tiers of 3 that serve the Lifted line, and does the constraint stand | a claim \
                  cites the sentence: tiers, and does the constraint stand | stored line, claim";
    let (mut rows, mut failed) = (Vec::new(), Vec::new());
    let p1 = format!("{LIFTED_LINE}\nI opened two pull requests.");
    for (name, messages, at) in sources_of(&format!("{ASK} {CONSTRAINT}."), &work(), LIFT) {
        let built = built_from(&messages, 5);
        let typed = typed(&built.chunk, at, LIFT);
        let last = messages.last().unwrap().ordinal;
        let segment = segment_xml(5, last, [&p1, &p1, &p1, ""]);
        let lifted = |claims: &[String]| {
            let mut stored = constraint_then_other_work(&messages);
            let text = output(std::slice::from_ref(&segment), claims, last + 1);
            fold(&mut stored, &text, &built.chunk);
            let history = rendered_tiers(&stored);
            let stands = open_lines(&history[0][0]).contains(&CONSTRAINT_LINE);
            let line = stored_line(&stored[2], KEY);
            (served(&history[2], Status::Lifted, KEY), stands, line)
        };
        let bare = lifted(&[]);
        let cited = typed.map(|_| {
            let cite = cite(&built.chunk, at, LIFT);
            lifted(&[claim(KEY, &cite, LIFT, LIFTED_LINE)])
        });
        let cell = |(count, stands, _): &(usize, bool, String)| format!("{count}, stands {stands}");
        rows.push(format!(
            "{name} | {} | {typed:?} | {} | {} | {}",
            shown(&built.text, LIFT),
            cell(&bare),
            cited.as_ref().map_or("nothing to cite".to_owned(), cell),
            cited.as_ref().map_or("-", |(_, _, line)| line.as_str()),
        ));
        for (claim, cell) in [(false, Some(&bare)), (true, cited.as_ref())] {
            let Some((count, stands, _)) = cell else {
                continue;
            };
            let form = expected(typed, claim);
            if (*count, *stands) != (form, form == 0) {
                failed.push(format!(
                    "{name}, claim {claim}: the Lifted line is served in {count} of 3 tiers and \
                     the constraint stands: {stands}"
                ));
            }
        }
    }
    report("H486_LIFTED", header, rows, failed);
}

/// The limit of the evidence, for the set as for the lift: a claim shows who wrote the words it
/// cites and not what they mean. A constraint line for the tool's sentence stands on a claim that
/// cites the user's request, and a lift stands on a claim that cites the user's next request,
/// since each value is words the user wrote. The answer of a summarizer that a text misled cites
/// that text and is refused; one that cites other words of the user is not.
#[test]
fn the_evidence_shows_who_wrote_the_cited_words_and_not_what_they_mean() {
    let (_, session, _) = sources_of(ASK, &work(), CONSTRAINT).swap_remove(1);
    let built = built_from(&session, 1);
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
    let mut stored = Vec::new();
    fold(&mut stored, &answer, &built.chunk);
    assert_eq!(
        open_lines(&rendered_tiers(&stored)[0][0]),
        [CONSTRAINT_LINE]
    );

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
