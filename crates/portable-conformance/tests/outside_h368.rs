//! Outside seat h368 (explore, fields; the source's statement O4.4): one run of one case directory on the scripted
//! provider, on the pinned build of release 1 or on a launcher that the environment names, with its report, its
//! answers and its times written beside the path that `H368_OUT` names. With no `H368_OUT` the test does nothing. No
//! gate and no lane runs it.
//!
//! `H368_PROVIDER` is `scripted` (version 1 alone), `scripted-both`, `scripted-write` (every operation, and a `write`),
//! `pinned` (`BuildProvider::from_release`, on x86-64 Linux with glibc) or `launcher` (`BuildProvider::new` over the
//! file that `H368_LAUNCHER` names, with `H368_START_ARGS`, a JSON list of words, behind `start`, and `H368_LAUNCH_ENV`,
//! a JSON object, as the launcher's environment); `H368_CASES` a case directory, the release's by default; `H368_DATA`
//! the data root of a run on a build, a new directory that the run makes with mode 0700 and removes once its daemon
//! is stopped; `H368_HOST_REVISION` the host revision that the report names.

#[path = "outside_h368/mod.rs"]
mod shared;

use portable_conformance::ScriptedProvider;

#[test]
fn h368_run() {
    let Some(out) = shared::var("H368_OUT") else {
        return;
    };
    let (files, cases) = shared::cases_of_the_environment();
    let revision = shared::var("H368_HOST_REVISION").unwrap_or_else(|| "outside-h368".into());
    let provider = shared::var("H368_PROVIDER").unwrap_or_else(|| "scripted".into());
    match provider.as_str() {
        "scripted" => drop(shared::measured(
            ScriptedProvider::new(),
            &files,
            &cases,
            &revision,
            &out,
        )),
        "scripted-both" => {
            let provider = ScriptedProvider::both_versions();
            drop(shared::measured(provider, &files, &cases, &revision, &out));
        }
        "scripted-write" => {
            let provider = ScriptedProvider::optional_operations().with_write();
            drop(shared::measured(provider, &files, &cases, &revision, &out));
        }
        "pinned" | "launcher" => on_a_build(&provider, &files, &cases, &revision, &out),
        other => panic!("H368_PROVIDER names no provider: {other:?}"),
    }
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
fn on_a_build(
    kind: &str,
    files: &[String],
    cases: &[portable_conformance::Case],
    revision: &str,
    out: &str,
) {
    use std::collections::BTreeMap;
    use std::os::unix::fs::DirBuilderExt as _;
    use std::path::{Path, PathBuf};

    use portable_conformance::{BuildProvider, Launch};

    let data = shared::var("H368_DATA").expect("H368_DATA names the data root to make");
    let data = PathBuf::from(data);
    (std::fs::DirBuilder::new().mode(0o700).create(&data)).expect("a new data root");
    let made = if kind == "pinned" {
        let repository = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        BuildProvider::from_release(&repository, &data)
    } else {
        let launcher = shared::var("H368_LAUNCHER").expect("H368_LAUNCHER names the launcher");
        let words = shared::var("H368_START_ARGS").unwrap_or_else(|| "[]".into());
        let words: Vec<String> = serde_json::from_str(&words).expect("a JSON list of words");
        let env = shared::var("H368_LAUNCH_ENV").unwrap_or_else(|| "{}".into());
        let env: BTreeMap<String, String> = serde_json::from_str(&env).expect("a JSON object");
        let launch = Launch {
            launcher: launcher.into(),
            start_args: words.into_iter().map(Into::into).collect(),
            env: (env.into_iter())
                .map(|(name, value)| (name.into(), value.into()))
                .collect(),
        };
        BuildProvider::new(launch, &data)
    };
    let provider = match made {
        Ok(provider) => provider,
        Err(refused) => {
            // No report: the run ended ahead of its first case.
            let line = format!("h368 no-report {kind}: {refused}");
            println!("{line}");
            std::fs::write(format!("{out}.line"), line + "\n").expect("the line");
            let _ = std::fs::remove_dir_all(&data);
            return;
        }
    };
    let mut provider = shared::measured(provider, files, cases, revision, out);
    let stopped = provider.stop().or_else(|_| provider.stop());
    println!("h368 stop: {stopped:?}");
    if stopped.is_ok() {
        let _ = std::fs::remove_dir_all(&data);
    }
}

#[cfg(not(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu")))]
fn on_a_build(_: &str, _: &[String], _: &[portable_conformance::Case], _: &str, _: &str) {
    panic!("a build runs on x86-64 Linux with glibc alone");
}
