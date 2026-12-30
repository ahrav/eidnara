//! Outside seat h368 (explore, fields; the source's statement O4.4): one run of one case directory on a real build of
//! this commit, started as the lane of this file's parent starts it, with a configuration directory of the run's own
//! beside its data root. The environment names the run as `crates/portable-conformance/tests/outside_h368.rs` says;
//! with no `H368_OUT` the test does nothing. No gate and no lane runs it.

#[allow(dead_code)]
#[path = "../../../portable-conformance/tests/outside_h368/mod.rs"]
mod shared;

use std::os::unix::fs::DirBuilderExt as _;

use portable_conformance::BuildProvider;

use super::Build;

#[test]
fn h368_run_on_a_real_build() {
    let Some(out) = shared::var("H368_OUT") else {
        return;
    };
    let (files, cases) = shared::cases_of_the_environment();
    let revision = shared::var("H368_HOST_REVISION").unwrap_or_else(|| "outside-h368".into());
    let build = Build::new();
    let config = build.scratch.path().join("config");
    (std::fs::DirBuilder::new().mode(0o700).create(&config)).expect("a configuration directory");
    let mut launch = build.launch();
    launch
        .env
        .push(("XDG_CONFIG_HOME".into(), config.into_os_string()));
    let provider = match BuildProvider::new(launch, &build.scratch.path().join("link")) {
        Ok(provider) => provider,
        Err(refused) => {
            let line = format!("h368 no-report new: {refused}");
            println!("{line}");
            std::fs::write(format!("{out}.line"), line + "\n").expect("the line");
            return;
        }
    };
    let mut provider = shared::measured(provider, &files, &cases, &revision, &out);
    let stopped = provider.stop().or_else(|_| provider.stop());
    println!("h368 stop: {stopped:?} state: {}", build.state());
}
