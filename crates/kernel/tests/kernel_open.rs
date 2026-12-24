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
use std::fs;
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

    let error = KernelStore::open_with_hook_for_test(&root, |phase| {
        if phase == OpenPhase::BeforeFirstWrite {
            std::fs::rename(&root, &moved).unwrap();
            std::fs::rename(&other, &root).unwrap();
        }
    })
    .unwrap_err();
    assert_eq!(error, KernelError::Io);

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

/// A family laid down under the previous baseline, with a well-formed marker naming that baseline's digest, is refused as `IdentityMismatch`, and its main file and `-wal` stay byte-identical.
#[test]
fn a_family_created_under_the_previous_baseline_is_refused_untouched() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = Connection::open(core_path(dir.path())).unwrap();
    apply_kernel_connection_profile(&mut conn, 5_000).unwrap();
    conn.pragma_update(None, "application_id", KERNEL_APPLICATION_ID)
        .unwrap();
    conn.pragma_update(None, "user_version", DIRECT_FORMAT_EPOCH)
        .unwrap();
    conn.execute_batch(PRIOR_BASELINE).unwrap();
    conn.execute("INSERT INTO writer_fence(id) VALUES(0)", [])
        .unwrap();
    let digest = kernel_schema_digest(&conn).unwrap();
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
    drop(conn);
    let (before_main, before_wal) = write_wal_sentinel_and_snapshot(dir.path(), b"prior wal");

    assert_eq!(
        KernelStore::open(dir.path()).unwrap_err(),
        KernelError::IdentityMismatch
    );
    assert_family_bytes_unchanged(dir.path(), &before_main, &before_wal, "prior baseline");
    assert_refusal_left_only_open_scaffolding(dir.path());
}

fn family_path(root: &Path, suffix: &str) -> PathBuf {
    PathBuf::from(format!("{}{suffix}", core_path(root).display()))
}

/// The rollback journal SQLite leaves beside a database whose commit a process's end interrupts, by SQLite's file
/// format: the magic, the count of page records, a nonce, the database's size in pages before the transaction, a
/// sector size of 512 bytes and the page size, padded to one sector, then the record of `original`, if any: the
/// page's number, its content before the transaction, and the nonce plus the sum of every 200th byte of that content
/// from the page's end.
fn hot_journal(pages_before: u32, original: Option<(u32, &[u8])>) -> Vec<u8> {
    const NONCE: u32 = 0x463c_d129;
    let mut journal = vec![0_u8; 512];
    journal[..8].copy_from_slice(&[0xd9, 0xd5, 0x05, 0xf9, 0x20, 0xa1, 0x63, 0xd7]);
    journal[8..12].copy_from_slice(&u32::from(original.is_some()).to_be_bytes());
    journal[12..16].copy_from_slice(&NONCE.to_be_bytes());
    journal[16..20].copy_from_slice(&pages_before.to_be_bytes());
    journal[20..24].copy_from_slice(&512_u32.to_be_bytes());
    journal[24..28].copy_from_slice(&4096_u32.to_be_bytes());
    if let Some((number, page)) = original {
        let checksum = (1..=20)
            .map(|step| u32::from(page[4096 - 200 * step]))
            .fold(NONCE, u32::wrapping_add);
        journal.extend_from_slice(&number.to_be_bytes());
        journal.extend_from_slice(page);
        journal.extend_from_slice(&checksum.to_be_bytes());
    }
    journal
}

/// The first open's own first write: the schema, in one transaction, on a connection in rollback mode.
fn first_open_schema(root: &Path) -> Connection {
    let mut conn = Connection::open(core_path(root)).unwrap();
    apply_kernel_schema(&mut conn, INCARNATION, 1_000).unwrap();
    conn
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

/// A store that an open has used, with one commit or with none, closed whole and in the journal mode `mode`.
fn opened_store(root: &Path, commit: bool, mode: &str) {
    let store = KernelStore::open(root).unwrap();
    if commit {
        store
            .commit(commit_intent("held"), |_| Ok(String::new()))
            .unwrap();
    }
    drop(store);
    let set: String = Connection::open(core_path(root))
        .unwrap()
        .query_row(&format!("PRAGMA journal_mode={mode}"), [], |row| row.get(0))
        .unwrap();
    assert_eq!(set, mode);
    assert!(!wal_path(root).exists());
}

/// Every entry of the family with its kind and, where it can be read, its bytes.
fn family_entries(root: &Path) -> BTreeMap<PathBuf, (fs::FileType, Option<Vec<u8>>)> {
    fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap())
        .filter(|entry| {
            let name = entry.file_name();
            name.to_string_lossy().starts_with("kernel.sqlite")
        })
        .map(|entry| {
            let kind = entry.file_type().unwrap();
            (entry.path(), (kind, fs::read(entry.path()).ok()))
        })
        .collect()
}

/// A family that lacks one of the residue's marks reaches the classification byte for byte, with its journal in place:
/// the kernel's header, a journal file with SQLite's whole header, no log and no index beside it, and either a journal
/// of a database of no page or this build's schema unused. A family with the kernel's header beside a journal of a
/// database of no page has every mark and is no row here: the open empties it, whatever its pages hold.
#[cfg(unix)]
#[test]
fn a_family_that_no_cut_first_open_left_keeps_its_bytes_and_its_journal() {
    use KernelError::{Foreign, Inconclusive};

    type Family = fn(&Path);
    type Journal = fn(&[u8]) -> Vec<u8>;
    let first_page: Journal = |main| {
        let pages = u32::try_from(main.len() / 4096).unwrap();
        hot_journal(pages, Some((1, &main[..4096])))
    };
    let data_page: Journal = |main| {
        let pages = u32::try_from(main.len() / 4096).unwrap();
        hot_journal(pages, Some((pages, &main[main.len() - 4096..])))
    };
    let no_page: Journal = |_| hot_journal(0, None);
    let no_magic: Journal = |_| {
        let mut journal = hot_journal(0, None);
        journal[7] ^= 1;
        journal
    };
    let cut_header: Journal = |_| hot_journal(0, None)[..511].to_vec();
    let foreign: Family = |root| {
        let conn = Connection::open(core_path(root)).unwrap();
        conn.execute_batch("CREATE TABLE theirs(value TEXT);")
            .unwrap();
    };
    let sibling: Family = |root| {
        let conn = Connection::open(core_path(root)).unwrap();
        conn.pragma_update(None, "application_id", storage::APPLICATION_ID)
            .unwrap();
        conn.execute_batch("CREATE TABLE legacy(value TEXT);")
            .unwrap();
    };
    let other_baseline: Family = |root| {
        let conn = first_open_schema(root);
        conn.execute_batch("CREATE TABLE unexpected(value INTEGER) STRICT;")
            .unwrap();
    };
    let committed: Family = |root| opened_store(root, true, "delete");
    let committed_wal: Family = |root| opened_store(root, true, "wal");
    let opened: Family = |root| opened_store(root, false, "delete");
    let unfenced_commit: Family = |root| {
        first_open_schema(root)
            .execute(
                "INSERT INTO commit_log(
                     transaction_id,writer_epoch,producer,operation_key,request_digest,
                     recorded_at,actor,cause
                 ) VALUES('t1',1,'fixture','t1','',1,'actor','cause')",
                [],
            )
            .unwrap();
    };
    let schema: Family = |root| drop(first_open_schema(root));
    let cases = [
        ("a foreign database", foreign, no_page, ""),
        ("a sibling store", sibling, first_page, ""),
        ("another baseline", other_baseline, first_page, ""),
        ("a commit, first page", committed, first_page, ""),
        ("a commit, data page", committed_wal, data_page, ""),
        ("a commit, no fence", unfenced_commit, first_page, ""),
        ("an opened store", opened, first_page, ""),
        ("no journal magic", schema, no_magic, ""),
        ("a cut journal header", schema, cut_header, ""),
        ("a file named as the log", schema, no_page, "-wal"),
        ("a file named as the index", schema, no_page, "-shm"),
        ("a linked journal", schema, no_page, "link"),
        ("a directory as journal", schema, no_page, "directory"),
    ];
    let mut changed = Vec::new();
    for (name, family, journal, beside) in cases {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("kernel");
        fs::create_dir(&root).unwrap();
        family(&root);
        let journal = journal(&fs::read(core_path(&root)).unwrap());
        let journal_path = family_path(&root, "-journal");
        match beside {
            "link" => {
                let target = dir.path().join("elsewhere");
                fs::write(&target, journal).unwrap();
                std::os::unix::fs::symlink(&target, &journal_path).unwrap();
            }
            "directory" => fs::create_dir(&journal_path).unwrap(),
            suffix => {
                fs::write(&journal_path, journal).unwrap();
                if !suffix.is_empty() {
                    fs::write(family_path(&root, suffix), b"no log").unwrap();
                }
            }
        }
        let before = family_entries(&root);

        let answer = KernelStore::open(&root).err();
        let kept = family_entries(&root) == before;
        // A header that is not the kernel's is told apart ahead of any connection; the rest meet the standing journal.
        let expected = if name == "a foreign database" {
            Foreign
        } else {
            Inconclusive
        };
        if !kept || answer != Some(expected) {
            changed.push(format!("{name}: kept {kept}, answered {answer:?}"));
        }
    }
    assert_eq!(changed, Vec::<String>::new());
}

/// The rollback writes to the main file, so it runs under the writer's lease: behind another holder's lease the
/// residue of a cut first open keeps its bytes.
#[test]
fn a_cut_first_open_is_left_as_it_is_while_another_opener_holds_the_lease() {
    let dir = tempfile::tempdir().unwrap();
    drop(first_open_schema(dir.path()));
    fs::write(family_path(dir.path(), "-journal"), hot_journal(0, None)).unwrap();
    let leases = lease::FileLeaseStore::new(dir.path().join("leases")).unwrap();
    let key = lease::LeaseKey::new("eidnara-kernel", "sqlite", "kernel");
    let _held = leases.acquire(&key).unwrap();
    let before = family_entries(dir.path());

    let answer = KernelStore::open(dir.path()).unwrap_err();
    assert_eq!(answer, KernelError::Held);
    assert!(family_entries(dir.path()) == before);
}

/// A root replaced behind the check ahead of the rollback is not rolled back in the replacement: the connection that would write is
/// held to the root the lease covers.
#[test]
fn a_cut_first_open_in_a_replaced_root_is_not_rolled_back() {
    let parent = tempfile::tempdir().unwrap();
    let root = parent.path().join("store");
    let other = parent.path().join("other");
    for residue in [&root, &other] {
        fs::create_dir(residue).unwrap();
        drop(first_open_schema(residue));
        fs::write(family_path(residue, "-journal"), hot_journal(0, None)).unwrap();
    }
    let before: Vec<_> = family_entries(&other).into_values().collect();

    let error = KernelStore::open_with_hook_for_test(&root, |phase| {
        if phase == OpenPhase::BeforeDatabaseOpen {
            fs::rename(&root, parent.path().join("moved-away")).unwrap();
            fs::rename(&other, &root).unwrap();
        }
    })
    .unwrap_err();
    assert_eq!(error, KernelError::Io);
    let after: Vec<_> = family_entries(&root).into_values().collect();
    assert!(after == before);
}

/// A first open cut while it writes the schema's pages leaves a main file that no connection can read as a database.
/// The journal's header says that the database held no page, so the open makes the store anew, under an incarnation
/// of its own.
#[cfg(unix)]
#[test]
fn a_first_open_cut_between_its_page_writes_is_made_again() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    drop(first_open_schema(dir.path()));
    let main = fs::read(core_path(dir.path())).unwrap();
    let half = main.len() / 4096 / 2 * 4096;
    fs::write(core_path(dir.path()), &main[..half]).unwrap();
    // The first open makes the file for its owner alone, and takes an existing one of that mode only.
    fs::set_permissions(core_path(dir.path()), fs::Permissions::from_mode(0o600)).unwrap();
    fs::write(family_path(dir.path(), "-journal"), hot_journal(0, None)).unwrap();

    drop(KernelStore::open(dir.path()).unwrap());
    assert!(!family_path(dir.path(), "-journal").exists());
    let (incarnation, digest) = inspect(dir.path(), |conn| {
        let incarnation: String = conn
            .query_row(
                "SELECT database_incarnation_id FROM kernel_format_marker",
                [],
                |row| row.get(0),
            )
            .unwrap();
        (incarnation, kernel_schema_digest(conn).unwrap())
    });
    assert_ne!(incarnation, INCARNATION);
    assert_eq!(digest, kernel::kernel_baseline_digest().unwrap());
}
