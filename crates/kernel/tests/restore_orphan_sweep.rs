//! What an open of the kernel store removes from beside it, and what it leaves.
//!
//! A restore that was killed can leave a recovery directory `kernel.sqlite.restore-<number>` and a scratch file
//! `kernel.sqlite.restore-<number>.tmp`. The next open sweeps them where the number has a form the sweep takes, no
//! process holds them locked, and a directory has the owner, the mode and the entries a restore gives it; every other
//! entry stays. Each test here plants such entries beside a store that was opened and closed, opens the store again,
//! and reads what stands. The numbers are written out: a person's are dates and times, the store's are of the widths
//! its builds write.
//!
//! The tests that stop an open need `strace` on the `PATH`, with leave to trace a child of their own.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

use kernel::KernelStore;

const COPY: (&str, &[u8]) = ("kernel.sqlite", b"a copy of the store");
/// A foreign entry whose name opens with the store's.
const NOTE: (&str, &[u8]) = ("kernel.sqlite.note", b"why the copy was taken");
const LOG: (&str, &[u8]) = ("kernel.sqlite-wal", b"a log");
const INDEX: (&str, &[u8]) = ("kernel.sqlite-shm", b"an index of the log");
const JOURNAL: (&str, &[u8]) = ("kernel.sqlite-journal", b"a journal");
const ROOT_ENV: &str = "EIDNARA_TEST_KERNEL_ORPHAN_SWEEP_ROOT";

/// A root that holds a store no process has open.
fn closed_store() -> tempfile::TempDir {
    let root = tempfile::tempdir().unwrap();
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
    plant_at(beside(root, number), entries)
}

fn plant_at(directory: PathBuf, entries: &[(&str, &[u8])]) -> PathBuf {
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

/// What [`contents`] answers for a directory of `entries`.
fn planted(entries: &[(&str, &[u8])]) -> BTreeMap<String, Vec<u8>> {
    entries
        .iter()
        .map(|(name, bytes)| ((*name).to_owned(), bytes.to_vec()))
        .collect()
}

/// The entries of these numbers in the order in which the root's listing, and so the sweep, meets them. The order
/// stands while no entry of the root is made or removed.
fn as_listed(root: &Path, numbers: &[&str]) -> Vec<PathBuf> {
    let named: Vec<_> = numbers.iter().map(|number| beside(root, number)).collect();
    fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| named.contains(path))
        .collect()
}

/// The restore sweep must preserve every entry name and every file's bytes in each planted directory across both opens.
fn assert_an_open_keeps(numbers: &[&str], entries: &[(&str, &[u8])], message: &str) {
    let root = closed_store();
    for number in numbers {
        plant_directory(root.path(), number, entries);
    }
    for _ in 0..2 {
        open_again(root.path());
        for number in numbers {
            assert_eq!(
                contents(&beside(root.path(), number)),
                Some(planted(entries)),
                "{message}: {number}"
            );
        }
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

/// Numbers the sweep does not take. In order: a time in milliseconds, one digit short of the least number it takes; 18
/// and 19 digits that open with a zero; 21 digits; a time of 19 characters and a name of 20 that opens with a zero,
/// neither of digits alone; a time in microseconds, of the 20 digits the store writes but with no zero ahead; three of
/// the width of a number it takes, one that ends in a letter, one with a sign ahead and one that ends in a digit of
/// another script, which has that width in bytes and in characters; and a number it takes with `.tmp` behind it, which
/// names no scratch file as a directory or with `.tmp` twice.
const REFUSED: [&str; 11] = [
    "20251224143015123",
    "012345678901234567",
    "0123456789012345678",
    "003120580326531792901",
    "2025-12-24T14-30-15",
    "00-before-the-update",
    "20251224143015123456",
    "31205803265317929a",
    "+31205803265317929",
    "31205803265317929\u{0663}",
    "312058032653179295.tmp",
];

#[test]
fn scratch_files_of_numbers_the_sweep_does_not_take_are_kept() {
    let root = closed_store();
    let kept: Vec<_> = REFUSED
        .iter()
        .chain(&["20251224"])
        .map(|number| beside(root.path(), &format!("{number}.tmp")))
        .collect();
    let leftover = beside(root.path(), "312058032653179290.tmp");
    for file in kept.iter().chain([&leftover]) {
        fs::write(file, COPY.1).unwrap();
    }

    open_again(root.path());

    for file in &kept {
        assert_eq!(
            fs::read(file).ok().as_deref(),
            Some(COPY.1),
            "the sweep took a scratch file of a number it does not take: {file:?}"
        );
    }
    assert!(!leftover.exists(), "a scratch file still stands");
}

#[test]
fn directories_of_numbers_the_sweep_does_not_take_are_kept() {
    assert_an_open_keeps(
        &REFUSED,
        &[COPY],
        "the sweep took a directory of a number it does not take",
    );
}

/// A name the sweep takes opens with the store's name. The entries of the same number with no text ahead are the
/// control: the sweep takes them.
#[test]
fn entries_with_text_ahead_of_the_stores_name_are_kept() {
    let root = closed_store();
    let number = "312058032653179290";
    let ahead = |behind: &str| {
        let name = format!("copy-of-kernel.sqlite.restore-{number}{behind}");
        root.path().join(name)
    };
    let directory = plant_at(ahead(""), &[COPY]);
    let file = ahead(".tmp");
    let leftovers = [
        plant_directory(root.path(), number, &[COPY]),
        beside(root.path(), &format!("{number}.tmp")),
    ];
    for scratch in [&file, &leftovers[1]] {
        fs::write(scratch, COPY.1).unwrap();
    }

    open_again(root.path());

    assert_eq!(
        contents(&directory),
        Some(planted(&[COPY])),
        "the sweep took a directory with text ahead of the store's name"
    );
    assert_eq!(
        fs::read(&file).ok().as_deref(),
        Some(COPY.1),
        "the sweep took a file with text ahead of the store's name"
    );
    for leftover in &leftovers {
        assert!(!leftover.exists(), "a leftover still stands: {leftover:?}");
    }
}

/// The foreign entry is listed behind a file of the family, so a sweep that removes while it reads fails here.
#[test]
fn a_directory_of_an_earlier_builds_width_keeps_a_foreign_entry_and_all_beside_it() {
    let root = closed_store();
    let directory = plant_directory(root.path(), "312058032653179290", &[LOG]);
    // A listing goes by age in either direction or by a hash of the name; one of these notes stands behind a file.
    let behind_a_file = (0..64).any(|number| {
        let note = directory.join(format!("{}-{number}", NOTE.0));
        fs::write(&note, NOTE.1).unwrap();
        fs::write(directory.join(COPY.0), COPY.1).unwrap();
        let first = fs::read_dir(&directory).unwrap().next().unwrap().unwrap();
        if first.path() == note {
            fs::remove_file(&note).unwrap();
            fs::remove_file(directory.join(COPY.0)).unwrap();
        }
        note.exists()
    });
    assert!(behind_a_file, "each note is listed ahead of the family");
    let planted = contents(&directory);

    for _ in 0..2 {
        open_again(root.path());
        assert_eq!(
            contents(&directory),
            planted,
            "the sweep removed an entry of a directory that holds a foreign entry"
        );
    }
}

/// A subdirectory, a link or a pipe of a family name keeps the directory whole, the copy beside it too.
#[test]
fn directories_with_an_entry_of_a_family_name_that_is_no_file_are_kept() {
    use std::os::unix::fs::FileTypeExt as _;
    let root = closed_store();
    let [with_subdirectory, with_link, with_pipe] = [
        "312058032653179290",
        "312058032653179291",
        "312058032653179292",
    ]
    .map(|number| plant_directory(root.path(), number, &[COPY]));
    fs::create_dir(with_subdirectory.join(LOG.0)).unwrap();
    std::os::unix::fs::symlink(COPY.0, with_link.join(LOG.0)).unwrap();
    let pipe = std::process::Command::new("mkfifo")
        .arg(with_pipe.join(LOG.0))
        .status()
        .expect("the test needs `mkfifo` on the PATH");
    assert!(pipe.success());
    let scratch = beside(root.path(), "312058032653179294.tmp");
    fs::write(&scratch, COPY.1).unwrap();

    for _ in 0..2 {
        open_again(root.path());

        for directory in [&with_subdirectory, &with_link, &with_pipe] {
            assert_eq!(
                fs::read(directory.join(COPY.0)).ok().as_deref(),
                Some(COPY.1),
                "the sweep removed the copy beside an entry that is no file: {directory:?}"
            );
        }
        assert!(with_subdirectory.join(LOG.0).is_dir());
        assert_eq!(
            fs::read_link(with_link.join(LOG.0)).ok().as_deref(),
            Some(Path::new(COPY.0))
        );
        let pipe = fs::symlink_metadata(with_pipe.join(LOG.0));
        assert!(pipe.is_ok_and(|held| held.file_type().is_fifo()));
        assert!(!scratch.exists(), "the sweep ended at a directory it kept");
    }
}

/// Linux alone takes any bytes for a name.
#[cfg(target_os = "linux")]
#[test]
fn entries_whose_names_are_not_utf8_are_kept_and_the_store_opens() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;
    let root = closed_store();
    let directory = plant_directory(root.path(), "312058032653179290", &[]);
    let files = [
        root.path()
            .join(OsStr::from_bytes(b"kernel.sqlite.restore-\xff.tmp")),
        directory.join(OsStr::from_bytes(b"kernel.sqlite-\xff")),
        directory.join(COPY.0),
    ];
    for file in &files {
        fs::write(file, COPY.1).unwrap();
    }
    let scratch = beside(root.path(), "312058032653179294.tmp");
    fs::write(&scratch, COPY.1).unwrap();

    open_again(root.path());

    for file in &files {
        assert_eq!(fs::read(file).ok().as_deref(), Some(COPY.1), "{file:?}");
    }
    assert!(!scratch.exists(), "a scratch file still stands");
}

/// The directory of mode 0700 is the control: it alone is removed. The sweep meets a kept directory ahead of it.
#[test]
fn directories_of_a_mode_no_restore_gives_are_kept() {
    let root = closed_store();
    let numbers = [
        "312058032653179290",
        "312058032653179291",
        "312058032653179292",
        "312058032653179293",
        "312058032653179295",
        "312058032653179296",
    ];
    for number in numbers {
        plant_directory(root.path(), number, &[COPY]);
    }
    let scratch = beside(root.path(), "312058032653179294.tmp");
    fs::write(&scratch, COPY.1).unwrap();
    let directories = as_listed(root.path(), &numbers);
    let modes = [
        (0o755, true),
        (0o700, false),
        (0o500, true),
        (0o1700, true),
        (0o2700, true),
        (0o4700, true),
    ];
    let mode_of = |directory: &Path| {
        fs::symlink_metadata(directory).map(|held| held.permissions().mode() & 0o7777)
    };
    for (directory, (mode, _)) in directories.iter().zip(modes) {
        fs::set_permissions(directory, fs::Permissions::from_mode(mode)).unwrap();
        assert_eq!(mode_of(directory).unwrap(), mode);
    }

    for _ in 0..2 {
        open_again(root.path());

        for (directory, (mode, kept)) in directories.iter().zip(modes) {
            if kept {
                assert_eq!(
                    contents(directory),
                    Some(planted(&[COPY])),
                    "the sweep removed an entry of a directory of mode {mode:o}"
                );
                assert_eq!(mode_of(directory).unwrap(), mode);
            } else {
                assert_eq!(
                    mode_of(directory).unwrap_err().kind(),
                    ErrorKind::NotFound,
                    "a leftover still stands"
                );
            }
        }
        assert!(!scratch.exists(), "the sweep ended at a directory it kept");
    }

    // `TempDir` needs directory write permission to remove the entries during cleanup.
    for (directory, _) in directories.iter().zip(modes).filter(|(_, (_, kept))| *kept) {
        fs::set_permissions(directory, fs::Permissions::from_mode(0o700)).unwrap();
    }
}

/// The child role: one open of the root.
#[test]
#[ignore = "child role; the parent tests launch it"]
fn a_process_opens_a_root_and_ends() {
    open_again(Path::new(
        &std::env::var_os(ROOT_ENV).expect("the store's root"),
    ));
}

/// Opens the root in the child role, which `strace` stops behind its `nth` call of `call` on `directory`, runs `act`
/// while it stands there, and lets it end.
#[cfg(target_os = "linux")]
fn open_stopped_behind(directory: &Path, call: &str, nth: usize, act: impl FnOnce()) {
    let scratch = tempfile::tempdir().unwrap();
    let trace = scratch.path().join("trace");
    let mut opener = std::process::Command::new("strace")
        .args(["-f", "-qq", "-a", "1", "-e", "signal=none", "-o"])
        .arg(&trace)
        .arg("-P")
        .arg(directory)
        .args(["-e", &format!("trace={call}"), "-e"])
        .arg(format!("inject={call}:signal=SIGSTOP:when={nth}"))
        .arg(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "a_process_opens_a_root_and_ends"])
        .env(ROOT_ENV, directory.parent().unwrap())
        .stdout(std::process::Stdio::null())
        .spawn()
        .expect("the test needs `strace` on the PATH");
    let thread = loop {
        let calls = fs::read_to_string(&trace).unwrap_or_default();
        let stopped = calls.lines().nth(nth - 1);
        if let Some(line) = stopped.filter(|line| line.contains(") = ")) {
            break line.split(' ').next().unwrap().parse().unwrap();
        }
        assert_eq!(
            opener.try_wait().unwrap(),
            None,
            "the open made no {call} {nth}"
        );
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    act();
    let thread = rustix::process::Pid::from_raw(thread).unwrap();
    rustix::process::kill_process(thread, rustix::process::Signal::CONT).unwrap();
    assert!(opener.wait().unwrap().success());
}

/// A marker whose removal no sync covered can come back behind a power cut, and its restore is then rolled back from
/// what the recovery directory holds. So the sweep syncs the root once ahead of its first removal, and where that
/// sync fails the open answers `Io` and every file stands. Rejects a sweep that removes ahead of any sync, and one
/// that drops the sync's error.
#[cfg(target_os = "linux")]
#[test]
fn a_sweep_syncs_the_root_ahead_of_its_first_removal_and_removes_nothing_where_that_fails() {
    let entries = [COPY, LOG];
    // Fails the open's sync of that number, or none where the open makes fewer.
    let sweep = |failed: usize| {
        let root = closed_store();
        let directories = ["312058032653179290", "312058032653179291"]
            .map(|number| plant_directory(root.path(), number, &entries));
        let trace = root.path().join("trace");
        let output = std::process::Command::new("strace")
            .args("-f -y -qq -a 1 -e signal=none -e trace=fsync,unlinkat -e".split(' '))
            .arg(format!("inject=fsync:error=EIO:when={failed}"))
            .arg("-o")
            .arg(&trace)
            .arg(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "a_process_opens_a_root_and_ends"])
            .env(ROOT_ENV, root.path())
            .output()
            .expect("the test needs `strace` on the PATH");
        let trace = fs::read_to_string(&trace).unwrap();
        (root, directories, output, trace)
    };

    let (root, _, output, trace) = sweep(9999);
    assert!(output.status.success(), "{output:?}");
    let calls: Vec<_> = trace.lines().collect();
    let removal = |call: &&str| call.contains(" unlinkat(") && call.contains(".restore-3120");
    let first = calls.iter().position(removal).expect("a removal");
    let root = format!("{}>) = 0", root.path().canonicalize().unwrap().display());
    let syncs_root = |call: &&str| call.contains(" fsync(") && call.contains(&root);
    let swept: Vec<_> = calls[first.saturating_sub(1)..]
        .iter()
        .map(syncs_root)
        .take(8)
        .collect();
    let around_six_removals = [true, false, false, false, false, false, false, true];
    assert_eq!(swept, around_six_removals, "{trace}");

    let syncs = calls[..first]
        .iter()
        .filter(|call| call.contains(" fsync("));
    let (_root, directories, output, trace) = sweep(syncs.count());
    assert_eq!(trace.matches("(INJECTED)").count(), 1, "{trace}");
    let refused = String::from_utf8_lossy(&output.stdout).contains("kernel store I/O failed");
    assert!(refused, "the open went past the failed sync: {output:?}");
    for directory in directories {
        assert_eq!(contents(&directory), Some(planted(&entries)), "{trace}");
    }
}

/// The sweep stands behind the listing that ends its read of the directory, ahead of its first removal.
#[cfg(target_os = "linux")]
#[test]
fn entries_added_behind_the_sweeps_read_are_kept() {
    let root = closed_store();
    let directory = plant_directory(root.path(), "312058032653179290", &[COPY]);

    open_stopped_behind(&directory, "getdents64", 2, || {
        for (name, bytes) in [LOG, NOTE] {
            fs::write(directory.join(name), bytes).unwrap();
        }
    });

    for _ in 0..2 {
        assert_eq!(
            contents(&directory),
            Some(planted(&[LOG, NOTE])),
            "the sweep removed an entry that it had not read"
        );
        open_again(root.path());
    }
}

/// The sweep has opened the directory and stands behind its lock.
#[cfg(target_os = "linux")]
#[test]
fn a_directory_whose_mode_changes_ahead_of_the_sweeps_lock_is_kept() {
    let root = closed_store();
    let directory = plant_directory(root.path(), "312058032653179290", &[COPY]);

    open_stopped_behind(&directory, "flock", 1, || {
        fs::set_permissions(&directory, fs::Permissions::from_mode(0o755)).unwrap();
    });

    assert_eq!(
        contents(&directory),
        Some(planted(&[COPY])),
        "the sweep went by the mode it read ahead of its lock"
    );
}

/// Control: a leftover of mode 0700 whose number has the 18 or 19 digits of an earlier build is still reclaimed, also
/// where the kill came before the family was moved in or between two removals, where it holds every name of the
/// family, and also behind a directory that the sweep keeps.
#[test]
fn directories_of_an_earlier_builds_width_that_hold_the_family_alone_are_removed() {
    let root = closed_store();
    let numbers = [
        "312058032653179290",
        "3120580326531792901",
        "312058032653179292",
        "3120580326531792903",
        "312058032653179295",
    ];
    for number in numbers {
        plant_directory(root.path(), number, &[]);
    }
    let scratch = beside(root.path(), "312058032653179294.tmp");
    fs::write(&scratch, COPY.1).unwrap();
    let directories = as_listed(root.path(), &numbers);
    let entries: [&[(&str, &[u8])]; 5] = [
        &[COPY, NOTE],
        &[COPY],
        &[LOG],
        &[],
        &[COPY, LOG, INDEX, JOURNAL],
    ];
    for (directory, entries) in directories.iter().zip(entries) {
        for (name, bytes) in entries {
            fs::write(directory.join(name), bytes).unwrap();
        }
    }

    open_again(root.path());

    for (directory, entries) in directories.iter().zip(entries).skip(1) {
        let names: Vec<_> = entries.iter().map(|(name, _)| name).collect();
        assert_eq!(
            fs::symlink_metadata(directory)
                .err()
                .map(|error| error.kind()),
            Some(ErrorKind::NotFound),
            "a leftover that held {names:?} still stands: {directory:?}"
        );
    }
    assert!(
        !scratch.exists(),
        "the sweep ended at the directory it kept"
    );
}

/// Control: scratch files of this build's width, and of each width an earlier build's leftover is taken by, are removed
/// behind one that another process holds locked.
#[test]
fn scratch_files_of_the_stores_widths_are_removed() {
    let root = closed_store();
    let numbers = [
        "03120580326531792901.tmp",
        "03120580326531792902.tmp",
        "3120580326531792901.tmp",
        "3120580326531792902.tmp",
        "312058032653179291.tmp",
        "312058032653179292.tmp",
    ];
    for number in numbers {
        fs::write(beside(root.path(), number), COPY.1).unwrap();
    }
    let scratch = as_listed(root.path(), &numbers);
    let (locked, leftovers) = scratch.split_first().unwrap();
    let held = fs::File::open(locked).unwrap();
    held.lock().unwrap();

    open_again(root.path());

    assert_eq!(fs::read(locked).ok().as_deref(), Some(COPY.1));
    for file in leftovers {
        assert!(!file.exists(), "a scratch file still stands: {file:?}");
    }
}
