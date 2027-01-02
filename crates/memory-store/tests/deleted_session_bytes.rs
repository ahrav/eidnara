//! What the memory store's files hold of a session's text behind its deletion, read as bytes and
//! not through SQLite.

use std::path::Path;
use std::time::{Duration, Instant};

use memory_store::memory_capture::{CaptureEnqueue, CaptureSource};
use memory_store::{MemoryStore, MemoryStoreError, NoteInput, StoreError, StoredHistorySegment};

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
/// (`small_rows_leave_the_log_while_page_gaps_can_keep_copies`), and a note's last text stays in the
/// change feed and, for a note that an authority seed carried, the seed's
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
    assert!(truncates(&store), "the delete asks for the checkpoint");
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

/// A store that no pass of this build has seen holds each text that its notes ever had. The first call takes all but
/// the newest row of each note, a deleted one's among them, and leaves the feed's rows, their order and its highest
/// number. Of the note tool's answers it cuts those with other words than the note has. The rest stays as it is: one
/// with the note's own words, an error, one that a session's delete emptied, and one that is no JSON, which does not stop
/// the call. The next call finds nothing and writes nothing. It fails a call that takes the rows written since the open
/// alone, one that empties each row, one that reads each answer as JSON, one that compares an answer up to a NUL, and one
/// that looks for an answer's words in all notes.
#[test]
fn the_replaced_texts_of_an_earlier_builds_notes_go_at_the_first_call() {
    const LAST: &str = "maple-ridge-1186";
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "replaced-notes");
    let write = |session_id: &str, content: &str, surface_condition: Option<&str>| {
        let note = store.insert_note(NoteInput {
            project_path: "/project",
            route_project_root: None,
            session_id,
            content,
            surface_condition,
            anchor_block_id: None,
            now_ms: 1,
        });
        note.unwrap().id
    };
    let edit = |id: i64, content: &str| {
        let edited =
            store.update_note_cas("/project", id, "active", 0, Some(content), None, None, 2);
        assert!(matches!(
            edited,
            Ok(memory_store::NoteCasOutcome::Applied(_))
        ));
    };
    let [edited, deleted] = ["kept", "deleted"].map(|session| write(session, DELETED, None));
    let with_nul = format!("{KEPT}\0 {KEPT}");
    let plain = write("kept", &with_nul, None);
    let conditioned = write("kept", KEPT, Some("the ice breaks"));
    edit(edited, KEPT);
    edit(deleted, LAST);
    store.delete_session("deleted", "/project").unwrap();
    assert_eq!([edited, deleted, plain, conditioned], [1, 2, 3, 4]);
    let told = |said: String| {
        let content = serde_json::json!([{"type": "text", "text": said}]);
        serde_json::json!({"content": content, "isError": false}).to_string()
    };
    let created = |condition: &str| {
        let waits = "Created conditional note #4. It waits:";
        told(format!(
            "{waits}\n- Content: {KEPT}\n- Condition: {condition}"
        ))
    };
    let as_it_is = |answer: String| (answer.clone(), answer);
    let answers = [
        (
            told(format!("Updated note #1: {DELETED}")),
            told("Updated note #1.".to_owned()),
        ),
        as_it_is(told(format!("Updated note #1: {KEPT}"))),
        // SQLite's text functions end at a NUL, and the note's own words stand ahead of this one.
        (
            told(format!("Updated note #1: {KEPT}\0 {DELETED}")),
            told("Updated note #1.".to_owned()),
        ),
        // Another note has these words now.
        (
            told(format!("Updated note #2: {KEPT}")),
            told("Updated note #2.".to_owned()),
        ),
        as_it_is(told(format!("Updated note #3: {with_nul}"))),
        as_it_is(told("Saved session note #3.".to_owned())),
        as_it_is(created("the ice breaks")),
        (
            created("the ice holds"),
            told("Created conditional note #4. It waits.".to_owned()),
        ),
        as_it_is(told("Error: note #1 changed".to_owned()).replace("false", "true")),
        as_it_is(String::new()),
        as_it_is("{".to_owned()),
    ];
    for (at, (answer, _)) in answers.iter().enumerate() {
        let insert = "INSERT INTO facade_mutation_ledger VALUES ('kept', 'eidnara_note', 'update', ?1, ?2, 1)";
        let row = rusqlite::params![at.to_string(), answer.as_bytes()];
        store
            .with_fenced_conn_for_test(|tx| tx.execute(insert, row))
            .unwrap();
    }
    drop(store);

    let store = MemoryStore::open_for_test(dir.path(), "replaced-notes");
    let feed = || store.pull_changefeed("notes", 0, 100).unwrap().rows;
    let places = || -> Vec<_> {
        let rows = feed().into_iter();
        rows.map(|row| (row.feed_seq, row.op, row.module_row_id))
            .collect()
    };
    let (found, ahead) = (family_counts(dir.path(), DELETED), places());
    assert!(found.0 > 0, "the search finds the replaced texts");
    assert_eq!(store.drop_replaced_note_texts().unwrap(), 3);
    let a_minute = Duration::from_secs(60);
    assert!(store.truncate_cleared_captures(a_minute).unwrap());
    assert_text_gone(
        dir.path(),
        "behind the first call and the truncation that it asks for",
    );
    assert_eq!(places(), ahead);
    let texts: Vec<_> = (feed().iter())
        .map(|row| row.full_row_snapshot["content"].as_str().map(str::to_owned))
        .collect();
    let [kept, last] = [KEPT, LAST].map(|text| Some(text.to_owned()));
    assert_eq!(
        texts,
        [None, None, Some(with_nul), kept.clone(), kept, None, last]
    );
    let kept: Vec<Vec<u8>> = store
        .with_conn_for_test(|conn| {
            let answers = "SELECT response_json FROM facade_mutation_ledger
                            ORDER BY CAST(command_id AS INTEGER)";
            conn.prepare(answers)?
                .query_map([], |row| row.get(0))?
                .collect()
        })
        .unwrap();
    assert_eq!(kept, answers.map(|(_, left)| left.into_bytes()));

    assert_eq!(store.drop_replaced_note_texts().unwrap(), 0);
    let log = std::fs::metadata(dir.path().join("memory.sqlite-wal"));
    assert_eq!(log.unwrap().len(), 0);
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

/// A truncation counts where the store's own log stands under its name and is empty behind it, and else the call is an error
/// and the mark stays: with no file there, with another one that holds bytes, with another empty one, and with a FIFO, on
/// which the call does not wait. It fails a truncation that counts as soon as SQLite has run it, and one that takes another
/// file for the log. It does not tell a log that was synced from one that was not.
#[test]
fn a_truncation_whose_log_is_not_shown_empty_stays_owed() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "unsynced-truncation");
    queue(&store, "/project", "Keep the walnut on the list.", 1);
    let dropped = store.drop_unprepared_captures("/project", "pi", false, None, 2);
    assert_eq!(dropped.unwrap().count, 1);
    let [log, aside] = ["memory.sqlite-wal", "aside"].map(|name| dir.path().join(name));
    std::fs::rename(&log, &aside).unwrap();
    for name in ["no file", "one with bytes", "an empty one", "a FIFO"] {
        match name {
            "one with bytes" => std::fs::write(&log, "frames").unwrap(),
            "an empty one" => std::fs::write(&log, "").unwrap(),
            "a FIFO" => {
                let made = std::process::Command::new("mkfifo").arg(&log).status();
                assert!(made.unwrap().success());
            }
            _ => (),
        }
        store.truncate_write_ahead_log().expect_err(name);
        let length = std::fs::metadata(&aside).unwrap().len();
        assert_eq!(length, 0, "SQLite ran the truncation beside {name}");
        let _ = std::fs::remove_file(&log);
    }
    std::fs::rename(&aside, &log).unwrap();
    assert!(truncates(&store), "it is owed still");
    assert!(!truncates(&store));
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

/// A deadline further off than SQLite's own timeout can hold, which is 2^31 milliseconds, truncates a free log as any
/// other does. It rejects a wait that is handed to the engine as a number of milliseconds, where the call panics.
#[test]
fn a_truncation_with_a_distant_deadline_runs() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "distant-deadline");
    store
        .replace_history_segments("kept", &summaries(KEPT, 1, 1))
        .unwrap();
    assert!(family_counts(dir.path(), KEPT).1 > 0);
    let in_thirty_days = Instant::now() + Duration::from_secs(30 * 24 * 60 * 60);
    store.truncate_log(Some(in_thirty_days)).unwrap();
    assert_eq!(family_counts(dir.path(), KEPT).1, 0);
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

/// Nothing else uses the store, so a minute bounds no wait but one of a loaded machine.
fn truncates(store: &MemoryStore) -> bool {
    store
        .truncate_cleared_captures(Duration::from_secs(60))
        .unwrap()
}

/// Queues `text` in the queue of `project` on Pi and answers the source's job.
fn queue(store: &MemoryStore, project: &str, text: &str, now_ms: i64) -> String {
    let source = CaptureSource {
        project,
        harness: "pi",
        session_id: project,
        message_id: "message",
        role: "user",
        text,
    };
    match store.enqueue_memory_capture(source, now_ms).unwrap() {
        CaptureEnqueue::Accepted { job_id, .. } => job_id,
        CaptureEnqueue::Full | CaptureEnqueue::ProjectMismatch => panic!("not queued"),
    }
}

/// A dropped message stands in the database file and in the log, the latter behind an extraction's dispatch, which writes
/// the row's page again. The truncation behind the drop takes it out of both. One source alone: small rows can keep
/// copies in page gaps (`small_rows_leave_the_log_while_page_gaps_can_keep_copies`). It fails a checkpoint that moves the
/// frames and leaves the log as it is.
#[test]
fn a_dropped_text_leaves_the_files() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "dropped-text");
    let job = queue(
        &store,
        "/project",
        &format!("Keep {DELETED} off the list."),
        1,
    );
    store.truncate_write_ahead_log().unwrap();
    let row = store.capture_row_for_test("/project", &job);
    assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
    let dropped = store.drop_unprepared_captures("/project", "pi", false, None, 2);
    assert_eq!(dropped.unwrap().count, 1);
    assert_a_drop_leaves_no_marker(&store, dir.path());
}

/// The same of a frozen plan that is longer than a page and alone holds the marker. A commit that failed writes the row's
/// pages again.
#[test]
fn a_dropped_plan_leaves_the_files() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "dropped-plan");
    let job = queue(&store, "/project", "Keep the walnut on the list.", 1);
    let row = store.capture_row_for_test("/project", &job);
    assert!(store.begin_memory_capture_attempt(row, 0).unwrap());
    let plan = format!("[\"{}{DELETED}\"]", "walnut ".repeat(1_000));
    let kept = store.prepare_memory_capture(row, &plan).unwrap();
    assert_eq!(kept.as_deref(), Some(&*plan));
    store.truncate_write_ahead_log().unwrap();
    store
        .retain_memory_capture_plan(row, (&plan, 1), "kernel_write_failed", 0)
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(60);
    let dropped = store.drop_prepared_captures(("/project", "pi"), None, &|_| true, 2, deadline);
    assert_eq!(dropped.unwrap().unwrap().count, 1);
    assert_a_drop_leaves_no_marker(&store, dir.path());
}

/// A text that an earlier release stored beside its summaries, here in a stored block of DEFLATE, so that the search reads
/// it. Its deletion asks for the truncation, and one that finds none left asks for none. It fails a deletion that leaves
/// the log to another write, and a mark at each call.
#[test]
fn an_old_text_beside_the_summaries_leaves_the_files() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "old-text");
    let insert = "INSERT INTO chunk_transcripts(session_id,history_segment_seq,start_ordinal,end_ordinal,transcript_deflate,created_at_ms)
                  VALUES ('old',1,1,1,?1,1)";
    let length = u16::try_from(DELETED.len()).unwrap();
    let mut stored = vec![1];
    stored.extend(length.to_le_bytes());
    stored.extend((!length).to_le_bytes());
    stored.extend(DELETED.as_bytes());
    let planted = store.with_fenced_conn_for_test(|tx| tx.execute(insert, [&stored]));
    assert_eq!(planted.unwrap(), 1);
    assert!(!truncates(&store));
    assert_eq!(store.delete_some_old_texts().unwrap(), 1);
    assert!(family_counts(dir.path(), DELETED).1 > 0);
    assert!(truncates(&store));
    assert_text_gone(dir.path(), "behind the deletion and its truncation");
    assert_eq!(store.delete_some_old_texts().unwrap(), 0);
    assert!(!truncates(&store));
}

fn assert_a_drop_leaves_no_marker(store: &MemoryStore, dir: &Path) {
    let (database, log, _) = family_counts(dir, DELETED);
    assert!(
        database > 0 && log > 0,
        "the search finds the marker in both files behind the drop: {database}, {log}"
    );

    assert!(truncates(store));
    assert_text_gone(dir, "behind the drop and the truncation that it asks for");
}

/// The mark goes by the text that a write cleared. A sweep that expires a message leaves it, and so does an enqueue of
/// another project that expires one, though the next sweep has nothing to do and answers zero. Where nothing was cleared,
/// and behind a truncation, no mark stands and the log keeps its length. It fails a mark by the sweep's count, one at
/// every prune, and a truncation inside the enqueue.
#[test]
fn the_truncation_goes_by_what_was_cleared() {
    const HOUR_MS: i64 = 60 * 60 * 1000;
    const EXPIRED_AT: i64 = 31 * 24 * HOUR_MS;
    for by_an_enqueue in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let store = MemoryStore::open_for_test(dir.path(), "expired-text");
        let log_bytes = || {
            std::fs::metadata(dir.path().join("memory.sqlite-wal"))
                .unwrap()
                .len()
        };
        let truncates_nothing = |when: &str| {
            let bytes = log_bytes();
            assert!(bytes > 0, "{when}");
            assert!(!truncates(&store), "{when}");
            assert_eq!(log_bytes(), bytes, "{when}");
        };
        queue(
            &store,
            "/project",
            &format!("Keep {DELETED} off the list."),
            1,
        );
        truncates_nothing("behind an enqueue alone");
        assert_eq!(
            store.sweep_memory_captures(EXPIRED_AT - HOUR_MS).unwrap(),
            0
        );
        truncates_nothing("behind the first sweep, which expires nothing");
        if by_an_enqueue {
            queue(&store, "/other", "Keep the walnut on the list.", EXPIRED_AT);
            assert_eq!(store.sweep_memory_captures(EXPIRED_AT).unwrap(), 0);
        } else {
            assert_eq!(store.sweep_memory_captures(EXPIRED_AT).unwrap(), 1);
        }
        assert_eq!(store.unprepared_in_queue("/project", "pi").unwrap().0, 0);
        let (_, log, _) = family_counts(dir.path(), DELETED);
        assert!(log > 0, "the log holds the expired text until a truncation");

        assert!(truncates(&store));
        assert_text_gone(
            dir.path(),
            "behind the expiry and the truncation that it asks for",
        );
        queue(
            &store,
            "/third",
            "Keep the maple on the list.",
            EXPIRED_AT + 1,
        );
        truncates_nothing("behind the truncation");
        assert_eq!(
            store.sweep_memory_captures(EXPIRED_AT + HOUR_MS).unwrap(),
            0
        );
        truncates_nothing("behind a sweep that looked for expired messages and found none");
    }
}

/// The sweep expires a message and then fails at the deletion of an older row, so its write is rolled back. The mark stands
/// all the same: it is set inside the write. It fails a mark that is set behind the commit, which a truncation in between
/// would miss.
#[test]
fn a_write_sets_the_mark_ahead_of_its_commit() {
    const HOUR_MS: i64 = 60 * 60 * 1000;
    const LATER: i64 = 70 * 24 * HOUR_MS;
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "mark-in-the-write");
    queue(&store, "/project", "Keep the walnut on the list.", 1);
    let dropped = store.drop_unprepared_captures("/project", "pi", false, None, 2);
    assert_eq!(dropped.unwrap().count, 1);
    queue(&store, "/other", "Keep the maple on the list.", 3);
    assert_eq!(store.sweep_memory_captures(LATER).unwrap(), 0);
    store
        .execute_tag_sql_for_test(
            "CREATE TRIGGER kept BEFORE DELETE ON memory_capture_jobs
             BEGIN SELECT RAISE(ABORT, 'kept'); END",
        )
        .unwrap();
    assert!(truncates(&store), "the drop's own mark is taken");
    assert!(!truncates(&store));

    store.sweep_memory_captures(LATER + HOUR_MS).unwrap_err();
    assert_eq!(store.unprepared_in_queue("/other", "pi").unwrap().0, 1);
    assert!(truncates(&store));
}

/// A reader of another process holds the log through a drop and past the end of the store, as past a daemon that was
/// killed. The next store knows from the log it opens over that a truncation is owed. It fails a mark that begins clear at
/// each start.
#[test]
fn a_store_that_opens_over_a_log_truncates_it() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "inherited-log");
    queue(
        &store,
        "/project",
        &format!("Keep {DELETED} off the list."),
        1,
    );
    let reader = rusqlite::Connection::open(dir.path().join("memory.sqlite")).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let count = "SELECT COUNT(*) FROM memory_capture_jobs";
    let read: i64 = reader.query_row(count, [], |row| row.get(0)).unwrap();
    assert_eq!(read, 1);
    let dropped = store.drop_unprepared_captures("/project", "pi", false, None, 2);
    assert_eq!(dropped.unwrap().count, 1);
    drop(store);

    let store = MemoryStore::open_for_test(dir.path(), "inherited-log");
    reader.execute_batch("ROLLBACK").unwrap();
    let (_, log, _) = family_counts(dir.path(), DELETED);
    assert!(log > 0, "the log holds the text past the restart");
    assert!(truncates(&store));
    assert_text_gone(dir.path(), "behind the first truncation of the next store");
}

/// A call that finds the store's own connection taken answers `Deadline` while it is still taken, and leaves the mark. The
/// connection is given back behind the answer alone, so a wait with no limit never answers: the minute then ends the test
/// and gives the connection back, for the threads to end. It fails a limit on another process's locks alone, also one
/// that answers the same error once the connection is free.
#[test]
fn a_truncation_waits_for_the_connection_within_its_limit() {
    let dir = tempfile::tempdir().unwrap();
    let store = MemoryStore::open_for_test(dir.path(), "taken-connection");
    queue(&store, "/project", "Keep the walnut on the list.", 1);
    let dropped = store.drop_unprepared_captures("/project", "pi", false, None, 2);
    assert_eq!(dropped.unwrap().count, 1);
    let (taken, is_taken) = std::sync::mpsc::channel();
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (answer, answered) = std::sync::mpsc::channel();
    std::thread::scope(|scope| {
        let store = &store;
        scope.spawn(move || {
            store.with_conn_for_test(|_| {
                taken.send(()).unwrap();
                let _ = released.recv();
                Ok(())
            })
        });
        is_taken.recv().unwrap();
        scope.spawn(move || {
            let _ = answer.send(store.truncate_cleared_captures(Duration::from_millis(20)));
        });
        let refused = answered.recv_timeout(Duration::from_secs(60));
        drop(release);
        assert!(
            matches!(
                refused,
                Ok(Err(MemoryStoreError::Store(StoreError::Deadline)))
            ),
            "while the connection was taken: {refused:?}"
        );
    });
    assert!(truncates(&store));
}
