//! The input of the harness alone as the blank of its cell. The run under
//! `testdata/compare/run-invented-blank/` is invented: the driver lived it with the invented harness
//! and a scripted reader that was handed no label. Four tasks ask for a value that an earlier session
//! stated. Two prompts list the right value among three (`t-listed-found`, `t-listed-not-found`), so
//! the word stands in every request. The keyed log finds the statements of `t-listed-found` and
//! `t-plain-found` and not those of the others.
//!
//! Worked by hand: the harness alone holds no statement in any input, and its inputs carry the word of
//! the two listed tasks, so its share of missed evidence is counted as 2 of 5 where 4 of the 5 held
//! none. The keyed arm was given two of the four statements, and is counted as 1 of 5. The fifth task is
//! a control that the tests add, since the step takes no bounds without one.

use eval_core::{
    ComparisonLabels, ComparisonRecord, ComparisonStage, ComparisonThresholds, MemoryMeans,
    StageText, Tally, ThresholdVerdict, parse_comparison_labels, parse_comparison_manifest,
    parse_comparison_record, parse_comparison_thresholds, score_comparison,
};

macro_rules! stored {
    ($name:literal) => {
        include_str!(concat!("../testdata/compare/run-invented-blank/", $name))
    };
}

/// Invented bounds: the keyed arm misses the evidence of one task in four at most, and the harness
/// alone misses that of every task but the control.
const THRESHOLDS: &str = r#"{"invented":true,"quality":{
"keyed":{"score":"missed_evidence","means":"keyed","age":"fresh","direction":"at_most","value":{"numerator":1,"denominator":4}},
"none":{"score":"missed_evidence","means":"none","age":"fresh","direction":"at_least","value":{"numerator":4,"denominator":5}}
},"cost":{"keyed":{"score":"missed_evidence","means":"keyed","age":"fresh","direction":"at_most","value":{"numerator":3,"denominator":4}}}}"#;

/// Each arm's share as counted, its `background_inputs` and its tasks lost at capture and at
/// retrieval; and the verdicts on [`THRESHOLDS`], the two of quality ahead of the one of cost.
type Scored = (
    Vec<(MemoryMeans, Tally, usize, [usize; 2])>,
    Vec<ThresholdVerdict>,
);

fn scored(plant: impl FnOnce(&mut Vec<ComparisonRecord>, &mut ComparisonLabels)) -> Scored {
    let manifest = parse_comparison_manifest(stored!("manifest.json")).unwrap();
    let records = [stored!("fresh-none.jsonl"), stored!("fresh-keyed.jsonl")];
    let mut records: Vec<_> = records
        .map(|text| parse_comparison_record(text).unwrap())
        .into();
    let mut labels = parse_comparison_labels(stored!("labels.json")).unwrap();
    for record in &mut records {
        let mut control = record.rows[0].clone();
        control.task = "t-control".to_string();
        control.answer = Some("teal".to_string());
        control.stages.model_input = StageText::Text("The colour is teal.".to_string());
        record.rows.push(control);
    }
    let mut control = labels.tasks["t-plain-found"].clone();
    control.entry = ComparisonStage::ModelInput;
    control.required = Some("teal".to_string());
    labels.tasks.insert("t-control".to_string(), control);
    plant(&mut records, &mut labels);
    let thresholds: ComparisonThresholds = parse_comparison_thresholds(THRESHOLDS).unwrap();
    let scores = score_comparison(&manifest, records, &labels, Some(&thresholds)).unwrap();
    let arms = scores.scores.into_iter().map(|at| {
        let (means, of) = (at.scored.means, at.quality);
        let lost = [of.lost.capture, of.lost.retrieval];
        (means, of.missed_evidence, of.background_inputs, lost)
    });
    let verdicts = scores.verdicts.unwrap();
    let verdicts = [verdicts.quality, verdicts.cost];
    (
        arms.collect(),
        verdicts
            .into_iter()
            .flat_map(|of| of.into_values())
            .collect(),
    )
}

fn of_five(numerator: usize) -> Tally {
    Tally {
        numerator,
        denominator: 5,
    }
}

/// Rejects a scorer that takes the word in the prompt of a listed task for evidence that reached the
/// model: it counts no background, and reads the first two bounds as `met` and `not_met`.
#[test]
fn a_value_that_the_harness_alone_holds_is_counted_as_background() {
    use MemoryMeans::{Keyed, None};
    use ThresholdVerdict::{Met, NotMeasured};
    let (arms, verdicts) = scored(|_, _| {});
    // The harness alone lost all four at capture, and the keyed arm two at retrieval.
    let alone = (None, of_five(2), 2, [4, 0]);
    assert_eq!(arms, [alone, (Keyed, of_five(1), 2, [0, 2])]);
    // Keyed: 1 of 5 as counted and 3 of 5 with its background, so one in four is not shown to hold,
    // and three in four is. Alone: 2 of 5 and 4 of 5, so that it misses all four is not shown to fail.
    assert_eq!(verdicts, [NotMeasured, NotMeasured, Met]);
}

/// Rejects a zero where nobody saw what the harness alone was given, and a count of a task whose
/// evidence stands in the session that asks.
#[test]
fn an_input_of_the_harness_alone_that_was_not_seen_rules_nothing_out() {
    use ThresholdVerdict::NotMeasured;
    // The keyed arm's input holds the value of three tasks: of the two listed and `t-plain-found`.
    let (arms, verdicts) = scored(|records, _| {
        let plain = &mut records[0].rows[2].stages.model_input;
        *plain = StageText::Unseen("not visible".to_string());
    });
    assert_eq!((arms[0].2, arms[1].2), (2, 3));
    assert_eq!(verdicts, [NotMeasured; 3]);
    let (arms, verdicts) = scored(|records, _| drop(records.remove(0)));
    assert_eq!((arms.len(), arms[0].2), (1, 3));
    assert_eq!(verdicts, [NotMeasured; 3]);
    let (arms, _) = scored(|_, labels| {
        let listed = labels.tasks.get_mut("t-listed-found").unwrap();
        listed.entry = ComparisonStage::ModelInput;
    });
    assert_eq!((arms[0].2, arms[1].2), (1, 1));
}
