//! The supported platforms, for the build scripts of this workspace.
//!
//! `platforms.supported` of `release/host-release.json` is the one list of them. A crate whose code or tests ask "is this
//! a supported platform" takes this crate as a build-dependency, calls [`emit_cfg`] from its `build.rs`, and writes
//! `#[cfg(supported_platform)]`.

use serde_json::Value;

/// The file `name` of the repository's `release/`. Cargo runs the calling build script again when it changes.
pub fn release_file(name: &str) -> Value {
    let path = release_path(name);
    println!("cargo::rerun-if-changed={path}");
    let bytes = std::fs::read(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    serde_json::from_slice(&bytes).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The absolute path of `name` in the repository's `release/`.
pub fn release_path(name: &str) -> String {
    format!("{}/../../release/{name}", env!("CARGO_MANIFEST_DIR"))
}

/// Declares `cfg(supported_platform)` for the calling build script's crate, sets it where the table has a row for cargo's
/// target, and returns that row.
pub fn emit_cfg() -> Option<Value> {
    println!("cargo::rustc-check-cfg=cfg(supported_platform)");
    let triple = std::env::var("TARGET").expect("cargo gives a build script its TARGET");
    let row = row_for(&release_file("host-release.json"), &triple)?;
    println!("cargo::rustc-cfg=supported_platform");
    Some(row)
}

/// The closures that `lock` calls qualified for `target`, each as its harness, its digest and the path of its manifest: the
/// first release of each harness, then its `also_qualified`. A platform without a block for a harness has none of it, as
/// while its closures are made. One with a block says of each release whether it is qualified.
pub fn qualified_closures(lock: &Value, target: &str) -> Vec<[String; 3]> {
    let mut closures = Vec::new();
    let harnesses = lock["harnesses"].as_object();
    for (harness, first) in harnesses.expect("the lock names its harnesses") {
        let Some(own) = lock["platforms"][target]["closures"].get(harness) else {
            continue;
        };
        let also = first["also_qualified"].as_array().into_iter().flatten();
        for release in std::iter::once(first).chain(also) {
            let version = release["version"].as_str().expect("a release's version");
            let closure = &own[version];
            let lacks = |what: &str| -> ! {
                panic!("the lock has no {what} of {harness} {version} on {target}")
            };
            if !(closure["qualified"].as_bool()).unwrap_or_else(|| lacks("qualified")) {
                continue;
            }
            let text = |key| closure[key].as_str().unwrap_or_else(|| lacks(key));
            closures.push([harness, text("sha256"), text("manifest_path")].map(str::to_owned));
        }
    }
    closures
}

/// The row of `contract` for the Rust target `triple`.
fn row_for(contract: &Value, triple: &str) -> Option<Value> {
    contract["platforms"]["supported"]
        .as_array()
        .expect("the contract lists its supported platforms")
        .iter()
        .find(|row| row["rust_target"] == triple)
        .cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A lock with two platforms, of which the second has one closure that is not qualified.
    fn lock() -> Value {
        let closure = |name: &str, qualified: bool| serde_json::json!({"qualified": qualified, "sha256": name, "manifest_path": format!("release/{name}.json")});
        serde_json::json!({
            "harnesses": {
                "opencode": {"version": "1"},
                "pi": {"version": "2", "also_qualified": [{"version": "1"}, {"version": "3"}]},
            },
            "platforms": {
                "a": {"closures": {}},
                "b": {"closures": {
                    "opencode": {"1": closure("o1", true)},
                    "pi": {"1": closure("p1", true), "2": closure("p2", true), "3": closure("p3", false)},
                }},
            },
        })
    }

    /// The order is the lock's and not that of the versions, and a closure that is not qualified stays out.
    #[test]
    fn a_platform_has_its_own_qualified_closures_in_the_locks_order() {
        let digests = |target| -> Vec<String> {
            let closures = qualified_closures(&lock(), target);
            closures.into_iter().map(|[_, digest, _]| digest).collect()
        };
        assert_eq!(digests("b"), ["o1", "p2", "p1"]);
        assert!(digests("a").is_empty());
        let [harness, _, manifest] = &qualified_closures(&lock(), "b")[1];
        assert_eq!([harness, manifest], ["pi", "release/p2.json"]);
    }

    #[test]
    #[should_panic(expected = "the lock has no qualified of pi 1 on b")]
    fn a_release_without_a_closure_stops_the_build() {
        let mut lock = lock();
        let pi = &mut lock["platforms"]["b"]["closures"]["pi"];
        pi.as_object_mut().unwrap().remove("1");
        qualified_closures(&lock, "b");
    }

    /// A lookup that takes the first row, or that compares the processor alone, fails on the targets beside the one.
    #[test]
    fn a_row_is_found_by_its_whole_rust_target() {
        let contract = release_file("host-release.json");
        let target = |triple| row_for(&contract, triple).map(|row| row["target"].clone());
        assert_eq!(
            target("x86_64-unknown-linux-gnu"),
            Some("linux-x64-gnu".into())
        );
        for other in [
            "x86_64-unknown-linux-musl",
            "x86_64-apple-darwin",
            "riscv64gc-unknown-linux-gnu",
        ] {
            assert_eq!(target(other), None, "{other}");
        }
    }
}
