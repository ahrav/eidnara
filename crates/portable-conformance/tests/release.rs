//! CF2: the manifest of the contract's release, `release/contract-release.json`, against the checkout it stands in,
//! and its pinned build against the suite. Nothing is rebuilt.

use std::path::{Component, Path, PathBuf};
use std::process::Command;

use portable_conformance::{ScriptedProvider, run_dir};
use portable_contract::CONTRACT_VERSION;
use serde_json::{Value, json};

const MANIFEST: &str = "release/contract-release.json";
const HOST_REVISION: &str = "release-check";

fn repository() -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    std::fs::canonicalize(root).expect("the repository's root")
}

fn manifest(root: &Path) -> Value {
    let text = std::fs::read(root.join(MANIFEST)).expect("the release manifest");
    serde_json::from_slice(&text).expect("the release manifest is JSON")
}

fn sha256(path: &Path) -> String {
    let ran = Command::new("sha256sum").arg(path).output();
    let said = String::from_utf8(ran.expect("sha256sum runs").stdout).expect("a digest is ASCII");
    said.split(' ').next().expect("a digest").to_owned()
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let name = format!("release-{name}-{}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let mut directory = std::fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut directory, 0o700);
        directory.create(&path).expect("a scratch directory");
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The real path `named` gives in `root`, a file or a directory with a file in it.
fn part(root: &Path, named: &Value) -> Result<PathBuf, String> {
    fn holds_a_file(path: &Path) -> bool {
        path.is_file()
            || std::fs::read_dir(path)
                .is_ok_and(|entries| (entries.flatten()).any(|entry| holds_a_file(&entry.path())))
    }
    let named = named.as_str().filter(|named| !named.is_empty());
    let named = Path::new(named.ok_or("names no path")?);
    let plain = (named.components()).all(|part| matches!(part, Component::Normal(_)));
    let real = root.join(named).canonicalize();
    let real = real.map_err(|cause| cause.to_string())?;
    if !plain || !real.starts_with(root) {
        return Err("leaves the repository".to_owned());
    }
    let holds = holds_a_file(&real);
    holds.then_some(real).ok_or("holds no file".to_owned())
}

/// What the manifest of the checkout at `root` gets wrong, a line for each fault. The cases a build that lists
/// `memory` alone leaves unserved are read from a run of the scripted provider that lists the same.
fn faults(root: &Path) -> Vec<String> {
    let manifest = manifest(root);
    let mut faults = Vec::new();
    if manifest["contract_version"] != json!(CONTRACT_VERSION.to_string()) {
        faults.push("contract_version is another".to_owned());
    }
    for name in [
        "contract",
        "fixtures",
        "reference_client",
        "conformance_tests",
    ] {
        if let Err(fault) = part(root, &manifest[name]) {
            faults.push(format!("{name} {fault}"));
        }
    }
    match part(root, &manifest["build"]["path"]) {
        Err(fault) => faults.push(format!("build {fault}")),
        Ok(path) if !path.is_file() => faults.push("build is no file".to_owned()),
        Ok(path) => {
            if manifest["build"]["sha256"] != sha256(&path) {
                faults.push("build has another SHA-256".to_owned());
            }
        }
    }
    if let Ok(fixtures) = part(root, &manifest["fixtures"]) {
        let mut provider = ScriptedProvider::memory_only();
        let report = run_dir(&mut provider, &fixtures, HOST_REVISION).expect("the cases load");
        if manifest["not_served"] != json!(report.not_served) {
            faults.push(format!("not_served is not {}", json!(report.not_served)));
        }
    }
    faults
}

#[test]
fn the_release_manifest_names_what_the_checkout_holds() {
    assert_eq!(faults(&repository()), Vec::<String>::new());
}

/// Each planted fault of a manifest over a small checkout is named, and the checkout without one has none.
#[test]
fn a_manifest_with_one_fault_fails_the_check() {
    let scratch = Scratch::new("manifest");
    let outside = scratch.0.join("outside");
    std::fs::write(&outside, b"a file outside").expect("a file outside");
    let root = scratch.0.join("checkout");
    for directory in ["release", "fixtures", "empty/below"] {
        std::fs::create_dir_all(root.join(directory)).expect("a directory");
    }
    let root = root.canonicalize().expect("the checkout's real path");
    for case in std::fs::read_dir(portable_conformance::fixtures_dir()).expect("the case files") {
        let case = case.expect("a case file");
        let copy = root.join("fixtures").join(case.file_name());
        std::fs::copy(case.path(), copy).expect("a case file's copy");
    }
    std::fs::write(root.join("build.b32"), b"MFRGG").expect("a build file");
    // `printf MFRGG | sha256sum`
    let pin = "d6ec0367e3b311a901d60c8fb99c3ce7397ba348eb1fff51e88db0f5ee9910e9";
    #[cfg(unix)]
    std::os::unix::fs::symlink(&outside, root.join("link")).expect("a link that leaves");
    let sound = json!({
        "contract_version": "1",
        "contract": "build.b32",
        "fixtures": "fixtures",
        "reference_client": "build.b32",
        "conformance_tests": "fixtures",
        "not_served": manifest(&repository())["not_served"],
        "build": {"path": "build.b32", "sha256": pin},
    });
    let with = |pointer: &str, value: Value| {
        let mut planted = sound.clone();
        *planted.pointer_mut(pointer).expect("a member") = value;
        std::fs::write(root.join(MANIFEST), planted.to_string()).expect("the manifest");
        faults(&root)
    };
    assert_eq!(with("/contract_version", json!("1")), Vec::<String>::new());

    let absolute = outside.to_str().expect("a UTF-8 path");
    let own = root.join("build.b32");
    let own = own.to_str().expect("a UTF-8 path");
    let mut one_less = sound["not_served"].clone();
    let dropped = one_less.as_array_mut().expect("a list").pop();
    let mut one_more = sound["not_served"].clone();
    (one_more.as_array_mut().expect("a list")).push(dropped.expect("a case that is not served"));
    for (pointer, value, fault) in [
        (
            "/contract_version",
            json!(""),
            "contract_version is another",
        ),
        ("/contract", json!(""), "contract names no path"),
        (
            "/contract",
            json!("../outside"),
            "contract leaves the repository",
        ),
        (
            "/contract",
            json!(absolute),
            "contract leaves the repository",
        ),
        (
            "/reference_client",
            json!("link"),
            "reference_client leaves the repository",
        ),
        (
            "/conformance_tests",
            json!("empty"),
            "conformance_tests holds no file",
        ),
        ("/fixtures", json!("missing"), "fixtures No such file"),
        (
            "/build/path",
            json!("../outside"),
            "build leaves the repository",
        ),
        ("/build/path", json!(own), "build leaves the repository"),
        ("/build/path", json!("fixtures"), "build is no file"),
        ("/not_served", one_less, "not_served is not"),
        ("/not_served", one_more, "not_served is not"),
    ] {
        let named = with(pointer, value.clone());
        assert!(
            matches!(named.as_slice(), [named] if named.starts_with(fault)),
            "{pointer} {value}: {named:?}"
        );
    }
    std::fs::write(root.join("build.b32"), b"MFRGH").expect("a changed byte");
    assert_eq!(
        with("/contract_version", json!("1")),
        ["build has another SHA-256"]
    );
}

/// C3 on the pinned build itself: the real-build provider decodes and unpacks it, and the suite passes against it,
/// with the cases the manifest lists, and no other, not served.
#[cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#[test]
fn the_pinned_build_passes_the_suite_but_the_cases_the_manifest_lists() {
    use portable_conformance::BuildProvider;
    let root = repository();
    let manifest = manifest(&root);
    let fixtures = root.join(manifest["fixtures"].as_str().expect("a path"));
    let data = Scratch::new("data");
    let mut provider = BuildProvider::from_release(&root, &data.0).expect("the pinned build");
    let report = run_dir(&mut provider, &fixtures, HOST_REVISION).expect("the cases load");
    provider.stop().expect("the daemon stops");
    let failed: Vec<_> = (report.cases.iter())
        .filter(|case| matches!(case.result, portable_conformance::CaseResult::Fail { .. }))
        .collect();
    assert!(
        report.passed,
        "{failed:#?} {:?}",
        report.listed_but_not_served
    );
    assert_eq!(json!(report.not_served), manifest["not_served"]);
    assert_eq!(report.build, manifest["build"]["sha256"]);
}

/// `from_release` starts no build file but the pinned one. The planted file is no archive, so a provider that unpacked
/// it ahead of the check would name the unpacking.
#[cfg(target_os = "linux")]
#[test]
fn a_release_whose_build_file_has_another_sum_gives_no_provider() {
    let scratch = Scratch::new("provider");
    let root = scratch.0.join("checkout");
    std::fs::create_dir_all(root.join("release")).expect("the checkout");
    std::fs::write(root.join("build.b32"), b"changed").expect("a build file");
    let build =
        json!({"path": "build.b32", "sha256": "0".repeat(64), "launcher": "l", "payload_dir": "p"});
    std::fs::write(root.join(MANIFEST), json!({"build": build}).to_string()).expect("the manifest");
    let made = portable_conformance::BuildProvider::from_release(&root, &scratch.0);
    let said = made.err().expect("no provider").to_string();
    assert!(said.contains("not its pin"), "{said}");
}
