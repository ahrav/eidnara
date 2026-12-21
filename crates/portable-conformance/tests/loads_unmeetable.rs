//! Case files that the loader admits today and that no provider passes. Each file under
//! `tests/cases/loads-unmeetable` is the smallest form of one one-edit mutant of a release case file that loads and
//! that the scripted provider fails; the test fails until the check refuses each (ticket #1463).
//!
//! One form, in four spellings: a Read states `missing`, by its own word or by the answer it equals, for the key of
//! a live, served memory that its binding reaches: at a revision ahead, at the first pair of a corrected memory,
//! through a binding of the memory's mapped directory, and by `equal_to` a Read of the unwritten key. Its latest
//! pair in the binding's own workspace is line 10 of issue #1392.
//!
//! A call that states `unavailable` while no step loses the store is no such case and has no file here: behind a
//! client, a provider that answers after the call's deadline and the client's grace passes it, since the client
//! answers `unavailable` itself.

use std::path::Path;

use portable_conformance::{Case, CaseResult, ScriptedProvider, run};

/// The scripted provider's result of one case, as the failure prints it.
fn on_the_scripted_provider(case: &Case) -> String {
    let report = run(
        &mut ScriptedProvider::new(),
        std::slice::from_ref(case),
        "0123456789abcdef0123456789abcdef01234567",
    );
    match &report.cases[0].result {
        CaseResult::Pass => "passes on the scripted provider".to_owned(),
        CaseResult::Fail { step, reason } => {
            format!("fails on the scripted provider at step {step:?}: {reason}")
        }
        CaseResult::NotServed { capability } => format!("is not served: {capability:?}"),
    }
}

#[test]
fn the_check_refuses_each_read_that_states_missing_for_a_live_served_memory_in_reach() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/loads-unmeetable");
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("the directory of the cases")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    files.sort();
    assert_eq!(files.len(), 4, "the four cases stand in {}", dir.display());
    let mut loaded = Vec::new();
    for file in files {
        let text = std::fs::read_to_string(&file).expect("a case file");
        let case: Case = serde_json::from_str(&text).expect("a case in the format's form");
        if case.check().is_ok() {
            let name = file.file_name().expect("a file name").to_string_lossy();
            loaded.push(format!(
                "{name} loads and {}",
                on_the_scripted_provider(&case)
            ));
        }
    }
    assert!(loaded.is_empty(), "{}", loaded.join("\n"));
}
