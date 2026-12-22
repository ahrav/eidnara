//! The reach cases: case files that state rules of the contract which no file of the release set reaches, on the
//! scripted provider. `tests/cases/reach` holds them: the forms of a rejected approach's summary that never count
//! as expired, a query of more than forty terms, a query and a list of sources at and past their bounds, Bind's
//! ranges, and the text a query is matched against. The daemon crate runs the same directory through the gateway
//! library and on a real build.

use portable_conformance::{CaseResult, ScriptedProvider, load_cases, run_dir};

const HOST_REVISION: &str = "reach-cases";

#[test]
fn every_reach_case_loads_and_passes_on_the_scripted_provider() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/reach");
    let cases = load_cases(&dir).expect("the reach cases load");
    assert_eq!(cases.len(), 5);
    let report = run_dir(&mut ScriptedProvider::new(), &dir, HOST_REVISION).expect("the cases run");
    for case in &report.cases {
        assert_eq!(case.result, CaseResult::Pass, "{}", case.name);
    }
    assert!(report.not_served.is_empty() && report.passed, "{report:?}");
}
