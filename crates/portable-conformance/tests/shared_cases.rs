//! The shared acceptance cases 2 (cross-harness correction) and 3 (replay versus fresh work) of the host system's
//! text, as far as a case file states the provider's half of each: the files of `fixtures-shared-cases/` against the
//! scripted provider. `crates/daemon/tests/portable_build.rs` runs the same files on a real build.

use std::path::PathBuf;

use portable_conformance::{
    CaseResult, DERIVED_SOURCE, Needed, Report, ScriptedProvider, fixtures_dir, run_dir,
};
use portable_contract::Operation;

const HOST_REVISION: &str = "shared-cases";

fn shared_cases_dir() -> PathBuf {
    fixtures_dir().join("../fixtures-shared-cases")
}

/// The result of each case by the name of its file's case, in the files' order.
fn results(report: &Report) -> Vec<(&str, &CaseResult)> {
    (report.cases.iter())
        .map(|case| {
            (
                case.name.split(':').next().unwrap_or_default(),
                &case.result,
            )
        })
        .collect()
}

fn needs(source: &str, operation: Operation) -> CaseResult {
    let source = source.to_owned();
    CaseResult::NotServed {
        capability: Needed { source, operation },
    }
}

/// Each shared case passes on the scripted provider that serves both versions, but the second harness's own write,
/// which waits for a provider that lists `write` on `memory`.
#[test]
fn every_shared_case_passes_on_the_scripted_provider_but_the_write_it_does_not_serve() {
    let mut provider = ScriptedProvider::both_versions();
    let report =
        run_dir(&mut provider, &shared_cases_dir(), HOST_REVISION).expect("the cases load");
    let write = needs("memory", Operation::Write);
    let expected = [
        ("shared case 2, a delayed search", &CaseResult::Pass),
        (
            "shared case 2, in a repository, the principal's limit",
            &CaseResult::Pass,
        ),
        ("shared case 2, in a repository", &CaseResult::Pass),
        ("shared case 2, outside a repository", &CaseResult::Pass),
        ("shared case 2, the second harness's own correction", &write),
        (
            "shared case 3, a fresh run behind a restriction of the record",
            &CaseResult::Pass,
        ),
        (
            "shared case 3, a fresh run behind a restriction of the grant",
            &CaseResult::Pass,
        ),
        ("shared case 3, replay and fresh work", &CaseResult::Pass),
        ("shared case 3, a transient input", &CaseResult::Pass),
    ];
    assert_eq!(results(&report), expected, "{report:#?}");
    assert!(report.listed_but_not_served.is_empty() && report.passed);
}

/// On a provider that lists `memory` alone, as a build of release 1 does, the delayed search and the transient input go
/// unserved beside the write, and the cases that need Find and Read on `memory` alone pass.
#[test]
fn on_a_provider_that_lists_memory_alone_the_derived_and_the_host_s_own_records_go_unserved() {
    let mut provider = ScriptedProvider::memory_only().with_version_2();
    let report =
        run_dir(&mut provider, &shared_cases_dir(), HOST_REVISION).expect("the cases load");
    let derived = needs(DERIVED_SOURCE, Operation::Find);
    let hosted = needs("host_records", Operation::Find);
    let write = needs("memory", Operation::Write);
    let expected = [
        ("shared case 2, a delayed search", &derived),
        (
            "shared case 2, in a repository, the principal's limit",
            &CaseResult::Pass,
        ),
        ("shared case 2, in a repository", &CaseResult::Pass),
        ("shared case 2, outside a repository", &CaseResult::Pass),
        ("shared case 2, the second harness's own correction", &write),
        (
            "shared case 3, a fresh run behind a restriction of the record",
            &CaseResult::Pass,
        ),
        (
            "shared case 3, a fresh run behind a restriction of the grant",
            &CaseResult::Pass,
        ),
        ("shared case 3, replay and fresh work", &CaseResult::Pass),
        ("shared case 3, a transient input", &hosted),
    ];
    assert_eq!(results(&report), expected, "{report:#?}");
    assert!(report.listed_but_not_served.is_empty() && report.passed);
}
