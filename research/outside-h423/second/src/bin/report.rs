//! Seat h423: the README's block of a second repository, with version 2's directory and the scripted provider in the
//! place of release 1's directory and the pinned build: what a person holds of the ten `reference-*` files behind a run.
use portable_conformance::{CaseResult, ScriptedProvider, fixtures_version_2_dir, run_dir};

fn main() {
    let fixtures = fixtures_version_2_dir();
    let with_write = ScriptedProvider::optional_operations().with_write();
    let without = ScriptedProvider::both_versions();
    for (name, mut provider) in [
        ("optional_operations().with_write()", with_write),
        ("both_versions()", without),
    ] {
        let report = run_dir(&mut provider, &fixtures, "h423-host-day").expect("the cases load");
        let count = |want: fn(&CaseResult) -> bool| {
            report
                .cases
                .iter()
                .filter(|case| want(&case.result))
                .count()
        };
        println!(
            "ScriptedProvider::{name}: passed={} cases={} pass={} not_served={} failed={} contract_version={} build={:?} host_revision={:?} bound_versions={:?}",
            report.passed,
            report.cases.len(),
            count(|result| matches!(result, CaseResult::Pass)),
            report.not_served.len(),
            count(|result| !matches!(result, CaseResult::Pass | CaseResult::NotServed { .. })),
            report.contract_version,
            report.build,
            report.host_revision,
            report.bound_versions,
        );
        for lacked in &report.not_served {
            let text = format!("{:?}", lacked.capability);
            if text.contains("host_references") {
                println!(
                    "  not served: {} :: {text}",
                    &lacked.case[..lacked.case.len().min(90)]
                );
            }
        }
    }
}
