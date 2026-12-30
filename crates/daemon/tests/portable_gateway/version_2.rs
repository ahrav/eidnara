//! What a run of version 2's cases reports on this build, whose gateway lists no `write` and none of `capture`, `select`,
//! `summarize` and `edit`, over the gateway library and over the real build alike.

use portable_conformance::{
    Case, CaseReport, CaseResult, Needed, NotServed, Provider, fixtures_version_2_dir, load_cases,
    run,
};
use portable_contract::Operation;
use serde_json::{Value, json};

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

/// Runs version 2's cases and the two of [`erases_beside_a_directory`] and [`deletes_an_own_memory`], which the directory
/// does not hold, and holds the whole report: each case once, in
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
    cases.extend([erases_beside_a_directory(), deletes_an_own_memory()]);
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
        steps.push(json!({"put": {"memory": name, "workspace": name, "category": "DECISION", "summary": "quarry",
            "rationale": "a memory that is erased", "writer": "assistant", "lineage": name}}));
        steps.extend(taken_by(json!({"erase": {"memory": name}}), name, name, 1));
    }
    let name = "an erase in an existing project and in a workspace whose directory maps none";
    serde_json::from_value(json!({"name": name, "steps": steps})).expect("a case")
}

/// A delete of the workspace that holds a memory of the principal's own, on a binding of version 2, which alone reads it.
fn deletes_an_own_memory() -> Case {
    let mut steps = vec![
        json!({"workspace": {"name": "a"}}),
        json!({"put": {"memory": "hers", "workspace": "a", "category": "DECISION", "summary": "quarry",
            "rationale": "a note to its author", "writer": "assistant", "lineage": "hers", "author": "p", "own": true}}),
    ];
    steps.extend(taken_by(
        json!({"delete": {"workspace": "a"}}),
        "a",
        "hers",
        2,
    ));
    let name = "a delete of a workspace that holds a principal's own memory";
    serde_json::from_value(json!({"name": name, "steps": steps})).expect("a case")
}

/// The act between two bindings of the principal to the workspace, with no gateway open beside it: ahead of it a Read of
/// the memory answers its content, and behind it `missing`.
fn taken_by(act: Value, workspace: &str, memory: &str, version: u32) -> Vec<Value> {
    let read = |expect: Value| {
        [
            json!({"bind": {"gateway": "g", "workspace": workspace, "principal": "p", "host_session": "s",
                "versions": [version], "sources": ["memory"], "operations": ["read"],
                "expect": {"bound": {"version": version}}}}),
            json!({"read": {"gateway": "g", "source": "memory", "key": {"latest": memory}, "deadline_ms": 1000,
                "expect": expect}}),
            json!({"close": {"gateway": "g"}}),
        ]
    };
    let mut steps = read(json!({"outcome": "content", "memory": memory})).to_vec();
    steps.push(act);
    steps.extend(read(json!({"outcome": "missing"})));
    steps
}
