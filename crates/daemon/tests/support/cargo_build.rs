//! The environment of a cargo that a test starts to build one of the workspace's programs.

use std::process::Command;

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
