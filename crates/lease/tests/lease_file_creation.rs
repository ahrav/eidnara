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

/// The child role under `strace` with `options`, and the record of its calls on each file.
fn traced(leases: &Path, options: &[&str]) -> (ExitStatus, String) {
    let calls = "trace=write,fsync,fdatasync,/^rename";
    let (status, record) = traced_calls(leases, calls, options);
    assert!(
        record.contains("write("),
        "the child under `strace`: {status:?}; `strace` needs leave to trace a child of its own"
    );
    (status, record)
}

/// The child role under `strace` with `options`, and the record of the calls that `calls` names.
fn traced_calls(leases: &Path, calls: &str, options: &[&str]) -> (ExitStatus, String) {
    let record = leases.with_extension("strace");
    let status = Command::new("strace")
        .args(["-f", "-y", "-qq", "-e", "signal=none", "-e", calls])
        .args(options)
        .arg("-o")
        .arg(&record)
        .arg(std::env::current_exe().expect("this binary"))
        // One thread, so `strace` writes no call in two lines.
        .args(["--ignored", "--exact", "--test-threads=1", CHILD_ROLE])
        .env(LEASES_ENV, leases)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("the test needs `strace` on the PATH");
    let record = std::fs::read_to_string(&record).unwrap_or_default();
    (status, record)
}

/// A lease directory that no process has made yet, at its resolved path, as `strace -y` prints it.
fn leases_in(scratch: &tempfile::TempDir) -> PathBuf {
    let scratch = std::fs::canonicalize(scratch.path()).expect("the scratch path resolves");
    scratch.join("leases")
}

/// The holder of the lease file may remove the temporary file of a creation that lost its race, and the rename of
/// that creation then finds no file. An acquisition that takes this for an error fails a first open once.
#[test]
fn a_creation_whose_temporary_file_is_gone_tries_again() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let once = "inject=/^rename:error=ENOENT:when=1";
    let leases = leases_in(&scratch);
    let (status, record) = traced(&leases, &["-e", once]);
    let store = FileLeaseStore::new(&leases).expect("an absolute root");
    let published = format!("\"{}\"", store.lease_path(&key()).display());
    let renames: Vec<_> = (record.lines())
        .filter(|call| call.contains(&published))
        .collect();
    assert!(
        renames.len() == 2 && renames[0].contains("ENOENT") && renames[1].ends_with(" = 0"),
        "the first rename is not the one refused:\n{record}"
    );
    assert!(status.success(), "the child: {status:?}\n{record}");
}

/// A creation whose file cannot be synced publishes no name.
#[test]
fn a_failed_sync_of_the_temporary_file_leaves_no_lease_file() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let leases = leases_in(&scratch);
    let (status, record) = traced(&leases, &["-e", "inject=fsync:error=EIO:when=1"]);
    assert!(!status.success(), "the child acquired a lease:\n{record}");
    let failed = record.lines().find(|call| call.contains("EIO"));
    assert!(
        failed.is_some_and(|call| call.contains(".lease.")),
        "{record}"
    );
    let left = std::fs::read_dir(&leases).expect("the lease directory");
    assert_eq!(left.count(), 0, "{record}");
}

/// A creation whose directory cannot be synced says so, and the file that stands by then serves the next one.
#[test]
fn a_failed_sync_of_the_directory_fails_the_acquisition_and_leaves_the_file_to_the_next() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let leases = leases_in(&scratch);
    let (status, record) = traced(&leases, &["-e", "inject=fsync:error=EIO:when=2"]);
    assert!(!status.success(), "the child acquired a lease:\n{record}");
    let failed = record.lines().find(|call| call.contains("EIO"));
    assert!(
        failed.is_some_and(|call| call.contains(&format!("<{}>", leases.display()))),
        "{record}"
    );
    let store = FileLeaseStore::new(&leases).expect("an absolute root");
    let lease = std::fs::read(store.lease_path(&key())).expect("the published file");
    assert_eq!(lease, b"00000000000000000000");
    let next = store.acquire(&key()).expect("the next acquisition");
    assert_eq!(next.epoch(), 1);
}

/// A lease directory whose open fails for another reason than a denied permission, as in a process that has run out
/// of descriptors, is not synced either, and the acquisition says so as it does for a sync that fails. A creation
/// that skips the sync behind every failed open returns a lease whose name no sync made last.
#[test]
fn a_directory_whose_open_fails_for_another_reason_than_permission_fails_the_acquisition() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let leases = leases_in(&scratch);
    let directory = leases.to_str().expect("UTF-8");
    // `-P` holds the record and the fault to the calls that name the directory itself, and its open for the sync
    // is the first of them. The file that stands by then shows that the open refused came behind the rename.
    let fails = ["-P", directory, "-e", "inject=openat:error=EMFILE:when=1"];
    let (status, record) = traced_calls(&leases, "trace=openat", &fails);
    let refused: Vec<_> = record
        .lines()
        .filter(|call| call.contains("EMFILE"))
        .collect();
    assert!(
        refused.len() == 1 && refused[0].contains(&format!("\"{directory}\"")),
        "the fault reached no open of the directory; `strace` needs leave to trace a child of its own:\n{record}"
    );
    assert!(!status.success(), "the child acquired a lease:\n{record}");
    let store = FileLeaseStore::new(&leases).expect("an absolute root");
    let lease = std::fs::read(store.lease_path(&key())).expect("the published file");
    assert_eq!(lease, b"00000000000000000000");
    let next = store.acquire(&key()).expect("the next acquisition");
    assert_eq!(next.epoch(), 1);
}

#[test]
fn a_fresh_lease_file_is_synced_before_its_rename_and_its_directory_after_it() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let leases = leases_in(&scratch);
    let (status, record) = traced(&leases, &[]);
    assert!(status.success(), "the child: {status:?}\n{record}");

    let lines: Vec<&str> = record.lines().collect();
    let published = FileLeaseStore::new(&leases)
        .expect("an absolute root")
        .lease_path(&key());
    let renamed = lines
        .iter()
        .position(|line| {
            line.contains("rename")
                && line.contains(&format!("\"{}\"", published.display()))
                && line.ends_with(" = 0")
        })
        .unwrap_or_else(|| panic!("no rename names the lease file:\n{record}"));
    let temporary = lines[renamed].split('"').nth(1).expect("the renamed path");
    let calls_on = |path: &str, call: &str, result: &str| -> Vec<usize> {
        (lines.iter().enumerate())
            .filter(|(_, line)| line.contains(call) && line.contains(&format!("<{path}>")))
            .filter(|(_, line)| line.ends_with(result))
            .map(|(at, _)| at)
            .collect()
    };

    let bytes = format!(", {0}) = {0}", b"00000000000000000000".len());
    let written = calls_on(temporary, "write(", "");
    let synced = calls_on(temporary, "sync(", " = 0");
    assert!(
        written.last() < synced.last() && synced.last() < Some(&renamed),
        "the epoch is not synced under its temporary name ahead of the rename:\n{record}"
    );
    let whole = |at: &usize| lines[*at].ends_with(&bytes);
    assert!(
        written.iter().any(whole),
        "no write of the epoch:\n{record}"
    );
    let directory = calls_on(leases.to_str().expect("UTF-8"), "sync(", " = 0");
    assert!(
        directory.last() > Some(&renamed),
        "no sync of the lease directory follows the rename:\n{record}"
    );
}
