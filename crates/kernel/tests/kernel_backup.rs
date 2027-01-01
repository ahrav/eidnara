#![cfg(feature = "test-support")]

use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, OpenOptions};
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

#[cfg(target_os = "linux")]
use kernel::filesystem_is_unsafe_for_test;
use kernel::schema::apply_kernel_connection_profile;
use kernel::{
    BackupRequest, CommitIntent, DomainSpec, KernelError, KernelStore, RestoreFault, RestorePhase,
    Sensitivity, owner_is_current_for_test, sensitivity_bearing_tables_for_test,
    verify_backup_with_deadline_for_test,
};
use rusqlite::{Connection, params};

#[path = "support/canonical_state.rs"]
mod canonical_state;
#[path = "support/retained_log.rs"]
mod retained_log;

use canonical_state::{Profile, digest};

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "kernel-backup-test".to_string(),
        operation_key: key.to_string(),
        request_digest: "a".repeat(64),
        actor: "test".to_string(),
        cause: "proof".to_string(),
    }
}

fn domain(index: i64, sensitivity: Sensitivity) -> DomainSpec {
    DomainSpec {
        domain_id: format!("domain-{index}"),
        object_id: format!("object-{index}"),
        name: format!("name-{index}"),
        source_kind: "fixture".to_string(),
        source_id: format!("source-{index}"),
        source_revision: index,
        sensitivity,
    }
}

fn private_dir() -> tempfile::TempDir {
    let directory = tempfile::tempdir().unwrap();
    fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o700)).unwrap();
    directory
}

fn request(destination: &Path) -> BackupRequest {
    BackupRequest {
        destination_directory: destination.to_path_buf(),
        deadline: Instant::now() + Duration::from_secs(30),
        capture_pin_expires_at: None,
    }
}

fn insert_domain(store: &KernelStore, index: i64, sensitivity: Sensitivity) -> i64 {
    store
        .commit(intent(&format!("domain-{index}")), |envelope| {
            envelope.insert_domain(domain(index, sensitivity))?;
            Ok("stored".to_string())
        })
        .unwrap()
        .commit_seq
}

fn inspect(root: &Path) -> Connection {
    Connection::open(root.join("kernel.sqlite")).unwrap()
}

fn seed_evidence(root: &Path, evidence_id: &str, sensitivity: &str) {
    let mut connection = inspect(root);
    apply_kernel_connection_profile(&mut connection, 5_000).unwrap();
    let tx = connection.transaction().unwrap();
    let epoch: i64 = tx
        .query_row(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get(0),
        )
        .unwrap();
    tx.execute(
        "INSERT INTO commit_log(
             transaction_id,writer_epoch,producer,operation_key,request_digest,
             recorded_at,actor,cause
         ) VALUES (?1,?2,'fixture',?1,'digest',1,'test','evidence')",
        params![format!("evidence-{evidence_id}"), epoch],
    )
    .unwrap();
    let commit_seq = tx.last_insert_rowid();
    tx.execute(
        "INSERT INTO object_registry(
             object_id,object_kind,domain_id,source_kind,source_id,source_revision,
             created_commit_seq,sensitivity_class
         ) VALUES (?1,'evidence','domain-1','fixture',?1,1,?2,?3)",
        params![
            format!("evidence-object-{evidence_id}"),
            commit_seq,
            sensitivity
        ],
    )
    .unwrap();
    tx.execute(
        "INSERT INTO evidence_meta(
             evidence_id,object_id,artifact_reference,artifact_digest,byte_length,media_type,
             retention_class,provider_egress_class,redaction_metadata,created_commit_seq,
             sensitivity_class
         ) VALUES (?1,?2,'local','digest',1,'text/plain','durable','local',X'',?3,?4)",
        params![
            evidence_id,
            format!("evidence-object-{evidence_id}"),
            commit_seq,
            sensitivity,
        ],
    )
    .unwrap();
    tx.commit().unwrap();
}

fn destination_entries(path: &Path) -> Vec<PathBuf> {
    fs::read_dir(path)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect()
}

fn unix_time_ms() -> i64 {
    i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis(),
    )
    .unwrap()
}

#[test]
fn fresh_store_backup_has_zero_tip_and_no_capture_pin() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    let backup = store.backup(request(destination.path())).unwrap();
    assert_eq!(backup.captured_commit_seq, 0);
    assert!(backup.evidence_refs.is_empty());
    assert_eq!(backup.capture_pin_id, None);
    assert_eq!(destination_entries(destination.path()).len(), 1);
}

#[test]
fn backup_restores_exact_snapshot_and_reclaims_writer_fence() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    assert_eq!(insert_domain(&store, 1, Sensitivity::Normal), 1);
    store
        .commit(intent("consumer"), |envelope| {
            envelope.register_outbox_consumer("restore-oracle", 1)?;
            Ok("registered".to_string())
        })
        .unwrap();
    let expected = store.known_as_of(2).unwrap();
    let backup = store.backup(request(destination.path())).unwrap();
    let expected_oracle = digest(root.path(), Profile::SameRoot);
    assert_eq!(backup.captured_commit_seq, 2);
    assert!(
        backup
            .destination_path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .contains("-2-")
    );
    assert_eq!(
        fs::metadata(&backup.destination_path)
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o600
    );

    insert_domain(&store, 2, Sensitivity::Normal);
    assert_eq!(
        store
            .restore_with_hook_for_test(&backup.destination_path, || {
                assert!(!root.path().join("kernel.sqlite").exists());
                assert_eq!(
                    fs::metadata(root.path().join("kernel.sqlite.restore"))
                        .unwrap()
                        .permissions()
                        .mode()
                        & 0o777,
                    0o600
                );
                assert_eq!(
                    KernelStore::open(root.path()).unwrap_err(),
                    KernelError::Held
                );
            })
            .unwrap(),
        2
    );
    assert_eq!(store.known_as_of(2).unwrap(), expected);
    // The readers a restore installs keep the pool's memory-mapped profile.
    assert_eq!(store.reader_mmap_sizes_for_test(), vec![0x4_0000_0000; 2]);
    digest(root.path(), Profile::SameRoot).assert_same(&expected_oracle, "restored state");
    assert_eq!(
        store.known_as_of(3).unwrap_err(),
        KernelError::FutureSnapshot
    );
    assert_eq!(insert_domain(&store, 3, Sensitivity::Normal), 3);
    assert!(!root.path().join("kernel.sqlite.restore").exists());
    assert_eq!(
        KernelStore::open(root.path()).unwrap_err(),
        KernelError::Held
    );
}

#[test]
fn queued_writer_waits_for_backup_coordinator_then_proceeds() {
    let root = private_dir();
    let destination = private_dir();
    let store = Arc::new(KernelStore::open(root.path()).unwrap());
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup_store = Arc::clone(&store);
    let (locked_tx, locked_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let backup_destination = destination.path().to_path_buf();
    let backup_thread = std::thread::spawn(move || {
        backup_store.backup_with_hook_for_test(request(&backup_destination), || {
            locked_tx.send(()).unwrap();
            release_rx.recv().unwrap();
        })
    });
    locked_rx.recv().unwrap();

    let writer_store = Arc::clone(&store);
    let (started_tx, started_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let writer_thread = std::thread::spawn(move || {
        started_tx.send(()).unwrap();
        done_tx
            .send(insert_domain(&writer_store, 2, Sensitivity::Normal))
            .unwrap();
    });
    started_rx.recv().unwrap();
    assert!(matches!(
        done_rx.recv_timeout(Duration::from_millis(300)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    release_tx.send(()).unwrap();
    assert!(backup_thread.join().unwrap().is_ok());
    assert_eq!(done_rx.recv().unwrap(), 2);
    writer_thread.join().unwrap();
}

#[test]
fn timeout_and_pre_publish_fault_leave_no_artifacts_and_retry_succeeds() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    // The hook sleeps past the 200 ms deadline, so expiry occurs mid-flight.
    // `hook_ran` fails the test if `secure_destination` skips the hook.
    let expired = BackupRequest {
        destination_directory: destination.path().to_path_buf(),
        deadline: Instant::now() + Duration::from_millis(200),
        capture_pin_expires_at: None,
    };
    let hook_ran = Cell::new(false);
    assert_eq!(
        store
            .backup_with_hook_for_test(expired, || {
                hook_ran.set(true);
                let entries = destination_entries(destination.path());
                assert_eq!(entries.len(), 1);
                assert!(
                    entries[0]
                        .file_name()
                        .unwrap()
                        .to_string_lossy()
                        .ends_with(".tmp")
                );
                std::thread::sleep(Duration::from_millis(250));
            })
            .unwrap_err(),
        KernelError::Deadline
    );
    assert!(hook_ran.get(), "mid-flight assertions never executed");
    assert!(destination_entries(destination.path()).is_empty());
    assert_eq!(
        store
            .backup_with_fault_before_rename_for_test(request(destination.path()))
            .unwrap_err(),
        KernelError::Fault
    );
    assert!(destination_entries(destination.path()).is_empty());
    assert!(store.backup(request(destination.path())).is_ok());
    assert_eq!(destination_entries(destination.path()).len(), 1);
}

#[test]
fn backup_deadline_interrupts_verification_sql() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();

    assert_eq!(
        verify_backup_with_deadline_for_test(
            &backup.destination_path,
            backup.captured_commit_seq,
            Instant::now() - Duration::from_millis(1),
        )
        .unwrap_err(),
        KernelError::Deadline
    );
}

#[test]
fn backup_name_collision_preserves_preexisting_file() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let final_name = "preexisting.sqlite";
    let final_path = destination.path().join(final_name);
    let original = b"must remain unchanged";
    fs::write(&final_path, original).unwrap();
    fs::set_permissions(&final_path, fs::Permissions::from_mode(0o600)).unwrap();

    assert_eq!(
        store
            .backup_with_final_name_for_test(request(destination.path()), final_name)
            .unwrap_err(),
        KernelError::Io
    );
    assert_eq!(fs::read(&final_path).unwrap(), original);
    assert_eq!(destination_entries(destination.path()), [final_path]);
}

#[test]
fn evidence_manifest_pin_release_and_stale_reap_are_typed() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let normal_backup = store.backup(request(destination.path())).unwrap();
    assert_eq!(normal_backup.max_sensitivity, Sensitivity::Normal);
    drop(store);
    seed_evidence(root.path(), "z-evidence", "sensitive");
    seed_evidence(root.path(), "a-evidence", "normal");
    let store = KernelStore::open(root.path()).unwrap();
    assert_eq!(
        store
            .backup_with_fault_before_rename_for_test(request(destination.path()))
            .unwrap_err(),
        KernelError::Fault
    );
    assert_eq!(
        inspect(root.path())
            .query_row("SELECT COUNT(*) FROM capture_pins", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap(),
        0
    );
    assert_eq!(
        inspect(root.path())
            .query_row("SELECT COUNT(*) FROM capture_pin_refs", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap(),
        0
    );
    let backup = store.backup(request(destination.path())).unwrap();
    assert_eq!(
        backup.evidence_refs,
        ["a-evidence".to_string(), "z-evidence".to_string()]
    );
    assert_eq!(backup.max_sensitivity, Sensitivity::Sensitive);
    let pin = backup.capture_pin_id.unwrap();
    assert_eq!(
        inspect(root.path())
            .query_row(
                "SELECT COUNT(*) FROM capture_pin_refs
                 WHERE capture_pin_id=?1 AND released_at IS NULL",
                [&pin],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        2
    );
    let mut pinned_connection = inspect(root.path());
    apply_kernel_connection_profile(&mut pinned_connection, 5_000).unwrap();
    assert!(
        pinned_connection
            .execute(
                "DELETE FROM evidence_meta WHERE evidence_id='a-evidence'",
                [],
            )
            .is_err()
    );
    store.release_capture_pin(&pin, 10).unwrap();
    assert_eq!(
        inspect(root.path())
            .query_row(
                "SELECT COUNT(*) FROM capture_pin_refs
                 WHERE capture_pin_id=?1 AND released_at=10",
                [&pin],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        2
    );
    drop(pinned_connection);

    assert_eq!(
        store
            .backup(BackupRequest {
                capture_pin_expires_at: Some(0),
                ..request(destination.path())
            })
            .unwrap_err(),
        KernelError::InvalidInput
    );
    let now = unix_time_ms();
    let stale_expires_at = now + 60_000;
    let stale = store
        .backup(BackupRequest {
            capture_pin_expires_at: Some(stale_expires_at),
            ..request(destination.path())
        })
        .unwrap()
        .capture_pin_id
        .unwrap();
    let non_stale = store
        .backup(BackupRequest {
            capture_pin_expires_at: Some(now + 120_000),
            ..request(destination.path())
        })
        .unwrap()
        .capture_pin_id
        .unwrap();
    assert_eq!(
        inspect(root.path())
            .query_row(
                "SELECT expires_at FROM capture_pins WHERE capture_pin_id=?1",
                [&non_stale],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        now + 120_000
    );
    let defaulted = store
        .backup(request(destination.path()))
        .unwrap()
        .capture_pin_id
        .unwrap();
    let default_lifetime: i64 = inspect(root.path())
        .query_row(
            "SELECT expires_at-created_at FROM capture_pins WHERE capture_pin_id=?1",
            [&defaulted],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(default_lifetime, 24 * 60 * 60 * 1_000);
    drop(store);
    let reopened = KernelStore::open(root.path()).unwrap();
    reopened.run_capture_pin_maintenance(now + 90_000).unwrap();
    assert!(
        inspect(root.path())
            .query_row(
                "SELECT released_at IS NOT NULL FROM capture_pins WHERE capture_pin_id=?1",
                [&stale],
                |row| row.get::<_, bool>(0),
            )
            .unwrap()
    );
    for live in [&non_stale, &defaulted] {
        assert!(
            !inspect(root.path())
                .query_row(
                    "SELECT released_at IS NOT NULL FROM capture_pins WHERE capture_pin_id=?1",
                    [live],
                    |row| row.get::<_, bool>(0),
                )
                .unwrap()
        );
    }
    assert_eq!(
        inspect(root.path())
            .query_row(
                "SELECT COUNT(*) FROM capture_pin_refs
                 WHERE capture_pin_id=?1 AND released_at=?2",
                rusqlite::params![stale, stale_expires_at],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        2
    );
}

#[test]
fn staging_sensitivity_marks_backup_sensitive() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    store
        .stage_candidate(kernel::StagingCandidateSpec {
            extraction_run_id: "sensitive-run".to_string(),
            candidate_id: "sensitive-candidate".to_string(),
            extractor: "fixture".to_string(),
            source_kind: "fixture".to_string(),
            source_id: "source".to_string(),
            source_revision: 1,
            candidate_kind: "fact".to_string(),
            payload: "payload".to_string(),
            provenance: None,
            recorded_at: 1,
            lease_expires_at: 2,
        })
        .unwrap();
    assert_eq!(
        store
            .backup(request(destination.path()))
            .unwrap()
            .max_sensitivity,
        Sensitivity::Sensitive
    );
}

#[test]
fn unsafe_destinations_and_restore_sources_are_rejected_before_live_touch() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);

    let file_destination = destination.path().join("file");
    fs::write(&file_destination, b"not a directory").unwrap();
    assert_eq!(
        store.backup(request(&file_destination)).unwrap_err(),
        KernelError::UnsafeDestination
    );
    let symlink_destination = destination.path().join("link");
    std::os::unix::fs::symlink(root.path(), &symlink_destination).unwrap();
    assert_eq!(
        store.backup(request(&symlink_destination)).unwrap_err(),
        KernelError::UnsafeDestination
    );
    let broad_destination = private_dir();
    fs::set_permissions(broad_destination.path(), fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(
        store.backup(request(broad_destination.path())).unwrap_err(),
        KernelError::UnsafeDestination
    );
    #[cfg(target_os = "linux")]
    {
        assert!(filesystem_is_unsafe_for_test(0x6969));
        assert!(filesystem_is_unsafe_for_test(0x6573_5546));
        assert!(filesystem_is_unsafe_for_test(0x1234_5678));
        assert!(!filesystem_is_unsafe_for_test(0x794c_7630));
    }
    #[cfg(target_os = "macos")]
    {
        for remote in ["nfs", "smbfs", "osxfuse", "macfuse", "webdav"] {
            assert!(kernel::filesystem_name_is_unsafe_for_test(remote));
        }
        for local in ["apfs", "hfs", "tmpfs"] {
            assert!(!kernel::filesystem_name_is_unsafe_for_test(local));
        }
    }
    let current_uid = rustix::process::geteuid().as_raw();
    assert!(owner_is_current_for_test(current_uid));
    assert!(!owner_is_current_for_test(current_uid.wrapping_add(1)));

    let backup = store.backup(request(destination.path())).unwrap();
    let source_symlink = destination.path().join("source-link.sqlite");
    std::os::unix::fs::symlink(&backup.destination_path, &source_symlink).unwrap();
    assert_eq!(
        store.restore(&source_symlink).unwrap_err(),
        KernelError::InvalidRestore
    );
    assert_eq!(
        store.restore(destination.path()).unwrap_err(),
        KernelError::InvalidRestore
    );
    let corrupt = destination.path().join(
        backup
            .destination_path
            .file_name()
            .unwrap()
            .to_string_lossy()
            .replace(".sqlite", "-corrupt.sqlite"),
    );
    let mut options = OpenOptions::new();
    options.write(true).create_new(true).mode(0o600);
    std::io::Write::write_all(&mut options.open(&corrupt).unwrap(), b"truncated").unwrap();
    let hook_called = Cell::new(false);
    assert_eq!(
        store
            .restore_with_hook_for_test(&corrupt, || hook_called.set(true))
            .unwrap_err(),
        KernelError::InvalidRestore
    );
    assert!(!hook_called.get());
    assert_eq!(store.known_as_of(1).unwrap().tip, 1);
    assert_eq!(insert_domain(&store, 2, Sensitivity::Normal), 2);
}

#[test]
fn failed_restore_after_displacement_recovers_live_family() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();
    insert_domain(&store, 2, Sensitivity::Normal);
    let live_oracle = digest(root.path(), Profile::SameRoot);

    // `AfterDisplace` faults after moving the live family to the recovery
    // directory, so the handle moves it back before returning the fault.
    assert_eq!(
        store
            .restore_with_fault_for_test(&backup.destination_path, RestoreFault::AfterDisplace)
            .unwrap_err(),
        KernelError::Fault
    );
    digest(root.path(), Profile::SameRoot).assert_same(&live_oracle, "live state");
    assert_eq!(store.known_as_of(2).unwrap().tip, 2);
    assert!(
        store
            .egress_snapshot()
            .unwrap()
            .classification_generation
            .is_some(),
        "a recovered restore left the classification window open"
    );
    assert!(!root.path().join("kernel.sqlite.restore").exists());
    assert!(!fs::read_dir(root.path()).unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".restore-")
    }));
    assert_eq!(insert_domain(&store, 3, Sensitivity::Normal), 3);

    let recovered_oracle = digest(root.path(), Profile::SameRoot);
    drop(store);
    let reopened = KernelStore::open(root.path()).unwrap();
    digest(root.path(), Profile::SameRoot).assert_same(&recovered_oracle, "reopened state");
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 3);
    assert!(!root.path().join("kernel.sqlite.restore").exists());
    assert!(!fs::read_dir(root.path()).unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".restore-")
    }));
    assert_eq!(insert_domain(&reopened, 4, Sensitivity::Normal), 4);
}

#[test]
fn restore_rejects_lost_fence_before_displacement() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();
    insert_domain(&store, 2, Sensitivity::Normal);
    store.invalidate_writer_fence_for_test().unwrap();

    assert_eq!(
        store.restore(&backup.destination_path).unwrap_err(),
        KernelError::FenceLost
    );
    assert_eq!(store.facts(0).unwrap().commit_seq, 2);
    assert!(!root.path().join("kernel.sqlite.restore").exists());
    assert!(!fs::read_dir(root.path()).unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".restore-")
    }));
}

#[test]
fn restore_into_fresh_store_family_allows_immediate_mutation() {
    let source_root = private_dir();
    let destination = private_dir();
    let source = KernelStore::open(source_root.path()).unwrap();
    insert_domain(&source, 1, Sensitivity::Normal);
    let backup = source.backup(request(destination.path())).unwrap();

    let fresh_root = private_dir();
    assert!(!fresh_root.path().join("leases").exists());
    let initial = KernelStore::open(fresh_root.path()).unwrap();
    let initial_epoch = initial.lease_epoch();
    drop(initial);
    let fresh = KernelStore::open(fresh_root.path()).unwrap();
    assert_ne!(fresh.lease_epoch(), initial_epoch);
    let source_epoch: i64 = Connection::open(&backup.destination_path)
        .unwrap()
        .query_row(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_ne!(source_epoch, i64::try_from(fresh.lease_epoch()).unwrap());
    let renamed = destination.path().join("owner-only-renamed.sqlite");
    fs::rename(&backup.destination_path, &renamed).unwrap();
    assert_eq!(fresh.restore(&renamed).unwrap(), 1);
    let restored_epoch: i64 = inspect(fresh_root.path())
        .query_row(
            "SELECT writer_epoch FROM writer_fence WHERE id=0",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(restored_epoch, i64::try_from(fresh.lease_epoch()).unwrap());
    assert_eq!(insert_domain(&fresh, 2, Sensitivity::Normal), 2);
}

#[test]
fn unrecoverable_restore_poisons_the_handle_then_reopen_rolls_the_family_back() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();
    insert_domain(&store, 2, Sensitivity::Normal);
    let live_oracle = digest(root.path(), Profile::SameRoot);

    assert_eq!(
        store
            .restore_with_fault_for_test(&backup.destination_path, RestoreFault::RecoveryFailure,)
            .unwrap_err(),
        KernelError::InvalidRestore
    );
    assert_eq!(
        store.known_as_of(1).unwrap_err(),
        KernelError::InvalidRestore
    );
    assert_eq!(
        insert_domain_result(&store, 3).unwrap_err(),
        KernelError::InvalidRestore
    );
    assert!(fs::read_dir(root.path()).unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".restore-")
    }));
    assert!(root.path().join("kernel.sqlite.restore").exists());
    assert!(!root.path().join("kernel.sqlite").exists());
    drop(store);

    let reopened = KernelStore::open(root.path()).unwrap();
    assert!(root.path().join("kernel.sqlite").exists());
    assert!(!root.path().join("kernel.sqlite.restore").exists());
    assert!(!fs::read_dir(root.path()).unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".restore-")
    }));
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 2);
    digest(root.path(), Profile::SameRoot).assert_same(&live_oracle, "live state");
    assert_eq!(insert_domain(&reopened, 3, Sensitivity::Normal), 3);
}

fn insert_domain_result(store: &KernelStore, index: i64) -> Result<i64, kernel::KernelError> {
    store
        .commit(intent(&format!("domain-{index}")), |envelope| {
            envelope.insert_domain(domain(index, Sensitivity::Normal))?;
            Ok("stored".to_string())
        })
        .map(|result| result.commit_seq)
}

#[test]
#[ignore = "writes about 3 GiB; run with: cargo test -p kernel --features test-support --test kernel_backup threshold_size_restore_rto -- --ignored --nocapture"]
fn threshold_size_restore_rto() {
    let root = private_dir();
    let destination = private_dir();
    // The fixture, its backup and the restore copy are each about 1 GiB.
    for area in [root.path(), destination.path()] {
        let available = rustix::fs::statvfs(area).unwrap();
        let free = available.f_bavail * available.f_frsize;
        assert!(
            free >= 4 * 1024 * 1024 * 1024,
            "{} has {free} bytes free; this proof writes about 3 GiB",
            area.display()
        );
    }
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    drop(store);
    let mut connection = inspect(root.path());
    apply_kernel_connection_profile(&mut connection, 5_000).unwrap();
    connection
        .pragma_update(None, "synchronous", "OFF")
        .unwrap();
    let tx = connection.transaction().unwrap();
    for ordinal in 0..1024_i64 {
        tx.execute(
            "INSERT INTO outbox(
                 commit_seq,ordinal,object_id,object_kind,source_kind,source_id,
                 source_revision,sensitivity_class,payload,created_at
             ) VALUES (1,?1,?2,'fixture','fixture',?2,1,'normal',zeroblob(1048576),1)",
            params![ordinal + 1, format!("bulk-{ordinal}")],
        )
        .unwrap();
    }
    tx.commit().unwrap();
    connection
        .execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
        .unwrap();
    drop(connection);
    assert!(
        fs::metadata(root.path().join("kernel.sqlite"))
            .unwrap()
            .len()
            >= 1024 * 1024 * 1024
    );
    let store = KernelStore::open(root.path()).unwrap();
    // The shared `request` helper allows 30 s, which a 1 GiB copy plus a full
    // integrity check can exceed on constrained I/O.
    let rto_request = BackupRequest {
        destination_directory: destination.path().to_path_buf(),
        deadline: Instant::now() + Duration::from_secs(300),
        capture_pin_expires_at: None,
    };
    let backup = store.backup(rto_request).unwrap();
    let started = Instant::now();
    store.restore(&backup.destination_path).unwrap();
    // `restore_elapsed` excludes backup time and the post-restore assertions.
    let restore_elapsed = started.elapsed();
    assert_eq!(store.known_as_of(1).unwrap().tip, 1);
    assert_eq!(insert_domain(&store, 2, Sensitivity::Normal), 2);
    assert!(
        restore_elapsed <= Duration::from_secs(300),
        "restore took {restore_elapsed:?}"
    );
}

fn header_write_read_versions(path: &Path) -> (u8, u8) {
    use std::io::Read;
    let mut header = [0u8; 20];
    fs::File::open(path)
        .unwrap()
        .read_exact(&mut header)
        .unwrap();
    (header[18], header[19])
}

#[test]
fn published_artifact_is_self_contained_and_restores_from_read_only_media() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();

    assert_eq!(header_write_read_versions(&backup.destination_path), (1, 1));
    for suffix in ["-wal", "-shm", "-journal"] {
        let sidecar = PathBuf::from(format!(
            "{}{suffix}",
            backup.destination_path.to_str().unwrap()
        ));
        assert!(!sidecar.exists(), "{suffix} left beside the artifact");
    }
    assert_eq!(destination_entries(destination.path()).len(), 1);

    let archive = private_dir();
    let archived = archive.path().join("archived.sqlite");
    fs::copy(&backup.destination_path, &archived).unwrap();
    fs::set_permissions(&archived, fs::Permissions::from_mode(0o600)).unwrap();
    fs::set_permissions(archive.path(), fs::Permissions::from_mode(0o500)).unwrap();

    let target_root = private_dir();
    let target = KernelStore::open(target_root.path()).unwrap();
    assert_eq!(target.restore(&archived).unwrap(), 1);
    assert_eq!(target.facts(1).unwrap().commit_seq, 1);

    fs::set_permissions(archive.path(), fs::Permissions::from_mode(0o700)).unwrap();
    for suffix in ["-wal", "-shm"] {
        let sidecar = PathBuf::from(format!("{}{suffix}", archived.to_str().unwrap()));
        assert!(
            !sidecar.exists(),
            "restore created {suffix} beside the source"
        );
    }
}

#[test]
fn a_forged_restore_marker_fails_closed_instead_of_moving_the_family() {
    let root = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    drop(store);
    let live_oracle = digest(root.path(), Profile::SameRoot);

    let marker = root.path().join("kernel.sqlite.restore");
    fs::write(
        &marker,
        b"{\"protocol\":\"eidnara-kernel-restore-marker-v1\"}",
    )
    .unwrap();
    assert_eq!(
        KernelStore::open(root.path()).unwrap_err(),
        KernelError::Inconclusive
    );
    assert!(root.path().join("kernel.sqlite").exists());
    assert!(!fs::read_dir(root.path()).unwrap().any(|entry| {
        let name = entry.unwrap().file_name().to_string_lossy().into_owned();
        name.contains(".restore-")
    }));

    // `Profile::SameRoot` hashes the marker bytes into `recovery_markers`.
    fs::remove_file(&marker).unwrap();
    digest(root.path(), Profile::SameRoot).assert_same(&live_oracle, "live state");
    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 1);
}

#[test]
fn sensitivity_classification_scans_every_table_carrying_the_column() {
    let root = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    drop(store);

    let mut connection = inspect(root.path());
    let scanned = sensitivity_bearing_tables_for_test(&mut connection);
    let mut expected: Vec<String> = connection
        .prepare(
            "SELECT m.name FROM sqlite_schema m, pragma_table_info(m.name) p
             WHERE m.type='table' AND p.name='sensitivity_class'",
        )
        .unwrap()
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    expected.sort();

    assert!(!scanned.is_empty());
    assert_eq!(scanned, expected);
    for required in [
        "domains",
        "evidence_meta",
        "outbox",
        "candidates",
        "admission_decisions",
    ] {
        assert!(
            scanned.iter().any(|name| name == required),
            "{required} missing from the sensitivity scan"
        );
    }
}

#[test]
fn restore_interrupted_before_displacement_keeps_the_live_family() {
    let root = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    insert_domain(&store, 2, Sensitivity::Normal);
    let live_oracle = digest(root.path(), Profile::SameRoot);

    // A process killed here leaves the marker published, the recovery directory
    // empty, and the live family as the only copy of the data.
    let recovery_dir = store.abandon_restore_marker_for_test().unwrap();
    assert!(recovery_dir.is_dir());
    assert_eq!(fs::read_dir(&recovery_dir).unwrap().count(), 0);
    assert!(root.path().join("kernel.sqlite").exists());
    drop(store);

    let reopened = KernelStore::open(root.path()).unwrap();
    digest(root.path(), Profile::SameRoot).assert_same(&live_oracle, "live state");
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 2);
    assert!(!root.path().join("kernel.sqlite.restore").exists());
    assert!(!recovery_dir.exists());
    assert_eq!(insert_domain(&reopened, 3, Sensitivity::Normal), 3);
}

#[test]
fn restore_interrupted_after_sidecars_move_keeps_the_live_main_file() {
    let root = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    insert_domain(&store, 2, Sensitivity::Normal);
    let live_oracle = digest(root.path(), Profile::SameRoot);

    // `displace_family` moves the commit record and the sidecars before the main
    // file, so a kill mid-way leaves the main file live and those in the recovery
    // directory. The commits stand in the log that moved.
    let recovery_dir = store.abandon_restore_marker_for_test().unwrap();
    let reader = retained_log::reader_across_a_close(store.db_path_for_test());
    drop(store);
    drop(reader);
    let record = root.path().join("acknowledged-commits");
    let recorded = fs::read(&record).unwrap();
    for member in [
        "kernel.sqlite-wal",
        "kernel.sqlite-shm",
        "acknowledged-commits",
    ] {
        fs::rename(root.path().join(member), recovery_dir.join(member)).unwrap();
    }
    assert!(root.path().join("kernel.sqlite").exists());

    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(
        fs::read(&record).unwrap(),
        recorded,
        "the record moved back"
    );
    digest(root.path(), Profile::SameRoot).assert_same(&live_oracle, "live state");
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 2);
    assert!(!recovery_dir.exists());
    assert_eq!(insert_domain(&reopened, 3, Sensitivity::Normal), 3);
}

#[test]
fn a_partially_completed_rollback_keeps_the_members_already_restored() {
    let root = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    insert_domain(&store, 2, Sensitivity::Normal);
    let live_oracle = digest(root.path(), Profile::SameRoot);

    let recovery_dir = store.abandon_restore_marker_for_test().unwrap();
    drop(store);
    // `restore_displaced_family` moves the main file first, so a recovery directory
    // holding only sidecars is a rollback that already restored the main file. The
    // live main file must survive the re-run rather than be deleted as residue.
    let main = root.path().join("kernel.sqlite");
    let live_bytes = fs::read(&main).unwrap();
    fs::write(recovery_dir.join("kernel.sqlite-wal"), b"").unwrap();
    assert!(main.exists());

    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(fs::read(&main).unwrap(), live_bytes);
    digest(root.path(), Profile::SameRoot).assert_same(&live_oracle, "live state");
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 2);
    assert!(!recovery_dir.exists());
    assert!(!root.path().join("kernel.sqlite.restore").exists());
    assert_eq!(insert_domain(&reopened, 3, Sensitivity::Normal), 3);
}

#[test]
fn backup_reports_deadline_rather_than_blocking_on_a_held_writer() {
    let root = private_dir();
    let destination = private_dir();
    let store = Arc::new(KernelStore::open(root.path()).unwrap());
    insert_domain(&store, 1, Sensitivity::Normal);

    let (holding_tx, holding_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let holder = {
        let store = Arc::clone(&store);
        std::thread::spawn(move || {
            store
                .commit(intent("hold-the-writer"), |_| {
                    holding_tx.send(()).unwrap();
                    release_rx.recv().unwrap();
                    Ok("held".to_string())
                })
                .unwrap();
        })
    };
    holding_rx.recv().unwrap();

    let started = Instant::now();
    let outcome = store.backup(BackupRequest {
        destination_directory: destination.path().to_path_buf(),
        deadline: Instant::now() + Duration::from_millis(150),
        capture_pin_expires_at: None,
    });
    let elapsed = started.elapsed();
    release_tx.send(()).unwrap();
    holder.join().unwrap();

    assert_eq!(outcome.unwrap_err(), KernelError::Deadline);
    assert!(
        elapsed < Duration::from_secs(5),
        "backup blocked on the writer for {elapsed:?}"
    );
    assert!(destination_entries(destination.path()).is_empty());
}

#[test]
fn a_secret_row_classifies_the_backup_secret_not_merely_sensitive() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Sensitive);
    let sensitive = store.backup(request(destination.path())).unwrap();
    assert_eq!(sensitive.max_sensitivity, Sensitivity::Sensitive);

    insert_domain(&store, 2, Sensitivity::Secret);
    let secret = store.backup(request(destination.path())).unwrap();
    assert_eq!(
        secret.max_sensitivity,
        Sensitivity::Secret,
        "a secret row must not be reported as merely sensitive"
    );
}

#[test]
fn an_orphaned_recovery_directory_is_reclaimed_on_the_next_open() {
    let root = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let live_oracle = digest(root.path(), Profile::SameRoot);

    // A crash after the marker is removed but before cleanup leaves the prior
    // family, which may hold sensitive rows, with nothing to reclaim it.
    let recovery_dir = store.abandon_restore_marker_for_test().unwrap();
    fs::write(recovery_dir.join("kernel.sqlite"), b"prior family bytes").unwrap();
    fs::remove_file(root.path().join("kernel.sqlite.restore")).unwrap();
    drop(store);
    assert!(recovery_dir.is_dir());

    let reopened = KernelStore::open(root.path()).unwrap();
    assert!(
        !recovery_dir.exists(),
        "recovery directory was not reclaimed"
    );
    digest(root.path(), Profile::SameRoot).assert_same(&live_oracle, "live state");
    assert_eq!(insert_domain(&reopened, 2, Sensitivity::Normal), 2);
}

#[test]
fn a_restore_names_its_directory_and_its_scratch_file_by_twenty_digits() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();

    let mut numbers = Vec::new();
    store
        .restore_with_hook_for_test(&backup.destination_path, || {
            numbers = destination_entries(root.path())
                .iter()
                .filter_map(|path| {
                    let name = path.file_name().unwrap().to_str().unwrap();
                    Some(name.strip_prefix("kernel.sqlite.restore-")?.to_owned())
                })
                .collect();
        })
        .unwrap();

    numbers.sort_by_key(|number| !number.ends_with(".tmp"));
    let [scratch, directory] = numbers.as_slice() else {
        panic!("the restore holds one scratch file and one directory: {numbers:?}");
    };
    let written = |number: &str| {
        number.len() == 20
            && number.starts_with('0')
            && number.bytes().all(|byte| byte.is_ascii_digit())
    };
    assert!(
        scratch.strip_suffix(".tmp").is_some_and(written) && written(directory),
        "the restore wrote a name whose number is not twenty digits that open with a zero: {numbers:?}"
    );
}

#[test]
fn an_orphan_that_holds_what_a_restore_displaced_is_reclaimed_whole_and_kept_with_a_note() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();
    // The files beside the store that carry its name are the family a restore displaces.
    let names = |directory: &Path| {
        destination_entries(directory)
            .into_iter()
            .filter(|path| path.is_file())
            .map(|path| path.file_name().unwrap().to_str().unwrap().to_owned())
            .filter(|name| name.starts_with("kernel.sqlite"))
            .collect::<BTreeSet<_>>()
    };
    let family = names(root.path());
    assert!(family.contains("kernel.sqlite") && family.len() > 1);
    assert_eq!(
        store
            .restore_with_fault_for_test(&backup.destination_path, RestoreFault::RecoveryFailure)
            .unwrap_err(),
        KernelError::InvalidRestore
    );
    drop(store);
    fs::remove_file(root.path().join("kernel.sqlite.restore")).unwrap();
    let orphan = destination_entries(root.path())
        .into_iter()
        .find(|path| {
            let name = path.file_name().unwrap().to_string_lossy();
            name.starts_with("kernel.sqlite.restore-") && path.is_dir()
        })
        .expect("the restore leaves its recovery directory");
    assert_eq!(names(&orphan), family);

    let note = orphan.join("note.txt");
    fs::write(&note, b"why the copy is kept").unwrap();
    let bytes = || {
        destination_entries(&orphan)
            .into_iter()
            .map(|path| (path.clone(), fs::read(path).unwrap()))
            .collect::<BTreeMap<_, _>>()
    };
    let planted = bytes();
    for _ in 0..2 {
        drop(KernelStore::open(root.path()).unwrap());
        assert!(
            bytes() == planted,
            "the sweep removed an entry of a directory that holds a foreign entry"
        );
    }

    fs::remove_file(&note).unwrap();
    drop(KernelStore::open(root.path()).unwrap());
    assert!(
        !orphan.exists(),
        "the orphan of a real restore still stands"
    );
}

/// On Linux a root with the set-group-ID bit hands the bit to each directory made in it, and the sweep takes a directory
/// of mode 0700 alone. The directory that a plain `mkdir` makes here is the control: it carries the bit and stays.
#[cfg(target_os = "linux")]
#[test]
fn a_restores_directory_is_reclaimed_under_a_root_that_hands_on_its_group_bit() {
    use std::os::unix::fs::DirBuilderExt as _;
    let root = private_dir();
    fs::set_permissions(root.path(), fs::Permissions::from_mode(0o2700)).unwrap();
    let store = KernelStore::open(root.path()).unwrap();
    let recovery_dir = store.abandon_restore_marker_for_test().unwrap();
    fs::remove_file(root.path().join("kernel.sqlite.restore")).unwrap();
    drop(store);
    let plain = root
        .path()
        .join("kernel.sqlite.restore-00000000000000000001");
    fs::DirBuilder::new().mode(0o700).create(&plain).unwrap();
    let mode = |directory: &Path| {
        fs::metadata(directory).map_or("gone".to_owned(), |held| {
            format!("{:o}", held.permissions().mode() & 0o7777)
        })
    };
    assert_eq!(
        [mode(root.path()), mode(&recovery_dir), mode(&plain)],
        ["2700", "700", "2700"],
        "the root lost its bit, the restore's directory carries it, or a plain one does not"
    );

    drop(KernelStore::open(root.path()).unwrap());

    assert_eq!(
        [mode(&recovery_dir), mode(&plain)],
        ["gone", "2700"],
        "the restore's directory still stands, or the sweep took one of mode 02700"
    );
}

#[test]
fn an_oversized_or_special_restore_marker_is_refused_before_it_is_read() {
    let root = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    drop(store);
    let marker = root.path().join("kernel.sqlite.restore");

    fs::write(&marker, vec![b'{'; 64 * 1024 + 1]).unwrap();
    assert_eq!(
        KernelStore::open(root.path()).unwrap_err(),
        KernelError::Inconclusive
    );
    fs::remove_file(&marker).unwrap();

    rustix::fs::mknodat(
        rustix::fs::CWD,
        &marker,
        rustix::fs::FileType::Fifo,
        rustix::fs::Mode::from_raw_mode(0o600),
        0,
    )
    .unwrap();
    assert_eq!(
        KernelStore::open(root.path()).unwrap_err(),
        KernelError::Inconclusive
    );
    fs::remove_file(&marker).unwrap();

    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 1);
}

#[test]
fn a_directory_whose_suffix_is_no_number_is_left_untouched() {
    let root = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    drop(store);

    // The sweep goes by the form of the number and not by who made the entry, and
    // this suffix has no such form.
    let operator_copy = root.path().join("kernel.sqlite.restore-incident-4821");
    fs::create_dir(&operator_copy).unwrap();
    fs::write(operator_copy.join("kernel.sqlite"), b"operator evidence").unwrap();
    fs::write(operator_copy.join("notes.txt"), b"do not delete").unwrap();

    let reopened = KernelStore::open(root.path()).unwrap();
    assert!(operator_copy.is_dir(), "operator directory was reaped");
    assert_eq!(
        fs::read(operator_copy.join("kernel.sqlite")).unwrap(),
        b"operator evidence"
    );
    assert_eq!(
        fs::read(operator_copy.join("notes.txt")).unwrap(),
        b"do not delete"
    );
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 1);
}

#[test]
fn restore_verifies_the_staged_copy_so_a_mutated_source_cannot_install() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();
    insert_domain(&store, 2, Sensitivity::Normal);
    let live_oracle = digest(root.path(), Profile::SameRoot);

    // Rewriting the artifact in place keeps its device and inode, so only verifying
    // the staged copy can reject it.
    let mut corrupted = fs::read(&backup.destination_path).unwrap();
    let tail = corrupted.len() - 512;
    corrupted[tail..].fill(0x5a);
    fs::write(&backup.destination_path, &corrupted).unwrap();

    assert_eq!(
        store.restore(&backup.destination_path).unwrap_err(),
        KernelError::InvalidRestore
    );
    digest(root.path(), Profile::SameRoot).assert_same(&live_oracle, "live state");
    assert_eq!(store.facts(1).unwrap().commit_seq, 2);
    assert!(!fs::read_dir(root.path()).unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .contains(".restore-")
    }));
    assert_eq!(insert_domain(&store, 3, Sensitivity::Normal), 3);
}

#[test]
fn orphan_cleanup_does_not_follow_symlinks_out_of_the_store_root() {
    let root = private_dir();
    let outside = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    drop(store);

    // `is_dir` follows symlinks, so a symlinked candidate with a generated-looking
    // suffix could otherwise redirect the unlinks at another directory.
    let victim = outside.path().join("kernel.sqlite");
    fs::write(&victim, b"someone else's database").unwrap();
    let victim_wal = outside.path().join("kernel.sqlite-wal");
    fs::write(&victim_wal, b"someone else's wal").unwrap();
    let directory_link = root
        .path()
        .join("kernel.sqlite.restore-00000000000000000123");
    std::os::unix::fs::symlink(outside.path(), &directory_link).unwrap();
    let scratch_link = root
        .path()
        .join("kernel.sqlite.restore-00000000000000000124.tmp");
    std::os::unix::fs::symlink(&victim, &scratch_link).unwrap();

    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(fs::read(&victim).unwrap(), b"someone else's database");
    assert_eq!(fs::read(&victim_wal).unwrap(), b"someone else's wal");
    assert_eq!(
        fs::read_link(&scratch_link).ok(),
        Some(victim),
        "the scratch sweep removed a link"
    );
    assert_eq!(
        fs::read_link(&directory_link).ok().as_deref(),
        Some(outside.path()),
        "the directory sweep removed a link"
    );
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 1);
}

#[test]
fn scratch_cleanup_spares_files_the_store_could_not_have_written() {
    let root = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    drop(store);

    // `restore_temp_path` writes only decimal digits between the prefix and suffix.
    let [first, second, directory, pipe] = ["4242", "4243", "4244", "4245"].map(|number| {
        root.path()
            .join(format!("kernel.sqlite.restore-{number:0>20}.tmp"))
    });
    fs::write(&first, b"leftover staging").unwrap();
    let operator = root.path().join("kernel.sqlite.restore-incident.tmp");
    fs::write(&operator, b"operator diagnostic").unwrap();
    fs::create_dir(&directory).unwrap();
    rustix::fs::mknodat(
        rustix::fs::CWD,
        &pipe,
        rustix::fs::FileType::Fifo,
        rustix::fs::Mode::from_raw_mode(0o600),
        0,
    )
    .unwrap();
    fs::write(&second, b"leftover staging").unwrap();

    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(
        fs::read(&operator).unwrap(),
        b"operator diagnostic",
        "operator file was deleted"
    );
    assert!(directory.is_dir(), "a directory was deleted as scratch");
    assert!(pipe.exists(), "a pipe was deleted as scratch");
    for generated in [first, second] {
        assert!(!generated.exists(), "generated scratch was not reclaimed");
    }
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 1);
}

#[test]
fn a_dangling_reference_is_refused_even_when_integrity_check_passes() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();
    insert_domain(&store, 2, Sensitivity::Normal);
    let live_oracle = digest(root.path(), Profile::SameRoot);

    // `foreign_keys=OFF` lets a dangling row be written that `integrity_check`
    // still reports as ok, so only a referential check can reject it.
    let artifact = Connection::open(&backup.destination_path).unwrap();
    artifact.pragma_update(None, "foreign_keys", "OFF").unwrap();
    artifact
        .execute(
            "INSERT INTO capture_pin_refs(capture_pin_id,evidence_id,expires_at)
             VALUES ('no-such-pin','no-such-evidence',NULL)",
            [],
        )
        .unwrap();
    let integrity: String = artifact
        .query_row("PRAGMA integrity_check", [], |row| row.get(0))
        .unwrap();
    assert_eq!(integrity, "ok", "fixture must pass integrity_check");
    let violations: i64 = artifact
        .query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert!(violations > 0, "fixture must have a dangling reference");
    drop(artifact);

    assert_eq!(
        store.restore(&backup.destination_path).unwrap_err(),
        KernelError::InvalidRestore
    );
    digest(root.path(), Profile::SameRoot).assert_same(&live_oracle, "live state");
    assert_eq!(insert_domain(&store, 3, Sensitivity::Normal), 3);
}

#[test]
fn a_lone_wal_mode_main_file_is_refused_as_a_restore_source() {
    let root = private_dir();
    let source_root = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let live_oracle = digest(root.path(), Profile::SameRoot);

    // A byte-copy of a live main file keeps the WAL header while its committed pages
    // may live only in a `-wal` that was not copied.
    let other = KernelStore::open(source_root.path()).unwrap();
    insert_domain(&other, 9, Sensitivity::Normal);
    let bare = root.path().join("bare-main.sqlite");
    fs::copy(source_root.path().join("kernel.sqlite"), &bare).unwrap();
    fs::set_permissions(&bare, fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(header_write_read_versions(&bare), (2, 2));

    assert_eq!(
        store.restore(&bare).unwrap_err(),
        KernelError::InvalidRestore
    );
    digest(root.path(), Profile::SameRoot).assert_same(&live_oracle, "live state");

    // A sealed artifact from `backup` is accepted, so the check is not rejecting
    // every source.
    let destination = private_dir();
    let sealed = store.backup(request(destination.path())).unwrap();
    assert_eq!(header_write_read_versions(&sealed.destination_path), (1, 1));
    assert_eq!(store.restore(&sealed.destination_path).unwrap(), 1);
}

#[test]
fn a_restore_advances_the_egress_generation_even_when_the_tip_is_unchanged() {
    let source_root = private_dir();
    let destination = private_dir();
    let source = KernelStore::open(source_root.path()).unwrap();
    insert_domain(&source, 1, Sensitivity::Normal);
    let backup = source.backup(request(destination.path())).unwrap();

    let target_root = private_dir();
    let target = KernelStore::open(target_root.path()).unwrap();
    insert_domain(&target, 1, Sensitivity::Normal);
    let before = target.egress_snapshot().unwrap();
    assert_eq!(before.tip, 1);
    let generation_before = before.classification_generation.unwrap();

    assert_eq!(target.restore(&backup.destination_path).unwrap(), 1);

    let after = target.egress_snapshot().unwrap();
    assert_eq!(
        after.tip, before.tip,
        "the restored tip matches the displaced one"
    );
    let generation_after = after
        .classification_generation
        .expect("no classification change is in flight after the restore returns");
    assert_ne!(
        generation_after, generation_before,
        "a restore that kept the tip left the egress generation unchanged"
    );
}

#[test]
fn an_unrecognized_sensitivity_label_classifies_the_backup_as_secret() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    drop(store);
    seed_evidence(root.path(), "odd-evidence", "classified");
    let store = KernelStore::open(root.path()).unwrap();

    assert_eq!(
        store
            .backup(request(destination.path()))
            .unwrap()
            .max_sensitivity,
        Sensitivity::Secret,
        "a label outside the vocabulary was classified below Secret"
    );
}

#[test]
fn a_restore_completes_the_purge_unlink_the_backup_recorded_as_pending() {
    use kernel::{
        ArtifactDeletionFault, ArtifactDeletionIdentity, ArtifactDeletionKind,
        ArtifactDeletionRequest, ArtifactErrorKind, ArtifactIngestRequest, ProviderEgress,
    };

    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let handle = store
        .ingest_artifact(ArtifactIngestRequest {
            intent: intent("ingest"),
            payload: b"purged secret".to_vec(),
            evidence_id: "evidence".to_string(),
            object_id: "evidence-object".to_string(),
            object_kind: "evidence".to_string(),
            domain_id: "domain-1".to_string(),
            source_kind: "repository".to_string(),
            source_id: "src/evidence".to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: None,
        })
        .unwrap();
    let object_path = root
        .path()
        .join("artifacts/objects")
        .join(&handle.digest[..2])
        .join(&handle.digest[2..]);

    // The purge commits but its unlink never runs, which is the state a backup
    // taken between the two captures.
    let error = store
        .delete_artifact_with_fault_for_test(
            ArtifactDeletionRequest {
                intent: intent("purge"),
                identity: ArtifactDeletionIdentity::Digest(handle.digest.clone()),
                kind: ArtifactDeletionKind::Purge,
                operator_id: Some("operator-1".to_string()),
                target_locator: Some("incident://secret-1".to_string()),
                reason: Some("secret".to_string()),
                deleted_at: 42,
            },
            ArtifactDeletionFault::AfterCommit,
        )
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::PurgeUnlinkPending);
    assert!(object_path.exists());
    let backup = store.backup(request(destination.path())).unwrap();
    assert!(object_path.exists(), "the backup itself must not unlink");

    store.restore(&backup.destination_path).unwrap();

    assert!(
        !object_path.exists(),
        "a restored pending unlink left the purged bytes readable"
    );
    assert_eq!(
        store.read_artifact(&handle).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceUnavailable
    );
    assert_eq!(
        inspect(root.path())
            .query_row(
                "SELECT COUNT(*) FROM artifact_pending_unlinks WHERE artifact_digest=?1",
                [&handle.digest],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        0
    );
}

#[test]
fn a_destination_swapped_before_the_copy_receives_no_database_pages() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);

    // The hook runs after the temporary file exists in the verified directory and
    // before SQLite opens it by pathname. A same-UID process swapping the
    // directory here presents a replacement holding the observed temporary name.
    let original = destination.path().to_path_buf();
    let displaced = original.with_file_name("displaced-destination");
    let decoy_file = Cell::new(None);
    let error = store
        .backup_with_hook_for_test(request(&original), || {
            let entries = destination_entries(&original);
            assert_eq!(entries.len(), 1);
            let temp_name = entries[0].file_name().unwrap().to_os_string();
            fs::rename(&original, &displaced).unwrap();
            fs::create_dir(&original).unwrap();
            fs::set_permissions(&original, fs::Permissions::from_mode(0o700)).unwrap();
            let decoy = original.join(&temp_name);
            fs::write(&decoy, b"").unwrap();
            decoy_file.set(Some(decoy));
        })
        .unwrap_err();
    assert_eq!(error, KernelError::InvalidBackup);

    let decoy = decoy_file.into_inner().expect("the hook ran");
    let decoy_bytes = fs::read(&decoy).unwrap_or_default();
    assert!(
        decoy_bytes.is_empty(),
        "the swapped-in destination received {} bytes of database copy",
        decoy_bytes.len()
    );
    assert!(
        !decoy_bytes.starts_with(b"SQLite format 3"),
        "the swapped-in destination holds a database"
    );
    assert!(
        destination_entries(&displaced).is_empty(),
        "cleanup left the temporary file in the verified directory"
    );
    // Restore the directory so the tempdir guard can remove it.
    fs::remove_dir_all(&original).unwrap();
    fs::rename(&displaced, &original).unwrap();
}

#[test]
fn a_recovery_directory_swapped_for_a_symlink_fails_closed_on_reopen() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();
    insert_domain(&store, 2, Sensitivity::Normal);
    // `RecoveryFailure` abandons the family in `.restore-<n>` with the marker
    // still published, matching a process killed mid-replacement.
    assert_eq!(
        store
            .restore_with_fault_for_test(&backup.destination_path, RestoreFault::RecoveryFailure)
            .unwrap_err(),
        KernelError::InvalidRestore
    );
    drop(store);

    let recovery = fs::read_dir(root.path())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| {
            path.file_name()
                .unwrap()
                .to_string_lossy()
                .contains(".restore-")
                && path.is_dir()
        })
        .expect("an interrupted restore leaves its recovery directory");
    let displaced_family = fs::read_dir(&recovery).unwrap().count();
    assert!(displaced_family > 0);

    // A same-UID process moves the real directory aside and points the marker's
    // recovery path at a decoy holding a `kernel.sqlite` of its choosing.
    let stashed = root.path().join("stashed-recovery");
    fs::rename(&recovery, &stashed).unwrap();
    let decoy = private_dir();
    fs::write(decoy.path().join("kernel.sqlite"), b"not a kernel database").unwrap();
    std::os::unix::fs::symlink(decoy.path(), &recovery).unwrap();

    assert_eq!(
        KernelStore::open(root.path()).unwrap_err(),
        KernelError::Inconclusive,
        "a symlinked recovery directory was followed"
    );
    assert!(
        !root.path().join("kernel.sqlite").exists(),
        "the decoy database was moved into the store root"
    );
    assert!(
        decoy.path().join("kernel.sqlite").exists(),
        "the decoy's file was moved out of its directory"
    );
    assert_eq!(
        fs::read_dir(&stashed).unwrap().count(),
        displaced_family,
        "the real displaced family was touched"
    );
    assert!(root.path().join("kernel.sqlite.restore").exists());

    // Putting the real directory back lets the next open roll the family back.
    fs::remove_file(&recovery).unwrap();
    fs::rename(&stashed, &recovery).unwrap();
    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 2);
}

#[test]
fn a_restore_removes_bytes_the_restored_history_recorded_as_purged() {
    use kernel::{
        ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest, ArtifactErrorKind,
        ArtifactIngestRequest, ProviderEgress,
    };

    fn ingest_request(key: &str) -> ArtifactIngestRequest {
        ArtifactIngestRequest {
            intent: intent(key),
            payload: b"shared secret payload".to_vec(),
            evidence_id: format!("evidence-{key}"),
            object_id: format!("evidence-object-{key}"),
            object_kind: "evidence".to_string(),
            domain_id: "domain-1".to_string(),
            source_kind: "repository".to_string(),
            source_id: format!("src/{key}"),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: None,
        }
    }

    // Store A ingests the payload and purges it completely: tombstone recorded,
    // bytes unlinked, no pending unlink left behind.
    let source_root = private_dir();
    let destination = private_dir();
    let source = KernelStore::open(source_root.path()).unwrap();
    insert_domain(&source, 1, Sensitivity::Normal);
    let handle = source.ingest_artifact(ingest_request("source")).unwrap();
    source
        .delete_artifact(ArtifactDeletionRequest {
            intent: intent("purge"),
            identity: ArtifactDeletionIdentity::Digest(handle.digest.clone()),
            kind: ArtifactDeletionKind::Purge,
            operator_id: Some("operator-1".to_string()),
            target_locator: Some("incident://secret-1".to_string()),
            reason: Some("secret".to_string()),
            deleted_at: 42,
        })
        .unwrap();
    let backup = source.backup(request(destination.path())).unwrap();
    assert_eq!(
        inspect(source_root.path())
            .query_row("SELECT COUNT(*) FROM artifact_pending_unlinks", [], |row| {
                row.get::<_, i64>(0)
            },)
            .unwrap(),
        0,
        "the purge completed, so the backup carries no pending unlink"
    );

    // Store B holds the same bytes live, then takes A's history.
    let target_root = private_dir();
    let target = KernelStore::open(target_root.path()).unwrap();
    insert_domain(&target, 1, Sensitivity::Normal);
    let live = target.ingest_artifact(ingest_request("target")).unwrap();
    assert_eq!(live.digest, handle.digest);
    let object_path = target_root
        .path()
        .join("artifacts/objects")
        .join(&handle.digest[..2])
        .join(&handle.digest[2..]);
    assert!(object_path.exists());

    target.restore(&backup.destination_path).unwrap();

    assert!(
        !object_path.exists(),
        "bytes the restored history recorded as purged stayed readable"
    );
    assert_eq!(
        target.read_artifact(&handle).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceUnavailable
    );
    assert_eq!(
        inspect(target_root.path())
            .query_row("SELECT COUNT(*) FROM artifact_pending_unlinks", [], |row| {
                row.get::<_, i64>(0)
            },)
            .unwrap(),
        0,
        "the re-armed unlink was not cleared after completing"
    );
}

#[test]
fn a_staged_restore_file_swapped_after_verification_is_not_installed() {
    // Two backups that both verify, share a commit sequence of 1, and differ in
    // the domain they hold.
    let verified_root = private_dir();
    let verified_destination = private_dir();
    let verified_store = KernelStore::open(verified_root.path()).unwrap();
    insert_domain(&verified_store, 1, Sensitivity::Normal);
    let verified = verified_store
        .backup(request(verified_destination.path()))
        .unwrap();
    let decoy_root = private_dir();
    let decoy_destination = private_dir();
    let decoy_store = KernelStore::open(decoy_root.path()).unwrap();
    insert_domain(&decoy_store, 7, Sensitivity::Normal);
    let decoy = decoy_store
        .backup(request(decoy_destination.path()))
        .unwrap();
    assert_eq!(verified.captured_commit_seq, decoy.captured_commit_seq);

    let root = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 2, Sensitivity::Normal);
    insert_domain(&store, 3, Sensitivity::Normal);
    let live_oracle = digest(root.path(), Profile::SameRoot);

    // The hook runs after the live family is displaced and before the staged file
    // is renamed into place. A same-UID process swaps the verified staged copy for
    // the decoy here.
    let swapped = Cell::new(false);
    let error = store
        .restore_with_hook_for_test(&verified.destination_path, || {
            let staged = fs::read_dir(root.path())
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .find(|path| path.extension().is_some_and(|extension| extension == "tmp"))
                .expect("the staged copy is present while the hook runs");
            fs::remove_file(&staged).unwrap();
            fs::copy(&decoy.destination_path, &staged).unwrap();
            fs::set_permissions(&staged, fs::Permissions::from_mode(0o600)).unwrap();
            swapped.set(true);
        })
        .unwrap_err();
    assert!(swapped.get());
    assert_eq!(
        error,
        KernelError::InvalidRestore,
        "a staged file swapped after verification was installed"
    );

    // The displaced family came back and the decoy's domain never appeared.
    digest(root.path(), Profile::SameRoot).assert_same(&live_oracle, "live state");
    let known = store.known_as_of(store.tip().unwrap()).unwrap();
    let mut domains = known
        .objects
        .iter()
        .filter(|object| object.object_kind == "domain")
        .map(|object| object.object_id.as_str())
        .collect::<Vec<_>>();
    domains.sort_unstable();
    assert_eq!(domains, ["object-2", "object-3"]);
    assert_eq!(insert_domain(&store, 4, Sensitivity::Normal), 3);
}

#[test]
fn a_restore_holds_the_database_write_lock_until_the_family_is_displaced() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();
    insert_domain(&store, 2, Sensitivity::Normal);

    // While the restore has checked its fence and published its marker but not
    // yet displaced the family, another process reaches the live database by
    // pathname and tries to take the write lock it would need to raise the
    // fence. The restore's writer still holds that lock.
    let attempted = Cell::new(false);
    let restored = store
        .restore_with_phase_hook_for_test(&backup.destination_path, |phase| {
            if phase != RestorePhase::Fenced {
                return;
            }
            let other = Connection::open(root.path().join("kernel.sqlite")).unwrap();
            other.busy_timeout(Duration::from_millis(50)).unwrap();
            let outcome = other.execute_batch("BEGIN IMMEDIATE");
            assert!(
                outcome.is_err(),
                "a second writer took the fence's lock while the restore held it"
            );
            attempted.set(true);
        })
        .unwrap();
    assert!(attempted.get());
    assert_eq!(restored, backup.captured_commit_seq);
    assert_eq!(insert_domain(&store, 3, Sensitivity::Normal), 2);
}

#[test]
fn a_restore_in_progress_is_not_rolled_back_by_a_second_opener() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();
    insert_domain(&store, 2, Sensitivity::Normal);

    // With the family displaced, a same-UID process moves the lease namespace
    // aside so a second opener can seat itself, and opens the root. The marker it
    // finds belongs to a restore that is still running, not to one that crashed,
    // so it must not roll the displaced family back over the restore.
    let second = Cell::new(None);
    let restored = store
        .restore_with_hook_for_test(&backup.destination_path, || {
            fs::rename(root.path().join("leases"), root.path().join("leases-moved")).unwrap();
            second.set(Some(KernelStore::open(root.path()).map(|_| ())));
        })
        .unwrap();
    assert_eq!(
        second.into_inner().expect("the hook ran"),
        Err(KernelError::Held),
        "a second opener rolled back or adopted a restore in progress"
    );
    assert_eq!(restored, backup.captured_commit_seq);
    // The restore installed the verified copy; nothing of the later commit remains.
    let known = store.known_as_of(store.tip().unwrap()).unwrap();
    let domains = known
        .objects
        .iter()
        .filter(|object| object.object_kind == "domain")
        .map(|object| object.object_id.as_str())
        .collect::<Vec<_>>();
    assert_eq!(domains, ["object-1"]);

    // Once the restore has returned, the marker is gone and a later opener finds
    // an ordinary store.
    drop(store);
    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(insert_domain(&reopened, 3, Sensitivity::Normal), 2);
}

#[test]
fn an_orphan_sweep_leaves_a_restore_in_progress_alone() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();
    insert_domain(&store, 2, Sensitivity::Normal);

    // With the family displaced into the recovery directory and the verified
    // copy still staged, an opener that took the marker-absent branch before the
    // marker appeared runs its orphan sweep. The recovery directory and the
    // staged copy are both locked by the running restore, so the sweep must
    // leave them alone.
    let swept = Cell::new(None);
    let restored = store
        .restore_with_hook_for_test(&backup.destination_path, || {
            let recovery = destination_entries(root.path())
                .into_iter()
                .find(|path| path.is_dir() && path.join("kernel.sqlite").exists())
                .expect("the restore displaced the live family");
            let family = || {
                destination_entries(&recovery)
                    .into_iter()
                    .map(|path| (path.clone(), fs::read(path).unwrap()))
                    .collect::<BTreeMap<_, _>>()
            };
            let displaced = family();
            swept.set(Some(store.sweep_restore_orphans_for_test()));
            assert!(
                recovery.is_dir() && family() == displaced,
                "the sweep took the family that a running restore displaced"
            );
        })
        .unwrap();
    assert_eq!(swept.into_inner(), Some(Ok(())));
    assert_eq!(restored, backup.captured_commit_seq);
    assert_eq!(insert_domain(&store, 3, Sensitivity::Normal), 2);
}

#[test]
fn a_backup_whose_temporary_name_is_taken_removes_nothing_it_did_not_create() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    // Another writer's staged copy and its journal already occupy the name this
    // backup will stage under.
    let temp_name = ".kernel-backup-1-collision.tmp";
    fs::write(destination.path().join(temp_name), b"someone else's copy").unwrap();
    fs::write(
        destination.path().join(format!("{temp_name}-journal")),
        b"someone else's journal",
    )
    .unwrap();

    let error = store
        .backup_with_temp_name_for_test(request(destination.path()), temp_name)
        .unwrap_err();
    assert_eq!(error, KernelError::Io);
    assert_eq!(
        fs::read(destination.path().join(temp_name)).unwrap(),
        b"someone else's copy",
        "a temporary this backup never created was removed"
    );
    assert_eq!(
        fs::read(destination.path().join(format!("{temp_name}-journal"))).unwrap(),
        b"someone else's journal",
        "a journal this backup never created was removed"
    );
}

#[test]
fn a_store_root_swapped_during_a_restore_is_not_adopted() {
    // A decoy store whose database is a valid kernel family at commit 1.
    let decoy_root = private_dir();
    let decoy_store = KernelStore::open(decoy_root.path()).unwrap();
    insert_domain(&decoy_store, 7, Sensitivity::Normal);
    drop(decoy_store);
    let fence_epoch = |database: &Path| -> i64 {
        Connection::open(database)
            .unwrap()
            .query_row(
                "SELECT writer_epoch FROM writer_fence WHERE id=0",
                [],
                |row| row.get(0),
            )
            .unwrap()
    };
    let decoy_epoch = fence_epoch(&decoy_root.path().join("kernel.sqlite"));

    let parent = private_dir();
    let root = parent.path().join("store");
    fs::create_dir(&root).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    let destination = private_dir();
    // Opened twice so the store's lease epoch differs from the decoy's fence: a
    // fence stamped on the decoy is then visible as a changed epoch.
    drop(KernelStore::open(&root).unwrap());
    let store = KernelStore::open(&root).unwrap();
    assert_ne!(fence_epoch(&root.join("kernel.sqlite")), decoy_epoch);
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();
    insert_domain(&store, 2, Sensitivity::Normal);

    // After the live family is displaced and before the verified copy is
    // installed, the whole root is renamed away and the decoy root takes its path.
    let moved = parent.path().join("moved-store");
    let swapped = Cell::new(false);
    let error = store
        .restore_with_hook_for_test(&backup.destination_path, || {
            fs::rename(&root, &moved).unwrap();
            fs::rename(decoy_root.path(), &root).unwrap();
            swapped.set(true);
        })
        .unwrap_err();
    assert!(swapped.get());
    assert_eq!(
        error,
        KernelError::InvalidRestore,
        "the connections were switched to a database the held root never received"
    );

    // The decoy's database was never installed over or adopted in place of the
    // store's own family, which still sits in the moved root.
    let decoy_domains: i64 = Connection::open(root.join("kernel.sqlite"))
        .unwrap()
        .query_row(
            "SELECT COUNT(*) FROM domains WHERE domain_id='domain-7'",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(decoy_domains, 1, "the decoy database was replaced");
    // The restore opened the decoy's database by pathname; the swap was seen
    // before that connection wrote, so the decoy's own fence is untouched.
    assert_eq!(
        fence_epoch(&root.join("kernel.sqlite")),
        decoy_epoch,
        "the restore stamped its fence on a database its root never held"
    );
    assert!(
        moved.join("kernel.sqlite").exists() || {
            fs::read_dir(&moved).unwrap().any(|entry| {
                entry
                    .unwrap()
                    .file_name()
                    .to_string_lossy()
                    .contains(".restore-")
            })
        }
    );
    // Put the root back so the tempdir guards can clean up.
    fs::rename(&root, decoy_root.path()).unwrap();
    fs::rename(&moved, &root).unwrap();
}

#[test]
fn a_restore_reports_a_purge_unlink_it_could_not_complete() {
    use kernel::{
        ArtifactDeletionFault, ArtifactDeletionIdentity, ArtifactDeletionKind,
        ArtifactDeletionRequest, ArtifactErrorKind, ArtifactIngestRequest, ProviderEgress,
    };

    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let handle = store
        .ingest_artifact(ArtifactIngestRequest {
            intent: intent("ingest"),
            payload: b"purged but stuck".to_vec(),
            evidence_id: "evidence".to_string(),
            object_id: "evidence-object".to_string(),
            object_kind: "evidence".to_string(),
            domain_id: "domain-1".to_string(),
            source_kind: "repository".to_string(),
            source_id: "src/evidence".to_string(),
            source_revision: 1,
            media_type: "text/plain".to_string(),
            retention_class: "canonical".to_string(),
            retain_until: None,
            asserted_sensitivity: Sensitivity::Normal,
            provider_egress: ProviderEgress::RemoteAllowed,
            provenance: None,
        })
        .unwrap();
    let shard = root
        .path()
        .join("artifacts/objects")
        .join(&handle.digest[..2]);
    let object_path = shard.join(&handle.digest[2..]);
    let error = store
        .delete_artifact_with_fault_for_test(
            ArtifactDeletionRequest {
                intent: intent("purge"),
                identity: ArtifactDeletionIdentity::Digest(handle.digest.clone()),
                kind: ArtifactDeletionKind::Purge,
                operator_id: Some("operator-1".to_string()),
                target_locator: Some("incident://secret-1".to_string()),
                reason: Some("secret".to_string()),
                deleted_at: 42,
            },
            ArtifactDeletionFault::AfterCommit,
        )
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::PurgeUnlinkPending);
    let backup = store.backup(request(destination.path())).unwrap();

    // The shard loses its owner-only mode, so the unlink the restored history
    // still owes cannot open it.
    fs::set_permissions(&shard, fs::Permissions::from_mode(0o500)).unwrap();
    let restored = store.restore(&backup.destination_path);
    fs::set_permissions(&shard, fs::Permissions::from_mode(0o700)).unwrap();

    assert_eq!(
        restored.unwrap_err(),
        KernelError::Io,
        "a restore whose purge unlink failed reported success"
    );
    assert!(
        object_path.exists(),
        "the bytes were removed despite the error"
    );
    assert_eq!(
        inspect(root.path())
            .query_row(
                "SELECT COUNT(*) FROM artifact_pending_unlinks WHERE artifact_digest=?1",
                [&handle.digest],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        1,
        "the pending unlink must stay recorded for the next recovery"
    );
}

fn evidence_ingest(key: &str, payload: &[u8]) -> kernel::ArtifactIngestRequest {
    kernel::ArtifactIngestRequest {
        intent: intent(key),
        payload: payload.to_vec(),
        evidence_id: format!("evidence-{key}"),
        object_id: format!("evidence-object-{key}"),
        object_kind: "evidence".to_string(),
        domain_id: "domain-1".to_string(),
        source_kind: "repository".to_string(),
        source_id: format!("src/{key}"),
        source_revision: 1,
        media_type: "text/plain".to_string(),
        retention_class: "canonical".to_string(),
        retain_until: None,
        asserted_sensitivity: Sensitivity::Normal,
        provider_egress: kernel::ProviderEgress::RemoteAllowed,
        provenance: None,
    }
}

fn purge(store: &KernelStore, key: &str, digest: &str) {
    use kernel::{ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest};
    store
        .delete_artifact(ArtifactDeletionRequest {
            intent: intent(key),
            identity: ArtifactDeletionIdentity::Digest(digest.to_string()),
            kind: ArtifactDeletionKind::Purge,
            operator_id: Some("operator-1".to_string()),
            target_locator: Some("incident://secret-1".to_string()),
            reason: Some("secret".to_string()),
            deleted_at: 42,
        })
        .unwrap();
}

#[test]
fn a_restore_sweeps_staging_temps_of_a_purge_whose_object_is_already_gone() {
    // Store A purges the payload completely and backs up that history.
    let source_root = private_dir();
    let destination = private_dir();
    let source = KernelStore::open(source_root.path()).unwrap();
    insert_domain(&source, 1, Sensitivity::Normal);
    let handle = source
        .ingest_artifact(evidence_ingest("source", b"purged staging payload"))
        .unwrap();
    purge(&source, "purge", &handle.digest);
    let backup = source.backup(request(destination.path())).unwrap();

    // Store B never published the object, but a failed ingest left its staging
    // temp behind after the store opened, so the open-time sweep never saw it.
    let target_root = private_dir();
    let target = KernelStore::open(target_root.path()).unwrap();
    insert_domain(&target, 1, Sensitivity::Normal);
    let tmp = target_root.path().join("artifacts/tmp");
    let leftover = tmp.join(format!(".artifact-{}-1234.tmp", handle.digest));
    fs::write(&leftover, b"purged staging payload").unwrap();
    fs::set_permissions(&leftover, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(
        !target_root
            .path()
            .join("artifacts/objects")
            .join(&handle.digest[..2])
            .exists()
    );

    target.restore(&backup.destination_path).unwrap();

    assert!(
        !leftover.exists(),
        "a purge the restored history recorded left its bytes in a staging temp"
    );
    assert_eq!(
        inspect(target_root.path())
            .query_row("SELECT COUNT(*) FROM artifact_pending_unlinks", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap(),
        0,
        "the re-armed unlink was not cleared after completing"
    );
}

#[test]
fn a_backup_whose_evidence_was_purged_after_capture_cannot_be_restored() {
    use kernel::ArtifactErrorKind;

    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let handle = store
        .ingest_artifact(evidence_ingest("pinned", b"pinned then purged"))
        .unwrap();
    let backup = store.backup(request(destination.path())).unwrap();
    let pin_id = backup
        .capture_pin_id
        .clone()
        .expect("live evidence pins the capture");

    // The purge wins over the pin: the bytes are gone and the pin records why.
    purge(&store, "purge", &handle.digest);
    let connection = inspect(root.path());
    let (degraded, tombstones, tip): (Option<i64>, i64, i64) = connection
        .query_row(
            "SELECT
                (SELECT purge_degraded_at FROM capture_pins WHERE capture_pin_id=?1),
                (SELECT COUNT(*) FROM artifact_purge_tombstones WHERE artifact_digest=?2),
                (SELECT MAX(commit_seq) FROM commit_log)",
            params![pin_id, handle.digest],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .unwrap();
    assert_eq!((degraded, tombstones), (Some(42), 1));
    drop(connection);

    // The backup would reinstate a live evidence row for bytes no longer held.
    assert_eq!(
        store.restore(&backup.destination_path).unwrap_err(),
        KernelError::InvalidRestore
    );

    // The live family is untouched: purge history stands, the reference stays
    // tombstoned rather than dangling, and nothing was staged into the root.
    let connection = inspect(root.path());
    let (tombstones_after, tip_after): (i64, i64) = connection
        .query_row(
            "SELECT (SELECT COUNT(*) FROM artifact_purge_tombstones WHERE artifact_digest=?1),
                    (SELECT MAX(commit_seq) FROM commit_log)",
            [&handle.digest],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!((tombstones_after, tip_after), (1, tip));
    assert_eq!(
        store.read_artifact(&handle).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceUnavailable
    );
    let stray: Vec<_> = fs::read_dir(root.path())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("kernel.sqlite") && name.contains("restore"))
        .collect();
    assert!(stray.is_empty(), "restore left staging behind: {stray:?}");

    // Writes after the refused restore proceed on the live family.
    insert_domain(&store, 2, Sensitivity::Normal);
}

#[test]
fn a_backup_cannot_reverse_a_purge_the_target_has_committed() {
    use kernel::{
        ArtifactDeletionFault, ArtifactDeletionIdentity, ArtifactDeletionKind,
        ArtifactDeletionRequest, ArtifactErrorKind,
    };

    // Store A holds the payload live and backs that up.
    let source_root = private_dir();
    let destination = private_dir();
    let source = KernelStore::open(source_root.path()).unwrap();
    insert_domain(&source, 1, Sensitivity::Normal);
    let handle = source
        .ingest_artifact(evidence_ingest("source", b"purged on the target"))
        .unwrap();
    let backup = source.backup(request(destination.path())).unwrap();

    // Store B has purged the same bytes, but the unlink has not run yet: the
    // object is still a regular file at its path, so presence alone would let
    // A's live evidence for it back in.
    let target_root = private_dir();
    let target = KernelStore::open(target_root.path()).unwrap();
    insert_domain(&target, 1, Sensitivity::Normal);
    let live = target
        .ingest_artifact(evidence_ingest("target", b"purged on the target"))
        .unwrap();
    assert_eq!(live.digest, handle.digest);
    let error = target
        .delete_artifact_with_fault_for_test(
            ArtifactDeletionRequest {
                intent: intent("purge"),
                identity: ArtifactDeletionIdentity::Digest(handle.digest.clone()),
                kind: ArtifactDeletionKind::Purge,
                operator_id: Some("operator-1".to_string()),
                target_locator: Some("incident://secret-1".to_string()),
                reason: Some("secret".to_string()),
                deleted_at: 42,
            },
            ArtifactDeletionFault::AfterCommit,
        )
        .unwrap_err();
    assert_eq!(error.kind(), ArtifactErrorKind::PurgeUnlinkPending);
    let object_path = target_root
        .path()
        .join("artifacts/objects")
        .join(&handle.digest[..2])
        .join(&handle.digest[2..]);
    assert!(
        object_path.exists(),
        "the pending unlink leaves the bytes in place"
    );

    assert_eq!(
        target.restore(&backup.destination_path).unwrap_err(),
        KernelError::InvalidRestore
    );

    // The purge stands: tombstone and pending unlink survive, the reference is
    // still tombstoned, and the owed unlink still completes.
    let (tombstones, pending): (i64, i64) = inspect(target_root.path())
        .query_row(
            "SELECT (SELECT COUNT(*) FROM artifact_purge_tombstones WHERE artifact_digest=?1),
                    (SELECT COUNT(*) FROM artifact_pending_unlinks WHERE artifact_digest=?1)",
            [&handle.digest],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();
    assert_eq!((tombstones, pending), (1, 1));
    assert_eq!(
        target.read_artifact(&live).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceUnavailable
    );
    drop(target);
    let reopened = KernelStore::open(target_root.path()).unwrap();
    assert!(!object_path.exists(), "reopening finishes the purge unlink");
    assert_eq!(
        reopened.read_artifact(&live).unwrap_err().kind(),
        ArtifactErrorKind::ReferenceUnavailable
    );
}

#[test]
fn a_backup_whose_required_object_fails_verification_cannot_be_restored() {
    let source_root = private_dir();
    let destination = private_dir();
    let source = KernelStore::open(source_root.path()).unwrap();
    insert_domain(&source, 1, Sensitivity::Normal);
    let handle = source
        .ingest_artifact(evidence_ingest(
            "source",
            b"the whole payload the digest names",
        ))
        .unwrap();
    let backup = source.backup(request(destination.path())).unwrap();

    // The target holds a regular file at the required path whose bytes are not
    // the payload: an orphan left by an interrupted process, truncated on disk.
    let target_root = private_dir();
    let target = KernelStore::open(target_root.path()).unwrap();
    insert_domain(&target, 1, Sensitivity::Normal);
    let shard = target_root
        .path()
        .join("artifacts/objects")
        .join(&handle.digest[..2]);
    fs::create_dir(&shard).unwrap();
    fs::set_permissions(&shard, fs::Permissions::from_mode(0o700)).unwrap();
    let object_path = shard.join(&handle.digest[2..]);
    fs::write(&object_path, b"the whole").unwrap();
    fs::set_permissions(&object_path, fs::Permissions::from_mode(0o600)).unwrap();

    assert_eq!(
        target.restore(&backup.destination_path).unwrap_err(),
        KernelError::InvalidRestore
    );
    // The live family is untouched and the orphan is left for GC to judge.
    assert_eq!(
        inspect(target_root.path())
            .query_row("SELECT COUNT(*) FROM evidence_meta", [], |row| {
                row.get::<_, i64>(0)
            })
            .unwrap(),
        0
    );
    assert!(object_path.exists());
    insert_domain(&target, 2, Sensitivity::Normal);
}

#[test]
fn a_backup_that_does_not_carry_a_purge_the_target_committed_cannot_be_restored() {
    use kernel::ArtifactErrorKind;

    // Store A never saw the purged bytes at all; its backup carries no tombstone
    // and references no artifact, so nothing but the missing tombstone stands
    // between it and the target.
    let source_root = private_dir();
    let destination = private_dir();
    let source = KernelStore::open(source_root.path()).unwrap();
    insert_domain(&source, 1, Sensitivity::Normal);
    let backup = source.backup(request(destination.path())).unwrap();

    // Store B purged a digest completely: tombstone recorded, bytes gone.
    let target_root = private_dir();
    let target = KernelStore::open(target_root.path()).unwrap();
    insert_domain(&target, 1, Sensitivity::Normal);
    let purged = target
        .ingest_artifact(evidence_ingest("purged", b"never to return"))
        .unwrap();
    purge(&target, "purge", &purged.digest);

    // Installing A's history would drop B's tombstone and let the bytes back in.
    assert_eq!(
        target.restore(&backup.destination_path).unwrap_err(),
        KernelError::InvalidRestore
    );
    assert_eq!(
        inspect(target_root.path())
            .query_row(
                "SELECT COUNT(*) FROM artifact_purge_tombstones WHERE artifact_digest=?1",
                [&purged.digest],
                |row| row.get::<_, i64>(0),
            )
            .unwrap(),
        1
    );
    assert_eq!(
        target
            .ingest_artifact(evidence_ingest("again", b"never to return"))
            .unwrap_err()
            .kind(),
        ArtifactErrorKind::ReAdmissionBlocked,
        "the purge still blocks re-admission"
    );

    // A backup taken from B itself after the purge carries the tombstone and
    // restores.
    let later = target.backup(request(destination.path())).unwrap();
    target.restore(&later.destination_path).unwrap();
}

/// The files in `directory` that carry the store's name, each with its inode and size.
fn family(directory: &Path) -> BTreeMap<String, (u64, u64)> {
    destination_entries(directory)
        .into_iter()
        .filter(|path| path.is_file())
        .map(|path| {
            let held = fs::metadata(&path).unwrap();
            let name = path.file_name().unwrap().to_str().unwrap().to_owned();
            (name, (held.ino(), held.len()))
        })
        .filter(|(name, _)| name.starts_with("kernel.sqlite"))
        .collect()
}

fn recovery_directories(root: &Path) -> Vec<PathBuf> {
    destination_entries(root)
        .into_iter()
        .filter(|path| {
            let name = path.file_name().unwrap().to_str().unwrap();
            path.is_dir() && name.starts_with("kernel.sqlite.restore-")
        })
        .collect()
}

/// Every entry below `directory` by its path, a regular file with its inode and size.
fn entries_below(directory: &Path) -> BTreeMap<PathBuf, Option<(u64, u64)>> {
    let mut found = BTreeMap::new();
    let mut pending = vec![directory.to_path_buf()];
    while let Some(next) = pending.pop() {
        for path in destination_entries(&next) {
            let held = fs::symlink_metadata(&path).unwrap();
            if held.is_dir() {
                pending.push(path.clone());
            }
            found.insert(path, held.is_file().then(|| (held.ino(), held.len())));
        }
    }
    found
}

/// The marker's unlink lands and the sync behind it fails. A rollback from here leaves the displaced family as the
/// only copy with no marker to name it, and the next open would sweep it.
#[test]
fn a_restore_whose_marker_removal_fails_moves_no_family_and_the_next_open_serves_the_backup() {
    let root = private_dir();
    let destination = private_dir();
    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let backup = store.backup(request(destination.path())).unwrap();
    let backup_oracle = digest(root.path(), Profile::SameRoot);
    insert_domain(&store, 2, Sensitivity::Normal);
    let live = family(root.path());
    assert!(
        live.keys()
            .eq(["kernel.sqlite", "kernel.sqlite-shm", "kernel.sqlite-wal"])
    );
    let history = store.capture_commit_read_target().unwrap().incarnation;
    store.require_incarnation(history).unwrap();

    let error = store
        .restore_with_fault_for_test(&backup.destination_path, RestoreFault::MarkerRemoval)
        .unwrap_err();

    // The records of the displaced family stand in its `-wal`. A standing marker would be listed
    // in the root.
    let installed = family(root.path());
    let displaced: Vec<_> = recovery_directories(root.path())
        .iter()
        .map(|path| family(path))
        .collect();
    assert!(
        installed.keys().eq(live.keys()) && displaced == [live],
        "the restore removed or moved a family behind its failed marker removal: \
         {installed:?} in the root, {displaced:?} in recovery directories"
    );
    let held = entries_below(root.path());
    assert_eq!(error, KernelError::InvalidRestore);
    assert_eq!(
        insert_domain_result(&store, 3).unwrap_err(),
        KernelError::InvalidRestore
    );
    assert_eq!(
        store.require_incarnation(history),
        Err(KernelError::InvalidInput),
        "a token read ahead of the restore is not refused as another history's"
    );
    // A scratch copy made and removed again changes the root's modification time alone.
    let held_root = fs::File::open(root.path()).unwrap();
    held_root.set_modified(std::time::UNIX_EPOCH).unwrap();
    assert_eq!(
        store.restore(&backup.destination_path).unwrap_err(),
        KernelError::InvalidRestore
    );
    assert_eq!(
        held_root.metadata().unwrap().modified().unwrap(),
        std::time::UNIX_EPOCH,
        "a second restore on the poisoned handle wrote below the root"
    );
    // Every way to a connection asks for the poison: a read, a writer taken behind a deadline, and an ingest,
    // which stages its bytes ahead of the writer. None is answered and none leaves an entry changed.
    assert_eq!(
        store.known_as_of(1).unwrap_err(),
        KernelError::InvalidRestore
    );
    assert_eq!(
        store.backup(request(destination.path())).unwrap_err(),
        KernelError::InvalidRestore
    );
    assert_eq!(
        store
            .ingest_artifact(evidence_ingest("poisoned", b"payload"))
            .unwrap_err()
            .kind(),
        kernel::ArtifactErrorKind::ReferenceCommit
    );
    assert_eq!(
        destination_entries(destination.path()),
        std::slice::from_ref(&backup.destination_path),
        "a backup on the poisoned handle wrote to its destination"
    );
    assert_eq!(
        entries_below(root.path()),
        held,
        "a call on the poisoned handle changed an entry below the root"
    );
    drop(store);

    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 1);
    digest(root.path(), Profile::SameRoot).assert_same(&backup_oracle, "the backup's records");
    assert_eq!(recovery_directories(root.path()), Vec::<PathBuf>::new());

    reopened.restore(&backup.destination_path).unwrap();
    assert_eq!(
        recovery_directories(root.path()),
        Vec::<PathBuf>::new(),
        "a restore with no fault left the displaced family for the next open to sweep"
    );
}

/// The marker's unlink itself fails, so it stands beside both families whole, and the open rolls the restore back.
/// Rejects a resume that finds both main files, keeps the installed one, and removes the marker and the displaced family.
/// The backup records a purge of bytes that this store still holds. Rejects a restore that recovers the backup's
/// interrupted work ahead of removing its marker: the rollback would then serve records whose bytes are gone.
#[test]
fn a_restore_whose_marker_unlink_fails_is_rolled_back_by_the_next_open() {
    let source_root = private_dir();
    let root = private_dir();
    let destination = private_dir();
    let source = KernelStore::open(source_root.path()).unwrap();
    insert_domain(&source, 1, Sensitivity::Normal);
    let purged = source
        .ingest_artifact(evidence_ingest("source", b"shared payload"))
        .unwrap();
    purge(&source, "purge", &purged.digest);
    let backup = source.backup(request(destination.path())).unwrap();

    let store = KernelStore::open(root.path()).unwrap();
    insert_domain(&store, 1, Sensitivity::Normal);
    let held = store
        .ingest_artifact(evidence_ingest("target", b"shared payload"))
        .unwrap();
    let live = family(root.path());
    let live_oracle = digest(root.path(), Profile::SameRoot);
    let marker = root.path().join("kernel.sqlite.restore");
    let aside = destination.path().join("marker");

    // A directory in the marker's place refuses the unlink.
    let error = store
        .restore_with_hook_for_test(&backup.destination_path, || {
            fs::rename(&marker, &aside).unwrap();
            fs::create_dir(&marker).unwrap();
        })
        .unwrap_err();
    let installed = family(root.path());
    let displaced: Vec<_> = recovery_directories(root.path())
        .iter()
        .map(|path| family(path))
        .collect();
    assert!(
        installed.keys().eq(live.keys()) && displaced == [live],
        "the restore left no two whole families beside its marker: \
         {installed:?} in the root, {displaced:?} in recovery directories"
    );
    assert_eq!(error, KernelError::InvalidRestore);
    assert_eq!(
        insert_domain_result(&store, 2).unwrap_err(),
        KernelError::InvalidRestore
    );
    drop(store);
    fs::remove_dir(&marker).unwrap();
    fs::rename(&aside, &marker).unwrap();

    let reopened = KernelStore::open(root.path()).unwrap();
    assert_eq!(reopened.facts(1).unwrap().commit_seq, 2);
    digest(root.path(), Profile::SameRoot).assert_same(&live_oracle, "the earlier records");
    assert_eq!(reopened.read_artifact(&held).unwrap(), b"shared payload");
    assert!(!marker.exists());
    assert_eq!(recovery_directories(root.path()), Vec::<PathBuf>::new());
}

/// A restore in a process of its own, under `strace`, which records the restore's calls and fails one of them where
/// a test names it, with no seam of the store: the sync of the root behind the marker's unlink, or the unlink with the
/// marker left standing as a regular file. The process is then killed with its handle open, and the open behind it
/// decides by the marker.
///
/// The tests need `strace` 4.16 or later on the `PATH`, with leave to trace a child of its own; where it is missing
/// they fail and say so.
#[cfg(target_os = "linux")]
mod in_a_process_that_ends {
    use std::os::unix::process::ExitStatusExt as _;
    use std::process::{Command, Output};

    use super::canonical_state::CanonicalDigest;
    use super::*;

    const ROOT_ENV: &str = "EIDNARA_TEST_KERNEL_RESTORE_ROOT";
    const BACKUP_ENV: &str = "EIDNARA_TEST_KERNEL_RESTORE_BACKUP";
    const CHILD_ROLE: &str = "in_a_process_that_ends::a_process_restores_a_backup_and_ends";
    const MARKER_UNLINK: &str = "\"kernel.sqlite.restore\", 0)";
    const FAMILY: [&str; 3] = ["kernel.sqlite", "kernel.sqlite-shm", "kernel.sqlite-wal"];

    /// The child role. It kills itself where the restore answered `InvalidRestore` and a commit behind it was
    /// refused, and ends with status 0 where the restore succeeded. Neither end closes the handle.
    #[test]
    #[ignore = "child role; the parent tests launch it"]
    fn a_process_restores_a_backup_and_ends() {
        let root = PathBuf::from(std::env::var_os(ROOT_ENV).expect("the store's root"));
        let backup = PathBuf::from(std::env::var_os(BACKUP_ENV).expect("the backup"));
        let store = KernelStore::open(&root).expect("the open");
        if let Err(error) = store.restore(&backup) {
            assert_eq!(error, KernelError::InvalidRestore);
            assert_eq!(
                insert_domain_result(&store, 3).unwrap_err(),
                KernelError::InvalidRestore
            );
            let this = rustix::process::getpid();
            rustix::process::kill_process(this, rustix::process::Signal::KILL).expect("the kill");
        }
        std::process::exit(0);
    }

    /// A store with a backup between its two commits, closed.
    struct Closed {
        root: tempfile::TempDir,
        _destination: tempfile::TempDir,
        backup: PathBuf,
        at_backup: CanonicalDigest,
        live: CanonicalDigest,
        main_file: u64,
    }

    /// What `strace` held of a child: how it ended, the calls of the thread that unlinked the marker, in order, with
    /// the place of that unlink among them, and how many calls of all threads `strace` failed.
    struct Restored {
        output: Output,
        calls: Vec<String>,
        marker_unlink: usize,
        injected: usize,
    }

    impl Closed {
        fn new() -> Self {
            let root = private_dir();
            let destination = private_dir();
            let store = KernelStore::open(root.path()).unwrap();
            insert_domain(&store, 1, Sensitivity::Normal);
            let backup = store.backup(request(destination.path())).unwrap();
            let at_backup = digest(root.path(), Profile::SameRoot);
            insert_domain(&store, 2, Sensitivity::Normal);
            let live = digest(root.path(), Profile::SameRoot);
            drop(store);
            let main_file = family(root.path())["kernel.sqlite"].0;
            Self {
                root,
                _destination: destination,
                backup: backup.destination_path,
                at_backup,
                live,
                main_file,
            }
        }

        /// Runs the child role on this store under `strace`. `inject` is the call to fail, as `inject=` takes it.
        fn restore_in_a_process(&self, inject: Option<&str>) -> Restored {
            let traces = private_dir();
            let mut strace = Command::new("strace");
            strace
                .args("-f -ff -y -a 1 -qq -e signal=none -o".split(' '))
                .arg(traces.path().join("calls"))
                .args([
                    "-e",
                    "trace=fsync,fdatasync,syncfs,unlinkat,renameat,renameat2,mkdirat",
                ]);
            if let Some(inject) = inject {
                strace.args(["-e", &format!("inject={inject}")]);
            }
            let output = strace
                .arg(std::env::current_exe().expect("this binary"))
                .args(["--ignored", "--exact", CHILD_ROLE])
                .env(ROOT_ENV, self.root.path())
                .env(BACKUP_ENV, &self.backup)
                .output()
                .expect("the test needs `strace` on the PATH");
            let threads: Vec<Vec<String>> = destination_entries(traces.path())
                .iter()
                .map(|path| fs::read_to_string(path).unwrap())
                .map(|trace| trace.lines().map(str::to_owned).collect())
                .collect();
            let injected = threads
                .iter()
                .flatten()
                .filter(|call| call.ends_with("(INJECTED)"))
                .count();
            let is_marker_unlink =
                |call: &String| call.starts_with("unlinkat(") && call.contains(MARKER_UNLINK);
            let calls = threads
                .into_iter()
                .find(|calls| calls.iter().any(is_marker_unlink))
                .unwrap_or_else(|| {
                    panic!(
                        "the child under `strace`, which needs leave to trace a child of its own, unlinked \
                         no marker: {output:?}"
                    )
                });
            let marker_unlink = calls.iter().position(is_marker_unlink).unwrap();
            Restored {
                output,
                calls,
                marker_unlink,
                injected,
            }
        }

        /// Both families as a restore leaves them that removed and moved none behind its marker's removal: the
        /// installed one in the root, beside the marker where `marker` says so, and the earlier one, by the inode
        /// of its main file, in one recovery directory.
        fn assert_both_families_stand(&self, marker: bool) {
            let installed = family(self.root.path());
            let displaced: Vec<_> = recovery_directories(self.root.path())
                .iter()
                .map(|path| family(path))
                .collect();
            let in_the_root = FAMILY
                .into_iter()
                .chain(marker.then_some("kernel.sqlite.restore"));
            assert!(
                installed.keys().map(String::as_str).eq(in_the_root)
                    && installed["kernel.sqlite"].0 != self.main_file
                    && displaced.len() == 1
                    && displaced[0].keys().map(String::as_str).eq(FAMILY)
                    && displaced[0]["kernel.sqlite"].0 == self.main_file,
                "the restore removed or moved a family behind its failed marker removal: {installed:?} in the \
                 root, {displaced:?} in recovery directories; the earlier main file is {}",
                self.main_file
            );
        }

        /// The open behind the child: its commit tip and the store's digest, with no marker and no recovery
        /// directory left.
        fn assert_the_open_serves(&self, tip: i64, records: &CanonicalDigest, context: &str) {
            let reopened = KernelStore::open(self.root.path()).unwrap();
            assert_eq!(reopened.facts(1).unwrap().commit_seq, tip);
            digest(self.root.path(), Profile::SameRoot).assert_same(records, context);
            assert!(!self.root.path().join("kernel.sqlite.restore").exists());
            assert_eq!(
                recovery_directories(self.root.path()),
                Vec::<PathBuf>::new()
            );
        }
    }

    impl Restored {
        /// The restoring thread's calls through the entries a restore holds, from the making of its recovery
        /// directory on, each as the call's name and its entry: the root by the descriptor that unlinks the marker
        /// or by another one, the recovery directory, or the marker's file ahead of its rename.
        fn calls_through_the_restores_entries(&self) -> Vec<String> {
            let path = |held: &str| Some(PathBuf::from(held.split_once('<')?.1));
            let root = through(&self.calls[self.marker_unlink]).expect("the marker's unlink");
            let made = self
                .calls
                .iter()
                .rposition(|call| call.starts_with("mkdirat(") && call.contains("\".dir-"))
                .expect("the making of the recovery directory");
            let named = |call: &String| {
                let held = through(call)?;
                let entry = path(held)?;
                let entry = entry.file_name()?.to_str()?;
                let place = if held == root {
                    "root"
                } else if path(held) == path(root) {
                    "root (another descriptor)"
                } else if entry.starts_with(".dir-") || entry.starts_with("kernel.sqlite.restore-")
                {
                    "recovery"
                } else if entry.starts_with("kernel.sqlite.restore.") {
                    "marker"
                } else {
                    return None;
                };
                let name = call.split_once('(')?.0.trim_end_matches('2');
                Some(format!("{name} {place}"))
            };
            self.calls[made..].iter().filter_map(named).collect()
        }

        /// Whether the marker's unlink landed and the thread's next call is a sync through the same descriptor,
        /// the restore's of the store's root.
        fn syncs_the_root_behind_the_unlink(&self) -> bool {
            let unlink = &self.calls[self.marker_unlink];
            unlink.ends_with(" = 0")
                && self.calls.get(self.marker_unlink + 1).is_some_and(|sync| {
                    sync.starts_with("fsync(")
                        && through(sync).is_some_and(|held| Some(held) == through(unlink))
                })
        }
    }

    /// The descriptor a traced call goes through, as `strace -y` prints it with its path: `26</the/root` of
    /// `fsync(26</the/root>) = 0`.
    fn through(call: &str) -> Option<&str> {
        Some(call.split_once('(')?.1.split_once('>')?.0)
    }

    /// Which of the restoring thread's calls of the kind `call` removes the marker, counted from its first: the
    /// unlink for `unlinkat`, and for `fsync` the sync of the root right behind it. `strace` fails a call by that
    /// count. Read from a restore with no fault on a store made the same way, which the open behind it shows whole.
    fn marker_removal_is_the_nth(call: &str) -> usize {
        assert!(matches!(call, "fsync" | "unlinkat"), "{call}");
        let store = Closed::new();
        let restored = store.restore_in_a_process(None);
        assert!(
            restored.output.status.success()
                && restored.injected == 0
                && restored.syncs_the_root_behind_the_unlink(),
            "a restore with no fault unlinks its marker and then syncs the root: {:?}\n{}",
            restored.output,
            restored.calls.join("\n")
        );
        store.assert_the_open_serves(1, &store.at_backup, "the backup's records");
        let last = restored.marker_unlink + usize::from(call == "fsync");
        restored.calls[..=last]
            .iter()
            .filter(|made| made.starts_with(&format!("{call}(")))
            .count()
    }

    /// RM3 of ticket #1722. The lines are the recovery directory made, the marker published, the family displaced,
    /// the backup installed and opened, its commit record published, the marker removed and the recovery directory
    /// removed. The restore makes 27 of these calls, 9 of them syncs of a directory, as it made them at `cef176b56`,
    /// ahead of that ticket's change; the two by another descriptor are SQLite's, which syncs the root where it
    /// makes a journal and a write-ahead log for the installed file. Rejects a restore that syncs a directory once
    /// more or once less, or removes its marker at another place among these calls.
    #[test]
    fn a_restore_with_no_fault_makes_the_calls_through_its_directories_that_it_made() {
        let store = Closed::new();
        let restored = store.restore_in_a_process(None);
        assert!(restored.output.status.success(), "{:?}", restored.output);
        assert_eq!(
            restored.calls_through_the_restores_entries().join(", "),
            "mkdirat root, fsync recovery, renameat root, fsync root, \
             fsync marker, renameat root, fsync root, \
             renameat root, renameat root, renameat root, renameat root, fsync recovery, fsync root, \
             renameat root, fsync root, fsync root (another descriptor), fsync root (another descriptor), \
             unlinkat root, renameat root, unlinkat root, fsync root, \
             unlinkat root, fsync root, \
             unlinkat recovery, unlinkat recovery, unlinkat recovery, unlinkat recovery, unlinkat root, fsync root",
            "{}",
            restored.calls.join("\n")
        );
    }

    /// The ticket's fault with no seam: the marker's unlink lands and the sync of the root behind it answers `EIO`.
    /// Rejects a removal that drops its sync's error, which the seam's own error hides.
    #[test]
    fn a_restore_whose_marker_sync_fails_and_whose_process_is_then_killed_is_served_as_the_backup()
    {
        let nth = marker_removal_is_the_nth("fsync");
        let store = Closed::new();
        let restored = store.restore_in_a_process(Some(&format!("fsync:error=EIO:when={nth}")));
        assert!(
            restored.injected == 1
                && restored.syncs_the_root_behind_the_unlink()
                && restored.calls[restored.marker_unlink + 1].ends_with("(INJECTED)"),
            "the fault fell elsewhere than on the sync of the root behind the marker's unlink:\n{}",
            restored.calls.join("\n")
        );
        assert_eq!(
            restored.output.status.signal(),
            Some(9),
            "the restore answered no `InvalidRestore`, or its handle took a commit: {:?}",
            restored.output
        );
        store.assert_both_families_stand(false);
        store.assert_the_open_serves(1, &store.at_backup, "the backup's records");
    }

    /// The marker's unlink answers `EIO` and the marker stands, a regular file as the restore wrote it. Rejects a
    /// restore that rolls back or leaves its handle usable where it finds that file, which the directory that the
    /// test above this module puts in the marker's place hides.
    #[test]
    fn a_restore_whose_marker_unlink_fails_and_whose_process_is_then_killed_is_rolled_back() {
        let nth = marker_removal_is_the_nth("unlinkat");
        let store = Closed::new();
        let restored = store.restore_in_a_process(Some(&format!("unlinkat:error=EIO:when={nth}")));
        assert!(
            restored.injected == 1
                && restored.calls[restored.marker_unlink].ends_with("(INJECTED)"),
            "the fault fell elsewhere than on the marker's unlink:\n{}",
            restored.calls.join("\n")
        );
        assert_eq!(
            restored.output.status.signal(),
            Some(9),
            "the restore answered no `InvalidRestore`, or its handle took a commit: {:?}",
            restored.output
        );
        store.assert_both_families_stand(true);
        store.assert_the_open_serves(2, &store.live, "the earlier records");
    }
}

/// Outside seat h491, for the prototype of a restore that keeps the numbers: over generated runs of commits, backups
/// and restores of any earlier backup, no commit number is given twice, the restore's own commit is the tip, and
/// `ConsumerTipSnapshot::holds` says of each number what a model of the histories says: the numbers of the backup that
/// was installed, the restore's commit, and the commits behind it. The model is kept by the test and reads nothing of
/// the store but the numbers that its commits and its tip return. It rejects a restore that takes a number back, and a
/// `holds` that forgets an earlier restore's stretch behind a later one or counts a later one's against a backup that
/// was taken ahead of it.
#[test]
fn a_commit_number_stands_for_one_commit_in_every_history_of_the_store() {
    let budget = kernel::applicability::EvalBudget::unbounded();
    let (mut commits, mut restores) = (0, 0);
    for seed in 1..=12_u64 {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        let mut state = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        // The numbers of the present history, every number that any history was given, and each backup with the
        // numbers of the history that it holds.
        let mut present = BTreeSet::new();
        let mut given = BTreeSet::new();
        let mut taken: Vec<(tempfile::TempDir, PathBuf, BTreeSet<i64>)> = Vec::new();
        for step in 0..24 {
            match next() % 4 {
                0 | 1 => {
                    let key = format!("history-{seed}-{step}");
                    let receipt = store.commit(intent(&key), |_| Ok(String::new())).unwrap();
                    let number = receipt.commit_seq;
                    assert!(
                        given.insert(number),
                        "seed {seed}, step {step}: {number} twice"
                    );
                    present.insert(number);
                    commits += 1;
                }
                2 => {
                    let directory = private_dir();
                    let manifest = store.backup(request(directory.path())).unwrap();
                    taken.push((directory, manifest.destination_path, present.clone()));
                }
                _ if taken.is_empty() => {}
                _ => {
                    let chosen = usize::try_from(next() % taken.len() as u64).unwrap();
                    let (_, backup, numbers) = &taken[chosen];
                    store.restore(backup).unwrap();
                    present = numbers.clone();
                    let number = store.tip().unwrap();
                    assert!(
                        given.insert(number),
                        "seed {seed}, step {step}: {number} twice"
                    );
                    present.insert(number);
                    restores += 1;
                }
            }
            let tip = store.capture_consumer_tip_within_budget(&budget, "history");
            let tip = tip.unwrap();
            let most = given.last().copied().unwrap_or(0);
            assert_eq!(tip.target.through_commit, most, "seed {seed}, step {step}");
            for number in 1..=most + 2 {
                let held = present.contains(&number);
                assert_eq!(
                    tip.holds(number),
                    held,
                    "seed {seed}, step {step}: {number}"
                );
            }
        }
    }
    eprintln!("h491n | 12 seeds of 24 steps: {commits} commits, {restores} restores");
    assert!(
        commits > 100 && restores > 30,
        "{commits} commits, {restores} restores"
    );
}
