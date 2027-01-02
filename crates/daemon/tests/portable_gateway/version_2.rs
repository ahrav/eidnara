//! What a run of the cases of versions 2 and 3 reports on this build, whose gateway lists none of
//! `select`, `summarize` and `edit`, over the gateway library and over the real build alike.

use std::path::Path;

#[path = "../../../portable-conformance/tests/own_cases/at_version_3.rs"]
mod at_version_3;

use at_version_3::{ANSWERED_OTHERWISE, at_version_3};

use portable_conformance::{
    Case, CaseReport, CaseResult, Lacked, Needed, NotServed, Provider, Statement,
    fixtures_version_2_dir, fixtures_version_3_dir, load_cases, run,
};
use portable_contract::Operation;
use serde_json::{Value, json};

/// The case files of version 2 that need `capture`, which this build lists for no binding of that version, in the order of
/// their paths.
const UNSERVED_UNDER_2: [(&str, Operation); 7] = [
    ("capture-alone", Operation::Capture),
    ("capture-behind-a-reach", Operation::Capture),
    ("capture-by-no-author", Operation::Capture),
    ("capture-of-equal-parts-is-one-piece", Operation::Capture),
    ("capture-offer-twice", Operation::Capture),
    ("capture-without-infer-in-each-form", Operation::Capture),
    ("capture-without-infer", Operation::Capture),
];

/// The case files of the operations that this build lists for no binding, and the one that needs `capture` on a binding of
/// version 1, each with the operation it names, in the order of their paths.
const UNSERVED: [(&str, Operation); 6] = [
    ("edit-alone", Operation::Edit),
    ("select-alone", Operation::Select),
    ("select-and-edit-without-infer", Operation::Select),
    ("summarize-alone", Operation::Summarize),
    ("summarize-without-infer", Operation::Summarize),
    ("words-on-version-1", Operation::Capture),
];

/// Runs version 2's cases and the two of [`erases_beside_a_directory`] and [`deletes_an_own_memory`], which the directory
/// does not hold, and holds the whole report: each case once, in order, passes but the seven of [`UNSERVED_UNDER_2`] and the
/// six of [`UNSERVED`],
/// and the report lists exactly those as not served, each for want of its operation on `memory`.
/// The names are pinned here, so a case file that names another word fails it.
pub fn passes_but_for_the_operations_it_does_not_list(
    provider: &mut dyn Provider,
    host_revision: &str,
) {
    let dir = fixtures_version_2_dir();
    let mut cases = load_cases(&dir).expect("the cases load");
    assert_eq!(cases.len(), 77);
    cases.extend([erases_beside_a_directory(), deletes_an_own_memory()]);
    let unserved = UNSERVED_UNDER_2.into_iter().chain(UNSERVED);
    let unserved: Vec<NotServed> = unserved
        .map(|(file, operation)| {
            let text =
                std::fs::read_to_string(dir.join(format!("{file}.json"))).expect("a case file");
            let case: serde_json::Value = serde_json::from_str(&text).expect("a case");
            let source = "memory".to_owned();
            let capability = Needed { source, operation };
            let case = case["name"].as_str().expect("a case name").to_owned();
            NotServed {
                case,
                capability: Lacked::Capability(capability),
            }
        })
        .collect();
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
    assert_eq!(Vec::from_iter(report.bound_versions), [1, 2]);
}

/// Runs version 3's cases and [`quotes_beside_a_refused_offer`], which the directory does not hold, and those of version 2
/// with their Binds at version 3 but for [`ANSWERED_OTHERWISE`]: each passes, but for the six of [`UNSERVED`]. Rejects a gateway that holds a rule of version
/// 2 to that version alone.
pub fn passes_at_version_3(provider: &mut dyn Provider, host_revision: &str) {
    let dir = fixtures_version_2_dir();
    let name_of = |file: &str| {
        let text = std::fs::read_to_string(dir.join(format!("{file}.json"))).expect("a case file");
        let case: Value = serde_json::from_str(&text).expect("a case");
        case["name"].as_str().expect("a case name").to_owned()
    };
    let named = ANSWERED_OTHERWISE.map(name_of);
    let of_version_2 = load_cases(&dir).expect("the cases load").into_iter();
    let of_version_2 = of_version_2.filter(|case| !named.contains(&case.name));
    let mut cases: Vec<Case> = of_version_2.map(at_version_3).collect();
    assert_eq!(cases.len(), 73);
    let of_version_3 = load_cases(&fixtures_version_3_dir()).expect("the cases load");
    assert_eq!(of_version_3.len(), 31);
    cases.extend(of_version_3);
    cases.push(quotes_beside_a_refused_offer());
    let report = run(provider, &cases, host_revision);
    let unserved = UNSERVED.map(|(file, _)| name_of(file));
    for case in &report.cases {
        let is_served = !unserved.contains(&case.name);
        assert_eq!(case.result == CaseResult::Pass, is_served, "{case:?}");
    }
    assert_eq!(report.not_served.len(), UNSERVED.len());
    assert_eq!(Vec::from_iter(report.bound_versions), [1, 3]);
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

/// Two accepted parts hold the words that a `result` quotes of the first. A refused `offer` names the first one's id with the
/// second one's text, so a stand-in that keeps its parts finds two places for the quotation and writes no output.
fn quotes_beside_a_refused_offer() -> Case {
    let quote = "delta is the word for a paper kite";
    let longer = format!("a lamp is made of tin and {quote}");
    let capture = |form: Value, expect: Value| json!({"capture": {"gateway": "g", "deadline_ms": 1000, "form": form, "expect": expect}});
    let accepted = json!([{"id": "k", "by": "user", "text": quote}, {"id": "l", "by": "user", "text": longer}]);
    let refused = json!([{"id": "k", "by": "user", "text": longer, "source": "host_records"}]);
    let answer = json!([{"id": "k", "quote": quote, "speaker": "user"}]);
    let steps = [
        json!({"workspace": {"name": "a"}}),
        json!({"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [3],
            "sources": ["memory", "host_records"], "operations": ["find", "read", "capture", "infer"], "expect": {"bound": {}}}}),
        capture(json!({"offer": {"parts": accepted}}), json!("accepted")),
        capture(
            json!({"offer": {"parts": refused}}),
            json!({"refused": "unsupported_use"}),
        ),
        capture(json!({"work": {"piece": "both"}}), json!("work")),
        capture(
            json!({"result": {"piece": "both", "answer": answer}}),
            json!("taken"),
        ),
        json!({"find": {"gateway": "g", "query": "delta", "sources": ["memory"], "limit": 5, "deadline_ms": 1000,
            "expect": {"count": 1, "user_stated": 1}}}),
    ];
    let name = "a quotation of an accepted part whose id a refused offer names with another text";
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

/// A provider makes each stated directory that resolves, mapped or not, with a `.git` entry but where the statement says it
/// has none, and it refuses such a one where a directory above it holds an entry. One case that this build serves states
/// such a directory, `write-acceptance-without-a-repository`, and none holds the refusal.
pub fn makes_a_repository_entry_but_where_none_is_stated(provider: &mut dyn Provider) {
    let root = provider.open(None).expect("a store opens").root;
    let real = Path::new(&root).canonicalize().expect("the root resolves");
    // The nearest entry names the project.
    let nearest = |of: &Path| {
        let mut at = of.ancestors();
        at.find(|at| at.join(".git").exists())
            .map(Path::to_path_buf)
    };
    let around = nearest(&real);
    assert_eq!(around, None, "set TMPDIR outside every checkout");
    let mut stated = |name: &str, existing_project, resolves, has_repository| {
        provider.seed(&Statement::Workspace {
            workspace: name.to_owned(),
            directory: Some(format!("{root}/{name}")),
            existing_project,
            resolves,
            has_repository,
        })
    };
    for (name, existing_project, resolves, has_repository) in [
        ("mapped", true, true, true),
        ("plain", false, true, true),
        ("mapped-bare", true, true, false),
        ("plain-bare", false, true, false),
        ("absent", true, false, true),
    ] {
        let made = real.join(name);
        let seeded = stated(name, existing_project, resolves, has_repository);
        assert_eq!(seeded, Ok(None), "{name}");
        let stands = (made.is_dir(), made.symlink_metadata().is_ok());
        assert_eq!(stands, (resolves, resolves), "{name}");
        let own = (resolves && has_repository).then(|| made.clone());
        assert_eq!(nearest(&made), own, "{name}");
    }
    std::fs::create_dir(real.join(".git")).expect("an entry above the next two");
    let refused = stated("bare-in-a-checkout", true, true, false).expect_err("an entry above");
    assert!(refused.0.contains("holds a .git entry"), "{refused}");
    assert_eq!(stated("in-a-checkout", true, true, true), Ok(None));
}
