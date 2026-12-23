//! The file calls of a fresh lease file's creation, in their order. A power cut keeps a name whose directory entry
//! reached the disk and takes bytes that no sync put there, so the epoch is synced under the temporary name, the
//! rename publishes it, and the sync of the lease directory follows. A sync behind the rename alone, or none, leaves
//! a moment at which a cut keeps the published name with no bytes.
//!
//! The tests need `strace` on the `PATH` and leave to trace a child of their own; they fail and say so without them.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};

use lease::{FileLeaseStore, LeaseKey};

const LEASES_ENV: &str = "EIDNARA_TEST_LEASE_CREATION_DIR";
const CHILD_ROLE: &str = "a_process_acquires_a_fresh_lease";

fn key() -> LeaseKey {
    LeaseKey::new("test-module", "sqlite", "creation")
}

#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_acquires_a_fresh_lease() {
    let leases = PathBuf::from(std::env::var_os(LEASES_ENV).expect("the lease directory"));
    let store = FileLeaseStore::new(leases).expect("an absolute root");
    let lease = store.acquire(&key()).expect("a fresh lease");
    assert_eq!(lease.epoch(), 1);
}

/// The child role under `strace` with `options`.
fn traced(leases: &Path, options: &[&str]) -> ExitStatus {
    Command::new("strace")
        .args(["-f", "-qq", "-e", "signal=none"])
        .args(options)
        .arg(std::env::current_exe().expect("this binary"))
        .args(["--ignored", "--exact", CHILD_ROLE])
        .env(LEASES_ENV, leases)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("the test needs `strace` on the PATH")
}

/// The holder of the lease file may remove the temporary file of a creation that lost its race, and the rename of
/// that creation then finds no file. An acquisition that takes this for an error fails a first open once.
#[test]
fn a_creation_whose_temporary_file_is_gone_tries_again() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let once = "inject=/^rename:error=ENOENT:when=1";
    let status = traced(
        &scratch.path().join("leases"),
        &["-o", "/dev/null", "-e", "trace=/^rename", "-e", once],
    );
    assert!(status.success(), "the child under `strace`: {status:?}");
}

#[test]
fn a_fresh_lease_file_is_synced_before_its_rename_and_its_directory_after_it() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    // `strace -y` prints a descriptor's resolved path.
    let scratch = std::fs::canonicalize(scratch.path()).expect("the scratch path resolves");
    let leases = scratch.join("leases");
    let calls = scratch.join("calls.strace");
    let record = calls.to_str().expect("UTF-8");
    let trace = "trace=write,fsync,fdatasync,/^rename";
    let status = traced(&leases, &["-y", "-e", trace, "-o", record]);
    assert!(status.success(), "the child under `strace`: {status:?}");

    let record = std::fs::read_to_string(&calls).expect("the record of the child's calls");
    let lines: Vec<&str> = record.lines().collect();
    let published = FileLeaseStore::new(&leases)
        .expect("an absolute root")
        .lease_path(&key());
    let renamed = lines
        .iter()
        .position(|line| {
            line.contains("rename") && line.contains(&format!("\"{}\"", published.display()))
        })
        .unwrap_or_else(|| panic!("no rename names the lease file:\n{record}"));
    let temporary = lines[renamed].split('"').nth(1).expect("the renamed path");
    let calls_on = |path: &str, call: &str| -> Vec<usize> {
        (lines.iter().enumerate())
            .filter(|(_, line)| line.contains(call) && line.contains(&format!("<{path}>")))
            .map(|(at, _)| at)
            .collect()
    };

    let written = calls_on(temporary, "write(");
    let synced = calls_on(temporary, "sync(");
    assert!(
        written.last() < synced.last() && synced.last() < Some(&renamed),
        "the epoch is not synced under its temporary name ahead of the rename:\n{record}"
    );
    assert!(!written.is_empty(), "the record holds no write:\n{record}");
    let directory = calls_on(leases.to_str().expect("UTF-8"), "sync(");
    assert!(
        directory.last() > Some(&renamed),
        "no sync of the lease directory follows the rename:\n{record}"
    );
}
