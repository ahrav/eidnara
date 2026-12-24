//! Prototype: a store of this crate behind the states a power cut may leave of its files.
//!
//! The harness is the kernel crate's `tests/support/power_cut.rs`: it records one run of a child role under
//! `strace`, rebuilds the states a cut may leave behind each of its file operations (`kill`, `bytes`, `names`,
//! `dir`, `unsynced`), and runs a second child role on each.
//!
//! The run here is a first open of a store with a one-table baseline, three fenced writes and a close, and the
//! same again on the files it left. Behind each state the check role opens the store and answers what it fails
//! to do: open, hold a row whose write the run had been answered before the cut, take a write, open again, and
//! hold that write.

#![cfg(all(target_os = "linux", feature = "sqlite"))]
#![forbid(unsafe_code)]

#[path = "../../kernel/tests/support/power_cut.rs"]
mod power_cut;

use storage::{Isolation, StorageBackend, StorageDescriptor, StoreError, open_sqlite};

const RUN_ROLE: &str = "a_process_writes_rows_and_ends";
const CHECK_ROLE: &str = "a_process_opens_a_store_behind_a_cut";
const BASELINE: &str = "CREATE TABLE kv (k TEXT PRIMARY KEY, v TEXT NOT NULL);";

fn descriptor() -> StorageDescriptor {
    let database = power_cut::root().join("main.sqlite");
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
        let store = open_sqlite(&descriptor(), BASELINE).expect("an open");
        power_cut::acknowledge("open");
        for key in ["a", "b", "c"] {
            let key = format!("{round}-{key}");
            store
                .with_conn_fenced(|tx| {
                    tx.execute(
                        "INSERT INTO kv VALUES (?1, ?2)",
                        rusqlite::params![key, "x".repeat(3000)],
                    )
                })
                .expect("a write");
            power_cut::acknowledge(&format!("row {key} written"));
        }
        drop(store);
        power_cut::acknowledge("closed");
    }
}

fn keys(store: &storage::SqliteStore) -> Result<Vec<String>, StoreError> {
    store.with_conn(|conn| {
        conn.prepare("SELECT k FROM kv")?
            .query_map([], |row| row.get(0))?
            .collect()
    })
}

/// What the store fails to do on the files behind a cut, given the lines the run was answered before it.
fn faults_behind_the_cut(acknowledged: &str) -> Vec<String> {
    let mut faults = Vec::new();
    let store = match open_sqlite(&descriptor(), BASELINE) {
        Ok(store) => store,
        Err(error) => return vec![format!("REFUSED open: {error}")],
    };
    match keys(&store) {
        Ok(held) => {
            for (key, _) in power_cut::answered(acknowledged, "row") {
                if !held.iter().any(|held| held == key) {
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
    match open_sqlite(&descriptor(), BASELINE).and_then(|store| keys(&store)) {
        Ok(held) if held.iter().any(|held| held == "behind-the-cut") => {}
        Ok(_) => faults.push("LOST row written behind the cut".to_owned()),
        Err(error) => faults.push(format!("REFUSED second open: {error}")),
    }
    faults
}

/// The child role behind each state: its answer is `OK` or one line for each fault.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_opens_a_store_behind_a_cut() {
    power_cut::answer(faults_behind_the_cut(&power_cut::acknowledged()));
}

#[test]
fn the_states_a_power_cut_may_leave_open_and_hold_what_the_run_was_answered() {
    power_cut::check_the_states(RUN_ROLE, CHECK_ROLE);
}
