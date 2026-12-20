#![cfg(unix)]

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use kernel::{CommitIntent, CommitReceipt, DomainSpec, KernelError, KernelStore, Sensitivity};
use rusqlite::{Connection, OpenFlags};
use storage::log_sync_fault::{fail_log_syncs, install_log_sync_faults};

#[path = "support/canonical_state.rs"]
mod canonical_state;

use canonical_state::{Profile, digest};

fn install_faults() {
    // SAFETY: this test binary registers no VFS and frees none, so SQLite's own VFSes stand
    // under the built-in names for the life of each test process.
    unsafe { install_log_sync_faults() }
}

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "refused-commit".to_string(),
        operation_key: key.to_string(),
        request_digest: "b".repeat(64),
        actor: "test".to_string(),
        cause: "refused-commit".to_string(),
    }
}

fn insert_domain(store: &KernelStore, key: &str, index: i64) -> Result<CommitReceipt, KernelError> {
    store.commit(intent(key), |envelope| {
        envelope.insert_domain(DomainSpec {
            domain_id: format!("domain-{index}"),
            object_id: format!("object-{index}"),
            name: format!("name-{index}"),
            source_kind: "fixture".to_string(),
            source_id: format!("source-{index}"),
            source_revision: index,
            sensitivity: Sensitivity::Normal,
        })?;
        Ok(String::new())
    })
}

struct Files {
    database: PathBuf,
    log: PathBuf,
}

impl Files {
    fn of(store: &KernelStore) -> Self {
        let database = store.db_path_for_test().to_path_buf();
        let mut log = OsString::from(&database);
        log.push("-wal");
        Files {
            database,
            log: log.into(),
        }
    }

    fn log_bytes(&self) -> Vec<u8> {
        std::fs::read(&self.log).unwrap()
    }

    /// The commit record count and the writer fence a read-only connection sees: behind the log's
    /// index while the store is open, and recovered from the retained WAL once the store closes.
    fn records_and_fence(&self) -> (i64, i64) {
        let connection =
            Connection::open_with_flags(&self.database, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        let records = connection
            .query_row("SELECT count(*) FROM commit_log", [], |row| row.get(0))
            .unwrap();
        let fence = connection
            .query_row(
                "SELECT writer_epoch FROM writer_fence WHERE id=0",
                [],
                |row| row.get(0),
            )
            .unwrap();
        (records, fence)
    }
}

fn refuse_b(store: &KernelStore, root: &Path, files: &Files, count: usize) -> usize {
    let log_before = files.log_bytes();
    assert!(!log_before.is_empty(), "A stands in the log before B");
    let fault = fail_log_syncs(root, count);
    let refused = insert_domain(store, "b", 2);
    assert!(matches!(refused, Err(KernelError::Io)), "{refused:?}");
    let log = files.log_bytes();
    assert!(
        log.len() > log_before.len() && log.starts_with(&log_before),
        "the refused frames follow the log's last commit"
    );
    fault.failed()
}

/// When both syncs fail, the store reopened from the retained log before the next commit matches
/// the pre-refusal tip, commit record count, and canonical digest.
#[test]
fn a_commit_refused_while_every_log_sync_fails_is_absent_after_a_reopen() {
    install_faults();
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let store = KernelStore::open(root).unwrap();
    let files = Files::of(&store);
    insert_domain(&store, "a", 1).unwrap();
    let tip = store.tip().unwrap();
    let before = digest(root, Profile::SameRoot);
    let (records, fence) = files.records_and_fence();

    let failed = refuse_b(&store, root, &files, usize::MAX);
    let log = files.log_bytes();
    drop(store);
    assert!(
        files.log_bytes() == log,
        "the log the reopen recovers from is whole"
    );
    assert_eq!(files.records_and_fence(), (records, fence));
    assert!(files.log_bytes() == log, "the read leaves the log whole");

    let store = KernelStore::open(root).unwrap();
    assert_eq!(store.tip().unwrap(), tip, "the refused commit is absent");
    digest(root, Profile::SameRoot).assert_same(&before, "the store reopened after the refusal");
    assert_eq!(files.records_and_fence().0, records);
    assert_eq!(
        failed, 2,
        "the refused commit's sync and the settling write's sync both failed"
    );
    let resent = insert_domain(&store, "b", 2).unwrap();
    assert!(!resent.replayed, "the resend is no replay");
    assert_eq!(resent.commit_seq, tip + 1);
    assert_eq!(files.records_and_fence().0, records + 1);
}

/// A resend to the store that refused the commit is a new commit at the next sequence, with the
/// settling write synced (one failed sync) or unsynced (every sync of the refused call failed).
/// After reopening, the store has one additional commit record and treats the next resend as a
/// replay.
#[test]
fn a_commit_refused_at_a_failed_log_sync_is_a_new_commit_when_sent_again_to_the_same_store() {
    install_faults();
    for count in [1, usize::MAX] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let store = KernelStore::open(root).unwrap();
        let files = Files::of(&store);
        insert_domain(&store, "a", 1).unwrap();
        let tip = store.tip().unwrap();
        let (records, fence) = files.records_and_fence();

        assert_eq!(
            refuse_b(&store, root, &files, count),
            count.min(2),
            "{count}"
        );
        assert_eq!(
            store.tip().unwrap(),
            tip,
            "{count}: the refused commit is unseen"
        );
        assert_eq!(files.records_and_fence(), (records, fence), "{count}");
        let resent = insert_domain(&store, "b", 2).unwrap();
        assert!(!resent.replayed, "{count}: the resend is no replay");
        assert_eq!(resent.commit_seq, tip + 1, "{count}");

        drop(store);
        let store = KernelStore::open(root).unwrap();
        assert_eq!(store.tip().unwrap(), tip + 1, "{count}");
        assert_eq!(files.records_and_fence().0, records + 1, "{count}");
        let again = insert_domain(&store, "b", 2).unwrap();
        assert!(again.replayed, "{count}: the resent commit replays");
    }
}
