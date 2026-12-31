//! Outside seat h392 (explore, fields; the source's statement O4.4): the rounds of
//! `crates/portable-conformance/tests/outside_h392/mod.rs` on a real build of this commit, each run on a build that is
//! started as the lane of this file's parent starts it, under a data root of its own, with a configuration directory of
//! its own beside it. The environment names the run as that module says; with `H392_THROUGH` set to `client` each run
//! goes through the contract crate's client in front of the build, which carries version 1 alone. With no `H392_OUT`
//! that test does nothing. The second test is the prototype of a lane on a real build, as
//! `crates/portable-conformance/tests/outside_h392_lane.rs` has it on the scripted provider: with `H392_LANE` set, to
//! `every-place` or to `one-place`, it runs each directory's shared-case files and their variants on one build. No gate
//! and no lane runs either.

#[allow(dead_code)]
#[path = "../../../portable-conformance/tests/outside_h392/mod.rs"]
mod shared;

use std::os::unix::fs::DirBuilderExt as _;
use std::path::Path;

use portable_conformance::{
    BuildProvider, Case, Report, ThroughClient, fixtures_dir, fixtures_version_2_dir, run,
};
use portable_contract::Client;

use super::Build;

/// A provider over the build, whose daemon reads a configuration directory of the run's own.
fn provider_of(build: &Build) -> BuildProvider {
    let config = build.scratch.path().join("config");
    (std::fs::DirBuilder::new().mode(0o700).create(&config)).expect("a configuration directory");
    let mut launch = build.launch();
    launch
        .env
        .push(("XDG_CONFIG_HOME".into(), config.into_os_string()));
    BuildProvider::new(launch, &build.scratch.path().join("link")).expect("the provider")
}

fn on_a_real_build(label: &str, cases: &[Case]) -> Report {
    let build = Build::new();
    let mut provider = provider_of(&build);
    let report = match shared::var("H392_THROUGH").as_deref() {
        Some("client") => {
            let mut through = ThroughClient::new(provider, Client::new);
            let report = run(&mut through, cases, shared::HOST_REVISION);
            provider = through.into_inner();
            report
        }
        Some(other) => panic!("H392_THROUGH names no road: {other:?}"),
        None => run(&mut provider, cases, shared::HOST_REVISION),
    };
    let stopped = provider.stop().or_else(|_| provider.stop());
    println!("h392 {label}: stop {stopped:?}, state {}", build.state());
    report
}

#[test]
fn h392_rounds_on_a_real_build() {
    let Some(out) = shared::var("H392_OUT") else {
        return;
    };
    let (label, dir) = shared::directory_of_the_environment();
    let road = shared::var("H392_THROUGH").map_or_else(String::new, |road| format!("-{road}"));
    let tag = format!("tip{road}.{label}");
    shared::measure(&tag, &dir, Path::new(&out), &mut on_a_real_build);
}

#[test]
fn h392_each_shared_case_keeps_its_result_under_every_change_on_a_real_build() {
    let Some(places) = shared::var("H392_LANE") else {
        return;
    };
    let one_place = match places.as_str() {
        "one-place" => true,
        "every-place" => false,
        other => panic!("H392_LANE is one-place or every-place, not {other:?}"),
    };
    for (name, dir) in [
        ("release", fixtures_dir()),
        ("version 2", fixtures_version_2_dir()),
    ] {
        let cases = shared::shared_cases(&dir);
        let build = Build::new();
        let mut provider = provider_of(&build);
        let (turned, variants, seconds) = shared::turned(&mut provider, &cases, one_place);
        let stopped = provider.stop().or_else(|_| provider.stop());
        let files = cases.len();
        println!(
            "h392 lane, {name}, {places}: {variants} variants of {files} files in {seconds:.1} s; stop {stopped:?}"
        );
        assert_eq!(turned, Vec::<String>::new(), "{name}");
        assert_eq!(build.state(), "stopped", "the run left its daemon running");
    }
}
