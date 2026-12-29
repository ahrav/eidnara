//! Two shared acceptance cases, 2 (a correction across two harnesses) and 3 (a replay beside fresh work), as far as a
//! case file states the provider's half of each. The test here holds the scripted provider and a real build to each
//! other over those of the files that the runner of the generated lane carries, where a run of a file holds each provider
//! to the file's expectations alone.

use std::path::{Path, PathBuf};

use portable_conformance::{
    Case, ScriptedProvider, Step, StoreState, fixtures_dir, fixtures_version_2_dir,
};
use portable_contract::DEADLINE_MS;

use super::{Build, sequences};

/// The files of the shared cases in `dir`, in the order of their paths.
fn shared_cases(dir: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("the directory lists")
        .map(|entry| entry.expect("an entry").path())
        .filter(|file| {
            (file.file_name().and_then(|name| name.to_str()))
                .is_some_and(|name| name.starts_with("shared-case-"))
        })
        .collect();
    files.sort();
    files
}

/// Whether the runner of the generated lane and a real build take each step of the case: the runner sends no `reach`, `end`
/// or `write` and refuses a caution and a hide, and the build has no source of derived state to put behind.
fn carried(case: &Case) -> bool {
    !case.steps.iter().any(|step| {
        matches!(
            step,
            Step::Caution(_)
                | Step::Hide(_)
                | Step::Reach(_)
                | Step::End(_)
                | Step::Write(_)
                | Step::Store(StoreState::Behind { .. })
        )
    })
}

/// Each file that the runner carries is one sequence of it: the two providers answer every step alike, a result's label
/// and a record's provenance among the members compared, and of a Bind's capabilities those of `memory` alone. The files
/// are named here, so that one that the runner no longer carries fails the test. Each deadline is the contract's longest,
/// since the scripted provider holds no request to one. Rejects two providers that each pass a file while one answers
/// another label, in a result or in a record's provenance.
#[test]
fn the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build() {
    let build = Build::new();
    let mut real = build.provider();
    let mut compared = Vec::new();
    let files = [fixtures_dir(), fixtures_version_2_dir()].map(|dir| shared_cases(&dir));
    for (seed, file) in (0..).zip(files.iter().flatten()) {
        let text = std::fs::read(file).expect("the case file reads");
        let mut case: Case = serde_json::from_slice(&text).expect("the case file decodes");
        if !carried(&case) {
            continue;
        }
        for step in &mut case.steps {
            match step {
                Step::Find(find) => find.deadline_ms = DEADLINE_MS.1,
                Step::Read(read) => read.deadline_ms = DEADLINE_MS.1,
                _ => {}
            }
        }
        let sequence = sequences::Sequence {
            scan_bound: case.scan_bound,
            steps: case.steps,
            unmasked: sequences::Unmasked::default(),
        };
        let mut scripted = ScriptedProvider::both_versions();
        if let Err(difference) = sequences::run(seed, &sequence, &mut scripted, &mut real) {
            panic!("{}\n{difference}", case.name);
        }
        compared.push(file.file_stem().and_then(|name| name.to_str()));
    }
    real.stop()
        .expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    let named = [
        "shared-case-2-in-a-repository-shared-record",
        "shared-case-2-outside-a-repository",
        "shared-case-3-fresh-run-behind-a-retirement",
        "shared-case-3-replay-and-fresh-work",
        "shared-case-2-in-a-repository-under-a-scan-bound",
        "shared-case-2-in-a-repository",
        "shared-case-3-transient-input",
    ];
    assert_eq!(compared, named.map(Some));
}
