//! What version 2's case files give on this build, whose gateway lists no `write`: the run on a real build
//! (`portable_build.rs`) and the one through the gateway library hold their reports to it.

use portable_conformance::{
    CaseReport, CaseResult, Needed, NotServed, Report, fixtures_version_2_dir, load_cases,
};
use portable_contract::Operation;

/// The files that send a `write` which their binding allows, in the order of their paths.
const UNSERVED: [&str; 6] = [
    "write-at-a-later-revision",
    "write-at-an-older-revision",
    "write-correct",
    "write-of-a-key-out-of-reach",
    "write-put",
    "write-retire",
];

/// Holds that the report has each case of version 2 once, in order, that each passes but those of [`UNSERVED`], and that
/// the report lists exactly those as not served, with `write` of `memory`.
pub fn holds_each_case_but_those_of_a_write(report: &Report) {
    let named = |file: &str| {
        let path = fixtures_version_2_dir().join(format!("{file}.json"));
        let text = std::fs::read_to_string(path).expect("a case file");
        let case: serde_json::Value = serde_json::from_str(&text).expect("a case");
        case["name"].as_str().expect("a case name").to_owned()
    };
    let capability = || Needed {
        source: "memory".to_owned(),
        operation: Operation::Write,
    };
    let unserved = UNSERVED.map(named);
    let cases = load_cases(&fixtures_version_2_dir()).expect("the cases load");
    assert_eq!(cases.len(), 34);
    let expected: Vec<CaseReport> = cases
        .into_iter()
        .map(|case| CaseReport {
            result: if unserved.contains(&case.name) {
                let capability = capability();
                CaseResult::NotServed { capability }
            } else {
                CaseResult::Pass
            },
            name: case.name,
        })
        .collect();
    assert_eq!(report.cases, expected);
    let not_served = unserved.map(|case| {
        let capability = capability();
        NotServed { case, capability }
    });
    assert_eq!(report.not_served, not_served);
    assert!(report.passed);
}
