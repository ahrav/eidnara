//! A store of this crate behind the states a power cut may leave of its files.
//!
//! The crate `power-cut` records one run of a child role under `strace`, rebuilds the states a cut may leave
//! behind each of its file operations (`kill`, `bytes`, `names`, `dir`, `unsynced`), and runs a second child role
//! on each.
//!
//! The first run is a first open of a store with a one-table baseline that makes the store's directory and the one
//! above it, three fenced writes and a close, and the
//! same again on the files it left. Behind each state the check role opens the store and answers what it fails
//! to do: open, hold a row whose write the run had been answered before the cut, take a write, open again, and
//! hold that write.
//!
//! The second run finds its directory made and not synced, as an opener that ended between the two leaves it, and
//! takes one write there.

#![cfg(all(target_os = "linux", feature = "sqlite"))]
#![forbid(unsafe_code)]

use std::os::unix::fs::DirBuilderExt as _;
use std::path::{Path, PathBuf};

use storage::{Isolation, SqliteStore, StorageBackend, StorageDescriptor, StoreError, open_sqlite};

const RUN_ROLE: &str = "a_process_writes_rows_and_ends";
const CHECK_ROLE: &str = "a_process_opens_a_store_behind_a_cut";
const FOUND_DIRECTORY_RUN_ROLE: &str = "a_process_finds_an_unsynced_directory_and_writes_a_row";
const FOUND_DIRECTORY_CHECK_ROLE: &str = "a_process_opens_the_found_directory_behind_a_cut";
const BASELINE: &str = "CREATE TABLE kv (k TEXT PRIMARY KEY, v TEXT NOT NULL);";

/// The store of the first run stands two levels below the harness's directory, so its first open makes two
/// directories: an open that syncs the holder of the lower one alone loses the upper one.
fn nested_directory() -> PathBuf {
    power_cut::root().join("module")
}

fn descriptor(directory: &Path) -> StorageDescriptor {
    let database = directory.join("main.sqlite");
    StorageDescriptor {
        module_id: "test-module".into(),
        storage_namespace: "main".into(),
        isolation: Isolation::Module,
        backend: StorageBackend::Sqlite {
            path: database.to_string_lossy().into_owned(),
        },
    }
}

/// The child role under the trace: two rounds of an open, three fenced writes of about 3 KiB each, and a close.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_writes_rows_and_ends() {
    for round in ["first", "second"] {
        let store = open_sqlite(&descriptor(&nested_directory()), BASELINE).expect("an open");
        power_cut::acknowledge("open");
        for key in ["a", "b", "c"] {
            write_row(&store, &format!("{round}-{key}"));
        }
        drop(store);
        power_cut::acknowledge("closed");
    }
}

fn write_row(store: &SqliteStore, key: &str) {
    store
        .with_conn_fenced(|tx| {
            tx.execute(
                "INSERT INTO kv VALUES (?1, ?2)",
                rusqlite::params![key, value(key)],
            )
        })
        .expect("a write");
    power_cut::acknowledge(&format!("row {key} written"));
}

/// The child role under the trace: the store's directory made with no sync, an open there, one write, and a close.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_finds_an_unsynced_directory_and_writes_a_row() {
    let directory = power_cut::root();
    std::fs::DirBuilder::new()
        .mode(0o700)
        .create(&directory)
        .expect("the store's directory");
    let store = open_sqlite(&descriptor(&directory), BASELINE).expect("an open");
    write_row(&store, "found");
    drop(store);
    power_cut::acknowledge("closed");
}

fn value(key: &str) -> String {
    key.repeat(3000 / key.len())
}

fn rows(store: &SqliteStore) -> Result<Vec<(String, String)>, StoreError> {
    store.with_conn(|conn| {
        conn.prepare("SELECT k, v FROM kv")?
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect()
    })
}

/// What the store fails to do on the files behind a cut, given the lines the run was answered before it.
fn faults_behind_the_cut(directory: &Path, acknowledged: &str) -> Vec<String> {
    let mut faults = Vec::new();
    let store = match open_sqlite(&descriptor(directory), BASELINE) {
        Ok(store) => store,
        Err(error) => return vec![format!("REFUSED open: {error}")],
    };
    match rows(&store) {
        Ok(held) => {
            for (key, _) in power_cut::answered(acknowledged, "row") {
                if !held.contains(&(key.to_owned(), value(key))) {
                    faults.push(format!("LOST row {key}"));
                }
            }
        }
        Err(error) => faults.push(format!("UNREAD rows: {error}")),
    }
    let written = store.with_conn_fenced(|tx| {
        tx.execute(
            "INSERT OR REPLACE INTO kv VALUES ('behind-the-cut', 'x')",
            [],
        )
    });
    if let Err(error) = written {
        faults.push(format!("REFUSED write: {error}"));
    }
    drop(store);
    match open_sqlite(&descriptor(directory), BASELINE).and_then(|store| rows(&store)) {
        Ok(held) if held.contains(&("behind-the-cut".to_owned(), "x".to_owned())) => {}
        Ok(_) => faults.push("LOST row written behind the cut".to_owned()),
        Err(error) => faults.push(format!("REFUSED second open: {error}")),
    }
    faults
}

/// The child role behind each state: its answer is `OK` or one line for each fault.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_opens_a_store_behind_a_cut() {
    power_cut::answer(faults_behind_the_cut(
        &nested_directory(),
        &power_cut::acknowledged(),
    ));
}

/// The child role behind each state of the second run.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_opens_the_found_directory_behind_a_cut() {
    power_cut::answer(faults_behind_the_cut(
        &power_cut::root(),
        &power_cut::acknowledged(),
    ));
}

#[test]
fn the_states_a_power_cut_may_leave_open_and_hold_what_the_run_was_answered() {
    power_cut::check_the_states(RUN_ROLE, CHECK_ROLE, 1);
}

/// An open that syncs the holders of the directories it made alone fails here.
#[test]
fn the_states_behind_a_directory_the_open_found_hold_what_the_run_was_answered() {
    power_cut::check_the_states(FOUND_DIRECTORY_RUN_ROLE, FOUND_DIRECTORY_CHECK_ROLE, 1);
}
