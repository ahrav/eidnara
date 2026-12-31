//! Outside seat h401 (explore, system): the suite's report on the scripted provider and on the pinned build of
//! release 1, written out whole so that its three names can be laid beside the names of the comparison's records.
//! `H401_OUT` names the directory for the reports; unset, the test does nothing.

use std::path::{Path, PathBuf};

use portable_conformance::{ScriptedProvider, fixtures_dir, run_dir};

fn out() -> Option<PathBuf> {
    std::env::var_os("H401_OUT").map(PathBuf::from)
}

fn keep(out: &Path, name: &str, report: &portable_conformance::Report) {
    let text = serde_json::to_string_pretty(report).expect("the report encodes");
    std::fs::write(out.join(name), text).expect("the report is written");
}

#[test]
fn the_scripted_provider_names() {
    let Some(out) = out() else { return };
    let revision = std::env::var("H401_HOST_REVISION").unwrap_or_else(|_| "h401-host".into());
    let report = run_dir(&mut ScriptedProvider::new(), &fixtures_dir(), &revision).expect("cases");
    keep(&out, "k1-scripted.json", &report);
}

#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn the_pinned_build_names() {
    use portable_conformance::BuildProvider;
    let Some(out) = out() else { return };
    let revision = std::env::var("H401_HOST_REVISION").unwrap_or_else(|_| "h401-host".into());
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = std::fs::canonicalize(root).expect("the repository's root");
    let data = PathBuf::from(std::env::var_os("H401_DATA").expect("H401_DATA names a data root"));
    let mut provider = BuildProvider::from_release(&root, &data).expect("the pinned build");
    let report = run_dir(&mut provider, &fixtures_dir(), &revision).expect("cases");
    provider.stop().expect("the daemon stops");
    keep(&out, "k1-pinned.json", &report);
}

/// Version 2's directory on the scripted provider that lists every operation its cases need, as the crate's own test
/// runs it: what the report's `contract_version` and `bound_versions` hold for a run that binds version 2.
#[test]
fn the_scripted_provider_names_under_version_2() {
    let Some(out) = out() else { return };
    let revision = std::env::var("H401_HOST_REVISION").unwrap_or_else(|_| "h401-host".into());
    let mut provider = ScriptedProvider::optional_operations().with_write();
    let dir = portable_conformance::fixtures_version_2_dir();
    let report = run_dir(&mut provider, &dir, &revision).expect("cases");
    keep(&out, "k1-scripted-version-2.json", &report);
}
