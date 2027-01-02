//! Integration tests for kernel open, fencing, identity refusal, and file modes.
//!
//! Tests verify that conclusive mismatches are refused, inconclusive or
//! foreign families remain untouched, and each successful reopen advances the
//! writer fence.

use kernel::schema::{
    KERNEL_APPLICATION_ID, apply_kernel_connection_profile, apply_kernel_schema,
    kernel_schema_digest,
};
#[cfg(feature = "test-support")]
use kernel::sqlite_runtime::SqliteEngineIdentity;
use kernel::sqlite_runtime::{DIRECT_FORMAT_EPOCH, compute_marker_digest};
use kernel::{KernelError, KernelStore, OpenPhase};
use rusqlite::{Connection, OpenFlags};
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt as _;
use std::path::{Path, PathBuf};

const INCARNATION: &str = "0123456789abcdef0123456789abcdef";

fn core_path(root: &Path) -> PathBuf {
    root.join("kernel.sqlite")
}

fn inspect<T>(root: &Path, query: impl FnOnce(&Connection) -> T) -> T {
    let conn = Connection::open_with_flags(core_path(root), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("open read-only inspection connection");
    query(&conn)
}

fn seed_kernel(root: &Path) -> Connection {
    fs::create_dir_all(root).unwrap();
    let mut conn = Connection::open(core_path(root)).unwrap();
    apply_kernel_connection_profile(&mut conn, 5_000).unwrap();
    apply_kernel_schema(&mut conn, INCARNATION, 1_000).unwrap();
    conn
}

fn marker_digest(epoch: i64, schema_digest: &str) -> String {
    compute_marker_digest(epoch, INCARNATION, schema_digest, 1_000)
}

fn replace_marker(conn: &Connection, epoch: i64, schema_digest: &str) {
    conn.execute_batch(
        "DROP TRIGGER kernel_format_marker_no_update;
         DROP TRIGGER kernel_format_marker_no_delete;",
    )
    .unwrap();
    conn.execute(
        "UPDATE kernel_format_marker
         SET format_epoch=?1, schema_digest=?2, marker_digest=?3",
        (epoch, schema_digest, marker_digest(epoch, schema_digest)),
    )
    .unwrap();
    conn.execute_batch(
        "CREATE TRIGGER kernel_format_marker_no_update
         BEFORE UPDATE ON kernel_format_marker BEGIN
           SELECT RAISE(ABORT, 'kernel_format_marker is immutable');
         END;
         CREATE TRIGGER kernel_format_marker_no_delete
         BEFORE DELETE ON kernel_format_marker BEGIN
           SELECT RAISE(ABORT, 'kernel_format_marker is immutable');
         END;",
    )
    .unwrap();
}

/// A refused open leaves only what every open creates before classification:
/// the lease directory, the artifact layout, and the `-shm` sidecar SQLite
/// needs to read a WAL-mode family. Anything else is a write into the family.
fn assert_refusal_left_only_open_scaffolding(root: &Path) {
    let allowed = [
        root.join("leases"),
        root.join("artifacts"),
        core_path(root),
        wal_path(root),
        PathBuf::from(format!("{}-shm", core_path(root).display())),
    ];
    let mut stray = fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| !allowed.contains(path))
        .collect::<Vec<_>>();
    stray.sort();
    assert_eq!(stray, Vec::<PathBuf>::new());
}

fn wal_path(root: &Path) -> PathBuf {
    family_path(root, "-wal")
}

/// SQLite WAL-mode access replays or truncates the log, so a sentinel `-wal`
/// makes any such write observable through `assert_family_bytes_unchanged`.
fn write_wal_sentinel_and_snapshot(root: &Path, sentinel: &[u8]) -> (Vec<u8>, Vec<u8>) {
    fs::write(wal_path(root), sentinel).unwrap();
    let before_main = fs::read(core_path(root)).unwrap();
    let before_wal = fs::read(wal_path(root)).unwrap();
    (before_main, before_wal)
}

fn assert_family_bytes_unchanged(
    root: &Path,
    before_main: &[u8],
    before_wal: &[u8],
    context: &str,
) {
    assert_eq!(fs::read(core_path(root)).unwrap(), before_main, "{context}");
    assert_eq!(fs::read(wal_path(root)).unwrap(), before_wal, "{context}");
}

#[test]
fn fresh_open_and_exact_reopen_preserve_identity_and_advance_fence() {
    let dir = tempfile::tempdir().unwrap();
    let first = KernelStore::open(dir.path()).unwrap();
    let first_epoch = first.lease_epoch();
    // ASCII `EIDN` and format epoch 1, stamped by `open` on a fresh root.
    assert_eq!(
        inspect(dir.path(), |conn| conn.query_row(
            "PRAGMA application_id",
            [],
            |row| row.get::<_, u32>(0)
        ))
        .unwrap(),
        0x4549_444E
    );
    assert_eq!(
        inspect(dir.path(), |conn| conn.query_row(
            "PRAGMA user_version",
            [],
            |row| row.get::<_, i64>(0)
        ))
        .unwrap(),
        1
    );
    let incarnation = inspect(dir.path(), |conn| {
        conn.query_row(
            "SELECT database_incarnation_id FROM kernel_format_marker",
            [],
            |row| row.get::<_, String>(0),
        )
    })
    .unwrap();
    assert_eq!(
        inspect(dir.path(), |conn| conn.query_row(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get::<_, i64>(0)
        ))
        .unwrap(),
        i64::try_from(first_epoch).unwrap()
    );
    drop(first);

    let second = KernelStore::open(dir.path()).unwrap();
    assert!(second.lease_epoch() > first_epoch);
    assert_eq!(
        inspect(dir.path(), |conn| {
            conn.query_row(
                "SELECT database_incarnation_id FROM kernel_format_marker",
                [],
                |row| row.get::<_, String>(0),
            )
        })
        .unwrap(),
        incarnation
    );
}

#[test]
fn second_opener_is_held_without_touching_database_family() {
    let dir = tempfile::tempdir().unwrap();
    let first = KernelStore::open(dir.path()).unwrap();
    let before = fs::read(core_path(dir.path())).unwrap();
    assert_eq!(
        KernelStore::open(dir.path()).unwrap_err(),
        KernelError::Held
    );
    assert_eq!(fs::read(core_path(dir.path())).unwrap(), before);
    drop(first);
}

#[test]
fn every_conclusive_kernel_mismatch_is_refused_and_left_untouched() {
    for mismatch in ["epoch", "user_version", "digest", "extra_object"] {
        let dir = tempfile::tempdir().unwrap();
        let conn = seed_kernel(dir.path());
        match mismatch {
            "epoch" => {
                let digest = kernel_schema_digest(&conn).unwrap();
                replace_marker(&conn, 2, &digest);
            }
            "digest" => replace_marker(&conn, 1, &"a".repeat(64)),
            // The marker still says epoch 1 with a valid digest; only the header differs.
            "user_version" => conn.pragma_update(None, "user_version", 7).unwrap(),
            // An extra table changes the schema digest, so this arm exercises the
            // digest conjunct; the inventory conjunct cannot fail on its own here.
            "extra_object" => {
                conn.execute_batch("CREATE TABLE unexpected(value INTEGER) STRICT;")
                    .unwrap();
            }
            _ => unreachable!(),
        }
        drop(conn);
        let (before_main, before_wal) =
            write_wal_sentinel_and_snapshot(dir.path(), b"mismatched wal");

        assert_eq!(
            KernelStore::open(dir.path()).unwrap_err(),
            KernelError::IdentityMismatch,
            "{mismatch}"
        );
        assert_family_bytes_unchanged(dir.path(), &before_main, &before_wal, mismatch);
        assert_refusal_left_only_open_scaffolding(dir.path());
    }
}

/// Bytes that are not a SQLite header are refused as `Foreign` once the file is
/// long enough to hold a header; a shorter file cannot be classified at all.
#[test]
fn non_sqlite_bytes_are_refused_and_left_untouched() {
    for (bytes, expected) in [
        (vec![b'x'; 4096], KernelError::Foreign),
        (b"not a database".to_vec(), KernelError::Inconclusive),
    ] {
        let dir = tempfile::tempdir().unwrap();
        fs::write(core_path(dir.path()), &bytes).unwrap();
        let (before_main, before_wal) =
            write_wal_sentinel_and_snapshot(dir.path(), b"non-sqlite wal");
        assert_eq!(before_main, bytes);

        assert_eq!(KernelStore::open(dir.path()).unwrap_err(), expected);
        assert_family_bytes_unchanged(dir.path(), &before_main, &before_wal, "non-sqlite");
        assert_refusal_left_only_open_scaffolding(dir.path());
    }
}

#[test]
fn foreign_family_is_refused_before_sqlite_can_touch_it() {
    // `FOREIGN_APPLICATION_ID` must differ from `KERNEL_APPLICATION_ID` so the
    // fixture exercises foreign-header classification.
    const FOREIGN_APPLICATION_ID: u32 = 0x5A5A_5A5A;
    assert_ne!(FOREIGN_APPLICATION_ID, KERNEL_APPLICATION_ID);

    let dir = tempfile::tempdir().unwrap();
    let path = core_path(dir.path());
    let conn = Connection::open(&path).unwrap();
    conn.pragma_update(None, "application_id", FOREIGN_APPLICATION_ID)
        .unwrap();
    conn.execute_batch("CREATE TABLE legacy(value TEXT);")
        .unwrap();
    drop(conn);
    let (before_main, before_wal) = write_wal_sentinel_and_snapshot(dir.path(), b"foreign wal");

    assert_eq!(
        KernelStore::open(dir.path()).unwrap_err(),
        KernelError::Foreign
    );
    assert_family_bytes_unchanged(dir.path(), &before_main, &before_wal, "foreign");
    assert_refusal_left_only_open_scaffolding(dir.path());
}

/// The kernel restates the workspace-wide `application_id` and `user_version`
/// instead of importing them. Divergence would turn a sibling Eidnara store
/// from `Inconclusive` (schema says so) into `Foreign` (header says so).
#[test]
fn kernel_identity_pragmas_match_every_other_eidnara_store() {
    assert_eq!(KERNEL_APPLICATION_ID, storage::APPLICATION_ID);
    assert_eq!(DIRECT_FORMAT_EPOCH, i64::from(storage::USER_VERSION));
}

#[test]
fn a_sibling_family_with_the_kernel_application_id_is_refused_and_left_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let path = core_path(dir.path());
    let conn = Connection::open(&path).unwrap();
    conn.pragma_update(None, "application_id", storage::APPLICATION_ID)
        .unwrap();
    conn.pragma_update(None, "user_version", storage::USER_VERSION)
        .unwrap();
    conn.execute_batch("CREATE TABLE legacy(value TEXT);")
        .unwrap();
    drop(conn);
    let (before_main, before_wal) = write_wal_sentinel_and_snapshot(dir.path(), b"sibling wal");

    assert_eq!(
        KernelStore::open(dir.path()).unwrap_err(),
        KernelError::Inconclusive
    );
    assert_family_bytes_unchanged(dir.path(), &before_main, &before_wal, "sibling");
    assert_refusal_left_only_open_scaffolding(dir.path());
}

#[test]
fn malformed_marker_is_inconclusive_and_untouched() {
    // "g" fails the lowercase-hex check; the all-zero digest fails digest
    // comparison; the third case leaves the digest intact and edits a field it
    // covers, so the digest stops matching its own row.
    for tamper in [
        "UPDATE kernel_format_marker SET marker_digest='gggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggggg'",
        "UPDATE kernel_format_marker SET marker_digest='0000000000000000000000000000000000000000000000000000000000000000'",
        "UPDATE kernel_format_marker SET format_epoch=2",
    ] {
        let dir = tempfile::tempdir().unwrap();
        let conn = seed_kernel(dir.path());
        conn.execute_batch("DROP TRIGGER kernel_format_marker_no_update;")
            .unwrap();
        conn.execute(tamper, []).unwrap();
        drop(conn);
        let (before_main, before_wal) =
            write_wal_sentinel_and_snapshot(dir.path(), b"malformed marker wal");

        assert_eq!(
            KernelStore::open(dir.path()).unwrap_err(),
            KernelError::Inconclusive,
            "{tamper}"
        );
        assert_family_bytes_unchanged(dir.path(), &before_main, &before_wal, tamper);
        assert_refusal_left_only_open_scaffolding(dir.path());
    }
}

#[test]
fn writer_and_sidecars_are_owner_only() {
    let dir = tempfile::tempdir().unwrap();
    let store = KernelStore::open(dir.path()).unwrap();
    let path = core_path(dir.path());
    assert_owner_only(&path, 0o600);
    assert_owner_only(&PathBuf::from(format!("{}-wal", path.display())), 0o600);
    assert_owner_only(&PathBuf::from(format!("{}-shm", path.display())), 0o600);
    assert_eq!(
        inspect(dir.path(), |conn| conn.query_row(
            "PRAGMA journal_mode",
            [],
            |row| row.get::<_, String>(0)
        ))
        .unwrap(),
        "wal"
    );
    drop(store);
}

#[cfg(feature = "test-support")]
#[test]
fn unsupported_engine_is_rejected_before_creating_lease_or_database_files() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("kernel");
    let identity = SqliteEngineIdentity {
        sqlite_version: "3.51.2".to_string(),
        sqlite_source_id: "2026-01-01 00:00:00 0123456789abcdef0123456789abcdef01234567"
            .to_string(),
    };
    assert_eq!(
        KernelStore::open_with_engine_identity_for_test(&root, &identity).unwrap_err(),
        KernelError::EngineUnsupported
    );
    assert!(!root.exists());
}

#[test]
fn kernel_with_uncheckpointed_wal_opens_and_preserves_rows() {
    let dir = tempfile::tempdir().unwrap();
    drop(KernelStore::open(dir.path()).unwrap());

    let conn = Connection::open(core_path(dir.path())).unwrap();
    conn.pragma_update(None, "journal_mode", "WAL").unwrap();
    conn.execute(
        "INSERT INTO commit_log(
             transaction_id,writer_epoch,producer,operation_key,request_digest,
             recorded_at,actor,cause
         ) VALUES('t1',1,'fixture','t1','',1,'actor','cause')",
        [],
    )
    .unwrap();
    let wal = PathBuf::from(format!("{}-wal", core_path(dir.path()).display()));
    assert!(wal.is_file(), "the row should still be in the WAL");
    // Leaking skips the clean close that would checkpoint and remove the WAL.
    // A crashed writer leaves the uncheckpointed WAL on disk.
    std::mem::forget(conn);

    let _store = KernelStore::open(dir.path()).unwrap();
    assert_eq!(
        inspect(dir.path(), |conn| conn.query_row(
            "SELECT COUNT(*) FROM commit_log",
            [],
            |row| row.get::<_, i64>(0)
        ))
        .unwrap(),
        1
    );
}

/// Copies `from` to `to`, a directory tree with its directories' modes, leaving out the wal-index, which holds
/// nothing durable and which no later process trusts.
fn copy_family(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    fs::set_permissions(to, fs::metadata(from).unwrap().permissions()).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            copy_family(&entry.path(), &target);
        } else if !entry.file_name().to_string_lossy().ends_with("-shm") {
            fs::copy(entry.path(), target).unwrap();
        }
    }
}

/// A commit whose pages stand in the write-ahead log alone is the store's commit, and SQLite reads a WAL-mode
/// main file whose log is gone, holds no header or ends inside a frame as the older checkpointed state, with no
/// error. So an open behind such a log refuses the family or still holds the commit; it never hands out the store
/// without it. The restore path refuses the same state of a source (`assert_self_contained`), and the open
/// refuses an empty main file beside a log (`classify_empty_family`).
///
/// The commit goes through the store's own `commit`, and the root is copied while the store is open, which is
/// the family a writer that ends with no close leaves. The copy with its log whole is the control: it opens and
/// holds the commit.
#[test]
fn a_kernel_whose_wal_is_gone_or_cut_is_not_opened_as_the_older_checkpointed_state() {
    let mut lost = Vec::new();
    for damage in ["none", "absent", "empty", "cut in half"] {
        let dir = tempfile::tempdir().unwrap();
        let store = KernelStore::open(dir.path().join("written")).unwrap();
        let committed = store
            .commit(
                kernel::CommitIntent {
                    producer: "kernel-open-test".to_string(),
                    operation_key: "one-domain".to_string(),
                    request_digest: "a".repeat(64),
                    actor: "test".to_string(),
                    cause: "proof".to_string(),
                },
                |envelope| {
                    envelope.insert_domain(kernel::DomainSpec {
                        domain_id: "domain".to_string(),
                        object_id: "object".to_string(),
                        name: "name".to_string(),
                        source_kind: "fixture".to_string(),
                        source_id: "source".to_string(),
                        source_revision: 1,
                        sensitivity: kernel::Sensitivity::Normal,
                    })?;
                    Ok("domain".to_string())
                },
            )
            .unwrap()
            .commit_seq;
        let root = dir.path().join("left");
        copy_family(&dir.path().join("written"), &root);
        drop(store);

        let wal = wal_path(&root);
        let length = fs::metadata(&wal)
            .expect("the commit stands in the WAL")
            .len();
        match damage {
            "none" => {}
            "absent" => fs::remove_file(&wal).unwrap(),
            "empty" => fs::File::create(&wal).unwrap().set_len(0).unwrap(),
            _ => fs::OpenOptions::new()
                .write(true)
                .open(&wal)
                .unwrap()
                .set_len(length / 2)
                .unwrap(),
        }

        let opened = KernelStore::open(&root);
        assert!(
            damage != "none" || opened.is_ok(),
            "the copy of an open store's root is a family the open takes: {:?}",
            opened.as_ref().err()
        );
        let Ok(_store) = opened else {
            continue;
        };
        let rows = inspect(&root, |conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM commit_log WHERE commit_seq=?1",
                [committed],
                |row| row.get::<_, i64>(0),
            )
        })
        .unwrap();
        if rows != 1 {
            lost.push(damage);
        }
    }
    assert_eq!(
        lost,
        Vec::<&str>::new(),
        "the open handed out a store without the commit behind each of these states of its WAL"
    );
}

/// Commits the domain `key` names and answers its receipt.
fn commit_domain(store: &KernelStore, key: &str) -> Result<kernel::CommitReceipt, KernelError> {
    store.commit(domain_intent(key), |envelope| {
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
    })
}

fn domain_intent(key: &str) -> kernel::CommitIntent {
    kernel::CommitIntent {
        producer: "kernel-open-test".to_string(),
        operation_key: key.to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn highest_commit(root: &Path) -> i64 {
    let sql = "SELECT COALESCE(MAX(commit_seq),0) FROM commit_log";
    inspect(root, |conn| conn.query_row(sql, [], |row| row.get(0))).unwrap()
}

fn record_path(root: &Path) -> PathBuf {
    root.join("acknowledged-commits")
}

/// The record's bytes for the positions of its two slots, each a little-endian number and then its complement.
fn record_bytes(slots: [i64; 2]) -> Vec<u8> {
    slots
        .iter()
        .flat_map(|slot| [slot.to_le_bytes(), (-slot - 1).to_le_bytes()].concat())
        .collect()
}

/// The higher of the two positions the record holds.
fn recorded(root: &Path) -> i64 {
    let bytes = fs::read(record_path(root)).unwrap();
    assert_eq!(bytes.len(), 32, "the record is a file of fixed size");
    let slot = |at: usize| i64::from_le_bytes(bytes[at..at + 8].try_into().unwrap());
    slot(0).max(slot(16))
}

/// The byte ranges of the log's transactions by SQLite's file format: a 32-byte header with the page size at byte 8
/// and two salts at byte 16, then frames of a 24-byte header and a page. A frame that ends a transaction holds the
/// database's size at byte 4, and a frame left from before the log last started over holds other salts at byte 8.
fn log_transactions(log: &[u8]) -> Vec<std::ops::Range<usize>> {
    let page = u32::from_be_bytes(log[8..12].try_into().unwrap()) as usize;
    let (mut start, mut transactions) = (32, Vec::new());
    for (index, frame) in log[32..].chunks_exact(24 + page).enumerate() {
        if frame[8..16] != log[16..24] {
            break;
        }
        if frame[4..8] != [0; 4] {
            let end = 32 + (index + 1) * (24 + page);
            transactions.push(start..end);
            start = end;
        }
    }
    transactions
}

/// A truncating checkpoint empties the log file, says so, and says that it was held back while a read transaction
/// stands on an earlier snapshot, and while another connection writes, also where the log file is empty. A deadline
/// that has passed runs none. Its answer reads the file that stands under the log's name: one that is not empty is no
/// empty log, though the checkpoint was held back by no one.
#[cfg(feature = "test-support")]
#[test]
fn a_truncating_checkpoint_says_whether_it_left_an_empty_log() {
    use std::time::{Duration, Instant};
    let root = tempfile::tempdir().unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let log = || fs::metadata(wal_path(root.path())).unwrap().len();
    commit_domain(&store, "a").unwrap();
    let reader = Connection::open(core_path(root.path())).unwrap();
    reader.execute_batch("BEGIN").unwrap();
    let tip = |row: &rusqlite::Row<'_>| row.get::<_, i64>(0);
    let commits = "SELECT COUNT(*) FROM commit_log";
    reader.query_row(commits, [], tip).unwrap();
    commit_domain(&store, "b").unwrap();

    let later = || Instant::now() + Duration::from_secs(5);
    assert_eq!(store.checkpoint_truncate(later()), Ok(false));
    assert!(log() > 0);
    reader.execute_batch("COMMIT").unwrap();
    assert_eq!(
        store.checkpoint_truncate(Instant::now()),
        Err(KernelError::Deadline)
    );
    assert!(log() > 0);
    assert_eq!(store.checkpoint_truncate(later()), Ok(true));
    assert_eq!(log(), 0);
    reader.execute_batch("BEGIN IMMEDIATE").unwrap();
    assert_eq!(store.checkpoint_truncate(later()), Ok(false));
    assert_eq!(log(), 0);
    reader.execute_batch("COMMIT").unwrap();
    // Another entry under the log's name is not the file that was truncated.
    let moved = root.path().join("moved");
    fs::rename(wal_path(root.path()), &moved).unwrap();
    assert_eq!(store.checkpoint_truncate(later()), Err(KernelError::Io));
    // A regular file there is read for its length: the answer says that no empty log stands under the name.
    fs::write(wal_path(root.path()), b"frames").unwrap();
    assert_eq!(store.checkpoint_truncate(later()), Ok(false));
    fs::remove_file(wal_path(root.path())).unwrap();
    let fifo = std::process::Command::new("mkfifo")
        .arg(wal_path(root.path()))
        .status();
    assert!(fifo.unwrap().success());
    assert_eq!(store.checkpoint_truncate(later()), Err(KernelError::Io));
}

/// A truncation stays owed where its checkpoint ran but the log could not be shown empty and the store's own: once where
/// no file stands under the log's name behind SQLite's truncation, and once where another root stands in the held
/// root's place, whose file under the log's name is not empty. Each answers `Io`, the second for the root: the log
/// that is synced and measured is the held root's own, which SQLite emptied, and not the file that the store's
/// pathname leads to, which would answer `Ok(false)`. Behind each the store's maintenance tries once more and then no
/// more. The missing file stands in for a failed sync, which the test does not make fail. Rejects a truncation that
/// counts as paid as soon as SQLite has run it, one that is paid under another root's name, and a log that is opened
/// by the store's pathname.
#[cfg(feature = "test-support")]
#[test]
fn a_truncation_that_could_not_be_shown_stays_owed() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
    use std::time::{Duration, Instant};
    let later = || Instant::now() + Duration::from_secs(5);
    for replaced_root in [false, true] {
        let parent = tempfile::tempdir().unwrap();
        let (root, aside) = (parent.path().join("store"), parent.path().join("aside"));
        let store = KernelStore::open(&root).unwrap();
        commit_domain(&store, "a").unwrap();
        assert!(fs::metadata(wal_path(&root)).unwrap().len() > 0);
        let (from, to) = match replaced_root {
            true => (root.clone(), aside.clone()),
            false => (wal_path(&root), aside.clone()),
        };
        fs::rename(&from, &to).unwrap();
        if replaced_root {
            fs::create_dir(&root).unwrap();
            fs::write(wal_path(&root), b"another root's log").unwrap();
        }
        assert_eq!(store.checkpoint_truncate(later()), Err(KernelError::Io));
        let truncated = if replaced_root {
            wal_path(&aside)
        } else {
            aside
        };
        assert_eq!(fs::metadata(truncated).unwrap().len(), 0, "SQLite ran it");
        if replaced_root {
            fs::remove_dir_all(&root).unwrap();
        }
        fs::rename(&to, &from).unwrap();
        let tries = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&tries);
        store.on_storage_step_for_test(kernel::ArtifactStorageStep::LogTruncate, move || {
            counted.fetch_add(1, SeqCst);
            None
        });
        for pass in 0..2 {
            store.run_staging_maintenance(0).unwrap();
            assert_eq!(tries.load(SeqCst), 1, "{replaced_root}, pass {pass}");
        }
    }
}

/// A2 and A3: behind a writer that ended with no close, a store that lost an acknowledged commit with a part of its
/// log is refused and left as it is, and the store with its log whole opens. Once on a store whose log was never
/// checkpointed, and once on one whose log started over behind a checkpoint, so that frames of the log before stand
/// behind its last commit. The way back: with the record removed the store opens as it stands, which is also what a
/// record lost with its log leaves, and the record made anew names the store's highest commit.
#[test]
fn a_store_that_lost_an_acknowledged_commit_with_its_log_is_refused_and_a_whole_one_opens() {
    for checkpointed in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let written = dir.path().join("written");
        let store = KernelStore::open(&written).unwrap();
        if checkpointed {
            for key in ["c-0", "c-1", "c-2", "c-3", "c-4", "c-5"] {
                commit_domain(&store, key).unwrap();
            }
            let conn = Connection::open(core_path(&written)).unwrap();
            let pages =
                |row: &rusqlite::Row<'_>| Ok((row.get::<_, i64>(1)?, row.get::<_, i64>(2)?));
            let (log, moved) = conn.query_row("PRAGMA wal_checkpoint", [], pages).unwrap();
            assert!(log > 0 && log == moved, "the checkpoint moved the log");
        }
        for key in ["a", "b", "c"] {
            commit_domain(&store, key).unwrap();
        }
        let acknowledged = highest_commit(&written);
        let log = fs::read(wal_path(&written)).unwrap();
        let transactions = log_transactions(&log);
        let end = transactions.last().unwrap().end;
        assert_eq!(end < log.len(), checkpointed, "frames of an earlier log");
        let inverted = |at: usize| {
            let mut damaged = log.clone();
            damaged[at] ^= 0xff;
            Some(damaged)
        };
        let later = &transactions[transactions.len() - 2];
        for (damage, left) in [
            ("none", Some(log.clone())),
            ("absent", None),
            ("empty", Some(Vec::new())),
            ("cut to half", Some(log[..end / 2].to_vec())),
            ("cut inside a frame", Some(log[..end - 100].to_vec())),
            ("a byte of the first transaction", inverted(32 + 24 + 100)),
            ("a byte of a later one", inverted(later.start + 24 + 100)),
        ] {
            let case = format!("{damage}, checkpointed: {checkpointed}");
            let root = dir.path().join(&case);
            copy_family(&written, &root);
            match &left {
                Some(bytes) => fs::write(wal_path(&root), bytes).unwrap(),
                None => fs::remove_file(wal_path(&root)).unwrap(),
            }
            if damage == "none" {
                drop(KernelStore::open(&root).unwrap());
                assert_eq!(highest_commit(&root), acknowledged, "{case}");
                continue;
            }
            let files = [core_path(&root), record_path(&root)];
            let before = files.clone().map(|path| fs::read(path).unwrap());
            let opened = KernelStore::open(&root).map(drop);
            assert_eq!(opened, Err(KernelError::Inconclusive), "{case}");
            let behind = files.clone().map(|path| fs::read(path).unwrap());
            assert!(behind == before, "{case}: the refusal wrote to the store");
            // Where no log stood, the read that classifies the store makes one of no bytes, which reads as none.
            let log_behind = fs::read(wal_path(&root)).unwrap_or_default();
            assert!(log_behind == left.unwrap_or_default(), "{case}: the log");
            assert_eq!(
                kernel::store_refused_by_its_record(&root),
                Some(files),
                "{case}"
            );

            fs::remove_file(record_path(&root)).unwrap();
            drop(KernelStore::open(&root).unwrap());
            let stands_at = highest_commit(&root);
            assert!(stands_at < acknowledged, "{case}: the older store");
            assert_eq!(recorded(&root), stands_at, "{case}: made anew");
        }
        drop(store);
    }
}

/// What the log of the test below holds: the keys of its commits, and the position of a write that adds no commit.
fn commits_and_publication(root: &Path) -> (Vec<String>, i64) {
    inspect(root, |conn| {
        let sql = "SELECT operation_key FROM commit_log ORDER BY commit_seq";
        let mut keys = conn.prepare(sql).unwrap();
        let keys = keys.query_map([], |row| row.get(0)).unwrap();
        let published =
            "SELECT COALESCE(MAX(published_through_position),0) FROM outbox_publication";
        let published = conn.query_row(published, [], |row| row.get(0));
        (keys.map(Result::unwrap).collect(), published.unwrap())
    })
}

/// One wrong read of the log inside an open costs that open alone. A process ended with its writes in the log, and the
/// log's header or one of its frames reads as zeros from behind the comparison with the record to the end of the open,
/// while SQLite reads the log for the writer, and truly again from then on. The open answers a failed read and leaves
/// the store's file, its log and its record as they are; the next one holds each commit and the write behind them that
/// adds none. Each read once more on a store whose process ended inside a checkpoint, which had moved the newest pages
/// of `commit_log` and no other: with its log cut short that store holds the record's newest commit and not what the
/// commit wrote. And each read of a commit once more beside a log of mode 0400, whose frames SQLite does not count for
/// the comparison.
///
/// Rejects the open before this one, which wrote through the writer ahead of its comparison; a refused writer whose
/// close moves the log; and a comparison of the newest commit alone, or of the count alone.
#[test]
fn a_log_that_reads_wrong_for_the_writer_costs_that_open_alone() {
    use std::os::unix::fs::FileExt as _;
    let dir = tempfile::tempdir().unwrap();
    let written = dir.path().join("written");
    let store = KernelStore::open(&written).unwrap();
    for key in ["a", "b", "c"] {
        commit_domain(&store, key).unwrap();
    }
    store.mark_outbox_published_through(1, 1).unwrap();
    let whole = (["a", "b", "c"].map(String::from).to_vec(), 1);
    let log = fs::read(wal_path(&written)).unwrap();
    let transactions = log_transactions(&log);
    let commits_end = transactions[transactions.len() - 2].end;
    let page = u32::from_be_bytes(log[8..12].try_into().unwrap()) as usize;
    let frames = (32..transactions.last().unwrap().end).step_by(24 + page);
    let frames: Vec<_> = frames.map(|at| at..at + 24 + page).collect();
    let commit_log_pages: Vec<u32> = inspect(&written, |conn| {
        let sql = "SELECT rootpage FROM sqlite_schema WHERE tbl_name='commit_log' AND rootpage>0";
        let mut pages = conn.prepare(sql).unwrap();
        let pages = pages.query_map([], |row| row.get(0)).unwrap();
        pages.map(Result::unwrap).collect()
    });
    let cut_checkpoint = |root: &Path| {
        let file = fs::OpenOptions::new().write(true).open(core_path(root));
        let file = file.unwrap();
        for frame in &frames {
            let number = u32::from_be_bytes(log[frame.start..][..4].try_into().unwrap());
            if commit_log_pages.contains(&number) {
                let at = u64::from(number - 1) * page as u64;
                file.write_all_at(&log[frame.start + 24..frame.end], at)
                    .unwrap();
            }
        }
    };
    let uncounted = |root: &Path| set_mode(&wal_path(root), 0o400);
    let lays: [(&str, &dyn Fn(&Path), usize); 3] = [
        ("whole", &|_| {}, log.len()),
        ("in a checkpoint", &cut_checkpoint, log.len()),
        ("uncounted", &uncounted, commits_end),
    ];

    let (mut reads, mut lost) = (0, Vec::new());
    for (case, lay, end) in lays {
        for read in std::iter::once(&(0..32)).chain(&frames) {
            if read.end > end {
                continue;
            }
            reads += 1;
            let case = format!("{case}, zeros at {read:?}");
            let root = dir.path().join(&case);
            copy_family(&written, &root);
            lay(&root);
            let family = [core_path(&root), record_path(&root), wal_path(&root)];
            let bytes = || {
                family
                    .each_ref()
                    .map(|path| fs::read(path).unwrap_or_default())
            };
            let [file, record, _] = bytes();
            let mut wrong = log.clone();
            wrong[read.clone()].fill(0);
            let opened = KernelStore::open_with_hook_for_test(&root, |phase| {
                if phase == OpenPhase::BeforeFirstWrite {
                    fs::write(wal_path(&root), &wrong).unwrap();
                }
            });
            let opened = opened.map(drop);
            let behind = bytes();
            if opened != Err(KernelError::Io) || behind != [file, record, wrong] {
                let left = behind[2].len();
                lost.push(format!("{case}: {opened:?}, a log of {left} bytes"));
                continue;
            }
            fs::write(wal_path(&root), &log).unwrap();
            drop(KernelStore::open(&root).unwrap());
            assert_eq!(commits_and_publication(&root), whole, "{case}");
        }
    }
    let listed = lost.join("\n");
    assert!(lost.is_empty(), "{} of {reads}:\n{listed}", lost.len());
}

/// A1: behind a close that follows a read on each pooled reader, `kernel.sqlite` alone holds every acknowledged
/// commit, no log stands beside it, and the record names the last. A reader that has read nothing holds no lock, so
/// without the reads a writer closed ahead of the readers would leave no log either. So for the writer of a first open,
/// of an open of a store that stands and of a restore: the two last hold their close off the log until they have
/// raised the fence. Rejects one that goes on holding it off.
#[test]
fn a_clean_close_behind_a_read_leaves_every_commit_in_the_store_file_and_no_log() {
    for writer_of in [
        "a first open",
        "an open of a store that stands",
        "a restore",
    ] {
        let (dir, backups) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let mut store = KernelStore::open(dir.path()).unwrap();
        if writer_of == "an open of a store that stands" {
            drop(store);
            store = KernelStore::open(dir.path()).unwrap();
        } else if writer_of == "a restore" {
            set_mode(backups.path(), 0o700);
            let request = kernel::BackupRequest {
                destination_directory: backups.path().to_path_buf(),
                deadline: std::time::Instant::now() + std::time::Duration::from_secs(30),
                capture_pin_expires_at: None,
            };
            let backup = store.backup(request).unwrap().destination_path;
            store.restore(&backup).unwrap();
        }
        commit_domain(&store, "a").unwrap();
        let committed = commit_domain(&store, "b").unwrap().commit_seq;
        for _ in store.reader_mmap_sizes_for_test() {
            assert_eq!(store.tip().unwrap(), committed);
        }
        drop(store);
        assert!(
            !wal_path(dir.path()).exists(),
            "a log stands behind the close of the writer of {writer_of}"
        );
        assert_eq!(recorded(dir.path()), committed, "{writer_of}");
        let alone = tempfile::tempdir().unwrap();
        fs::copy(core_path(dir.path()), core_path(alone.path())).unwrap();
        assert_eq!(highest_commit(alone.path()), committed, "{writer_of}");
    }
}

/// The open of an existing store reads its file through ahead of the page check, and no further than the pages that
/// its header counts. When the check's connection stands, set up and with no statement on the store run on it, the
/// opening thread has read at least as many bytes as those pages hold and fewer than twice as many, though a tail
/// that no page of the header counts makes the file three times as long. The count is the thread's, of all its reads
/// since the open began, the header's among them. The system counts the bytes that a thread takes by its reads,
/// whatever serves them, so the count holds on a shared runner.
///
/// Fails an open that hands the classification no read, one that reads the file behind the check, one that reads it
/// twice, and one that reads the tail.
#[test]
fn an_open_reads_the_store_through_ahead_of_its_page_check() {
    fn read_by_this_thread() -> u64 {
        let io = fs::read_to_string("/proc/thread-self/io")
            .expect("the system counts each thread's reads (CONFIG_TASK_IO_ACCOUNTING)");
        let count = io.lines().find_map(|line| line.strip_prefix("rchar: "));
        count.expect("a count of the bytes read").parse().unwrap()
    }
    let dir = tempfile::tempdir().unwrap();
    drop(KernelStore::open(dir.path()).unwrap());
    let store = core_path(dir.path());
    let length = fs::metadata(&store).unwrap().len();
    let lengthened = fs::OpenOptions::new().write(true).open(&store).unwrap();
    lengthened.set_len(3 * length).unwrap();
    drop(lengthened);

    let at_the_check = std::rc::Rc::new(std::cell::Cell::new(None));
    let seen = std::rc::Rc::clone(&at_the_check);
    KernelStore::before_next_classification_for_test(move |_| {
        seen.set(Some(read_by_this_thread()));
    });
    let before = read_by_this_thread();
    drop(KernelStore::open(dir.path()).unwrap());
    let read = at_the_check.get().expect("the open classified no store") - before;
    assert!(
        (length..2 * length).contains(&read),
        "{read} bytes read ahead of the check of {length} bytes of pages"
    );
}

/// The record's form: two slots written in turn, so that the bytes behind each of three commits are these; a slot cut
/// inside its write leaves the other, which still refuses a store further behind; no whole slot refuses the store; a
/// record of no bytes and none at all are made whole at the store's highest commit, and one below it is raised to it.
#[test]
fn a_record_cut_in_one_slot_keeps_the_other_and_one_with_no_whole_slot_refuses_the_store() {
    let dir = tempfile::tempdir().unwrap();
    let written = dir.path().join("written");
    let store = KernelStore::open(&written).unwrap();
    let record = |root: &Path| fs::read(record_path(root)).unwrap();
    assert_eq!(record(&written), record_bytes([0, 0]));
    for (key, slots) in [("a", [1, 0]), ("b", [1, 2]), ("c", [3, 2])] {
        commit_domain(&store, key).unwrap();
        assert_eq!(record(&written), record_bytes(slots));
    }
    // A slot whose write of the position 4 was cut behind its first half: its complement is the position's before.
    let cut = |slots: &[usize]| {
        let mut bytes = record_bytes([3, 2]);
        for slot in slots {
            bytes[16 * slot..][..8].copy_from_slice(&4_i64.to_le_bytes());
        }
        bytes
    };
    let (opens, refused) = (Ok(()), Err(KernelError::Inconclusive));
    let above = record_bytes([3, 4]);
    let (eight, one_slot) = (cut(&[])[..8].to_vec(), record_bytes([3, 2])[..16].to_vec());
    // A slot with its complement in place and a number below any position is not whole.
    let negative = record_bytes([-4, -3]);
    for (case, bytes, opened, left) in [
        ("the older slot cut", Some(cut(&[1])), opens, cut(&[1])),
        (
            "the newer slot cut",
            Some(cut(&[0])),
            opens,
            record_bytes([3, 2]),
        ),
        ("both slots cut", Some(cut(&[0, 1])), refused, cut(&[0, 1])),
        ("above the store", Some(above.clone()), refused, above),
        ("of eight bytes", Some(eight.clone()), refused, eight),
        ("negative", Some(negative.clone()), refused, negative),
        ("of one slot", Some(one_slot.clone()), opens, one_slot),
        (
            "below the store",
            Some(record_bytes([1, 2])),
            opens,
            record_bytes([3, 2]),
        ),
        // Both slots, as the absent one gets by its publication: a record of no bytes is made whole where it stands.
        // Left to the raise it held one slot, the 16 bytes this row took before, and no sync covered that slot.
        ("of no bytes", Some(Vec::new()), opens, record_bytes([3, 3])),
        ("absent", None, opens, record_bytes([3, 3])),
    ] {
        let root = dir.path().join(case);
        copy_family(&written, &root);
        set_mode(&wal_path(&root), 0o640);
        match bytes {
            Some(bytes) => fs::write(record_path(&root), bytes).unwrap(),
            None => fs::remove_file(record_path(&root)).unwrap(),
        }
        assert_eq!(
            kernel::store_refused_by_its_record(&root).is_some(),
            opened.is_err(),
            "{case}"
        );
        assert_eq!(KernelStore::open(&root).map(drop), opened, "{case}");
        if opened.is_err() {
            assert_eq!(mode_of(&wal_path(&root)), 0o640, "{case}");
        }
        assert_eq!(record(&root), left, "{case}");
        assert!(!root.join(".acknowledged-commits.tmp").exists(), "{case}");
    }
    // The newest commit's slot cut and the log gone: the slot before it still stands above the older store.
    let root = dir.path().join("further behind");
    copy_family(&written, &root);
    fs::write(record_path(&root), cut(&[0])).unwrap();
    fs::remove_file(wal_path(&root)).unwrap();
    assert_eq!(KernelStore::open(&root).map(drop), refused);
    assert!(kernel::store_refused_by_its_record(&root).is_some());
    // A record that is there and cannot be read is no absent one: a link at its name is not followed.
    let root = dir.path().join("a link");
    copy_family(&written, &root);
    fs::rename(record_path(&root), root.join("elsewhere")).unwrap();
    std::os::unix::fs::symlink(root.join("elsewhere"), record_path(&root)).unwrap();
    let log = fs::read(wal_path(&root)).unwrap();
    set_mode(&wal_path(&root), 0o640);
    assert_eq!(KernelStore::open(&root).map(drop), refused);
    assert_eq!(mode_of(&wal_path(&root)), 0o640);
    assert!(kernel::store_refused_by_its_record(&root).is_some());
    assert!(fs::read(wal_path(&root)).unwrap() == log);
    // A record whose publication a kill cut stands under another name, which the next open clears.
    let root = dir.path().join("unpublished");
    copy_family(&written, &root);
    fs::remove_file(record_path(&root)).unwrap();
    let unpublished = root.join(".acknowledged-commits.tmp");
    fs::write(&unpublished, [7; 9]).unwrap();
    assert_eq!(KernelStore::open(&root).map(drop), opens);
    assert_eq!(record(&root), record_bytes([3, 3]));
    assert!(!unpublished.exists());
    // A record whose store file is gone refuses the root, and no empty store takes that file's place.
    let root = dir.path().join("alone");
    copy_family(&written, &root);
    fs::remove_file(wal_path(&root)).unwrap();
    fs::remove_file(core_path(&root)).unwrap();
    assert_eq!(KernelStore::open(&root).map(drop), refused);
    assert!(!core_path(&root).exists());
    let named = kernel::store_refused_by_its_record(&root);
    assert_eq!(named, Some([core_path(&root), record_path(&root)]));
    // So does a record with no whole slot beside a store file that is gone. A record that names no commit, at zero
    // or of no bytes, refuses no such root: a store of no commit is made there, beside a whole record at zero.
    let damaged = cut(&[0, 1]);
    for (case, bytes, opened, left) in [
        ("alone, no whole slot", damaged.clone(), refused, damaged),
        (
            "alone, at zero",
            record_bytes([0, 0]),
            opens,
            record_bytes([0, 0]),
        ),
        (
            "alone, of no bytes",
            Vec::new(),
            opens,
            record_bytes([0, 0]),
        ),
    ] {
        let root = dir.path().join(case);
        copy_family(&written, &root);
        fs::remove_file(wal_path(&root)).unwrap();
        fs::remove_file(core_path(&root)).unwrap();
        fs::write(record_path(&root), bytes).unwrap();
        let named = kernel::store_refused_by_its_record(&root);
        assert_eq!(named.is_some(), opened.is_err(), "{case}");
        assert_eq!(KernelStore::open(&root).map(drop), opened, "{case}");
        assert_eq!(core_path(&root).exists(), opened.is_ok(), "{case}");
        assert_eq!(record(&root), left, "{case}");
        assert!(opened.is_err() || highest_commit(&root) == 0, "{case}");
    }
    // A store file of junk is refused for itself, and the record is not blamed for it.
    fs::write(core_path(&root), [0x5a; 8192]).unwrap();
    assert_eq!(
        KernelStore::open(&root).map(drop),
        Err(KernelError::Foreign)
    );
    assert_eq!(kernel::store_refused_by_its_record(&root), None);
    // Nor is it where the record is damaged beside a store of another schema: that store's own refusal stands.
    let root = dir.path().join("another baseline");
    let conn = seed_kernel(&root);
    replace_marker(&conn, DIRECT_FORMAT_EPOCH, &"0".repeat(64));
    drop(conn);
    fs::write(record_path(&root), cut(&[0, 1])).unwrap();
    // Private, as the store makes its record: one open to its group is refused for its mode, ahead of its slots.
    use std::os::unix::fs::PermissionsExt as _;
    fs::set_permissions(record_path(&root), fs::Permissions::from_mode(0o600)).unwrap();
    let opened = KernelStore::open(&root).map(drop);
    assert_eq!(opened, Err(KernelError::IdentityMismatch));
    assert_eq!(kernel::store_refused_by_its_record(&root), None);
}

/// A file system that takes no rename without replacement publishes the record by a link and an unlink. A cut between
/// the two, or an unlink that failed, leaves the publication's name as a second link of the record, and a record of
/// two links is one that no open reads. The open removes that one name, and the store, which lost nothing, opens with
/// its commits. Nothing else is removed: a second link under another name still refuses the store, and a file of its
/// own under the publication's name stays beside a record that stands.
#[test]
fn a_cut_publication_that_left_its_name_as_a_second_link_of_the_record_refuses_no_whole_store() {
    use std::os::unix::fs::MetadataExt as _;
    let dir = tempfile::tempdir().unwrap();
    let written = dir.path().join("written");
    commit_domain(&KernelStore::open(&written).unwrap(), "a").unwrap();
    let unpublished = |root: &Path| root.join(".acknowledged-commits.tmp");
    let links = |root: &Path| fs::metadata(record_path(root)).unwrap().nlink();

    // The cut between the link and the unlink: the record of a closed store under both names.
    let root = dir.path().join("cut");
    copy_family(&written, &root);
    fs::hard_link(record_path(&root), unpublished(&root)).unwrap();
    let store = KernelStore::open(&root).unwrap();
    assert!(!unpublished(&root).exists());
    assert_eq!(links(&root), 1);
    assert_eq!(highest_commit(&root), 1);
    commit_domain(&store, "b").unwrap();
    assert_eq!(recorded(&root), 2);
    drop(store);

    // The name that stays: it stands through a commit and a close of the store that made it, and the next open ends it.
    let root = dir.path().join("stays");
    copy_family(&written, &root);
    let store = KernelStore::open(&root).unwrap();
    fs::hard_link(record_path(&root), unpublished(&root)).unwrap();
    commit_domain(&store, "b").unwrap();
    drop(store);
    assert_eq!(links(&root), 2);
    drop(KernelStore::open(&root).unwrap());
    assert!(!unpublished(&root).exists());
    assert_eq!((links(&root), recorded(&root)), (1, 2));
    assert_eq!(highest_commit(&root), 2);

    // A second link under another name is no leftover of a publication: the store is refused and the link stays.
    let root = dir.path().join("elsewhere");
    copy_family(&written, &root);
    fs::hard_link(record_path(&root), root.join("another-name")).unwrap();
    let refused = Err(KernelError::Inconclusive);
    assert_eq!(KernelStore::open(&root).map(drop), refused);
    assert!(kernel::store_refused_by_its_record(&root).is_some());
    assert_eq!(links(&root), 2);
    // Nor is it one beside the publication's name where that name is a link of it too: only that name goes.
    fs::hard_link(record_path(&root), unpublished(&root)).unwrap();
    assert_eq!(KernelStore::open(&root).map(drop), refused);
    assert!(!unpublished(&root).exists() && root.join("another-name").exists());

    // A file of its own under the publication's name is not the record's link, and no open removes it by its name.
    let root = dir.path().join("its own file");
    copy_family(&written, &root);
    fs::write(unpublished(&root), [7; 9]).unwrap();
    drop(KernelStore::open(&root).unwrap());
    assert_eq!(fs::read(unpublished(&root)).unwrap(), [7_u8; 9]);
}

/// I4: a commit that is durable and whose record's write failed is answered as a failed write, by the commit, by a
/// repeat of it and by a preview that would replay its receipt; once the write passes, the repeat replays the one
/// commit and has recorded it. An answer that proves no commit waits for no record and writes none: a preview that
/// finds no receipt stored, and a count over keys that hold no commit.
#[test]
fn a_commit_whose_record_was_not_written_is_acknowledged_by_no_answer_until_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let store = KernelStore::open(dir.path()).unwrap();
    commit_domain(&store, "a").unwrap();
    let budget = kernel::applicability::EvalBudget::unbounded();
    let stored = |preview: &mut kernel::Preview<'_>| preview.stored_receipt(domain_intent("b"));
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    store.fail_commit_record_writes_for_test(true);
    let failed = Err(KernelError::Io);
    for attempt in ["the commit", "its repeat", "a repeat of that"] {
        assert_eq!(commit_domain(&store, "b").map(drop), failed, "{attempt}");
        assert_eq!(highest_commit(dir.path()), 2, "{attempt}: it is durable");
        assert_eq!(recorded(dir.path()), 1, "{attempt}");
    }
    // Another commit is refused ahead of its rows, and the count of its producer's keys, which a caller takes as a
    // receipt, is not answered.
    assert_eq!(commit_domain(&store, "c").map(drop), failed);
    assert_eq!(highest_commit(dir.path()), 2, "no second durable commit");
    let count = |keys: (&str, &str)| {
        let producer = "kernel-open-test";
        store.commit_count_in_key_range_within_budget(&budget, producer, keys, 1)
    };
    assert_eq!(count(("b", "c")), Err(KernelError::Io));
    let reused = |preview: &mut kernel::Preview<'_>| {
        let digest = "b".repeat(64);
        preview.stored_receipt(kernel::CommitIntent {
            request_digest: digest,
            ..domain_intent("b")
        })
    };
    assert_eq!(store.preview(deadline, reused).map(drop), failed);
    // A preview that reads no receipt acknowledges nothing: it answers, and writes nothing.
    let read = |preview: &mut kernel::Preview<'_>| preview.object_state("object-a");
    assert!(store.preview(deadline, read).unwrap().1.is_some());
    assert!(store.preview_within_budget(&budget, read).is_ok());
    // Nor does a preview that asks for a receipt where none is stored, or a count over keys that none was committed
    // under: neither proves a commit, so each answers while the record takes no write.
    let absent = |preview: &mut kernel::Preview<'_>| preview.stored_receipt(domain_intent("d"));
    assert_eq!(store.preview(deadline, absent), Ok((2, None)));
    assert_eq!(count(("d", "e")), Ok(0));
    assert_eq!(store.preview(deadline, stored).map(drop), failed);
    assert_eq!(
        store.preview_within_budget(&budget, stored).map(drop),
        failed
    );

    store.fail_commit_record_writes_for_test(false);
    // The first answer behind the fault that acknowledges the commit writes the record itself: none of the three that
    // prove no commit has raised it.
    assert!(store.preview(deadline, read).is_ok());
    assert_eq!(store.preview(deadline, absent), Ok((2, None)));
    assert_eq!(count(("d", "e")), Ok(0));
    assert_eq!(recorded(dir.path()), 1);
    let (_, receipt) = store.preview_within_budget(&budget, stored).unwrap();
    assert_eq!(receipt.unwrap().commit_seq, 2);
    let record = fs::read(record_path(dir.path())).unwrap();
    assert_eq!(record, record_bytes([1, 2]), "the older slot is written");
    assert_eq!(count(("b", "c")), Ok(1));
    let repeat = commit_domain(&store, "b").unwrap();
    assert_eq!((repeat.replayed, repeat.commit_seq), (true, 2));
    assert_eq!(highest_commit(dir.path()), 2, "it took effect once");
}

/// A handle that lost the writer's fence cannot lower the record under its successor: here its preview read its
/// snapshot ahead of two commits of the successor, and answers a receipt behind them. The lease directory is moved
/// aside, as `a_swapped_lease_directory_cannot_seat_a_second_writer_beside_the_first` does.
#[test]
fn a_handle_that_lost_the_fence_cannot_lower_its_successors_record() {
    let dir = tempfile::tempdir().unwrap();
    let first = KernelStore::open(dir.path()).unwrap();
    first.fail_commit_record_writes_for_test(true);
    assert!(commit_domain(&first, "a").is_err());
    first.fail_commit_record_writes_for_test(false);
    fs::rename(dir.path().join("leases"), dir.path().join("moved")).unwrap();
    let second = KernelStore::open(dir.path()).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
    let answered = first.preview(deadline, |preview| {
        commit_domain(&second, "b")?;
        commit_domain(&second, "c")?;
        preview.stored_receipt(domain_intent("a"))
    });
    let (tip, receipt) = answered.unwrap();
    assert_eq!((tip, receipt.unwrap().commit_seq), (1, 1));
    let record = fs::read(record_path(dir.path())).unwrap();
    assert_eq!(record, record_bytes([3, 2]), "as the successor left it");
}

/// Takes the lock on the record of `root` and keeps it until the store there holds its first commit and for `past`
/// more. A commit's record is written behind the commit, so the lock is held when that write first asks for it.
fn hold_the_records_lock_past_the_first_commit(
    root: &Path,
    past: std::time::Duration,
) -> std::thread::JoinHandle<()> {
    use std::time::{Duration, Instant};
    let held = fs::File::open(record_path(root)).unwrap();
    held.lock().unwrap();
    let root = root.to_path_buf();
    std::thread::spawn(move || {
        let gives_up = Instant::now() + Duration::from_secs(20);
        let commits = |conn: &Connection| {
            conn.query_row("SELECT COUNT(*) FROM commit_log", [], |row| row.get(0))
        };
        while inspect(&root, commits) != Ok(1) && Instant::now() < gives_up {
            std::thread::sleep(Duration::from_millis(1));
        }
        std::thread::sleep(past);
        drop(held);
    })
}

/// Another holder of the record's lock that keeps it past the quarter second fails the write, as a device that refuses
/// it does: the commit is durable and unacknowledged, and its retry is answered once the lock is free. The holder lets
/// go a second behind the commit: a write that waited that long would take the lock and answer the commit, and one
/// that gave up at its first try would answer inside the quarter second.
#[test]
fn a_lock_on_the_record_kept_past_the_quarter_second_fails_the_commit_and_does_not_hold_it() {
    use std::time::{Duration, Instant};
    let dir = tempfile::tempdir().unwrap();
    let store = KernelStore::open(dir.path()).unwrap();
    let holder = hold_the_records_lock_past_the_first_commit(dir.path(), Duration::from_secs(1));
    let started = Instant::now();
    assert_eq!(commit_domain(&store, "a").map(drop), Err(KernelError::Io));
    let waited = started.elapsed();
    assert!(
        waited >= Duration::from_millis(250),
        "the commit waited {waited:?} for the record's lock"
    );
    holder.join().unwrap();
    let repeat = commit_domain(&store, "a").unwrap();
    assert_eq!((repeat.replayed, repeat.commit_seq), (true, 1));
    assert_eq!(recorded(dir.path()), 1);
}

/// A lock on the record that its holder lets go inside the quarter second fails nothing: the write tries again until
/// it has the lock, and the commit is answered and recorded. The holder lets go once it reads the commit in the store,
/// so a write that gave up at its first try would fail here.
#[test]
fn a_lock_on_the_record_that_is_let_go_inside_the_wait_fails_no_commit() {
    let dir = tempfile::tempdir().unwrap();
    let store = KernelStore::open(dir.path()).unwrap();
    let past = std::time::Duration::from_millis(10);
    let holder = hold_the_records_lock_past_the_first_commit(dir.path(), past);
    let committed = commit_domain(&store, "a").unwrap();
    holder.join().unwrap();
    assert_eq!((committed.replayed, committed.commit_seq), (false, 1));
    assert_eq!(recorded(dir.path()), 1);
}

/// A record whose slots are damaged under an open store is not written over: the next commit is durable and
/// unacknowledged, the one behind it is refused ahead of its rows, and the store is refused at its next open.
#[test]
fn a_record_damaged_under_an_open_store_acknowledges_no_further_commit_and_keeps_its_bytes() {
    let dir = tempfile::tempdir().unwrap();
    let store = KernelStore::open(dir.path()).unwrap();
    commit_domain(&store, "a").unwrap();
    let damaged = vec![7; 32];
    fs::write(record_path(dir.path()), &damaged).unwrap();
    for key in ["b", "c"] {
        assert_eq!(commit_domain(&store, key).map(drop), Err(KernelError::Io));
        assert_eq!(store.tip().unwrap(), 2, "{key}");
    }
    drop(store);
    assert_eq!(fs::read(record_path(dir.path())).unwrap(), damaged);
    let opened = KernelStore::open(dir.path()).map(drop);
    assert_eq!(opened, Err(KernelError::Inconclusive));
}

/// `AUTOINCREMENT` gives no negative key and the schema refuses none. A store that holds one alone opens as one of no
/// commit does, with no record and beside the record that open made.
#[test]
fn a_store_whose_only_commit_has_a_negative_key_opens_again_beside_the_record_it_was_given() {
    let dir = tempfile::tempdir().unwrap();
    drop(KernelStore::open(dir.path()).unwrap());
    fs::remove_file(record_path(dir.path())).unwrap();
    Connection::open(core_path(dir.path()))
        .unwrap()
        .execute_batch("INSERT INTO commit_log VALUES(-3,'t',1,'p','k','d',0,'a','c')")
        .unwrap();
    for record in ["none", "its own"] {
        let opened = KernelStore::open(dir.path()).map(drop);
        assert_eq!(opened, Ok(()), "beside {record}");
        assert_eq!(recorded(dir.path()), 0);
    }
}

/// A restore puts the record of the family it installs in place of the displaced one's: behind a restore of an older
/// backup the store opens again and its later commits are guarded, and a restore that ends between the displacement
/// and the installation is rolled back to the displaced family with that family's record.
#[test]
fn a_restore_installs_a_record_of_its_own_and_a_rolled_back_one_keeps_the_displaced_record() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, backups) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    fs::set_permissions(backups.path(), fs::Permissions::from_mode(0o700)).unwrap();
    let root = dir.path().join("root");
    let store = KernelStore::open(&root).unwrap();
    commit_domain(&store, "a").unwrap();
    let request = kernel::BackupRequest {
        destination_directory: backups.path().to_path_buf(),
        deadline: std::time::Instant::now() + std::time::Duration::from_secs(30),
        capture_pin_expires_at: None,
    };
    let backup = store.backup(request).unwrap().destination_path;
    for key in ["b", "c"] {
        commit_domain(&store, key).unwrap();
    }
    let cut = dir.path().join("cut");
    let restored = store.restore_with_hook_for_test(&backup, || copy_family(&root, &cut));
    assert_eq!((restored, recorded(&root)), (Ok(1), 1));
    commit_domain(&store, "d").unwrap();
    assert_eq!(recorded(&root), 2);
    let lost = dir.path().join("lost");
    copy_family(&root, &lost);
    fs::remove_file(wal_path(&lost)).unwrap();
    let opened = KernelStore::open(&lost).map(drop);
    assert_eq!(opened, Err(KernelError::Inconclusive));
    assert!(kernel::store_refused_by_its_record(&lost).is_some());
    drop(store);
    drop(KernelStore::open(&root).unwrap());
    assert_eq!(highest_commit(&root), 2);

    // The restore's marker names the root by path, so the copy taken inside the restore takes that root's place: once
    // as it was cut, and once as a cut behind the installation leaves it, with the backup and a record of its own in
    // the root. That record stands above the displaced family here, as a newer backup's would.
    fs::rename(&root, dir.path().join("restored")).unwrap();
    for installed in [false, true] {
        copy_family(&cut, &root);
        assert!(!record_path(&root).exists(), "the record is displaced");
        if installed {
            fs::copy(&backup, core_path(&root)).unwrap();
            fs::write(record_path(&root), record_bytes([9, 9])).unwrap();
        }
        drop(KernelStore::open(&root).unwrap());
        assert_eq!(highest_commit(&root), 3);
        // Its slots as its three commits left them: one made anew would hold 3 twice.
        let record = fs::read(record_path(&root)).unwrap();
        assert_eq!(record, record_bytes([3, 2]), "installed: {installed}");
        fs::remove_dir_all(&root).unwrap();
    }
}

#[cfg(unix)]
fn assert_owner_only(path: &Path, expected: u32) {
    use std::os::unix::fs::PermissionsExt;
    assert_eq!(
        fs::metadata(path).unwrap().permissions().mode() & 0o777,
        expected
    );
}

#[cfg(not(unix))]
fn assert_owner_only(_path: &Path, _expected: u32) {}

/// A store root renamed away and replaced with another store between the lease
/// and the first write must not have the replacement stamped with this open's
/// epoch. The hook runs after the writer connection is open and before the
/// fence is written, which is the window a pathname-resolved open leaves.
#[test]
fn a_root_replaced_before_the_first_write_is_refused_before_it_is_stamped() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("store");
    // Two stores that both exist on disk. `other` is the one that will be
    // swapped into `root`'s pathname.
    drop(KernelStore::open(&root).unwrap());
    let other = parent.path().join("other");
    drop(KernelStore::open(&other).unwrap());
    let other_epoch_before: i64 = inspect(&other, |conn| {
        conn.query_row(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get(0),
        )
        .unwrap()
    });
    let moved = parent.path().join("moved-away");
    lay_sidecars(&root, 0o640);

    let error = KernelStore::open_with_hook_for_test(&root, |phase| {
        if phase == OpenPhase::BeforeFirstWrite {
            std::fs::rename(&root, &moved).unwrap();
            std::fs::rename(&other, &root).unwrap();
        }
    })
    .unwrap_err();
    assert_eq!(error, KernelError::Io);
    // The refused family had passed its classification, behind which the open sets both sidecars to owner-only.
    assert_eq!(sidecar_modes(&moved), [0o600; 2]);

    // The replacement's fence is exactly what it was: nothing was stamped
    // through a connection the held root does not cover.
    let other_epoch_after: i64 = inspect(&root, |conn| {
        conn.query_row(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get(0),
        )
        .unwrap()
    });
    assert_eq!(other_epoch_after, other_epoch_before);
    // Both stores still open on their own once the pathnames settle.
    std::fs::rename(&root, &other).unwrap();
    std::fs::rename(&moved, &root).unwrap();
    drop(KernelStore::open(&root).unwrap());
    drop(KernelStore::open(&other).unwrap());
}

/// If another store replaces the root between the last root check and the classification, `KernelStore::open` returns
/// `KernelError::Io` and preserves the modes of the replacement's sidecars.
#[test]
fn a_root_replaced_before_its_classification_keeps_the_replacements_modes() {
    let parent = tempfile::tempdir().unwrap();
    let [root, other, moved] =
        ["store", "other", "moved-away"].map(|name| parent.path().join(name));
    drop(KernelStore::open(&root).unwrap());
    drop(KernelStore::open(&other).unwrap());
    lay_sidecars(&other, 0o640);

    let error = KernelStore::open_with_hook_for_test(&root, |phase| {
        if phase == OpenPhase::BeforeDatabaseOpen {
            fs::rename(&root, &moved).unwrap();
            fs::rename(&other, &root).unwrap();
        }
    })
    .unwrap_err();
    assert_eq!(error, KernelError::Io);
    assert_eq!(sidecar_modes(&root), [0o640; 2]);
}

/// A pristine root replaced by an empty owner-only directory before the
/// database is created must not have a database bootstrapped into the
/// replacement: the file is created below the held root, and SQLite must find
/// exactly that file before any schema is written.
#[test]
fn a_pristine_root_replaced_before_bootstrap_receives_no_database() {
    use std::os::unix::fs::PermissionsExt;
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("store");
    let other = parent.path().join("other");
    std::fs::create_dir(&other).unwrap();
    std::fs::set_permissions(&other, std::fs::Permissions::from_mode(0o700)).unwrap();
    let moved = parent.path().join("moved-away");

    let error = KernelStore::open_with_hook_for_test(&root, |phase| {
        if phase == OpenPhase::BeforeDatabaseOpen {
            std::fs::rename(&root, &moved).unwrap();
            std::fs::rename(&other, &root).unwrap();
        }
    })
    .unwrap_err();
    assert_eq!(error, KernelError::Io);

    // The replacement holds no database of any size: not bootstrapped, not even
    // created empty by a SQLite open.
    assert!(
        !root.join("kernel.sqlite").exists(),
        "a database was created in the replacement directory"
    );
    // The held root's own pristine file is what a later open bootstraps.
    std::fs::rename(&root, &other).unwrap();
    std::fs::rename(&moved, &root).unwrap();
    drop(KernelStore::open(&root).unwrap());
    assert!(root.join("kernel.sqlite").metadata().unwrap().len() > 0);
}

/// The `leases` child is a mutable pathname. Renaming it beside a running
/// writer lets a second opener acquire a fresh lease, and fresh leases start
/// at the same epoch. The durable fence is what the two cannot share: the
/// second opener's lease must exceed the fence the database carries, and its
/// stamp then fences the first writer out.
#[test]
fn a_swapped_lease_directory_cannot_seat_a_second_writer_beside_the_first() {
    let dir = tempfile::tempdir().unwrap();
    let first = KernelStore::open(dir.path()).unwrap();
    let fence_before = inspect(dir.path(), |conn| {
        conn.query_row(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get::<_, i64>(0),
        )
        .unwrap()
    });

    // Same-UID actor moves the lease namespace aside; a second opener finds an
    // empty one and creates a lease whose epoch would otherwise repeat.
    fs::rename(dir.path().join("leases"), dir.path().join("leases-moved")).unwrap();
    let second = KernelStore::open(dir.path()).unwrap();
    let fence_after = inspect(dir.path(), |conn| {
        conn.query_row(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get::<_, i64>(0),
        )
        .unwrap()
    });
    assert!(
        fence_after > fence_before,
        "the second opener must raise the fence, not repeat it: {fence_before} -> {fence_after}"
    );

    // Exactly one of them writes: the first is fenced out on its next commit.
    let fenced = first
        .commit(commit_intent("first-after-swap"), |_| Ok(String::new()))
        .unwrap_err();
    assert_eq!(fenced, KernelError::FenceLost);
    second
        .commit(commit_intent("second-after-swap"), |_| Ok(String::new()))
        .unwrap();
    drop(second);
    drop(first);
}

/// A bootstrap keeps the descriptor of the file it created, so a file swapped
/// under the same name before SQLite opens it is refused before any schema is
/// written into it.
#[test]
fn a_database_file_swapped_during_bootstrap_receives_no_schema() {
    use std::os::unix::fs::PermissionsExt;
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("store");
    let planted = parent.path().join("planted.sqlite");
    fs::write(&planted, b"").unwrap();
    fs::set_permissions(&planted, fs::Permissions::from_mode(0o600)).unwrap();

    let error = KernelStore::open_with_hook_for_test(&root, |phase| {
        if phase == OpenPhase::AfterDatabaseCreated {
            fs::rename(
                root.join("kernel.sqlite"),
                parent.path().join("created-moved"),
            )
            .unwrap();
            fs::rename(&planted, root.join("kernel.sqlite")).unwrap();
        }
    })
    .unwrap_err();
    assert_eq!(error, KernelError::Io);
    assert_eq!(
        fs::metadata(root.join("kernel.sqlite")).unwrap().len(),
        0,
        "the planted file received a schema"
    );
}

/// The Kernel baseline before the use-outcome tables, frozen byte for byte as `sqlite_schema` held it, and its digest.
const PRIOR_BASELINE: &str = include_str!("fixtures/prior_kernel_baseline.sql");
const PRIOR_BASELINE_DIGEST: &str =
    "13437d62f69c77d1f5bdad72195473d1f409c2647efecdcac660554e5c1db07b";

/// A family laid down under the previous baseline, with a well-formed marker naming that baseline's digest.
fn prior_baseline(root: &Path) {
    let mut conn = Connection::open(core_path(root)).unwrap();
    apply_kernel_connection_profile(&mut conn, 5_000).unwrap();
    apply_prior_baseline(&conn);
}

/// [`prior_baseline`] as a first open of its own build writes it: in the database's first transaction, in rollback mode.
fn prior_baseline_at_once(root: &Path) {
    let conn = Connection::open(core_path(root)).unwrap();
    conn.execute_batch("BEGIN").unwrap();
    apply_prior_baseline(&conn);
    conn.execute_batch("COMMIT").unwrap();
}

fn apply_prior_baseline(conn: &Connection) {
    conn.pragma_update(None, "application_id", KERNEL_APPLICATION_ID)
        .unwrap();
    conn.pragma_update(None, "user_version", DIRECT_FORMAT_EPOCH)
        .unwrap();
    conn.execute_batch(PRIOR_BASELINE).unwrap();
    conn.execute("INSERT INTO writer_fence(id) VALUES(0)", [])
        .unwrap();
    let digest = kernel_schema_digest(conn).unwrap();
    assert_eq!(digest, PRIOR_BASELINE_DIGEST);
    assert_ne!(
        kernel::kernel_baseline_digest().unwrap(),
        PRIOR_BASELINE_DIGEST
    );
    conn.execute(
        "INSERT INTO kernel_format_marker(
             singleton,format_epoch,database_incarnation_id,schema_digest,created_at,marker_digest
         ) VALUES (1,?1,?2,?3,1000,?4)",
        (
            DIRECT_FORMAT_EPOCH,
            INCARNATION,
            &digest,
            marker_digest(DIRECT_FORMAT_EPOCH, &digest),
        ),
    )
    .unwrap();
}

/// A family of the previous baseline is refused as `IdentityMismatch`, and its main file and `-wal` stay byte-identical.
#[test]
fn a_family_created_under_the_previous_baseline_is_refused_untouched() {
    let dir = tempfile::tempdir().unwrap();
    prior_baseline(dir.path());
    let (before_main, before_wal) = write_wal_sentinel_and_snapshot(dir.path(), b"prior wal");
    set_mode(&wal_path(dir.path()), 0o640);

    assert_eq!(
        KernelStore::open(dir.path()).unwrap_err(),
        KernelError::IdentityMismatch
    );
    assert_eq!(mode_of(&wal_path(dir.path())), 0o640);
    assert_family_bytes_unchanged(dir.path(), &before_main, &before_wal, "prior baseline");
    assert_refusal_left_only_open_scaffolding(dir.path());
}

/// The one lease file of the store at `root`.
fn lease_file(root: &Path) -> PathBuf {
    fs::read_dir(root.join("leases"))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|end| end == "lease"))
        .expect("the lease file")
}

/// A power cut can leave a lease file that an earlier build made a name with no bytes: that build never synced it,
/// and the syncs of the root's other entries make the name durable. The durable fence is the floor the open already
/// raises the lease above where its epoch does not exceed it, as behind a lease directory that was lost. An
/// open that reads the file's epoch before it has read that fence refuses this root at every open from then on.
#[test]
fn a_lease_file_left_empty_reopens_above_the_durable_fence() {
    let dir = tempfile::tempdir().unwrap();
    // Behind a fence of 1, a second epoch issued with no floor would be 2 and pass.
    drop(KernelStore::open(dir.path()).unwrap());
    let first = KernelStore::open(dir.path()).unwrap();
    let first_epoch = first.lease_epoch();
    drop(first);

    let lease = lease_file(dir.path());
    fs::write(&lease, b"").unwrap();

    let second = KernelStore::open(dir.path()).expect("open behind an empty lease file");
    assert!(second.lease_epoch() > first_epoch);
    assert_eq!(
        inspect(dir.path(), |conn| conn.query_row(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get::<_, i64>(0)
        ))
        .unwrap(),
        i64::try_from(second.lease_epoch()).unwrap()
    );
}

#[cfg(target_os = "linux")]
const LOCKED_ROOT_ENV: &str = "EIDNARA_TEST_KERNEL_LOCKED_ROOT";

#[cfg(target_os = "linux")]
#[test]
#[ignore = "child role; the parent test launches it"]
fn a_process_opens_a_kernel_store_and_keeps_it() {
    let root = std::env::var_os(LOCKED_ROOT_ENV).expect("the root");
    std::mem::forget(KernelStore::open(root).expect("the open"));
    std::process::exit(0);
}

/// The open keeps its writer, its artifact census and its restore decision from ahead of the fence's read. An open
/// that lets the lease go to take it again above the fence leaves a moment in which another opener writes or
/// restores the root, and none of the three is looked at again.
#[cfg(target_os = "linux")]
#[test]
fn an_open_behind_an_empty_lease_file_never_lets_its_lock_go() {
    let dir = tempfile::tempdir().unwrap();
    drop(KernelStore::open(dir.path()).unwrap());
    let lease = lease_file(dir.path());
    fs::write(&lease, b"").unwrap();

    let scratch = tempfile::tempdir().unwrap();
    let calls = scratch.path().join("calls.strace");
    let status = std::process::Command::new("strace")
        .args([
            "-f",
            "-y",
            "-qq",
            "-e",
            "signal=none",
            "-e",
            "trace=flock,close",
            "-o",
        ])
        .arg(&calls)
        .arg(std::env::current_exe().unwrap())
        .args([
            "--ignored",
            "--exact",
            "--test-threads=1",
            "a_process_opens_a_kernel_store_and_keeps_it",
        ])
        .env(LOCKED_ROOT_ENV, dir.path())
        .stdout(std::process::Stdio::null())
        .status()
        .expect("the test needs `strace` on the PATH");
    let calls = fs::read_to_string(&calls).unwrap_or_default();
    let locks: Vec<_> = calls
        .lines()
        .filter(|call| call.contains(".lease>"))
        .collect();
    assert!(
        locks.len() == 1 && locks[0].contains("LOCK_EX") && locks[0].ends_with(" = 0"),
        "{status:?}; the locks and closes of the lease file: {locks:?}"
    );
    assert!(status.success(), "the child: {status:?}");
}

/// A fence at the last epoch a row can hold has no successor. An open that raises its lease first writes an epoch
/// into the lease file that no row can hold, and refuses the store behind a repaired row too.
#[test]
fn an_exhausted_fence_is_refused_ahead_of_the_lease_and_its_repair_reopens() {
    let dir = tempfile::tempdir().unwrap();
    drop(KernelStore::open(dir.path()).unwrap());
    let fence = |epoch: i64| {
        let conn = rusqlite::Connection::open(dir.path().join("kernel.sqlite")).unwrap();
        conn.execute(
            "UPDATE writer_fence SET writer_epoch=?1 WHERE id=0",
            [epoch],
        )
        .unwrap();
    };
    let lease = lease_file(dir.path());
    fs::write(&lease, b"").unwrap();
    fence(i64::MAX);
    let refused = KernelStore::open(dir.path()).err();
    assert_eq!(refused, Some(KernelError::IdentityMismatch));
    assert_eq!(fs::read(&lease).unwrap(), b"00000000000000000001");
    fence(41);
    let repaired = KernelStore::open(dir.path()).expect("the open behind the repaired fence");
    assert_eq!(repaired.lease_epoch(), 42);
    drop(repaired);
    fence(i64::MAX - 1);
    let last = KernelStore::open(dir.path()).expect("the last epoch a row can hold");
    assert_eq!(last.lease_epoch(), i64::MAX as u64);
}

fn family_path(root: &Path, suffix: &str) -> PathBuf {
    root.join(format!("kernel.sqlite{suffix}"))
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, fs::Permissions::from_mode(mode)).unwrap();
}

fn mode_of(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn lay_sidecars(root: &Path, mode: u32) {
    // The sidecars are nonempty because SQLite sets the mode of an empty sidecar when it opens one.
    for (suffix, bytes) in [("-wal", 8), ("-shm", 32_768)] {
        fs::write(family_path(root, suffix), vec![0; bytes]).unwrap();
        set_mode(&family_path(root, suffix), mode);
    }
}

fn sidecar_modes(root: &Path) -> [u32; 2] {
    ["-wal", "-shm"].map(|suffix| mode_of(&family_path(root, suffix)))
}

/// The rollback journal SQLite leaves beside a database whose commit a process's end interrupts, by SQLite's file
/// format: the magic, the count of page records, a nonce, the database's size in pages before the transaction, a
/// sector size of 512 bytes and the page size, padded to one sector, then the record of `original`, if any: the
/// page's number, its content before the transaction, and the nonce plus the sum of every 200th byte of that content
/// from the page's end.
fn hot_journal(pages_before: u32, original: Option<(u32, &[u8])>) -> Vec<u8> {
    journal_under(0x463c_d129, pages_before, original)
}

/// [`hot_journal`] under the nonce `nonce`, which SQLite draws anew for each journal.
fn journal_under(nonce: u32, pages_before: u32, original: Option<(u32, &[u8])>) -> Vec<u8> {
    let mut journal = vec![0_u8; 512];
    journal[..8].copy_from_slice(&[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7]);
    journal[8..12].copy_from_slice(&u32::from(original.is_some()).to_be_bytes());
    journal[12..16].copy_from_slice(&nonce.to_be_bytes());
    journal[16..20].copy_from_slice(&pages_before.to_be_bytes());
    journal[20..24].copy_from_slice(&512_u32.to_be_bytes());
    journal[24..28].copy_from_slice(&4096_u32.to_be_bytes());
    if let Some((number, page)) = original {
        let checksum = (1..=20)
            .map(|step| u32::from(page[4096 - 200 * step]))
            .fold(nonce, u32::wrapping_add);
        journal.extend_from_slice(&number.to_be_bytes());
        journal.extend_from_slice(page);
        journal.extend_from_slice(&checksum.to_be_bytes());
    }
    journal
}

/// Lays a family, or derives a journal from the main file's bytes.
type Lay = fn(&Path);
type Journal = fn(&[u8]) -> Vec<u8>;

fn pages(main: &[u8]) -> u32 {
    u32::try_from(main.len() / 4096).unwrap()
}

/// The journal of the first open's schema, which found a database of no page.
fn no_page(_: &[u8]) -> Vec<u8> {
    hot_journal(0, None)
}

/// The journal of the first open's switch to WAL, which writes page 1 alone.
fn first_page(main: &[u8]) -> Vec<u8> {
    hot_journal(pages(main), Some((1, &before_the_switch(main))))
}

/// Page 1 of `main` as the database's first transaction leaves it: in rollback mode, with both change counters at one.
fn before_the_switch(main: &[u8]) -> Vec<u8> {
    let mut page = main[..4096].to_vec();
    page[18..20].copy_from_slice(&[1, 1]);
    for counter in [24..28, 92..96] {
        page[counter].copy_from_slice(&[0, 0, 0, 1]);
    }
    page
}

/// The first open's own first write: the schema, in one transaction, on a connection in rollback mode.
fn first_open_schema(root: &Path) {
    let mut conn = Connection::open(core_path(root)).unwrap();
    apply_kernel_schema(&mut conn, INCARNATION, 1_000).unwrap();
}

/// [`first_open_schema`] as a cut among its page writes leaves it: the first half of its pages.
fn half_a_schema(root: &Path) {
    first_open_schema(root);
    let main = fs::read(core_path(root)).unwrap();
    fs::write(core_path(root), &main[..main.len() / 8192 * 4096]).unwrap();
}

/// Lays `family` below a new directory `root` with the journal beside it, both owner-only as a first open makes them.
fn lay(root: &Path, family: Lay, journal: Journal) {
    fs::create_dir(root).unwrap();
    family(root);
    let journal = journal(&fs::read(core_path(root)).unwrap());
    fs::write(family_path(root, "-journal"), journal).unwrap();
    for file in [core_path(root), family_path(root, "-journal")] {
        fs::set_permissions(file, fs::Permissions::from_mode(0o600)).unwrap();
    }
}

fn execute(root: &Path, sql: &str) {
    let conn = Connection::open(core_path(root)).unwrap();
    conn.execute_batch(sql).unwrap();
}

fn commit_intent(key: &str) -> kernel::CommitIntent {
    kernel::CommitIntent {
        producer: "kernel-open-test".to_string(),
        operation_key: key.to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

/// A store that an open has used and closed, in WAL mode with no log beside it.
fn opened(root: &Path) {
    drop(KernelStore::open(root).unwrap());
    execute(root, "PRAGMA user_version;");
    assert!(!wal_path(root).exists());
}

/// [`opened`] with one commit.
fn committed_wal(root: &Path) {
    let store = KernelStore::open(root).unwrap();
    store
        .commit(commit_intent("held"), |_| Ok(String::new()))
        .unwrap();
    drop(store);
    opened(root);
}

/// [`committed_wal`] in rollback mode.
fn committed(root: &Path) {
    committed_wal(root);
    execute(root, "PRAGMA journal_mode=DELETE;");
    assert_eq!(fs::read(core_path(root)).unwrap()[18..20], [1, 1]);
}

/// What stands under a name: a file with its bytes, a link with its target, or an entry of another kind.
#[derive(PartialEq)]
enum Entry {
    File(Vec<u8>),
    Link(PathBuf),
    Other(fs::FileType),
}

/// Every entry of the family by its name below `root`.
fn family_entries(root: &Path) -> BTreeMap<OsString, Entry> {
    fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| {
            let name = entry.file_name();
            name.to_string_lossy().starts_with("kernel.sqlite")
        })
        .map(|entry| {
            let kind = entry.file_type().unwrap();
            let stands = if kind.is_file() {
                Entry::File(fs::read(entry.path()).unwrap())
            } else if kind.is_symlink() {
                Entry::Link(fs::read_link(entry.path()).unwrap())
            } else {
                Entry::Other(kind)
            };
            (entry.file_name(), stands)
        })
        .collect()
}

/// Opens `root` and answers how it was refused, where it was, and whether every entry of the family stands as it did.
/// The open runs on a thread of its own, so one that waits on an entry fails the test in place of holding it.
fn open_over(root: &Path) -> (Option<KernelError>, bool) {
    let before = family_entries(root);
    let (answer, answered) = std::sync::mpsc::channel();
    let opened = root.to_path_buf();
    std::thread::spawn(move || answer.send(KernelStore::open(opened).err()));
    let error = answered
        .recv_timeout(std::time::Duration::from_secs(30))
        .expect("the open answers");
    (error, family_entries(root) == before)
}

/// A family that lacks one mark of a cut first open is refused byte for byte with its journal in place. Each row pairs
/// a store that is none with a journal of the right shape, or an unused schema with a journal of another shape; the
/// commit beside a journal of a data page is neither. The last rows pair half a schema, which the schema's own
/// journal alone marks, with a journal of another shape.
#[test]
fn a_family_that_no_cut_first_open_left_keeps_its_bytes_and_its_journal() {
    let sibling: Lay = |root| {
        let id = storage::APPLICATION_ID;
        execute(
            root,
            &format!("PRAGMA application_id={id}; CREATE TABLE legacy(value TEXT);"),
        );
    };
    let drifted: Lay = |root| {
        first_open_schema(root);
        execute(root, "CREATE TABLE unexpected(value INTEGER) STRICT;");
    };
    let unfenced_commit: Lay = |root| {
        first_open_schema(root);
        execute(
            root,
            "INSERT INTO commit_log(
                 transaction_id,writer_epoch,producer,operation_key,request_digest,recorded_at,actor,cause
             ) VALUES('t1',1,'fixture','t1','',1,'actor','cause')",
        );
    };
    let data_page: Journal =
        |main| hot_journal(pages(main), Some((pages(main), &main[main.len() - 4096..])));
    let no_record: Journal = |main| hot_journal(pages(main), None);
    let fewer_pages: Journal =
        |main| hot_journal(pages(main) - 1, Some((1, &before_the_switch(main))));
    let no_magic: Journal = |main| altered(no_page(main), 7, 0xd6);
    let cut_header: Journal = |main| no_page(main)[..511].to_vec();
    let longer_sector: Journal = |main| altered(no_page(main), 22, 0x10);
    let no_sector: Journal = |main| altered(no_page(main), 22, 0);
    let no_page_size: Journal = |main| altered(no_page(main), 26, 0);
    let cut_record: Journal = |main| {
        let journal = first_page(main);
        journal[..journal.len() - 1].to_vec()
    };
    let wrong_checksum: Journal = |main| {
        let journal = first_page(main);
        let last = journal.len() - 1;
        let wrong = journal[last] ^ 1;
        altered(journal, last, wrong)
    };
    // Page 1 of a database with another `user_version`, which its transaction set to this build's.
    let other_version: Journal = |main| {
        let page = altered(before_the_switch(main), 63, 7);
        hot_journal(pages(main), Some((1, &page)))
    };
    let other_format: Journal = |main| {
        let page = altered(before_the_switch(main), 18, 9);
        hot_journal(pages(main), Some((1, &page)))
    };
    // Page 1 as the switch finds it, recorded under the number of another page.
    let second_page: Journal = |main| hot_journal(pages(main), Some((2, &before_the_switch(main))));
    // A first open's journal with four bytes behind it that spell no magic, so no name: its length alone tells it from
    // the journal that the transaction writes.
    let longer_no_page: Journal = |main| [no_page(main), vec![0; 4]].concat();
    let longer_first_page: Journal = |main| [first_page(main), vec![0; 4]].concat();
    let schema: Lay = first_open_schema;
    let part_of_a_page: Lay = |root| {
        first_open_schema(root);
        let mut main = fs::read(core_path(root)).unwrap();
        main.push(0);
        fs::write(core_path(root), main).unwrap();
    };
    let cases = [
        ("a sibling store", sibling, first_page as Journal),
        ("a drifted schema", drifted, first_page),
        ("an earlier baseline", prior_baseline, first_page),
        ("a commit, first page", committed, first_page),
        ("a commit, data page", committed, data_page),
        ("a commit in WAL mode", committed_wal, first_page),
        ("a commit, no fence", unfenced_commit, first_page),
        ("an opened store", opened, first_page),
        ("part of a page more", part_of_a_page, first_page),
        ("no magic", schema, no_magic),
        ("a cut header", schema, cut_header),
        ("a longer sector", schema, longer_sector),
        ("no sector", schema, no_sector),
        ("no page size", schema, no_page_size),
        ("no record", schema, no_record),
        ("fewer pages", schema, fewer_pages),
        ("a cut record", schema, cut_record),
        ("a wrong checksum", schema, wrong_checksum),
        ("another version", schema, other_version),
        ("another format", schema, other_format),
        ("a record of page 2", schema, second_page),
        ("a longer journal of no page", schema, longer_no_page),
        ("a longer journal of page 1", schema, longer_first_page),
        // The part that a cut lets through is taken beside the schema's journal alone.
        ("half the schema, a record", half_a_schema, first_page),
        ("half the schema, no magic", half_a_schema, no_magic),
    ];
    let mut changed = Vec::new();
    for (name, family, journal) in cases {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("kernel");
        lay(&root, family, journal);
        let (error, kept) = open_over(&root);
        if !kept || error != Some(KernelError::Inconclusive) {
            changed.push(format!("{name}: kept {kept}, answered {error:?}"));
        }
    }
    assert_eq!(changed, Vec::<String>::new());
}

/// The schema's journal says that the database held no page, and a store may stand beside it that is no cut first open:
/// one put into the root of a first open that was cut, or another build's. None of these is emptied, whole or damaged;
/// the one part of another build's store that is emptied is the limit that `KernelStore::open` names, and no row lays
/// it. A copy that SQLite writes in one transaction has the residue's change counter, whatever it holds.
#[test]
fn a_store_beside_the_journal_of_a_cut_schema_keeps_its_bytes() {
    fn vacuumed(root: &Path) {
        let copy = root.with_file_name("copy");
        committed(root);
        let store = Connection::open(core_path(root)).unwrap();
        let into = copy.to_str().unwrap();
        store.execute("VACUUM INTO ?1", [into]).unwrap();
        drop(store);
        fs::rename(copy, core_path(root)).unwrap();
    }
    fn halve(root: &Path) {
        let main = fs::read(core_path(root)).unwrap();
        assert!(main.len() >= 8192);
        fs::write(core_path(root), &main[..main.len() / 8192 * 4096]).unwrap();
    }
    let half: Lay = |root| {
        committed(root);
        halve(root);
    };
    let unread_copy: Lay = |root| {
        vacuumed(root);
        let mut main = fs::read(core_path(root)).unwrap();
        main[4096..].fill(0);
        fs::write(core_path(root), main).unwrap();
    };
    let half_a_copy: Lay = |root| {
        vacuumed(root);
        halve(root);
    };
    let half_a_backup: Lay = |root| {
        let copy = root.with_file_name("copy");
        committed_wal(root);
        let store = Connection::open(core_path(root)).unwrap();
        store.backup("main", &copy, None).unwrap();
        drop(store);
        fs::rename(copy, core_path(root)).unwrap();
        halve(root);
    };
    let sibling: Lay = |root| {
        let id = storage::APPLICATION_ID;
        let legacy = "CREATE TABLE legacy(value TEXT);";
        execute(
            root,
            &format!("BEGIN; PRAGMA application_id={id}; {legacy} COMMIT;"),
        );
    };
    let half_a_baseline: Lay = |root| {
        prior_baseline_at_once(root);
        halve(root);
    };
    let as_many_changes: Lay = |root| {
        prior_baseline_at_once(root);
        count_the_changes_of_this_builds_schema(root);
    };
    // The two rows above at once: the count is this build's and the file is short, but page 1 counts the pages of
    // the earlier baseline's schema.
    let half_of_as_many_changes: Lay = |root| {
        prior_baseline_at_once(root);
        count_the_changes_of_this_builds_schema(root);
        halve(root);
    };
    // This build's schema cut short, under a format epoch that is not this build's.
    let half_of_another_epoch: Lay = |root| {
        first_open_schema(root);
        let main = altered(fs::read(core_path(root)).unwrap(), 63, 7);
        fs::write(core_path(root), main).unwrap();
        halve(root);
    };
    // A file of 1,024-byte pages holds fewer pages of 4,096 bytes by its length than its header counts. This one is
    // whole, and its page 1 has every mark of the part that a cut lets through but the page size: the first change
    // counter, this build's epoch and count of schema changes, and as many pages as this build's schema takes. Its
    // one row fills an overflow page of 1,020 bytes for each of those pages but page 1 and the table's own.
    let smaller_pages: Lay = |root| {
        let (id, epoch) = (KERNEL_APPLICATION_ID, DIRECT_FORMAT_EPOCH);
        let schema_pages = u32::from_be_bytes(first_open_header()[28..32].try_into().unwrap());
        let held = format!(
            "CREATE TABLE held(value BLOB); INSERT INTO held VALUES(zeroblob({}));",
            1020 * (schema_pages - 2)
        );
        execute(
            root,
            &format!(
                "PRAGMA page_size=1024; BEGIN; PRAGMA application_id={id}; PRAGMA user_version={epoch}; {held} COMMIT;"
            ),
        );
        count_the_changes_of_this_builds_schema(root);
        let main = fs::read(core_path(root)).unwrap();
        assert_eq!(main[16..18], [4, 0]);
        assert_eq!(main.len() / 1024, usize::try_from(schema_pages).unwrap());
        assert!(reads_as_a_first_opens(&main));
    };
    // A whole copy of a store that holds a commit, with page 1 as the part that a cut lets through has it: the first
    // change counter, this build's epoch and as many pages, and the count of schema changes that a copy has where its
    // source's schema takes one change fewer than this build's. The file is as long as page 1 says, which alone tells
    // it from that part.
    let whole_copy_of_as_many_changes: Lay = |root| {
        vacuumed(root);
        count_the_changes_of_this_builds_schema(root);
        let main = fs::read(core_path(root)).unwrap();
        assert!(reads_as_a_first_opens(&main));
        assert_eq!(main[28..32], pages(&main).to_be_bytes());
    };
    // Each row says whether the file's change counter is the residue's.
    let cases: [(&str, Lay, bool); 16] = [
        ("a commit", committed, false),
        ("a commit in WAL mode", committed_wal, false),
        ("an opened store", opened, false),
        ("a commit, half the pages", half, false),
        ("a vacuumed copy", vacuumed, true),
        ("a vacuumed copy, one page left", unread_copy, true),
        ("a vacuumed copy, half the pages", half_a_copy, true),
        ("a backup, half the pages", half_a_backup, true),
        ("a sibling store", sibling, true),
        ("an earlier baseline", prior_baseline_at_once, true),
        ("an earlier baseline, half the pages", half_a_baseline, true),
        ("one of as many changes", as_many_changes, true),
        (
            "one of as many changes, half the pages",
            half_of_as_many_changes,
            true,
        ),
        ("another epoch, half the pages", half_of_another_epoch, true),
        ("a whole store of smaller pages", smaller_pages, true),
        (
            "a whole copy of as many changes",
            whole_copy_of_as_many_changes,
            true,
        ),
    ];
    let mut changed = Vec::new();
    for (name, family, first_change) in cases {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("kernel");
        lay(&root, family, no_page);
        let counter = fs::read(core_path(&root)).unwrap()[24..28].to_vec();
        assert_eq!(counter == [0, 0, 0, 1], first_change, "{name}: {counter:?}");
        let (error, kept) = open_over(&root);
        if !kept || error != Some(KernelError::Inconclusive) {
            changed.push(format!("{name}: kept {kept}, answered {error:?}"));
        }
    }
    assert_eq!(changed, Vec::<String>::new());
}

/// The database header of the main file that this build's first open leaves behind its schema.
fn first_open_header() -> Vec<u8> {
    let dir = tempfile::tempdir().unwrap();
    first_open_schema(dir.path());
    fs::read(core_path(dir.path())).unwrap()[..100].to_vec()
}

/// Whether page 1 of `main` holds what the part of this build's first open is known by, beside the first change
/// counter: the counts of pages and of schema changes, and the format epoch.
fn reads_as_a_first_opens(main: &[u8]) -> bool {
    let schema = first_open_header();
    [28..32, 40..44, 60..64]
        .into_iter()
        .all(|field| main[field.clone()] == schema[field])
}

/// Gives the main file below `root` the count of schema changes that this build's first open leaves.
fn count_the_changes_of_this_builds_schema(root: &Path) {
    let schema = first_open_header();
    let mut main = fs::read(core_path(root)).unwrap();
    assert_ne!(main[40..44], schema[40..44]);
    main[40..44].copy_from_slice(&schema[40..44]);
    fs::write(core_path(root), main).unwrap();
}

/// `bytes` with `value` at `at`.
fn altered(mut bytes: Vec<u8>, at: usize, value: u8) -> Vec<u8> {
    assert_ne!(bytes[at], value);
    bytes[at] = value;
    bytes
}

/// The residue of a cut first open with one entry of the family changed is refused with every entry as it stands: a
/// file named as the log or the index, a journal that is no file, and a main file that a first open does not make. The
/// rollback would empty a file with a second link under its other name too, and the open takes no emptied file that
/// is not its owner's alone.
#[test]
fn a_cut_first_open_beside_another_entry_keeps_its_bytes_and_its_journal() {
    fn replace_journal(root: &Path, make: impl FnOnce(&Path)) {
        let journal = family_path(root, "-journal");
        fs::rename(&journal, root.with_file_name("elsewhere")).unwrap();
        make(&journal);
    }
    let log: Lay = |root| fs::write(wal_path(root), b"no log").unwrap();
    let index: Lay = |root| fs::write(family_path(root, "-shm"), b"no index").unwrap();
    let link: Lay = |root| {
        replace_journal(root, |journal| {
            std::os::unix::fs::symlink("../elsewhere", journal).unwrap();
        });
    };
    let directory: Lay = |root| replace_journal(root, |journal| fs::create_dir(journal).unwrap());
    let fifo: Lay = |root| {
        replace_journal(root, |journal| {
            let made = std::process::Command::new("mkfifo").arg(journal).status();
            assert!(made.unwrap().success());
        });
    };
    let readable: Lay = |root| {
        fs::set_permissions(core_path(root), fs::Permissions::from_mode(0o644)).unwrap();
    };
    let second_link: Lay =
        |root| fs::hard_link(core_path(root), root.with_file_name("other")).unwrap();
    let readable_journal: Lay = |root| {
        let journal = family_path(root, "-journal");
        fs::set_permissions(journal, fs::Permissions::from_mode(0o644)).unwrap();
    };
    let second_journal_link: Lay = |root| {
        fs::hard_link(family_path(root, "-journal"), root.with_file_name("other")).unwrap();
    };
    let cases = [
        ("a file named as the log", log),
        ("a file named as the index", index),
        ("a linked journal", link),
        ("a directory as journal", directory),
        ("a FIFO as journal", fifo),
        ("a main file others read", readable),
        ("a main file of two names", second_link),
        ("a journal others read", readable_journal),
        ("a journal of two names", second_journal_link),
    ];
    let mut changed = Vec::new();
    for (name, change) in cases {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("kernel");
        lay(&root, first_open_schema, no_page);
        change(&root);
        let (error, kept) = open_over(&root);
        if !kept || error != Some(KernelError::Inconclusive) {
            changed.push(format!("{name}: kept {kept}, answered {error:?}"));
        }
    }
    assert_eq!(changed, Vec::<String>::new());
}

/// A database that is not Eidnara's is told apart by its header, beside a journal that would empty it, whether or not a
/// connection can read the rest of it.
#[test]
fn a_foreign_database_beside_a_journal_of_no_page_keeps_its_bytes() {
    let foreign: Lay = |root| execute(root, "CREATE TABLE theirs(value TEXT);");
    // Half of this build's schema under an application id that is not the kernel's: page 1 has every mark of the part
    // that a cut lets through, and the header alone tells that the file is no kernel store's. The same half under the
    // kernel's id is taken: `a_first_open_cut_between_its_page_writes_is_made_again`.
    let foreign_cut: Lay = |root| {
        half_a_schema(root);
        let main = altered(fs::read(core_path(root)).unwrap(), 68, 0x5a);
        fs::write(core_path(root), main).unwrap();
    };
    for family in [foreign, foreign_cut] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("kernel");
        lay(&root, family, no_page);
        assert_eq!(open_over(&root), (Some(KernelError::Foreign), true));
    }
}

/// SQLite follows a super-journal's name at a journal's end, in any directory, and removes the file it names once the
/// rollback is done. A first open writes no such name, so a journal that ends in one is left alone with that file,
/// whether the name stands behind the journal or inside the record of the switch's, as the last bytes of page 1.
#[test]
fn a_journal_that_names_another_file_is_not_rolled_back() {
    // The name's record: the name, its length, the sum of its bytes, and the journal's magic.
    fn naming(outside: &Path) -> Vec<u8> {
        let name = outside.to_str().unwrap().as_bytes();
        let sum: u32 = name.iter().map(|byte| u32::from(*byte)).sum();
        let mut record = name.to_vec();
        record.extend_from_slice(&u32::try_from(name.len()).unwrap().to_be_bytes());
        record.extend_from_slice(&sum.to_be_bytes());
        record.extend_from_slice(&[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7]);
        record
    }
    for (family, journal) in [
        (first_open_schema as Lay, no_page as Journal),
        (first_open_schema, first_page),
        (half_a_schema, no_page),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("kernel");
        lay(&root, family, journal);
        let outside = dir.path().join("outside");
        fs::write(&outside, b"kept").unwrap();
        // Ahead of the name stands a page number that no page has.
        let mut bytes = fs::read(family_path(&root, "-journal")).unwrap();
        bytes.extend_from_slice(&u32::MAX.to_be_bytes());
        bytes.extend_from_slice(&naming(&outside));
        fs::write(family_path(&root, "-journal"), bytes).unwrap();

        let answer = open_over(&root);
        assert_eq!(fs::read(&outside).ok().as_deref(), Some(&b"kept"[..]));
        assert_eq!(answer, (Some(KernelError::Inconclusive), true));
    }

    // Inside the switch's record: page 1 ends in the name's record up to the first half of the magic, in a free
    // block that the page's cells make room for, and the journal's nonce makes the record's checksum the other half.
    // The main file is still this build's unused schema, and the journal still equals what the switch writes: the
    // control below holds the first, and the second is held by the builder of every switch's journal here.
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("kernel");
    lay(&root, first_open_schema, first_page);
    let outside = dir.path().join("outside");
    fs::write(&outside, b"kept").unwrap();
    let record = naming(&outside);
    let (tail, block) = (&record[..record.len() - 4], record.len());
    let mut main = fs::read(core_path(&root)).unwrap();
    let read = |page: &[u8], at: usize| usize::from(u16::from_be_bytes([page[at], page[at + 1]]));
    let write = |page: &mut [u8], at: usize, value: usize| {
        page[at..at + 2].copy_from_slice(&u16::try_from(value).unwrap().to_be_bytes());
    };
    // Page 1's tree header stands behind the file's, at byte 100: the first free block, the count of cells and the
    // start of their content, then the cells' offsets, behind four more bytes where the page is no leaf.
    let offsets = if main[100] == 5 { 112 } else { 108 };
    let (count, content) = (read(&main, 103), read(&main, 105));
    assert_eq!(read(&main, 101), 0);
    assert!(offsets + 2 * count + block <= content);
    main.copy_within(content..4096, content - block);
    for offset in (offsets..offsets + 2 * count).step_by(2) {
        let moved = read(&main, offset) - block;
        write(&mut main, offset, moved);
    }
    write(&mut main, 105, content - block);
    write(&mut main, 101, 4096 - block);
    write(&mut main, 4096 - block, 0);
    write(&mut main, 4096 - block + 2, block);
    main[4096 - tail.len()..4096].copy_from_slice(tail);
    fs::write(core_path(&root), &main).unwrap();
    let mut journal = first_page(&main);
    let (nonce, checksum) = (12..16, journal.len() - 4..journal.len());
    let word = |bytes: &[u8]| u32::from_be_bytes(bytes.try_into().unwrap());
    let second_half = word(&record[record.len() - 4..]);
    let moved = second_half.wrapping_sub(word(&journal[checksum.clone()]));
    let turned = word(&journal[nonce.clone()]).wrapping_add(moved);
    journal[nonce].copy_from_slice(&turned.to_be_bytes());
    journal[checksum].copy_from_slice(&second_half.to_be_bytes());
    assert!(journal.ends_with(&record[record.len() - 8..]));
    let switched = Some((1, &before_the_switch(&main)[..]));
    assert_eq!(journal, journal_under(turned, pages(&main), switched));
    fs::write(family_path(&root, "-journal"), journal).unwrap();

    // The control: the same main file beside the switch's journal under a nonce that spells no magic. Its rollback
    // keeps the store, so the edited page 1 still counts as an unused schema's, and the journal's end alone refuses
    // the family above.
    let control = dir.path().join("control");
    lay(&control, first_open_schema, first_page);
    fs::write(core_path(&control), &main).unwrap();
    fs::write(family_path(&control, "-journal"), first_page(&main)).unwrap();
    assert_eq!(recovered_incarnation(&control), INCARNATION);

    let answer = open_over(&root);
    assert_eq!(fs::read(&outside).ok().as_deref(), Some(&b"kept"[..]));
    assert_eq!(answer, (Some(KernelError::Inconclusive), true));
}

/// The rollback writes to the main file, so it runs under the writer's lease: behind another holder's lease the
/// residue of a cut first open keeps its bytes.
#[test]
fn a_cut_first_open_is_left_as_it_is_while_another_opener_holds_the_lease() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("kernel");
    lay(&root, first_open_schema, no_page);
    let leases = lease::FileLeaseStore::new(root.join("leases")).unwrap();
    let key = lease::LeaseKey::new("eidnara-kernel", "sqlite", "kernel");
    let _held = leases.acquire(&key).unwrap();
    assert_eq!(open_over(&root), (Some(KernelError::Held), true));
}

/// A root, a main file or a journal replaced behind the inspection is not rolled back: what stands there now was not
/// inspected, although each replacement here is a cut first open too. Neither is a family that lost a mark behind the
/// inspection with every name still on its file: a main file written in place, one given a second name, a log put
/// beside it. The change falls behind the open of the rollback's connection, ahead of its checks.
#[test]
fn a_cut_first_open_replaced_behind_its_inspection_is_not_rolled_back() {
    fn take(root: &Path, other: &Path, suffix: &str) {
        fs::rename(family_path(other, suffix), family_path(root, suffix)).unwrap();
    }
    fn swap_root(root: &Path, other: &Path) {
        fs::rename(root, root.with_file_name("moved-away")).unwrap();
        fs::rename(other, root).unwrap();
    }
    type Swap = fn(&Path, &Path);
    let swaps: [(&str, Swap); 7] = [
        ("the main file", |root, other| take(root, other, "")),
        ("the journal", |root, other| take(root, other, "-journal")),
        ("the root", swap_root),
        ("a root with the same main file", |root, other| {
            fs::remove_file(core_path(other)).unwrap();
            fs::hard_link(core_path(root), core_path(other)).unwrap();
            swap_root(root, other);
        }),
        ("a main file written in place", |root, _| {
            let main = altered(fs::read(core_path(root)).unwrap(), 68, 0);
            fs::write(core_path(root), main).unwrap();
        }),
        ("a main file given a second name", |root, _| {
            fs::hard_link(core_path(root), root.with_file_name("second-name")).unwrap();
        }),
        ("a log put beside it", |root, _| {
            fs::write(wal_path(root), b"no log").unwrap();
        }),
    ];
    let mut rolled_back = Vec::new();
    for (name, swap) in swaps {
        let parent = tempfile::tempdir().unwrap();
        let root = parent.path().join("store");
        let other = parent.path().join("other");
        lay(&root, first_open_schema, no_page);
        lay(&other, first_open_schema, no_page);
        let mut swapped = None;
        let error = KernelStore::open_with_hook_for_test(&root, |phase| {
            if phase == OpenPhase::BeforeFirstOpenRollback {
                swap(&root, &other);
                swapped = Some(family_entries(&root));
            }
        })
        .err();
        let kept = swapped == Some(family_entries(&root));
        if !kept || error != Some(KernelError::Io) {
            rolled_back.push(format!("{name}: kept {kept}, answered {error:?}"));
        }
    }
    assert_eq!(rolled_back, Vec::<String>::new());
}

/// A store whose file cannot be read is unavailable and no store that this build cannot use: it keeps its bytes and
/// opens once the file can be read.
#[test]
fn a_store_whose_file_cannot_be_read_is_an_io_failure_and_opens_once_it_can() {
    assert!(
        !rustix::process::geteuid().is_root(),
        "the mode below stops no read of root's"
    );
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("kernel");
    drop(KernelStore::open(&root).unwrap());
    let kept = fs::read(core_path(&root)).unwrap();
    let mode = |mode| fs::set_permissions(core_path(&root), fs::Permissions::from_mode(mode));
    mode(0o000).unwrap();
    assert_eq!(
        KernelStore::open(&root).map(drop).unwrap_err(),
        KernelError::Io
    );
    mode(0o600).unwrap();
    assert_eq!(fs::read(core_path(&root)).unwrap(), kept);
    drop(KernelStore::open(&root).unwrap());
}

/// A page that the check of the whole file reads and finds damaged is a verdict on the store, which a failed read is
/// not: the store is refused as one whose identity cannot be established, and keeps its bytes.
#[test]
fn a_store_with_a_damaged_page_is_inconclusive_and_keeps_its_bytes() {
    use std::os::unix::fs::FileExt as _;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("kernel");
    drop(KernelStore::open(&root).unwrap());
    let page: u32 = inspect(&root, |conn| {
        let of = "SELECT rootpage FROM sqlite_schema WHERE name='commit_log'";
        conn.query_row(of, [], |row| row.get(0)).unwrap()
    });
    let file = fs::OpenOptions::new()
        .write(true)
        .open(core_path(&root))
        .unwrap();
    file.write_all_at(&[0x5a; 4_096], u64::from(page - 1) * 4_096)
        .unwrap();
    let damaged = fs::read(core_path(&root)).unwrap();
    assert_eq!(
        KernelStore::open(&root).map(drop).unwrap_err(),
        KernelError::Inconclusive
    );
    assert_eq!(fs::read(core_path(&root)).unwrap(), damaged);
}

/// A page that the check of the whole file cannot read makes the store unavailable. SQLite reports such a page as a
/// row of its check and not as an error. The log here ends ahead of a page that its index, which `holder` keeps,
/// holds to be there. A change of the engine's words for the row fails this test.
#[test]
fn a_store_with_a_page_that_its_check_cannot_read_is_an_io_failure_and_opens_once_it_can() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("kernel");
    drop(KernelStore::open(&root).unwrap());
    let holder = Connection::open(core_path(&root)).unwrap();
    // The one page this writes is the fence's own, so the header and the schema are read from the main file.
    let raised = "UPDATE writer_fence SET writer_epoch=writer_epoch+1 WHERE id=0";
    assert_eq!(holder.execute(raised, []), Ok(1));
    let log = fs::read(wal_path(&root)).unwrap();
    let log_file = fs::OpenOptions::new()
        .write(true)
        .open(wal_path(&root))
        .unwrap();
    log_file.set_len(32).unwrap();
    let report: String = Connection::open(core_path(&root))
        .unwrap()
        .query_row("PRAGMA quick_check(1)", [], |row| row.get(0))
        .unwrap();
    assert!(
        report.contains(": unable to get the page. error code=522"),
        "SQLITE_IOERR_SHORT_READ in the engine's row: {report}"
    );
    let main = fs::read(core_path(&root)).unwrap();
    let cut = fs::read(wal_path(&root)).unwrap();
    assert_eq!(
        KernelStore::open(&root).map(drop).unwrap_err(),
        KernelError::Io
    );
    // `holder` stands, so no close here is the last and a checkpoint at a close is outside what this shows.
    assert_family_bytes_unchanged(&root, &main, &cut, "a page that cannot be read");
    fs::write(wal_path(&root), log).unwrap();
    drop(KernelStore::open(&root).unwrap());
}

#[path = "support/wal_recovery_lock.rs"]
mod wal_recovery_lock;

/// A store whose log another connection recovers past the busy timeout is busy, and opens once that ends.
#[test]
fn a_store_whose_log_is_locked_past_the_busy_timeout_is_busy_and_opens_behind_the_lock() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("kernel");
    drop(KernelStore::open(&root).unwrap());
    let writer = Connection::open(core_path(&root)).unwrap();
    let raised = "UPDATE writer_fence SET writer_epoch=writer_epoch+1 WHERE id=0";
    assert_eq!(writer.execute(raised, []), Ok(1));
    let lock = wal_recovery_lock::WalRecoveryLock::hold(&root);
    let main = fs::read(core_path(&root)).unwrap();
    let log = fs::read(wal_path(&root)).unwrap();
    assert!(!log.is_empty());
    let opened = KernelStore::open(&root).map(drop);
    assert_family_bytes_unchanged(&root, &main, &log, "a log that is locked");
    lock.release();
    assert_eq!(opened.unwrap_err(), KernelError::Busy);
    drop(KernelStore::open(&root).unwrap());
}

/// A rollback that SQLite cannot carry out is a failure of the store's file and no verdict on what it holds. A main
/// file that its owner may not write stands for it; the root is recovered once the file can be written.
#[test]
fn a_cut_first_open_whose_rollback_fails_is_an_io_failure_and_keeps_its_bytes() {
    if rustix::process::geteuid().is_root() {
        return; // The mode below stops no write of root's.
    }
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("kernel");
    lay(&root, first_open_schema, no_page);
    let mode = |mode| fs::set_permissions(core_path(&root), fs::Permissions::from_mode(mode));
    mode(0o400).unwrap();
    assert_eq!(open_over(&root), (Some(KernelError::Io), true));
    mode(0o600).unwrap();
    drop(KernelStore::open(&root).unwrap());
}

/// A root is refused where the directory that holds it, or the highest one the open would make, cannot be opened for the
/// sync of the name: a commit answered there could go with the name behind a power cut. A refused first open makes
/// nothing, so that the next one is refused as well.
#[test]
fn a_root_whose_holder_cannot_be_read_is_an_io_failure() {
    if rustix::process::geteuid().is_root() {
        return; // Root reads a directory of any mode.
    }
    let dir = tempfile::tempdir().unwrap();
    let (stands, fresh) = (dir.path().join("kernel"), dir.path().join("made/kernel"));
    drop(KernelStore::open(&stands).unwrap());
    let mode = |mode| fs::set_permissions(dir.path(), fs::Permissions::from_mode(mode)).unwrap();
    mode(0o300);
    let refused = [&stands, &fresh, &fresh].map(|root| KernelStore::open(root).map(drop));
    mode(0o700);
    assert_eq!(refused, [Err(KernelError::Io); 3]);
    for root in [&stands, &fresh] {
        drop(KernelStore::open(root).unwrap());
    }
}

/// The incarnation of the store below `root`, whose schema is this build's and whose journal is gone.
fn recovered_incarnation(root: &Path) -> String {
    drop(KernelStore::open(root).unwrap());
    assert!(!family_path(root, "-journal").exists());
    inspect(root, |conn| {
        let digest = kernel_schema_digest(conn).unwrap();
        assert_eq!(digest, kernel::kernel_baseline_digest().unwrap());
        conn.query_row(
            "SELECT database_incarnation_id FROM kernel_format_marker",
            [],
            |row| row.get(0),
        )
        .unwrap()
    })
}

/// A first open cut in its switch to WAL keeps the schema it had committed: the store behind the next open is the same
/// one, whether the cut fell ahead of the write of page 1 or behind it. The journal's record holds the version of the
/// SQLite that wrote the schema, which need be neither the library that runs now nor the one that wrote page 1 in the
/// switch: the record here names another than both.
#[test]
fn a_first_open_cut_in_the_switch_to_wal_keeps_its_store() {
    for page_is_written in [false, true] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("kernel");
        lay(&root, first_open_schema, first_page);
        // The version's last byte, in the record of page 1 behind the journal's sector and the page's number; the
        // record's checksum takes none of the version's bytes but the first.
        let record = fs::read(family_path(&root, "-journal")).unwrap();
        let other = record[615] ^ 1;
        fs::write(family_path(&root, "-journal"), altered(record, 615, other)).unwrap();
        if page_is_written {
            let mut main = fs::read(core_path(&root)).unwrap();
            main[18..20].copy_from_slice(&[2, 2]);
            main[27] += 1;
            main[95] += 1;
            fs::write(core_path(&root), main).unwrap();
        }
        assert_eq!(recovered_incarnation(&root), INCARNATION);
    }
}

/// A first open cut while it writes the schema's pages leaves a main file that no connection can read as a database.
/// The journal's header says that the database held no page, so the open makes the store anew, under an incarnation
/// of its own. The family is [`half_a_schema`] beside the schema's journal, which the rows that are refused for one
/// mark start from.
#[test]
fn a_first_open_cut_between_its_page_writes_is_made_again() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("kernel");
    lay(&root, half_a_schema, no_page);
    assert_ne!(recovered_incarnation(&root), INCARNATION);
}

/// A store whose file the user may not write is refused, and opens once the file is writable again: the refused open
/// leaves no file of its own making that the next open fails on.
#[test]
fn a_store_refused_as_read_only_opens_once_its_file_is_writable_again() {
    if rustix::process::geteuid().is_root() {
        return; // The mode below stops no write of root's.
    }
    let dir = tempfile::tempdir().unwrap();
    drop(KernelStore::open(dir.path()).unwrap());
    let store = core_path(dir.path());
    let kept = fs::read(&store).unwrap();

    set_mode(&store, 0o400);
    assert_eq!(KernelStore::open(dir.path()).unwrap_err(), KernelError::Io);
    assert_eq!(mode_of(&store), 0o400);
    assert!(fs::read(&store).unwrap() == kept, "the store's bytes");

    set_mode(&store, 0o600);
    let family: BTreeMap<OsString, String> = family_entries(dir.path())
        .into_keys()
        .map(|name| {
            let mode = format!("{:o}", mode_of(&dir.path().join(&name)));
            (name, mode)
        })
        .collect();
    assert!(
        KernelStore::open(dir.path()).is_ok(),
        "the store's file is the owner's to write again, and the open is still refused; the family: {family:?}"
    );
}

/// The closed store has a nonempty, read-only wal-index. The other root copies an open store.
#[test]
fn a_root_left_in_the_dead_end_opens() {
    if rustix::process::geteuid().is_root() {
        return; // The modes below stop no write of root's.
    }
    let dir = tempfile::tempdir().unwrap();
    let (closed, left) = (dir.path().join("closed"), dir.path().join("left"));
    drop(KernelStore::open(&closed).unwrap());
    fs::write(family_path(&closed, "-shm"), [0; 32_768]).unwrap();
    set_mode(&family_path(&closed, "-shm"), 0o400);

    let written = dir.path().join("written");
    let store = KernelStore::open(&written).unwrap();
    commit_domain(&store, "in-the-log").unwrap();
    copy_family(&written, &left);
    drop(store);
    assert_ne!(fs::metadata(wal_path(&left)).unwrap().len(), 0);
    set_mode(&wal_path(&left), 0o400);

    let opened = [&closed, &left].map(|root| KernelStore::open(root).map(drop));
    assert_eq!(opened, [Ok(()); 2]);
    assert_eq!(highest_commit(&left), 1);
}

/// A store that is refused once its log is open, beside a sidecar that was read-only, loses no commit: the refused
/// writer leaves the log as it is. The fence at its last epoch, itself in the log, refuses it.
#[test]
fn a_store_refused_behind_its_log_beside_a_read_only_sidecar_keeps_every_commit() {
    if rustix::process::geteuid().is_root() {
        return; // The modes below stop no write of root's.
    }
    let set_fence = |root: &Path, epoch: i64| {
        let conn = Connection::open(core_path(root)).unwrap();
        let set = "UPDATE writer_fence SET writer_epoch=?1 WHERE id=0";
        assert_eq!(conn.execute(set, [epoch]), Ok(1));
    };
    for suffix in ["-wal", "-shm"] {
        let dir = tempfile::tempdir().unwrap();
        let (written, root) = (dir.path().join("written"), dir.path().join("left"));
        let store = KernelStore::open(&written).unwrap();
        for key in ["a", "b"] {
            commit_domain(&store, key).unwrap();
        }
        set_fence(&written, i64::MAX);
        copy_family(&written, &root);
        drop(store);
        fs::write(family_path(&root, "-shm"), [0; 32_768]).unwrap();
        set_mode(&family_path(&root, suffix), 0o400);
        let log = fs::read(wal_path(&root)).unwrap();

        assert_eq!(
            KernelStore::open(&root).unwrap_err(),
            KernelError::IdentityMismatch,
            "{suffix}"
        );
        assert!(
            fs::read(wal_path(&root)).unwrap() == log,
            "{suffix}: the log"
        );
        set_fence(&root, 41);
        drop(KernelStore::open(&root).unwrap());
        let commits: Vec<String> = inspect(&root, |conn| {
            let sql = "SELECT operation_key FROM commit_log ORDER BY commit_seq";
            let mut rows = conn.prepare(sql).unwrap();
            let keys = rows.query_map([], |row| row.get(0)).unwrap();
            keys.map(Result::unwrap).collect()
        });
        assert_eq!(commits, ["a", "b"], "{suffix}");
    }
}

/// Classification refuses a linked log. In rollback mode classification succeeds, and the open that follows refuses a
/// symbolic link, a hard link or a directory at `-shm`. The outside file keeps its mode and its bytes.
#[test]
fn a_store_beside_a_sidecar_that_is_a_link_leaves_the_file_behind_it_alone() {
    if rustix::process::geteuid().is_root() {
        return; // Root's open of a mode-0400 sidecar can write it.
    }
    type LayBeside = fn(&Path, &Path) -> std::io::Result<()>;
    let link: LayBeside = |to, name| std::os::unix::fs::symlink(to, name);
    let second_name: LayBeside = |to, name| fs::hard_link(to, name);
    let directory: LayBeside = |_, name| fs::create_dir(name);
    let (unknown, mismatch, io) = (
        KernelError::Inconclusive,
        KernelError::IdentityMismatch,
        KernelError::Io,
    );
    let rows: [(&str, Lay, &str, LayBeside, KernelError, bool); 4] = [
        ("a linked log", opened, "-wal", link, unknown, false),
        ("a linked index", committed, "-shm", link, mismatch, true),
        ("a second name", committed, "-shm", second_name, io, true),
        ("a directory", committed, "-shm", directory, io, true),
    ];
    for (case, store, suffix, lay, refusal, reaches_the_writer) in rows {
        let dir = tempfile::tempdir().unwrap();
        let (root, outside) = (dir.path().join("kernel"), dir.path().join("outside"));
        store(&root);
        fs::write(&outside, b"another's").unwrap();
        set_mode(&outside, 0o400);
        let sidecar = family_path(&root, suffix);
        lay(&outside, &sidecar).unwrap();
        let mode = mode_of(&sidecar);

        let mut reached = false;
        let open = KernelStore::open_with_hook_for_test(&root, |phase| {
            reached |= phase == OpenPhase::BeforeFirstWrite;
        });
        assert_eq!(
            (open.unwrap_err(), reached),
            (refusal, reaches_the_writer),
            "{case}"
        );
        assert_eq!(mode_of(&sidecar), mode, "{case}");
        assert_eq!(fs::read(&outside).unwrap(), b"another's", "{case}");
    }
}
