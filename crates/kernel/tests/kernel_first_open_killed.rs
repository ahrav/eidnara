//! The kernel store's first open, ended at each of its sync calls, and the opens that follow.
//!
//! A first open makes the database in two transactions under a rollback journal, the schema and then the switch
//! to the write-ahead log. A process that ends inside either leaves `kernel.sqlite` with this store's application
//! id beside a journal that a writer has to roll back, and the store holds no commit yet.
//!
//! The tests end a child role of this binary at its N-th sync call, for each N the open reaches, with `strace`'s
//! injection of SIGKILL, and open the root again. The kill takes no byte: every byte the child wrote stands, as behind
//! a crash of the process. One test kills nothing: it fails the sync of each directory that holds a name the open makes.
//!
//! The tests need `strace` 4.16 or later on the `PATH`, with leave to trace a child of its own; where it is missing
//! they fail and say so.

#![cfg(target_os = "linux")]
#![forbid(unsafe_code)]

use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::Command;

use kernel::schema::kernel_schema_digest;
use kernel::{CommitIntent, KernelError, KernelStore, kernel_baseline_digest};
use rusqlite::{Connection, OpenFlags};

const ROOT_ENV: &str = "EIDNARA_TEST_KERNEL_FIRST_OPEN_ROOT";
const CHILD_ROLE: &str = "a_process_opens_a_root_and_ends";

/// The child role: one open of the root, on this thread.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_opens_a_root_and_ends() {
    let root = PathBuf::from(std::env::var_os(ROOT_ENV).expect("the store's root"));
    drop(KernelStore::open(&root).expect("the open"));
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

/// Opens the root in a child role that `strace` ends at its N-th sync call, N being `sync`. Answers `None` for a child
/// that was ended there, and the count of sync calls for one that made fewer and ended by itself.
///
/// `strace` counts the N-th call of each system call and of each thread. A caller that cuts at each N holds the count
/// to the cuts it made, so a sync of another call or thread, which it would pass over, fails the test. A child that
/// a signal ended is held to its trace: it began `sync` sync calls, so no other kill counts as the cut.
fn open_cut_at(root: &Path, sync: usize) -> Option<usize> {
    let trace = root.with_extension("trace");
    let output = Command::new("strace")
        .args(["-f", "-qq", "-e", "signal=none", "-o"])
        .arg(&trace)
        .args(["-e", "trace=fsync,fdatasync", "-e"])
        .arg(format!("inject=fsync,fdatasync:signal=SIGKILL:when={sync}"))
        .arg(std::env::current_exe().expect("this binary"))
        .args(["--ignored", "--exact", CHILD_ROLE])
        .env(ROOT_ENV, root)
        .output()
        .expect("the test needs `strace` on the PATH");
    let trace = std::fs::read_to_string(&trace).expect("the trace");
    let syncs = trace.lines().filter(|line| line.contains("sync(")).count();
    if output.status.success() {
        return Some(syncs);
    }
    assert_eq!(
        output.status.signal(),
        Some(9),
        "the child role under `strace`, which needs leave to trace a child of its own: {output:?}"
    );
    assert_eq!(
        syncs, sync,
        "the child was ended elsewhere than at sync {sync}:\n{trace}"
    );
    None
}

/// The database's size in pages before the transaction, from the header of a journal with SQLite's magic beside a main
/// file that holds pages; `None` where the cut left no such pair.
fn pages_before_the_cut_transaction(root: &Path) -> Option<u32> {
    let main = std::fs::metadata(root.join("kernel.sqlite")).ok()?;
    let journal = std::fs::read(root.join("kernel.sqlite-journal")).ok()?;
    let magic = [0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7];
    let pages = journal.get(16..20)?.try_into().ok()?;
    (main.len() > 0 && journal.starts_with(&magic)).then(|| u32::from_be_bytes(pages))
}

fn assert_both_transactions_were_cut(cut_from: &[u32]) {
    assert!(
        cut_from.contains(&0) && cut_from.iter().any(|pages| *pages > 0),
        "no cut fell inside the schema's transaction, or none inside the switch's: {cut_from:?}"
    );
}

#[test]
fn a_root_whose_first_open_was_killed_at_a_sync_opens_again() {
    let (mut made, mut cut_from, mut refused) = (0, Vec::new(), Vec::new());
    for sync in 1.. {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        let root = scratch.path().join("kernel");
        if let Some(syncs) = open_cut_at(&root, sync) {
            made = syncs;
            assert_eq!(syncs, sync - 1, "the first open's syncs, and the cuts made");
            break;
        }
        cut_from.extend(pages_before_the_cut_transaction(&root));
        if let Err(error) = holds_a_commit_across_an_open(&root) {
            refused.push((sync, error));
        }
    }
    assert_both_transactions_were_cut(&cut_from);
    assert!(
        refused.is_empty(),
        "the first open made {made} syncs; behind a kill at these the root was refused: {refused:?}"
    );
}

/// A first open whose sync of a holder fails is refused with nothing made below the name that sync is to keep: a sync
/// behind the first entry there, and an error of it that is dropped, each fail here. The holders are those of the root
/// and of the two directories above it, which the open makes too, all under a relative path; that of a root which the
/// process stands in; and that of a root whose path ends in dots.
#[test]
fn a_first_open_whose_sync_of_a_holder_fails_makes_nothing_below_the_name() {
    for (stands_in, root, holder, name) in [
        ("", "made/twice/kernel", "", "made"),
        ("", "made/twice/kernel", "made", "made/twice"),
        ("", "made/twice/kernel", "made/twice", "made/twice/kernel"),
        ("stands", ".", "", "stands"),
        ("stands/below", "..", "", "stands"),
    ] {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        // `strace` matches a directory that does not stand yet by its path alone, which must hold no link.
        let base = scratch.path().canonicalize().expect("its path");
        let at = |path: &str| base.join(path);
        std::fs::create_dir_all(at(stands_in)).expect("the working directory");
        let entries = || std::fs::read_dir(at(name)).map_or(0, Iterator::count);
        let before = entries();
        let output = Command::new("strace")
            .args(["-f", "-qq", "-e", "signal=none", "-P"])
            .arg(at(holder).components().as_path())
            .args(["-e", "trace=fsync", "-e", "inject=fsync:error=EIO"])
            .arg(std::env::current_exe().expect("this binary"))
            .args(["--ignored", "--exact", CHILD_ROLE])
            .env(ROOT_ENV, root)
            .env_remove("RUST_TEST_NOCAPTURE")
            .current_dir(at(stands_in))
            .output()
            .expect("the test needs `strace` on the PATH");
        let trace = String::from_utf8_lossy(&output.stderr);
        let said = String::from_utf8_lossy(&output.stdout);
        assert_eq!(trace.matches("(INJECTED)").count(), 1, "{name}: {trace}");
        let refused = format!("the open: {:?}", KernelError::Io);
        assert!(said.contains(&refused), "{name}: {said}");
        assert_eq!(entries(), before, "entries below {name}, which is unsynced");
    }
}

/// The main file and the journal below `root`, each by its bytes where it stands.
fn main_file_and_journal(root: &Path) -> [Option<Vec<u8>>; 2] {
    ["kernel.sqlite", "kernel.sqlite-journal"].map(|name| std::fs::read(root.join(name)).ok())
}

/// Whether `behind` is `family` in the middle of its journal's rollback: the journal stands as it stood, and the main
/// file is what the rollback writes and no longer what it was. Behind the schema's journal, which holds no record, that
/// is a main file of no page; behind the switch's it is the same pages with page 1 as the journal's record holds it.
fn is_inside_the_rollback(family: &[Option<Vec<u8>>; 2], behind: &[Option<Vec<u8>>; 2]) -> bool {
    let ([Some(main), Some(journal)], [Some(main_behind), Some(journal_behind)]) = (family, behind)
    else {
        return false;
    };
    let rolled_back = match journal.get(516..4612) {
        None => main_behind.is_empty(),
        Some(page) => {
            main_behind.len() == main.len()
                && main_behind.get(..4096) == Some(page)
                && main_behind.get(4096..) == main.get(4096..)
        }
    };
    journal_behind == journal && main_behind != main && rolled_back
}

/// The open that recovers a cut first open is itself ended at each of its sync calls, those of the rollback among them.
/// The rollback writes the main file, syncs it and removes the journal, so a cut at that sync leaves the journal as it
/// stood beside the main file rolled back. Where the rollback changes a byte, the sweep can tell that state: behind
/// the schema's journal, and behind the switch's where the first cut fell behind the write of page 1. It holds one
/// such cut for each of the two journals.
#[test]
fn a_root_whose_recovering_open_was_killed_at_a_sync_opens_again() {
    let (mut cut_from, mut rolled_back, mut refused) = (Vec::new(), Vec::new(), Vec::new());
    'first: for first in 1.. {
        for second in 1.. {
            let scratch = tempfile::tempdir().expect("a scratch directory");
            let root = scratch.path().join("kernel");
            if open_cut_at(&root, first).is_some() {
                break 'first;
            }
            let Some(pages) = pages_before_the_cut_transaction(&root) else {
                break;
            };
            cut_from.push(pages);
            let family = main_file_and_journal(&root);
            if let Some(syncs) = open_cut_at(&root, second) {
                assert_eq!(syncs, second - 1, "the recovery's syncs, and the cuts made");
                break;
            }
            if is_inside_the_rollback(&family, &main_file_and_journal(&root)) {
                rolled_back.push(pages);
            }
            if let Err(error) = holds_a_commit_across_an_open(&root) {
                refused.push((first, second, error));
            }
        }
    }
    assert_both_transactions_were_cut(&cut_from);
    assert!(
        rolled_back.contains(&0) && rolled_back.iter().any(|pages| *pages > 0),
        "no cut fell inside the rollback of the schema's journal, or none inside the switch's: {rolled_back:?}; \
         refused: {refused:?}"
    );
    assert!(
        refused.is_empty(),
        "behind a kill at these syncs of the first open and of the second the root was refused: {refused:?}"
    );
}
