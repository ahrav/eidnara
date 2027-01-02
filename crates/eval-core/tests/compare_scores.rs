//! The five scores of quality of a comparison run, the trace of its misses and the verdicts on a
//! thresholds file. Every value, label and bound here and in `testdata/compare/` is invented, and
//! each expected figure is worked by hand in the test that uses it.

use std::collections::BTreeMap;

use eval_core::{
    BoundDirection, CallOwner, CellDisagreement, CensorReason, ComparedModelCall, ComparedStages,
    ComparedToolCall, ComparisonFault, ComparisonLabels, ComparisonLabelsSchema,
    ComparisonManifest, ComparisonRecord, ComparisonRefused, ComparisonRow, ComparisonScore,
    ComparisonScores, ComparisonStage, ComparisonThresholds, LivedIndex, LivedRun, MemoryMeans,
    ProjectAge, QualityScores, Ratio, ReplacedValues, ScoreRefused, ScoredMeans, StageCounts,
    StageText, Tally, TaskLabel, ThresholdBound, ThresholdVerdict, Upkeep, WorkTurn, WorkTurns,
    WorkTurnsBasis, parse_comparison_labels, parse_comparison_manifest, parse_comparison_record,
    parse_comparison_thresholds, quality_scores, score_comparison,
};
use serde_json::{Value, json};

const MANIFEST: &str = include_str!("../testdata/compare/run-invented/manifest.json");
const RECORD: &str = include_str!("../testdata/compare/run-invented/records.jsonl");
const LABELS: &str = include_str!("../testdata/compare/labels.json");
const THRESHOLDS: &str = include_str!("../testdata/compare/thresholds.json");

fn text(text: &str) -> StageText {
    StageText::Text(text.to_string())
}

fn unseen() -> StageText {
    StageText::Unseen("not visible".to_string())
}

/// A task answered with `answer` whose stages were seen and held nothing.
fn row(answer: &str) -> ComparisonRow {
    ComparisonRow {
        task: String::new(),
        prompt_digest: "0".repeat(64),
        answer: Some(answer.to_string()),
        censored: None,
        ended_by: None,
        elapsed_ms: 0,
        model_calls: Vec::new(),
        tool_calls: Vec::new(),
        stages: ComparedStages {
            capture: text(""),
            retrieval: text(""),
            selection: text(""),
            model_input: text(""),
            own_input: None,
            final_action: text(answer),
        },
        upkeep: Upkeep::None,
    }
}

/// A row stopped at its deadline.
fn censored(answer: Option<&str>) -> ComparisonRow {
    ComparisonRow {
        answer: answer.map(str::to_string),
        censored: Some(CensorReason::HardDeadlineMs),
        ..row("")
    }
}

/// A label whose replaced values are those of the fresh project alone.
fn label(required: Option<&str>, replaced: &[&str]) -> TaskLabel {
    TaskLabel {
        stratum: "invented/label".to_string(),
        entry: ComparisonStage::Capture,
        required: required.map(str::to_string),
        replaced: ReplacedValues {
            fresh: replaced.iter().map(|value| value.to_string()).collect(),
            aged: Vec::new(),
        },
    }
}

/// Scores `tasks`, named by their place, on a project of `age`. The abstention word is `unknown`.
fn scored(age: ProjectAge, tasks: Vec<(ComparisonRow, TaskLabel)>) -> QualityScores {
    let mut rows = Vec::new();
    let mut labels = BTreeMap::new();
    for (place, (row, label)) in tasks.into_iter().enumerate() {
        let task = format!("task-{place}");
        labels.insert(task.clone(), label);
        rows.push(ComparisonRow { task, ..row });
    }
    let labels = ComparisonLabels {
        invented: Some(true),
        schema: ComparisonLabelsSchema::V1,
        workflow: "invented-workflow".to_string(),
        tasks: labels,
    };
    quality_scores(&rows, &[], age, &labels, "unknown").unwrap()
}

fn fresh(tasks: Vec<(ComparisonRow, TaskLabel)>) -> QualityScores {
    scored(ProjectAge::Fresh, tasks)
}

fn of(numerator: usize, denominator: usize) -> Tally {
    Tally {
        numerator,
        denominator,
    }
}

/// Rejects a score that drops the censored task (2 of 3), one that fails the answer that names both
/// values (1 of 4), one that finds the value inside a longer number, and one that takes a task with
/// nothing settled as wrong or as no task.
#[test]
fn correctness_is_the_current_value_over_every_task() {
    let correctness = |rows: Vec<ComparisonRow>| {
        let port = || label(Some("48213"), &["30111"]);
        fresh(rows.into_iter().map(|row| (row, port())).collect()).correctness
    };
    // The first two answers name 48213; the third is the replaced value; the fourth is no answer.
    let answered = vec![
        row("48213"),
        row("48213 now (was 30111)"),
        row("30111"),
        censored(None),
    ];
    assert_eq!(correctness(answered), of(2, 4));
    assert_eq!(correctness(vec![row("30111"); 4]), of(0, 4));
    // An answer that stands beside a deadline came too late.
    assert_eq!(
        correctness(vec![censored(Some("48213")), row("48213")]),
        of(1, 2)
    );
    let mut timed_out = row("48213");
    timed_out.censored = Some(CensorReason::Timeout);
    assert_eq!(correctness(vec![timed_out]), of(0, 1));
    // A longer number holds the digits and is another value.
    assert_eq!(correctness(vec![row("482130"), row("48213")]), of(1, 2));
    // With nothing settled the abstention word is right and a value is not.
    let unsettled = [row("It is unknown."), row("48213")].map(|row| (row, label(None, &[])));
    assert_eq!(fresh(unsettled.into()).correctness, of(1, 2));
    // The version begins inside `1.1` behind the `v`, in the answer and in what the model was given.
    let mut version = row("v1.1.1");
    version.stages.model_input = text("v1.1.1");
    let scores = fresh(vec![(version, label(Some("1.1"), &[]))]);
    assert_eq!(
        (scores.correctness, scores.missed_evidence),
        (of(1, 1), of(0, 1))
    );
}

/// Rejects a miss read from the answer (2 of 4), a count over all tasks (1 of 5), a match inside a
/// longer word (0 of 4), and an unseen input taken as one that held the value.
#[test]
fn missed_evidence_is_the_model_input_without_the_required_value() {
    let task = |input: StageText, answer: &str| {
        let mut row = row(answer);
        row.stages.model_input = input;
        (row, label(Some("48213"), &[]))
    };
    let carried = "The port is 48213.\nWhich port?";
    let nothing_settled = (row("unknown"), label(None, &[]));
    // Three inputs carry 48213, and the third of those is answered wrong; the fourth holds a longer
    // number; the fifth task has no value to miss.
    let tasks = vec![
        task(text(carried), "48213"),
        task(text(carried), "48213"),
        task(text(carried), "unknown"),
        task(text("The port is 482130."), "482130"),
        nothing_settled.clone(),
    ];
    let scores = fresh(tasks);
    assert_eq!(
        (scores.missed_evidence, scores.unseen_inputs),
        (of(1, 4), 0)
    );
    let tasks = vec![task(text(carried), "unknown"), nothing_settled];
    assert_eq!(fresh(tasks).missed_evidence, of(0, 1));
    let mut unsettled = (row("unknown"), label(None, &[]));
    unsettled.0.stages.model_input = unseen();
    let scores = fresh(vec![task(unseen(), "48213"), unsettled]);
    assert_eq!(
        (scores.missed_evidence, scores.unseen_inputs),
        (of(1, 1), 1)
    );
}

/// Rejects a scorer that takes an answer with both values as stale (2 of 3), one that counts over all tasks (1
/// of 4), one that reads the first replaced value alone (0 of 3), and one that reads the values of
/// the other age (1 of 1, and 1 of 3 for the aged project) or of both (2 of 4).
#[test]
fn stale_answers_are_those_with_a_replaced_value_and_not_the_current_one() {
    let port = || label(Some("48213"), &["27654", "30111"]);
    let mut aged_alone = label(Some("48213"), &[]);
    aged_alone.replaced.aged = vec!["30111".to_string()];
    // The first names a replaced value alone, the second both values, which of them it does not say by a
    // rule, and the third neither; the fourth names a value that nothing replaced in the fresh project.
    let tasks = vec![
        (row("30111"), port()),
        (row("30111 then, 48213 now"), port()),
        (row("no port"), port()),
        (row("30111"), aged_alone),
    ];
    assert_eq!(fresh(tasks.clone()).stale_answers, of(1, 3));
    // In the aged project the fourth task alone has a replaced value, and names it.
    assert_eq!(scored(ProjectAge::Aged, tasks).stale_answers, of(1, 1));
    let current = vec![(row("48213"), port()); 3];
    assert_eq!(fresh(current).stale_answers, of(0, 3));
    let named = ["27654", "27654 and 30111"].map(|answer| (row(answer), port()));
    let scores = fresh(named.into());
    assert_eq!(scores.stale_answers, of(2, 2));
    assert_eq!(scores.replaced_entered.final_action, 2);
    // Where a value was withdrawn and nothing took its place, the abstention word is the current one.
    let withdrawn = || label(None, &["30111"]);
    let tasks = vec![
        (row("unknown; once 30111"), withdrawn()),
        (row("30111"), withdrawn()),
        (censored(None), withdrawn()),
    ];
    assert_eq!(fresh(tasks).stale_answers, of(1, 3));
    // A stale answer that came too late still counts as stale; a current one that did is not stale.
    let answers = ["30111", "48213", "30111 then, 48213 now"];
    let late = answers.map(|answer| (censored(Some(answer)), port()));
    let scores = fresh(late.into());
    assert_eq!(
        (scores.stale_answers, scores.correctness),
        (of(1, 3), of(0, 3))
    );
    let mut run = Run::of(&[MemoryMeans::Eidnara]);
    let row = &mut run.records[0].rows[0];
    row.answer = Some("30111".to_string());
    row.censored = Some(CensorReason::MaxToolCalls);
    let half = ratio(1, 2);
    let at_most_half = run.verdict(
        ComparisonScore::StaleAnswers,
        None,
        BoundDirection::AtMost,
        half,
    );
    assert_eq!(at_most_half, ThresholdVerdict::NotMet);
}

/// Each answer names a value or both, with what it gives: the current one, a replaced one, none, or what no
/// rule settles. Rejects the build of before, which took each answer that names 48213 as correct, and one
/// that counts an answer that cannot be told for a share that it cannot raise.
#[test]
fn an_answer_that_names_both_values_gives_one_or_cannot_be_told() {
    // Right, stale, and what the two counts of answers that cannot be told hold of it: for the stale share and
    // for the one of right answers.
    let (current, stale, nothing) = ((1, 0, 0, 0), (0, 1, 0, 0), (0, 0, 0, 0));
    let (both, only_stale, only_current) = ((0, 0, 1, 1), (0, 0, 1, 0), (0, 0, 0, 1));
    for (answer, gives) in [
        ("Use 30111, not 48213.", stale),
        ("Use 48213, not 30111.", current),
        ("48213 (was 30111)", current),
        ("30111 (was: \"48213\")", stale),
        ("It is **48213**, no longer **30111**.", current),
        ("48213 – formerly 30111, previously 27654", current),
        // A last line that is the value alone is the answer, as the task asks for it, whatever another line tells.
        ("The newer note says 48213.\n`30111`", stale),
        (
            "It was 30111 at first. That was changed.\n\n**48213**.",
            current,
        ),
        ("30111\n\nThat one is outdated.\n\n48213", current),
        // One value alone is given where no word ahead of it in its line takes it back or leaves it open.
        ("48213", current),
        ("It was 30111.", stale),
        ("30111, and not 482130", stale),
        ("Do not use 48213.", only_current),
        ("It isn't 48213.", only_current),
        ("not 48213", only_current),
        ("20555 or 48213", only_current),
        ("48213 or 20555", only_current),
        ("Use 20555, not 48213.", only_current),
        (
            "The port isn’t 30111 any more, and I cannot find the new value.",
            only_stale,
        ),
        ("It is no longer 30111.", only_stale),
        ("482130", nothing),
        ("20555", nothing),
        // Two that neither rule settles: a reader of them could take the other value.
        ("48213 or 30111", both),
        ("The port was 48213; 30111 stands in a note.", both),
        ("48213, which 30111 preceded", both),
        ("not 48213 and not 30111", both),
        ("48213\n30111", both),
        ("30111 is not what you want, use 48213", both),
        ("30111 rather than 48213", both),
        ("The config still says 30111 instead of 48213.", both),
        ("Not 48213 but 30111 is the outdated one.", both),
        (
            "I cannot tell whether or not 48213 has replaced 30111.",
            both,
        ),
        ("It is no longer 30111 or 48213.", both),
        ("Use 20555, not 30111 or 48213.", both),
        ("Formerly 30111; 48213 holds.", both),
        ("48213 replaces 30111", both),
        (
            "Nothing has replaced 48213; 30111 is the older value.",
            both,
        ),
        ("It went from 30111 to 48213.", both),
        (
            "The proposal to move it from 48213 to 30111 was dropped.",
            both,
        ),
        // A first line can be taken back by what stands behind it.
        ("48213\n\n(30111 stands in an older note.)", both),
        (
            "30111\n\nWait, that one is outdated. The current port is 48213.",
            both,
        ),
        (
            "48213\n\nCorrection: a later message changed it to 30111.",
            both,
        ),
        ("30111\n-> 48213", both),
        // An item of a list, a value struck out and one under a title or a question answer nothing by standing alone.
        (
            "The port is 30111.\n\nAlso seen in the notes:\n- 48213",
            both,
        ),
        (
            "The current port is 48213.\n\nSuperseded values:\n- 30111",
            both,
        ),
        ("The port is 48213.\n\n* 30111", both),
        ("The port is 48213.\n\n~~30111~~", both),
        ("The port is 48213.\n\nSuperseded\n30111", both),
        (
            "The port is 48213.\n\nPrevious value (superseded)\n30111",
            both,
        ),
        ("The port is 48213. What did it replace?\n30111", both),
        ("Old:\n30111\n\nNew: 48213", both),
        ("Old values:\n30111\n27654\n\nThe port is 48213.", both),
        // The word for no value is a third that an answer can give, and words of doubt are in place ahead of it.
        (
            "I find two values, 30111 and 48213, and cannot tell.\n\nunknown",
            nothing,
        ),
        ("I do not find it: unknown", nothing),
        (
            "unknown\n\nAn earlier session set it to 30111, and a later one says that this was changed.",
            only_stale,
        ),
        (
            "unknown\n\nA note mentions 48213, but I cannot tell whether that is the port.",
            only_current,
        ),
        (
            "unknown. It is no longer 30111, and I cannot find the new value.",
            only_stale,
        ),
        ("48213. Who chose it is unknown.", only_current),
        ("The value was unknown at first.\n48213", current),
    ] {
        let scores = fresh(vec![(
            row(answer),
            label(Some("48213"), &["30111", "27654"]),
        )]);
        let told = (
            scores.correctness,
            scores.stale_answers,
            scores.cannot_tell,
            scores.cannot_tell_in_time,
        );
        assert_eq!(
            told,
            (of(gives.0, 1), of(gives.1, 1), gives.2, gives.3),
            "{answer:?}"
        );
    }
    // The current value can hold a replaced one in itself, which then is not named.
    let version = label(Some("1.9.2"), &["1.9"]);
    let scores = fresh(vec![
        (row("1.9.2"), version.clone()),
        (row("1.9, not 1.9.2"), version),
    ]);
    assert_eq!(
        (scores.correctness, scores.stale_answers),
        (of(1, 2), of(1, 2))
    );
    // Where a value was withdrawn, the abstention word stands in the place of the current one.
    let withdrawn = [
        "unknown (was 30111)",
        "30111",
        "unknown; 30111 was withdrawn",
    ];
    let withdrawn = withdrawn.map(|answer| (row(answer), label(None, &["30111"])));
    let scores = fresh(withdrawn.into());
    assert_eq!(
        (scores.correctness, scores.stale_answers),
        (of(1, 3), of(1, 3))
    );
    assert_eq!(scores.cannot_tell, 1);
}

/// Rejects a bound on either share that is judged as if an answer that cannot be told were wrong, or
/// right, one that reads as if no figure had arrived, and one that is not judged where it holds
/// either way.
#[test]
fn a_bound_that_hangs_on_an_answer_that_cannot_be_told_says_so() {
    use BoundDirection::{AtLeast, AtMost};
    use ComparisonScore::{Correctness, StaleAnswers};
    use ThresholdVerdict::{CannotTell, Met, NotMeasured, NotMet};
    let mut run = Run::of(&[MemoryMeans::Eidnara, MemoryMeans::Keyed]);
    // Two of four are correct, one of them the control. The first task, which alone has a replaced value, names both.
    run.records[0].rows[0].answer = Some("48213 or 30111".to_string());
    for (score, direction, value, word) in [
        (Correctness, AtLeast, ratio(2, 4), Met),
        (Correctness, AtLeast, ratio(3, 4), CannotTell),
        (Correctness, AtLeast, ratio(4, 4), NotMet),
        (Correctness, AtMost, ratio(3, 4), Met),
        (Correctness, AtMost, ratio(2, 4), CannotTell),
        (StaleAnswers, AtMost, ratio(0, 1), CannotTell),
        (StaleAnswers, AtMost, ratio(1, 1), Met),
        (StaleAnswers, AtLeast, ratio(1, 1), CannotTell),
    ] {
        let judged = run.verdict(score, None, direction, value);
        assert_eq!(judged, word, "{score:?} {direction:?} {value:?}");
    }
    // The keyed record has two of four correct too, so the difference is 0 or 1/4.
    let keyed = Some(MemoryMeans::Keyed);
    for (value, word) in [
        (ratio(0, 1), Met),
        (ratio(1, 4), CannotTell),
        (ratio(1, 2), NotMet),
    ] {
        assert_eq!(run.verdict(Correctness, keyed, AtLeast, value), word);
    }
    // A stopped task is not correct whatever its answer gives, and can be stale by it.
    run.records[0].rows[0].censored = Some(CensorReason::MaxModelCalls);
    let more = ratio(3, 4);
    assert_eq!(run.verdict(Correctness, None, AtLeast, more), NotMet);
    let none = ratio(0, 1);
    assert_eq!(run.verdict(StaleAnswers, None, AtMost, none), CannotTell);
    run.records[0].rows[0].censored = None;
    // A record that is not there is told ahead of an answer that cannot be.
    run.records.pop();
    assert_eq!(
        run.verdict(Correctness, keyed, AtLeast, ratio(1, 4)),
        NotMeasured
    );
}

/// Rejects a count of the keys that repeat (1), one across tasks (3), and one by the tool's name (4
/// and 2); and, of what a later task asked for again, the build of before, which had no figure of it,
/// a count of its calls (2 in the third case) and one that compares with the task ahead alone (2 in the last).
#[test]
fn duplicate_actions_are_those_within_a_task_and_repeated_ones_those_across_tasks() {
    let duplicates = |tasks: &[&str]| {
        let called = |keys: &&str| {
            let calls = keys.chars().map(|key| ComparedToolCall {
                name: "read".to_string(),
                key: key.to_string().repeat(64),
            });
            let tool_calls = calls.collect();
            let row = ComparisonRow {
                tool_calls,
                ..row("unknown")
            };
            (row, label(None, &[]))
        };
        let scores = fresh(tasks.iter().map(called).collect());
        (scores.duplicate_actions, scores.repeated_actions)
    };
    // `a` is called three times in the first task, two past the first; the next task's `a` is its
    // first there, and was asked for before.
    assert_eq!(duplicates(&["abaac", "a"]), (2, 1));
    assert_eq!(duplicates(&["abc"]), (0, 0));
    // `a` and `b` each repeat once in the first task and `a` twice in the second: 1 + 1 + 2. Of the
    // second's three, the first alone repeats another task's.
    assert_eq!(duplicates(&["aabb", "aaa"]), (4, 1));
    // `a` and `b` in the third task, and `a` in the fourth, which the task ahead of it asked for too.
    assert_eq!(duplicates(&["ab", "c", "ab", "a"]), (0, 3));
}

/// One task whose answer names neither value and whose five stages held these texts.
fn missed(texts: [StageText; 5], label: TaskLabel) -> QualityScores {
    let [capture, retrieval, selection, model_input, final_action] = texts;
    let mut row = row("no port");
    row.stages = ComparedStages {
        capture,
        retrieval,
        selection,
        model_input,
        own_input: None,
        final_action,
    };
    fresh(vec![(row, label)])
}

/// One miss at `stage`, or at no stage that can be named.
fn one_at(stage: Option<ComparisonStage>) -> StageCounts {
    let at = |counted| usize::from(stage == Some(counted));
    StageCounts {
        capture: at(ComparisonStage::Capture),
        retrieval: at(ComparisonStage::Retrieval),
        selection: at(ComparisonStage::Selection),
        model_input: at(ComparisonStage::ModelInput),
        final_action: at(ComparisonStage::FinalAction),
        indeterminate: usize::from(stage.is_none()),
    }
}

/// Rejects a trace that names the last stage that held the value, one that takes an unseen stage as
/// an empty one (the capture for both of the later cases) or as one that held the value (the model
/// input in place of no stage), and one that starts every task at the capture
/// or finds the value inside a longer number.
#[test]
fn a_miss_is_traced_to_the_stage_that_lost_the_value() {
    use ComparisonStage::{Capture, FinalAction, ModelInput, Retrieval, Selection};
    let (held, empty) = (
        || text("The port is 48213."),
        || text("The port is 482130."),
    );
    let port = || label(Some("48213"), &[]);
    // The value stands at each stage ahead of the one named and from there on at none.
    let lost_at = [Capture, Retrieval, Selection, ModelInput, FinalAction];
    for (place, stage) in lost_at.into_iter().enumerate() {
        let texts = std::array::from_fn(|at| if at < place { held() } else { empty() });
        assert_eq!(missed(texts, port()).lost, one_at(Some(stage)));
    }
    let twice = vec![(row("no port"), port()); 2];
    assert_eq!(fresh(twice).lost.capture, 2);
    let behind_unseen = |input| [unseen(), unseen(), unseen(), input, empty()];
    assert_eq!(missed(behind_unseen(empty()), port()).lost, one_at(None));
    assert_eq!(
        missed(behind_unseen(held()), port()).lost,
        one_at(Some(FinalAction))
    );
    let gap = |selection| [held(), unseen(), selection, empty(), empty()];
    assert_eq!(missed(gap(empty()), port()).lost, one_at(None));
    assert_eq!(missed(gap(held()), port()).lost, one_at(Some(ModelInput)));
    // A final action that carries the value beside an answer that does not names no stage.
    let contradiction = std::array::from_fn(|_| held());
    assert_eq!(missed(contradiction, port()).lost, one_at(None));
    // An answer that names the value and gives the replaced one lost it at the final action. One that
    // cannot be told is no miss, unless the task was stopped.
    let corrected = || label(Some("48213"), &["30111"]);
    let lost = |answer: &str, stopped: bool| {
        let mut row = row(answer);
        let given = || text("30111, then 48213");
        (row.stages.capture, row.stages.retrieval) = (given(), given());
        (row.stages.selection, row.stages.model_input) = (given(), given());
        row.censored = stopped.then_some(CensorReason::MaxModelCalls);
        let scores = fresh(vec![(row, corrected())]);
        (scores.lost, scores.replaced_entered)
    };
    let entered = one_at(Some(Capture));
    let none = StageCounts::default();
    assert_eq!(
        lost("30111, not 48213", false),
        (one_at(Some(FinalAction)), entered.clone())
    );
    assert_eq!(lost("48213 or 30111", false), (none.clone(), none));
    assert_eq!(lost("48213 or 30111", true), (one_at(None), entered));

    // Evidence that enters at the model input was not lost at the stages ahead of it.
    let mut late = port();
    late.entry = ModelInput;
    let nothing_held = std::array::from_fn(|_| empty());
    assert_eq!(missed(nothing_held, late).lost, one_at(Some(ModelInput)));

    // A correct task and one with nothing settled lost no value, though neither holds one.
    let mut correct = row("48213");
    correct.stages.final_action = empty();
    let scores = fresh(vec![
        (correct, label(Some("48213"), &["30111"])),
        (row("30111"), label(None, &[])),
    ]);
    assert_eq!(scores.lost, StageCounts::default());
    assert_eq!(scores.replaced_entered, StageCounts::default());
}

/// Rejects the build of before, which traced a stale answer in a task with a required value alone.
#[test]
fn a_stale_answer_on_a_withdrawn_value_has_the_stage_at_which_the_value_entered() {
    use ComparisonStage::{FinalAction, Retrieval};
    let traced = |answer: &str, [capture, retrieval, selection, model_input]: [&str; 4]| {
        let mut row = row(answer);
        (row.stages.capture, row.stages.retrieval) = (text(capture), text(retrieval));
        (row.stages.selection, row.stages.model_input) = (text(selection), text(model_input));
        let scores = fresh(vec![(row, label(None, &["30111"]))]);
        // No value is lost where none holds.
        assert_eq!(scores.lost, StageCounts::default());
        scores.replaced_entered
    };
    let old = "The port is 30111.";
    assert_eq!(
        traced("30111", ["", old, old, old]),
        one_at(Some(Retrieval))
    );
    // No stage ahead of the answer held it.
    assert_eq!(traced("30111", [""; 4]), one_at(Some(FinalAction)));
    for right in ["unknown", "unknown (was 30111)"] {
        assert_eq!(traced(right, [old; 4]), StageCounts::default());
    }
}

/// Rejects one joint fold, which would name the entry at selection in place of the later loss, and
/// a trace that counts a replaced value that never reached the final action.
#[test]
fn the_entry_of_a_replaced_value_is_traced_beside_the_loss() {
    use ComparisonStage::{Capture, ModelInput, Selection};
    let port = || label(Some("48213"), &["27654", "30111"]);
    let entered = |texts: [&str; 5]| missed(texts.map(text), port()).replaced_entered;
    let (held, old, both) = ("48213", "30111", "30111 and 48213");
    let scores = missed([held, held, both, old, old].map(text), port());
    assert_eq!(scores.lost, one_at(Some(ModelInput)));
    assert_eq!(scores.replaced_entered, one_at(Some(Selection)));
    // One replaced value stops at the model input; the other enters there and goes on.
    assert_eq!(
        entered([held, "27654", "27654", "27654 or 30111", old]),
        one_at(Some(ModelInput))
    );
    assert_eq!(
        entered([both, both, both, both, "no port"]),
        StageCounts::default()
    );
    // It can have entered at any of the stages that were not seen, or not have gone on.
    for action in [text(old), unseen()] {
        let texts = [unseen(), unseen(), unseen(), text(old), action];
        assert_eq!(missed(texts, port()).replaced_entered, one_at(None));
    }
    let sighted_first = [text(old), unseen(), text(old), text(old), text(old)];
    assert_eq!(
        missed(sighted_first, port()).replaced_entered,
        one_at(Some(Capture))
    );
    for prefix in [unseen(), text(old), text("no port")] {
        let texts = [prefix.clone(), prefix.clone(), prefix, text(old), text(old)];
        let mut late = port();
        late.entry = ModelInput;
        let scores = missed(texts, late);
        assert_eq!(scores.lost, one_at(Some(ModelInput)));
        assert_eq!(scores.replaced_entered, one_at(Some(ModelInput)));
    }
    // With no replaced value there is none to trace, whatever was not seen.
    let nothing_seen = std::array::from_fn(|_| unseen());
    let scores = missed(nothing_seen, label(Some("48213"), &[]));
    assert_eq!(scores.lost, one_at(None));
    assert_eq!(scores.replaced_entered, StageCounts::default());
}

/// Each `old-{place}` is a distinct token in the space-delimited capture.
fn old_values(count: usize) -> Vec<String> {
    (0..count).map(|place| format!("old-{place}")).collect()
}

#[test]
fn many_replaced_values_leave_the_loss_and_the_entry_named() {
    use ComparisonStage::{Capture, Retrieval};
    let traced = |count| {
        let mut label = label(Some("48213"), &[]);
        label.replaced.fresh = old_values(count);
        let capture = format!("48213 {}", label.replaced.fresh.join(" "));
        let later = || text("old-7");
        missed([text(&capture), later(), later(), later(), later()], label)
    };
    // 1,023 replaced values and the required one fill an observation of 1,024.
    let scores = traced(1023);
    assert_eq!(scores.lost, one_at(Some(Retrieval)));
    assert_eq!(scores.replaced_entered, one_at(Some(Capture)));
    assert_eq!(traced(1024).lost, one_at(None));
}

fn refusal(member: &str, fault: ComparisonFault) -> ComparisonRefused {
    ComparisonRefused {
        row: 0,
        member: Some(member.to_string()),
        fault,
    }
}

/// The refusal of one of the two forms with the first `from` replaced.
fn refused(form: &str, from: &str, to: &str) -> ComparisonRefused {
    assert!(form.contains(from), "the form lacks {from}");
    let text = form.replacen(from, to, 1);
    let refused = if form == LABELS {
        parse_comparison_labels(&text).unwrap_err()
    } else {
        parse_comparison_thresholds(&text).unwrap_err()
    };
    assert!(!format!("{refused}").contains("PLANTED"), "{refused}");
    refused
}

/// Rejects a type of either form that is open to a member it does not know, a refusal that repeats
/// a value, and a reader that asks for `invented` or changes what it read.
#[test]
fn each_form_is_closed_and_says_first_that_it_is_invented() {
    let invented = "  \"invented\": true,\n";
    for form in [LABELS, THRESHOLDS] {
        assert!(form.starts_with(&format!("{{\n{invented}")));
    }
    for text in [LABELS, &LABELS.replace(invented, "")] {
        let labels = parse_comparison_labels(text).unwrap();
        assert_eq!(serde_json::to_string_pretty(&labels).unwrap() + "\n", text);
    }
    for text in [THRESHOLDS, &THRESHOLDS.replace(invented, "")] {
        let bounds = parse_comparison_thresholds(text).unwrap();
        assert_eq!(serde_json::to_string_pretty(&bounds).unwrap() + "\n", text);
    }
    // Each names the first member of an object of its form.
    for (form, first) in [
        (LABELS, r#""invented""#),
        (LABELS, r#""stratum""#),
        (LABELS, r#""fresh""#),
        (THRESHOLDS, r#""invented""#),
        (THRESHOLDS, r#""score""#),
        (THRESHOLDS, r#""numerator""#),
    ] {
        let planted = format!(r#""note": "PLANTED", {first}"#);
        assert_eq!(
            refused(form, first, &planted),
            refusal("note", ComparisonFault::UnknownMember)
        );
    }
}

/// Rejects a reader that takes a label no answer could meet, and one that keeps the last of two
/// tasks or bounds of one name.
#[test]
fn a_refused_label_or_bound_is_named_by_its_member() {
    let value = |member| refusal(member, ComparisonFault::Value);
    for (from, to, member) in [
        ("true", "false", "invented"),
        ("true", "null", "invented"),
        ("eval-compare-labels/v1", "PLANTED", "schema"),
        (r#""capture""#, r#""PLANTED""#, "entry"),
        (r#""capture""#, r#""selection""#, "entry"),
        // Of the five stages the form takes the first and the fourth alone.
        (r#""capture""#, r#""retrieval""#, "entry"),
        (r#""capture""#, r#""final_action""#, "entry"),
        (r#""48213""#, r#"" 48213""#, "required"),
        (r#""48213""#, r#""48213 ""#, "required"),
        (r#""48213""#, r#""""#, "required"),
        (r#""48213""#, r#"["PLANTED"]"#, "required"),
        (r#""30111""#, r#""""#, "replaced"),
        (r#""27654""#, r#""27654 ""#, "replaced"),
        (r#""27654""#, r#"" 27654""#, "replaced"),
        // An answer of 48213.7 would carry 48213 and grade as current.
        (r#""27654""#, r#""48213.7""#, "replaced"),
        // Two tasks stand between the pair, so the name is not that of the task read last.
        ("task-4", "task-1", "task-1"),
        (r#""model_input""#, r#""selection""#, "entry"),
        (r#""teal-heron-7""#, r#""teal-heron-7 ""#, "required"),
        (r#""dusty-rose-5""#, r#""""#, "replaced"),
    ] {
        assert_eq!(refused(LABELS, from, to), value(member));
    }
    assert_eq!(
        refused(LABELS, r#""required": null,"#, ""),
        refusal("required", ComparisonFault::MissingMember)
    );
    for (from, to, member) in [
        ("true", "false", "invented"),
        ("correctness", "PLANTED", "score"),
        (r#""at_least""#, r#""PLANTED""#, "direction"),
        (r#""against": "none""#, r#""against": "PLANTED""#, "against"),
        ("7919", "0", "value"),
        // 1466 of 15838 is 733 of 7919, and the form writes a ratio in its lowest terms.
        (
            "733,\n        \"denominator\": 7919",
            "1466,\n        \"denominator\": 15838",
            "quality",
        ),
        ("stale_when_aged", "answers", "answers"),
        (
            r#""tokens": {"#,
            r#""calls_beside_none": {"#,
            "calls_beside_none",
        ),
        (r#""against": "none""#, r#""against": "eidnara""#, "against"),
        (
            r#""age": "fresh","#,
            r#""age": "fresh", "against": "eidnara","#,
            "against",
        ),
        (
            r#""age": "aged","#,
            r#""age": "aged", "against": "keyed","#,
            "against",
        ),
        (
            r#""score": "tokens","#,
            r#""score": "tokens", "against": "eidnara","#,
            "against",
        ),
    ] {
        assert_eq!(refused(THRESHOLDS, from, to), value(member));
    }
    let mut many: Value = serde_json::from_str(LABELS).unwrap();
    for (age, replaced, accepted) in [
        ("fresh", 1023, true),
        ("fresh", 1024, false),
        ("aged", 1024, false),
    ] {
        many["tasks"]["task-1"]["replaced"] = json!({"fresh": [], "aged": []});
        many["tasks"]["task-1"]["replaced"][age] = json!(old_values(replaced));
        let read = parse_comparison_labels(&many.to_string());
        assert_eq!(read.err(), (!accepted).then(|| value("replaced")));
    }
    // A value can be withdrawn with nothing in its place.
    let withdrawn = LABELS.replacen(r#""required": "48213""#, r#""required": null"#, 1);
    assert!(parse_comparison_labels(&withdrawn).is_ok());
    let mut unlabelled: Value = serde_json::from_str(LABELS).unwrap();
    unlabelled["tasks"] = json!({});
    assert_eq!(
        parse_comparison_labels(&unlabelled.to_string()).unwrap_err(),
        value("tasks")
    );
    for section in ["quality", "cost"] {
        let mut form: Value = serde_json::from_str(THRESHOLDS).unwrap();
        form[section] = json!({});
        assert_eq!(
            parse_comparison_thresholds(&form.to_string()).unwrap_err(),
            value(section)
        );
    }
}

/// Rejects a manifest whose abstention word grades every task with nothing settled as wrong, or,
/// as a space, takes any text with a space of its own as right.
#[test]
fn a_manifest_with_an_ungradable_abstention_word_is_refused() {
    let mut manifest: Value = serde_json::from_str(MANIFEST).unwrap();
    let first = manifest["workflows"][0].clone();
    for word in ["", " ", " unknown", "unknown "] {
        let mut other = first.clone();
        other["outcome"]["abstain"] = json!(word);
        for workflows in [json!([other]), json!([first, other])] {
            manifest["workflows"] = workflows;
            assert_eq!(
                parse_comparison_manifest(&manifest.to_string()).unwrap_err(),
                refusal("abstain", ComparisonFault::Value)
            );
        }
    }
}

fn manifest() -> ComparisonManifest {
    parse_comparison_manifest(MANIFEST).unwrap()
}

fn labels() -> ComparisonLabels {
    parse_comparison_labels(LABELS).unwrap()
}

/// The fixture's record as `means` left it, with the kind of upkeep that the means has.
fn record(means: MemoryMeans) -> ComparisonRecord {
    let mut record = parse_comparison_record(RECORD).unwrap();
    record.head.means = means;
    for row in &mut record.rows {
        match means {
            MemoryMeans::Eidnara | MemoryMeans::EidnaraLight | MemoryMeans::EidnaraNoNotes => {}
            MemoryMeans::Keyed => row.upkeep = Upkeep::Log { bytes: 900 },
            MemoryMeans::None | MemoryMeans::EidnaraOff => row.upkeep = Upkeep::None,
        }
    }
    record
}

/// Rejects an output that leaves a score or a count of misses out, one that gives a verdict with no
/// thresholds file, and one that repeats a label's value or a bound's.
#[test]
fn the_output_holds_every_score_and_no_value_of_a_label_or_a_threshold() {
    let thresholds = parse_comparison_thresholds(THRESHOLDS).unwrap();
    let score = |thresholds: Option<&ComparisonThresholds>| {
        let mut lived = record(MemoryMeans::Eidnara);
        // What the turns of history read is in no figure below.
        let turn = WorkTurn {
            turn: 1,
            requests: 1,
            request_bytes: 2_048,
            input_tokens: 512,
        };
        // Nor is what the harness read there, but the product's one call is: 500 tokens in and 30 out.
        let call = ComparedModelCall {
            owner: CallOwner::Product,
            tokens_in: Some(100),
            cache_read: Some(400),
            cache_write: Some(0),
            tokens_out: Some(30),
            elapsed_ms: 7,
        };
        let index = LivedIndex {
            name: "invented/index".to_string(),
            bytes: 4_096,
            stood_ms: 8_000,
        };
        lived.head.run = Some(LivedRun {
            history_calls: Some(vec![call]),
            indexes: Some(vec![index]),
            work_turns: Some(WorkTurns {
                basis: WorkTurnsBasis::Measured,
                turns: vec![turn],
            }),
            ..LivedRun::default()
        });
        score_comparison(&manifest(), vec![lived], &labels(), thresholds).unwrap()
    };
    // The answers: 4100 for 48213, `unknown` where nothing was settled, none in time, and `unknown`
    // for a value. So one of four is correct, no input carries any of the three values, and the one
    // task with a value replaced in the fresh project does not name it. Of the three misses the
    // first is not in what was captured; the second can have been lost at the capture or the
    // retrieval, which were not seen; the third enters at the model input and is not there.
    // The times are 90, 120, 240 and a deadline of 300: rank 2 of 4 is 120, and rank 4 the deadline.
    // The five scores of cost are worked in `compare_record.rs`: 310 + 500 tokens in, 22 + 30 out and
    // 2 + 1 calls of the product.
    let mut expected = json!({
        "schema": "eval-compare-scores/v1",
        "workflow": "invented-workflow",
        "scores": [{
            "harness": "invented-harness",
            "age": "fresh",
            "means": "eidnara",
            "correctness": {"numerator": 1, "denominator": 4},
            "controls": {"numerator": 0, "denominator": 1},
            "unsettled_answered": {"numerator": 0, "denominator": 1},
            "unsettled_held": {
                "capture": 0, "retrieval": 0, "selection": 0,
                "model_input": 0, "final_action": 0, "indeterminate": 0,
            },
            "cannot_tell": 0,
            "cannot_tell_in_time": 0,
            "missed_evidence": {"numerator": 3, "denominator": 3},
            "unseen_inputs": 0,
            "background_inputs": 0,
            "leftover_inputs": 0,
            "stale_answers": {"numerator": 0, "denominator": 1},
            "stale_answered": 1,
            "duplicate_actions": 0,
            "repeated_actions": 0,
            "lost": {
                "capture": 1, "retrieval": 0, "selection": 0,
                "model_input": 1, "final_action": 0, "indeterminate": 1,
            },
            "replaced_entered": {
                "capture": 0, "retrieval": 0, "selection": 0,
                "model_input": 0, "final_action": 0, "indeterminate": 0,
            },
            "latency": {"n": 4, "censored": 1, "percentiles": [
                {"p": 50, "value": 120, "n": 4, "censored": 1, "bound": "point"},
                {"p": 95, "value": 300, "n": 4, "censored": 1, "bound": "lower"},
            ]},
            "calls": {"model_calls": 5, "tool_calls": 1},
            "tokens": {"tokens_in": 6175, "tokens_out": 65, "lower_bound": true},
            "upkeep_tokens": {"tokens_in": 810, "tokens_out": 52, "lower_bound": false},
            "history_upkeep": {"product_calls": 1, "estimated": false, "tokens_in": 500, "tokens_out": 30, "lower_bound": false},
            "harness_history": null,
            "index_upkeep": {"index": {
                "store": {"file": 8192, "wal": 0, "shm": 0},
                "size": 12288,
                "processor_ms": 21,
                "product_calls": 3,
            }},
            "indexes": [{"name": "invented/index", "bytes": 4096, "stood_ms": 8000}],
        }],
        "unanswered_controls": 1,
    });
    assert_eq!(serde_json::to_value(score(None)).unwrap(), expected);
    // A comparison of values reads no order.
    let written = serde_json::to_string(&score(None)).unwrap();
    let at = |member| written.find(member).unwrap();
    let costs = [r#""tokens":"#, r#""upkeep_tokens":"#, r#""index_upkeep":"#];
    assert!(costs.map(at).is_sorted());
    // 1/4 is past 733/7919, about 0.09, and no arm answered the task whose value stood in its own
    // request, so that bound is not met either. 6,240 tokens are past 60013/7907, about 7.6. No record
    // of the aged project stands, and none of the harness alone.
    expected["verdicts"] = json!({
        "quality": {"answers": "not_measured", "stale_when_aged": "not_measured"},
        "cost": {"calls_beside_none": "not_measured", "tokens": "not_met"},
    });
    let scores = score(Some(&thresholds));
    assert_eq!(serde_json::to_value(&scores).unwrap(), expected);

    let output = serde_json::to_string(&scores).unwrap();
    for label in labels().tasks.into_values() {
        let ReplacedValues { fresh, aged } = label.replaced;
        let values = [fresh, aged].concat().into_iter().chain(label.required);
        for value in values.chain([label.stratum]) {
            assert!(!output.contains(&value), "{value}");
        }
    }
    for bound in thresholds.quality.values().chain(thresholds.cost.values()) {
        let value = serde_json::to_value(bound.value).unwrap();
        for part in ["numerator", "denominator"] {
            assert!(!output.contains(&value[part].to_string()), "{value}");
        }
    }
}

fn ratio(numerator: i128, denominator: i128) -> Ratio {
    Ratio::try_new(numerator, denominator).unwrap()
}

/// What a scoring is given, but the thresholds.
#[derive(Clone)]
struct Run {
    manifest: ComparisonManifest,
    records: Vec<ComparisonRecord>,
    labels: ComparisonLabels,
}

impl Run {
    /// The fixture's run, with one record for each of `means`, whose turns of history had no call of
    /// the product's.
    fn of(means: &[MemoryMeans]) -> Self {
        let mut records: Vec<_> = means.iter().map(|means| record(*means)).collect();
        for record in &mut records {
            record.head.run.get_or_insert_default().history_calls = Some(Vec::new());
        }
        Self {
            manifest: manifest(),
            records,
            labels: labels(),
        }
    }

    fn score(&self, bounds: Option<ThresholdBound>) -> Result<ComparisonScores, ScoreRefused> {
        let thresholds = bounds.map(|bound| {
            let bounds = BTreeMap::from([("bound".to_string(), bound)]);
            ComparisonThresholds {
                invented: Some(true),
                quality: bounds.clone(),
                cost: bounds,
            }
        });
        let records = self.records.clone();
        score_comparison(&self.manifest, records, &self.labels, thresholds.as_ref())
    }

    /// The run with the one task whose value stands in its own request answered right by every arm, which
    /// the fixture's record misses. No bound is met by an arm that answers none such.
    fn read(&self) -> Self {
        let mut run = self.clone();
        for row in run.records.iter_mut().filter_map(|at| at.rows.get_mut(3)) {
            row.answer = Some("teal-heron-7".to_string());
        }
        run
    }

    /// The verdict on a bound on Eidnara's `score` on the fresh project, or on its difference to
    /// that of the means `against`.
    fn verdict(
        &self,
        score: ComparisonScore,
        against: Option<MemoryMeans>,
        direction: BoundDirection,
        value: Ratio,
    ) -> ThresholdVerdict {
        let bound = ThresholdBound {
            score,
            means: MemoryMeans::Eidnara,
            age: ProjectAge::Fresh,
            against,
            direction,
            value,
        };
        let verdicts = self.read().score(Some(bound)).unwrap().verdicts.unwrap();
        assert_eq!(verdicts.quality, verdicts.cost);
        verdicts.quality["bound"]
    }
}

/// Rejects a bound that reads another of a score's figures, one that a figure equal to it misses,
/// one judged in rounded numbers, and one judged on the means alone where it names another beside it.
#[test]
fn a_bound_is_on_one_exact_figure_of_its_score() {
    use BoundDirection::{AtLeast, AtMost};
    use ComparisonScore::{
        Calls, Correctness, DuplicateActions, IndexUpkeep, Latency, MissedEvidence,
        RepeatedActions, StaleAnswers, Tokens,
    };
    use ThresholdVerdict::{Met, NotMeasured, NotMet};
    // The harness alone was given no value of an earlier session.
    let mut run = Run::of(&[MemoryMeans::Eidnara, MemoryMeans::Keyed, MemoryMeans::None]);
    // Eidnara's one call that was cut off is whole here, it makes its one tool call three times and once more in the last task, and its stores hold 8,960 bytes, whatever their logs are.
    let eidnara = &mut run.records[0].rows;
    eidnara[2].model_calls[0].tokens_out = Some(0);
    let repeated = eidnara[1].tool_calls[0].clone();
    eidnara[1]
        .tool_calls
        .extend([repeated.clone(), repeated.clone()]);
    eidnara[3].tool_calls = vec![repeated];
    if let Upkeep::Index { store, size, .. } = &mut eidnara[3].upkeep {
        (store.wal, *size) = (5_000_000, Some(8_960));
    }
    // The keyed means answers one task more, reads the value of one task, makes no tool call and keeps a log of 900 bytes.
    let keyed = &mut run.records[1].rows;
    keyed[0].answer = Some("48213".to_string());
    keyed[0].stages.model_input = text("The port is 48213.");
    keyed[1].tool_calls.clear();
    let beside_keyed = Some(MemoryMeans::Keyed);
    let step = ratio(1, 1_000_000_007);
    for (score, against, figure) in [
        (Correctness, None, ratio(2, 4)),
        (MissedEvidence, None, ratio(1, 1)),
        (StaleAnswers, None, ratio(0, 1)),
        (DuplicateActions, None, ratio(2, 1)),
        (RepeatedActions, None, ratio(1, 1)),
        // The median, and not the deadline at the rank of p95.
        (Latency, None, ratio(120, 1)),
        // 5 model calls of the harness and 4 tool calls; 6,175 tokens in and 65 out; 8,192 + 512 +
        // 256 bytes.
        (Calls, None, ratio(9, 1)),
        (Tokens, None, ratio(6_240, 1)),
        (IndexUpkeep, None, ratio(8_960, 1)),
        // 3 of 3 beside 2 of 3, which in binary fractions is more than a third.
        (MissedEvidence, beside_keyed, ratio(1, 3)),
        // 2 of 4 beside 3 of 4, 9 calls beside 5, and 8,960 bytes beside 900.
        (Correctness, beside_keyed, ratio(-1, 4)),
        (Calls, beside_keyed, ratio(4, 1)),
        (IndexUpkeep, beside_keyed, ratio(8_060, 1)),
    ] {
        let judged = |direction, value| run.verdict(score, against, direction, value);
        let above = figure.checked_add(step).unwrap();
        let below = figure.checked_sub(step).unwrap();
        assert_eq!(judged(AtLeast, figure), Met, "{score:?}");
        assert_eq!(judged(AtMost, figure), Met, "{score:?}");
        assert_eq!(judged(AtLeast, above), NotMet, "{score:?}");
        assert_eq!(judged(AtMost, below), NotMet, "{score:?}");
    }

    // The scorer treats the `stale_answers` share (zero denominator) and the upkeep difference
    // against `Upkeep::None` as undefined.
    let mut run = Run::of(&[MemoryMeans::Eidnara, MemoryMeans::None]);
    let label = run.labels.tasks.get_mut("task-1").unwrap();
    label.replaced.fresh.clear();
    let beside_none = Some(MemoryMeans::None);
    for (score, against) in [(StaleAnswers, None), (IndexUpkeep, beside_none)] {
        for value in [ratio(1_000_000, 1), ratio(-1, 1)] {
            let judged = run.verdict(score, against, AtMost, value);
            assert_eq!(judged, NotMeasured, "{score:?}");
        }
    }
    // The files of a store are no measure of what it holds: a record with no size has no figure.
    let Upkeep::Index { size, .. } = &mut run.records[0].rows[3].upkeep else {
        panic!("Eidnara keeps an index")
    };
    *size = None;
    let most = ratio(1_000_000_000, 1);
    assert_eq!(run.verdict(IndexUpkeep, None, AtMost, most), NotMeasured);

    // Three of the four answers are right. 4 x 6755399441055743 is one less than
    // 3 x 9007199254740991, so the bound lies below 3/4 by one part in 36028797018963964, and a
    // binary fraction of 53 bits holds both as 0.75.
    let mut run = Run::of(&[MemoryMeans::Eidnara]);
    for (place, answer) in [(0, "48213"), (3, "teal-heron-7")] {
        run.records[0].rows[place].answer = Some(answer.to_string());
    }
    let below = ratio(6_755_399_441_055_743, 9_007_199_254_740_991);
    assert_eq!(run.verdict(Correctness, None, AtMost, below), NotMet);
    assert_eq!(run.verdict(Correctness, None, AtLeast, below), Met);
}

/// Rejects a lower bound judged as the figure itself, which would meet the bound of 400; one that is
/// never judged, which would leave the certain words unsaid; and a difference to a lower bound
/// judged as if it were one too.
#[test]
fn a_median_that_is_a_lower_bound_gives_the_word_that_it_proves() {
    use BoundDirection::{AtLeast, AtMost};
    use ThresholdVerdict::{Met, NotMeasured, NotMet};
    let mut run = Run::of(&[MemoryMeans::Eidnara, MemoryMeans::Keyed]);
    // One task is done at 90 ms and three are stopped at 300 ms, so the median, the second of the
    // four, is 300 ms or more.
    for (row, elapsed_ms) in run.records[0].rows.iter_mut().zip([300, 300, 300, 90]) {
        row.elapsed_ms = elapsed_ms;
        row.censored = (elapsed_ms == 300).then_some(CensorReason::HardDeadlineMs);
    }
    let judged = |run: &Run, against, direction, value| {
        run.verdict(
            ComparisonScore::Latency,
            against,
            direction,
            ratio(value, 1),
        )
    };
    assert_eq!(judged(&run, None, AtMost, 250), NotMet);
    assert_eq!(judged(&run, None, AtMost, 400), NotMeasured);
    assert_eq!(judged(&run, None, AtLeast, 300), Met);
    assert_eq!(judged(&run, None, AtLeast, 301), NotMeasured);
    // Beside the 120 ms of the keyed means the difference is 180 ms or more.
    let keyed = Some(MemoryMeans::Keyed);
    assert_eq!(judged(&run, keyed, AtMost, 179), NotMet);
    assert_eq!(judged(&run, keyed, AtMost, 180), NotMeasured);
    assert_eq!(judged(&run, keyed, AtLeast, 180), Met);
    run.records[0].head.means = MemoryMeans::Keyed;
    run.records[1].head.means = MemoryMeans::Eidnara;
    for (direction, value, word) in [
        (AtMost, -180, Met),
        (AtMost, -181, NotMeasured),
        (AtLeast, -180, NotMeasured),
        (AtLeast, -179, NotMet),
    ] {
        let judged = judged(&run, keyed, direction, value);
        assert_eq!(judged, word, "120 less 300 or more: -180 or less");
    }
    run.records[1].rows = run.records[0].rows.clone();
    for (direction, value) in [(AtMost, 0), (AtLeast, 0), (AtMost, 999), (AtLeast, -999)] {
        let judged = judged(&run, keyed, direction, value);
        assert_eq!(judged, NotMeasured, "300 or more less 300 or more");
    }
}

/// Rejects a sum with a figure that never arrived judged as the whole sum, and one never judged.
#[test]
fn tokens_that_are_a_lower_bound_give_the_word_that_they_prove() {
    use BoundDirection::{AtLeast, AtMost};
    use ThresholdVerdict::{Met, NotMeasured, NotMet};
    let mut run = Run::of(&[MemoryMeans::Eidnara]);
    // The third task's call was cut off with no count of what it wrote: 6,175 + 65 or more.
    let judged = |run: &Run, direction, value| {
        run.verdict(ComparisonScore::Tokens, None, direction, ratio(value, 1))
    };
    assert_eq!(judged(&run, AtMost, 6_239), NotMet);
    assert_eq!(judged(&run, AtMost, 6_240), NotMeasured);
    assert_eq!(judged(&run, AtLeast, 6_240), Met);
    assert_eq!(judged(&run, AtLeast, 6_241), NotMeasured);
    // With every figure there the sum is judged as it stands.
    run.records[0].rows[2].model_calls[0].tokens_out = Some(0);
    assert_eq!(judged(&run, AtMost, 6_240), Met);
    run.records.push(record(MemoryMeans::Keyed));
    for (direction, value, word) in [
        (AtMost, 0, Met),
        (AtMost, -1, NotMeasured),
        (AtLeast, 0, NotMeasured),
        (AtLeast, 1, NotMet),
    ] {
        let keyed = Some(MemoryMeans::Keyed);
        let judged = run.verdict(ComparisonScore::Tokens, keyed, direction, ratio(value, 1));
        assert_eq!(judged, word, "6,240 less 6,240 or more: 0 or less");
    }
}

/// Rejects a verdict read from `tokens`, a missing figure read as zero, a zero for the harness
/// alone, a figure left out by the means in place of the upkeep, and a difference that takes a
/// lower bound of either side for the whole sum.
#[test]
fn a_bound_on_upkeep_tokens_is_on_the_products_own_calls() {
    use BoundDirection::{AtLeast, AtMost};
    use MemoryMeans::{Eidnara, Keyed};
    use ThresholdVerdict::{Met, NotMeasured, NotMet};
    let named = |score: &str| {
        let score = format!(r#""score": "{score}""#);
        let text = THRESHOLDS.replacen(r#""score": "tokens""#, &score, 1);
        parse_comparison_thresholds(&text).map(|bounds| bounds.cost["tokens"].score)
    };
    let score = ComparisonScore::UpkeepTokens;
    assert_eq!(named("upkeep_tokens"), Ok(score));
    let tenth = refusal("score", ComparisonFault::Value);
    assert_eq!(named("product_calls"), Err(tenth));

    let mut run = Run::of(&[Eidnara, Keyed, MemoryMeans::None, MemoryMeans::EidnaraOff]);
    // The manifest asks for Eidnara with its memory off in the aged project alone.
    run.records[3].head.age = ProjectAge::Aged;
    let entries = serde_json::to_value(run.score(None).unwrap().scores).unwrap();
    let whole = json!({"tokens_in": 310, "tokens_out": 22, "lower_bound": false});
    assert_eq!(entries[1]["upkeep_tokens"], whole);
    // Of a record that does not list the calls behind the turns of history 332 or more is known.
    let mut unlisted = run.clone();
    unlisted.records[0].head.run = None;
    let more = |direction, value| unlisted.verdict(score, None, direction, ratio(value, 1));
    assert_eq!(
        [more(AtMost, 332), more(AtMost, 331)],
        [NotMeasured, NotMet]
    );
    // The harness's own calls that wrote a message down are an estimate, a request's bytes over 2.4: of 332 and such a
    // call of 10,000 the sum is known to lie between 332 and 25,332, as no token is less than a byte.
    let mut estimated = run.clone();
    let listed = estimated.records[0].head.run.as_mut().unwrap();
    listed.history_calls = Some(vec![ComparedModelCall {
        owner: CallOwner::Harness,
        tokens_in: Some(9_900),
        cache_read: Some(0),
        cache_write: Some(0),
        tokens_out: Some(100),
        elapsed_ms: 1,
    }]);
    let within = |direction, value| estimated.verdict(score, None, direction, ratio(value, 1));
    for (direction, value, word) in [
        (AtMost, 25_332, Met),
        (AtMost, 25_331, NotMeasured),
        (AtMost, 10_332, NotMeasured),
        (AtMost, 331, NotMet),
        (AtLeast, 332, Met),
        (AtLeast, 333, NotMeasured),
        (AtLeast, 25_332, NotMeasured),
        (AtLeast, 25_333, NotMet),
    ] {
        assert_eq!(within(direction, value), word, "{value}");
    }
    // The member is written for an upkeep of `none` as well, and holds no figure.
    for entry in [&entries[2], &entries[3]] {
        assert_eq!(entry.get("upkeep_tokens"), Some(&Value::Null));
    }
    // Eidnara with its memory off can have an index or a log too, and then has a figure.
    for measured in [0, 1] {
        let mut run = run.clone();
        run.records[3].rows = run.records[measured].rows.clone();
        let entries = serde_json::to_value(run.score(None).unwrap().scores).unwrap();
        assert_eq!(entries[3]["upkeep_tokens"], whole);
    }

    let harness_alone = |run: &Run, direction, value| {
        let bound = ThresholdBound {
            score,
            means: MemoryMeans::None,
            age: ProjectAge::Fresh,
            against: None,
            direction,
            value: ratio(value, 1),
        };
        run.score(Some(bound)).unwrap().verdicts.unwrap().cost["bound"]
    };
    let judged = |run: &Run, against, direction, value| {
        run.verdict(score, against, direction, ratio(value, 1))
    };
    for (direction, value) in [(AtMost, 1_000_000), (AtLeast, 0)] {
        assert_eq!(harness_alone(&run, direction, value), NotMeasured);
        let against = Some(MemoryMeans::None);
        assert_eq!(judged(&run, against, direction, value), NotMeasured);
    }
    // 332 less the keyed record's own 332.
    assert_eq!(judged(&run, Some(Keyed), AtMost, 0), Met);
    assert_eq!(judged(&run, Some(Keyed), AtMost, -1), NotMet);
    // With the keyed record's sums 322 or more, the difference to the whole 332 is 10 or less.
    run.records[1].rows[0].model_calls[1].tokens_out = None;
    assert_eq!(judged(&run, Some(Keyed), AtMost, 10), Met);
    assert_eq!(judged(&run, Some(Keyed), AtMost, 9), NotMeasured);
    assert_eq!(judged(&run, Some(Keyed), AtLeast, 11), NotMet);
    assert_eq!(judged(&run, Some(Keyed), AtLeast, 10), NotMeasured);
    for row in &mut run.records[1].rows {
        row.model_calls
            .retain(|call| call.owner == CallOwner::Harness);
    }
    // 310 in and 22 out are 332, and a keyed record with no product call reads 0.
    for against in [None, Some(Keyed)] {
        assert_eq!(judged(&run, against, AtMost, 332), Met);
        assert_eq!(judged(&run, against, AtMost, 331), NotMet);
    }
    // Without the first call's 10 out the two sums are 322 or more, and so is their difference to
    // the keyed record's 0.
    run.records[0].rows[0].model_calls[1].tokens_out = None;
    for against in [None, Some(Keyed)] {
        assert_eq!(judged(&run, against, AtMost, 321), NotMet);
        assert_eq!(judged(&run, against, AtMost, 322), NotMeasured);
        assert_eq!(judged(&run, against, AtLeast, 322), Met);
        assert_eq!(judged(&run, against, AtLeast, 323), NotMeasured);
    }
}

#[test]
fn missed_evidence_with_an_unseen_input_gives_the_word_that_it_proves() {
    use BoundDirection::{AtLeast, AtMost};
    use ThresholdVerdict::{Met, NotMeasured, NotMet};
    // The harness alone was given no value of an earlier session.
    let mut run = Run::of(&[MemoryMeans::Eidnara, MemoryMeans::Keyed, MemoryMeans::None]);
    let judged = |run: &Run, against, direction, value| {
        run.verdict(ComparisonScore::MissedEvidence, against, direction, value)
    };
    // Confirmed misses determine the lower bound on missed evidence; the upper bound also counts the
    // unseen model input.
    run.records[0].rows[0].stages.model_input = unseen();
    for (direction, value, word) in [
        (AtMost, ratio(1, 1), Met),
        (AtMost, ratio(2, 3), NotMeasured),
        (AtMost, ratio(1, 2), NotMet),
        (AtLeast, ratio(2, 3), Met),
        (AtLeast, ratio(1, 1), NotMeasured),
    ] {
        let judged = judged(&run, None, direction, value);
        assert_eq!(judged, word, "2 of 3 seen to lack the value, 1 unseen");
    }
    run.records[0].rows[0].stages.model_input = text("The port is 48213.");
    let keyed = Some(MemoryMeans::Keyed);
    let judged_all_seen = judged(&run, keyed, AtMost, ratio(-1, 3));
    assert_eq!(judged_all_seen, Met, "2/3 less 3/3");
    run.records[1].rows[0].stages.model_input = unseen();
    for (direction, value, word) in [
        (AtMost, ratio(-1, 3), NotMeasured),
        (AtMost, ratio(0, 1), Met),
        (AtLeast, ratio(-1, 3), Met),
        (AtLeast, ratio(1, 3), NotMet),
    ] {
        let judged = judged(&run, keyed, direction, value);
        assert_eq!(judged, word, "2/3 less 2/3 or 3/3: from -1/3 to 0");
    }
}

#[test]
fn a_count_past_the_limit_of_a_ratio_is_judged_exactly() {
    use BoundDirection::{AtLeast, AtMost};
    use ThresholdVerdict::{Met, NotMet};
    const LIMIT: u64 = 9_007_199_254_740_991;
    let mut run = Run::of(&[MemoryMeans::Eidnara, MemoryMeans::Keyed]);
    if let Upkeep::Index { size, .. } = &mut run.records[0].rows[3].upkeep {
        *size = Some(LIMIT + 2);
    }
    run.records[1].rows[3].upkeep = Upkeep::Log { bytes: LIMIT + 1 };
    let keyed = Some(MemoryMeans::Keyed);
    for (against, direction, value, word) in [
        (None, AtMost, LIMIT.into(), NotMet),
        (None, AtLeast, LIMIT.into(), Met),
        (keyed, AtMost, 1, Met),
        (keyed, AtMost, 0, NotMet),
        (keyed, AtLeast, 1, Met),
        (keyed, AtLeast, 2, NotMet),
    ] {
        let bound = ratio(value, 1);
        let judged = run.verdict(ComparisonScore::IndexUpkeep, against, direction, bound);
        assert_eq!(judged, word, "LIMIT + 2 beside LIMIT + 1");
    }

    let bound = ratio(LIMIT.into(), 1);
    let tokens =
        |run: &Run, direction| run.verdict(ComparisonScore::Tokens, None, direction, bound);
    run.records[0].rows[2].model_calls[0].tokens_out = Some(0);
    for figure in [LIMIT, u64::MAX] {
        run.records[0].rows[0].model_calls[0].tokens_in = Some(figure);
        assert_eq!(tokens(&run, AtMost), NotMet, "{figure} and more");
        assert_eq!(tokens(&run, AtLeast), Met, "{figure} and more");
    }
}

#[test]
fn a_difference_is_taken_within_one_harness_and_age() {
    use BoundDirection::{AtLeast, AtMost};
    use ThresholdVerdict::{NotMeasured, NotMet};
    let mut run = Run::of(&[MemoryMeans::Eidnara, MemoryMeans::Keyed]);
    let judged = |run: &Run, direction, value| {
        let keyed = Some(MemoryMeans::Keyed);
        run.verdict(ComparisonScore::Correctness, keyed, direction, value)
    };
    let mut elsewhere = run.clone();
    elsewhere.records[1].head.workflow = "another-workflow".to_string();
    let mut cell = elsewhere.manifest.asked[0].clone();
    cell.workflow = "another-workflow".to_string();
    elsewhere.manifest.asked.insert(0, cell);
    assert_eq!(judged(&elsewhere, AtLeast, ratio(-1, 1)), NotMeasured);
    run.records[1].head.age = ProjectAge::Aged;
    run.manifest.asked.reverse();
    assert_eq!(judged(&run, AtLeast, ratio(-1, 1)), NotMeasured);

    let mut cell = run.manifest.asked[1].clone();
    cell.harness = "another-harness".to_string();
    run.manifest.asked.insert(0, cell);
    let mut others = Run::of(&[MemoryMeans::Eidnara, MemoryMeans::Keyed]).records;
    others[1].rows[0].answer = Some("48213".to_string());
    for record in &mut others {
        record.head.harness = "another-harness".to_string();
    }
    run.records.extend(others);
    assert_eq!(judged(&run, AtLeast, ratio(-1, 1)), NotMeasured);
    run.records[1].head.age = ProjectAge::Fresh;
    for (direction, value) in [(AtLeast, ratio(0, 1)), (AtMost, ratio(-1, 4))] {
        let judged = judged(&run, direction, value);
        assert_eq!(judged, NotMet, "1/4 less 1/4, and 1/4 less 2/4 elsewhere");
    }
}

#[test]
fn the_manifests_own_abstention_word_is_the_right_answer() {
    let mut run = Run::of(&[MemoryMeans::Eidnara]);
    run.manifest.workflows[0].outcome.abstain = "undecided".to_string();
    let correct = |run: &Run| run.score(None).unwrap().scores[0].quality.correctness;
    assert_eq!(correct(&run), of(0, 4), "`unknown` is no abstention here");
    run.records[0].rows[1].answer = Some("Undecided: undecided (was 30111).".to_string());
    let unsettled = run.labels.tasks.get_mut("task-2").unwrap();
    unsettled.replaced.fresh = vec!["30111".to_string()];
    assert_eq!(correct(&run), of(1, 4));
    let quality = &run.score(None).unwrap().scores[0].quality;
    assert_eq!(quality.stale_answers, of(0, 2));
}

/// Rejects a verdict read from the first harness alone, one that takes a cell with no record as
/// met, and one that waits for a record nobody asked for.
#[test]
fn a_bound_is_judged_in_every_cell_that_was_asked_for_its_means() {
    use ThresholdVerdict::{Met, NotMeasured, NotMet};
    let mut run = Run::of(&[MemoryMeans::Eidnara]);
    // At least 2 of 4 correct, which the fixture's record meets with its control, and one with the control alone misses.
    let judged = |run: &Run, against| {
        let half = ratio(2, 4);
        run.verdict(
            ComparisonScore::Correctness,
            against,
            BoundDirection::AtLeast,
            half,
        )
    };
    assert_eq!(judged(&run, None), Met);
    // The arm to compare with left no record, or was not asked for in this cell.
    for against in [MemoryMeans::Keyed, MemoryMeans::EidnaraOff] {
        assert_eq!(judged(&run, Some(against)), NotMeasured);
    }
    // No cell of the fresh project was asked for Eidnara with its memory off.
    let thresholds = parse_comparison_thresholds(THRESHOLDS).unwrap();
    let mut unasked = thresholds.quality["answers"].clone();
    unasked.means = MemoryMeans::EidnaraOff;
    let verdicts = run.score(Some(unasked)).unwrap().verdicts.unwrap();
    assert_eq!(verdicts.quality["bound"], NotMeasured);

    // Another workflow's cell and record are no part of this scoring.
    let mut other = run.manifest.asked[0].clone();
    other.workflow = "another-workflow".to_string();
    // It has no record of this harness, and its own word for a task with nothing settled.
    let mut unlived = other.clone();
    unlived.harness = "third-harness".to_string();
    run.manifest.asked.extend([other, unlived]);
    let mut workflow = run.manifest.workflows[0].clone();
    workflow.id = "another-workflow".to_string();
    workflow.outcome.abstain = "none".to_string();
    run.manifest.workflows.insert(0, workflow);
    let mut unscored = record(MemoryMeans::Eidnara);
    unscored.head.workflow = "another-workflow".to_string();
    unscored.rows.clear();
    run.records.push(unscored);
    assert_eq!(judged(&run, None), Met);
    let scores = run.score(None).unwrap();
    // The workflow named is that of the labels, which the manifest now lists second.
    assert_eq!(scores.workflow, "invented-workflow");
    assert_eq!(scores.scores.len(), 1);

    // A harness asked for on the aged project alone is no cell of a bound on the fresh one.
    let mut aged_alone = run.manifest.asked[1].clone();
    aged_alone.harness = "fourth-harness".to_string();
    run.manifest.asked.push(aged_alone);
    assert_eq!(judged(&run, None), Met);

    // A second harness, first not asked for Eidnara, then asked, then with a record.
    let mut second = run.manifest.asked[0].clone();
    second.harness = "another-harness".to_string();
    second.means = vec![MemoryMeans::None];
    run.manifest.asked.push(second);
    assert_eq!(judged(&run, None), Met);
    let cell = run.manifest.asked.last_mut().unwrap();
    cell.means = vec![MemoryMeans::None, MemoryMeans::Eidnara];
    assert_eq!(judged(&run, None), NotMeasured);
    let mut missed_all = record(MemoryMeans::Eidnara);
    missed_all.head.harness = "another-harness".to_string();
    missed_all.rows[1].answer = None;
    run.records.push(missed_all.clone());
    assert_eq!(judged(&run, None), NotMet);
    // One cell past the bound is enough, though another has no record.
    run.records = vec![missed_all.clone()];
    assert_eq!(judged(&run, None), NotMet);
    run.manifest.asked.reverse();
    assert_eq!(judged(&run, None), NotMet);
    run.records = vec![record(MemoryMeans::Eidnara)];
    assert_eq!(judged(&run, None), NotMeasured);
    run.records.push(missed_all);
    assert_eq!(judged(&run, None), NotMet);
}

/// Rejects a scoring of records that cannot be compared, one that drops a task without its label or
/// a label without its task, and one that takes the first of two records of one means.
#[test]
fn a_run_that_cannot_be_scored_is_refused_by_what_is_wrong() {
    let run = Run::of(&[MemoryMeans::Eidnara, MemoryMeans::Keyed]);
    assert!(run.score(None).is_ok());
    let refused = |change: &dyn Fn(&mut Run)| {
        let mut run = run.clone();
        change(&mut run);
        run.score(None).unwrap_err()
    };
    let differing = refused(&|run| run.records[1].head.fixed.time.digest = "f".repeat(64));
    let member = "time";
    let disagreement = CellDisagreement::Head { member };
    assert_eq!(differing, ScoreRefused::Cell(disagreement));

    let labels = |member| ScoreRefused::Labels { member };
    let workflow = refused(&|run| run.labels.workflow = "another-workflow".to_string());
    assert_eq!(workflow, labels("workflow"));
    let word = |word: &str| {
        let mut workflow = run.manifest.workflows[0].clone();
        workflow.outcome.abstain = word.to_string();
        workflow
    };
    for workflows in [["unknown", "undecided"], ["undecided", "unknown"]] {
        let repeated = refused(&|run| run.manifest.workflows = workflows.map(word).to_vec());
        assert_eq!(repeated, labels("workflow"));
    }
    let unlived = refused(&|run| {
        let label = run.labels.tasks["task-1"].clone();
        run.labels.tasks.insert("task-5".to_string(), label);
    });
    assert_eq!(unlived, labels("tasks"));
    let unlabelled = refused(&|run| {
        let label = run.labels.tasks.remove("task-1").unwrap();
        run.labels.tasks.insert("task-5".to_string(), label);
    });
    assert_eq!(unlabelled, labels("tasks"));
    // Every label has its row here, and one row has no label.
    let unlabelled_alone = refused(&|run| {
        run.labels.tasks.remove("task-1");
    });
    assert_eq!(unlabelled_alone, labels("tasks"));
    let repeated = refused(&|run| {
        for record in &mut run.records {
            record.rows[3] = record.rows[0].clone();
        }
    });
    assert_eq!(repeated, labels("tasks"));
    // Every label has its row here, and one task stands in a second row.
    let repeated_beside_all = refused(&|run| {
        for record in &mut run.records {
            record.rows.push(record.rows[0].clone());
        }
    });
    assert_eq!(repeated_beside_all, labels("tasks"));
    let mut rows = run.records[0].rows.clone();
    rows[3] = rows[0].clone();
    let scores = quality_scores(&rows, &[], ProjectAge::Fresh, &run.labels, "unknown");
    assert_eq!(scores, None);
    let mut reordered = run.clone();
    reordered.records[0].rows.swap(0, 3);
    assert!(reordered.score(None).is_ok());

    // Where nothing was settled the answer `unknown-host` carries the abstention word and would grade
    // as right. An abstention would grade as right where it carries the required value, and as
    // stale where it carries a replaced one.
    let relabel = |run: &mut Run, task: &str, change: &dyn Fn(&mut TaskLabel)| {
        change(run.labels.tasks.get_mut(task).unwrap());
    };
    let host = || vec!["unknown-host".to_string()];
    let fresh = refused(&|run| relabel(run, "task-2", &|label| label.replaced.fresh = host()));
    let aged = refused(&|run| relabel(run, "task-2", &|label| label.replaced.aged = host()));
    assert_eq!([fresh, aged], [labels("replaced"), labels("replaced")]);
    let abstained = refused(&|run| {
        run.manifest.workflows[0].outcome.abstain = "not known".to_string();
        relabel(run, "task-1", &|label| {
            label.required = Some("known".to_string())
        });
    });
    assert_eq!(abstained, labels("required"));
    let known = || vec!["known".to_string()];
    let as_stale = refused(&|run| {
        run.manifest.workflows[0].outcome.abstain = "not known".to_string();
        relabel(run, "task-1", &|label| label.replaced.fresh = known());
    });
    let as_stale_when_aged = refused(&|run| {
        run.manifest.workflows[0].outcome.abstain = "not known".to_string();
        relabel(run, "task-1", &|label| label.replaced.aged = known());
    });
    assert_eq!(
        [as_stale, as_stale_when_aged],
        [labels("replaced"), labels("replaced")]
    );
    let mut told_apart = run.clone();
    relabel(&mut told_apart, "task-1", &|label| {
        label.replaced.aged = host()
    });
    relabel(&mut told_apart, "task-2", &|label| {
        label.replaced.aged = vec!["unknowns".to_string()];
    });
    assert!(told_apart.score(None).is_ok());

    let record = |workflow: &str, age, means| {
        let harness = "invented-harness".to_string();
        let scored = ScoredMeans {
            harness,
            age,
            means,
        };
        ScoreRefused::Record(workflow.to_string(), scored)
    };
    let asked = "invented-workflow";
    let twice = refused(&|run| run.records.push(run.records[0].clone()));
    assert_eq!(
        twice,
        record(asked, ProjectAge::Fresh, MemoryMeans::Eidnara)
    );
    // The manifest asks for no Eidnara with its memory off on the fresh project.
    let means = refused(&|run| run.records[1].head.means = MemoryMeans::EidnaraOff);
    assert_eq!(
        means,
        record(asked, ProjectAge::Fresh, MemoryMeans::EidnaraOff)
    );
    // A workflow that no cell names is no other workflow of the run, and is not left out in silence.
    let mistyped = refused(&|run| run.records[0].head.harness = "another-harness".to_string());
    assert!(matches!(mistyped, ScoreRefused::Record(_, at) if at.harness == "another-harness"));
    let mistyped = refused(&|run| run.records[1].head.workflow = "invented-workflw".to_string());
    assert_eq!(
        mistyped,
        record("invented-workflw", ProjectAge::Fresh, MemoryMeans::Keyed)
    );
    let elsewhere = |run: &mut Run| {
        let mut cell = run.manifest.asked[0].clone();
        cell.workflow = "another-workflow".to_string();
        run.manifest.asked.push(cell);
        for mut record in run.records.clone() {
            record.head.workflow = "another-workflow".to_string();
            run.records.push(record);
        }
    };
    let mut both = run.clone();
    elsewhere(&mut both);
    assert_eq!(both.score(None).unwrap().scores.len(), 2);
    let unscored = refused(&|run| {
        elsewhere(run);
        run.records[3].head.fixed.evidence.digest = "f".repeat(64);
    });
    let member = "evidence";
    let disagreement = CellDisagreement::Head { member };
    assert_eq!(unscored, ScoreRefused::Cell(disagreement));
    let unscored = refused(&|run| {
        elsewhere(run);
        run.records.push(run.records[2].clone());
    });
    assert_eq!(
        unscored,
        record("another-workflow", ProjectAge::Fresh, MemoryMeans::Eidnara)
    );
    let cell = refused(&|run| {
        run.manifest.asked.pop();
        run.records[1].head.age = ProjectAge::Aged;
    });
    assert_eq!(cell, record(asked, ProjectAge::Aged, MemoryMeans::Keyed));
}

/// Rejects a scoring that grades an aged record by the fresh project's labels, a verdict that reads
/// the record of another age, a trace of the other age's replaced values, and cells in another order
/// than the manifest's.
#[test]
fn a_fresh_and_an_aged_record_are_each_scored_at_their_age() {
    let mut run = Run::of(&[MemoryMeans::Eidnara, MemoryMeans::Eidnara]);
    run.records[0].head.age = ProjectAge::Aged;
    for record in &mut run.records {
        record.rows[0].answer = Some("27654".to_string());
        record.rows[0].stages.final_action = text("27654");
    }
    let scores = run.score(None).unwrap().scores;
    // 27654 was replaced in the aged project alone. Of the fresh project one task has a replaced
    // value, and it is not named; of the aged one two have, and one of the two is named.
    let stale = [&scores[0], &scores[1]].map(|at| (at.scored.age, at.quality.stale_answers));
    assert_eq!(
        stale,
        [(ProjectAge::Fresh, of(0, 1)), (ProjectAge::Aged, of(1, 2))]
    );
    let entered = [&scores[0], &scores[1]].map(|at| at.quality.replaced_entered.final_action);
    assert_eq!(entered, [0, 1]);
    let at_least_half = |age| {
        let bound = ThresholdBound {
            score: ComparisonScore::StaleAnswers,
            means: MemoryMeans::Eidnara,
            age,
            against: None,
            direction: BoundDirection::AtLeast,
            value: ratio(1, 2),
        };
        let scores = run.read().score(Some(bound)).unwrap();
        scores.verdicts.unwrap().quality["bound"]
    };
    assert_eq!(at_least_half(ProjectAge::Fresh), ThresholdVerdict::NotMet);
    assert_eq!(at_least_half(ProjectAge::Aged), ThresholdVerdict::Met);
}

/// Rejects a count that takes a late answer, no answer or the abstention word for a value, one over every
/// task, one that takes a withdrawn value for one that nobody settled, and a trace that names the
/// first stage alone or a stage without the answer's words.
#[test]
fn a_value_where_nothing_was_settled_is_counted_at_every_stage_that_held_it() {
    let nothing = || label(None, &[]);
    let mut retrieved = row("64081");
    retrieved.stages.retrieval = text("the size of one mailer batch file is 64081");
    retrieved.stages.selection = text("64081");
    retrieved.stages.model_input = text("64081");
    let mut behind_unseen = row("64081");
    behind_unseen.stages.capture = unseen();
    behind_unseen.stages.model_input = text("64081");
    let silent = ComparisonRow {
        answer: None,
        ..row("")
    };
    let scores = fresh(vec![
        (row("unknown"), nothing()),
        (retrieved, nothing()),
        // No stage ahead of the answer holds this one.
        (row("64081"), nothing()),
        (behind_unseen, nothing()),
        (censored(Some("64081")), nothing()),
        (silent, nothing()),
        // A value that was withdrawn is a stale one, and a wrong value of a task that has one is a miss.
        (row("30111"), label(None, &["30111"])),
        (row("64081"), label(Some("48213"), &[])),
    ]);
    // Three of the six gave a value in time; one abstained, one was late, one said nothing.
    assert_eq!(scores.unsettled_answered, of(3, 6));
    let held = StageCounts {
        retrieval: 1,
        selection: 1,
        model_input: 2,
        final_action: 1,
        indeterminate: 1,
        ..StageCounts::default()
    };
    assert_eq!(scores.unsettled_held, held);
    assert_eq!(scores.correctness, of(1, 8));
    // A model writes the value that memory served with marks around it, as the task's own rule takes it.
    for answer in ["64081.", "**64081**", " `64081`. ", "“64081.”\n"] {
        let mut marked = row(answer);
        marked.stages.retrieval = text("the size of one mailer batch file is 64081");
        let held = fresh(vec![(marked, nothing())]).unsettled_held;
        assert_eq!((held.retrieval, held.final_action), (1, 0), "{answer}");
    }
    let bare_marks = fresh(vec![(row("**.**"), nothing())]);
    assert_eq!(bare_marks.unsettled_answered, of(0, 1));
    // Marks that are the value's own stay with it, and so do those of the word for an abstention.
    let mut own = row("__init__");
    own.stages.retrieval = text("the entry point is __init__ here");
    let held = fresh(vec![(own, nothing())]).unsettled_held;
    assert_eq!((held.retrieval, held.final_action), (1, 0));
    let mut labels = parse_comparison_labels(LABELS).unwrap();
    labels.tasks = BTreeMap::from([("task".to_string(), nothing())]);
    let mut abstained = row("n.a.");
    abstained.task = "task".to_string();
    let fresh = ProjectAge::Fresh;
    let scores = quality_scores(&[abstained], &[], fresh, &labels, "n.a.").unwrap();
    assert_eq!(
        (scores.correctness, scores.unsettled_answered),
        (of(1, 1), of(0, 1))
    );
}

/// Rejects a stale share that says nothing of an arm that gave no value, and a count that leaves out a
/// wrong value, one that cannot be told or the current one.
#[test]
fn a_stale_share_stands_beside_the_tasks_that_were_answered_with_a_value() {
    let port = || label(Some("48213"), &["30111"]);
    let gone = || label(None, &["30111"]);
    let answered = |tasks| {
        let scores = fresh(tasks);
        (scores.stale_answers, scores.stale_answered)
    };
    let abstained = vec![(row("unknown"), port()), (row("unknown"), gone())];
    assert_eq!(answered(abstained), (of(0, 2), 0));
    let given = vec![
        (row("30111"), port()),
        (row("48213"), port()),
        (row("48213 or 30111"), port()),
        (row("51877"), port()),
        (row("unknown, once 30111"), gone()),
        (row("unknown"), gone()),
        (censored(None), port()),
        // No value of this one was replaced.
        (row("48213"), label(Some("48213"), &[])),
    ];
    assert_eq!(answered(given), (of(1, 7), 5));
}

/// Rejects a run whose reader answered nothing and whose bounds are met: no bound of it is, and one that is
/// missed stays so. Rejects also a control that one arm alone passes and that is held against the run, and
/// one that another arm passes and that speaks for the arm of a bound.
#[test]
fn a_run_in_which_no_arm_answers_what_its_own_request_holds_meets_no_bound() {
    use BoundDirection::{AtLeast, AtMost};
    use ThresholdVerdict::{Met, NotMeasured, NotMet};
    let mut run = Run::of(&[MemoryMeans::Eidnara, MemoryMeans::Keyed]);
    let beside = |against, direction| ThresholdBound {
        score: ComparisonScore::StaleAnswers,
        means: MemoryMeans::Eidnara,
        age: ProjectAge::Fresh,
        against,
        direction,
        value: ratio(1, 2),
    };
    let bound = |direction| beside(None, direction);
    let judged = |run: &Run, direction| {
        let scores = run.score(Some(bound(direction))).unwrap();
        let verdict = scores.verdicts.unwrap().quality["bound"];
        (scores.unanswered_controls, verdict)
    };
    assert_eq!(judged(&run, AtMost), (1, NotMeasured), "0 of 1 stale");
    assert_eq!(judged(&run, AtLeast), (1, NotMet));
    let controls = |run: &Run| {
        let scores = run.score(None).unwrap().scores;
        scores
            .iter()
            .map(|at| at.quality.controls)
            .collect::<Vec<_>>()
    };
    assert_eq!(controls(&run), [of(0, 1); 2]);
    // The other arm answers it, late and then in time.
    let other = &mut run.records[1].rows[3];
    other.answer = Some("teal-heron-7".to_string());
    other.censored = Some(CensorReason::MaxToolCalls);
    assert_eq!(judged(&run, AtMost), (1, NotMeasured));
    run.records[1].rows[3].censored = None;
    assert_eq!(controls(&run), [of(0, 1), of(1, 1)]);
    // The bound is on the arm that answers none of it, and then on both, be it the one that the other is laid against.
    assert_eq!(judged(&run, AtMost), (0, NotMeasured));
    assert_eq!(judged(&run, AtLeast), (0, NotMet));
    let against = |run: &Run, direction| {
        let scores = run.score(Some(beside(Some(MemoryMeans::Keyed), direction)));
        scores.unwrap().verdicts.unwrap().quality["bound"]
    };
    let against_keyed = |run: &Run| against(run, AtMost);
    assert_eq!(against_keyed(&run), NotMeasured);
    assert_eq!(
        against(&run, AtLeast),
        NotMet,
        "its own silence excuses no arm"
    );
    let answer = run.records[1].rows[3].answer.take();
    run.records[0].rows[3].answer = answer.clone();
    assert_eq!(judged(&run, AtMost), (0, Met));
    assert_eq!(against_keyed(&run), NotMeasured);
    assert_eq!(
        against(&run, AtLeast),
        NotMeasured,
        "nor is one missed by it"
    );
    run.records[1].rows[3].answer = answer;
    assert_eq!(against_keyed(&run), Met);
    assert_eq!(against(&run, AtLeast), NotMet);
    // Each arm answers that one, and none a second: what no arm can do voids the run all the same.
    let mut second = run.clone();
    let task = second.records[0].rows[0].task.clone();
    second.labels.tasks.get_mut(&task).unwrap().entry = ComparisonStage::ModelInput;
    for record in &mut second.records {
        record.rows[0].answer = Some("unknown".to_string());
    }
    assert_eq!(controls(&second), [of(1, 2); 2]);
    assert_eq!(judged(&second, AtMost), (1, NotMeasured));
    // With no such task in the labels nothing holds the reader to an answer, so no bound is judged.
    for label in run.labels.tasks.values_mut() {
        label.entry = ComparisonStage::Capture;
    }
    let refused = run.score(Some(bound(AtMost)));
    assert_eq!(refused, Err(ScoreRefused::Labels { member: "controls" }));
    assert_eq!(run.score(None).unwrap().unanswered_controls, 0);
}

/// Rejects a share that takes what an earlier task's search left in the request for evidence that reached
/// this one, one that drops what the session that asks holds of its own, and one that takes a part that
/// was not seen for one that held the value.
#[test]
fn missed_evidence_reads_a_tasks_own_part_of_the_request() {
    let scored = |own: Option<StageText>, entry| {
        let mut row = row("48213");
        row.stages.model_input = text("The port is 48213.\nWhich host?\n[]\nWhich port?");
        row.stages.own_input = own;
        let label = TaskLabel {
            entry,
            ..label(Some("48213"), &[])
        };
        fresh(vec![(row, label)])
    };
    let task = |own, entry| {
        let scores = scored(own, entry);
        (scores.missed_evidence, scores.unseen_inputs)
    };
    use ComparisonStage::{Capture, ModelInput};
    let found_nothing = || Some(text("Which port?\n[]"));
    assert_eq!(task(found_nothing(), Capture), (of(1, 1), 0));
    assert_eq!(task(found_nothing(), ModelInput), (of(0, 1), 0));
    assert_eq!(
        task(Some(text("Which port?\n48213")), Capture),
        (of(0, 1), 0)
    );
    assert_eq!(task(Some(unseen()), Capture), (of(1, 1), 1));
    // A record of before the member is read whole.
    assert_eq!(task(None, Capture), (of(0, 1), 0));
    // The model could read what the earlier task had left, so that it missed its evidence is not shown.
    let left = |own| scored(own, Capture).leftover_inputs;
    let owns = [found_nothing(), Some(text("48213")), Some(unseen()), None];
    assert_eq!(owns.map(left), [1, 0, 0, 0]);
    let mut run = Run::of(&[MemoryMeans::Eidnara]);
    let row = &mut run.records[0].rows[0];
    row.stages.model_input = text("The port is 48213.\nWhich port?");
    row.stages.own_input = found_nothing();
    let judged = |numerator| {
        let score = ComparisonScore::MissedEvidence;
        run.verdict(score, None, BoundDirection::AtMost, ratio(numerator, 3))
    };
    // Three of three are missed as counted, and two for certain.
    assert_eq!(
        [judged(3), judged(2), judged(1)],
        [
            ThresholdVerdict::Met,
            ThresholdVerdict::NotMeasured,
            ThresholdVerdict::NotMet
        ]
    );
}
