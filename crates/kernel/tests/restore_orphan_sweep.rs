//! What an open of the kernel store removes from beside it, and what it leaves.
//!
//! A restore that was killed can leave a recovery directory `kernel.sqlite.restore-<number>` and a scratch file
//! `kernel.sqlite.restore-<number>.tmp`, and the next open sweeps both. Each test here plants such entries beside a
//! store that was opened and closed, opens the store again, and reads what stands. The numbers are written out: a
//! person's are dates and times, the store's are of the widths its builds write.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use kernel::KernelStore;

const COPY: (&str, &[u8]) = ("kernel.sqlite", b"a copy of the store");
/// A foreign entry whose name opens with the store's.
const NOTE: (&str, &[u8]) = ("kernel.sqlite.note", b"why the copy was taken");

/// A root that holds a store no process has open.
fn closed_store() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
    fs::set_permissions(root.path(), fs::Permissions::from_mode(0o700)).unwrap();
    open_again(root.path());
    root
}

fn open_again(root: &Path) {
    drop(KernelStore::open(root).unwrap());
}

fn beside(root: &Path, number: &str) -> PathBuf {
    root.join(format!("kernel.sqlite.restore-{number}"))
}

fn plant_directory(root: &Path, number: &str, entries: &[(&str, &[u8])]) -> PathBuf {
    let directory = beside(root, number);
    fs::create_dir(&directory).unwrap();
    fs::set_permissions(&directory, fs::Permissions::from_mode(0o700)).unwrap();
    for (name, bytes) in entries {
        fs::write(directory.join(name), bytes).unwrap();
    }
    directory
}

/// The names and bytes in `directory`, or `None` where it is gone.
fn contents(directory: &Path) -> Option<BTreeMap<String, Vec<u8>>> {
    let entries = fs::read_dir(directory).ok()?;
    Some(
        entries
            .map(|entry| {
                let entry = entry.unwrap();
                let name = entry.file_name().into_string().unwrap();
                (name, fs::read(entry.path()).unwrap())
            })
            .collect(),
    )
}

/// Plants one directory with `entries` for each number, opens the store, and expects each directory as planted.
fn assert_an_open_keeps(numbers: &[&str], entries: &[(&str, &[u8])], message: &str) {
    let root = closed_store();
    for number in numbers {
        plant_directory(root.path(), number, entries);
    }
    open_again(root.path());
    let planted: BTreeMap<_, _> = entries
        .iter()
        .map(|(name, bytes)| ((*name).to_owned(), bytes.to_vec()))
        .collect();
    for number in numbers {
        assert_eq!(
            contents(&beside(root.path(), number)).as_ref(),
            Some(&planted),
            "{message}: {number}"
        );
    }
}

#[test]
fn a_directory_named_by_a_date_keeps_its_copy_and_its_note() {
    assert_an_open_keeps(
        &["20251224"],
        &[COPY, NOTE],
        "the sweep removed an entry of a directory that holds a foreign entry",
    );
}

#[test]
fn a_directory_named_by_a_date_keeps_its_copy_alone() {
    assert_an_open_keeps(
        &["20251224"],
        &[COPY],
        "the sweep took a directory named by a date",
    );
}

#[test]
fn an_empty_directory_of_a_short_number_and_files_of_no_scratch_name_are_kept() {
    let root = closed_store();
    let directory = plant_directory(root.path(), "123", &[]);
    let files = ["20251224", "03120580326531792901"].map(|number| beside(root.path(), number));
    for file in &files {
        fs::write(file, COPY.1).unwrap();
    }

    open_again(root.path());

    assert_eq!(
        contents(&directory),
        Some(BTreeMap::new()),
        "the sweep took an empty directory of a short number"
    );
    for file in &files {
        assert_eq!(fs::read(file).unwrap(), COPY.1);
    }
}

#[test]
fn a_scratch_file_named_by_a_date_is_kept() {
    let root = closed_store();
    let scratch = beside(root.path(), "20251224.tmp");
    fs::write(&scratch, COPY.1).unwrap();

    open_again(root.path());

    assert_eq!(
        fs::read(&scratch).ok().as_deref(),
        Some(COPY.1),
        "the sweep took a scratch file named by a date"
    );
}

/// A date with a time in milliseconds has 17 digits, one fewer than the least number the sweep takes. The other two
/// have 18 characters, but the store pads no number of that width and writes digits alone.
#[test]
fn a_directory_named_by_a_time_in_milliseconds_is_kept() {
    assert_an_open_keeps(
        &[
            "20251224143015123",
            "012345678901234567",
            "before-the-upgrade",
        ],
        &[COPY],
        "the sweep took a directory of a name the store does not write",
    );
}

/// A date with a time in microseconds has the 20 digits of the names the store writes, and opens with no zero.
#[test]
fn a_directory_named_by_a_time_in_microseconds_is_kept() {
    assert_an_open_keeps(
        &["20251224143015123456"],
        &[COPY],
        "the sweep took a directory of twenty digits that open with no zero",
    );
}

#[test]
fn a_directory_of_an_earlier_builds_width_keeps_a_foreign_entry_and_all_beside_it() {
    assert_an_open_keeps(
        &["312058032653179290"],
        &[COPY, NOTE],
        "the sweep removed an entry of a directory that holds a foreign entry",
    );
}

/// Control: what an earlier build's killed restore left is still reclaimed, also where the kill came before the family
/// was moved in or between two removals, and also beside a directory that the sweep keeps.
#[test]
fn directories_of_an_earlier_builds_width_that_hold_the_family_alone_are_removed() {
    let root = closed_store();
    plant_directory(root.path(), "312058032653179290", &[COPY, NOTE]);
    let leftovers = [
        plant_directory(root.path(), "312058032653179291", &[COPY]),
        plant_directory(
            root.path(),
            "312058032653179292",
            &[("kernel.sqlite-wal", b"a log")],
        ),
        plant_directory(root.path(), "312058032653179293", &[]),
    ];
    let scratch = beside(root.path(), "312058032653179294.tmp");
    fs::write(&scratch, COPY.1).unwrap();

    open_again(root.path());

    for directory in &leftovers {
        assert_eq!(
            contents(directory),
            None,
            "a leftover still stands: {directory:?}"
        );
    }
    assert!(
        !scratch.exists(),
        "the sweep ended at the directory it kept"
    );
}

/// Control: a scratch file of this build's width, and of each width an earlier build's leftover is taken by.
#[test]
fn scratch_files_of_the_stores_widths_are_removed() {
    let root = closed_store();
    let scratch = [
        "03120580326531792901.tmp",
        "3120580326531792901.tmp",
        "312058032653179290.tmp",
    ]
    .map(|name| beside(root.path(), name));
    for file in &scratch {
        fs::write(file, COPY.1).unwrap();
    }

    open_again(root.path());

    for file in &scratch {
        assert!(!file.exists(), "a scratch file still stands: {file:?}");
    }
}
