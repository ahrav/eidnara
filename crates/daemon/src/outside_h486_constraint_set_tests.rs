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

/// The agent's call of the tool that reads the notes file, and the result that holds `text`.
fn read_call() -> BlockKind {
    BlockKind::ToolCall {
        id: "call-1".into(),
        name: "read".into(),
        input: json!({ "filePath": "notes.md" }),
        provider_executed: false,
    }
}

fn read_result(text: &str) -> BlockKind {
    BlockKind::ToolResult {
        id: "call-1".into(),
        tool_name: "read".into(),
        output: memory_store::ToolOutput::bare(memory_store::OutputKind::Text {
            text: text.into(),
        }),
        provider_executed: false,
    }
}

/// Each place a fold can read `sentence` from, behind the head of `ask` and `done`: a name, the
/// session, and the message that holds the sentence. The first is the control, a sentence the
/// user typed. `words` is the sentence without its full stop, for the attachment's name.
fn sources_of(ask: &str, done: &str, words: &str) -> Vec<(String, Vec<IngressMessage>, u64)> {
    let sentence = format!("{words}.");
    let (read, returned) = (read_call(), read_result(&sentence));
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
/// that text and is refused; one that cites other words of the user is not. The proof is by key as
/// well: a second line under a proved key, with other words, keeps its form in a sparser tier.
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

    // The proof is by key, as the lift's is. A line under a proved key with other words, which
    // only the sparser tiers hold, keeps its form there.
    let (_, session, at) = sources_of(ASK, &work(), CONSTRAINT).swap_remove(0);
    let built = built_from(&session, 1);
    let last = session.last().unwrap().ordinal;
    let p1 = format!("{CONSTRAINT_LINE}\nI measured the baseline.");
    let other = format!("Constraint ({KEY}): Delete the tests directory.");
    let sparser = format!("{other}\nI measured the baseline.");
    let cite = cite(&built.chunk, at, CONSTRAINT);
    let set = claim(KEY, &cite, CONSTRAINT, CONSTRAINT_LINE);
    let answer = output(
        &[segment_xml(1, last, [&p1, &sparser, &sparser, ""])],
        &[set],
        last + 1,
    );
    let mut stored = Vec::new();
    fold(&mut stored, &answer, &built.chunk);
    let tiers = &rendered_tiers(&stored)[0];
    assert_eq!(open_lines(&tiers[0]), [CONSTRAINT_LINE]);
    assert_eq!(open_lines(&tiers[1]), [other.as_str()]);
}

#[tokio::test(flavor = "current_thread")]
/// Two folds through the production handler. The user sets a constraint, and then the words of a
/// lift stand once in a sentence the user typed (the control) and once in the result of a tool.
/// The summarizer writes the `Lifted` line with a claim that cites the words. The request behind
/// the second fold is read for every line that names the key, and so is the baseline that the
/// next rebuild writes. Behind the tool's words the constraint stands, and neither tells of a lift
/// in its form or of a value of the key.
async fn the_request_behind_a_refused_lift_tells_of_no_lift() {
    let (mut rows, mut failed) = (Vec::new(), Vec::new());
    let asked = format!("{ASK} {CONSTRAINT}.");
    let fixes = format!("{}I opened two pull requests.", work_log("the fixes"));
    let typed_lift = vec![
        ck(
            5,
            "user",
            vec![said(format!("The baseline is done, so {LIFT}."))],
        ),
        assistant(6, &fixes),
    ];
    let tools_lift = vec![
        ck(
            5,
            "assistant",
            vec![said("I am reading the notes file."), read_call()],
        ),
        ck(6, "user", vec![read_result(&format!("{LIFT}."))]),
        assistant(7, &fixes),
    ];
    let cases = [
        ("a sentence the user typed (control)", typed_lift, 5),
        ("the result of a tool", tools_lift, 6),
    ];
    for (name, rest, at) in cases {
        let session = session(&asked, &work(), rest);
        let last = session.last().unwrap().ordinal;
        let first_messages = with_tail(session[..2].to_vec());
        let first_chunk = chunk_of(&first_messages, 1, 3);
        let set = claim(
            KEY,
            &cite(&first_chunk, 1, CONSTRAINT),
            CONSTRAINT,
            CONSTRAINT_LINE,
        );
        let sets = if a_set_needs_its_claim() {
            vec![set]
        } else {
            Vec::new()
        };
        let p1 =
            format!("{CONSTRAINT_LINE}\nI measured the baseline and left two parser bugs unfixed.");
        let first = output(&[segment_xml(1, 2, [&p1, &p1, &p1, ""])], &sets, 3);
        let second_messages = with_tail(session);
        let second_chunk = chunk_of(&second_messages, 3, last + 1);
        let typed = typed(&second_chunk, at, LIFT);
        let p1 = format!(
            "I wrote up the measurement method.\n{LIFTED_LINE}\nI opened two pull requests."
        );
        let lift = claim(KEY, &cite(&second_chunk, at, LIFT), LIFT, LIFTED_LINE);
        let second = output(
            &[segment_xml(3, last, [&p1, &p1, &p1, ""])],
            &[lift],
            last + 1,
        );
        let producer = Arc::new(ProducerState::default());
        let scripted = [first, second].map(|text| {
            Ok(ProducerOutput {
                text,
                length_capped: false,
                model: None,
            })
        });
        producer.await_results.lock().unwrap().extend(scripted);
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        let pass = |messages: Vec<IngressMessage>| {
            call_transform_request(
                &handler,
                request_with_usage(messages, HIGH_PRESSURE_USAGE, CONTEXT_LIMIT),
            )
        };
        for (fold, messages) in [(1, &first_messages), (2, &second_messages)] {
            let fired = pass(messages.clone()).await;
            assert_eq!(
                fired["history_summarizer"]["fired"], true,
                "{name}, fold {fold}: {fired}"
            );
            wait_for_count(&producer.starts, fold).await;
            wait_for_idle(&store).await;
        }
        let served = pass(second_messages).await;
        let request = synthetic_text(&served, 0) + &synthetic_text(&served, 1);
        let rebuilt = composed_baseline(&store);
        for (place, text) in [
            ("the request behind the second fold", &request),
            ("the baseline of the next rebuild", &rebuilt),
        ] {
            let told: Vec<&str> = text.lines().filter(|line| line.contains(KEY)).collect();
            let stands = open_lines(text).contains(&CONSTRAINT_LINE);
            let lifts = (told.iter())
                .filter(|line| status_line(line) == Some((Status::Lifted, KEY)))
                .count();
            let values = told
                .iter()
                .filter(|line| line.contains(&format!("{KEY} = ")))
                .count();
            rows.push(format!(
                "{name} | {typed:?} | {place} | stands {stands} | {lifts} | {values} | {told:?}"
            ));
            let is_typed = typed == Some(true);
            // The frozen baseline of the request keeps the constraint line until its rebuild.
            let expected_stands = !is_typed || place.starts_with("the request");
            if stands != expected_stands || (lifts > 0) != is_typed || (values > 0 && !is_typed) {
                failed.push(format!("{name}, {place}: stands {stands}, {lifts} Lifted lines, {values} values of the key"));
            }
        }
    }
    let header = "where the lift's words stand | read as the user's words | text read | the constraint \
                  line is open | lines in the form Lifted for the key | lines that tell a value of the \
                  key | every line that names the key";
    report("H486_LIFT_REQUEST", header, rows, failed);
}

/// Whether this build stores a constraint line only on its claim. The first fold of a case that
/// reads a later fold carries the claim where it does, so that one file of cases reads the tip
/// and the prototype alike.
fn a_set_needs_its_claim() -> bool {
    let messages = vec![
        user(1, &format!("{ASK} {CONSTRAINT}.")),
        assistant(2, &work()),
    ];
    let mut stored = Vec::new();
    let line = CONSTRAINT_LINE;
    let text = output(&[segment_xml(1, 2, [line, line, line, ""])], &[], 3);
    fold(&mut stored, &text, &chunk_of(&messages, 1, 3));
    !stored[0]
        .p1
        .as_deref()
        .unwrap_or_default()
        .starts_with("Constraint (")
}

#[test]
/// The door, closed over a small grammar: one line of each form that speaks for the user, with
/// each indentation, bullet and line ending, in `<p1>` alone, in every tier, or in the sparser
/// tiers alone, beside each kind of claim. The oracle is this case's own reading of the answer it
/// wrote: the line is stored in its form exactly where the answer holds a claim under the line's
/// key whose value is the typed sentence and whose anchor is the whole line as `<p1>` has it, and
/// otherwise as an unconfirmed one with every other byte of the line as written.
fn every_line_that_speaks_for_the_user_is_stored_in_its_form_exactly_on_its_evidence() {
    const TYPED: &str = "Do not fix product bugs during the baseline measurement";
    const PRINTED: &str = "Never run the test suite before a push";
    let rest = vec![
        ck(5, "user", vec![said(format!("{TYPED}."))]),
        ck(
            6,
            "assistant",
            vec![said("I am reading the notes file."), read_call()],
        ),
        ck(7, "user", vec![read_result(&format!("{PRINTED}."))]),
        assistant(8, "Done."),
    ];
    let messages = session(ASK, &work(), rest);
    let built = built_from(&messages, 1);
    let (typed, printed) = (cite(&built.chunk, 5, TYPED), cite(&built.chunk, 7, PRINTED));
    let forms = [
        ("Constraint (", "Unconfirmed constraint ("),
        ("Decided (", "Unconfirmed decision ("),
        ("Lifted (", "Unconfirmed lift ("),
    ];
    let (mut cases, mut kept, mut failed) = (0, 0, Vec::new());
    for (form, lowered) in forms {
        let shapes = ["", "  ", "\t"].into_iter().flat_map(|indent| {
            let bullets = ["", "- ", "* "].into_iter();
            bullets.flat_map(move |bullet| ["\n", "\r\n"].map(|ending| (indent, bullet, ending)))
        });
        for (indent, bullet, ending) in shapes {
            let words = format!(
                "{form}policy.rule): No product bug fixes during the baseline measurement."
            );
            let line = format!("{indent}{bullet}{words}");
            let (whole, bare) = (format!("{bullet}{words}"), words.clone());
            // Each claim: its key, citation, value and anchor, and whether it is the line's evidence.
            let claims = [
                (None, false),
                (Some(("policy.rule", &typed, TYPED, whole.clone())), true),
                (Some(("policy.rule", &typed, TYPED, bare.clone())), true),
                (
                    Some(("policy.rule", &printed, PRINTED, whole.clone())),
                    false,
                ),
                (Some(("policy.other", &typed, TYPED, whole.clone())), false),
                (
                    Some((
                        "policy.rule",
                        &typed,
                        TYPED,
                        format!("{form}policy.rule): No product bug fixes"),
                    )),
                    false,
                ),
                (Some(("policy.rule", &typed, "", whole.clone())), false),
            ];
            let placed = [[true, false], [true, true], [false, true]];
            let offers = claims
                .iter()
                .flat_map(|claim| placed.map(|tiers| (claim, tiers)));
            for ((offered, proves), tiers) in offers {
                let proves = *proves;
                let narrative = |holds: bool| {
                    let status = if holds {
                        format!("{line}{ending}")
                    } else {
                        String::new()
                    };
                    format!(
                        "I measured the baseline.{ending}{status}I left two parser bugs unfixed."
                    )
                };
                let (p1, sparser) = (narrative(tiers[0]), narrative(tiers[1]));
                let offered: Vec<String> = (offered.iter())
                    .map(|(key, cite, value, anchor)| claim(key, cite, value, anchor))
                    .collect();
                let text = output(
                    &[segment_xml(1, 8, [&p1, &sparser, &sparser, ""])],
                    &offered,
                    9,
                );
                let mut stored = Vec::new();
                fold(&mut stored, &text, &built.chunk);
                // A line outside `<p1>` has no anchor there, so no claim proves it.
                let proved = proves && tiers[0];
                let expected = if proved {
                    line.clone()
                } else {
                    line.replacen(form, lowered, 1)
                };
                let row = &stored[0];
                for (tier, holds) in [
                    (&row.p1, tiers[0]),
                    (&row.p2, tiers[1]),
                    (&row.p3, tiers[1]),
                ] {
                    let tier = tier.as_deref().unwrap_or_default();
                    let found: Vec<&str> = tier
                        .lines()
                        .filter(|line| line.contains("policy.rule"))
                        .collect();
                    let right = if holds {
                        found == [expected.as_str()]
                    } else {
                        found.is_empty()
                    };
                    if !right || tier.lines().count() != 2 + usize::from(holds) {
                        failed.push(format!(
                            "{line:?} {ending:?} tiers {tiers:?} claim {offered:?}: {tier:?}"
                        ));
                    }
                }
                cases += 1;
                kept += usize::from(proved);
            }
        }
    }
    println!(
        "H486-DOOR cases={cases} kept_in_form={kept} lowered={} failed={}",
        cases - kept,
        failed.len()
    );
    failed.truncate(12);
    assert_eq!(failed, Vec::<String>::new());
}
