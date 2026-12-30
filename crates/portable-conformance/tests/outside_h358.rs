//! Outside seat h358 (explore, system; the source's statement O4.4): the release's case files under each offer of
//! versions, on the scripted provider and on the pinned build of release 1. The environment names each run, so that
//! one built test serves them all; with no `H358_OUT` the tests do nothing. No gate and no lane runs them.

#[path = "outside_h358/mod.rs"]
mod outside_h358;

use outside_h358::{cases_of_the_environment, differences, measured, var};
use portable_conformance::ScriptedProvider;

/// One run: `H358_PROVIDER` names the provider, `H358_OUT` the path that the three files of the run open with.
#[test]
fn h358_run() {
    let Some(out) = var("H358_OUT") else { return };
    let cases = cases_of_the_environment();
    let revision = var("H358_HOST_REVISION").unwrap_or_else(|| "outside-h358".into());
    let provider = var("H358_PROVIDER").expect("H358_PROVIDER names a provider");
    let scripted = match provider.as_str() {
        "scripted-1" => ScriptedProvider::new(),
        "scripted-both" => ScriptedProvider::both_versions(),
        "scripted-write" => ScriptedProvider::optional_operations().with_write(),
        "scripted-memory-1" => ScriptedProvider::memory_only(),
        "scripted-memory-both" => ScriptedProvider::memory_only().with_version_2(),
        "scripted-lagging" => ScriptedProvider::both_versions().with_memory_from_derived_state(),
        #[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
        "pinned" => return pinned(&cases, &revision, &out),
        other => panic!("unknown provider {other}"),
    };
    measured(scripted, &cases, &revision, &out);
}

/// The pinned build of release 1, unpacked under a data root of the run's own in `H358_SCRATCH`, with a configuration
/// directory of the run's own there, so that the build reads none of the login's.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn pinned(cases: &[portable_conformance::Case], revision: &str, out: &str) {
    use std::os::unix::fs::DirBuilderExt as _;
    let scratch =
        std::path::PathBuf::from(var("H358_SCRATCH").expect("H358_SCRATCH names a directory"));
    let made = |name: &str| {
        let path = scratch.join(format!("{name}{}", std::process::id()));
        (std::fs::DirBuilder::new().mode(0o700).create(&path))
            .expect("a directory of the run's own");
        path
    };
    let (data, config) = (made("d"), made("c"));
    let repository = portable_conformance::fixtures_dir();
    let repository = repository.ancestors().nth(3).expect("the checkout");
    let provider = portable_conformance::BuildProvider::from_build_file(
        &repository.join("release/contract-build-linux-x64-gnu.tar.xz.b32"),
        std::path::Path::new("build/payload/bin/eidnara-host"),
        std::path::Path::new("build"),
        vec![("XDG_CONFIG_HOME".into(), config.clone().into_os_string())],
        &data,
    );
    let mut provider = measured(provider.expect("the pinned build"), cases, revision, out);
    provider.stop().expect("the daemon stops");
    drop(provider);
    std::fs::remove_dir_all(&data).expect("the data root goes");
    std::fs::remove_dir_all(&config).expect("the configuration directory goes");
}

/// Lays the answers of two runs side by side: `H358_A` and `H358_B` name their `answers.jsonl`.
#[test]
fn h358_diff() {
    let (Some(first), Some(second)) = (var("H358_A"), var("H358_B")) else {
        return;
    };
    let read = |path: &str| -> Vec<serde_json::Value> {
        let text = std::fs::read_to_string(path).expect("a record");
        text.lines()
            .map(|line| serde_json::from_str(line).expect("a line"))
            .collect()
    };
    let (ours, theirs) = (read(&first), read(&second));
    let found = differences(&ours, &theirs);
    println!(
        "h358 diff {first} ({} calls) against {second} ({} calls): {} kinds of difference",
        ours.len(),
        theirs.len(),
        found.len()
    );
    for (what, (count, cases)) in found {
        let cases: Vec<String> = cases
            .iter()
            .map(|case| case.chars().take(56).collect())
            .collect();
        println!("{count:5}  {what}\n         in: {}", cases.join(" | "));
    }
}

/// Writes restated case files: for each file of the release's directory that `H358_ONLY` names (stems, with commas
/// between), the case as the environment restates it, to `<H358_WRITE>/<stem>-under-version-2.json`, its name opening
/// with what was done to it. A file written so is a case file like any other: `H358_CASES=<that directory>` runs it.
#[test]
fn h358_write_cases() {
    let Some(to) = var("H358_WRITE") else { return };
    let only = var("H358_ONLY").expect("H358_ONLY names the files");
    let mut files: Vec<_> = std::fs::read_dir(portable_conformance::fixtures_dir())
        .expect("the directory lists")
        .map(|entry| entry.expect("an entry").path())
        .collect();
    files.sort();
    let cases = cases_of_the_environment();
    assert_eq!(files.len(), cases.len());
    for (file, mut case) in files.into_iter().zip(cases) {
        let stem = file
            .file_stem()
            .and_then(|stem| stem.to_str())
            .expect("a stem");
        if !only.split(',').any(|named| named == stem) {
            continue;
        }
        case.name = format!(
            "under a version 2 binding, behind a first Bind of version 1: {}",
            case.name
        );
        let text = serde_json::to_string_pretty(&case).expect("the case encodes");
        let written = std::path::Path::new(&to).join(format!("{stem}-under-version-2.json"));
        std::fs::write(written, text + "\n").expect("the case file is written");
    }
}

/// The files of the release's directory that have no form under a version 2 binding: those that name the scripted
/// provider's source of derived state, and those that need its cautioned source.
const OF_VERSION_1_ALONE: [(&str, &str); 9] = [
    (
        "find-stale",
        "a source the binding does not allow answers denied",
    ),
    (
        "find-stale-corrected",
        "a source the binding does not allow answers denied",
    ),
    (
        "find-stale-retired",
        "a source the binding does not allow answers denied",
    ),
    (
        "find-stale-scan-bound",
        "a source the binding does not allow answers denied",
    ),
    (
        "shared-case-2-delayed-search",
        "a source the binding does not allow answers denied",
    ),
    ("hide", "the case needs \"cautioned\" of a build"),
    (
        "host-records-beside-hidden",
        "the case needs \"cautioned\" of a build",
    ),
    ("label-cautioned", "the case needs \"cautioned\" of a build"),
    (
        "shared-case-3-fresh-run-behind-a-hide",
        "the case needs \"cautioned\" of a build",
    ),
];

/// The name of the case that the release's file `stem` holds.
fn name_of(stem: &str) -> String {
    let file = portable_conformance::fixtures_dir()
        .join(stem)
        .with_extension("json");
    let text = std::fs::read_to_string(file).expect("a case file");
    let case: serde_json::Value = serde_json::from_str(&text).expect("a case");
    case["name"].as_str().expect("a name").to_owned()
}

/// What the contract says with no version, or of version 1, holds for version 2 too: each case file of the release,
/// with `[2]` in the place of `[1]` in every Bind, passes on the scripted provider that serves both versions, but the
/// nine that reach a rule through a source name of version 1 alone, which the loader refuses before a call. Rejects a
/// provider whose version 2 binding answers a case of the release otherwise than the case expects of version 1, and a
/// loader that takes one of the nine.
#[test]
fn the_release_cases_pass_under_version_2_but_the_nine_that_name_a_source_of_version_1() {
    use portable_conformance::CaseResult;
    let cases = portable_conformance::load_cases(&portable_conformance::fixtures_dir());
    let restated = outside_h358::offering(&cases.expect("the cases load"), 1, &[2], Some(2));
    let mut provider = ScriptedProvider::both_versions();
    let report = portable_conformance::run(&mut provider, &restated, "outside-h358");
    assert_eq!(Vec::from_iter(report.bound_versions), [2]);
    let refused: std::collections::HashMap<String, &str> = (OF_VERSION_1_ALONE.iter())
        .map(|(stem, reason)| (name_of(stem), *reason))
        .collect();
    for case in &report.cases {
        match (refused.get(&case.name), &case.result) {
            (None, CaseResult::Pass) => {}
            (Some(why), CaseResult::Fail { step: None, reason }) if reason.contains(why) => {}
            other => panic!("{}: {other:?}", case.name),
        }
    }
    assert_eq!(report.cases.len(), 49);
}

/// A build that serves both versions binds the highest version that both lists hold: a host that offers `[1, 2]` or
/// `[2, 1]` is bound at 1 by the provider of version 1 alone, where every case of the release passes as it stands, and at
/// 2 by the provider of both, where each case passes that passes under `[2]`. Rejects a provider that binds the first
/// version of the offer, or the lowest.
#[test]
fn a_host_that_offers_both_versions_is_bound_at_the_highest_that_the_provider_serves() {
    use portable_conformance::CaseResult;
    let cases = portable_conformance::load_cases(&portable_conformance::fixtures_dir());
    let cases = cases.expect("the cases load");
    for offer in [[1, 2], [2, 1]] {
        let at_1 = outside_h358::offering(&cases, 1, &offer, Some(1));
        let report = portable_conformance::run(&mut ScriptedProvider::new(), &at_1, "outside-h358");
        assert_eq!(Vec::from_iter(report.bound_versions.clone()), [1]);
        assert!(report.passed && report.not_served.is_empty(), "{offer:?}");
        let at_2 = outside_h358::offering(&cases, 1, &offer, Some(2));
        let mut provider = ScriptedProvider::both_versions();
        let report = portable_conformance::run(&mut provider, &at_2, "outside-h358");
        assert_eq!(Vec::from_iter(report.bound_versions.clone()), [2]);
        let passed = |case: &&portable_conformance::CaseReport| case.result == CaseResult::Pass;
        assert_eq!(report.cases.iter().filter(passed).count(), 40, "{offer:?}");
    }
}

/// The scripted provider of both versions behind one planted fault: it is sent the first version of each offer alone,
/// so it binds that one where the offer holds a higher one that it serves too.
struct BindsTheFirstOffered(ScriptedProvider);

impl portable_conformance::Provider for BindsTheFirstOffered {
    fn build_identity(&self) -> String {
        self.0.build_identity()
    }

    fn open(
        &mut self,
        scan_bound: Option<u32>,
    ) -> Result<portable_conformance::Opened, portable_conformance::ProviderError> {
        self.0.open(scan_bound)
    }

    fn seed(
        &mut self,
        statement: &portable_conformance::Statement,
    ) -> Result<Option<portable_conformance::Stored>, portable_conformance::ProviderError> {
        self.0.seed(statement)
    }

    fn set_store(
        &mut self,
        state: &portable_conformance::StoreState,
    ) -> Result<(), portable_conformance::ProviderError> {
        self.0.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &portable_conformance::Sent<portable_contract::BindRequest>,
    ) -> Result<portable_contract::BindAnswer, portable_conformance::ProviderError> {
        let mut first = request.clone();
        first.request.versions.truncate(1);
        self.0.bind(gateway, &first)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &portable_conformance::Sent<portable_contract::FindRequest>,
    ) -> Result<portable_contract::FindAnswer, portable_conformance::ProviderError> {
        self.0.find(gateway, request)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &portable_conformance::Sent<portable_contract::ReadRequest>,
    ) -> Result<portable_contract::ReadAnswer, portable_conformance::ProviderError> {
        self.0.read(gateway, request)
    }

    fn close(&mut self, gateway: &str) -> Result<(), portable_conformance::ProviderError> {
        self.0.close(gateway)
    }
}

/// The planted fault of [`BindsTheFirstOffered`] fails, under the offer `[1, 2]` with version 2 stated, each case of the
/// release that expects a binding and that the loader takes: 38 with "the binding's version 1 is not the expected one",
/// and `bind-accepted`, whose offer opens with a version that no provider serves. Under `[2, 1]`, where the first is
/// the highest, it fails `bind-accepted` alone.
#[test]
fn a_provider_that_binds_the_first_version_offered_fails_under_the_offer_that_names_the_lower_first()
 {
    use portable_conformance::CaseResult;
    let cases = portable_conformance::load_cases(&portable_conformance::fixtures_dir());
    let cases = cases.expect("the cases load");
    let failed_at_a_step = |offer: [u32; 2]| {
        let restated = outside_h358::offering(&cases, 1, &offer, Some(2));
        let mut provider = BindsTheFirstOffered(ScriptedProvider::both_versions());
        let report = portable_conformance::run(&mut provider, &restated, "outside-h358");
        let at_a_step = |case: &&portable_conformance::CaseReport| {
            matches!(case.result, CaseResult::Fail { step: Some(_), .. })
        };
        report.cases.iter().filter(at_a_step).count()
    };
    assert_eq!(failed_at_a_step([2, 1]), 1);
    assert_eq!(failed_at_a_step([1, 2]), 39);
}
