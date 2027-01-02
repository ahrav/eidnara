//! What the store asks of the file system for its record of acknowledged commits, as a trace of its calls shows it:
//! the record's syncs with their place among the other calls, and the order in which a restore moves the family.
//!
//! Each test runs this binary once more as a child of its own under `strace`, which must be installed and allowed to
//! trace a child it starts, and reads the calls that the child made. The child makes a directory ahead of each step
//! of its scene, so a call is judged within its step.
//!
//! Limits. A trace shows that a call was made and where it stands among the others, not that the device kept what it
//! synced. A file is known by the path of its descriptor, so a sync of the record through a second link under
//! another name is not seen as the record's. The calls judged are those of the thread that runs the scene, on which
//! the store makes the record's; of any other thread's, only a sync of the record or of a whole file system is looked
//! for, and it fails the test. A write or an open by a call outside those read shows as a missing event; a write
//! through a mapping of the file, a sync of that mapping and a file made synchronous by a flag of its inode are not
//! seen. The calls carry the names that Linux gives them: on x86-64 a path alone goes to `mkdir` and `unlink`, and
//! ARM64 has `mkdirat` and `unlinkat` for it, from the working directory.
//!
//! ```text
//! cargo test --locked -p kernel --all-features --test kernel_commit_record_trace
//! ```

#![cfg(all(target_os = "linux", target_env = "gnu"))]

use std::path::PathBuf;
use std::process::Command;

use kernel::{KernelError, KernelStore};

const SCENE: &str = "EIDNARA_COMMIT_RECORD_TRACE_SCENE";
const SCRATCH: &str = "EIDNARA_COMMIT_RECORD_TRACE_SCRATCH";

/// The calls a trace records: every sync, the writes, and the calls that open, link, move or remove an entry.
const CALLS: &str = "fsync,fdatasync,sync_file_range,syncfs,sync,write,pwrite64,openat,unlink,unlinkat,renameat,\
                     renameat2,linkat,mkdir,mkdirat";

const RECORD: &str = "acknowledged-commits";
const PUBLISHED: &str = ".acknowledged-commits.tmp becomes acknowledged-commits";

fn commit_domain(store: &KernelStore, key: &str) -> i64 {
    let intent = kernel::CommitIntent {
        producer: "kernel-commit-record-trace".to_string(),
        operation_key: key.to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    };
    let committed = store.commit(intent, |envelope| {
        envelope.insert_domain(kernel::DomainSpec {
            domain_id: format!("domain-{key}"),
            object_id: format!("object-{key}"),
            name: format!("name-{key}"),
            source_kind: "fixture".to_string(),
            source_id: format!("source-{key}"),
            source_revision: 1,
            sensitivity: kernel::Sensitivity::Normal,
        })?;
        Ok(key.to_string())
    });
    committed.unwrap().commit_seq
}

/// Re-executed under `strace` by [`Trace::of`] with `--exact`; a direct run returns early.
#[test]
fn traced_child_entrypoint_reexecuted_by_the_parent() {
    let Ok(scene) = std::env::var(SCENE) else {
        return;
    };
    let scratch = PathBuf::from(std::env::var_os(SCRATCH).unwrap());
    let root = scratch.join("root");
    let step = |name: &str| std::fs::create_dir(scratch.join(format!("step {name}"))).unwrap();
    match scene.as_str() {
        "a first open, a commit and a close" => {
            step("open");
            let store = KernelStore::open(&root).unwrap();
            step("commit");
            let committed = commit_domain(&store, "a");
            // A reader that has read nothing holds no lock; behind a read on each, the writer's close is the last.
            for _ in store.reader_mmap_sizes_for_test() {
                assert_eq!(store.tip().unwrap(), committed);
            }
            step("close");
            drop(store);
        }
        "an open beside a record of no bytes" => {
            drop(KernelStore::open(&root).unwrap());
            std::fs::File::create(root.join(RECORD)).unwrap();
            step("open");
            let store = KernelStore::open(&root).unwrap();
            step("close");
            drop(store);
        }
        "a restore and one rolled back" => {
            use std::os::unix::fs::PermissionsExt as _;
            let backups = scratch.join("backups");
            std::fs::create_dir(&backups).unwrap();
            std::fs::set_permissions(&backups, std::fs::Permissions::from_mode(0o700)).unwrap();
            let store = KernelStore::open(&root).unwrap();
            commit_domain(&store, "a");
            let request = kernel::BackupRequest {
                destination_directory: backups,
                deadline: std::time::Instant::now() + std::time::Duration::from_secs(60),
                capture_pin_expires_at: None,
            };
            let backup = store.backup(request).unwrap().destination_path;
            commit_domain(&store, "b");
            step("restore");
            assert_eq!(store.restore(&backup), Ok(1));
            step("rolled back");
            let fault = kernel::RestoreFault::AfterDisplace;
            let rolled_back = store.restore_with_fault_for_test(&backup, fault);
            assert_eq!(rolled_back, Err(KernelError::Fault));
        }
        other => panic!("unknown scene {other}"),
    }
    step("end");
}

/// The path of `strace`, searched on the test's `PATH`.
fn strace() -> PathBuf {
    let path = std::env::var_os("PATH").expect("a PATH");
    std::env::split_paths(&path)
        .map(|directory| directory.join("strace"))
        .find(|candidate| candidate.is_file())
        .expect("strace is installed")
}

/// An entry of `root` by its path inside it, `root` itself as the directory, and any other path as it stands.
fn entry<'a>(path: &'a str, root: &str) -> &'a str {
    match path.strip_prefix(root) {
        Some("") => "the directory",
        Some(inside) => inside.strip_prefix('/').unwrap_or(path),
        None => path,
    }
}

/// What one line of a trace says a call that succeeded did: a step's mark, or a sync, a write, an open, a removal
/// or a move, with each entry of the root `scratch` holds by its name there. `None` for a failed call and for any
/// other; every sync of a file is an event, whatever the file.
fn event(line: &str, scratch: &str) -> Option<String> {
    // A line holds the call with its operands and the result, `-1` with an error for a failed call.
    let (name, rest) = line.split_once('(')?;
    let (operands, result) = rest.rsplit_once(") = ")?;
    if result.starts_with("-1 ") {
        return None;
    }
    let root = format!("{scratch}/root");
    // An operand that names a file is a path in quotes or a descriptor with its path, as `7</a/path>`, which a file
    // with no name left carries as `7</a/path>(deleted)`. The working directory, `AT_FDCWD</a/path>`, names none.
    let operand = |operand: &&str| !operand.starts_with("AT_FDCWD");
    let named = operands.split(", ").filter(operand).filter_map(|operand| {
        let path = match operand.strip_prefix('"') {
            Some(quoted) => quoted.strip_suffix('"'),
            None => {
                let path = operand.split_once('<')?.1;
                (path.strip_suffix('>')).or_else(|| path.strip_suffix(">(deleted)"))
            }
        };
        Some(entry(path?, &root))
    });
    Some(match (name, named.collect::<Vec<_>>().as_slice()) {
        ("mkdir" | "mkdirat", [made]) => {
            let step = made.strip_prefix(scratch)?.strip_prefix('/')?;
            step.starts_with("step ").then(|| step.to_string())?
        }
        ("fsync" | "fdatasync", [file]) => format!("sync {file}"),
        // No sync of a file's bytes and its length, and so none of the syncs the store owes; an event of its own.
        ("sync_file_range", [file]) => format!("sync a range of {file}"),
        ("syncfs", [file]) => format!("sync the file system of {file}"),
        ("sync", []) => "sync every file".to_string(),
        ("write" | "pwrite64", [file]) => format!("write {file}"),
        // A file opened so syncs at each write, with no call for it. The flags stand behind the two that name it.
        ("openat", ["the directory", entry, ..])
            if (operands.split(", ").nth(2)).is_some_and(|flags| flags.contains("SYNC")) =>
        {
            format!("open {entry} for synced writes")
        }
        ("openat", ["the directory", entry]) => format!("open {entry}"),
        ("unlink" | "unlinkat", [entry]) | ("unlinkat", ["the directory", entry]) => {
            format!("remove {entry}")
        }
        // A move inside the root, one out of it into a directory it holds, and one back.
        ("renameat" | "renameat2" | "linkat", ["the directory", from, "the directory", to]) => {
            format!("{from} becomes {to}")
        }
        ("renameat" | "renameat2", ["the directory", entry, _, _]) => format!("{entry} leaves"),
        ("renameat" | "renameat2", [_, entry, "the directory", _]) => format!("{entry} returns"),
        _ => return None,
    })
}

/// What the child of one scene did to its store's root, in the order of its calls.
struct Trace(Vec<String>);

impl Trace {
    /// Runs `scene` in a child under `strace` and reads the calls of the thread that ran it.
    fn of(scene: &str) -> Self {
        let scratch = tempfile::tempdir().unwrap();
        // A descriptor's path is the resolved one, so the child works under the resolved directory.
        let directory = scratch.path().canonicalize().unwrap();
        let calls = directory.join("calls");
        std::fs::create_dir(&calls).unwrap();
        // One file for each thread, so that a call of another thread, as the open's census of its artifacts makes,
        // splits no line of this one.
        // `-a 1` aligns no result: by default `strace` pads a call shorter than 40 columns, and `event` reads `) = `.
        let ended = Command::new(strace())
            .args(["-f", "-ff", "-y", "-qq", "-s", "0", "-a", "1", "-o"])
            .arg(calls.join("thread"))
            .args(["-e", &format!("trace={CALLS}")])
            .arg(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "traced_child_entrypoint_reexecuted_by_the_parent",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(SCENE, scene)
            .env(SCRATCH, &directory)
            .output()
            .expect("strace starts");
        assert!(
            ended.status.success(),
            "the traced child of {scene:?} failed; strace needs leave to trace a child it starts: {}{}",
            String::from_utf8_lossy(&ended.stdout),
            String::from_utf8_lossy(&ended.stderr)
        );
        let scratch = directory.to_str().unwrap();
        // The thread that marks the steps makes every call that a test judges: the store's own, on its caller. A
        // sync of the record on any other thread would stand outside those steps, so none may be there.
        let marks = format!("\"{scratch}/step ");
        let threads = std::fs::read_dir(&calls).expect("the trace");
        let (marked, others): (Vec<_>, Vec<_>) = threads
            .map(|thread| std::fs::read_to_string(thread.unwrap().path()).unwrap())
            .partition(|text| text.contains(&marks));
        let syncs = ["fsync", "fdatasync", "sync_file_range"];
        // A sync of a whole file system may cover the record, whatever file names that system.
        let synced = |line: &&str| {
            let call = line.split('(').next().unwrap();
            ["sync", "syncfs"].contains(&call) || (syncs.contains(&call) && line.contains(RECORD))
        };
        let elsewhere = others.iter().flat_map(|text| text.lines()).filter(synced);
        let elsewhere: Vec<_> = elsewhere.collect();
        assert!(
            elsewhere.is_empty(),
            "the record synced on another thread: {elsewhere:?}"
        );
        let [text] = marked.as_slice() else {
            panic!("one thread marks the steps, not {}", marked.len());
        };
        assert!(!text.contains("<unfinished"), "a call cut in two: {text}");
        Self(
            text.lines()
                .filter_map(|line| event(line, scratch))
                .collect(),
        )
    }

    /// The events of the step `name` that `keep` holds.
    fn step(&self, name: &str, keep: impl Fn(&str) -> bool) -> Vec<&str> {
        let events = self.0.iter().map(String::as_str);
        let step = events.skip_while(|event| *event != format!("step {name}"));
        let ends = |event: &&str| !event.starts_with("step ");
        step.skip(1)
            .take_while(ends)
            .filter(|event| keep(event))
            .collect()
    }
}

/// Holds every sync, of a file, of a range of one and of a file system, each open for synced writes, and each event
/// of `also`.
fn syncs_and<'a>(also: &'a [&'a str]) -> impl Fn(&str) -> bool + 'a {
    let synced = |event: &str| event.starts_with("sync ") || event.ends_with(" for synced writes");
    move |event| synced(event) || also.contains(&event)
}

/// The events from the first `first` through the next `last`, or through the end where none follows.
fn span<'a, 'e>(events: &'a [&'e str], first: &str, last: &str) -> &'a [&'e str] {
    let at = |events: &[&str], wanted: &str| events.iter().position(|event| *event == wanted);
    let events = &events[at(events, first).unwrap_or(events.len())..];
    &events[..at(events, last).map_or(events.len(), |last| last + 1)]
}

/// The record's syncs over a store's life. Where an open finds none, the record's bytes are synced under the
/// publication's name and the directory once the record has its own, ahead of the handle that the store keeps. A
/// commit writes the record behind the log's sync and syncs nothing more. A clean close syncs the record once, behind
/// the writer's close, which has moved the log into the store's file and removed it.
///
/// A creation without the file's sync or the directory's, a commit that syncs the record, a close that does not, and
/// one that syncs it ahead of the writer's close each fail here.
#[test]
fn the_record_is_synced_where_it_is_made_and_once_behind_the_writers_close_and_at_no_commit() {
    let trace = Trace::of("a first open, a commit and a close");
    let (written, opened) = (
        "write .acknowledged-commits.tmp",
        "open acknowledged-commits",
    );
    let open = trace.step("open", syncs_and(&[written, PUBLISHED, opened]));
    let synced = "sync .acknowledged-commits.tmp";
    let made = [written, synced, PUBLISHED, "sync the directory", opened];
    assert_eq!(span(&open, written, opened), made);
    assert_eq!(
        trace.step("commit", syncs_and(&["write acknowledged-commits"])),
        ["sync kernel.sqlite-wal", "write acknowledged-commits"]
    );
    let (log, store) = ("sync kernel.sqlite-wal", "sync kernel.sqlite");
    let removed = "remove kernel.sqlite-wal";
    assert_eq!(
        trace.step("close", syncs_and(&[removed])),
        [log, store, removed, "sync acknowledged-commits"]
    );
}

/// A record of no bytes is made whole where it stands, and its file and then its directory are synced ahead of the
/// open's return, as a creation's are: left to the close, its one write would stand behind no sync while the store
/// runs. An open that leaves out either sync fails here.
#[test]
fn a_record_of_no_bytes_is_synced_with_its_directory_where_it_is_made_whole() {
    let trace = Trace::of("an open beside a record of no bytes");
    let (written, directory) = ("write acknowledged-commits", "sync the directory");
    let open = trace.step("open", syncs_and(&[written]));
    let made = [written, "sync acknowledged-commits", directory];
    assert_eq!(span(&open, written, directory), made);
}

/// A restore gives the family it installs a record of its own, and that record's file and directory are synced ahead
/// of the removal of the restore's marker: behind the marker's removal nothing rolls the restore back, so a record
/// that a power cut loses there would leave the installed store unguarded. A restore that leaves out either sync, or
/// that makes the record behind the marker's removal, fails here. The earlier family's record closes, and so is synced
/// where it was displaced, between the two, while the marker can still bring that family back. A restore that leaves
/// that sync out, or that makes it behind the marker's removal, fails here too.
#[test]
fn a_restore_syncs_the_record_of_the_family_it_installs_ahead_of_its_markers_removal() {
    let trace = Trace::of("a restore and one rolled back");
    let (written, marker) = (
        "write .acknowledged-commits.tmp",
        "remove kernel.sqlite.restore",
    );
    let restore = trace.step("restore", syncs_and(&[written, PUBLISHED, marker]));
    let synced = "sync .acknowledged-commits.tmp";
    let mut events = span(&restore, written, marker).to_vec();
    // The recovery directory's name holds a number of its own.
    for event in &mut events {
        if event.starts_with("sync kernel.sqlite.restore-") && event.ends_with(RECORD) {
            *event = "sync the displaced record";
        }
    }
    let (directory, displaced) = ("sync the directory", "sync the displaced record");
    let installed = [written, synced, PUBLISHED, directory, displaced, marker];
    assert_eq!(events, installed);
}

/// The order of the family's members: a restore moves the record out of the root ahead of the main file, and a
/// restore that is rolled back moves it in again behind the main file. A resumed restore takes the main file's place
/// for the whole family's: with the main file displaced it removes what the root holds, so a record that left behind
/// the main file would be removed as residue where a kill fell between the two moves, and the store that comes back
/// would open unguarded. A family whose record moves out behind its main file fails here.
#[test]
fn a_restore_moves_the_record_out_ahead_of_the_main_file_and_back_behind_it() {
    let trace = Trace::of("a restore and one rolled back");
    let left = [format!("{RECORD} leaves"), "kernel.sqlite leaves".into()];
    let returned = ["kernel.sqlite returns".into(), format!("{RECORD} returns")];
    let moves = |event: &str| left.iter().chain(&returned).any(|moved| moved == event);
    assert_eq!(trace.step("restore", moves), left);
    assert_eq!(trace.step("rolled back", moves), [left, returned].concat());
}
