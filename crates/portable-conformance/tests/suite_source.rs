//! The name of the suite in a report: one digest over the source files that make a verdict, which the line of shell
//! on the page of `Report::suite` prints over the directories themselves.

#![cfg(unix)]
#![forbid(unsafe_code)]

use std::path::Path;
use std::process::Command;

use portable_conformance::{ScriptedProvider, run, suite_source};

/// The line of the page of `Report::suite`, run in the directory `crates`.
const LINE: &str = "(export LC_ALL=C; sha256sum $(find lease/src/ancestry.rs portable-contract/src portable-conformance/src -name '*.rs' | sort)) | sha256sum";

/// The first word that `LINE` prints, which `sha256sum` and `find` make from the files as they stand on disk.
fn printed() -> String {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let output = Command::new("sh")
        .args(["-c", LINE])
        .current_dir(crates)
        .output()
        .expect("the shell runs");
    assert!(output.status.success(), "the line failed: {output:?}");
    let text = String::from_utf8(output.stdout).expect("a line of text");
    let word = text.split_whitespace().next().expect("a digest");
    assert_eq!(word.len(), 64, "no digest: {text:?}");
    word.to_owned()
}

/// Rejects a list of source files that leaves out a file of the three places or holds other bytes than the file's, and a
/// digest in another order or another line form than the shell's: the expected value is the one that `find` and
/// `sha256sum` print over the directories.
#[test]
fn a_report_names_the_suite_by_the_digest_that_the_shell_line_prints() {
    let expected = printed();
    assert_eq!(suite_source(), expected);
    let report = run(&mut ScriptedProvider::new(), &[], "suite-source");
    assert_eq!(report.suite, expected);
    let written = serde_json::to_value(&report).expect("the report as JSON");
    assert_eq!(written["suite"], expected.as_str());
}
