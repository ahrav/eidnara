//! The suite against a stub provider: the three results of a case, the run that fails when a listed
//! capability's case goes unserved, the files refused before any call, and the report's names.

mod stub;

use std::path::{Path, PathBuf};

use portable_conformance::{CaseResult, Needed, NotServed, Report, load_cases, run, run_dir};
use portable_contract::Operation;
use serde_json::Value;
use stub::{BUILD, Stub, capability, memory_only};

const HOST_REVISION: &str = "0123456789abcdef0123456789abcdef01234567";

const PASSES: &str = "find returns a seeded memory and read returns its text";
const FAILS: &str = "an expectation the answer does not meet fails the case";
const NOT_SERVED: &str = "a source served from derived state answers stale while it is behind";
const SCAN_BOUND: &str = "the scan bound leaves a handful of memories partly read";
const RESTART: &str = "a pair stored before a restart of the gateway still reads";
const ISOLATION: &str = "another workspace's memory changes no answer of a binding";
const REFUSALS: &str = "requests outside the binding or the contract are denied or refused, and a lost store is unavailable";
const CHANGED: &str =
    "a corrected memory reads changed at its first pair and content at its latest";

fn cases(dir: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/cases")
        .join(dir)
}

fn sample_run(stub: &mut Stub) -> Report {
    run_dir(stub, &cases("sample"), HOST_REVISION).expect("the sample cases load")
}

fn result<'r>(report: &'r Report, name: &str) -> &'r CaseResult {
    &report
        .cases
        .iter()
        .find(|case| case.name == name)
        .unwrap_or_else(|| panic!("the report holds {name:?}"))
        .result
}

fn derived_find() -> Needed {
    Needed {
        source: "derived".into(),
        operation: Operation::Find,
    }
}

#[test]
fn one_sample_case_passes_one_fails_and_one_is_not_served() {
    let report = sample_run(&mut Stub::new(memory_only));
    assert_eq!(result(&report, PASSES), &CaseResult::Pass);
    assert!(
        matches!(
            result(&report, FAILS),
            CaseResult::Fail { step: Some(3), .. }
        ),
        "{report:?}"
    );
    let capability = derived_find();
    assert_eq!(
        result(&report, NOT_SERVED),
        &CaseResult::NotServed {
            capability: capability.clone()
        }
    );
    let listed = NotServed {
        case: NOT_SERVED.into(),
        capability,
    };
    assert_eq!(report.not_served, vec![listed]);
    assert!(report.listed_but_not_served.is_empty());
    assert!(!report.passed, "a failed case fails the run");
}

#[test]
fn the_scan_bound_restart_correction_isolation_and_refusal_cases_pass() {
    let report = sample_run(&mut Stub::new(memory_only));
    for name in [SCAN_BOUND, RESTART, CHANGED, ISOLATION, REFUSALS] {
        assert_eq!(result(&report, name), &CaseResult::Pass, "{name}");
    }
}

type Breaks = fn(&mut Stub);

/// A sample run on a stub made wrong in one way.
fn broken_run(breaks: Breaks) -> Report {
    let mut stub = Stub::new(memory_only);
    breaks(&mut stub);
    sample_run(&mut stub)
}

#[test]
fn each_sample_case_fails_on_a_provider_that_breaks_what_it_checks() {
    let broken: [(Breaks, &str, usize); 20] = [
        (|stub| stub.unbounded = true, SCAN_BOUND, 6),
        // The first comparison that fails is the one by `equal_to` alone.
        (|stub| stub.leaky = true, ISOLATION, 7),
        (|stub| stub.reversed = true, PASSES, 5),
        (|stub| stub.any_revision = true, CHANGED, 4),
        (|stub| stub.forgets_on_close = true, RESTART, 6),
        (|stub| stub.wrong_id = true, PASSES, 4),
        (|stub| stub.leaky_reads = true, ISOLATION, 8),
        (|stub| stub.wrong_lineage = true, PASSES, 6),
        (|stub| stub.foreign_result = true, ISOLATION, 4),
        (|stub| stub.results_ahead = true, ISOLATION, 4),
        (|stub| stub.wrong_summary = true, PASSES, 6),
        (|stub| stub.changed_ahead = true, CHANGED, 4),
        (|stub| stub.unoffered_version = true, RESTART, 2),
        (|stub| stub.unlisted_versions = true, REFUSALS, 10),
        (|stub| stub.wrong_source_kind = true, PASSES, 6),
        (|stub| stub.foreign_scope = true, RESTART, 3),
        (|stub| stub.wrong_principal = true, PASSES, 4),
        (|stub| stub.versions_on_refusal = true, REFUSALS, 9),
        (|stub| stub.overlapping_versions = true, REFUSALS, 10),
        (|stub| stub.finds_retired = true, CHANGED, 8),
    ];
    for (breaks, name, step) in broken {
        let report = broken_run(breaks);
        assert!(
            matches!(result(&report, name), CaseResult::Fail { step: Some(at), .. } if *at == step),
            "{name}: {:?}",
            result(&report, name)
        );
        assert!(!report.passed);
    }
    let report = broken_run(|stub| stub.wrong_id = true);
    let failed =
        |case: &portable_conformance::CaseReport| matches!(case.result, CaseResult::Fail { .. });
    assert!(report.cases.iter().all(failed), "{report:?}");
}

/// One case run alone on a stub with this listing.
fn alone(listing: stub::Listing, case: &str) -> CaseResult {
    let case: portable_conformance::Case = serde_json::from_str(case).unwrap();
    let report = run(&mut Stub::new(listing), &[case], HOST_REVISION);
    report.cases[0].result.clone()
}

const TWO_BINDS: &str = r#"{"name": "t", "capability": {"source": "derived", "operation": "find"}, "steps": [
    {"workspace": {"name": "a"}},
    {"bind": {"gateway": "v", "workspace": "a", "principal": "p", "host_session": "s", "versions": [7],
      "sources": ["derived"], "operations": ["find"], "expect": {"refused": "unsupported_version"}}},
    {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
      "sources": ["derived"], "operations": ["find"], "expect": {"bound": {}}}},
    {"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s", "versions": [1],
      "sources": ["derived"], "operations": ["find"], "expect": {"bound": {}}}}]}"#;

#[test]
fn the_first_accepted_bind_alone_classes_a_case_and_a_case_with_no_capability_runs() {
    fn derived_first(bind: usize) -> Vec<portable_contract::Capability> {
        if bind == 0 {
            vec![capability("derived")]
        } else {
            vec![]
        }
    }
    fn derived_second(bind: usize) -> Vec<portable_contract::Capability> {
        if bind == 1 {
            vec![capability("derived")]
        } else {
            vec![]
        }
    }
    // The refused Bind lists nothing, so a suite that classed by it would leave the case unserved.
    assert_eq!(alone(derived_first, TWO_BINDS), CaseResult::Pass);
    assert_eq!(
        alone(derived_second, TWO_BINDS),
        CaseResult::NotServed {
            capability: derived_find()
        }
    );
    let no_capability = TWO_BINDS.replace(
        r#""capability": {"source": "derived", "operation": "find"}, "#,
        "",
    );
    assert_eq!(alone(|_| vec![], &no_capability), CaseResult::Pass);
}

/// The sample cases without the one that fails, so that the run's verdict turns on the not-served case alone.
fn passing_cases() -> Vec<portable_conformance::Case> {
    let mut cases = load_cases(&cases("sample")).expect("the sample cases load");
    cases.retain(|case| case.name != FAILS);
    cases
}

#[test]
fn a_provider_that_lists_a_capability_and_leaves_its_case_unserved_fails_the_run() {
    let mut honest = Stub::new(memory_only);
    let report = run(&mut honest, &passing_cases(), HOST_REVISION);
    assert!(
        report.passed,
        "a capability no Bind lists leaves the run green: {report:?}"
    );
    assert_eq!(report.not_served.len(), 1);

    // The derived case's own Bind is the run's second, and lists only `memory`. One run lists the derived source
    // on the first Bind alone, before the case; the other on the third and later Binds alone, after it.
    fn before_the_case(bind: usize) -> Vec<portable_contract::Capability> {
        if bind == 0 {
            vec![capability("memory"), capability("derived")]
        } else {
            memory_only(bind)
        }
    }
    fn after_the_case(bind: usize) -> Vec<portable_contract::Capability> {
        if bind >= 2 {
            vec![capability("memory"), capability("derived")]
        } else {
            memory_only(bind)
        }
    }
    for listing in [before_the_case as stub::Listing, after_the_case] {
        let report = run(&mut Stub::new(listing), &passing_cases(), HOST_REVISION);
        assert_eq!(
            report.listed_but_not_served,
            vec![NotServed {
                case: NOT_SERVED.into(),
                capability: derived_find(),
            }]
        );
        assert!(!report.passed);
    }

    let mut serving = Stub::new(|_| vec![capability("memory"), capability("derived")]);
    let report = run(&mut serving, &passing_cases(), HOST_REVISION);
    assert_eq!(result(&report, NOT_SERVED), &CaseResult::Pass);
    assert!(report.passed && report.not_served.is_empty(), "{report:?}");
    let mut ids = serving.received_ids.clone();
    ids.sort();
    ids.dedup();
    assert_eq!(
        ids.len(),
        serving.received_ids.len(),
        "every call carries a fresh request id"
    );
}

#[test]
fn a_run_in_which_no_case_passed_fails_and_an_unchecked_case_fails_before_any_call() {
    let mut stub = Stub::new(|_| vec![]);
    let case: portable_conformance::Case = serde_json::from_str(TWO_BINDS).unwrap();
    let report = run(&mut stub, &[case], HOST_REVISION);
    assert!(matches!(
        report.cases[0].result,
        CaseResult::NotServed { .. }
    ));
    assert!(report.listed_but_not_served.is_empty());
    assert!(!report.passed, "a run with nothing passed is not green");

    let unchecked = r#"{"name": "t", "steps": [{"put": {"memory": "m", "workspace": "nowhere",
        "category": "c", "summary": "s", "rationale": "r", "writer": "w", "lineage": "l"}}]}"#;
    let case: portable_conformance::Case = serde_json::from_str(unchecked).unwrap();
    let mut stub = Stub::new(memory_only);
    let report = run(&mut stub, &[case], HOST_REVISION);
    assert!(
        matches!(report.cases[0].result, CaseResult::Fail { step: None, .. }),
        "{report:?}"
    );
    assert_eq!(stub.calls, 0);
}

#[test]
fn the_report_names_the_contract_version_the_build_and_the_host_revision() {
    let report = sample_run(&mut Stub::new(memory_only));
    assert_eq!(report.contract_version, 1);
    assert_eq!(report.build, BUILD);
    assert_eq!(report.host_revision, HOST_REVISION);
    let json = serde_json::to_value(&report).unwrap();
    assert_eq!(json["contract_version"], 1);
    assert_eq!(json["build"], BUILD);
    assert_eq!(json["host_revision"], HOST_REVISION);
    assert_eq!(
        json["not_served"],
        serde_json::json!([{"case": NOT_SERVED, "capability": {"source": "derived", "operation": "find"}}])
    );
}

#[test]
fn a_refused_case_file_fails_the_suite_before_any_call() {
    for dir in [
        "unknown-statement",
        "unknown-field",
        "unknown-word",
        "unmeetable",
        "no-accepted-bind",
    ] {
        let mut stub = Stub::new(memory_only);
        let error = run_dir(&mut stub, &cases(dir), HOST_REVISION)
            .expect_err(&format!("the cases of {dir} are refused"));
        assert!(error.file.ends_with("b-refused.json"), "{dir}: {error}");
        assert_eq!(
            stub.calls, 0,
            "{dir}: no provider call precedes the refusal"
        );
    }
}

/// Every JSON number of a value.
fn numbers(value: &Value, found: &mut Vec<u64>) {
    match value {
        Value::Number(number) => found.extend(number.as_u64()),
        Value::Array(items) => items.iter().for_each(|item| numbers(item, found)),
        Value::Object(members) => members.values().for_each(|item| numbers(item, found)),
        _ => {}
    }
}

#[test]
fn no_sample_case_or_test_holds_a_key_handle_or_revision_the_provider_issued() {
    let mut stub = Stub::new(memory_only);
    sample_run(&mut stub);
    assert!(!stub.issued_keys.is_empty() && !stub.issued_handles.is_empty());
    let mut texts = vec![
        include_str!("suite.rs").to_owned(),
        include_str!("cases.rs").to_owned(),
    ];
    for entry in std::fs::read_dir(cases("sample")).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let mut found = Vec::new();
        numbers(&serde_json::from_str(&text).unwrap(), &mut found);
        assert!(
            found
                .iter()
                .all(|number| !stub.issued_revisions.contains(number)),
            "{text}"
        );
        texts.push(text);
    }
    for text in &texts {
        for issued in stub.issued_keys.iter().chain(&stub.issued_handles) {
            assert!(
                !text.contains(issued.as_str()),
                "{issued} stands in a case or a test"
            );
        }
        for revision in &stub.issued_revisions {
            assert!(
                !text.contains(&revision.to_string()),
                "{revision} stands in a case or a test"
            );
        }
    }
}
