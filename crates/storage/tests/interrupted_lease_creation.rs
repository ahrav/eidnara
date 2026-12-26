//! A store's first open that ends between the sync of its lease file's temporary name and the rename. The synced
//! temporary file stays in the directory, and a caller that removes the family needs the directory to hold the
//! lease sidecar alone. A removal that leaves the temporary file keeps `verify_sqlite_family_removed` refusing the
//! directory for good. Other cases fail a call of an open or a removal with an injected error and kill nothing.
//!
//! The test needs `strace` on the `PATH` and leave to trace a child of its own; it fails and says so without them.

#![cfg(all(target_os = "linux", feature = "sqlite"))]
#![forbid(unsafe_code)]

use std::os::unix::process::ExitStatusExt as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use storage::{
    Isolation, StorageBackend, StorageDescriptor, delete_sqlite_family, open_sqlite,
    verify_sqlite_family_removed,
};

const DATABASE_ENV: &str = "EIDNARA_TEST_INTERRUPTED_LEASE_DATABASE";
const OPENS: &str = "a_process_opens_a_fresh_store";
const REMOVES: &str = "a_process_removes_a_family";

fn descriptor(database: &Path) -> StorageDescriptor {
    StorageDescriptor {
        module_id: "test-module".into(),
        storage_namespace: "main".into(),
        isolation: Isolation::Module,
        backend: StorageBackend::Sqlite {
            path: database.to_string_lossy().into_owned(),
        },
    }
}

#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_opens_a_fresh_store() {
    let database = PathBuf::from(std::env::var_os(DATABASE_ENV).expect("the database"));
    drop(open_sqlite(&descriptor(&database), "").expect("the first open"));
}

#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_removes_a_family() {
    let database = PathBuf::from(std::env::var_os(DATABASE_ENV).expect("the database"));
    delete_sqlite_family(&descriptor(&database)).expect("the removal");
}

/// The child role `role` over `database` under `strace` with `options`: how it ended and what it said, and the record of
/// its calls.
fn traced(role: &str, database: &Path, options: &[&str]) -> (Output, String) {
    let calls = tempfile::NamedTempFile::new().expect("a file for the record");
    let output = Command::new("strace")
        .args(["-f", "-qq", "-e", "signal=none", "-o"])
        .arg(calls.path())
        .args(options)
        .arg(std::env::current_exe().expect("this binary"))
        .args(["--ignored", "--exact", role])
        .env(DATABASE_ENV, database)
        .env_remove("RUST_TEST_NOCAPTURE")
        .output()
        .expect("the test needs `strace` on the PATH");
    (
        output,
        std::fs::read_to_string(calls.path()).unwrap_or_default(),
    )
}

/// Kills a first open of `database` at its first rename, which is the lease file's, and returns the file it left.
fn interrupt_the_first_open(database: &Path) -> PathBuf {
    let root = database.parent().expect("the store's directory");
    let entries = || -> Vec<PathBuf> {
        (std::fs::read_dir(root).into_iter().flatten())
            .map(|entry| entry.expect("a directory entry").path())
            .collect()
    };
    let before = entries();
    let kill = ["-e", "trace=/^rename", "-e", "inject=/^rename:signal=KILL"];
    let (Output { status, .. }, _) = traced(OPENS, database, &kill);
    assert_eq!(
        status.signal(),
        Some(9),
        "the child: {status:?}; `strace` needs leave to trace a child of its own"
    );
    let mut left = entries();
    left.retain(|path| !before.contains(path));
    assert_eq!(left.len(), 1, "a kill at the rename leaves: {left:?}");
    let left = left.remove(0);
    assert_eq!(
        std::fs::read(&left).expect("the file left"),
        b"00000000000000000000"
    );
    assert!(left.extension().is_none_or(|end| end != "lease"));
    left
}

/// A first open whose sync of a holder fails is refused with nothing made below the name that sync is to keep, and its
/// error names the holder: a sync behind the first entry there, and an error of it that is dropped, each fail here. The
/// holders are those of the store's directory and of the two above it, which the open makes too, and that of a store's
/// directory whose path ends in dots, which stands.
#[test]
fn a_first_open_whose_sync_of_a_holder_fails_makes_nothing_below_the_name() {
    for (stands, directory, holder, name) in [
        ("", "made/twice/module", "", "made"),
        ("", "made/twice/module", "made", "made/twice"),
        ("", "made/twice/module", "made/twice", "made/twice/module"),
        ("stands/below", "stands/below/..", "", "stands"),
    ] {
        let scratch = tempfile::tempdir().expect("a scratch directory");
        // `strace` matches a directory that does not stand yet by its path alone, which must hold no link.
        let base = scratch.path().canonicalize().expect("its path");
        let at = |path: &str| base.join(path);
        std::fs::create_dir_all(at(stands)).expect("the directory that stands");
        let entries = || std::fs::read_dir(at(name)).map_or(0, Iterator::count);
        let before = entries();
        let holder = at(holder).components().as_path().to_owned();
        let holder = holder.to_str().expect("UTF-8");
        let fault = ["-P", holder, "-e", "inject=fsync:error=EIO"];
        let (output, calls) = traced(OPENS, &at(directory).join("store.db"), &fault);
        assert_eq!(calls.matches("(INJECTED)").count(), 1, "{name}: {calls}");
        let said = String::from_utf8_lossy(&output.stdout);
        for refused in ["the first open: Io(", &format!("sync of {holder}, ")] {
            assert!(said.contains(refused), "{name}: {said}");
        }
        assert_eq!(entries(), before, "entries below {name}, which is unsynced");
    }
}

/// A lease file that a cut left empty is recovered in place. An open that ends at any of its writes to that file must
/// leave it to the next one, empty or whole: bytes that hold no epoch are refused for good.
#[test]
fn an_open_killed_while_it_recovers_an_empty_lease_file_leaves_it_to_the_next() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let database = scratch.path().join("store.db");
    let first = open_sqlite(&descriptor(&database), "").expect("the first open");
    let mut epoch = first.epoch();
    drop(first);
    let lease = (std::fs::read_dir(scratch.path()).expect("the store's directory"))
        .map(|entry| entry.expect("a directory entry").path())
        .find(|path| path.extension().is_some_and(|end| end == "lease"))
        .expect("the lease file");
    let file = lease.to_str().expect("UTF-8");

    for write in 1..=2 {
        std::fs::write(&lease, b"").expect("an empty lease file");
        let kill = format!("inject=write:signal=KILL:when={write}");
        let (Output { status, .. }, _) = traced(OPENS, &database, &["-P", file, "-e", &kill]);
        // The recovery is one write, so the open that is to end at a second one ends by itself.
        let ended = if write == 1 {
            status.signal() == Some(9)
        } else {
            status.success()
        };
        let leave = "`strace` needs leave to trace a child of its own";
        assert!(
            ended,
            "the open that ends at write {write}: {status:?}; {leave}"
        );
        let next = open_sqlite(&descriptor(&database), "").expect("the open behind the kill");
        assert!(
            next.epoch() > epoch,
            "the epoch behind a kill at write {write}"
        );
        epoch = next.epoch();
    }
}

/// A cleanup that fails ends the removal. Behind the family's unlink it would leave the unlink with no sync.
#[test]
fn a_removal_whose_cleanup_fails_leaves_the_family_whole() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let database = scratch.path().join("store.db");
    let left = interrupt_the_first_open(&database);
    drop(open_sqlite(&descriptor(&database), "").expect("the next open"));
    let before = std::fs::read(&database).expect("the database");

    // `-P` holds each fault to calls that name this file: its unlink by the whole path, and the look at it by its
    // name in the directory. The record says that the fault reached it.
    let name = left.file_name().expect("a name").to_str().expect("UTF-8");
    for (path, fault) in [
        (left.to_str().expect("UTF-8"), "inject=/^unlink:error=EIO"),
        (name, "inject=statx:error=EIO"),
    ] {
        let (Output { status, .. }, calls) = traced(REMOVES, &database, &["-P", path, "-e", fault]);
        assert!(calls.contains("EIO"), "{fault} reached nothing: {calls}");
        assert_eq!(status.code(), Some(101), "the removal went on: {fault}");
        assert!(left.exists(), "the fault reached another file: {fault}");
        assert_eq!(std::fs::read(&database).expect("the database"), before);
    }
}

/// A database may hold any name, that of a temporary lease file among them. A removal that goes by the start of the
/// name, or by the whole name alone, takes a database of someone else. A directory of that name is none of its
/// files either, and must not end the removal between the family and its sync.
#[test]
fn a_removal_keeps_a_database_and_a_directory_named_like_its_temporary_lease_file() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let database = scratch.path().join("store.db");
    let own = interrupt_the_first_open(&database);
    let own_name = own.file_name().expect("a name").to_str().expect("UTF-8");
    let prefix = &own_name[..own_name.len() - 6];
    let others = ["Ab3xY9", "backup.db"].map(|end| scratch.path().join(format!("{prefix}{end}")));
    for other in &others {
        drop(open_sqlite(&descriptor(other), "").expect("another database"));
    }
    let directory = scratch.path().join(format!("{prefix}Dir4y7"));
    std::fs::create_dir(&directory).expect("a directory");
    // A closed or checkpointed store can leave an empty log, whose name may be as long as the temporary one. The
    // others are as small, with a name one letter shorter and one longer.
    let small =
        ["ab-wal", "Ab3xY", "Ab3xY9z"].map(|end| scratch.path().join(format!("{prefix}{end}")));
    for file in &small {
        std::fs::write(file, b"").expect("an empty file");
    }
    // A creation writes twenty zeros, so a file of the whole form that holds anything else is of someone else.
    let notes = [("Note42", "0042"), ("Zero21", "000000000000000000000")]
        .map(|(end, bytes)| (scratch.path().join(format!("{prefix}{end}")), bytes));
    for (note, bytes) in &notes {
        std::fs::write(note, bytes).expect("a small file");
    }
    let link = scratch.path().join(format!("{prefix}Lnk4y7"));
    std::os::unix::fs::symlink("elsewhere", &link).expect("a link");
    let bytes = others
        .each_ref()
        .map(|other| std::fs::read(other).expect("its bytes"));

    delete_sqlite_family(&descriptor(&database)).expect("the family is removed");
    assert!(!own.exists() && directory.is_dir() && link.is_symlink());
    assert!(small.iter().all(|file| file.exists()), "{small:?}");
    for (note, bytes) in &notes {
        assert_eq!(std::fs::read_to_string(note).expect("a small file"), *bytes);
    }
    assert_eq!(
        others.map(|other| std::fs::read(other).expect("its bytes")),
        bytes
    );
}

#[test]
fn a_removal_takes_the_temporary_lease_file_its_own_first_open_left_and_no_other() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let root = scratch.path().join("store");
    let database = root.join("store.db");
    let own = interrupt_the_first_open(&database);
    let other = interrupt_the_first_open(&root.join("other.db"));

    delete_sqlite_family(&descriptor(&database)).expect("the family is removed");
    let kept = std::fs::read(&other).expect("another database's creation may still run");
    assert_eq!(kept, b"00000000000000000000");
    std::fs::remove_file(&other).expect("the other database's file is cleared");
    let removed = verify_sqlite_family_removed(&descriptor(&database));
    assert!(removed.is_ok(), "{removed:?}; {} was left", own.display());
}
