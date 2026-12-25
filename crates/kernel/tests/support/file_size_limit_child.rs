//! A child process for a test that lowers the file-size limit. The daemon's tests include this file too.

const CHILD: &str = "EIDNARA_FILE_SIZE_LIMIT_CHILD";

/// Whether this process is the child of the test `name`. Elsewhere it runs that test alone in a child that ignores
/// `SIGXFSZ`, as `eidnara-host` does, and holds the child to a pass: a file-size limit and the signal's disposition are
/// a process's own, so a test that lowers the limit lowers it in its child, or in a daemon the child starts, alone.
pub fn in_a_child_that_ignores_sigxfsz(name: &str) -> bool {
    if std::env::var_os(CHILD).is_some() {
        return true;
    }
    let output = std::process::Command::new("sh")
        .args(["-c", "trap '' XFSZ; exec \"$@\"", "sh"])
        .arg(std::env::current_exe().unwrap())
        .args(["--exact", name, "--nocapture"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && said.contains("1 passed"),
        "{said}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    false
}
