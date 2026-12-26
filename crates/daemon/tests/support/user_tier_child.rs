//! A test of its own process for a daemon that reads the user's configuration tier, which the environment names.

use std::process::{Command, Output};

/// Runs the test `test` of this binary alone in a child whose user tier holds `config`, holds the child to one
/// passed test and returns its output. The child finds `marker` set, by which the test knows not to call this again.
pub fn run_with_user_tier(test: &str, marker: &str, config: &str) -> Output {
    let config_home = tempfile::tempdir().unwrap();
    let tier = config_home.path().join("eidnara");
    std::fs::create_dir(&tier).unwrap();
    std::fs::write(tier.join("eidnara.jsonc"), config).unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", test, "--nocapture"])
        .env("XDG_CONFIG_HOME", config_home.path())
        .env(marker, "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("1 passed"),
        "the child of {test} failed:\n{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}
