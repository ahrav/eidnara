#![cfg(unix)]
//! A commit the store refused because the sync of its log failed is absent once the store is
//! opened again, and the same intent committed again is a first write.
//!
//! The fault is the storage crate's test-only file layer, and the store ends by a drop in this
//! process: the writer closes first and the last reader to close is read-only, so the log stays
//! and the reopen recovers from it; each test checks that the log is still whole before it opens
//! the store again. Nothing here shows what a device holds of an unsynced log after power loss, or
//! once a cache drops a page whose write-back failed.

use std::path::Path;

use kernel::{CommitIntent, CommitReceipt, DomainSpec, KernelError, KernelStore, Sensitivity};
use rusqlite::{Connection, OpenFlags};
use storage::log_sync_fault::{fail_log_syncs, install_log_sync_faults};

#[path = "support/canonical_state.rs"]
mod canonical_state;

use canonical_state::{Profile, digest};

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

/// The length of the store's log, which a close that checkpointed it would cut or remove.
fn log_length(root: &Path) -> u64 {
    std::fs::metadata(root.join("kernel.sqlite-wal"))
        .unwrap()
        .len()
}

fn commit_records(root: &Path) -> i64 {
    Connection::open_with_flags(root.join("kernel.sqlite"), OpenFlags::SQLITE_OPEN_READ_ONLY)
        .unwrap()
        .query_row("SELECT count(*) FROM commit_log", [], |row| row.get(0))
        .unwrap()
}

/// The fault stays armed through the whole refused call, so the settling write's own sync fails
/// too; its frame alone, written at the refused commit's first position, keeps a reopen from the
/// refused frames. A settling write that needed its sync, or that changed a stored row, fails here.
#[test]
fn a_commit_refused_while_every_log_sync_fails_is_absent_after_a_reopen() {
    install_log_sync_faults();
    let directory = tempfile::tempdir().unwrap();
    let root = directory.path();
    let store = KernelStore::open(root).unwrap();
    insert_domain(&store, "a", 1).unwrap();
    let tip = store.tip().unwrap();
    let before = digest(root, Profile::SameRoot);
    let records = commit_records(root);

    let fault = fail_log_syncs(root, usize::MAX);
    assert!(matches!(
        insert_domain(&store, "b", 2),
        Err(KernelError::Io)
    ));
    let failed = fault.failed();
    let log = log_length(root);
    drop(fault);
    drop(store);
    assert_eq!(
        log_length(root),
        log,
        "the log the reopen recovers from is whole"
    );

    let store = KernelStore::open(root).unwrap();
    assert_eq!(store.tip().unwrap(), tip, "the refused commit is absent");
    assert_eq!(digest(root, Profile::SameRoot), before);
    assert_eq!(commit_records(root), records);
    assert_eq!(
        failed, 2,
        "the refused commit's sync and the settling write's sync both failed"
    );
    let resent = insert_domain(&store, "b", 2).unwrap();
    assert!(!resent.replayed, "the resend is no replay");
    assert_eq!(resent.commit_seq, tip + 1);
    assert_eq!(commit_records(root), records + 1);
}
