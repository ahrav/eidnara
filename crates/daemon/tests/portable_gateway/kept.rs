//! What a joint lane of the conformance suite leaves behind its run: its result as JSON beside the test's target files,
//! under a name of the lane's own, and the host revision that the result names.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Serialize;

/// The revision of the host that ran a lane: the lane's name and the commit of this checkout, marked where the work tree
/// holds a change, since the host of these lanes is this crate's tests as the checkout has them. Where git reads no
/// checkout here, as in a source archive, it is the lane's name alone.
pub fn host_revision(lane: &str) -> String {
    let git = |words: &[&str]| {
        let ran = Command::new("git")
            .arg("-C")
            .arg(env!("CARGO_MANIFEST_DIR"))
            .args(words)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .output()
            .ok()?;
        (ran.status.success()).then(|| String::from_utf8_lossy(&ran.stdout).trim().to_owned())
    };
    match (git(&["rev-parse", "HEAD"]), git(&["status", "--porcelain"])) {
        (Some(commit), Some(changes)) if changes.is_empty() => format!("{lane} at {commit}"),
        (Some(commit), _) => format!("{lane} at {commit} with changes"),
        (None, _) => lane.to_owned(),
    }
}

/// Writes `result`, a run's report or a lane's own joint record, as JSON under `name` beside the test's target files and
/// returns the path, which a failed check prints behind the report's own line.
pub fn keep(result: &impl Serialize, name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let text = serde_json::to_string_pretty(result).expect("the result encodes");
    std::fs::write(&path, text).expect("the result is written");
    path
}
