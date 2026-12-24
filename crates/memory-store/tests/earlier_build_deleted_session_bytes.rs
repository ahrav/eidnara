//! What the memory store's file holds of a deleted session's text where a build before this one
//! wrote the session: the text of a captured message that the earlier build completed, read as
//! bytes and not through SQLite.
//!
//! The capture queue gives a completed message's text up with an `UPDATE` that sets `text` to the
//! empty string (`memory_capture.rs`, the statement that sets `commit_seq`). A message longer than
//! a page keeps most of its text on overflow pages, and that `UPDATE` puts those pages on the
//! file's free list. No build up to this one asks SQLite to zero what it frees, so the pages keep
//! the text: a data root that today's build wrote and stopped cleanly holds a completed message of
//! 7 KiB 29 times over (seen with `eidnara-host` at a17fa66db on 24 December 2026).
//!
//! A deletion that is to leave none of a session's text in the store's files therefore has to
//! reach what an earlier open freed, and a connection that zeroes only what it frees itself does
//! not: this test fails with such a connection too, since the free pages are no row's and no
//! later `DELETE` touches them.

use std::path::Path;

use memory_store::MemoryStore;
use rusqlite::{Connection, params};

/// Stands in each line of the deleted session's message and nowhere else.
const DELETED: &str = "heron-basalt-5519";

/// The occurrences of `marker` in the database file, the write-ahead log and the shared-memory
/// file; a file that does not exist holds none.
fn family_counts(dir: &Path, marker: &str) -> (usize, usize, usize) {
    let count = |suffix: &str| {
        let path = dir.join(format!("memory.sqlite{suffix}"));
        let bytes = match std::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return 0,
            Err(error) => panic!("{}: {error}", path.display()),
        };
        bytes
            .windows(marker.len())
            .filter(|window| *window == marker.as_bytes())
            .count()
    };
    (count(""), count("-wal"), count("-shm"))
}

/// A message as a pasted log is: 80 lines of some 90 bytes, the marker in each.
fn pasted_log() -> String {
    (1..=80)
        .map(|line| {
            format!(
                "Line {line} of the pasted log {DELETED} says the port was 4321 and nothing else. "
            )
        })
        .collect()
}

/// The session's message as an earlier build captured and completed it, on a connection as
/// SQLite opens one: the enqueue's `INSERT` and the completion's `UPDATE` of
/// `memory_capture_jobs`, by the columns the baseline gives the table. The connection closes
/// behind a checkpoint, as a daemon that stops cleanly leaves the file.
fn capture_and_complete_as_an_earlier_build(dir: &Path) {
    let earlier = Connection::open(dir.join("memory.sqlite")).unwrap();
    // What every build up to this one runs with: none sets the pragma.
    earlier.pragma_update(None, "secure_delete", "OFF").unwrap();
    earlier
        .execute(
            "INSERT INTO memory_capture_jobs (job_id,project,harness,session_id,message_id,role,text,created_at_ms) \
             VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params!["job-1", "/project", "pi", "deleted", "message-1", "user", pasted_log(), 1_i64],
        )
        .unwrap();
    let completed = earlier
        .execute(
            "UPDATE memory_capture_jobs SET commit_seq=?2,text='',prepared_json=NULL,last_error=NULL WHERE job_id=?1",
            params!["job-1", 1_i64],
        )
        .unwrap();
    assert_eq!(completed, 1, "the earlier build completes the message");
    let _: (i64, i64, i64) = earlier
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .unwrap();
}

/// A session whose long message an earlier build captured and completed is deleted by this
/// build, and the store is closed. None of the message's text stands in the store's three
/// files then.
///
/// The row holds no text when the deletion runs, so an implementation that zeroes the rows it
/// deletes, and nothing an earlier open freed, leaves every copy where it stands.
#[test]
fn text_that_an_earlier_build_freed_leaves_the_files_with_the_sessions_deletion() {
    let dir = tempfile::tempdir().unwrap();
    // The file as this build makes it, so that the earlier build's rows stand in a store this
    // build opens: the baseline has not changed between the two.
    drop(MemoryStore::open_for_test(dir.path(), "earlier-build"));
    capture_and_complete_as_an_earlier_build(dir.path());
    let (database, log, _) = family_counts(dir.path(), DELETED);
    assert!(
        database > 0 && log == 0,
        "the earlier build leaves the completed message's text in the database file alone: \
         {database} in the file, {log} in the log"
    );

    let store = MemoryStore::open_for_test(dir.path(), "earlier-build");
    assert_eq!(
        store.delete_session("deleted", "/project").unwrap(),
        1,
        "the deletion takes the session's one row"
    );
    drop(store);

    let (database, log, shared_memory) = family_counts(dir.path(), DELETED);
    assert!(
        (database, log, shared_memory) == (0, 0, 0),
        "behind the deletion and a clean close the deleted session's text stands {database} times \
         in the database file, {log} in the log and {shared_memory} in the shared-memory file"
    );
}
