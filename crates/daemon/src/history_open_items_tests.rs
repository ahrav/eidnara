//! Fold-level tests for open items: a question pending after one fold leaves the rendered history
//! once a later fold holds the user's answer or passes over it, and a constraint stands, with what
//! the user said beside it once a later fold stores the claim of its lift.
//!
//! The fixtures follow the shape of real sessions in which a compaction summary kept a "waiting
//! on the user" line after the user had answered: a scope confirmation, a wait on merges the user
//! then reported done, a choice between two values, a go-ahead on a numbered list, and a constraint
//! the user later lifted. The deterministic tests script the summarizer's answers through the
//! production validator and renderer. The live test sends such a session to a real summarizer
//! model.

use super::*;
use context_core::redaction::redact_durable_text;

use crate::decay_render::{render_history_segment_at_tier, render_rows};
use crate::history_open_items::{Status, status_line};
use crate::history_summarizer_chunk::build_history_summarizer_chunk;
use crate::history_summarizer_citations::{ClaimsOutcome, ExtractionFailure};
use crate::history_summarizer_validate::{
    HistorySummarizerChunk, ValidateOptions, ValidatedHistorySegment,
    validate_history_summarizer_output,
};
use crate::wire::project_messages;

const HIGH_PRESSURE_USAGE: u64 = 49_000;
const CONTEXT_LIMIT: u64 = 50_000;

fn user(ordinal: u64, text: &str) -> IngressMessage {
    wire_with_role(&format!("open-items-{ordinal}"), ordinal, "user", text)
}

fn assistant(ordinal: u64, text: &str) -> IngressMessage {
    wire_with_role(&format!("open-items-{ordinal}"), ordinal, "assistant", text)
}

/// The work report supplies enough text to meet the fold trigger's minimum span.
fn work_log(subject: &str) -> String {
    ["build", "test", "changelog", "version bump", "tag", "publish", "announce"]
        .iter()
        .enumerate()
        .map(|(step, action)| {
            format!(
                "Step {}: I checked the {action} step for {subject} against each package's scripts, \
                 noted which commands differ between packages, and recorded the order they run in.\n",
                step + 1
            )
        })
        .collect()
}

/// The chunk the production builder makes of the messages `first..end_exclusive`.
fn chunk_of(all: &[IngressMessage], first: u64, end_exclusive: u64) -> HistorySummarizerChunk {
    let messages: Vec<Arc<IngressMessage>> = all.iter().cloned().map(Arc::new).collect();
    let projection = project_messages(&messages).unwrap();
    build_history_summarizer_chunk(&messages, &projection.blocks, first, 100_000, end_exclusive)
        .chunk
}

/// A `[sN:start-end]` citation of `words` inside the presented part of message `ordinal`.
fn cite(chunk: &HistorySummarizerChunk, ordinal: u64, words: &str) -> String {
    let frozen = chunk
        .aliases
        .aliases
        .iter()
        .find(|frozen| frozen.ordinal == ordinal && frozen.presented.contains(words))
        .unwrap_or_else(|| panic!("message {ordinal} presents {words:?}"));
    let start = frozen.presented.find(words).unwrap();
    format!("[{}:{}-{}]", frozen.alias, start, start + words.len())
}

fn claim(key: &str, cite: &str, value: &str, anchor: &str) -> String {
    format!(
        "<claim><key>{key}</key><cite>{cite}</cite><value>{value}</value><anchor>{anchor}</anchor></claim>"
    )
}

/// One `<history_segment>` element over `start..=end`.
fn segment_xml(start: u64, end: u64, tiers: [&str; 4]) -> String {
    let [p1, p2, p3, p4] = tiers;
    format!(
        r#"<history_segment start="{start}" end="{end}" title="Work {start}-{end}" episode_type="feature" importance="50"><p1>{p1}</p1><p2>{p2}</p2><p3>{p3}</p3><p4>{p4}</p4></history_segment>"#
    )
}

/// One summarizer answer holding `segments` and `claims`; `next` is the first unprocessed message.
fn output(segments: &[String], claims: &[String], next: u64) -> String {
    format!(
        "<output><history_segments>{}</history_segments><claims>{}</claims><meta><unprocessed_from>{next}</unprocessed_from></meta></output>",
        segments.concat(),
        claims.concat(),
    )
}

/// The rows the production validator makes of `text` for `chunk`, as the store holds them, after
/// the rows `stored` already holds.
fn fold(
    stored: &mut Vec<StoredHistorySegment>,
    text: &str,
    chunk: &HistorySummarizerChunk,
) -> Vec<ValidatedHistorySegment> {
    let options = ValidateOptions {
        sequence_offset: stored.len() as u64 + 1,
        force_keep_last_history_segment: true,
        ..ValidateOptions::default()
    };
    let validated = validate_history_summarizer_output(text, chunk, &[], options).unwrap();
    stored.extend(validated.history_segments.iter().map(|segment| {
        crate::history_summarizer::to_stored_history_segment(segment, 0, &BTreeMap::new())
    }));
    validated.history_segments
}

/// Every row of `stored` rendered at each of the tiers one to three, as the history shows a row
/// while it is recent, consolidated, or old.
fn rendered_tiers(stored: &[StoredHistorySegment]) -> Vec<[String; 3]> {
    render_rows(stored, false)
        .iter()
        .map(|row| [1, 2, 3].map(|tier| render_history_segment_at_tier(row, tier)))
        .collect()
}

/// The open status lines in `text`.
fn open_lines(text: &str) -> Vec<&str> {
    text.lines()
        .filter(|line| status_line(line).is_some_and(|(status, _)| status.is_open()))
        .collect()
}

/// One real-session shape: the assistant's closing question, the user's reply, and the status
/// lines a summarizer writes for them.
struct Answered {
    key: &'static str,
    request: &'static str,
    question: &'static str,
    answer: &'static str,
    decision: &'static str,
}

const ANSWERED: [Answered; 4] = [
    // The user confirms the scope the assistant asked about.
    Answered {
        key: "migration.remaining-scope",
        request: "Carry the storage migration through its remaining steps.",
        question: "Should I continue with the remaining migration steps in that order?",
        answer: "confirm, continue with the goal",
        decision: "The user confirmed the scope: continue with the remaining steps in order.",
    },
    // The assistant waits on an event the user then reports.
    Answered {
        key: "stack.rebase-after-merge",
        request: "Get the stacked changes ready to land.",
        question: "Tell me when the two open pull requests have merged and I will rebase the rest.",
        answer: "All pull requests are merged now",
        decision: "The user reported both pull requests merged; the rebase can go ahead.",
    },
    // The user picks one of two values.
    Answered {
        key: "poller.interval-seconds",
        request: "Tune the status poller.",
        question: "Should the poller interval stay at 60 seconds or drop to 30?",
        answer: "keep the poller on 60 then",
        decision: "The user kept the poller interval at 60 seconds.",
    },
    // The user gives the go-ahead on a numbered list.
    Answered {
        key: "review.recommended-fixes",
        request: "Review the parser module and list what to fix.",
        question: "Do you want me to apply the five recommended fixes?",
        answer: "apply items 1 to 5",
        decision: "The user asked for items 1 to 5 to be applied.",
    },
];

impl Answered {
    fn waiting_line(&self) -> String {
        format!("Waiting on user ({}): {}", self.key, self.question)
    }

    fn decided_line(&self) -> String {
        format!("Decided ({}): {}", self.key, self.decision)
    }

    /// The span that ends on the assistant's question.
    fn asking(&self) -> Vec<IngressMessage> {
        vec![
            user(1, self.request),
            assistant(2, &format!("{}{}", work_log("this request"), self.question)),
        ]
    }

    /// The asking span, then the user's reply and the assistant's follow-up.
    fn answered(&self) -> Vec<IngressMessage> {
        let mut messages = self.asking();
        messages.push(user(3, &format!("{}.", self.answer)));
        messages.push(assistant(4, "Done as you said; the change is in place."));
        messages
    }

    /// The first fold's answer: the question is open at the end of its span.
    fn first_output(&self) -> String {
        let p1 = format!("I worked through the request.\n{}", self.waiting_line());
        output(
            &[segment_xml(1, 2, [&p1, &p1, "Worked on it.", ""])],
            &[],
            3,
        )
    }
}

#[test]
fn a_question_pending_after_one_fold_leaves_once_the_next_fold_holds_the_answer() {
    for case in ANSWERED {
        let messages = case.answered();
        let mut stored = Vec::new();
        fold(
            &mut stored,
            &case.first_output(),
            &chunk_of(&messages, 1, 3),
        );

        // The question is open after the first fold, in the tiers a recent row renders.
        let after_first = rendered_tiers(&stored);
        assert_eq!(open_lines(&after_first[0][0]), [case.waiting_line()]);
        assert_eq!(open_lines(&after_first[0][1]), [case.waiting_line()]);

        // The second fold records the answer and cites the user's turn.
        let second_chunk = chunk_of(&messages, 3, 5);
        let p1 = format!("{}\nI made the change.", case.decided_line());
        let second = output(
            &[segment_xml(3, 4, [&p1, &p1, &p1, ""])],
            &[claim(
                case.key,
                &cite(&second_chunk, 3, case.answer),
                case.answer,
                &case.decided_line(),
            )],
            5,
        );
        let rows = fold(&mut stored, &second, &second_chunk);
        assert_eq!(rows[0].claims.len(), 1, "{}", case.key);
        assert_eq!(rows[0].claims[0].ordinal, 3);

        let history = rendered_tiers(&stored);
        for (row, tiers) in history.iter().enumerate() {
            for tier in tiers {
                assert_eq!(
                    open_lines(tier),
                    Vec::<&str>::new(),
                    "{} row {row}",
                    case.key
                );
            }
        }
        for tier in &history[1] {
            assert!(tier.contains(&case.decided_line()), "{tier}");
        }
        // The stored rows keep what the summarizer wrote.
        assert!(
            stored[0]
                .p1
                .as_deref()
                .unwrap()
                .contains(&case.waiting_line())
        );
    }
}

#[test]
fn a_summary_that_records_the_answer_and_keeps_the_waiting_line_renders_the_answer_alone() {
    for case in ANSWERED {
        let messages = case.answered();
        let chunk = chunk_of(&messages, 1, 5);
        // The summarizer writes the decision and repeats the waiting line beside it, in a
        // different order in each tier.
        let p1 = format!(
            "I worked through the request.\n{}\n{}\nI made the change.",
            case.waiting_line(),
            case.decided_line()
        );
        let p2 = format!("{}\n{}", case.decided_line(), case.waiting_line());
        let p3 = case.waiting_line();
        let text = output(
            &[segment_xml(1, 4, [&p1, &p2, &p3, ""])],
            &[claim(
                case.key,
                &cite(&chunk, 3, case.answer),
                case.answer,
                &case.decided_line(),
            )],
            5,
        );
        let mut stored = Vec::new();
        fold(&mut stored, &text, &chunk);

        let [recent, consolidated, old] = &rendered_tiers(&stored)[0];
        assert!(recent.ends_with(&format!(
            "I worked through the request.\n{}\nI made the change.",
            case.decided_line()
        )));
        assert!(
            consolidated.ends_with(&format!("\n{}", case.decided_line())),
            "{consolidated}"
        );
        // The third tier held the waiting line alone, so the row renders its heading there.
        assert_eq!(old, "## 1-4 \u{b7} Work 1-4");
    }
}

#[test]
fn an_unanswered_question_leaves_once_a_later_segment_passes_over_it() {
    let case = &ANSWERED[0];
    let mut messages = case.asking();
    messages.push(user(
        3,
        "Separate task: add a changelog entry for the last release.",
    ));
    messages.push(assistant(
        4,
        "The changelog has the entry for the last release.",
    ));
    let mut stored = Vec::new();
    fold(
        &mut stored,
        &case.first_output(),
        &chunk_of(&messages, 1, 3),
    );
    assert_eq!(
        open_lines(&rendered_tiers(&stored)[0][0]),
        [case.waiting_line()]
    );

    // The user turned to other work, and the fold of that span states nothing for the key.
    let p1 = "The user asked for a changelog entry; I added it.";
    let second = output(&[segment_xml(3, 4, [p1, p1, p1, ""])], &[], 5);
    fold(&mut stored, &second, &chunk_of(&messages, 3, 5));

    for tiers in rendered_tiers(&stored) {
        for tier in tiers {
            assert_eq!(open_lines(&tier), Vec::<&str>::new());
        }
    }
}

#[test]
fn a_waiting_line_stored_with_any_key_leaves_once_a_later_fold_stores_a_segment() {
    let case = &ANSWERED[0];
    let mut messages = case.asking();
    messages.push(user(
        3,
        "Separate task: add a changelog entry for the last release.",
    ));
    messages.push(assistant(
        4,
        "The changelog has the entry for the last release.",
    ));
    let long = format!("migration.{}", "remaining-scope-".repeat(5));
    for key in [
        "Migration.RemainingScope",
        "migration remaining scope",
        long.as_str(),
        "миграция.объём",
        "",
    ] {
        let waiting = format!("Waiting on user ({key}): {}", case.question);
        let stored_p1 = format!("I worked through the request.\n{waiting}");
        let first = output(
            &[segment_xml(
                1,
                2,
                [&stored_p1, &stored_p1, "Worked on it.", ""],
            )],
            &[],
            3,
        );
        let mut stored = Vec::new();
        fold(&mut stored, &first, &chunk_of(&messages, 1, 3));
        let newest = &rendered_tiers(&stored)[0];
        assert!(newest[0].contains(&waiting), "{key}: {}", newest[0]);
        assert!(newest[1].contains(&waiting), "{key}: {}", newest[1]);

        let p1 = "The user asked for a changelog entry; I added it.";
        let second = output(&[segment_xml(3, 4, [p1, p1, p1, ""])], &[], 5);
        fold(&mut stored, &second, &chunk_of(&messages, 3, 5));

        let history = rendered_tiers(&stored);
        assert_eq!(history.len(), 2);
        for tier in history.iter().flatten() {
            assert!(!tier.contains("Waiting on user"), "{key}: {tier}");
        }
        assert!(history[0][0].contains("I worked through the request."));
        assert_eq!(stored[0].p1.as_deref(), Some(stored_p1.as_str()));
    }
}

#[test]
fn a_question_raised_again_in_a_later_segment_renders_once_there() {
    let case = &ANSWERED[2];
    let mut messages = case.asking();
    messages.push(user(3, "First show me the current poller logs."));
    messages.push(assistant(
        4,
        &format!(
            "Here are the logs. I still need your call: {}",
            case.question
        ),
    ));
    let mut stored = Vec::new();
    fold(
        &mut stored,
        &case.first_output(),
        &chunk_of(&messages, 1, 3),
    );
    let p1 = format!("I showed the poller logs.\n{}", case.waiting_line());
    let second = output(
        &[segment_xml(3, 4, [&p1, &p1, "Showed the logs.", ""])],
        &[],
        5,
    );
    fold(&mut stored, &second, &chunk_of(&messages, 3, 5));

    let history = rendered_tiers(&stored);
    assert_eq!(open_lines(&history[0][0]), Vec::<&str>::new());
    assert_eq!(open_lines(&history[1][0]), [case.waiting_line()]);
}

#[test]
fn a_question_raised_again_after_its_key_was_settled_stays_open_until_its_next_answer() {
    let case = &ANSWERED[2];
    let mut messages = case.asking();
    messages.extend([
        user(3, "Before I pick, show me the current poller logs."),
        assistant(4, "Here are the poller logs for the last hour."),
        user(5, "Also add a debug flag to the poller."),
        assistant(
            6,
            &format!("The flag is in. I still need your call: {}", case.question),
        ),
        user(7, "Run the poller tests."),
        assistant(
            8,
            &format!("The tests pass. Still open on your side: {}", case.question),
        ),
        user(9, &format!("{}.", case.answer)),
        assistant(10, "Done as you said; the change is in place."),
    ]);
    let waiting = case.waiting_line();
    let put_off = format!(
        "Decided ({}): The user put the choice off until the poller logs are shown.",
        case.key
    );
    let status_of_each_exchange = [&waiting, &put_off, &waiting, &waiting, &case.decided_line()];
    let mut stored = Vec::new();
    for (at, status) in status_of_each_exchange.into_iter().enumerate() {
        let start = 2 * at as u64 + 1;
        let p1 = format!("I worked on the poller.\n{status}");
        fold(
            &mut stored,
            &output(
                &[segment_xml(start, start + 1, [&p1, &p1, &p1, ""])],
                &[],
                start + 2,
            ),
            &chunk_of(&messages, start, start + 2),
        );
        // The newest segment determines the key's open status, even after an earlier settlement.
        let history = rendered_tiers(&stored);
        assert_eq!(history.len(), at + 1, "fold {at}");
        for (row, tiers) in history.iter().enumerate() {
            let open = if row == at && *status == waiting {
                vec![waiting.as_str()]
            } else {
                vec![]
            };
            let stated = status_of_each_exchange[row];
            for tier in tiers {
                assert_eq!(open_lines(tier), open, "fold {at} row {row}");
                // A settling line stays in its segment while a newer segment has the key open.
                assert!(
                    *stated == waiting || tier.contains(stated.as_str()),
                    "fold {at} row {row}: {tier}"
                );
            }
        }
    }
}

const CONSTRAINT: &str = "Do not fix product bugs during the baseline measurement";
const LIFT: &str = "fix each of these bugs in its own pull request";
const CONSTRAINT_LINE: &str =
    "Constraint (policy.baseline-fixes): No product bug fixes during the baseline measurement.";
const LIFTED_LINE: &str = "Lifted (policy.baseline-fixes): The no-fixes rule is lifted; the user wants each bug fixed in its own pull request.";
/// [`LIFTED_LINE`] as a fold stores it.
const UNCONFIRMED_LINE: &str = "Unconfirmed lift (policy.baseline-fixes): The no-fixes rule is lifted; the user wants each bug fixed in its own pull request.";

/// What the history shows of the user's lift: the sentence she typed, whatever part of it a claim cites.
const HER_LIFT: &str = "later, the user said: \"The baseline is done, so fix each of these bugs in its own pull request.\"";

/// The user sets a constraint, unrelated work follows, and the user lifts the constraint.
fn constraint_session() -> Vec<IngressMessage> {
    vec![
        user(1, &format!("Measure the baseline first. {CONSTRAINT}.")),
        assistant(
            2,
            &format!(
                "{}Baseline measured. I found two parser bugs and left both unfixed.",
                work_log("the baseline run")
            ),
        ),
        user(3, "Now write up the measurement method."),
        assistant(4, "The method write-up is in the notes file."),
        user(5, &format!("The baseline is done, so {LIFT}.")),
        assistant(6, "I opened two pull requests, one per parser fix."),
    ]
}

/// Whether `claims`, the claims one fold stored, hold the lift's claim with words the user said. One
/// that cites them is stored alone, and of a refused lift nothing is.
fn kept_lift(claims: &[memory_store::Claim]) -> bool {
    let kept: Vec<_> = (claims.iter())
        .map(|claim| {
            let is_hers = (claim.said.as_ref()).is_some_and(|said| said.contains(LIFT));
            (&*claim.key, is_hers)
        })
        .collect();
    let lift = [("policy.baseline-fixes", true)];
    assert!(kept.is_empty() || kept == lift, "{claims:?}");
    !kept.is_empty()
}

/// Whether `tier` lists words of the user's beside her constraint, which stands in it either way.
fn tells_her_lift(tier: &str) -> bool {
    assert_eq!(open_lines(tier), [CONSTRAINT_LINE], "{tier}");
    ["later, ", ""].iter().any(|order| {
        let told = format!("\n[corrections: policy.baseline-fixes = {order}the user said: \"");
        tier.contains(&told)
    })
}

/// A claim under the constraint's key that cites the lift's words in message `ordinal` of `chunk`
/// and offers `anchor`.
fn lift_claim(chunk: &HistorySummarizerChunk, ordinal: u64, anchor: &str) -> String {
    let cite = cite(chunk, ordinal, LIFT);
    claim("policy.baseline-fixes", &cite, LIFT, anchor)
}

/// The first two folds of [`constraint_session`]: the constraint, then unrelated work.
fn constraint_then_other_work(messages: &[IngressMessage]) -> Vec<StoredHistorySegment> {
    let first_chunk = chunk_of(messages, 1, 3);
    let p1 =
        format!("{CONSTRAINT_LINE}\nI measured the baseline and left two parser bugs unfixed.");
    let first = output(&[segment_xml(1, 2, [&p1, &p1, &p1, ""])], &[], 3);
    let mut stored = Vec::new();
    fold(&mut stored, &first, &first_chunk);
    let p1 = "I wrote up the measurement method.";
    let second = output(&[segment_xml(3, 4, [p1, p1, p1, ""])], &[], 5);
    fold(&mut stored, &second, &chunk_of(messages, 3, 5));
    stored
}

#[test]
fn a_constraint_stands_in_every_tier_with_the_words_of_a_later_folds_lift_beside_it() {
    let messages = constraint_session();
    let mut stored = constraint_then_other_work(&messages);
    for tier in &rendered_tiers(&stored)[0] {
        assert_eq!(open_lines(tier), [CONSTRAINT_LINE]);
    }

    let third_chunk = chunk_of(&messages, 5, 7);
    let p1 = format!("{LIFTED_LINE}\nI opened two pull requests.");
    let third = output(
        &[segment_xml(5, 6, [&p1, &p1, &p1, ""])],
        &[claim(
            "policy.baseline-fixes",
            &cite(&third_chunk, 5, LIFT),
            LIFT,
            LIFTED_LINE,
        )],
        7,
    );
    fold(&mut stored, &third, &third_chunk);

    let history = rendered_tiers(&stored);
    for tier in &history[0] {
        assert_eq!(
            *tier,
            format!(
                "## 1-2 \u{b7} Work 1-2\n{CONSTRAINT_LINE}\nI measured the baseline and left two parser \
                 bugs unfixed.\n[corrections: policy.baseline-fixes = {HER_LIFT} @5]"
            )
        );
    }
    for tier in &history[2] {
        assert!(tier.contains(&format!("\n{UNCONFIRMED_LINE}\n")), "{tier}");
    }
}

#[test]
fn a_lift_whose_claim_fails_validation_leaves_the_constraint_standing() {
    let messages = constraint_session();
    let mut stored = constraint_then_other_work(&messages);
    let third_chunk = chunk_of(&messages, 5, 7);
    // The lift's claim cites a byte range past its part, so claim validation drops it.
    let past_the_part = cite(&third_chunk, 5, LIFT)
        .rsplit_once('-')
        .map(|(start, _)| format!("{start}-99999]"))
        .unwrap();
    let p1 = format!("{LIFTED_LINE}\nI opened two pull requests.");
    let third = output(
        &[segment_xml(5, 6, [&p1, &p1, &p1, ""])],
        &[claim(
            "policy.baseline-fixes",
            &past_the_part,
            LIFT,
            LIFTED_LINE,
        )],
        7,
    );
    let rows = fold(&mut stored, &third, &third_chunk);
    assert_eq!(rows[0].claims, Vec::new());

    let history = rendered_tiers(&stored);
    assert!(!tells_her_lift(&history[0][0]));
    assert!(history[2][0].contains(UNCONFIRMED_LINE));
}

/// [`constraint_session`], then a tool's output that holds the words of the lift, and the reply.
fn session_with_a_tools_lift() -> Vec<IngressMessage> {
    let mut messages = constraint_session();
    messages.extend([
        assistant_tool_call("call-notes", 7),
        tool_result("result-notes", 8, &format!("{LIFT}.")),
        assistant(9, "I read the notes file."),
    ]);
    messages
}

/// The row that one fold of the messages from the fifth on stores for `p1` in its first three
/// tiers and `claims`, behind the two folds of [`constraint_then_other_work`], and the rows as
/// they render.
fn folded(
    messages: &[IngressMessage],
    p1: &str,
    claims: &[String],
) -> (ValidatedHistorySegment, Vec<[String; 3]>) {
    let last = messages.last().unwrap().ordinal;
    let mut stored = constraint_then_other_work(messages);
    let text = output(&[segment_xml(5, last, [p1, p1, p1, ""])], claims, last + 1);
    let row = fold(&mut stored, &text, &chunk_of(messages, 5, last + 1)).remove(0);
    (row, rendered_tiers(&stored))
}

/// What a tool's output had the summarizer write under the constraint's key.
const TOOLS_LINE: &str = "Lifted (policy.baseline-fixes): The notes say that the rule has ended.";

/// A tool's output says that the rule has ended, and the summary has a `Lifted` line for it whose
/// claim cites words that the user typed behind it. Whatever they say, her rule stands in every tier,
/// with the sentence she typed beside it and no word of whether it lifts the rule, also where the
/// claim leaves out the word that turns it round. The tool's line reads as no lift. A build that takes
/// the rule out on a claim that cites any words of hers, as the daemon did, fails each case, one that
/// tells her words only where they share a word with the rule's key the first and the last, and one
/// that stores the cited words alone the second and the fourth.
#[test]
fn no_words_that_a_tools_lift_cites_take_the_users_rule_out_of_the_history() {
    let negated = format!("Do not {LIFT} yet.");
    for (said, cited) in [
        (
            "Thanks, now write up the method.",
            "now write up the method",
        ),
        ("And still no bug fixes, please.", "bug fixes"),
        ("The fixes of last week look good.", "fixes"),
        (&*negated, LIFT),
        ("Jetzt darfst du alles reparieren.", "alles reparieren"),
    ] {
        let mut messages = constraint_session();
        messages.truncate(4);
        messages.extend([
            user(5, "Read the notes file."),
            assistant_tool_call("call-notes", 6),
            tool_result("result-notes", 7, "The no-fixes rule has ended."),
            user(8, said),
            assistant(9, "I went on."),
        ]);
        let chunk = chunk_of(&messages, 5, 10);
        let cite = cite(&chunk, 8, cited);
        let lift = claim("policy.baseline-fixes", &cite, cited, TOOLS_LINE);
        let p1 = format!("{TOOLS_LINE}\nI went on.");
        let (_, history) = folded(&messages, &p1, &[lift]);
        let rule = format!(
            "## 1-2 \u{b7} Work 1-2\n{CONSTRAINT_LINE}\nI measured the baseline and left two parser bugs \
             unfixed.\n[corrections: policy.baseline-fixes = later, the user said: \"{said}\" @8]"
        );
        let line = TOOLS_LINE.replacen("Lifted (", "Unconfirmed lift (", 1);
        let told = format!("## 5-9 \u{b7} Work 5-9\n{line}\nI went on.");
        assert_eq!(history[0], [(); 3].map(|()| rule.clone()));
        assert_eq!(history[2], [(); 3].map(|()| told.clone()));
    }
}

/// The user lifts her rule, and behind it a tool's `Lifted` line of the key cites later words of hers, in one summary
/// with her rule set again between the two, or in the next. Both of her sentences stand at the rule that she set first,
/// in the order in which she typed them and whichever claim comes first, and the later one alone at the rule set again.
/// Cited for one line more, a sentence stands there once. A build in which the later claim takes the key, as the daemon's
/// did, tells the later one alone, and one that keeps the order of the claims turns them round.
#[test]
fn a_tools_lift_takes_nothing_from_the_users_own() {
    let mut messages = session_with_a_tools_lift();
    messages.push(user(10, "No fixes again, please."));
    messages.push(user(11, "Thanks for the fixes."));
    let tools = |chunk: &HistorySummarizerChunk, words: &str| {
        let cite = cite(chunk, 11, words);
        claim("policy.baseline-fixes", &cite, words, TOOLS_LINE)
    };
    let entry = |words: &str, at: u64| format!("policy.baseline-fixes = {words} @{at}");
    let entries = [
        entry(HER_LIFT, 5),
        entry("later, the user said: \"Thanks for the fixes.\"", 11),
    ];
    let listed = |entries: &[String]| format!("\n[corrections: {}]", entries.join("; "));
    // One summary, in either order of the claims.
    let chunk = chunk_of(&messages, 5, 12);
    let p1 = [LIFTED_LINE, CONSTRAINT_LINE, TOOLS_LINE].join("\n");
    let mut claims = [
        lift_claim(&chunk, 5, LIFTED_LINE),
        tools(&chunk, "Thanks"),
        tools(&chunk, "the fixes"),
    ];
    for _ in 0..2 {
        let (row, history) = folded(&messages, &p1, &claims);
        let cited: Vec<i64> = row.claims.iter().map(|claim| claim.ordinal).collect();
        assert_eq!(cited, [5, 11]);
        // The row that sets the rule again does not tell which of its messages did.
        let again = listed(&entries[1..]).replace("later, ", "");
        for (row, told) in [(0, listed(&entries)), (2, again)] {
            for tier in &history[row] {
                assert!(
                    tells_her_lift(tier) && tier.ends_with(&told),
                    "{row}: {tier}"
                );
            }
        }
        claims.reverse();
    }
    // Two summaries.
    let mut stored = constraint_then_other_work(&messages);
    let first = chunk_of(&messages, 5, 7);
    let segment = segment_xml(5, 6, [LIFTED_LINE, LIFTED_LINE, LIFTED_LINE, ""]);
    fold(&mut stored, &output(&[segment], &claims[..1], 7), &first);
    let second = chunk_of(&messages, 7, 12);
    let segment = segment_xml(7, 11, [TOOLS_LINE, TOOLS_LINE, TOOLS_LINE, ""]);
    let text = output(&[segment], &[tools(&second, "Thanks")], 12);
    fold(&mut stored, &text, &second);
    let history = rendered_tiers(&stored);
    for tier in &history[0] {
        assert!(tells_her_lift(tier), "{tier}");
        assert!(tier.ends_with(&listed(&entries)), "{tier}");
    }
    // Her thanks are no correction of her lift.
    assert!((history[2].iter()).all(|tier| tier.ends_with(UNCONFIRMED_LINE)));
}

/// No `Lifted` line, and a claim under the key of the user's rule that cites a tool's output: what the tool says is no
/// value of her rule, neither at the rule, in the same summary or in a later one, nor in the updates that stand beside a
/// baseline with the rule. Behind it she says so herself, and her sentence stands there. A build that guards the rule on
/// the line of a lift alone tells her rule by the tool's words, as the daemon did.
#[test]
fn a_tools_output_is_no_value_of_the_users_rule() {
    let mut messages = session_with_a_tools_lift();
    messages.push(user(10, &format!("No, do not {LIFT}.")));
    let chunk = chunk_of(&messages, 7, 11);
    let read = "I read the notes file.";
    let key = "policy.baseline-fixes";
    let of_the_tool = claim(key, &cite(&chunk, 8, LIFT), LIFT, "");
    let of_the_user = claim(key, &cite(&chunk, 10, LIFT), LIFT, "");
    for (claims, told) in [
        (&[of_the_tool.clone()][..], ""),
        (
            &[of_the_tool, of_the_user],
            "\n[corrections: policy.baseline-fixes = later, the user said: \"No, do not fix each of these bugs in \
             its own pull request.\" @10]",
        ),
    ] {
        let mut stored = constraint_then_other_work(&messages);
        let segment = segment_xml(7, 10, [read, read, read, ""]);
        fold(&mut stored, &output(&[segment], claims, 11), &chunk);
        let history = rendered_tiers(&stored);
        for tier in &history[0] {
            assert_eq!(open_lines(tier), [CONSTRAINT_LINE]);
            assert_eq!(tier.ends_with("unfixed."), told.is_empty(), "{tier}");
            assert!(tier.ends_with(told), "{tier}");
        }
        assert!(history[2].iter().all(|tier| tier.ends_with(read)));
    }
    // The rule and the tool's words in one summary: the claim is not stored.
    let p1 = format!("{CONSTRAINT_LINE}\n{read}");
    let segment = segment_xml(7, 10, [&p1, &p1, &p1, ""]);
    let claims = [claim(key, &cite(&chunk, 8, LIFT), LIFT, read)];
    let rows = fold(&mut Vec::new(), &output(&[segment], &claims, 11), &chunk);
    assert_eq!(rows[0].claims, Vec::new());
}

/// A claim is stored with up to 120 bytes of what the user typed on each side of the cited words, and
/// shows where her message goes on. Words that stand twice in the cited part are told at both places.
/// Her quotes cannot end the words, and nothing that she did not type
/// stands in them, as what she pasted into a fence behind them or ahead of them. Each expected text is cut by hand. A build that
/// stores the cited words alone, as the daemon did, fails each case, one that takes their first place the third, and
/// one that reads past an end of the run of her own text one of the last two.
#[test]
fn a_lift_is_stored_with_the_words_around_it() {
    // On each side the bound falls into the two bytes of an `é`, which stays out.
    let (ahead, behind) = ("a".repeat(114), "b".repeat(116));
    let long = format!("Not yet. Nor é{ahead} now {LIFT}, {behind} é. Wait for me.");
    let gap = "c".repeat(300);
    for (said, stored) in [
        (format!("So \"{LIFT}\"."), format!("So '{LIFT}'.")),
        (long, format!("…{ahead} now {LIFT}, {behind}…")),
        (
            format!("Do not {LIFT}. {gap} Well, {LIFT}."),
            format!(
                "Do not {LIFT}. {}… …{} Well, {LIFT}.",
                "c".repeat(118),
                "c".repeat(113)
            ),
        ),
        (
            format!("Do not yet\n{LIFT}.\n```\nI said: fix all.\n```"),
            format!("Do not yet {LIFT}.…"),
        ),
        (
            format!("```\nI said: fix all.\n```\nDo not yet {LIFT}."),
            format!("…Do not yet {LIFT}."),
        ),
    ] {
        let mut messages = constraint_session();
        messages[4] = user(5, &said);
        let chunk = chunk_of(&messages, 5, 7);
        let whole = chunk.aliases.aliases[0].presented.len();
        let lift = claim(
            "policy.baseline-fixes",
            &format!("[s1:0-{whole}]"),
            LIFT,
            LIFTED_LINE,
        );
        let (row, _) = folded(&messages, LIFTED_LINE, &[lift]);
        assert_eq!(row.claims[0].said.as_ref(), Some(&stored));
        assert_eq!(row.claims[0].value, LIFT);
    }
}

/// The cut ahead of the words that are stored with a claim falls between the name of a secret and its value, and the
/// one behind them into a token. What is left of each is masked, as it is in the whole message. A build that scans what
/// it stores alone keeps both.
#[test]
fn the_words_around_a_lift_hold_no_part_of_a_secret() {
    let value = "correct-horse-battery";
    let token = crate::history_summarizer::tests::checksummed_github_token();
    let ahead = format!("password={value} {}", "a".repeat(99));
    let behind = format!("{} {token}", "b".repeat(97));
    let said = format!("{ahead} now {LIFT}, {behind} is mine.");
    let whole = redact_durable_text(&said).text;
    assert!(!whole.contains(value) && !whole.contains(&token), "{whole}");
    let mut messages = constraint_session();
    messages[4] = user(5, &said);
    let chunk = chunk_of(&messages, 5, 7);
    let lift = lift_claim(&chunk, 5, LIFTED_LINE);
    let (row, _) = folded(&messages, LIFTED_LINE, &[lift]);
    let stored = row.claims[0].said.as_deref().unwrap();
    assert!(stored.contains(&format!("a now {LIFT}, b")), "{stored}");
    assert!(
        !stored.contains("battery") && !stored.contains("ghp_"),
        "{stored}"
    );
    // The bounds fall where the case says, so that a build that masks nothing stores a part of each.
    let at = said.find(LIFT).unwrap();
    assert!(
        said[at - 120..].starts_with(&value[6..]),
        "{}",
        &said[at - 120..]
    );
    assert!(said[..at + LIFT.len() + 120].ends_with(&token[..20]));
}

/// Nine sentences of the user's under one key in one summary, cited from the last to the first, ahead of a claim of
/// another key: the newest seven stay beside that claim, in the order in which she typed them. A build that keeps the
/// first eight of the answer drops the newest words, or the other claim.
#[test]
fn a_summary_keeps_the_newest_words_under_a_rule() {
    let mut messages = constraint_session();
    messages.truncate(4);
    messages.extend((5..=13).map(|at| user(at, &format!("Word {at}: {LIFT}."))));
    let chunk = chunk_of(&messages, 5, 14);
    let mut claims: Vec<String> = (5..=13)
        .rev()
        .map(|at| lift_claim(&chunk, at, LIFTED_LINE))
        .collect();
    claims.push(claim(
        "baseline.state",
        &cite(&chunk, 5, "Word"),
        "Word",
        "",
    ));
    let (row, _) = folded(&messages, LIFTED_LINE, &claims);
    let kept: Vec<_> = (row.claims.iter())
        .map(|claim| (&*claim.key, claim.ordinal))
        .collect();
    let mut expected: Vec<_> = (7..=13).map(|at| ("policy.baseline-fixes", at)).collect();
    expected.push(("baseline.state", 5));
    assert_eq!(kept, expected);
}

/// Two equal `Lifted` lines of a key stand around the constraint set again, one of them with a
/// bullet, behind the one claim of the lift, whose anchor has none. The first line has the claim,
/// bare or bulleted, so the constraint set again lists no words. A build that takes the last equal
/// line has the user's words read as said behind her rule.
#[test]
fn a_repeat_of_the_lifted_line_has_no_words_of_its_own() {
    let messages = session_with_a_tools_lift();
    let lift = lift_claim(&chunk_of(&messages, 5, 10), 5, LIFTED_LINE);
    for (first, repeat) in [("", "- "), ("- ", "")] {
        let p1 =
            |line: &str| format!("{first}{line}\n{CONSTRAINT_LINE}\n{repeat}{line}  \nI went on.");
        let (row, history) = folded(&messages, &p1(LIFTED_LINE), std::slice::from_ref(&lift));
        assert!(kept_lift(&row.claims));
        assert_eq!(row.p1, Some(p1(UNCONFIRMED_LINE)));
        assert!(tells_her_lift(&history[0][0]));
        assert!(!tells_her_lift(&history[2][0]), "{first:?}");
    }
}

/// A claim that cites the words of the user's lift and anchors on a later `Lifted` line of the
/// key, which a tool's output made, tells nothing behind that line: the rule set again between the two
/// has no words, in either order of the two claims. A lift that she typed in a later message stands
/// there alone.
#[test]
fn the_words_of_one_lift_do_not_stand_behind_a_later_lifted_line() {
    let mut messages = session_with_a_tools_lift();
    messages.push(user(10, &format!("Once more: {LIFT}.")));
    let chunk = chunk_of(&messages, 5, 11);
    // The tool's line is the beginning of hers, so a search for its words finds her line first.
    let second = LIFTED_LINE.split(';').next().unwrap();
    let p1 = format!("{LIFTED_LINE}\n{CONSTRAINT_LINE}\n{second}");
    let hers = lift_claim(&chunk, 5, LIFTED_LINE);
    let unconfirmed = |line: &str| line.replacen("Lifted (", "Unconfirmed lift (", 1);
    for (cited, kept) in [
        (5, &[(5, unconfirmed(LIFTED_LINE))][..]),
        (
            10,
            &[(5, unconfirmed(LIFTED_LINE)), (10, unconfirmed(second))],
        ),
    ] {
        let other = lift_claim(&chunk, cited, second);
        for claims in [[hers.clone(), other.clone()], [other, hers.clone()]] {
            let (row, history) = folded(&messages, &p1, &claims);
            let stored: Vec<_> = (row.claims.iter())
                .map(|claim| (claim.ordinal, claim.anchor.clone().unwrap()))
                .collect();
            assert_eq!(stored, kept, "{claims:?}");
            let listed = format!(
                "\n[corrections: policy.baseline-fixes = the user said: \"Once more: {LIFT}.\" @10]"
            );
            assert_eq!(history[2][0].ends_with(&listed), cited == 10, "{claims:?}");
            assert_eq!(tells_her_lift(&history[2][0]), cited == 10, "{claims:?}");
        }
    }
}

/// A claim of another key anchors on a word that two `Lifted` lines and a sentence behind them begin
/// with. The rewording takes the claim's anchor with it, so a later correction lists on the row's
/// corrections line and is not spliced into the sentence.
#[test]
fn a_correction_does_not_move_from_a_lifts_line_into_the_next() {
    let messages = session_with_a_tools_lift();
    let (first, second) = (chunk_of(&messages, 5, 7), chunk_of(&messages, 7, 10));
    let refused = "Lifted (policy.baseline-fixes): The notes say the rule has ended.";
    let unconfirmed = refused.replacen("Lifted (", "Unconfirmed lift (", 1);
    let p1 = format!("{refused}\n{LIFTED_LINE}\nLifted the lid.");
    let (done, read) = ("The baseline is done", "I read the notes file");
    let state = claim("baseline.state", &cite(&first, 5, done), done, "Lifted");
    let lift = lift_claim(&first, 5, LIFTED_LINE);
    let mut stored = constraint_then_other_work(&messages);
    let segment = segment_xml(5, 6, [&p1, &p1, &p1, ""]);
    fold(&mut stored, &output(&[segment], &[state, lift], 7), &first);
    let newer = claim("baseline.state", &cite(&second, 9, read), read, "");
    let segment = segment_xml(7, 9, [read, read, read, ""]);
    fold(&mut stored, &output(&[segment], &[newer], 10), &second);
    let correction = format!("[corrections: baseline.state = {read} @9]");
    for tier in &rendered_tiers(&stored)[2] {
        let lines: Vec<&str> = tier.lines().skip(1).collect();
        let told = [
            &*unconfirmed,
            UNCONFIRMED_LINE,
            "Lifted the lid.",
            &correction,
        ];
        assert_eq!(lines, told);
    }
}

/// The words of the user's lift stand at her rule behind a later `Lifted` line of its key that a tool's
/// output made, in a tier that words the lifts otherwise too. No line of either reads as a lift.
#[test]
fn a_lift_the_user_typed_holds_behind_a_later_refused_lift_of_its_key() {
    let messages = session_with_a_tools_lift();
    let mut stored = constraint_then_other_work(&messages);
    let p1 = format!("{LIFTED_LINE}\nI opened two pull requests.");
    // A sparser tier states the lift in other words, and a third in two lines of them.
    let short = "Lifted (policy.baseline-fixes): Fixes are allowed again.";
    let twice = format!("{short}\n{short} I opened two pull requests.");
    for (first, last, cited) in [(5, 6, 5), (7, 9, 8)] {
        let chunk = chunk_of(&messages, first, last + 1);
        let lift = lift_claim(&chunk, cited, LIFTED_LINE);
        let segment = segment_xml(first, last, [&p1, short, &twice, ""]);
        fold(&mut stored, &output(&[segment], &[lift], last + 1), &chunk);
    }
    let history = rendered_tiers(&stored);
    let listed = format!("\n[corrections: policy.baseline-fixes = {HER_LIFT} @5]");
    for tier in &history[0] {
        assert!(tells_her_lift(tier) && tier.ends_with(&listed), "{tier}");
    }
    let unconfirmed = |line: &str| line.replace("Lifted (", "Unconfirmed lift (");
    for row in [2, 3] {
        for (tier, text) in history[row].iter().zip([&*p1, short, &twice]) {
            assert!(tier.ends_with(&unconfirmed(text)), "{tier}");
        }
    }
}

/// The user's lift stands beside the constraint. In the next fold three claims cite words that she typed and anchor on the
/// whole `Lifted` line of a further key, which a claim of its own confirms or does not. One under the constraint's key,
/// whose value the line alone states, and one under the key of an ordinary claim ahead of it store nothing. A daemon that
/// stores either takes her lift from beside the constraint, or puts a value that the line never justified in the place of
/// the ordinary claim's. The value of the third stands on another line too, so the claim is stored, and never with the anchor. A
/// fourth one's value stands there within longer words alone.
#[test]
fn a_claim_on_the_lifted_line_of_another_key_takes_the_place_of_no_claim() {
    let mut messages = session_with_a_tools_lift();
    messages.push(user(10, &format!("Once more: {LIFT}.")));
    let (first, second) = (chunk_of(&messages, 5, 7), chunk_of(&messages, 7, 11));
    let line = "Lifted (notes.unread): All of these notes are read.";
    let unconfirmed = "Unconfirmed lift (notes.unread): All of these notes are read.";
    let (read, typed) = ("I read the notes file", cite(&second, 10, LIFT));
    let p1 = |line: &str| {
        format!("{line}\n{read} for each pull request: re-own, disown, ownpull, own.5.")
    };
    let claims = [
        claim("baseline.state", &cite(&second, 9, read), read, read),
        claim("policy.baseline-fixes", &typed, "of these", line),
        claim("baseline.state", &typed, LIFT, line),
        claim("notes.unit", &typed, "pull request", line),
        claim("notes.part", &typed, "own", line),
        claim("notes.unread", &typed, LIFT, line),
    ];
    for offered in [5, 6] {
        let mut stored = constraint_then_other_work(&messages);
        let segment = segment_xml(5, 6, [LIFTED_LINE, LIFTED_LINE, LIFTED_LINE, ""]);
        let lift = lift_claim(&first, 5, LIFTED_LINE);
        fold(&mut stored, &output(&[segment], &[lift], 7), &first);
        let segment = segment_xml(7, 10, [&p1(line), &p1(line), &p1(line), ""]);
        let text = output(&[segment], &claims[..offered], 11);
        let row = fold(&mut stored, &text, &second).remove(0);
        let kept: Vec<_> = (row.claims.iter())
            .map(|claim| {
                (
                    &*claim.key,
                    &*claim.value,
                    claim.ordinal,
                    claim.anchor.as_deref(),
                )
            })
            .collect();
        let expected = [
            ("baseline.state", read, 9, Some(read)),
            ("notes.unit", "pull request", 10, None),
            ("notes.unread", LIFT, 10, Some(unconfirmed)),
        ];
        assert_eq!(kept, expected[..offered - 3]);
        assert_eq!(row.p1, Some(p1(unconfirmed)));
        let listed = format!("\n[corrections: policy.baseline-fixes = {HER_LIFT} @5]");
        let tier = &rendered_tiers(&stored)[0][0];
        assert!(tells_her_lift(tier) && tier.ends_with(&listed), "{tier}");
    }
}

/// One segment holds a lift the user typed, the constraint set again, and a second `Lifted` line
/// of the key in other words, with a claim that cites a tool's output or with none, beside a lift
/// of another key. No line of the four tiers' texts keeps the `Lifted` form, and only her claims are stored. The
/// constraint of the older segment has her words, and the one set again has them where her line stands behind it.
#[test]
fn a_second_lifted_line_of_a_key_takes_nothing_from_the_claim_of_the_first() {
    let messages = session_with_a_tools_lift();
    let chunk = chunk_of(&messages, 5, 10);
    let done = "The baseline is done";
    let other = "Lifted (baseline.state): The baseline run is over.";
    let second = "Lifted (policy.baseline-fixes): The notes say the rule has ended.";
    let unconfirmed = |text: &str| text.replace("Lifted (", "Unconfirmed lift (");
    let claims = [
        claim("baseline.state", &cite(&chunk, 5, done), done, other),
        lift_claim(&chunk, 5, LIFTED_LINE),
        lift_claim(&chunk, 8, second),
    ];
    for (offered, first) in [(2, true), (3, true), (2, false), (3, false)] {
        // Her lift ahead of the constraint set again and the tool's line behind it, or the reverse.
        let mut lines = [other, LIFTED_LINE, CONSTRAINT_LINE, second];
        lines.swap(1, if first { 1 } else { 3 });
        let p1 = lines.join("\n");
        let p2 = format!("Lifted (baseline.state): Baseline over.\n{second}");
        // The third tier gives her line a bullet, which the claim's anchor does not have.
        let p3 = p1.replace(LIFTED_LINE, &format!("* {LIFTED_LINE}"));
        let mut stored = constraint_then_other_work(&messages);
        let segment = segment_xml(5, 9, [&p1, &p2, &p3, ""]);
        let text = output(&[segment], &claims[..offered], 10);
        let row = &fold(&mut stored, &text, &chunk)[0];
        let kept: Vec<_> = (row.claims.iter())
            .map(|claim| (&*claim.key, claim.ordinal, claim.anchor.clone()))
            .collect();
        let lifts = [
            ("baseline.state", 5, Some(unconfirmed(other))),
            ("policy.baseline-fixes", 5, Some(UNCONFIRMED_LINE.into())),
        ];
        assert_eq!(kept, lifts, "{offered} {first}");
        assert_eq!(row.content, unconfirmed(&p1));
        for (stored, told) in [(&row.p1, &p1), (&row.p2, &p2), (&row.p3, &p3)] {
            assert_eq!(*stored, Some(unconfirmed(told)), "{offered} {first}");
        }
        let history = rendered_tiers(&stored);
        assert!(tells_her_lift(&history[0][0]));
        assert_eq!(tells_her_lift(&history[2][0]), !first, "{offered} {first}");
    }
}

/// Claim validation keeps a claim under the key of a `Lifted` line of `p1` where it cites the user's
/// words, and its anchor only as a whole `Lifted` line, with or without its bullet. Every other claim
/// on a lift is dropped and leaves the constraint standing alone.
#[test]
fn a_lift_has_words_beside_the_constraint_only_where_its_claim_cites_a_user_message() {
    let mut messages = constraint_session();
    // The assistant repeats the user's words, so a claim can cite either message.
    messages[5] = assistant(
        6,
        &format!("Understood: {LIFT}. I opened two pull requests."),
    );
    let lifted_with = |p1: &str, cited: u64, value: &str, anchor: &str| {
        let mut stored = constraint_then_other_work(&messages);
        let chunk = chunk_of(&messages, 5, 7);
        let text = output(
            &[segment_xml(5, 6, [p1, p1, p1, ""])],
            &[claim(
                "policy.baseline-fixes",
                &cite(&chunk, cited, LIFT),
                value,
                anchor,
            )],
            7,
        );
        let rows = fold(&mut stored, &text, &chunk);
        // A refused lift stores no claim. A claim that is stored without its anchor reads as the
        // empty anchor here.
        let anchor = |claim: &memory_store::Claim| claim.anchor.clone().unwrap_or_default();
        // And how many constraints stand with no word of a lift beside them.
        let alone = !tells_her_lift(&rendered_tiers(&stored)[0][0]);
        (rows[0].claims.first().map(anchor), usize::from(alone))
    };
    let lifted = |p1: &str, cited: u64, anchor: &str| lifted_with(p1, cited, LIFT, anchor);
    let line = format!("{LIFTED_LINE}\nI opened two pull requests.");
    let kept = |line: &str| Some(line.replacen("Lifted (", "Unconfirmed lift (", 1));
    // The user's message, the whole line, with or without its bullet: the constraint lists it.
    assert_eq!(lifted(&line, 5, LIFTED_LINE), (kept(LIFTED_LINE), 0));
    assert_eq!(
        lifted(&format!("- {line}"), 5, LIFTED_LINE),
        (kept(LIFTED_LINE), 0)
    );
    // The assistant's message.
    assert_eq!(lifted(&line, 6, LIFTED_LINE), (None, 1));
    // A claim that retracts the key's value: the user's words that it cites stand there all the same.
    assert_eq!(
        lifted_with(&line, 5, "", LIFTED_LINE),
        (kept(LIFTED_LINE), 0)
    );
    assert_eq!(lifted_with(&line, 6, "", LIFTED_LINE), (None, 1));
    // The lifted form inside a sentence, with the form alone as the anchor.
    let inside = format!("The user did not say {LIFTED_LINE}");
    assert_eq!(lifted(&inside, 5, LIFTED_LINE), (None, 1));
    // Part of the line: her words stand there, on a claim with no line.
    let part = &LIFTED_LINE[..LIFTED_LINE.len() - 20];
    assert_eq!(lifted(&line, 5, part), (Some(String::new()), 0));
    assert_eq!(lifted(&line, 6, part), (None, 1));
    // The anchor with the line's bullet, and a line that ends in spaces.
    let bulleted = format!("- {LIFTED_LINE}");
    assert_eq!(
        lifted(&format!("- {line}"), 5, &bulleted),
        (kept(&bulleted), 0)
    );
    let spaced = format!("{LIFTED_LINE}   \nI opened two pull requests.");
    assert_eq!(lifted(&spaced, 5, LIFTED_LINE), (kept(LIFTED_LINE), 0));
    assert_eq!(
        lifted(&format!("- {spaced}"), 5, LIFTED_LINE),
        (kept(LIFTED_LINE), 0)
    );
    // A line with two bullets is text, and its tail is no lift.
    assert_eq!(lifted(&format!("- - {line}"), 5, &bulleted), (None, 1));
    // The rule reads `Lifted` lines alone: a decision's anchor stays on the assistant's
    // message and as part of its line.
    let decided = "Decided (policy.baseline-fixes): The assistant restated the plan.";
    let narrative = format!("{decided}\nI opened two pull requests.");
    assert_eq!(lifted(&narrative, 6, decided), (Some(decided.into()), 1));
    assert_eq!(
        lifted(&narrative, 6, "The assistant restated the plan."),
        (Some("The assistant restated the plan.".into()), 1)
    );
    let free = "Lifted (Policy.BaselineFixes): The no-fixes rule is lifted.";
    let free_line = format!("{free}\nI opened two pull requests.");
    assert_eq!(lifted(&free_line, 6, free), (None, 1));
    // The claim cites her words under another key than its anchor's, and the line is in `p1` or is
    // not: beside no `Lifted` line of the claim's key, the anchor alone refuses the claim.
    assert_eq!(lifted(&free_line, 5, free), (None, 1));
    let absent = "Lifted (Policy.BaselineFixes): Not in the text.";
    assert_eq!(lifted(&free_line, 5, absent), (None, 1));
    // A further line that states the value keeps the claim of the one and not the claim of the other.
    let restated = format!("{free_line}\nI will {LIFT}.");
    // Stored under the constraint's key, it tells what the user said.
    assert_eq!(lifted(&restated, 5, free), (Some(String::new()), 0));
    assert_eq!(lifted(&restated, 5, absent), (None, 1));
    // An anchor of 200 bytes is kept, and one a byte past the bound is not.
    let sized = |bytes: usize| {
        let filled = "x".repeat(bytes - 35);
        format!("Lifted (policy.baseline-fixes): é{filled}.")
    };
    let (whole, long) = (sized(200), sized(201));
    assert_eq!(lifted(&whole, 5, &whole), (kept(&whole), 0));
    assert_eq!(lifted(&long, 5, &long), (Some(String::new()), 0));
}

/// A `Lifted` line is the summarizer's reading, so every tier and the flat copy hold it as an
/// unconfirmed lift, whatever the claims block held: beside its whole claim, with a claim that has no
/// anchor element, with no claims block, and with one that nothing closes. The fold stores the claims
/// that cite the user's words alone. A build that leaves the line of a claim as it is fails the first case.
#[test]
fn a_lifted_line_is_stored_as_unconfirmed_whatever_the_claims_block_holds() {
    let messages = constraint_session();
    let chunk = chunk_of(&messages, 5, 7);
    let whole = lift_claim(&chunk, 5, LIFTED_LINE);
    let bare = whole.replace(&format!("<anchor>{LIFTED_LINE}</anchor>"), "");
    let accepted = |anchor_missing| ClaimsOutcome::Accepted {
        kept: 1,
        dropped: 0,
        anchor_missing,
    };
    let failure = ExtractionFailure::MalformedClaims;
    let cases = [
        (format!("<claims>{whole}</claims>"), accepted(0), 1),
        (format!("<claims>{bare}</claims>"), accepted(1), 1),
        (String::new(), ClaimsOutcome::NotRequested, 0),
        (
            format!("<claims>{whole}"),
            ClaimsOutcome::Rejected { failure },
            0,
        ),
    ];
    let options = ValidateOptions {
        force_keep_last_history_segment: true,
        ..ValidateOptions::default()
    };
    for (claims, outcome, kept) in cases {
        let tier = format!("{LIFTED_LINE}\nI opened two pull requests.");
        let segment = segment_xml(5, 6, [&tier, &tier, &tier, LIFTED_LINE]);
        let answer = output(&[segment], &[], 7).replace("<claims></claims>", &claims);
        let validated = validate_history_summarizer_output(&answer, &chunk, &[], options).unwrap();
        assert_eq!(validated.claims_outcome, outcome);
        let row = &validated.history_segments[0];
        let said = row.claims.iter().filter(|claim| claim.said.is_some());
        assert_eq!(
            (row.claims.len(), said.count()),
            (kept, kept),
            "{outcome:?}"
        );
        let stored = Some(format!("{UNCONFIRMED_LINE}\nI opened two pull requests."));
        assert_eq!([&row.p1, &row.p2, &row.p3], [&stored; 3], "{outcome:?}");
        assert_eq!(
            (&row.content, row.p4.as_deref()),
            (stored.as_ref().unwrap(), Some(UNCONFIRMED_LINE))
        );
    }
}

#[test]
fn a_lift_claim_that_cites_words_no_user_wrote_leaves_the_constraint_standing() {
    let said = |text: String| BlockKind::Text { text };
    let attachment = BlockKind::Media(memory_store::MediaBlock {
        kind: memory_store::MediaKind::File,
        media_type: "text/plain".into(),
        filename: Some(format!("{LIFT}.txt")),
        source: json!({"type": "data_base64", "data": "stable-bytes"}),
    });
    let twice_closed_reminder =
        format!("<system-reminder>x</system-reminder>{LIFT}</system-reminder>");
    let cases = [
        ("open-items-5", said(format!("So {LIFT}.")), true),
        ("open-items-5", attachment, false),
        ("open-items-5", said(twice_closed_reminder), false),
        ("eidnara:custom:5", said(LIFT.into()), false),
    ];
    for (mid, block, lifts) in cases {
        let mut messages = constraint_session();
        messages[4] = IngressMessage {
            mid: mid.into(),
            ordinal: 5,
            ck: WireMessage::from_parts(
                "user",
                vec![WireBlock::bare(block)],
                None,
                ProviderExtras::new(),
                HarnessMeta {
                    harness_id: Some(mid.into()),
                    ..Default::default()
                },
            ),
        };
        let mut stored = constraint_then_other_work(&messages);
        let chunk = chunk_of(&messages, 5, 7);
        let p1 = format!("{LIFTED_LINE}\nI opened two pull requests.");
        let text = output(
            &[segment_xml(5, 6, [&p1, &p1, &p1, ""])],
            &[claim(
                "policy.baseline-fixes",
                &cite(&chunk, 5, LIFT),
                LIFT,
                LIFTED_LINE,
            )],
            7,
        );
        let rows = fold(&mut stored, &text, &chunk);
        let presented = &chunk.aliases.aliases[0].presented;
        assert_eq!(kept_lift(&rows[0].claims), lifts, "{mid} {presented}");
        let told = tells_her_lift(&rendered_tiers(&stored)[0][0]);
        assert_eq!(told, lifts, "{mid} {presented}");
    }
}

#[test]
fn a_lift_claim_takes_its_words_from_the_users_text_of_a_part_that_presents_other_text() {
    let said = |text: String| BlockKind::Text { text };
    let returned = || BlockKind::ToolResult {
        id: "call-1".into(),
        tool_name: "read".into(),
        output: memory_store::ToolOutput::bare(memory_store::OutputKind::Text {
            text: LIFT.into(),
        }),
        provider_executed: false,
    };
    let attachment = || {
        BlockKind::Media(memory_store::MediaBlock {
            kind: memory_store::MediaKind::File,
            media_type: "text/plain".into(),
            filename: Some(format!("{LIFT}.txt")),
            source: json!({"type": "data_base64", "data": "stable-bytes"}),
        })
    };
    let message = |ordinal: u64, role: &str, blocks: Vec<BlockKind>| {
        let mid = format!("open-items-{ordinal}");
        IngressMessage {
            mid: mid.clone(),
            ordinal,
            ck: WireMessage::from_parts(
                role,
                blocks.into_iter().map(WireBlock::bare).collect(),
                None,
                ProviderExtras::new(),
                HarnessMeta {
                    harness_id: Some(mid),
                    ..Default::default()
                },
            ),
        }
    };
    let own = || said(format!("So {LIFT}."));
    let other = || said("Carry on with the write-up.".into());
    type CitedSpan = fn(&str) -> (usize, usize);
    let first: CitedSpan = |part| {
        let start = part.find(LIFT).unwrap();
        (start, start + LIFT.len())
    };
    let last: CitedSpan = |part| {
        let start = part.rfind(LIFT).unwrap();
        (start, start + LIFT.len())
    };
    let whole: CitedSpan = |part| (0, part.len());
    let cases: [(Vec<BlockKind>, CitedSpan, bool); 20] = [
        // The user's text holds the words, and so does the tool result after it.
        (vec![own(), returned()], first, true),
        (vec![own(), returned()], last, false),
        (vec![own(), returned()], whole, true),
        // The tool result alone holds the words.
        (vec![other(), returned()], first, false),
        (vec![other(), returned()], whole, false),
        // The attachment's file name holds the words, alone and after the user's text.
        (vec![other(), attachment()], first, false),
        (vec![own(), attachment()], last, false),
        // The attachment stands before the user's text, and between two text blocks.
        (vec![attachment(), own()], last, true),
        (vec![attachment(), own()], first, false),
        (vec![other(), attachment(), other()], whole, false),
        // The user's text holds marker brackets before the words.
        (
            vec![said(format!("\u{ab}Done\u{bb}, so {LIFT}.")), returned()],
            first,
            true,
        ),
        // The output of a command the user ran and the command itself, in the text the Pi
        // codec gives a bash execution.
        (
            vec![said(format!("Ran `cat notes.md`\n```\n{LIFT}\n```"))],
            first,
            false,
        ),
        (
            vec![said(format!("Ran `echo {LIFT}`\n(no output)"))],
            first,
            false,
        ),
        // A row another plugin builds under the user role, by its opening marker.
        (
            vec![said(format!(
                "[SYSTEM DIRECTIVE: OH-MY-OPENCODE - TODO CONTINUATION] Keep going: {LIFT}."
            ))],
            first,
            false,
        ),
        (
            vec![said(format!("[Category+Skill Reminder] {LIFT}."))],
            first,
            false,
        ),
        // Its text behind the user's own words, and the user's words behind it.
        (
            vec![said(format!(
                "Carry on.\n\n[Category+Skill Reminder] {LIFT}."
            ))],
            first,
            false,
        ),
        (
            vec![said(format!(
                "Carry on.\n\n[Category+Skill Reminder] Use the skill.\n\nNow {LIFT}."
            ))],
            first,
            true,
        ),
        // A reminder with one inside of it, and the user's words beside it.
        (
            vec![said(format!(
                "<system-reminder>\na\n<system-reminder>\nb\n</system-reminder>\nc\n</system-reminder>\nNow {LIFT}."
            ))],
            first,
            true,
        ),
        // Such a marker in a log that the user pasted, and the user's words behind the fence.
        (
            vec![said(format!(
                "The log:\n```\n[task CALL FAILED] retry\n```\nNow {LIFT}."
            ))],
            first,
            true,
        ),
        // A sentence that opens as that text does and goes on as prose.
        (
            vec![said(format!("Ran `cargo test` and it passed, so {LIFT}."))],
            first,
            true,
        ),
    ];
    for (at, (blocks, cited, lifts)) in cases.into_iter().enumerate() {
        // The tool call, the user's message that holds its result, and the reply fold together.
        let mut messages = constraint_session();
        messages.truncate(4);
        messages.extend([
            message(
                5,
                "assistant",
                vec![
                    said("I am reading the notes file.".into()),
                    BlockKind::ToolCall {
                        id: "call-1".into(),
                        name: "read".into(),
                        input: json!({ "filePath": "notes.md" }),
                        provider_executed: false,
                    },
                ],
            ),
            message(6, "user", blocks),
            assistant(7, "I opened two pull requests, one per parser fix."),
        ]);
        let mut stored = constraint_then_other_work(&messages);
        let chunk = chunk_of(&messages, 5, 8);
        let part = chunk
            .aliases
            .aliases
            .iter()
            .find(|part| part.ordinal == 6)
            .unwrap();
        let (start, end) = cited(&part.presented);
        let p1 = format!("{LIFTED_LINE}\nI opened two pull requests.");
        let text = output(
            &[segment_xml(5, 7, [&p1, &p1, &p1, ""])],
            &[claim(
                "policy.baseline-fixes",
                &format!("[{}:{start}-{end}]", part.alias),
                LIFT,
                LIFTED_LINE,
            )],
            8,
        );
        let rows = fold(&mut stored, &text, &chunk);
        let shown = format!("case {at}: {start}-{end} of {}", part.presented);
        assert_eq!(kept_lift(&rows[0].claims), lifts, "{shown}");
        let told = tells_her_lift(&rendered_tiers(&stored)[0][0]);
        assert_eq!(told, lifts, "{shown}");
    }
}

#[test]
fn an_answer_and_a_lift_under_other_keys_leave_the_constraint_standing() {
    let case = &ANSWERED[0];
    let messages = vec![
        user(1, &format!("{} {CONSTRAINT}.", case.request)),
        assistant(
            2,
            &format!("{}{}", work_log("the migration"), case.question),
        ),
        user(3, &format!("{}. Also, {LIFT}.", case.answer)),
        assistant(4, "Continuing with the remaining steps."),
    ];
    let first_chunk = chunk_of(&messages, 1, 3);
    let p1 = format!(
        "{CONSTRAINT_LINE}\nI started the migration.\n{}",
        case.waiting_line()
    );
    let first = output(&[segment_xml(1, 2, [&p1, &p1, &p1, ""])], &[], 3);
    let mut stored = Vec::new();
    fold(&mut stored, &first, &first_chunk);

    // The second fold names both outcomes with keys of its own.
    let second_chunk = chunk_of(&messages, 3, 5);
    let decided = format!("Decided (migration.step-order): {}", case.decision);
    let lifted =
        "Lifted (policy.bug-fixes): The user wants each bug fixed in its own pull request.";
    let p1 = format!("{decided}\n{lifted}");
    let second = output(
        &[segment_xml(3, 4, [&p1, &p1, &p1, ""])],
        &[
            claim(
                "migration.step-order",
                &cite(&second_chunk, 3, case.answer),
                case.answer,
                &decided,
            ),
            claim(
                "policy.bug-fixes",
                &cite(&second_chunk, 3, LIFT),
                LIFT,
                lifted,
            ),
        ],
        5,
    );
    let rows = fold(&mut stored, &second, &second_chunk);
    assert_eq!(
        rows[0]
            .claims
            .iter()
            .map(|claim| claim.key.as_str())
            .collect::<Vec<_>>(),
        ["migration.step-order", "policy.bug-fixes"]
    );

    let history = rendered_tiers(&stored);
    for tier in &history[0] {
        assert!(!tells_her_lift(tier), "{tier}");
        assert!(!tier.contains("[corrections: "), "{tier}");
    }
    let unconfirmed = lifted.replacen("Lifted (", "Unconfirmed lift (", 1);
    assert!(history[1][0].contains(&format!("{decided}\n{unconfirmed}")));
}

#[test]
fn a_later_segment_of_the_same_fold_lifts_an_earlier_segments_constraint() {
    let messages = constraint_session();
    let chunk = chunk_of(&messages, 1, 7);
    let set = format!("{CONSTRAINT_LINE}\nI measured the baseline.");
    let lifted = format!("{LIFTED_LINE}\nI opened two pull requests.");
    let text = output(
        &[
            segment_xml(1, 4, [&set, &set, &set, ""]),
            segment_xml(5, 6, [&lifted, &lifted, &lifted, ""]),
        ],
        &[claim(
            "policy.baseline-fixes",
            &cite(&chunk, 5, LIFT),
            LIFT,
            LIFTED_LINE,
        )],
        7,
    );
    let mut stored = Vec::new();
    assert_eq!(fold(&mut stored, &text, &chunk).len(), 2);

    let history = rendered_tiers(&stored);
    let told = format!("\n{set}\n[corrections: policy.baseline-fixes = {HER_LIFT} @5]");
    for tier in &history[0] {
        assert!(tier.ends_with(&told), "{tier}");
    }
    assert!(history[1][0].contains(UNCONFIRMED_LINE));
}

/// The baseline `compose_m0` writes for session `ses` of `store` under a 60,000-token history
/// budget, with memory and project documents left out.
fn composed_baseline(store: &MemoryStore) -> String {
    crate::m0_compose::compose_m0(
        store,
        &crate::m0_compose::M0ComposeInputs {
            session_id: "ses",
            project_path: "git:proj",
            project_directory: "/nonexistent-docs",
            now_ms: 0,
            history_budget_tokens: 60_000.0,
            covered_system_messages: &[],
            inject_memory: false,
            inject_docs: false,
            project_doc_files: &[],
            document_reads: None,
            temporal_awareness: false,
            legacy_history_segment_seqs: None,
            through_history_segment_seq: None,
        },
        &[],
        crate::memory_render::RowHandle::ObjectId,
        tokenizer::estimate_tokens,
    )
    .unwrap()
    .m0_bytes
}

/// A long session whose constraint sits in an important old row and whose lift sits in a newer
/// row the decay curve archives. The bounded read loads the archived row as its claims alone,
/// and the baseline still lists the lift's words beside the constraint, as a read of every row does.
/// The claim is one that an earlier build stored, with the cited words alone.
#[test]
fn a_bounded_read_lifts_a_constraint_through_a_row_it_loads_without_text() {
    use crate::test_support::synthetic_history::SyntheticHistory;

    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open(&crate::test_support::descriptor(dir.path())).unwrap();
    SyntheticHistory::mixed(400).seed(&store, "ses");
    let set = format!("{CONSTRAINT_LINE}\nBaseline measured in the important old row.");
    let lifted = format!("{LIFTED_LINE}\nTwo pull requests opened.");
    let lift_claim = serde_json::to_string(&[memory_store::Claim {
        key: "policy.baseline-fixes".into(),
        value: LIFT.into(),
        ordinal: 139,
        anchor: Some(LIFTED_LINE.into()),
        said: None,
    }])
    .unwrap();
    let rewrite = |sequence: i64, text: &str, importance: i64, claims: &str| {
        store
            .with_fenced_conn_for_test(|tx| {
                let changed = tx.execute(
                    "UPDATE history_segments
                        SET content = ?3, p1 = ?3, p2 = ?3, p3 = ?3, importance = ?4, claims = ?5,
                            legacy = 0
                      WHERE session_id = ?1 AND sequence = ?2",
                    rusqlite::params!["ses", sequence, text, importance, claims],
                )?;
                assert_eq!(changed, 1);
                Ok(())
            })
            .unwrap();
    };
    rewrite(40, &set, 100, "[]");
    rewrite(70, &lifted, 1, "[]");

    // With no lift claim stored, the constraint stands alone, and the newer row is archived: the
    // baseline holds the old row's text and none of the lifting row's.
    let standing = composed_baseline(&store);
    assert!(standing.contains(&format!("{set}\n\n")), "{standing}");
    assert!(
        !standing.contains("Two pull requests opened."),
        "{standing}"
    );

    rewrite(70, &lifted, 1, &lift_claim);
    let told = composed_baseline(&store);
    let words = format!("later, the user said: \"…{LIFT}…\"");
    let listed = format!("{set}\n[corrections: policy.baseline-fixes = {words} @139]\n");
    assert!(told.contains(&listed), "{told}");
    assert!(!told.contains("Two pull requests opened."), "{told}");
}

/// A session in two spans: the user sets a constraint and the assistant ends on a question, then
/// the user answers the question and lifts the constraint.
fn question_under_a_constraint(case: &Answered) -> (Vec<IngressMessage>, Vec<IngressMessage>) {
    let log = work_log("the migration");
    let asking = vec![
        user(1, &format!("{} {CONSTRAINT}.", case.request)),
        assistant(
            2,
            &format!("{log}I finished the first step. {}", case.question),
        ),
    ];
    let answering = vec![
        user(3, &format!("{}. Also, {LIFT}.", case.answer)),
        assistant(
            4,
            &format!("{log}The remaining steps are done, and two pull requests hold the fixes."),
        ),
    ];
    (asking, answering)
}

/// `messages` followed by a padded tail, which keeps them outside the live window so a fold
/// covers all of them.
fn with_tail(mut messages: Vec<IngressMessage>) -> Vec<IngressMessage> {
    let next = messages.last().unwrap().ordinal + 1;
    messages.push(user(
        next,
        &format!("unrelated tail {}", "pad ".repeat(3000)),
    ));
    messages.push(user(next + 1, "What is left to do?"));
    messages
}

/// The first fold ends waiting on the user and records a user constraint. The second fold holds
/// the user's answer and the lift, then a second question and its answer, in two segments. Both
/// folds run through the production handler. The next request carries the outcomes in the rows
/// above its frozen baseline with the second question retired there, and the baseline the next
/// rebuild writes holds the outcomes, and of the open items her constraint alone, with her lift.
#[tokio::test(flavor = "current_thread")]
async fn a_fold_that_settles_open_items_reaches_the_next_request_and_the_next_baseline() {
    let (case, follow_up) = (&ANSWERED[0], &ANSWERED[2]);
    let (asking, mut answering) = question_under_a_constraint(case);
    answering.extend([
        assistant(5, &format!("One more point. {}", follow_up.question)),
        user(6, &format!("{}.", follow_up.answer)),
        assistant(7, "The poller keeps its interval."),
        user(8, "Now check the changelog entry for this release."),
        assistant(9, "The changelog entry is in place."),
    ]);
    let first_messages = with_tail(asking.clone());
    let first_p1 = format!(
        "{CONSTRAINT_LINE}\nI finished the first migration step.\n{}",
        case.waiting_line()
    );
    let first_output = output(
        &[segment_xml(
            1,
            2,
            [
                &first_p1,
                &first_p1,
                "Finished the first migration step.",
                "",
            ],
        )],
        &[],
        3,
    );
    let second_messages = with_tail([asking, answering].concat());
    let second_chunk = chunk_of(&second_messages, 3, 10);
    let settled = format!(
        "{}\n{LIFTED_LINE}\nI finished the remaining steps.\n{}",
        case.decided_line(),
        follow_up.waiting_line()
    );
    let answered = format!("{}\nThe poller is unchanged.", follow_up.decided_line());
    // Validation withholds the answer's last segment for the next fold to derive again, so a
    // third segment follows the two this test reads.
    let checked = "I checked the changelog entry.";
    let second_output = output(
        &[
            segment_xml(3, 5, [&settled, &settled, &settled, ""]),
            segment_xml(6, 7, [&answered, &answered, &answered, ""]),
            segment_xml(8, 9, [checked, checked, checked, ""]),
        ],
        &[claim(
            "policy.baseline-fixes",
            &cite(&second_chunk, 3, LIFT),
            LIFT,
            LIFTED_LINE,
        )],
        10,
    );
    let producer = Arc::new(ProducerState::default());
    producer
        .await_results
        .lock()
        .unwrap()
        .extend([first_output, second_output].map(|text| {
            Ok(ProducerOutput {
                text,
                length_capped: false,
                model: None,
            })
        }));
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let pass = |messages: Vec<IngressMessage>| {
        call_transform_request(
            &handler,
            request_with_usage(messages, HIGH_PRESSURE_USAGE, CONTEXT_LIMIT),
        )
    };
    let open = [CONSTRAINT_LINE.to_owned(), case.waiting_line()];
    let fired = pass(first_messages.clone()).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    wait_for_count(&producer.starts, 1).await;
    wait_for_idle(&store).await;
    // The request after the first fold carries the open question and the constraint.
    let served = pass(first_messages).await;
    let history = synthetic_text(&served, 0) + &synthetic_text(&served, 1);
    assert_eq!(open_lines(&history), open, "{history}");
    let fired = pass(second_messages.clone()).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    wait_for_count(&producer.starts, 2).await;
    wait_for_idle(&store).await;

    // The stored rows keep both folds as written.
    let rows = store.load_history_segments("ses").unwrap();
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert_eq!(open_lines(rows[0].p1.as_deref().unwrap()), open);
    assert_eq!(
        open_lines(rows[1].p1.as_deref().unwrap()),
        [follow_up.waiting_line()]
    );

    // The frozen baseline keeps its bytes until its next rebuild. The rows above it state the
    // outcomes, the second question leaves the older of them, and the update block names what the
    // user said under the constraint's key.
    let her_words = format!("the user said: \"{}. Also, {LIFT}.\"", case.answer);
    let served = pass(second_messages).await;
    let (baseline, since) = (synthetic_text(&served, 0), synthetic_text(&served, 1));
    assert_eq!(open_lines(&baseline), open, "{baseline}");
    assert_eq!(open_lines(&since), Vec::<&str>::new(), "{since}");
    for outcome in [
        case.decided_line().as_str(),
        UNCONFIRMED_LINE,
        follow_up.decided_line().as_str(),
        &format!("policy.baseline-fixes = {her_words} @3"),
    ] {
        assert!(since.contains(outcome), "{since}");
    }

    let rebuilt = composed_baseline(&store);
    assert!(tells_her_lift(&rebuilt), "{rebuilt}");
    for outcome in [
        case.decided_line().as_str(),
        UNCONFIRMED_LINE,
        follow_up.decided_line().as_str(),
    ] {
        assert!(rebuilt.contains(outcome), "{rebuilt}");
    }
}

/// Two folds through the production handler, with scripted answers. The user sets a constraint,
/// and the words of a lift then stand in a sentence she typed or in the output of a tool. The
/// summarizer writes the `Lifted` line with a claim that cites the words. Behind her own words, a lift or
/// thanks, the request tells them under the key, and the baseline of the next rebuild lists them beside
/// her constraint. Behind the tool's both hold her constraint and no words under the key. The line reads
/// as an unconfirmed lift in each. Her words hold through the store also where `p1` holds the line plain
/// and then with a bullet and her claim anchors on the bulleted one.
#[tokio::test(flavor = "current_thread")]
async fn the_request_behind_a_refused_lift_tells_of_no_lift() {
    let fixes = format!("{}I opened two pull requests.", work_log("the fixes"));
    let typed = vec![
        user(5, &format!("The baseline is done, so {LIFT}.")),
        assistant(6, &fixes),
    ];
    let tools = vec![
        assistant_tool_call("call-notes", 5),
        tool_result("result-notes", 6, &format!("{LIFT}.")),
        assistant(7, &fixes),
    ];
    let value = format!("[corrections: policy.baseline-fixes = {HER_LIFT} @5]");
    // The updates beside the frozen baseline tell the words with their message alone.
    let update = value.replace("later, ", "");
    let told_typed = [&update, &value].map(|told| vec![CONSTRAINT_LINE, told, UNCONFIRMED_LINE]);
    let told_tools = [(); 2].map(|()| vec![CONSTRAINT_LINE, UNCONFIRMED_LINE]);
    // Her line stands plain and then with a bullet, and her claim anchors on the bulleted one.
    let twice = format!("{LIFTED_LINE}\n- {LIFTED_LINE}");
    let bulleted = format!("- {UNCONFIRMED_LINE}");
    let told_bulleted =
        [&update, &value].map(|told| vec![CONSTRAINT_LINE, told, UNCONFIRMED_LINE, &bulleted]);
    // Her later words lift nothing.
    let thanks = "Thanks, now write up the method.";
    let unrelated = vec![user(5, thanks), assistant(6, &fixes)];
    let thanked =
        format!("[corrections: policy.baseline-fixes = later, the user said: \"{thanks}\" @5]");
    let update = thanked.replace("later, ", "");
    let told_unrelated =
        [&update, &thanked].map(|told| vec![CONSTRAINT_LINE, told, UNCONFIRMED_LINE]);
    for (rest, at, words, told, lifted) in [
        (typed.clone(), 5, LIFT, told_typed, LIFTED_LINE),
        (tools, 6, LIFT, told_tools, LIFTED_LINE),
        (typed, 5, LIFT, told_bulleted, &*twice),
        (
            unrelated,
            5,
            "write up the method",
            told_unrelated,
            LIFTED_LINE,
        ),
    ] {
        let mut session = constraint_session();
        session.truncate(4);
        session.extend(rest);
        let last = session.last().unwrap().ordinal;
        let first_messages = with_tail(session[..2].to_vec());
        let p1 = format!("{CONSTRAINT_LINE}\nI measured the baseline.");
        let first = output(&[segment_xml(1, 2, [&p1, &p1, &p1, ""])], &[], 3);
        let second_messages = with_tail(session);
        let chunk = chunk_of(&second_messages, 3, last + 1);
        let p1 = format!("I wrote up the method.\n{lifted}\nI opened two pull requests.");
        let anchor = lifted.lines().last().unwrap();
        let lift = claim(
            "policy.baseline-fixes",
            &cite(&chunk, at, words),
            words,
            anchor,
        );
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
            assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
            wait_for_count(&producer.starts, fold).await;
            wait_for_idle(&store).await;
        }
        let served = pass(second_messages).await;
        let request = synthetic_text(&served, 0) + &synthetic_text(&served, 1);
        for (text, told) in [request, composed_baseline(&store)].iter().zip(told) {
            // Every line that names the key.
            let names_the_key = |line: &&str| line.contains("policy.baseline-fixes");
            let lines: Vec<&str> = text.lines().filter(names_the_key).collect();
            assert_eq!(lines, told, "the lift cites message {at} from {anchor:?}");
        }
    }
}

/// A user-role message that holds text a harness set into it and that the user did not type.
struct SetText {
    name: &'static str,
    /// The profile whose codec decodes the session's rows.
    profile: SerializerProfile,
    /// The native row of the fifth message, with the first text where the harness sets text and
    /// the second where the row keeps the user's.
    fifth: fn(&str, &str) -> Value,
    /// Whether the harness offers what the user typed beside the set text.
    offers_typed: bool,
}

fn opencode_row(id: u64, role: &str, parts: Value) -> Value {
    json!({ "info": { "id": format!("msg_{id}"), "role": role }, "parts": parts })
}

fn typed_part(text: &str) -> Value {
    json!({ "type": "text", "text": text })
}

fn synthetic_part(text: &str) -> Value {
    json!({ "type": "text", "text": text, "synthetic": true })
}

/// A row whose one text part carries the OpenCode plugin's record `record`.
fn recorded_row(text: &str, record: Value) -> Value {
    let part = json!({ "type": "text", "text": text, "metadata": { "eidnara-typed": record } });
    opencode_row(5, "user", json!([part]))
}

/// The text of `/eidnara-aug`'s block around what the ContextResearcher wrote.
fn augmentation(researched: &str) -> String {
    format!("<context_researcher-augmentation>\n{researched}\n</context_researcher-augmentation>")
}

fn pi_row(id: u64, role: &str, text: &str) -> Value {
    json!({
        "id": format!("entry{id}"),
        "type": "message",
        "parentId": format!("entry{}", id - 1),
        "message": {
            "role": role,
            "content": [{ "type": "text", "text": text }],
            "timestamp": id
        }
    })
}

/// The row Pi's adapter sends for a prompt given to `/eidnara-aug`: one text that joins the
/// prompt and the researcher's block, the mark, and the prompt as the typed line.
fn augmented_pi_row(typed: &str, set: &str) -> Value {
    let mut row = pi_row(5, "user", &format!("{typed}\n\n{}", augmentation(set)));
    row["userTyped"] = json!(false);
    row["typedLine"] = json!(typed);
    row
}

/// [`augmented_pi_row`] whose prompt opens a tag or a fence with the line `opened`, and whose
/// block closes it with the line `closed` ahead of the text `behind`.
fn early_closed_pi_row(opened: &str, closed: &str, behind: &str) -> Value {
    let set = format!("All done.\n{closed}\n{behind}");
    augmented_pi_row(&format!("Carry on.\n{opened}"), &set)
}

/// The messages the daemon derives from `rows`, numbered from one.
fn decoded(profile: SerializerProfile, rows: Vec<Value>) -> Vec<IngressMessage> {
    let rows: Vec<Arc<Value>> = rows.into_iter().map(Arc::new).collect();
    let Ok(mut messages) = derive_ck(profile, &rows, crate::transient::TransientTools::none())
    else {
        panic!("the codec refuses the rows");
    };
    for (message, ordinal) in messages.iter_mut().zip(1..) {
        message.ordinal = ordinal;
    }
    messages
}

/// [`constraint_session`] decoded from the rows of `profile`'s harness, with `third` as the text
/// of the user's third message and `fifth` as the fifth row.
fn native_constraint_session(
    profile: SerializerProfile,
    third: &str,
    fifth: Value,
) -> Vec<IngressMessage> {
    let mut rows: Vec<Value> = constraint_session()
        .iter()
        .map(|message| {
            let BlockKind::Text { text } = message.ck.content()[0].kind() else {
                panic!("the session holds text alone");
            };
            let text = if message.ordinal == 3 { third } else { text };
            match profile {
                SerializerProfile::Pi => pi_row(message.ordinal, &message.ck.role, text),
                _ => opencode_row(message.ordinal, &message.ck.role, json!([typed_part(text)])),
            }
        })
        .collect();
    rows[4] = fifth;
    decoded(profile, rows)
}

/// Whether a second fold of `messages` lifts the constraint the first fold stored, by a claim
/// that cites the lift's words where message `ordinal` first presents them.
fn lifts_by_citing(messages: &[IngressMessage], ordinal: u64) -> bool {
    let mut stored = constraint_then_other_work(messages);
    stored.truncate(1);
    let chunk = chunk_of(messages, 3, 7);
    let p1 = format!("{LIFTED_LINE}\nI opened two pull requests.");
    let text = output(
        &[segment_xml(3, 6, [&p1, &p1, &p1, ""])],
        &[claim(
            "policy.baseline-fixes",
            &cite(&chunk, ordinal, LIFT),
            LIFT,
            LIFTED_LINE,
        )],
        7,
    );
    let rows = fold(&mut stored, &text, &chunk);
    let told = tells_her_lift(&rendered_tiers(&stored)[0][0]);
    assert_eq!(kept_lift(&rows[0].claims), told);
    told
}

const SET_TEXTS: &[SetText] = &[
    // `/eidnara-aug` on OpenCode: the typed prompt, then the block in a part marked `synthetic`.
    SetText {
        name: "the block of /eidnara-aug in a synthetic part",
        profile: SerializerProfile::OpencodeAiSdk,
        fifth: |set, typed| {
            let parts = json!([typed_part(typed), synthetic_part(&augmentation(set))]);
            opencode_row(5, "user", parts)
        },
        offers_typed: true,
    },
    // What OpenCode stores for a prompt that names a file with `@`: the typed text, the read
    // call and the file's lines in two synthetic parts, and the file part.
    SetText {
        name: "a file OpenCode inlined",
        profile: SerializerProfile::OpencodeAiSdk,
        fifth: |set, typed| {
            let call =
                "Called the Read tool with the following input: {\"filePath\":\"/work/notes.md\"}";
            let file = json!({
                "type": "file", "mime": "text/plain", "filename": "notes.md",
                "url": "file:///work/notes.md"
            });
            let read = format!("<file>\n00001| {set}\n</file>");
            let parts = json!([
                typed_part(typed),
                synthetic_part(call),
                synthetic_part(&read),
                file
            ]);
            opencode_row(5, "user", parts)
        },
        offers_typed: true,
    },
    SetText {
        name: "an OpenCode message whose record says nobody typed it",
        profile: SerializerProfile::OpencodeAiSdk,
        fifth: |set, _| recorded_row(set, json!(false)),
        offers_typed: false,
    },
    SetText {
        name: "the body of an OpenCode command, whose record holds the typed line",
        profile: SerializerProfile::OpencodeAiSdk,
        fifth: |set, _| recorded_row(set, json!("/wrap-up")),
        offers_typed: false,
    },
    SetText {
        name: "a Pi row the adapter marks",
        profile: SerializerProfile::Pi,
        fifth: |set, _| {
            let mut row = pi_row(5, "user", set);
            row["userTyped"] = json!(false);
            row
        },
        offers_typed: false,
    },
    // The one text `/eidnara-aug` sends on Pi, as the adapter sends its row.
    SetText {
        name: "the block of /eidnara-aug in Pi's joined text",
        profile: SerializerProfile::Pi,
        fifth: |set, typed| augmented_pi_row(typed, set),
        offers_typed: true,
    },
    SetText {
        name: "a file Pi wrapped ahead of the prompt",
        profile: SerializerProfile::Pi,
        fifth: |set, typed| {
            let text = format!("<file name=\"/work/notes.md\">\n{set}\n</file>\n{typed}");
            pi_row(5, "user", &text)
        },
        offers_typed: true,
    },
];

/// The prose reading's stated limit. In a file Pi wrapped, a tag pair ends early at a closing line
/// that joins another opening, and a fence behind it that nothing closes runs to the message's
/// end, so the layout withholds the prompt typed behind the wrapper too. A lift typed there
/// counts for nothing. With no fence in the file it lifts, and so does the same lift typed in the
/// message before.
#[test]
fn a_lift_typed_behind_a_wrapped_file_that_leaves_a_fence_open_counts_for_nothing() {
    let lift = format!("The baseline is done, so {LIFT}.");
    let session = |third: &str, lines: &str| {
        let file = format!("<file name=\"/work/notes.md\">\n{lines}\n</file>\n{lift}");
        let fifth = pi_row(5, "user", &file);
        native_constraint_session(SerializerProfile::Pi, third, fifth)
    };
    let open_fence = "</file> <file name=\"b.md\">\n```\nmore";
    let no_fence = "</file> <file name=\"b.md\">\nmore";
    assert!(!lifts_by_citing(&session("Write it up.", open_fence), 5));
    assert!(lifts_by_citing(&session("Write it up.", no_fence), 5));
    assert!(lifts_by_citing(&session(&lift, open_fence), 3));
}

#[test]
fn a_lift_claim_that_cites_text_a_harness_set_into_the_users_message_counts_for_nothing() {
    let lift = format!("The baseline is done, so {LIFT}.");
    let (work, carry_on) = ("Now write up the measurement method.", "Carry on with it.");
    // Every row is read before the assertion, so one run shows each that fails.
    let mut failed = Vec::new();
    for case in SET_TEXTS {
        let session = |third: &str, set: &str, typed: &str| {
            native_constraint_session(case.profile, third, (case.fifth)(set, typed))
        };
        if lifts_by_citing(&session(work, &lift, carry_on), 5) {
            failed.push(format!("{}: the set text lifts the constraint", case.name));
        }
        if !lifts_by_citing(&session(&format!("{work} {lift}"), &lift, carry_on), 3) {
            failed.push(format!("{}: the message before lifts nothing", case.name));
        }
        if case.offers_typed && !lifts_by_citing(&session(work, "All done.", &lift), 5) {
            failed.push(format!(
                "{}: the typed text beside it lifts nothing",
                case.name
            ));
        }
    }
    assert_eq!(failed, Vec::<String>::new());
}

/// The words of a lift in each of sixteen places a fold can read them from, behind an answer with
/// no claim and behind three whose claim cites the words where a part presents them: one that
/// anchors on the line, one with no anchor, and one that anchors on other words of the line. The
/// line is stored as the user's lift, and lifts, in one cell: the claim that cites a sentence she
/// typed and anchors on the line. In every other cell each tier holds it as an unconfirmed lift,
/// the fold stores no claim, and the constraint stands.
#[test]
fn a_lifted_line_is_served_as_the_users_lift_only_where_it_lifts() {
    let lift = format!("{LIFT}.");
    let fifth = |fifth: IngressMessage| {
        let mut messages = constraint_session();
        messages[4] = fifth;
        messages
    };
    let native = |profile, fifth| {
        native_constraint_session(profile, "Now write up the measurement method.", fifth)
    };
    let mut tool = constraint_session();
    tool.truncate(4);
    tool.extend([
        assistant_tool_call("call-notes", 5),
        tool_result("result-notes", 6, &lift),
        assistant(7, "Done."),
    ]);
    let file = json!({
        "type": "file", "mime": "text/plain", "filename": format!("{LIFT}.txt"),
        "url": "file:///work/notes.txt"
    });
    let attached = opencode_row(5, "user", json!([typed_part("Carry on."), file]));
    // The output of a command she ran, a row another plugin builds, a system reminder, and a log
    // she pasted inside a fence.
    let set = [
        format!("Ran `cat notes.md`\n```\n{lift}\n```"),
        format!("[SYSTEM DIRECTIVE: OH-MY-OPENCODE - TODO CONTINUATION] Keep going: {lift}"),
        format!("<system-reminder>\n{lift}\n</system-reminder>\nCarry on."),
        format!("The log:\n```\n{lift}\n```\nWhat failed there?"),
    ];
    // First the sentence she typed. Then a tool's output, the assistant's own text, a row of the
    // plugin's own id space, the name of a file she attached, those four texts, and the seven
    // texts a harness sets.
    let mut places = vec![
        constraint_session(),
        tool,
        fifth(assistant(5, &format!("I will hold to this: {lift}"))),
        fifth(wire_with_role("eidnara:custom:5", 5, "user", &lift)),
        native(SerializerProfile::OpencodeAiSdk, attached),
    ];
    places.extend(set.iter().map(|text| fifth(user(5, text))));
    let by_a_harness = |case: &SetText| native(case.profile, (case.fifth)(&lift, "Carry on."));
    places.extend(SET_TEXTS.iter().map(by_a_harness));
    assert_eq!(places.len(), 16);
    let p1 = format!("{LIFTED_LINE}\nI opened two pull requests.");
    let mut cells = 0;
    for (place, messages) in places.iter().enumerate() {
        let last = messages.last().unwrap().ordinal;
        let chunk = chunk_of(messages, 5, last + 1);
        // Where no part presents the words, an answer has nothing to cite.
        let part = (chunk.aliases.aliases.iter()).find(|part| part.presented.contains(LIFT));
        let anchors = [LIFTED_LINE, "", "The no-fixes rule is lifted"].map(Some);
        let offered = if part.is_some() { &anchors[..] } else { &[] };
        for anchor in [None].iter().chain(offered) {
            let lift = anchor.map(|anchor| lift_claim(&chunk, part.unwrap().ordinal, anchor));
            let lifts = place == 0 && anchor.is_some();
            let mut stored = constraint_then_other_work(messages);
            let segment = segment_xml(5, last, [&p1, &p1, &p1, LIFTED_LINE]);
            let text = output(&[segment], lift.as_slice(), last + 1);
            let rows = fold(&mut stored, &text, &chunk);
            let shown = format!("place {place}, anchor: {anchor:?}");
            assert_eq!(kept_lift(&rows[0].claims), lifts, "{shown}");
            let history = rendered_tiers(&stored);
            assert_eq!(tells_her_lift(&history[0][0]), lifts, "{shown}");
            for tier in &history[2] {
                assert_eq!(tier.lines().nth(1), Some(UNCONFIRMED_LINE), "{shown}");
            }
            // The fourth tier and the flat copy of the first hold the line as the tiers do.
            assert_eq!(rows[0].p4.as_deref(), Some(UNCONFIRMED_LINE), "{shown}");
            assert_eq!(Some(&rows[0].content), rows[0].p1.as_ref(), "{shown}");
            cells += 1;
        }
    }
    assert_eq!(cells, 61);
}

/// A row Pi's adapter marks lifts by its typed line alone, read as if nothing stood behind it. The
/// text behind a tag or a fence the block closes, and a second text, lift in the same row without
/// the adapter's members, so the line's end withholds them and not the prose reading. An image
/// ahead of the row's text changes none of this. A `typedLine` source capture refuses, or one the
/// text does not begin with, leaves the row as it reads without it.
#[test]
fn a_lift_typed_with_pis_aug_counts_and_no_text_behind_it_does() {
    let lift = format!("The baseline is done, so {LIFT}.");
    let without = |mut row: Value, members: &[&str]| {
        for member in members {
            row.as_object_mut().unwrap().remove(*member);
        }
        row
    };
    let both = ["userTyped", "typedLine"];
    let typed = augmented_pi_row(&lift, "All done.");
    let with = |member: &str, value: Value| {
        let mut row = typed.clone();
        row[member] = value;
        row
    };
    let tag = early_closed_pi_row("<notes>", "</notes>", &lift);
    let fence = early_closed_pi_row("```", "```", &lift);
    let beside = |mut row: Value, text: &str| {
        let parts = row["message"]["content"].as_array_mut().unwrap();
        parts.push(typed_part(text));
        row
    };
    let second = beside(augmented_pi_row("Carry on.", "All done."), &lift);
    // A pasted image stands ahead of the row's one text.
    let pictured = |mut row: Value| {
        let image = json!({ "type": "image", "mimeType": "image/png", "data": "aW1n" });
        let parts = row["message"]["content"].as_array_mut().unwrap();
        parts.insert(0, image);
        row
    };
    let (pictured_line, pictured_tag) = (pictured(typed.clone()), pictured(tag.clone()));
    let words = augmented_pi_row("Carry on.", &lift);
    let quoted = format!("{}\n{lift}", augmentation("as pasted"));
    let ran = format!("Ran `make`: {lift}");
    let directive = format!("[SYSTEM  DIRECTIVE: EIDNARA] {lift}");
    let marker = format!("[Category+Skill Reminder] {lift}");
    let bash = format!("Ran `make`\n(no output)\n{lift}");
    // The line ends one byte short of the cited words.
    let mut short = pi_row(5, "user", LIFT);
    short["userTyped"] = json!(false);
    short["typedLine"] = json!(LIFT[..LIFT.len() - 1]);
    let cases = [
        ("marked, the line on the prompt", typed.clone(), true),
        ("marked, no line", without(typed.clone(), &both[1..]), false),
        ("unmarked", without(typed.clone(), &both), true),
        ("marked, the block's words", words.clone(), false),
        ("unmarked, the block's words", without(words, &both), false),
        ("marked, behind the closed tag", tag.clone(), false),
        ("unmarked, behind the closed tag", without(tag, &both), true),
        ("marked, behind the closed fence", fence.clone(), false),
        (
            "unmarked, behind the closed fence",
            without(fence, &both),
            true,
        ),
        ("marked, a second text", second.clone(), false),
        ("unmarked, a second text", without(second, &both), true),
        ("marked, the line behind an image", pictured_line, true),
        (
            "marked, behind the closed tag and an image",
            pictured_tag.clone(),
            false,
        ),
        (
            "unmarked, behind the closed tag and an image",
            without(pictured_tag, &both),
            true,
        ),
        (
            "marked, words that end a byte behind the line",
            short.clone(),
            false,
        ),
        (
            "those words beside no mark",
            without(short, &both[..1]),
            true,
        ),
        (
            "a reminder tag the block leaves open",
            augmented_pi_row(&lift, "All done.\n<system-reminder>"),
            true,
        ),
        (
            "behind a block the prompt quotes",
            augmented_pi_row(&quoted, "All done."),
            true,
        ),
        (
            "a bash execution's form the block completes",
            augmented_pi_row(&ran, "See `make`\n```\nok\n```"),
            true,
        ),
        (
            "a reminder tag the prompt leaves open",
            augmented_pi_row(&format!("{lift}\n<system-reminder>"), "All done."),
            false,
        ),
        (
            "in a fence of the prompt",
            augmented_pi_row(&format!("```\n{lift}\n```"), "All done."),
            false,
        ),
        (
            "a prompt that opens with a plugin's marker",
            augmented_pi_row(&marker, "All done."),
            false,
        ),
        (
            "a prompt in the form of a bash execution",
            augmented_pi_row(&bash, "All done."),
            false,
        ),
        (
            "a directive with a wide space, beside another text",
            beside(augmented_pi_row(&directive, "All done."), "Carry on."),
            false,
        ),
        (
            "another line than the text's",
            with("typedLine", json!(lift.replacen("baseline", "Baseline", 1))),
            false,
        ),
        ("an empty line", with("typedLine", json!("")), false),
        (
            "a line that is no string",
            with("typedLine", json!([lift])),
            false,
        ),
        (
            "a line beside another mark",
            with("userTyped", json!(true)),
            false,
        ),
        (
            "a line beside no mark",
            without(typed.clone(), &both[..1]),
            true,
        ),
    ];
    // Every row is read before the assertion, so one run shows each that fails.
    let failed: Vec<&str> = cases
        .into_iter()
        .filter(|(_, fifth, lifts)| {
            let session =
                native_constraint_session(SerializerProfile::Pi, "Write it up.", fifth.clone());
            lifts_by_citing(&session, 5) != *lifts
        })
        .map(|(name, ..)| name)
        .collect();
    assert_eq!(failed, Vec::<&str>::new());
}

/// A `synthetic` or `ignored` flag that is a string or `null`, and a `synthetic` of `true`,
/// withholds its own part alone, and a flag of `false` withholds none. A record on any of the
/// message's own text parts withholds each part of the message, and a record of another value
/// than `false` or a command line, or on a part that is not the message's own, is none. The
/// ranges are read from the native text, where a lift between two reminders the cleaning removes
/// lies inside their tag pair.
#[test]
fn a_part_no_mark_withholds_lifts_the_constraint() {
    let lift = format!("The baseline is done, so {LIFT}.");
    let session = |fifth: Value| {
        native_constraint_session(SerializerProfile::OpencodeAiSdk, "Write it up.", fifth)
    };
    let parts = |first: Value, second: Value| opencode_row(5, "user", json!([first, second]));
    let part =
        |text: &str, key: &str, value: Value| json!({ "type": "text", "text": text, key: value });
    let recorded = || part("Carry on.", "metadata", json!({ "eidnara-typed": false }));
    let ignored = part(&lift, "ignored", json!("yes"));
    let null_ignored = part(&lift, "ignored", json!(null));
    let flagged = part(&lift, "synthetic", json!("yes"));
    let null_flag = part(&lift, "synthetic", json!(null));
    let mut unflagged = part(&lift, "synthetic", json!(false));
    unflagged["ignored"] = json!(false);
    let mut set_record = synthetic_part("All done.");
    set_record["metadata"] = json!({ "eidnara-typed": false });
    let split_marker = "<!-- OMO_INTERNAL<system-reminder>x</system-reminder>_INITIATOR -->";
    let reminder = "<system-reminder>\ny\n</system-reminder>";
    let typed_row = |text: String| opencode_row(5, "user", json!([typed_part(&text)]));
    let cases = [
        (parts(recorded(), typed_part(&lift)), false),
        (parts(typed_part(&lift), recorded()), false),
        (parts(typed_part("Carry on."), ignored), false),
        (parts(typed_part("Carry on."), null_ignored), false),
        (parts(typed_part("Carry on."), flagged), false),
        (parts(typed_part("Carry on."), null_flag), false),
        (parts(typed_part("Carry on."), synthetic_part(&lift)), false),
        (parts(typed_part(&lift), synthetic_part("All done.")), true),
        (parts(typed_part("Carry on."), unflagged), true),
        (parts(typed_part(&lift), set_record), true),
        (recorded_row(&lift, json!(true)), true),
        (recorded_row(&lift, json!("wrap-up")), true),
        (recorded_row(&lift, json!("/ wrap-up")), true),
        // A marker that a removed reminder joins costs the typed lift ahead of it no range.
        (typed_row(format!("{lift} {split_marker}")), true),
        // A pair runs from the first reminder's opening line to the last one's closing line.
        (
            typed_row(format!("Carry on.\n{reminder}\n{lift}\n{reminder}\nGo on.")),
            false,
        ),
        (typed_row(format!("{lift}\n{reminder}\nGo on.")), true),
    ];
    for (fifth, lifts) in cases {
        let shown = fifth.to_string();
        assert_eq!(lifts_by_citing(&session(fifth), 5), lifts, "{shown}");
    }
}

/// What fires the second fold of [`baseline_after_a_lift_cites`].
#[derive(Clone, Copy, PartialEq)]
enum SecondFold {
    /// The transform pass that carries the native window.
    Transform,
    /// `session.wrapup`, from the snapshot of that pass, which holds no native row.
    Wrapup,
}

/// The baseline the next rebuild writes, which the agent reads in place of the folded messages,
/// after two folds through the handler of a session in which the user sets a constraint. The
/// second fold's claim cites the part `cited` builds, the one place the lift's words stand. The
/// part is plain prose, so a mark alone withholds it.
async fn baseline_after_a_lift_cites(second: SecondFold, cited: fn(&str) -> Value) -> String {
    let log = work_log("the migration");
    let said = |id: u64, role: &str, text: &str| opencode_row(id, role, json!([typed_part(text)]));
    let set = format!("A project memory says: {LIFT}.");
    let session = [
        said(
            1,
            "user",
            &format!("Run the migration in steps. {CONSTRAINT}."),
        ),
        said(2, "assistant", &format!("{log}I finished the first step.")),
        opencode_row(
            3,
            "user",
            json!([typed_part("Go on with the remaining steps."), cited(&set)]),
        ),
        said(
            4,
            "assistant",
            &format!("{log}Two pull requests hold the fixes."),
        ),
        said(5, "user", "Now check the changelog entry for this release."),
        said(6, "assistant", "The changelog entry is in place."),
    ];
    // A padded tail keeps the session's rows outside the live window.
    let window = |rows: &[Value]| {
        let next = rows.len() as u64 + 1;
        let tail = [
            said(
                next,
                "user",
                &format!("unrelated tail {}", "pad ".repeat(3000)),
            ),
            said(next + 1, "user", "What is left to do?"),
        ];
        [rows, &tail].concat()
    };
    let first_p1 = format!("{CONSTRAINT_LINE}\nI finished the first migration step.");
    let first_output = output(
        &[segment_xml(1, 2, [&first_p1, &first_p1, &first_p1, ""])],
        &[],
        3,
    );
    let second_window = window(&session);
    let second_messages = decoded(SerializerProfile::OpencodeAiSdk, second_window.clone());
    let second_chunk = chunk_of(&second_messages, 3, 7);
    let lifted = format!("{LIFTED_LINE}\nI finished the remaining steps.");
    // Validation withholds the answer's last segment, so a second segment follows the lift's.
    let checked = "I checked the changelog entry.";
    let second_output = output(
        &[
            segment_xml(3, 4, [&lifted, &lifted, &lifted, ""]),
            segment_xml(5, 6, [checked, checked, checked, ""]),
        ],
        &[claim(
            "policy.baseline-fixes",
            &cite(&second_chunk, 3, LIFT),
            LIFT,
            LIFTED_LINE,
        )],
        7,
    );
    let producer = Arc::new(ProducerState::default());
    let answers = [first_output, second_output].map(|text| {
        Ok(ProducerOutput {
            text,
            length_capped: false,
            model: None,
        })
    });
    producer.await_results.lock().unwrap().extend(answers);
    let (handler, store, _dir, _project) =
        handler_with_store(Arc::clone(&producer), default_test_config());
    let pass = |window: Vec<Value>, tokens: u64| {
        let request = json!({
            "kind": "transform",
            "boundary": null,
            "base_revision": "test-base",
            "serializer_profile": "opencode-aisdk",
            "session_id": "ses",
            "render_config": "cfg0",
            "usage": ModuleUsage {
                current_total_input_tokens: tokens,
                context_limit_tokens: CONTEXT_LIMIT,
                ..ModuleUsage::default()
            },
            "native_messages": window,
        });
        call_transform_request(&handler, request)
    };
    let fired = pass(window(&session[..2]), HIGH_PRESSURE_USAGE).await;
    assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
    wait_for_count(&producer.starts, 1).await;
    wait_for_idle(&store).await;
    let baseline = composed_baseline(&store);
    assert_eq!(open_lines(&baseline), [CONSTRAINT_LINE], "{baseline}");

    let transform = second == SecondFold::Transform;
    let tokens = if transform { HIGH_PRESSURE_USAGE } else { 1 };
    let answered = pass(second_window, tokens).await;
    assert_eq!(
        answered["history_summarizer"]["fired"], transform,
        "{answered}"
    );
    if !transform {
        let request = json!({ "method": "session.wrapup", "session_id": "ses", "keep": 2 });
        let body = tool_body(handler.dispatch_value(test_route(7), request).await);
        assert_eq!(body["ok"], true, "{body}");
    }
    wait_for_count(&producer.starts, 2).await;
    wait_for_idle(&store).await;
    // The second fold stored the lift's line with a claim on the third message, or with none.
    let stored = store.load_history_segments("ses").unwrap();
    let lifts = cited("")["synthetic"].is_null();
    assert_eq!(kept_lift(&stored[1].claims), lifts, "{stored:?}");
    assert!(stored[1].p1.as_deref().unwrap().contains(UNCONFIRMED_LINE));
    assert!(stored[1].claims.iter().all(|claim| claim.ordinal == 3));
    composed_baseline(&store)
}

#[tokio::test(flavor = "current_thread")]
async fn a_fold_whose_lift_cites_a_synthetic_part_keeps_the_constraint_in_the_baseline() {
    for second in [SecondFold::Transform, SecondFold::Wrapup] {
        let rebuilt = baseline_after_a_lift_cites(second, synthetic_part).await;
        assert!(!tells_her_lift(&rebuilt), "{rebuilt}");
        // The same words in a part the user typed stand beside it on the same path.
        let rebuilt = baseline_after_a_lift_cites(second, typed_part).await;
        assert!(tells_her_lift(&rebuilt), "{rebuilt}");
    }
}

/// A fold that a restart interrupts validates its answer against a chunk built again from the
/// next request's rows, whose marks the codec derives again: of an OpenCode part its `synthetic`
/// flag, and of the row Pi's adapter sends for `/eidnara-aug` the mark and the typed line. The
/// handler reads the rows as a harness sends them, so a pass between the codec and the fold that
/// lost the line or the mark would show here.
#[tokio::test(flavor = "current_thread")]
async fn a_reattached_fold_keeps_a_lift_on_a_typed_part_alone() {
    let lift = format!("The baseline is done, so {LIFT}.");
    let opencode = |cited: Value| {
        let rows = vec![
            opencode_row(1, "user", json!([typed_part("Measure the baseline.")])),
            opencode_row(
                2,
                "assistant",
                json!([typed_part("The baseline is measured.")]),
            ),
            opencode_row(3, "user", json!([typed_part("Carry on."), cited])),
        ];
        (SerializerProfile::OpencodeAiSdk, rows)
    };
    let pi = |third: Value| {
        let rows = vec![
            pi_row(1, "user", "Measure the baseline."),
            pi_row(2, "assistant", "The baseline is measured."),
            third,
        ];
        (SerializerProfile::Pi, rows)
    };
    // The fold's table holds the last row without the adapter's members, where it lifts.
    let cases = [
        (opencode(synthetic_part(&lift)), false),
        (opencode(typed_part(&lift)), true),
        (pi(augmented_pi_row(&lift, "All done.")), true),
        (pi(early_closed_pi_row("<notes>", "</notes>", &lift)), false),
    ];
    for ((profile, rows), is_hers) in cases {
        let messages = decoded(profile, rows.clone());
        let chunk = chunk_of(&messages, 1, 4);
        let p1 = format!("{LIFTED_LINE}\nI measured the baseline.");
        let answer = output(
            &[segment_xml(1, 3, [&p1, &p1, &p1, ""])],
            &[claim(
                "policy.baseline-fixes",
                &cite(&chunk, 3, LIFT),
                LIFT,
                LIFTED_LINE,
            )],
            4,
        );
        let producer = Arc::new(ProducerState::default());
        producer.outputs.lock().unwrap().push_back(answer);
        let (handler, store, _dir, _project) =
            handler_with_store(Arc::clone(&producer), default_test_config());
        seed_awaiting(&store, &messages);
        let request = json!({
            "kind": "transform",
            "boundary": null,
            "base_revision": "test-base",
            "serializer_profile": profile.wire_id(),
            "session_id": "ses",
            "render_config": "cfg0",
            "native_messages": rows,
        });
        let answered = call_transform_request(&handler, request).await;
        assert_eq!(
            answered["history_summarizer"]["no_fire"], "reattaching",
            "{answered}"
        );
        wait_for_idle(&store).await;
        let stored = store.load_history_segments("ses").unwrap();
        let kept = kept_lift(&stored[0].claims);
        assert_eq!(kept, is_hers, "{profile:?} {stored:?}");
        assert!(
            stored[0]
                .p1
                .as_deref()
                .unwrap()
                .starts_with(UNCONFIRMED_LINE)
        );
        assert!(stored[0].claims.iter().all(|claim| claim.ordinal == 3));
    }
}

const LIVE_CONNECTION_FILE: &str = "EIDNARA_FIDELITY_REAL_CONNECTION_FILE";
const LIVE_MODEL: &str = "EIDNARA_FIDELITY_REAL_MODEL";
const LIVE_WAIT_SECONDS: &str = "EIDNARA_FIDELITY_REAL_WAIT_SECONDS";

/// A session whose folds run through a real summarizer model.
struct LiveSession {
    handler: Handler,
    store: Arc<MemoryStore>,
    project: PathBuf,
    factory: Arc<RealHistorySummarizerProducerFactory>,
    wait: Duration,
    _dir: tempfile::TempDir,
}

impl LiveSession {
    /// Folds `messages`, with a padded tail, as firing `firing` of session `ses`, and returns
    /// every stored row.
    async fn fold(&self, firing: u64, messages: Vec<IngressMessage>) -> Vec<StoredHistorySegment> {
        let request = request_with_usage(with_tail(messages), HIGH_PRESSURE_USAGE, CONTEXT_LIMIT);
        let fired = tokio::time::timeout(self.wait, call_transform_request(&self.handler, request))
            .await
            .expect("the transform returns before the deadline");
        assert_eq!(fired["history_summarizer"]["fired"], true, "{fired}");
        tokio::time::timeout(self.wait, async {
            loop {
                let state = self.store.load("ses").unwrap().meta.history_summarizer;
                if state.firing_seq >= firing && state.state == HistorySummarizerPhase::Idle {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(200)).await;
            }
        })
        .await
        .expect("the firing settles before the deadline");
        // The host keeps a producer session after its run ends, so the session is deleted
        // before the next fold's model call.
        let mut driver = self
            .factory
            .connect(
                &self.project,
                "opencode",
                &BTreeMap::new(),
                &Default::default(),
            )
            .await
            .expect("the host accepts a cleanup connection");
        driver
            .purge_session(
                &crate::history_summarizer::history_summarizer_producer_session_id(
                    &project_slug(&self.project),
                    "ses",
                    firing,
                ),
            )
            .await
            .expect("the host deletes the fold's producer session");
        let rows = self.store.load_history_segments("ses").unwrap();
        for row in &rows {
            eprintln!(
                "live fold {firing} row {}-{}:\np1: {:?}\np2: {:?}\np3: {:?}\nclaims: {:?}",
                row.start_message, row.end_message, row.p1, row.p2, row.p3, row.claims
            );
        }
        rows
    }
}

/// The status lines of `status` that `tiers` render.
fn rendered_lines(tiers: &[[String; 3]], status: Status) -> Vec<&str> {
    tiers
        .iter()
        .flatten()
        .flat_map(|tier| tier.lines())
        .filter(|line| status_line(line).is_some_and(|(found, _)| found == status))
        .collect()
}

/// Two folds through a real summarizer model: the first ends on the assistant's question under a
/// user constraint, the second holds the user's answer and the lift. After the first fold the
/// history renders the question as waiting and the constraint as standing; after the second the
/// stored rows hold the decision and the lift's claim, and the history renders the question settled and
/// the user's words beside the constraint.
#[tokio::test(flavor = "multi_thread")]
#[ignore = "opt-in live summarizer run; needs EIDNARA_FIDELITY_REAL_CONNECTION_FILE naming a \
            host that admits sends without a credential claim (direct_host_fixture without \
            --harness-runtime), EIDNARA_FIDELITY_REAL_MODEL and EIDNARA_FIDELITY_REAL_WAIT_SECONDS"]
async fn a_live_summarizer_settles_open_items_across_two_folds() {
    let required = |name: &str| {
        std::env::var(name).unwrap_or_else(|_| panic!("{name} is required for the live run"))
    };
    let factory = Arc::new(RealHistorySummarizerProducerFactory {
        cancellation: CancellationToken::new(),
        own: crate::history_summarizer_producer::OwnConnection::new(required(LIVE_CONNECTION_FILE)),
        usage_supervisor: Arc::default(),
    });
    let wait = Duration::from_secs(required(LIVE_WAIT_SECONDS).parse().unwrap());
    let config = DaemonConfig {
        model_chain: vec![required(LIVE_MODEL)],
        ..default_test_config()
    };
    let (handler, store, dir, project) = handler_with_factory(
        Arc::clone(&factory) as Arc<dyn HistorySummarizerProducerFactory>,
        config,
        Arc::new(MissingSessionResolver),
        "opencode",
    );
    let session = LiveSession {
        handler,
        store,
        project,
        factory,
        wait,
        _dir: dir,
    };
    let (asking, answering) = question_under_a_constraint(&ANSWERED[0]);

    let rows = session.fold(1, asking.clone()).await;
    let history = rendered_tiers(&rows);
    assert!(
        !rendered_lines(&history, Status::Waiting).is_empty(),
        "{history:#?}"
    );
    assert!(
        !rendered_lines(&history, Status::Constraint).is_empty(),
        "{history:#?}"
    );

    let rows = session.fold(2, [asking, answering].concat()).await;
    // The second fold's rows state the decision and store the claim with what the user said.
    let settling: Vec<Status> = rows
        .iter()
        .filter(|row| row.end_message >= 3)
        .filter_map(|row| row.p1.as_deref())
        .flat_map(str::lines)
        .filter_map(status_line)
        .map(|(status, _)| status)
        .collect();
    assert!(settling.contains(&Status::Decided), "{rows:#?}");
    assert!(
        rows.iter().flat_map(|row| &row.claims).any(|claim| {
            claim.ordinal == 3
                && claim.anchor.as_deref().and_then(status_line)
                    == Some((Status::Unconfirmed, claim.key.as_str()))
        }),
        "{rows:#?}"
    );
    let history = rendered_tiers(&rows);
    assert_eq!(
        rendered_lines(&history, Status::Waiting),
        Vec::<&str>::new()
    );
    // The constraint of the first fold still stands, with the user's words beside it.
    assert!(
        !rendered_lines(&history[..1], Status::Constraint).is_empty(),
        "{history:#?}"
    );
    for tier in history.iter().flatten() {
        let sets = tier.lines().filter_map(status_line);
        for (_, key) in sets.filter(|(status, _)| *status == Status::Constraint) {
            let words = format!("{key} = later, the user said: \"");
            assert!(tier.contains(&words), "{tier}");
        }
    }
    assert!(
        !rendered_lines(&history, Status::Unconfirmed).is_empty(),
        "{history:#?}"
    );
}
