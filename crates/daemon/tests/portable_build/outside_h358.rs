//! Outside seat h358 (explore, system; the source's statement O4.4): the release's case files under each offer of
//! versions on a real build of this commit, started as the lane of this file's parent starts it, with a configuration
//! directory of the run's own beside its data root. The environment names the run; with no `H358_OUT` the test does
//! nothing. No gate and no lane runs it.

#[allow(dead_code)]
#[path = "../../../portable-conformance/tests/outside_h358/mod.rs"]
mod shared;

use std::os::unix::fs::DirBuilderExt as _;

use portable_conformance::BuildProvider;

use super::Build;

#[test]
fn h358_run_on_a_real_build() {
    let Some(out) = shared::var("H358_OUT") else {
        return;
    };
    let cases = shared::cases_of_the_environment();
    let revision = shared::var("H358_HOST_REVISION").unwrap_or_else(|| "outside-h358".into());
    let build = Build::new();
    let config = build.scratch.path().join("config");
    (std::fs::DirBuilder::new().mode(0o700).create(&config)).expect("a configuration directory");
    let mut launch = build.launch();
    launch
        .env
        .push(("XDG_CONFIG_HOME".into(), config.into_os_string()));
    let provider = BuildProvider::new(launch, &build.scratch.path().join("link"));
    let mut provider = shared::measured(provider.expect("the provider"), &cases, &revision, &out);
    provider
        .stop()
        .expect("the last case's gateways close and the daemon stops");
    assert_eq!(build.state(), "stopped", "the run left its daemon running");
}
