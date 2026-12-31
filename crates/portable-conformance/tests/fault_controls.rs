//! The control of a fixture row of the fault registry (`crates/eval-core/fault-cases.tsv`, its seventh field), on the
//! scripted provider. `scripts/fault-controls.ts` writes the row's case file with its fault taken out into a directory
//! of its own, names the directory in `EIDNARA_FAULT_CONTROL_CASES` and runs this test: a case file that still passes
//! does not tell its fault from no fault. The script runs the row's own file through the same test first, which has
//! to pass, so that a failure is the case's and not this test's.

use std::path::Path;

use portable_conformance::{CaseResult, ScriptedProvider, run_dir};

#[test]
#[ignore = "run by scripts/fault-controls.ts, which sets EIDNARA_FAULT_CONTROL_CASES"]
fn the_case_files_of_a_fault_control_pass_on_the_scripted_provider() {
    let dir = std::env::var_os("EIDNARA_FAULT_CONTROL_CASES")
        .expect("EIDNARA_FAULT_CONTROL_CASES names a directory of case files");
    let report = run_dir(
        &mut ScriptedProvider::new(),
        Path::new(&dir),
        "fault-control",
    )
    .expect("the case files load");
    assert!(!report.cases.is_empty(), "the directory holds no case file");
    let not_passed: Vec<_> = (report.cases.iter())
        .filter(|case| case.result != CaseResult::Pass)
        .collect();
    assert!(not_passed.is_empty(), "{not_passed:#?}");
}
