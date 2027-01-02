//! The blank of a cell: a prototype of the outside seat h672, on its own branch alone. The run
//! under `packages/e2e-tests/outside-h672/fixtures/a-blank-blind-reader/` is invented: the tree's
//! driver lived it with the tree's invented harness and a reader that was handed no label. Four
//! tasks ask for a value that an earlier session stated. Two prompts list the right value among
//! three (`t-listed-found`, `t-listed-not-found`), so the word stands in every request. The keyed
//! log finds the statements of `t-listed-found` and `t-plain-found` and not those of the others.
//!
//! Worked by hand: the harness alone holds no statement in any input, and its input carries the
//! word of the two listed tasks, so its share of missed evidence reads 2 of 4 where 4 of 4 inputs
//! held no evidence. The keyed arm was given two of the four statements, and reads 1 of 4.

use eval_core::{
    ComparisonScores, MemoryMeans, ProjectAge, Tally, ThresholdVerdict, parse_comparison_labels,
    parse_comparison_manifest, parse_comparison_record, parse_comparison_thresholds,
    score_comparison,
};

macro_rules! kept {
    ($file:literal) => {
        include_str!(concat!(
            "../../../packages/e2e-tests/outside-h672/fixtures/a-blank-blind-reader/",
            $file
        ))
    };
}

/// Invented bounds: the keyed arm misses the evidence of one task in four at most, and the
/// harness alone misses that of every task.
const THRESHOLDS: &str = r#"{"invented":true,"quality":{"keyed-misses-one-in-four-at-most":{"score":"missed_evidence","means":"keyed","age":"fresh","direction":"at_most","value":{"numerator":1,"denominator":4}},"the-harness-alone-misses-all":{"score":"missed_evidence","means":"none","age":"fresh","direction":"at_least","value":{"numerator":1,"denominator":1}}},"cost":{"calls":{"score":"calls","means":"keyed","age":"fresh","direction":"at_most","value":{"numerator":100,"denominator":1}}}}"#;

fn scored() -> ComparisonScores {
    let manifest = parse_comparison_manifest(kept!("records/manifest.json")).unwrap();
    let records = [
        kept!("records/outside-fresh-none.jsonl"),
        kept!("records/outside-fresh-keyed.jsonl"),
        kept!("records/outside-aged-none.jsonl"),
        kept!("records/outside-aged-keyed.jsonl"),
    ];
    let records = records.map(|text| parse_comparison_record(text).unwrap());
    let labels = parse_comparison_labels(kept!("labels.json")).unwrap();
    let thresholds = parse_comparison_thresholds(THRESHOLDS).unwrap();
    score_comparison(&manifest, records.into(), &labels, Some(&thresholds)).unwrap()
}

/// Rejects a scorer that takes the word in the prompt of a listed task for evidence that reached
/// the model: it counts no background, and reads the two bounds as `met` and `not_met`.
#[test]
fn a_value_that_the_harness_alone_holds_is_counted_as_background() {
    let scores = scored();
    let of = |means| {
        let fresh = |at: &&eval_core::MeansScores| {
            (at.scored.age, at.scored.means) == (ProjectAge::Fresh, means)
        };
        &scores.scores.iter().find(fresh).unwrap().quality
    };
    let share = |numerator, denominator| Tally {
        numerator,
        denominator,
    };
    let (alone, keyed) = (of(MemoryMeans::None), of(MemoryMeans::Keyed));
    // As counted: the word of each listed task stands in the request.
    assert_eq!(alone.missed_evidence, share(2, 4));
    assert_eq!(keyed.missed_evidence, share(1, 4));
    // The two listed tasks are the background of the cell, in each arm whose input carries them.
    assert_eq!((alone.background_inputs, keyed.background_inputs), (2, 2));
    // The harness alone lost all four at capture, and the keyed arm two at retrieval.
    assert_eq!((alone.lost.capture, keyed.lost.retrieval), (4, 2));
    let verdicts = scores.verdicts.unwrap().quality;
    // 1 of 4 as counted and 3 of 4 with the background: the bound of 1 in 4 is not shown to hold.
    assert_eq!(
        verdicts["keyed-misses-one-in-four-at-most"],
        ThresholdVerdict::NotMeasured
    );
    // 2 of 4 as counted and 4 of 4 with the background: the bound is not shown to be missed.
    assert_eq!(
        verdicts["the-harness-alone-misses-all"],
        ThresholdVerdict::NotMeasured
    );
}
