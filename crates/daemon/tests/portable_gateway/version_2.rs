//! What a run of version 2's cases reports on this build, whose gateway lists no `write` and none of `capture`, `select`,
//! `summarize` and `edit`, over the gateway library and over the real build alike.

use portable_conformance::{
    CaseReport, CaseResult, Needed, NotServed, Provider, fixtures_version_2_dir, load_cases, run,
};
use portable_contract::Operation;

/// The case files of the operations that this build lists for no binding, each with the operation it names, in the order of
/// their paths: the fifteen of the four words, and the six that send a `write` which their binding allows.
const UNSERVED: [(&str, Operation); 21] = [
    ("capture-alone", Operation::Capture),
    ("capture-answered", Operation::Capture),
    ("capture-by-no-author", Operation::Capture),
    ("capture-by-tool-and-assistant", Operation::Capture),
    ("capture-by-user", Operation::Capture),
    ("capture-offer-twice", Operation::Capture),
    ("capture-result-twice", Operation::Capture),
    ("capture-without-infer", Operation::Capture),
    ("capture-work-of-another-binding", Operation::Capture),
    ("edit-alone", Operation::Edit),
    ("select-alone", Operation::Select),
    ("select-and-edit-without-infer", Operation::Select),
    ("summarize-alone", Operation::Summarize),
    ("summarize-without-infer", Operation::Summarize),
    ("words-on-version-1", Operation::Capture),
    ("write-at-a-later-revision", Operation::Write),
    ("write-at-an-older-revision", Operation::Write),
    ("write-correct", Operation::Write),
    ("write-of-a-key-out-of-reach", Operation::Write),
    ("write-put", Operation::Write),
    ("write-retire", Operation::Write),
];

/// Runs version 2's cases and holds the whole report: each case once, in order, passes but the twenty-one of [`UNSERVED`],
/// and the report lists exactly those as not served, each for want of its operation on `memory`. The names are pinned
/// here, so a case file that names another word fails it.
pub fn passes_but_for_the_operations_it_does_not_list(
    provider: &mut dyn Provider,
    host_revision: &str,
) {
    let dir = fixtures_version_2_dir();
    let cases = load_cases(&dir).expect("the cases load");
    assert_eq!(cases.len(), 54);
    let unserved = UNSERVED.map(|(file, operation)| {
        let text = std::fs::read_to_string(dir.join(format!("{file}.json"))).expect("a case file");
        let case: serde_json::Value = serde_json::from_str(&text).expect("a case");
        let source = "memory".to_owned();
        let capability = Needed { source, operation };
        let case = case["name"].as_str().expect("a case name").to_owned();
        NotServed { case, capability }
    });
    let report = run(provider, &cases, host_revision);
    let expected: Vec<CaseReport> = cases
        .into_iter()
        .map(|case| {
            let named = unserved.iter().find(|listed| listed.case == case.name);
            let result = named.map_or(CaseResult::Pass, |listed| {
                let capability = listed.capability.clone();
                CaseResult::NotServed { capability }
            });
            let name = case.name;
            CaseReport { name, result }
        })
        .collect();
    assert_eq!(report.cases, expected);
    assert_eq!(report.not_served, unserved);
    assert!(report.passed);
}
