//! The prototype of a lane: the shared-case files of a directory and every variant of each in one run on one provider,
//! each variant held to the result of its original.

use std::path::Path;
use std::time::Instant;

use portable_conformance::{Case, Provider, load_cases, run};

use super::rounds::changes;
use super::variant::variant;
use super::{Change, HOST_REVISION};

/// One variant of a shared-case file that the loader's check takes: the change, the place of its original, the case.
pub struct Variant {
    pub label: String,
    pub of: usize,
    pub case: Case,
}

/// The cases of the directory's files whose names open with `shared-case-`, in the order of their paths.
pub fn shared_cases(dir: &Path) -> Vec<Case> {
    let cases = load_cases(dir).expect("the cases load");
    let entries = std::fs::read_dir(dir).expect("the directory lists");
    let mut names: Vec<_> = entries
        .map(|entry| entry.expect("an entry").file_name())
        .collect();
    names.sort();
    assert_eq!(names.len(), cases.len());
    let shared = |name: &std::ffi::OsString| name.as_encoded_bytes().starts_with(b"shared-case-");
    (names.iter().zip(cases))
        .filter_map(|(name, case)| shared(name).then_some(case))
        .collect()
}

/// Every variant of these cases under each change; with `one_place`, a swap, a rebind and a restart at their first
/// place alone.
pub fn variants(cases: &[Case], one_place: bool) -> Vec<Variant> {
    let first = |change: &Change| match change {
        Change::Swap(nth) | Change::Rebind(nth) | Change::Restart(nth) => *nth == 0,
        Change::SecondBinding(nth) | Change::SecondSession(nth) => *nth == 0,
        _ => true,
    };
    let mut all = Vec::new();
    for change in changes(cases)
        .into_iter()
        .filter(|change| !one_place || first(change))
    {
        for (of, case) in cases.iter().enumerate() {
            if let Some(case) = variant(case, change).filter(|varied| varied.check().is_ok()) {
                let label = change.label();
                all.push(Variant { label, of, case });
            }
        }
    }
    all
}

/// Runs the cases and their variants in one run and returns each variant whose result is not its original's, with the
/// count of variants and the seconds of the run.
pub fn turned(
    provider: &mut dyn Provider,
    cases: &[Case],
    one_place: bool,
) -> (Vec<String>, usize, f64) {
    let variants = variants(cases, one_place);
    let mut all = cases.to_vec();
    all.extend(variants.iter().map(|variant| variant.case.clone()));
    let began = Instant::now();
    let report = run(provider, &all, HOST_REVISION);
    let seconds = began.elapsed().as_secs_f64();
    let results = |at: usize| &report.cases[at].result;
    let differs = |(at, variant): (usize, &Variant)| {
        let (was, is) = (results(variant.of), results(cases.len() + at));
        let name = &cases[variant.of].name;
        (was != is).then(|| format!("{} of {name:?}: {was:?} became {is:?}", variant.label))
    };
    let turned = variants.iter().enumerate().filter_map(differs).collect();
    (turned, variants.len(), seconds)
}
