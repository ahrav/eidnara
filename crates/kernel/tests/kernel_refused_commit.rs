#![cfg(unix)]
//! A commit refused at a failed log sync or a failed log write, at the store. The storage crate's
//! test file layer fails the log's sync and keeps the written frames, or fails the write. A dropped `KernelStore` closes its writer ahead of
//! its read-only readers; while one of them has read the database, that close and the last one
//! neither checkpoint nor remove the log, and the next open recovers from the same bytes.
//! `settle_refusal` states what a reopen can still recover.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use kernel::commit_refusal::{CommitTransition, RefusedCommits, StorageRefusal};
use kernel::{
    ArtifactErrorKind, ArtifactHandle, ArtifactIngestHook, ArtifactIngestRequest,
    ArtifactStorageStep, CommitIntent, CommitReceipt, DomainSpec, Envelope, KernelError,
    KernelStore, ProviderEgress, Sensitivity,
};
use rusqlite::{Connection, OpenFlags};
use storage::log_sync_fault::{
    LogSyncFault, fail_log_syncs, fail_log_writes, install_log_sync_faults,
};

#[path = "support/canonical_state.rs"]
mod canonical_state;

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
/// directory.
fn refused_commits_are_absent_after_a_reopen(commits: &[(&str, i64)]) {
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
    assert!(store.refused_commits().is_some());
    drop(store);
    assert!(
        files.log_bytes() == log,
        "the log the reopen recovers from is whole"
    );
    assert_eq!(files.records_and_fence(), (records, fence));
    assert!(files.log_bytes() == log, "the read leaves the log whole");

    let store = KernelStore::open(root).unwrap();
    assert_eq!(
        store.refused_commits(),
        None,
        "the state ends with its store"
    );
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

        drop(store);
        let store = KernelStore::open(root).unwrap();
        assert_eq!(store.tip().unwrap(), tip + 1, "{count}");
        assert_eq!(files.records_and_fence().0, records + 1, "{count}");
        let again = insert_domain(&store, B.0, B.1).unwrap();
        assert!(again.replayed, "{count}: the resent commit replays");
    }
}

/// Gives `store` an observer that keeps each transition it is told of, with whether the call was sound: the store was
/// not latched, and a reader on another thread read the state the transition leaves, `Some` of the run at a refusal and
/// `None` at the commit that lands. An observer told under the state's lock, or ahead of the state's change, is kept as
/// unsound. The store catches a panic of its observer, so this one asserts nothing and its caller reads what it kept.
fn observed(store: &Arc<KernelStore>) -> Arc<Mutex<Vec<(CommitTransition, bool)>>> {
    let transitions = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&transitions);
    let reader = Arc::downgrade(store);
    store.observe_refused_commits(move |transition, latched| {
        let store = reader.upgrade().expect("the store stands");
        let (sender, read) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let standing = store.refused_commits();
            // Ahead of the answer, so that the store closes on the test's thread.
            drop(store);
            sender.send(standing)
        });
        // A wait of the test's own: a reader held by the state's lock would never answer.
        let standing = read.recv_timeout(std::time::Duration::from_secs(10));
        let left = match transition {
            CommitTransition::Refused(run) => Some(run),
            CommitTransition::Landed(_) => None,
        };
        let sound = !latched && standing == Ok(left);
        seen.lock().unwrap().push((transition, sound));
    });
    transitions
}

/// CS1 and the observer's half of CS3. A commit refused at the log's sync reads `IoError` and one refused at the log's
/// write `NoSpace`, each as the last cause of one run of refusals, with the run's count and its first time. Within
/// the run a read, a replayed receipt, a commit refused as a conflict and an outbox write, refused or landed, leave
/// the state as it is, as the second refusal's settling write does, which lands; the first commit that lands clears it. The observer is told once at each end of the run. A
/// state set by a refused outbox write, cleared by a replay or left standing behind a landed commit fails here. A second run on
/// the same store counts and times from its own first refusal; one that carries the first run's count or time on fails here.
#[test]
fn a_run_of_commits_refused_for_storage_stands_from_the_first_until_one_lands() {
    install_faults();
    type Fail = fn(&Path, usize) -> LogSyncFault;
    let sync: (Fail, _) = (fail_log_syncs, StorageRefusal::IoError);
    let write: (Fail, _) = (fail_log_writes, StorageRefusal::NoSpace);
    for [(fail_first, first_cause), (fail_second, second_cause)] in [[sync, write], [write, sync]] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let store = Arc::new(KernelStore::open(root).unwrap());
        let transitions = observed(&store);
        let told = || std::mem::take(&mut *transitions.lock().unwrap());
        insert_domain(&store, "a", 1).unwrap();
        let tip = store.tip().unwrap();
        // The outbox's own transactions: not an intent commit's.
        let publish = |through| store.mark_outbox_published_through(through, 1);
        {
            let fault = fail_first(root, usize::MAX);
            assert!(publish(1).is_err() && fault.failed() > 0);
        }
        assert_eq!(
            store.refused_commits(),
            None,
            "no intent commit was refused"
        );

        let files = Files::of(&store);
        let log = files.log_bytes();
        let fault = fail_first(root, usize::MAX);
        let refused = insert_domain(&store, B.0, B.1);
        assert_eq!(refused.map(|_| ()), Err(KernelError::Io));
        // The fault's own premise: a full device took no byte of the log, a failed sync left the written frames in it.
        let took_nothing = first_cause == StorageRefusal::NoSpace;
        assert_eq!(files.log_bytes() == log, took_nothing, "{first_cause:?}");
        let run = store.refused_commits().expect("a refused commit");
        assert_eq!((run.cause, run.count), (first_cause, 1));
        let now_ms = || {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
            i64::try_from(now.unwrap().as_millis()).unwrap()
        };
        let age = now_ms() - run.first_at_ms;
        assert!((0..60_000).contains(&age), "first refused {age} ms ago");
        assert_eq!(told(), [(CommitTransition::Refused(run), true)]);

        assert_eq!(store.tip().unwrap(), tip);
        assert!(insert_domain(&store, "a", 1).unwrap().replayed);
        let mut other = intent("a");
        other.request_digest = "c".repeat(64);
        let conflict = store.commit(other, |_| Ok(String::new()));
        assert_eq!(conflict.map(|_| ()), Err(KernelError::Conflict));
        assert!(publish(1).is_err());
        drop(fault);
        publish(1).expect("the outbox writes again");
        assert_eq!(store.refused_commits(), Some(run));

        // The first refusal's time is told from the second's once the millisecond has passed.
        std::thread::sleep(std::time::Duration::from_millis(2));
        // One failure: the settling write lands. An empty batch is one intent commit through the other entry, which
        // artifact ingest, deletion, captures and acceptance take.
        let fault = fail_second(root, 1);
        let batch = |_: &mut Envelope<'_>, _: &[ArtifactHandle]| Ok(String::new());
        let refused = store.ingest_exact_artifacts_with(intent("batch"), Vec::new(), None, batch);
        assert_eq!(refused.map(|_| ()), Err(KernelError::Io));
        drop(fault);
        let run = RefusedCommits {
            cause: second_cause,
            count: 2,
            ..run
        };
        assert_eq!(store.refused_commits(), Some(run));
        assert_eq!(told(), [], "one call at the run's first refusal");

        let resent = insert_domain(&store, B.0, B.1).unwrap();
        assert_eq!((resent.replayed, resent.commit_seq), (false, tip + 1));
        assert_eq!(store.refused_commits(), None);
        assert_eq!(told(), [(CommitTransition::Landed(run), true)]);
        insert_domain(&store, C.0, C.1).unwrap();
        assert_eq!(told(), [], "one call at the first commit that lands");

        // A run behind a landed commit counts and times from its own first refusal, which the sleep tells from the
        // landing and from every refusal of the run before.
        std::thread::sleep(std::time::Duration::from_millis(2));
        let begun = now_ms();
        let fault = fail_second(root, usize::MAX);
        assert!(insert_domain(&store, "d", 4).is_err());
        drop(fault);
        let next = store.refused_commits().expect("a second run");
        assert_eq!((next.cause, next.count), (second_cause, 1));
        assert!(next.first_at_ms >= begun, "{next:?} begun at {begun}");
        assert_eq!(told(), [(CommitTransition::Refused(next), true)]);
    }
}

/// A full device met by a statement ahead of the COMMIT refuses the commit for storage as well: the pages of one large
/// transaction outgrow the writer's cache, so an insert writes some of them to the log. A state read from the COMMIT's
/// error alone fails here.
#[test]
fn a_commit_refused_at_a_statement_ahead_of_its_commit_is_refused_for_storage() {
    install_faults();
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let fault = fail_log_writes(directory.path(), 1);
    let mut met = None;
    let refused = store.commit(intent("large"), |envelope| {
        for index in 0..400 {
            let inserted = envelope.insert_domain(DomainSpec {
                domain_id: format!("domain-{index}"),
                object_id: format!("object-{index}"),
                name: format!("name-{index} {}", "wide ".repeat(4_000)),
                source_kind: "fixture".to_string(),
                source_id: format!("source-{index}"),
                source_revision: index,
                sensitivity: Sensitivity::Normal,
            });
            if let Err(error) = inserted {
                met = Some(error);
                return Err(error);
            }
        }
        Ok(String::new())
    });
    assert_eq!(met, Some(KernelError::Io), "a statement met the fault");
    assert_eq!(refused.map(|_| ()), Err(KernelError::Io));
    assert_eq!(fault.failed(), 1);
    let run = store.refused_commits().expect("a refused commit");
    assert_eq!((run.cause, run.count), (StorageRefusal::NoSpace, 1));
}

struct PanicsAtItsDrop;

impl Drop for PanicsAtItsDrop {
    fn drop(&mut self) {
        panic!("the payload panics at its drop");
    }
}

/// A panic of the observer, here with a payload that panics at its own drop, loses its report alone: the refused commit
/// answers its own error, the resend its own receipt, and the state changes as it does under an observer that returns.
/// A panic that leaves the store is caught here and its payload kept undropped, so it fails this test; the harness
/// would drop the payload, which panics again, and the test would never end.
#[test]
fn a_panic_of_the_observer_changes_no_commits_answer() {
    install_faults();
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let told = Arc::new(Mutex::new(0));
    let count = Arc::clone(&told);
    store.observe_refused_commits(move |_, _| {
        *count.lock().unwrap() += 1;
        std::panic::panic_any(PanicsAtItsDrop);
    });
    let commit = || {
        let sent = || insert_domain(&store, B.0, B.1);
        let answered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(sent));
        let answered = answered.map_err(std::mem::forget);
        answered.expect("the observer's panic stays inside the store")
    };
    let tip = store.tip().unwrap();
    let fault = fail_log_syncs(directory.path(), usize::MAX);
    let refused = commit();
    drop(fault);
    assert_eq!(refused.map(|_| ()), Err(KernelError::Io));
    assert_eq!(store.refused_commits().map(|run| run.count), Some(1));
    assert_eq!(store.tip().unwrap(), tip);
    for replayed in [false, true] {
        let resent = commit().unwrap();
        assert_eq!((resent.replayed, resent.commit_seq), (replayed, tip + 1));
        assert_eq!(store.tip().unwrap(), tip + 1);
        assert_eq!(store.refused_commits(), None);
    }
    assert_eq!(*told.lock().unwrap(), 2, "told at each end of the run");
}

fn artifact(key: &str) -> ArtifactIngestRequest {
    ArtifactIngestRequest {
        intent: intent(key),
        payload: format!("the bytes of {key}").into_bytes(),
        evidence_id: format!("evidence-{key}"),
        object_id: format!("evidence-object-{key}"),
        object_kind: "evidence".to_string(),
        domain_id: "domain-1".to_string(),
        source_kind: "fixture".to_string(),
        source_id: key.to_string(),
        source_revision: 1,
        media_type: "text/plain".to_string(),
        retention_class: "canonical".to_string(),
        retain_until: None,
        asserted_sensitivity: Sensitivity::Normal,
        provider_egress: ProviderEgress::RemoteAllowed,
        provenance: None,
    }
}

/// The evidence rows and the reservations of the store.
fn references_and_reservations(files: &Files) -> (i64, i64) {
    let connection =
        Connection::open_with_flags(&files.database, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
    let sql = "SELECT (SELECT count(*) FROM evidence_meta),
                      (SELECT count(*) FROM artifact_ingestion_reservations)";
    let counts = connection.query_row(sql, [], |row| Ok((row.get(0)?, row.get(1)?)));
    counts.unwrap()
}

/// An artifact ingest whose reservation's commit, or behind it the reference's, fails at the log's sync answers
/// `ReferenceCommit`, which no caller sends again, and one that meets a full device at either, under no file-size
/// limit, answers the retriable `StorageExhausted`. A cure that counts either refused commit as exhausted storage
/// whatever the engine's error fails the first, and one that knows the limit alone fails the second. Behind the fault
/// the same request is stored, and the reservation that a refused cleanup left is gone.
#[test]
fn an_ingest_is_retriable_behind_a_full_device_and_not_behind_a_failed_log_sync() {
    install_faults();
    type Fail = fn(&Path, usize) -> LogSyncFault;
    let sync: (Fail, _, _) = (
        fail_log_syncs,
        ArtifactErrorKind::ReferenceCommit,
        StorageRefusal::IoError,
    );
    let write: (Fail, _, _) = (
        fail_log_writes,
        ArtifactErrorKind::StorageExhausted,
        StorageRefusal::NoSpace,
    );
    for (fail, kind, cause) in [sync, write] {
        for behind_the_reservation in [false, true] {
            let directory = tempfile::tempdir().unwrap();
            let store = KernelStore::open(directory.path()).unwrap();
            insert_domain(&store, "a", 1).unwrap();
            let arm = || Some(fail(directory.path(), usize::MAX));
            let mut fault = if behind_the_reservation { None } else { arm() };
            let refused = store
                .ingest_artifact_with_protocol_hook_for_test(artifact("sent"), None, |at| {
                    if at == ArtifactIngestHook::AfterReservation {
                        fault = arm();
                    }
                })
                .unwrap_err();
            // The reference is an intent commit, and the reservation is none.
            let reference = store.refused_commits().map(|run| run.cause);
            let met = behind_the_reservation.then_some(cause);
            assert_eq!(reference, met, "the commit that met the fault");
            assert!(fault.is_some_and(|fault| fault.failed() > 0));
            assert_eq!(refused.kind(), kind);
            assert!(!store.artifact_ingestion_fail_closed());
            let files = Files::of(&store);
            let left = i64::from(behind_the_reservation);
            assert_eq!(references_and_reservations(&files), (0, left));
            store.ingest_artifact(artifact("sent")).unwrap();
            assert_eq!(references_and_reservations(&files), (1, 0));
        }
    }
}

/// No artifact write lands while a reservation that no ingest holds stands: a full device that refuses its removal
/// alone, ahead of the next ingest, refuses that ingest as well, which is stored when it is sent again. A store that
/// writes on past the refused removal stores the ingest beside the reservation.
#[test]
fn an_ingest_ahead_of_which_an_owed_removal_is_refused_writes_nothing() {
    install_faults();
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    insert_domain(&store, "a", 1).unwrap();
    let files = Files::of(&store);
    let full = rustix::io::Errno::NOSPC.raw_os_error();
    for errno in [Some(full), None] {
        for step in [
            ArtifactStorageStep::PublishSync,
            ArtifactStorageStep::CleanupCommit,
        ] {
            store.on_storage_step_for_test(step, move || errno);
        }
        if errno.is_some() {
            store.ingest_artifact(artifact("left")).unwrap_err();
        }
    }
    assert_eq!(references_and_reservations(&files), (0, 1));
    let fault = fail_log_writes(directory.path(), 1);
    let refused = store.ingest_artifact(artifact("next")).unwrap_err();
    assert_eq!(fault.failed(), 1);
    assert_eq!(refused.kind(), ArtifactErrorKind::StorageExhausted);
    assert_eq!(references_and_reservations(&files), (0, 1));
    store.ingest_artifact(artifact("next")).unwrap();
    assert_eq!(references_and_reservations(&files), (1, 0));
}
