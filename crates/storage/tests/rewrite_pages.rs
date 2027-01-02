//! What `VACUUM` does to a store in the version of SQLite that the workspace builds: that the row ids of a table that has an
//! index stay, that no freed page tells its words, and that a kill leaves the store whole.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use rusqlite::Connection;

fn store(directory: &Path, rows: i64) -> Connection {
    let store = Connection::open(directory.join("store.db")).unwrap();
    store
        .execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA secure_delete=OFF;
             CREATE TABLE kept(id TEXT PRIMARY KEY, body BLOB) STRICT;
             CREATE TABLE numbered(id TEXT PRIMARY KEY, body TEXT);",
        )
        .unwrap();
    let insert = "INSERT INTO kept SELECT 'row-' || value, zeroblob(4000) FROM generate_rows(?1)";
    let insert = insert.replace(
        "generate_rows(?1)",
        "(WITH RECURSIVE n(value) AS (SELECT 1 UNION ALL SELECT value+1 FROM n WHERE value<?1) SELECT value FROM n)",
    );
    store.execute(&insert, [rows]).unwrap();
    store
}

const CHILD_ROOT: &str = "EIDNARA_REWRITE_PAGES_ROOT";

/// A kill at any moment of a rewrite leaves each row in its place and no file beside the store's own. Rejects a rewrite that
/// puts a new file in the store's place by steps, and one whose copy has a name.
#[test]
fn a_kill_leaves_the_store_whole() {
    let directory = tempfile::tempdir().unwrap();
    let rows = |store: &Connection| {
        let rows = "SELECT count(*), sum(rowid), sum(length(body)) FROM kept";
        let of = |row: &rusqlite::Row<'_>| Ok([row.get(0)?, row.get(1)?, row.get::<_, i64>(2)?]);
        store.query_row(rows, [], of).unwrap()
    };
    let store = store(directory.path(), 4_000);
    let before = rows(&store);
    drop(store);
    for wait in 0..12 {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "a_process_rewrites_until_it_is_killed",
                "--include-ignored",
            ])
            .env(CHILD_ROOT, directory.path())
            .env("SQLITE_TMPDIR", directory.path())
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        while !directory.path().join("began").exists() {
            assert_eq!(child.try_wait().unwrap(), None);
            std::thread::yield_now();
        }
        std::thread::sleep(Duration::from_millis(7 * wait));
        child.kill().unwrap();
        child.wait().unwrap();
        std::fs::remove_file(directory.path().join("began")).unwrap();
        let left = std::fs::read_dir(directory.path()).unwrap();
        let left: BTreeSet<_> = left.map(|entry| entry.unwrap().file_name()).collect();
        let own = ["store.db", "store.db-shm", "store.db-wal"].map(Into::into);
        assert!(left.is_subset(&BTreeSet::from(own)), "{left:?}");
        let store = Connection::open(directory.path().join("store.db")).unwrap();
        let check = store.query_row("PRAGMA integrity_check", [], |row| row.get::<_, String>(0));
        assert_eq!(
            (check.as_deref(), rows(&store)),
            (Ok("ok"), before),
            "{wait}"
        );
    }
}

#[test]
#[ignore = "the child process of the test above"]
fn a_process_rewrites_until_it_is_killed() {
    let Some(root) = std::env::var_os(CHILD_ROOT).map(PathBuf::from) else {
        return;
    };
    let store = Connection::open(root.join("store.db")).unwrap();
    std::fs::write(root.join("began"), "").unwrap();
    loop {
        storage::rewrite_pages(&store, &root, u64::MAX).unwrap();
    }
}

/// A volume without room for the copy and for the log gets nothing written, and the error says why. The store's file is a
/// sparse one of 8 TiB, which no volume of a test has twice. Rejects a rewrite that finds out on its way.
#[test]
fn a_volume_without_the_room_is_left_alone() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("store.db");
    drop(store(directory.path(), 10));
    let pages = 1_u32 << 31;
    let mut file = std::fs::read(&path).unwrap();
    let page_size = u64::from(u16::from_be_bytes([file[16], file[17]]));
    file[28..32].copy_from_slice(&pages.to_be_bytes());
    std::fs::write(&path, &file).unwrap();
    let sparse = std::fs::OpenOptions::new().write(true).open(&path).unwrap();
    sparse.set_len(u64::from(pages) * page_size).unwrap();
    let store = Connection::open(&path).unwrap();
    let refused = storage::rewrite_pages(&store, directory.path(), u64::MAX).unwrap_err();
    let said = refused.to_string();
    assert!(
        said.starts_with("the volume has less room than 177"),
        "{said}"
    );
    assert_eq!(
        store.query_row("SELECT count(*) FROM kept", [], |row| row.get(0)),
        Ok(10)
    );
}

/// The stores keep row ids of tables with a text key in memory, and SQLite's documentation lets `VACUUM` change them. Rejects
/// a version of the engine that does.
#[test]
fn the_row_ids_of_a_table_with_an_index_stay() {
    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path(), 500);
    let holes = "DELETE FROM kept WHERE rowid % 3 = 0 OR rowid < 40; INSERT INTO numbered(rowid, id) VALUES (7, 'b'), (900, 'a'), (-3, 'c');";
    store.execute_batch(holes).unwrap();
    let ids = || {
        let ids = "SELECT group_concat(rowid || id) FROM (SELECT rowid, id FROM kept ORDER BY rowid) UNION ALL
                   SELECT group_concat(rowid || id) FROM (SELECT rowid, id FROM numbered ORDER BY rowid)";
        let mut ids = store.prepare(ids).unwrap();
        let ids = ids.query_map([], |row| row.get::<_, String>(0)).unwrap();
        ids.map(Result::unwrap).collect::<Vec<_>>()
    };
    let before = ids();
    assert_eq!(
        storage::rewrite_pages(&store, directory.path(), u64::MAX),
        Ok(true)
    );
    assert_eq!(ids(), before);
}

/// A store over the caller's bound is left as it is, and a page that was freed with words in it tells them until the rewrite
/// and the log's end. A reader that holds a snapshot keeps reading what it read. Rejects a rewrite that stops at a reader.
#[test]
fn a_freed_page_tells_nothing_behind_the_rewrite() {
    let directory = tempfile::tempdir().unwrap();
    let store = store(directory.path(), 100);
    let says = "INSERT INTO numbered SELECT 'word-' || id, 'lanternquay ' || hex(body) FROM kept; DROP TABLE numbered;";
    store.execute_batch(says).unwrap();
    let file = || {
        let truncated = "PRAGMA wal_checkpoint(TRUNCATE)";
        let held: i64 = store.query_row(truncated, [], |row| row.get(0)).unwrap();
        let file = std::fs::read(directory.path().join("store.db")).unwrap();
        let holds = file.windows(11).any(|part| part == b"lanternquay");
        (held, holds)
    };
    assert_eq!(file(), (0, true));
    assert_eq!(
        storage::rewrite_pages(&store, directory.path(), 4096),
        Ok(false)
    );
    assert_eq!(file(), (0, true));

    let reader = Connection::open(directory.path().join("store.db")).unwrap();
    let count = || reader.query_row("SELECT count(*) FROM kept", [], |row| row.get::<_, i64>(0));
    reader.execute_batch("BEGIN").unwrap();
    assert_eq!(count(), Ok(100));
    store
        .busy_timeout(std::time::Duration::from_millis(50))
        .unwrap();
    assert_eq!(
        storage::rewrite_pages(&store, directory.path(), u64::MAX),
        Ok(true)
    );
    assert_eq!((count(), file().0), (Ok(100), 1));
    reader.execute_batch("COMMIT").unwrap();
    assert_eq!(file(), (0, false));
}
