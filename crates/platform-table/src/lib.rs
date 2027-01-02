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
