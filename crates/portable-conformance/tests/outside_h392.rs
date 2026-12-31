//! Outside seat h392 (explore, fields; the source's statement O4.4): the rounds of `outside_h392/mod.rs` on this crate's
//! own providers. `H392_PROVIDER` names one: `scripted` (the default, the release's provider), `scripted-both`,
//! `scripted-write` (every optional operation, with `write`, as this crate's own test runs version 2's cases), or
//! `client`, the release's provider behind the contract crate's client, which carries version 1 alone, or
//! `pinned`, the pinned build of release 1, each run under a data root of its own below the directory that `H392_DATA`
//! names. With no `H392_OUT` the test does nothing. No gate and no lane runs it.

#[allow(dead_code)]
#[path = "outside_h392/mod.rs"]
mod shared;

use std::path::{Path, PathBuf};

use portable_conformance::{Case, Report, ScriptedProvider, ThroughClient, run};
use shared::HOST_REVISION;

#[cfg(unix)]
fn pinned(cases: &[Case], number: u32) -> Report {
    use std::os::unix::fs::DirBuilderExt as _;

    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = std::fs::canonicalize(root).expect("the repository's root");
    let data = PathBuf::from(shared::var("H392_DATA").expect("H392_DATA")).join(number.to_string());
    (std::fs::DirBuilder::new().mode(0o700).create(&data)).expect("a data root of the run's own");
    let mut provider =
        portable_conformance::BuildProvider::from_release(&root, &data).expect("the pinned build");
    let report = run(&mut provider, cases, HOST_REVISION);
    let stopped = provider.stop().or_else(|_| provider.stop());
    drop(provider);
    match stopped {
        Ok(()) => std::fs::remove_dir_all(&data).expect("the data root is removed"),
        Err(left) => println!("h392: a daemon may still run under {data:?}: {left}"),
    }
    report
}

#[cfg(not(unix))]
fn pinned(_: &[Case], _: u32) -> Report {
    panic!("the pinned build runs on Unix alone")
}

#[test]
fn h392_rounds_on_a_provider_of_this_crate() {
    let Some(out) = shared::var("H392_OUT") else {
        return;
    };
    let provider = shared::var("H392_PROVIDER").unwrap_or_else(|| "scripted".into());
    let (label, dir) = shared::directory_of_the_environment();
    let mut runs = 0;
    let mut run_on = |_: &str, cases: &[Case]| -> Report {
        runs += 1;
        match provider.as_str() {
            "scripted" => run(&mut ScriptedProvider::new(), cases, HOST_REVISION),
            "scripted-both" => run(&mut ScriptedProvider::both_versions(), cases, HOST_REVISION),
            "scripted-write" => {
                let mut provider = ScriptedProvider::optional_operations().with_write();
                run(&mut provider, cases, HOST_REVISION)
            }
            "pinned" => pinned(cases, runs),
            "client" => {
                let scripted = ScriptedProvider::new();
                let mut provider = ThroughClient::new(scripted, portable_contract::Client::new);
                run(&mut provider, cases, HOST_REVISION)
            }
            other => panic!("H392_PROVIDER names no provider: {other:?}"),
        }
    };
    let tag = format!("{provider}.{label}");
    shared::measure(&tag, &dir, Path::new(&out), &mut run_on);
}
