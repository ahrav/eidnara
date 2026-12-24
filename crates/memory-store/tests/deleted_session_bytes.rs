//! What the memory store's files hold of a session's text behind its deletion, read as bytes and
//! not through SQLite.

use std::path::Path;

use memory_store::{MemoryStore, StoredHistorySegment};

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
/// This is no claim about every session: rows that share a page can leave copies (the next test), and
/// a note's text stays in the change feed and the command ledger.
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

/// The limit of the test above. SQLite's page balancing copies rows to a neighboring page and does not
/// zero the space they leave, which is no row's and so is out of a later deletion's reach. A later
/// write of such a page carries the copy into the log again. Behind the checkpoint itself, the log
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
