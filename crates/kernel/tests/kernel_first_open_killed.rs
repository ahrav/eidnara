//! The kernel store's first open, ended at each of its sync calls, and the opens that follow.
//!
//! A first open makes the database in two transactions under a rollback journal, the schema and then the switch
//! to the write-ahead log. A process that ends inside either leaves `kernel.sqlite` with this store's application
//! id beside a journal that a writer has to roll back, and the store holds no commit yet.
//!
//! The test ends a child role of this binary at its N-th sync call, for each N the first open reaches, with
//! `strace`'s injection of SIGKILL, and opens the root again. The kill takes no byte: every byte the child wrote
//! stands, as behind a crash of the process.
//!
//! The test needs `strace` 4.16 or later on the `PATH`, with leave to trace a child of its own; where it is missing
//! the test fails and says so.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use kernel::schema::kernel_schema_digest;
use kernel::{CommitIntent, KernelStore, kernel_baseline_digest};
use rusqlite::{Connection, OpenFlags};

const ROOT_ENV: &str = "EIDNARA_TEST_KERNEL_FIRST_OPEN_ROOT";
const CHILD_ROLE: &str = "a_process_opens_a_fresh_root_and_ends";

/// The child role: one first open of the root, on this thread.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_opens_a_fresh_root_and_ends() {
    let root = PathBuf::from(std::env::var_os(ROOT_ENV).expect("the store's root"));
    drop(KernelStore::open(&root).expect("the first open"));
}

/// Opens the root behind the cut, takes one commit, and opens it a third time. Answers what the store fails to do
/// on the way: open, hold this build's schema, take the commit, or still hold that commit alone.
fn holds_a_commit_across_an_open(root: &Path) -> Result<(), String> {
    let intent = CommitIntent {
        producer: "kernel-first-open-test".to_owned(),
        operation_key: "behind-the-cut".to_owned(),
        request_digest: "a".repeat(64),
        actor: "test".to_owned(),
        cause: "proof".to_owned(),
    };
    let store = KernelStore::open(root).map_err(|error| error.to_string())?;
    let receipt = store
        .commit(intent, |_| Ok(String::new()))
        .map_err(|error| format!("the commit: {error}"))?;
    drop(store);

    let _third = KernelStore::open(root).map_err(|error| format!("the third open: {error}"))?;
    let family =
        Connection::open_with_flags(root.join("kernel.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
            .expect("a read-only connection");
    let digest = kernel_schema_digest(&family).expect("the schema's digest");
    let commits: Vec<i64> = family
        .prepare("SELECT commit_seq FROM commit_log")
        .and_then(|mut rows| rows.query_map([], |row| row.get(0))?.collect())
        .expect("the commit log");
    if digest != kernel_baseline_digest().expect("this build's digest") {
        return Err(format!("the schema's digest is {digest}"));
    }
    if commits != [receipt.commit_seq] {
        return Err(format!(
            "took commit {}, holds {commits:?}",
            receipt.commit_seq
        ));
    }
    Ok(())
}

/// The database's size in pages before the transaction, from the header of a journal with SQLite's magic beside a main
/// file that holds pages; `None` where the cut left no such pair.
fn pages_before_the_cut_transaction(root: &Path) -> Option<u32> {
    let main = std::fs::metadata(root.join("kernel.sqlite")).ok()?;
    let journal = std::fs::read(root.join("kernel.sqlite-journal")).ok()?;
    let magic = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];
    (main.len() > 0 && journal.starts_with(&magic))
        .then(|| u32::from_be_bytes(journal[16..20].try_into().expect("four bytes")))
}

#[test]
fn a_root_whose_first_open_was_killed_at_a_sync_opens_again() {
    let (mut killed, mut cut_from, mut refused) = (0, Vec::new(), Vec::new());
    for sync in 1.. {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let root = scratch.path().join("kernel");
        let status = Command::new("strace")
            .args(["-f", "-qq", "-o", "/dev/null", "-e", "signal=none"])
            .args(["-e", "trace=fsync,fdatasync", "-e"])
            .arg(format!("inject=fsync,fdatasync:signal=SIGKILL:when={sync}"))
            .arg(std::env::current_exe().expect("this binary"))
            .args(["--ignored", "--exact", CHILD_ROLE])
            .env(ROOT_ENV, &root)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .expect("the test needs `strace` on the PATH");
        if status.success() {
            // The first open made fewer syncs than `sync`, and the child ended by itself.
            break;
        }
        assert_eq!(
            status.signal(),
            Some(9),
            "the child role under `strace`: {status:?}; `strace` needs leave to trace a child of its own"
        );
        killed = sync;
        cut_from.extend(pages_before_the_cut_transaction(&root));
        if let Err(error) = holds_a_commit_across_an_open(&root) {
            refused.push((sync, error));
        }
    }
    assert!(
        cut_from.contains(&0) && cut_from.iter().any(|pages| *pages > 0),
        "no cut fell inside the schema's transaction, or none inside the switch's: {cut_from:?}"
    );
    assert!(
        refused.is_empty(),
        "the first open made {killed} syncs; behind a kill at these the root was refused: {refused:?}"
    );
}
