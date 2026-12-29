//! What a run of version 2's cases reports on this build, whose gateway lists no `write` and none of `capture`, `select`,
//! `summarize` and `edit`, over the gateway library and over the real build alike.

use portable_conformance::{
    Case, CaseReport, CaseResult, Needed, NotServed, Provider, fixtures_version_2_dir, load_cases,
    run,
};
use portable_contract::Operation;
use serde_json::json;

/// The case files of the operations that this build lists for no binding, each with the operation it names, in the order of
/// their paths: the ten of the four words, and the six that send a `write` which their binding allows.
const UNSERVED: [(&str, Operation); 16] = [
    ("capture-alone", Operation::Capture),
    ("capture-by-no-author", Operation::Capture),
    ("capture-offer-twice", Operation::Capture),
    ("capture-without-infer", Operation::Capture),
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

/// Runs version 2's cases and the one of [`erases_beside_a_directory`] and holds the whole report: each case once, in
/// order, passes but the sixteen of [`UNSERVED`],
/// and the report lists exactly those as not served, each for want of its operation on `memory`. The names are pinned
/// here, so a case file that names another word fails it.
pub fn passes_but_for_the_operations_it_does_not_list(
    provider: &mut dyn Provider,
    host_revision: &str,
) {
    let dir = fixtures_version_2_dir();
    let mut cases = load_cases(&dir).expect("the cases load");
    assert_eq!(cases.len(), 55);
    cases.push(erases_beside_a_directory());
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

/// The directory's files have no erase in a workspace with a directory. Here one maps an existing project, which the act
/// then names, and one maps none, whose memory stands under its workspace alone.
fn erases_beside_a_directory() -> Case {
    let mut steps = vec![
        json!({"workspace": {"name": "mapped", "directory": "d", "existing_project": true}}),
        json!({"workspace": {"name": "plain", "directory": "e"}}),
    ];
    for name in ["mapped", "plain"] {
        steps.extend([
            json!({"put": {"memory": name, "workspace": name, "category": "DECISION", "summary": "quarry",
                "rationale": "a memory that is erased", "writer": "assistant", "lineage": name}}),
            json!({"erase": {"memory": name}}),
            json!({"bind": {"gateway": name, "workspace": name, "principal": "p", "host_session": "s", "versions": [1],
                "sources": ["memory"], "operations": ["read"], "expect": {"bound": {}}}}),
            json!({"read": {"gateway": name, "source": "memory", "key": {"latest": name}, "deadline_ms": 1000,
                "expect": {"outcome": "missing"}}}),
            json!({"close": {"gateway": name}}),
        ]);
    }
    let name = "an erase in an existing project and in a workspace whose directory maps none";
    serde_json::from_value(json!({"name": name, "steps": steps})).expect("a case")
}
