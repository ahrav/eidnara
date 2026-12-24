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

    assert_eq!(
        KernelStore::open(dir.path()).unwrap_err(),
        KernelError::IdentityMismatch
    );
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
