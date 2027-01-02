//! The reach cases, `tests/cases/reach`, on the scripted provider that serves both versions: case files that state
//! rules of the contract which
//! no file of the release set reaches. They hold the bounds of a Bind's lists, principal and host session, of a
//! query and of a list of sources, and the forms of a rejected approach's summary that never count as expired. The
//! daemon crate runs the same directory on a real build.

use portable_conformance::{CaseResult, ScriptedProvider, run_dir};

#[test]
fn every_reach_case_passes_on_the_scripted_provider() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/reach");
    let report = run_dir(
        &mut ScriptedProvider::both_versions().with_version_3(),
        &dir,
        "reach-cases",
    )
    .expect("the reach cases load");
    assert_eq!(report.cases.len(), 3);
    for case in &report.cases {
        assert_eq!(case.result, CaseResult::Pass, "{}", case.name);
    }
}
