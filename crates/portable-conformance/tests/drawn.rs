//! The words that a report names: `Report::drawn`.

use std::collections::BTreeMap;

use portable_conformance::{ScriptedProvider, fixtures_dir, run_dir};

/// The report of the release's cases on the scripted provider lists each word of the contract that the run's answers
/// held, by its operation and kind, with the count of the places that held it, and its JSON carries the list. The counts
/// are those that a recorder at the provider's interface gave for the same run, kept outside this crate (outside seat
/// h465, `outside/h465/records/words.tsv`, the column of the scripted provider's answers under `fixtures`). Rejects a
/// list that counts an answer once however many places hold the word, one that counts a case's words once, one that
/// files a refused Bind's word under another operation, and one that lists a word that no answer held.
#[test]
fn a_report_lists_the_words_that_the_run_s_answers_held_with_their_counts() {
    let dir = fixtures_dir();
    let report = run_dir(&mut ScriptedProvider::new(), &dir, "drawn").expect("the cases load");
    assert!(report.passed);
    let counted = [
        ("bind refusal unsupported_version", 2),
        ("bind refusal malformed_request", 2),
        ("bind refusal directory_unresolved", 2),
        ("bind refusal daemon_unreachable", 5),
        ("bind refusal already_bound", 3),
        ("bind outcome bound", 95),
        ("find refusal malformed_request", 12),
        ("find outcome complete", 207),
        ("find outcome partial", 7),
        ("find outcome denied", 21),
        ("find outcome unavailable", 9),
        ("find gap scan_bound", 7),
        ("find freshness current", 195),
        ("find freshness stale", 19),
        ("find label inferred", 356),
        ("find label outdated", 1),
        ("find label disputed", 3),
        ("read refusal malformed_request", 8),
        ("read outcome content", 55),
        ("read outcome changed", 8),
        ("read outcome missing", 57),
        ("read outcome denied", 19),
        ("read outcome unavailable", 4),
        ("read label inferred", 52),
        ("read label outdated", 1),
        ("read label disputed", 2),
        ("read scope workspace", 55),
    ];
    let counted: BTreeMap<String, u64> = (counted.iter())
        .map(|(word, count)| ((*word).to_owned(), *count))
        .collect();
    assert_eq!(report.drawn, counted);
    let json = serde_json::to_value(&report).expect("the report encodes");
    assert_eq!(json["drawn"]["read label inferred"], 52);
}
