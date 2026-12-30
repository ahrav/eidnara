//! Two shared acceptance cases, 2 (a correction across two harnesses) and 3 (a replay beside fresh work), as far as a
//! case file states the provider's half of each. The test here holds the scripted provider and a real build to each
//! other over those of the files that the runner of the generated lane carries, where a run of a file holds each provider
//! to the file's expectations alone.

use std::path::{Path, PathBuf};

use portable_conformance::{
    Case, Provider, ScriptedProvider, Step, StoreState, fixtures_dir, fixtures_version_2_dir,
    load_cases,
};
use portable_contract::{CONTRACT_VERSION, DEADLINE_MS};
use serde_json::json;

use super::{Build, HOST_REVISION, kept, sequences};

/// The shared cases of `dir` as the loader reads and checks them, each with its file, in the order of their paths. The
/// loader takes no entry but a case file, so the listing beside it holds the same files where nothing changes the
/// directory between the two.
fn shared_cases(dir: &Path) -> Vec<(PathBuf, Case)> {
    let cases = load_cases(dir).expect("the cases load");
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("the directory lists")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    files.sort();
    assert_eq!(files.len(), cases.len());
    (files.into_iter().zip(cases))
        .filter(|(file, _)| {
            let name = file.file_name().expect("a file's name");
            name.as_encoded_bytes().starts_with(b"shared-case-")
        })
        .collect()
}

/// Whether the runner of the generated lane and a real build take each step of the case as it stands but for a valid
/// deadline. The runner sends no erase, delete, `reach`, `end`, `write` or `capture`, refuses a caution and a hide, and
/// leaves out a member
/// that the contract does not define; and the build has no source of derived state to put behind.
fn carried(case: &Case) -> bool {
    let valid = |deadline_ms| (DEADLINE_MS.0..=DEADLINE_MS.1).contains(&deadline_ms);
    case.steps.iter().all(|step| match step {
        Step::Bind(bind) => bind.extra.is_empty(),
        Step::Find(find) => find.extra.is_empty() && valid(find.deadline_ms),
        Step::Read(read) => read.extra.is_empty() && valid(read.deadline_ms),
        Step::Caution(_) | Step::Hide(_) | Step::Reach(_) | Step::End(_) => false,
        Step::Erase(_) | Step::Delete(_) | Step::Write(_) | Step::Capture(_) => false,
        Step::Store(state) => !matches!(state, StoreState::Behind { .. }),
        Step::Workspace(_) | Step::Put(_) | Step::Correct(_) | Step::Retire(_) | Step::Close(_) => {
            true
        }
    })
}

/// Each file that the runner carries is one sequence of it: the two providers answer every step alike, a result's label
/// and a record's provenance among the members compared, and of a Bind's capabilities those of `memory` alone. The files
/// are named here, so that one that the runner no longer carries fails the test. Each deadline is the contract's longest,
/// since the scripted provider holds no request to one. Rejects two providers that each pass a file while one answers
/// another label, in a result or in a record's provenance. The file outside a repository binds two workspaces that map
/// no existing project, so it holds nothing of a mapped directory with no `.git` entry; the real build's provider makes one.
/// The run's joint result is kept as `shared-cases-joint.json` beside the test's target files: the contract version that
/// the release states, the two builds as the providers name them, this lane with the checkout's commit as the host
/// revision, and the files compared. A difference fails with those names and the file ahead of it.
#[test]
fn the_shared_cases_answer_alike_on_the_scripted_provider_and_a_real_build() {
    let build = Build::new();
    let mut real = build.provider();
    let builds = [
        ScriptedProvider::both_versions().build_identity(),
        real.build_identity(),
    ];
    let host_revision = kept::host_revision(HOST_REVISION);
    let mut compared = Vec::new();
    let cases = [fixtures_dir(), fixtures_version_2_dir()].map(|dir| shared_cases(&dir));
    for (seed, (file, mut case)) in (0..).zip(cases.into_iter().flatten()) {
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
            panic!(
                "contract version {CONTRACT_VERSION}, builds {builds:?}, host revision {host_revision:?}\n{}: {}\n{difference}",
                file.display(),
                case.name
            );
        }
        compared.push(
            file.file_name()
                .and_then(|name| name.to_str().map(str::to_owned)),
        );
    }
    real.stop()
        .expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
    let joint = json!({"contract_version": CONTRACT_VERSION, "builds": builds,
        "host_revision": host_revision, "compared": compared});
    kept::keep(&joint, "shared-cases-joint.json");
    let named = [
        "shared-case-2-in-a-repository-shared-record.json",
        "shared-case-2-outside-a-repository.json",
        "shared-case-3-fresh-run-behind-a-retirement.json",
        "shared-case-3-replay-and-fresh-work.json",
        "shared-case-2-in-a-repository-under-a-scan-bound.json",
        "shared-case-2-in-a-repository.json",
        "shared-case-3-transient-input.json",
    ];
    assert_eq!(compared, named.map(|name| Some(name.to_owned())));
}
