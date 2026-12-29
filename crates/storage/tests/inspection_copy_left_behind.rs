//! An outside seat's probe (h94, attack, hardening): an open of a store that is ended by a signal inside its
//! inspection, and the opens that follow.
//!
//! A store whose last writer did not close it keeps its write-ahead log, and the next open inspects it on a private
//! copy: `open_sqlite` copies the database and its sidecars into a directory beside them, opens the copy and removes
//! the directory when the inspection ends. The test ends a child that opens such a store while that directory
//! stands, as SIGKILL or the kernel's out-of-memory kill ends a daemon, and then opens and closes the
//! store twice in this process. The store opens and holds every row, and the copy that the ended child made is gone:
//! the open that follows removes it. Where no open did, each such end added one whole copy of the store to the
//! directory. The second test is the control: an open that runs to its end leaves nothing.
//!
//! Found by the outside seat `outside-attack-hardening` (h94) of the portable memory interface campaign; its sweep
//! and figures stand in its finding `OUTSIDE-attack-store-copy-left-by-a-kill`.

#![cfg(all(feature = "sqlite", target_os = "linux"))]
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use lease::LeaseError;
use storage::{Isolation, StorageBackend, StorageDescriptor, StoreError, open_sqlite};

const ROOT_ENV: &str = "EIDNARA_TEST_STORAGE_INSPECTION_ROOT";
const WRITER_ROLE: &str = "a_process_writes_the_store_and_waits";
const OPENER_ROLE: &str = "a_process_opens_the_store_and_ends";
const KV_BASELINE: &str = "CREATE TABLE kv (k TEXT PRIMARY KEY, v TEXT NOT NULL);";

/// The rows the writer commits, each of [`ROW_BYTES`]: 64 MiB of log for the inspection to replay, which keeps the
/// copy in place for a tenth of a second and more.
const ROWS: usize = 64;
const ROW_BYTES: usize = 1 << 20;

/// The longest the test waits for a child's step.
const WAIT: Duration = Duration::from_secs(60);

fn descriptor(root: &Path) -> StorageDescriptor {
    StorageDescriptor {
        module_id: "test-module".into(),
        storage_namespace: "main".into(),
        isolation: Isolation::Module,
        backend: StorageBackend::Sqlite {
            path: root.join("store.db").to_string_lossy().into_owned(),
        },
    }
}

fn root_of_role() -> PathBuf {
    PathBuf::from(std::env::var_os(ROOT_ENV).expect("the store's root"))
}

/// The file whose presence says the writer has committed its rows.
fn ready_file(root: &Path) -> PathBuf {
    root.with_extension("ready")
}

/// The child role of the writer: it commits [`ROWS`] rows and then waits with the store open, so that the kill
/// that ends it leaves the write-ahead log beside the database. Where a failed test leaves it, it ends by itself.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_writes_the_store_and_waits() {
    let root = root_of_role();
    let store = open_sqlite(&descriptor(&root), KV_BASELINE).expect("the writer's open");
    let text = "v".repeat(ROW_BYTES);
    store
        .with_conn_fenced(|tx| {
            tx.execute("DELETE FROM kv", [])?;
            for row in 0..ROWS {
                tx.execute(
                    "INSERT INTO kv VALUES (?1, ?2)",
                    [format!("k-{row}").as_str(), text.as_str()],
                )?;
            }
            Ok(())
        })
        .expect("the writer's commit");
    std::fs::write(ready_file(&root), b"").expect("the ready file");
    std::thread::sleep(2 * WAIT);
}

/// The file in which the opener says how its open ended.
fn outcome_file(root: &Path) -> PathBuf {
    root.with_extension("opener")
}

/// The child role of the opener: one open of the store, and its close. It writes how the open ended: `opened`,
/// `held` where another holder of the store's lease refused it, or the refusal's words.
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_opens_the_store_and_ends() {
    let root = root_of_role();
    let outcome = match open_sqlite(&descriptor(&root), KV_BASELINE) {
        Ok(store) => {
            drop(store);
            "opened".to_owned()
        }
        Err(StoreError::Lease(LeaseError::Held { .. })) => "held".to_owned(),
        Err(error) => format!("refused: {error}"),
    };
    std::fs::write(outcome_file(&root), outcome).expect("the opener's outcome");
}

fn role(name: &str, root: &Path) -> Child {
    Command::new(std::env::current_exe().expect("this binary"))
        .args(["--ignored", "--exact", name])
        .env(ROOT_ENV, root)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .expect("a child role starts")
}

/// Leaves the store at `root` as a writer that was killed leaves it: its rows committed, and its write-ahead log
/// beside the database.
fn a_writer_is_killed(root: &Path) {
    let _ = std::fs::remove_file(ready_file(root));
    let mut writer = role(WRITER_ROLE, root);
    let deadline = Instant::now() + WAIT;
    while !ready_file(root).exists() {
        assert!(
            writer.try_wait().expect("the writer's status").is_none(),
            "the writer ended before it committed"
        );
        assert!(Instant::now() < deadline, "the writer never committed");
        std::thread::sleep(Duration::from_millis(5));
    }
    writer.kill().expect("the writer is killed");
    writer.wait().expect("the writer is reaped");
    let log = std::fs::metadata(root.join("store.db-wal")).expect("the write-ahead log");
    assert!(
        log.len() >= (ROWS * ROW_BYTES) as u64,
        "the killed writer left a log of {} bytes",
        log.len()
    );
}

/// The entries of `root` that are no member of the database's family and no lease sidecar, with the bytes each
/// holds: what a store's directory holds beside the store.
fn beside_the_store(root: &Path) -> Vec<(String, u64)> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(root).expect("the store's directory") {
        let entry = entry.expect("an entry");
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with("store.db") || name.ends_with(".lease") {
            continue;
        }
        let path = entry.path();
        let bytes = if path.is_dir() {
            std::fs::read_dir(&path)
                .map(|inner| {
                    inner
                        .flatten()
                        .filter_map(|file| file.metadata().ok())
                        .map(|metadata| metadata.len())
                        .sum()
                })
                .unwrap_or(0)
        } else {
            entry.metadata().map_or(0, |metadata| metadata.len())
        };
        found.push((name, bytes));
    }
    found.sort();
    found
}

/// Opens the store in this process, reads its rows and closes it.
fn rows_of_an_open_and_a_close(root: &Path) -> i64 {
    let store = open_sqlite(&descriptor(root), KV_BASELINE).expect("the store opens");
    let rows = store
        .with_conn(|c| c.query_row("SELECT count(*) FROM kv", [], |row| row.get(0)))
        .expect("the rows are counted");
    drop(store);
    rows
}

/// A store's directory of a test, removed with the files the roles write beside it when the test ends, also where
/// an assertion fails.
struct Root(PathBuf);

impl std::ops::Deref for Root {
    type Target = Path;

    fn deref(&self) -> &Path {
        &self.0
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
        let _ = std::fs::remove_file(ready_file(&self.0));
        let _ = std::fs::remove_file(outcome_file(&self.0));
    }
}

fn fresh_root(name: &str) -> Root {
    let root =
        std::env::temp_dir().join(format!("storage-inspection-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    Root(root)
}

#[test]
fn an_open_ended_inside_its_inspection_leaves_a_copy_that_no_later_open_removes() {
    let root = fresh_root("killed");
    // An opener that is fast enough to end before the test sees its copy is given the store again, as a killed
    // writer leaves it.
    let mut caught = false;
    for _attempt in 0..8 {
        a_writer_is_killed(&root);
        let log_bytes = std::fs::metadata(root.join("store.db-wal"))
            .expect("the write-ahead log")
            .len();
        let mut opener = role(OPENER_ROLE, &root);
        let deadline = Instant::now() + WAIT;
        // The opener is ended once its copy holds as many bytes as the log, while its inspection copies or reads it.
        while opener.try_wait().expect("the opener's status").is_none() {
            assert!(Instant::now() < deadline, "the opener never ended");
            let whole = beside_the_store(&root)
                .iter()
                .any(|(_, bytes)| *bytes >= log_bytes);
            if whole {
                caught = opener.kill().is_ok();
                break;
            }
            std::thread::sleep(Duration::from_micros(200));
        }
        opener.wait().expect("the opener is reaped");
        if caught && !beside_the_store(&root).is_empty() {
            break;
        }
        caught = false;
    }
    assert!(
        caught,
        "no opener was ended inside its inspection in 8 attempts"
    );
    let left = beside_the_store(&root);
    assert_eq!(left.len(), 1, "the ended opener's copy: {left:?}");

    // The store itself is whole: it opens, twice, and holds the writer's rows.
    assert_eq!(rows_of_an_open_and_a_close(&root), ROWS as i64);
    assert_eq!(rows_of_an_open_and_a_close(&root), ROWS as i64);

    let left = beside_the_store(&root);
    assert!(
        left.is_empty(),
        "behind two opens and closes the store's directory still holds the ended opener's copy of the store, \
         as (name, bytes): {left:?}"
    );
}

/// The control: an open behind a killed writer that runs to its end leaves nothing beside the store.
#[test]
fn an_open_that_runs_to_its_end_leaves_nothing_beside_the_store() {
    let root = fresh_root("whole");
    a_writer_is_killed(&root);
    assert_eq!(rows_of_an_open_and_a_close(&root), ROWS as i64);
    let left = beside_the_store(&root);
    assert!(left.is_empty(), "beside the store: {left:?}");
}

/// An open that meets another opener inside its inspection leaves that opener's copy to it: the other opener's
/// open ends as an open does, opened or refused for the lease that this process holds, and never with its copy
/// taken from under it. An open that swept the copies of its store before it held the store's exclusive lease
/// would take a living opener's copy.
#[test]
fn an_open_beside_a_living_inspection_leaves_that_openers_copy() {
    let root = fresh_root("living");
    let mut beside = 0;
    for _attempt in 0..64 {
        a_writer_is_killed(&root);
        let _ = std::fs::remove_file(outcome_file(&root));
        let mut opener = role(OPENER_ROLE, &root);
        let deadline = Instant::now() + WAIT;
        // This process opens the store again and again while the child's copy stands beside it.
        while opener.try_wait().expect("the opener's status").is_none() {
            assert!(Instant::now() < deadline, "the opener never ended");
            if beside_the_store(&root).is_empty() {
                std::thread::sleep(Duration::from_micros(200));
                continue;
            }
            drop(open_sqlite(&descriptor(&root), KV_BASELINE));
            if opener.try_wait().expect("the opener's status").is_none() {
                beside += 1;
            }
        }
        let status = opener.wait().expect("the opener is reaped");
        let outcome = std::fs::read_to_string(outcome_file(&root)).unwrap_or_default();
        assert!(
            status.success() && (outcome == "opened" || outcome == "held"),
            "an open beside the opener's inspection ended the opener's open: {status:?}, {outcome:?}"
        );
        if beside > 0 {
            break;
        }
    }
    assert!(
        beside > 0,
        "no open ran beside a living inspection in 64 attempts"
    );
    assert_eq!(rows_of_an_open_and_a_close(&root), ROWS as i64);
    let left = beside_the_store(&root);
    assert!(left.is_empty(), "beside the store: {left:?}");
}

/// An inspection keeps the store's exclusive lease, under which an open sweeps, from every other opener until its
/// copy is gone. The test asks for that lease again and again beside a living opener's copy: it is refused while
/// the copy stands, and once it is granted nothing stands beside the store. An inspection that gave its shared
/// lease back when the copy was made, and read the copy under none, would have the copy swept under its read.
#[test]
fn an_inspection_keeps_the_exclusive_lease_from_others_until_its_copy_is_gone() {
    let root = fresh_root("leased");
    let leases = lease::FileLeaseStore::new(&*root).expect("the store's leases");
    let key = lease::LeaseKey::new("test-module", "sqlite", "main/store.db");
    let mut refused_beside = 0;
    for _attempt in 0..8 {
        a_writer_is_killed(&root);
        let _ = std::fs::remove_file(outcome_file(&root));
        let mut opener = role(OPENER_ROLE, &root);
        let deadline = Instant::now() + WAIT;
        while opener.try_wait().expect("the opener's status").is_none() {
            assert!(Instant::now() < deadline, "the opener never ended");
            if beside_the_store(&root).is_empty() {
                std::thread::sleep(Duration::from_micros(200));
                continue;
            }
            match leases.acquire(&key) {
                Err(LeaseError::Held { .. }) => {
                    if !beside_the_store(&root).is_empty() {
                        refused_beside += 1;
                    }
                    std::thread::sleep(Duration::from_micros(200));
                }
                granted => {
                    let _exclusive = granted.expect("the store's lease");
                    let beside = beside_the_store(&root);
                    if !beside.is_empty() {
                        let _ = opener.kill();
                        let _ = opener.wait();
                        panic!(
                            "the exclusive lease was granted beside a living opener's copy: {beside:?}"
                        );
                    }
                }
            }
        }
        let status = opener.wait().expect("the opener is reaped");
        let outcome = std::fs::read_to_string(outcome_file(&root)).unwrap_or_default();
        assert!(
            status.success() && (outcome == "opened" || outcome == "held"),
            "the opener's open ended: {status:?}, {outcome:?}"
        );
        if refused_beside > 0 {
            break;
        }
    }
    assert!(
        refused_beside > 0,
        "the lease was never asked for beside a living inspection in 8 attempts"
    );
    assert_eq!(rows_of_an_open_and_a_close(&root), ROWS as i64);
}

fn family_of(root: &Path) -> Vec<(String, Vec<u8>)> {
    [
        "store.db",
        "store.db-wal",
        "store.db-shm",
        "store.db-journal",
    ]
    .into_iter()
    .filter_map(|name| Some((name.to_owned(), std::fs::read(root.join(name)).ok()?)))
    .collect()
}

/// An open whose copy the system refuses says which store's file it could not copy and how many bytes the copy needed,
/// and leaves the store as it was. A file-size limit far below the family's bytes, set by the shell that becomes the
/// opener, stands for a disk with no room: with SIGXFSZ ignored the write past it fails as a full disk's does.
#[test]
fn an_open_whose_copy_is_refused_names_the_stores_file_and_the_bytes_it_needed() {
    let root = fresh_root("refused");
    a_writer_is_killed(&root);
    let family = family_of(&root);
    let needed: usize = family.iter().map(|(_, bytes)| bytes.len()).sum();

    let status = Command::new("sh")
        .args([
            "-c",
            r#"trap '' XFSZ && ulimit -f 1024 && exec "$0" --ignored --exact "$1""#,
        ])
        .arg(std::env::current_exe().expect("this binary"))
        .arg(OPENER_ROLE)
        .env(ROOT_ENV, &*root)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("the limited opener runs");
    assert!(status.success(), "the limited opener: {status:?}");
    let outcome = std::fs::read_to_string(outcome_file(&root)).expect("the opener's outcome");
    let database = root.join("store.db").display().to_string();
    assert!(
        outcome.contains(&database) && outcome.contains(&format!(" {needed} bytes")),
        "the refused open names neither the store's file {database} nor the {needed} bytes its copy needed: \
         {outcome:?}"
    );
    assert!(
        outcome.starts_with("refused: storage io: ")
            && outcome.contains("File too large (os error 27)"),
        "the refusal keeps its class and the system's words: {outcome:?}"
    );
    assert_eq!(
        outcome,
        format!(
            "refused: storage io: {database} needs a copy of {needed} bytes beside it to be inspected: \
             File too large (os error 27)"
        ),
        "the refusal's line holds the path, the count and the system's words, and nothing of the store"
    );

    let left = beside_the_store(&root);
    assert!(left.is_empty(), "beside the store: {left:?}");
    assert!(
        family_of(&root) == family,
        "the refused open changed the store's bytes"
    );
    assert_eq!(rows_of_an_open_and_a_close(&root), ROWS as i64);
}
