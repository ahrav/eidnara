//! The environment of a cargo that a test starts to build one of the workspace's programs, and such a build of an example.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// `command` without the variables that cargo and nextest give a test about its own package. The build script of `ring`
/// runs again wherever one of them differs from the last build's. A build that sees them compiles `ring` and everything
/// above it, the daemon among it, and so does the next build from a shell, which does not see them.
pub fn without_the_tests_package(mut command: Command) -> Command {
    for (name, _) in std::env::vars_os() {
        let of_the_package = name.to_str().is_some_and(|name| {
            name == "OUT_DIR"
                || name.starts_with("CARGO_PKG_")
                || name.starts_with("CARGO_MANIFEST_")
        });
        if of_the_package {
            command.env_remove(name);
        }
    }
    command
}

/// The example `name` of the packages, and with the features, that `selected` gives cargo. The conformance crate's tests
/// include this file and leave the function unused.
#[allow(dead_code)]
pub fn example_of(selected: &[&str], name: &str) -> PathBuf {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    example_in(&root, selected, name)
}

/// As [`example_of`], from the workspace at `root`.
#[allow(dead_code)]
pub fn example_in(root: &Path, selected: &[&str], name: &str) -> PathBuf {
    let output = without_the_tests_package(Command::new(env!("CARGO")))
        .args(["build", "--locked"])
        .args(selected)
        .args(["--example", name, "--message-format=json"])
        .current_dir(root)
        .output()
        .expect("cargo runs");
    assert!(output.status.success(), "{output:?}");
    let printed = String::from_utf8(output.stdout).expect("UTF-8 messages");
    (printed.lines())
        .filter_map(|line| serde_json::from_str::<Value>(line).ok())
        .find(|message| {
            message["reason"] == "compiler-artifact" && message["target"]["name"] == name
        })
        .and_then(|message| message["executable"].as_str().map(PathBuf::from))
        .expect("cargo names the example's executable")
}
