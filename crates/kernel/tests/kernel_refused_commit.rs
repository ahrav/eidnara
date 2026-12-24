#![cfg(unix)]
//! A commit refused at a failed log sync, at the store. The storage crate's test file layer fails
//! the log's sync and keeps the written frames. A store closed while another opener reads neither
//! checkpoints nor removes the log, and the next open recovers from the same bytes.
//! `settle_refusal` states what a reopen can still recover.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use kernel::{CommitIntent, CommitReceipt, DomainSpec, KernelError, KernelStore, Sensitivity};
use rusqlite::{Connection, OpenFlags};
use storage::log_sync_fault::{fail_log_syncs, install_log_sync_faults};

#[path = "support/canonical_state.rs"]
mod canonical_state;
#[path = "support/retained_log.rs"]
mod retained_log;

use canonical_state::{Profile, digest};

fn install_faults() {
    // SAFETY: this test binary registers, unregisters and frees no VFS, so SQLite's own VFSes
    // stand under the built-in names for the life of each test process.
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
        connection
            .query_row(
                "SELECT (SELECT count(*) FROM commit_log), writer_epoch FROM writer_fence WHERE id=0",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap()
    }
}

const B: (&str, i64) = ("b", 2);
const C: (&str, i64) = ("c", 3);

fn refuse(
    store: &KernelStore,
    root: &Path,
    files: &Files,
    commits: &[(&str, i64)],
    count: usize,
) -> usize {
    let log_before = files.log_bytes();
    assert!(!log_before.is_empty(), "A stands in the log before B");
    let fault = fail_log_syncs(root, count);
    for &(key, index) in commits {
        let refused = insert_domain(store, key, index);
        assert!(
            matches!(refused, Err(KernelError::Io)),
            "{key}: {refused:?}"
        );
    }
    let log = files.log_bytes();
    assert!(
        log.len() > log_before.len() && log.starts_with(&log_before),
        "the refused frames follow the log's last commit"
    );
    fault.failed()
}

/// When every sync fails, the store reopened from the retained log before the next commit matches
/// the pre-refusal tip, commit record count, and canonical digest, and each refused commit sent
/// again is a first write at the next sequence. A is committed under a fault armed for another
/// directory. The same holds behind the close of a store alone, which moves the log's commits into
/// the store's file and leaves the refused frames behind.
fn refused_commits_are_absent_after_a_reopen(commits: &[(&str, i64)]) {
    for retained in [true, false] {
        refused_commits_are_absent_behind_a_close(commits, retained);
    }
}

fn refused_commits_are_absent_behind_a_close(commits: &[(&str, i64)], retained: bool) {
    install_faults();
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let store = KernelStore::open(root).unwrap();
    let files = Files::of(&store);
    let elsewhere = tempfile::tempdir().unwrap();
    let other = fail_log_syncs(elsewhere.path(), usize::MAX);
    insert_domain(&store, "a", 1).expect("a fault armed for another directory fails no sync here");
    drop(other);
    let tip = store.tip().unwrap();
    let before = digest(root, Profile::SameRoot);
    let (records, fence) = files.records_and_fence();

    let failed = refuse(&store, root, &files, commits, usize::MAX);
    let log = files.log_bytes();
    if retained {
        let reader = retained_log::reader_across_a_close(&files.database);
        drop(store);
        drop(reader);
        assert!(
            files.log_bytes() == log,
            "the log the reopen recovers from is whole"
        );
        assert_eq!(files.records_and_fence(), (records, fence));
        assert!(files.log_bytes() == log, "the read leaves the log whole");
    } else {
        drop(store);
        assert!(!files.log.exists(), "the close leaves no log");
    }

    let store = KernelStore::open(root).unwrap();
    assert_eq!(store.tip().unwrap(), tip, "each refused commit is absent");
    digest(root, Profile::SameRoot).assert_same(&before, "the store reopened after the refusal");
    assert_eq!(files.records_and_fence().0, records);
    assert_eq!(
        failed,
        2 * commits.len(),
        "each refused commit's sync and its settling write's sync failed"
    );
    for (commit_seq, &(key, index)) in (tip + 1..).zip(commits) {
        let resent = insert_domain(&store, key, index).unwrap();
        assert!(!resent.replayed, "{key}: the resend is no replay");
        assert_eq!(resent.commit_seq, commit_seq, "{key}");
    }
    assert_eq!(
        files.records_and_fence().0,
        records + i64::try_from(commits.len()).unwrap()
    );
}

/// B's sync and its settling write's sync both fail.
#[test]
fn a_commit_refused_while_every_log_sync_fails_is_absent_after_a_reopen() {
    refused_commits_are_absent_after_a_reopen(&[B]);
}

/// A second commit refused on the same writer is settled as the first was: B and then C are
/// refused under one fault, and neither is recovered.
#[test]
fn two_commits_refused_in_a_row_while_every_log_sync_fails_are_absent_after_a_reopen() {
    refused_commits_are_absent_after_a_reopen(&[B, C]);
}

/// An open makes or raises the record of acknowledged commits behind the sync of its fence's commit. Recovery can read
/// a commit from a log that a killed writer never synced, and a record that reached the disk ahead of that commit would
/// refuse the store behind a power cut that lost it. Here that sync fails, so the open fails and leaves the record as
/// it was: absent, or below the commit.
#[test]
fn an_open_whose_log_sync_fails_leaves_no_record_of_the_commits_it_recovered() {
    install_faults();
    for absent in [true, false] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let store = KernelStore::open(root).unwrap();
        let files = Files::of(&store);
        let record = root.join("acknowledged-commits");
        let below = std::fs::read(&record).unwrap();
        insert_domain(&store, "a", 1).unwrap();
        let reader = retained_log::reader_across_a_close(&files.database);
        drop(store);
        drop(reader);
        assert!(!files.log_bytes().is_empty(), "a log to recover from");
        if absent {
            std::fs::remove_file(&record).unwrap();
        } else {
            std::fs::write(&record, &below).unwrap();
        }

        let fault = fail_log_syncs(root, usize::MAX);
        let opened = KernelStore::open(root).map(drop);
        assert_eq!(opened, Err(KernelError::Io));
        assert!(fault.failed() > 0, "the open met the fault");
        if absent {
            assert!(!record.try_exists().unwrap(), "ahead of the log's sync");
        } else {
            assert_eq!(std::fs::read(&record).unwrap(), below);
        }
        drop(fault);
        assert_eq!(KernelStore::open(root).unwrap().tip().unwrap(), 1);
        assert!(record.exists());
    }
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
            refuse(&store, root, &files, &[B], count),
            count.min(2),
            "{count}"
        );
        assert_eq!(
            store.tip().unwrap(),
            tip,
            "{count}: the refused commit is unseen"
        );
        assert_eq!(files.records_and_fence(), (records, fence), "{count}");
        let resent = insert_domain(&store, B.0, B.1).unwrap();
        assert!(!resent.replayed, "{count}: the resend is no replay");
        assert_eq!(resent.commit_seq, tip + 1, "{count}");

        let reader = retained_log::reader_across_a_close(&files.database);
        drop(store);
        drop(reader);
        assert!(
            !files.log_bytes().is_empty(),
            "{count}: a log to recover from"
        );
        let store = KernelStore::open(root).unwrap();
        assert_eq!(store.tip().unwrap(), tip + 1, "{count}");
        assert_eq!(files.records_and_fence().0, records + 1, "{count}");
        let again = insert_domain(&store, B.0, B.1).unwrap();
        assert!(again.replayed, "{count}: the resent commit replays");
    }
}
