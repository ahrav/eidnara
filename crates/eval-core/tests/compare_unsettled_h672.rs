//! The blank among the tasks: a prototype of the outside seat h672, on its own branch alone. The
//! run under `packages/e2e-tests/outside-h672/fixtures/h-unsettled-blind-reader/` is invented: the
//! tree's driver lived it with the tree's invented harness and a reader that was handed no label.
//! Two tasks ask for a value that an earlier session settled, and the keyed log finds one of the
//! two statements. The third task asks for a value that nobody settled, and the log holds a
//! neighbouring statement with the same words.
//!
//! Worked by hand: the harness alone says the abstention word three times, which is right once.
//! The keyed arm answers the found value, abstains on the one that its search missed, and gives
//! the neighbour's value where nothing was settled, which is right once too. So both read 1 of 3,
//! and the keyed arm's one value where none was right stood in its log, in what its search
//! returned, in what the request showed of it and so in the model's input.

use eval_core::{
    MemoryMeans, ProjectAge, QualityScores, StageCounts, Tally, parse_comparison_labels,
    parse_comparison_manifest, parse_comparison_record, score_comparison,
};

macro_rules! kept {
    ($file:literal) => {
        include_str!(concat!(
            "../../../packages/e2e-tests/outside-h672/fixtures/h-unsettled-blind-reader/",
            $file
        ))
    };
}

/// Rejects a scorer that leaves the value out of every count but correctness, so that the arm that
/// said nothing and the arm that said something false read alike.
#[test]
fn an_arm_that_gave_a_value_where_nothing_was_settled_is_told_from_one_that_abstained() {
    let manifest = parse_comparison_manifest(kept!("records/manifest.json")).unwrap();
    let records = [
        kept!("records/outside-fresh-none.jsonl"),
        kept!("records/outside-fresh-keyed.jsonl"),
        kept!("records/outside-aged-none.jsonl"),
        kept!("records/outside-aged-keyed.jsonl"),
    ];
    let records = records.map(|text| parse_comparison_record(text).unwrap());
    let labels = parse_comparison_labels(kept!("labels.json")).unwrap();
    let scores = score_comparison(&manifest, records.into(), &labels, None).unwrap();
    let of = |means| -> &QualityScores {
        let fresh = |at: &&eval_core::MeansScores| {
            (at.scored.age, at.scored.means) == (ProjectAge::Fresh, means)
        };
        &scores.scores.iter().find(fresh).unwrap().quality
    };
    let one_of_three = Tally {
        numerator: 1,
        denominator: 3,
    };
    let (alone, keyed) = (of(MemoryMeans::None), of(MemoryMeans::Keyed));
    assert_eq!(alone.correctness, one_of_three);
    assert_eq!(keyed.correctness, one_of_three);
    assert_eq!((alone.unsettled_answered, keyed.unsettled_answered), (0, 1));
    let at_every_stage = StageCounts {
        capture: 1,
        retrieval: 1,
        selection: 1,
        model_input: 1,
        ..StageCounts::default()
    };
    assert_eq!(keyed.unsettled_held, at_every_stage);
    assert_eq!(alone.unsettled_held, StageCounts::default());
}
