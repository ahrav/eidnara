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
