//! What the memory store's files hold of a session's text behind its deletion, read as bytes and
//! not through SQLite.

use std::path::Path;

use memory_store::{MemoryStore, NoteInput, StoredHistorySegment};

/// Stands in each line of the deleted session's text and nowhere else.
const DELETED: &str = "zebra-quartz-7731";
/// Stands in the text of every other session.
const KEPT: &str = "walnut-harbor-4402";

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

fn assert_text_gone(dir: &Path, when: &str) {
    let (database, log, shared_memory) = family_counts(dir, DELETED);
    assert!(
        (database, log, shared_memory) == (0, 0, 0),
        "{when} the marker stands {database} times in the database file, {log} in the log and \
         {shared_memory} in the shared-memory file"
    );
}

/// `count` summaries of `lines` lines each, `marker` in every line.
fn summaries(marker: &str, count: i64, lines: usize) -> Vec<StoredHistorySegment> {
    (1..=count)
        .map(|sequence| {
            let text: String = (0..lines)
                .map(|line| {
                    format!("{marker} summary {sequence} states fact {line} of the talk.\n")
                })
                .collect();
            StoredHistorySegment {
                sequence,
                start_message: sequence * 10,
                end_message: sequence * 10 + 9,
                start_message_id: format!("m{}", sequence * 10),
                end_message_id: format!("m{}", sequence * 10 + 9),
                title: format!("{marker} title {sequence}"),
                content: text.clone(),
                p1: Some(text),
                ..StoredHistorySegment::default()
            }
        })
        .collect()
}

/// Behind the deletion of a session of summaries larger than a page and the checkpoint that
/// follows it, none of its text stands in the store's three files: with the store open, behind a
/// close, and behind a reopen and a commit. The rows of another session stay. That session's own
/// deletion, on the reopened store, has a clean close for its checkpoint.
///
/// This is no claim about every session: rows that share a page can leave copies
/// (`small_rows_leave_the_log_while_page_gaps_can_keep_copies`), and a note's text stays in the
/// change feed, the command ledger and, for a note that an authority seed carried, the seed's
/// rows (`authority_seed_rows`).
#[test]
fn a_deleted_sessions_text_leaves_the_database_family_at_the_next_checkpoint() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "deleted-session-bytes");
    store
        .replace_history_segments("kept", &summaries(KEPT, 8, 40))
        .unwrap();
    store
        .replace_history_segments("deleted", &summaries(DELETED, 40, 120))
        .unwrap();
    // The rewrite at another length frees pages and cells ahead of the deletion.
    store
        .replace_history_segments("deleted", &summaries(DELETED, 40, 75))
        .unwrap();
    let (database, log, _) = family_counts(dir.path(), DELETED);
    assert!(
        database + log > 0,
        "the search finds the text while its session stands"
    );

    let kept = store.load_history_segments("kept").unwrap();
    assert_eq!(kept.len(), 8);
    assert!(store.delete_session("deleted", "/project").unwrap() > 0);
    store.truncate_write_ahead_log().unwrap();
    assert_text_gone(dir.path(), "behind the delete and the next checkpoint");

    drop(store);
    assert_text_gone(dir.path(), "behind a close");

    let store = MemoryStore::open_for_test(dir.path(), "deleted-session-bytes");
    assert_eq!(
        store.load_history_segments("kept").unwrap(),
        kept,
        "another session keeps its rows and their text"
    );
    store
        .replace_history_segments("kept", &summaries(KEPT, 8, 41))
        .unwrap();
    assert_text_gone(dir.path(), "behind a reopen and a commit");

    store.delete_session("kept", "/project").unwrap();
    let (_, log, _) = family_counts(dir.path(), KEPT);
    assert!(log > 0, "the log still holds the text ahead of the close");
    drop(store);
    assert_eq!(family_counts(dir.path(), KEPT), (0, 0, 0));
}

/// A reader of another connection that stands at the log's end holds the truncation off though every
/// frame has moved into the database file: the call is an error and the log keeps the text until the
/// reader ends. It fails a method that takes the checkpoint for done where every frame was moved; the
/// pragma's busy column alone says that the log was not truncated. The call waits the store's 5 s.
#[test]
fn a_reader_at_the_logs_end_holds_the_truncation_off() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "held-off-truncation");
    store
        .replace_history_segments("deleted", &summaries(DELETED, 8, 40))
        .unwrap();
    assert!(store.delete_session("deleted", "/project").unwrap() > 0);
    // The log's last commit: its text in the database file shows that every frame was moved.
    store
        .replace_history_segments("kept", &summaries(KEPT, 9, 40))
        .unwrap();
    assert_eq!(
        family_counts(dir.path(), KEPT).0,
        0,
        "no checkpoint has run ahead of the reader"
    );
    let reader = rusqlite::Connection::open(dir.path().join("memory.sqlite")).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let rows: i64 = reader
        .query_row("SELECT COUNT(*) FROM history_segments", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(rows, 9, "the reader's snapshot holds the last commit");

    store
        .truncate_write_ahead_log()
        .expect_err("the reader holds the truncation off");
    assert!(
        family_counts(dir.path(), KEPT).0 > 0,
        "the last commit's frames have moved into the database file"
    );
    let (database, log, _) = family_counts(dir.path(), DELETED);
    assert_eq!(database, 0, "the database file holds the deletion");
    assert!(log > 0, "the log keeps the text while the reader stands");

    reader.execute_batch("ROLLBACK").unwrap();
    store.truncate_write_ahead_log().unwrap();
    assert_text_gone(dir.path(), "behind the truncation that nothing holds off");
}

/// A checkpoint that did not run is an error too. SQLite refuses one inside an open transaction of
/// the same connection, and the method hands the refusal on. It fails a method that reports a
/// held-off truncation alone and takes every other failure for done.
#[test]
fn a_truncation_that_does_not_run_is_an_error() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "refused-truncation");
    store.execute_tag_sql_for_test("BEGIN IMMEDIATE").unwrap();
    store
        .truncate_write_ahead_log()
        .expect_err("no checkpoint runs inside the connection's own transaction");
    store.execute_tag_sql_for_test("ROLLBACK").unwrap();
    store.truncate_write_ahead_log().unwrap();
}

/// The limit of `a_deleted_sessions_text_leaves_the_database_family_at_the_next_checkpoint`.
/// SQLite's page balancing copies rows to a neighboring page and does not zero the space they leave,
/// which is no row's and so is out of a later deletion's reach. A later write of such a page
/// carries the copy into the log again. Behind the checkpoint itself, the log
/// and the shared-memory file hold none of the text; what the database file keeps is
/// printed and not asserted: one row of 17 occurrences with SQLite 3.51.3 and this seed.
#[test]
fn small_rows_leave_the_log_while_page_gaps_can_keep_copies() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "small-rows");
    let mut state = 0x9E37_79B9_7F4A_7C15_u64;
    let mut random = move |bound: u64| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state % bound
    };
    for batch in 0..30 {
        store
            .with_fenced_conn_for_test(|tx| {
                for _ in 0..12 {
                    let (session, marker) =
                        [("first", KEPT), ("deleted", DELETED), ("last", KEPT)][random(3) as usize];
                    tx.execute(
                        "INSERT OR REPLACE INTO user_hints VALUES (?1, ?2, ?3, 1)",
                        rusqlite::params![
                            session,
                            format!("m{:06}", random(1_000_000)),
                            format!("{marker} ").repeat(17),
                        ],
                    )?;
                }
                Ok(())
            })
            .unwrap();
        if batch == 15 {
            store.delete_session("first", "/project").unwrap();
        }
    }
    store.delete_session("last", "/project").unwrap();
    store.truncate_write_ahead_log().unwrap();
    let (written, ..) = family_counts(dir.path(), DELETED);
    assert!(written > 0);

    assert!(store.delete_session("deleted", "/project").unwrap() > 0);
    store.truncate_write_ahead_log().unwrap();
    let (kept, log, shared_memory) = family_counts(dir.path(), DELETED);
    println!("the database file keeps {kept} of {written} occurrences");
    assert_eq!((log, shared_memory), (0, 0));
}

/// A deleted session's note is read by nobody, and its text stays: the change feed keeps the row that wrote the note
/// and gains one for its deletion, each with the whole note. It fails a delete that takes the text out of every table.
#[test]
fn a_deleted_sessions_note_is_read_by_nobody_and_its_text_stays() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "deleted-note");
    let content = format!("{DELETED}: look at the lamp again");
    store
        .insert_note(NoteInput {
            project_path: "/project",
            route_project_root: None,
            session_id: "deleted",
            content: &content,
            surface_condition: None,
            anchor_block_id: None,
            now_ms: 1,
        })
        .unwrap();
    let read = || {
        let every_status = [
            "active",
            "pending",
            "ready",
            "surfacing",
            "surfaced",
            "dismissed",
        ];
        store
            .read_visible_notes("/project", "deleted", &every_status, 10, 0)
            .unwrap()
    };
    assert_eq!(read().len(), 1);

    assert!(store.delete_session("deleted", "/project").unwrap() > 0);
    store.truncate_write_ahead_log().unwrap();
    assert_eq!(read(), []);
    let feed = store.pull_changefeed("notes", 0, 10).unwrap().rows;
    let feed: Vec<_> = feed
        .iter()
        .map(|row| {
            let content = row.full_row_snapshot["content"].as_str().unwrap();
            (row.op.as_str(), content)
        })
        .collect();
    assert_eq!(feed, [("insert", &*content), ("tombstone", &*content)]);
    let (database, ..) = family_counts(dir.path(), DELETED);
    assert!(database >= 1, "the text stands in the database file");
}
