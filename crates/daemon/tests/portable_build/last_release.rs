//! The suite of the last release on this build: the release's own crates and its own cases of versions 1 and 2, as its
//! commit holds them. This checkout's suite cannot stand for it, since a change of the contract's page changes the
//! suite's checks and its case files with it, and a host that was written by the released page meets this build all
//! the same.
//!
//! `last_release/known.json` lists each case that does not pass. An entry of `to_cure` is a promise of the release's
//! page that this build breaks, and its `cure` names the change that takes the entry out. An entry of `permitted` is
//! an answer that the same page lets a build give. The capability of each source of `passes_over` is taken out of each
//! answer to a Bind of version 2 before the release's suite sees it, and is a promise to cure too: seen, it ends 46 of
//! the 49 cases of version 2 at their first such Bind. The list is exact, so a cured entry has to leave it. Behind a
//! release, the first change names that release here, and both lists start anew.

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::path::Path;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

use super::{Build, cargo_build};

const KNOWN: &str = include_str!("last_release/known.json");
const RUNNER: &str = include_str!("last_release/runner.rs");

/// Puts the release's conformance crate into `release`, with what it needs to build. Git names a commit by a digest of all
/// that it holds, so the release's cases are those of the day it was cut.
fn check_out(commit: &str, release: &Path) {
    let mut archive = Command::new("git")
        .current_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("../.."))
        .args(["archive", commit, "--", "Cargo.toml", "Cargo.lock"])
        .args(["crates", "packages/shm-native"])
        .stdout(Stdio::piped())
        .spawn()
        .expect("git runs");
    let unpacked = Command::new("tar")
        .args(["-x", "-C"])
        .arg(release)
        .stdin(archive.stdout.take().expect("the archive"))
        .status()
        .expect("tar runs");
    assert!(
        archive.wait().expect("git ends").success() && unpacked.success(),
        "this checkout lacks the last release's commit: git fetch --depth 1 origin {commit}"
    );
}

/// What the release's runner prints of its run over `build`.
fn run(commit: &str, build: &Build, passes_over: &[&String]) -> Value {
    // A directory of this run's own, its cargo's too: a run beside this one builds the same crates.
    let release = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("a directory");
    check_out(commit, release.path());
    let examples = (release.path()).join("crates/portable-conformance/examples");
    std::fs::write(examples.join("last_release.rs"), RUNNER).expect("the runner's text");
    let launch = build.launch();
    let text = |value: &OsStr| value.to_str().expect("UTF-8").to_owned();
    let env = (launch.env.iter()).map(|(name, value)| (text(name), text(value)));
    let given = json!({
        "launcher": launch.launcher,
        "data_root": build.data_root(),
        "start_args": launch.start_args.iter().map(|arg| text(arg)).collect::<Vec<_>>(),
        "env": env.collect::<BTreeMap<_, _>>(),
        "passes_over": passes_over,
    });
    let output = cargo_build::without_the_tests_package(Command::new(env!("CARGO")))
        .args(["run", "--quiet", "--locked", "-p", "portable-conformance"])
        .args(["--example", "last_release", "--", &given.to_string()])
        .env("CARGO_TARGET_DIR", release.path().join("target"))
        .current_dir(release.path())
        .output()
        .expect("cargo runs");
    assert!(output.status.success(), "{output:?}");
    serde_json::from_slice(&output.stdout).expect("the runner prints JSON")
}

/// Each case's outcome under its name, which no two share, without the member that says why the case is on a list.
fn by_name<'a>(cases: impl IntoIterator<Item = &'a Value>) -> BTreeMap<String, Value> {
    let mut named = BTreeMap::new();
    for case in cases {
        let mut outcome = case.as_object().expect("a case").clone();
        let name = outcome.remove("name").expect("a name");
        let name = name.as_str().expect("a name").to_owned();
        outcome.retain(|member, _| member != "cure" && member != "permitted_by");
        let twice = named.insert(name.clone(), outcome.into());
        assert!(twice.is_none(), "{name} stands twice");
    }
    named
}

/// A case of the last release that this build answers otherwise fails here by its name, and so does a listed one that
/// fails otherwise than its entry says, or that passes.
#[test]
#[ignore = "the last release's commit is in no shallow checkout: fetch it and run with --ignored, as CI's own step does"]
fn the_last_releases_suite_finds_what_is_known_and_nothing_else() {
    let known: Value = serde_json::from_str(KNOWN).expect("JSON");
    let list = |name: &str| known[name].as_array().expect("a list");
    let passes_over = known["passes_over"].as_object().expect("an object");
    let sources: Vec<&String> = passes_over.keys().collect();
    let commit = known["commit"].as_str().expect("a commit");
    let printed = run(commit, &Build::new(), &sources);

    let cases = by_name(printed["report"]["cases"].as_array().expect("the cases"));
    assert_eq!(json!(cases.len()), known["cases"], "the release's cases");
    let pass = json!({"result": "pass"});
    let listed = by_name(list("to_cure").iter().chain(list("permitted")));
    let names: BTreeSet<&String> = cases.keys().chain(listed.keys()).collect();
    let mut otherwise: Vec<String> = (names.into_iter())
        .filter_map(|name| {
            let (now, known) = (cases.get(name), listed.get(name).unwrap_or(&pass));
            (now != Some(known)).then(|| format!("{name}\n  known: {known}\n  now:   {now:?}"))
        })
        .collect();
    let over: Vec<&Value> = passes_over
        .values()
        .map(|known| &known["capability"])
        .collect();
    let (now, over) = (&printed["passed_over"], json!([json!(over).to_string()]));
    if *now != over {
        otherwise.push(format!("passed over\n  known: {over}\n  now:   {now}"));
    }
    let listed = &printed["report"]["listed_but_not_served"];
    if *listed != json!([]) {
        otherwise.push(format!(
            "not served, though another Bind lists it: {listed}"
        ));
    }
    assert!(otherwise.is_empty(), "{}", otherwise.join("\n"));
}
