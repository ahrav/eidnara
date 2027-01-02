//! The store's reports: lines on standard error that no caller fails on.

/// Writes one line to standard error from the arguments `eprintln!` takes, and drops a line whose write fails.
/// `eprintln!` panics there, which leaves the work behind the report undone. The caller waits where standard error
/// does.
macro_rules! reportln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}
pub(crate) use reportln;

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use std::process::{Command, Output, Stdio};

    /// Set in the environment of the child process the test starts from its own binary.
    const CHILD: &str = "EIDNARA_TEST_STORE_REPORT_CHILD";

    /// The store's claims reader reads a cell that is no text as no claims with one line, and so it does with one that
    /// does not decode, whose words the line leaves out. The read holds where standard error refuses the line, as a log on
    /// a full volume does.
    #[test]
    fn a_refused_line_does_not_fail_the_store_call_that_reports_it() {
        if std::env::var_os(CHILD).is_some() {
            assert!(crate::claims_from_cell(None).is_empty());
            assert!(crate::claims_from_cell(Some(r#"["amber lantern"]"#)).is_empty());
            return;
        }
        let child = |stderr: Stdio| -> Output {
            Command::new(std::env::current_exe().unwrap())
                .args([
                    "--nocapture",
                    "--exact",
                    "report::tests::a_refused_line_does_not_fail_the_store_call_that_reports_it",
                ])
                .env(CHILD, "1")
                .stderr(stderr)
                .output()
                .unwrap()
        };
        let taken = child(Stdio::piped());
        assert!(taken.status.success(), "{taken:?}");
        assert_eq!(
            String::from_utf8(taken.stderr).unwrap(),
            "memory-store: history_segment claims unreadable, read as none: not a text cell\n\
             memory-store: history_segment claims unreadable, read as none: a stored Claim does not decode: \
             Data error at line 1 column 16\n"
        );
        let full = std::fs::OpenOptions::new().write(true).open("/dev/full");
        let refused = child(full.unwrap().into());
        assert!(refused.status.success(), "{refused:?}");
    }
}
