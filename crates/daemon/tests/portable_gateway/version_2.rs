//! What a run of version 2's cases reports on this build, over the gateway library and over the real build alike.

use portable_conformance::{CaseResult, Needed, Provider, fixtures_version_2_dir, load_cases, run};
use portable_contract::Operation;

/// The case files of the operations that this build lists for no binding, each with the operation it names.
const UNSERVED: [(&str, Operation); 10] = [
    ("capture-alone", Operation::Capture),
    ("capture-without-infer", Operation::Capture),
    ("words-on-version-1", Operation::Capture),
    ("capture-by-no-author", Operation::Capture),
    ("capture-offer-twice", Operation::Capture),
    ("select-alone", Operation::Select),
    ("select-and-edit-without-infer", Operation::Select),
    ("summarize-alone", Operation::Summarize),
    ("summarize-without-infer", Operation::Summarize),
    ("edit-alone", Operation::Edit),
];

/// Runs version 2's cases: the build passes each but the ten of [`UNSERVED`], which it reports as not served for want of
/// their operation. The names are pinned here, so a case file that names another word fails it.
pub fn passes_but_for_the_optional_operations(provider: &mut dyn Provider, host_revision: &str) {
    let dir = fixtures_version_2_dir();
    let cases = load_cases(&dir).expect("the cases load");
    assert_eq!(cases.len(), 43);
    let unserved = UNSERVED.map(|(file, operation)| {
        let text = std::fs::read_to_string(dir.join(format!("{file}.json"))).expect("a case file");
        let case: serde_json::Value = serde_json::from_str(&text).expect("a case");
        let source = "memory".to_owned();
        let capability = Needed { source, operation };
        let name = case["name"].as_str().expect("a case name").to_owned();
        (name, CaseResult::NotServed { capability })
    });
    let report = run(provider, &cases, host_revision);
    assert_eq!(report.cases.len(), cases.len());
    for case in &report.cases {
        let named = unserved.iter().find(|(name, _)| *name == case.name);
        let expected = named.map_or(&CaseResult::Pass, |(_, result)| result);
        assert_eq!(case.result, *expected, "{}", case.name);
    }
    assert_eq!(report.not_served.len(), unserved.len());
    assert!(report.passed);
}
