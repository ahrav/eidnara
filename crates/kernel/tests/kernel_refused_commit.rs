#![cfg(unix)]
//! A commit refused at a failed log sync or a failed log write, at the store. The storage crate's
//! test file layer fails the log's sync and keeps the written frames, or fails the write. A store closed while another
//! opener reads neither checkpoints nor removes the log, and the next open recovers from the same bytes.
//! `settle_refusal` states what a reopen can still recover.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use kernel::commit_refusal::{CommitTransition, RefusedCommits, StorageRefusal};
use kernel::{
    ArtifactDeletionFault, ArtifactDeletionIdentity, ArtifactDeletionKind, ArtifactDeletionRequest,
    ArtifactErrorKind, ArtifactHandle, ArtifactIngestHook, ArtifactIngestRequest,
    ArtifactStorageStep, CommitIntent, CommitReceipt, DomainSpec, Envelope, KernelError,
    KernelStore, ProviderEgress, Sensitivity,
};
use rusqlite::{Connection, OpenFlags};
use sha2::{Digest, Sha256};
use storage::log_sync_fault::{
    LogSyncFault, corrupt_log_writes, fail_log_syncs, fail_log_syncs_behind, fail_log_writes,
    install_log_sync_faults,
};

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
    assert!(store.refused_commits().is_some());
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
/// whatever the engine's error fails the first, and one that knows the limit alone fails the second. Behind the
/// reservation three calls meet the fault: the reference's commit, its settling write and the release of the
/// reservation, and an ingest that asks for no release meets two. The bytes of the reference stay behind the failed
/// sync, which a reopen can recover, and go at once on the full device, whose refused write leaves no whole commit.
/// Behind the fault the same request is
/// stored, and the reservation that the refused release left is gone.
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
            let fault = fault.expect("an armed fault");
            let failed = if behind_the_reservation { 3 } else { 1 };
            assert_eq!(fault.failed(), failed, "the calls that met the fault");
            drop(fault);
            assert_eq!(refused.kind(), kind);
            let sent_again = kind == ArtifactErrorKind::StorageExhausted;
            assert_eq!(refused.is_retriable(), sent_again);
            assert!(!store.artifact_ingestion_fail_closed());
            let files = Files::of(&store);
            let left = i64::from(behind_the_reservation);
            assert_eq!(references_and_reservations(&files), (0, left));
            let stays = behind_the_reservation && kind != ArtifactErrorKind::StorageExhausted;
            let kept = payloads(&["sent"][..usize::from(stays)]);
            assert_eq!(objects(directory.path()), kept, "{cause:?}");
            assert_eq!(charged(&store), lengths(&kept), "{cause:?}");
            store.ingest_artifact(artifact("sent")).unwrap();
            assert_eq!(references_and_reservations(&files), (1, 0));
        }
    }
}

/// Refuses each of `steps` of `store` for a full device while an ingest of `artifact(key)` runs, which fails.
fn refuse_an_ingest(store: &KernelStore, key: &str, steps: [ArtifactStorageStep; 2]) {
    let answer_steps = |errno: Option<i32>| {
        for step in steps {
            store.on_storage_step_for_test(step, move || errno);
        }
    };
    answer_steps(Some(rustix::io::Errno::NOSPC.raw_os_error()));
    store.ingest_artifact(artifact(key)).unwrap_err();
    answer_steps(None);
}

/// Leaves a `Live` reservation that no ingest holds, of an artifact that no test names again.
fn leave_an_owed_reservation(store: &KernelStore) {
    let steps = [
        ArtifactStorageStep::PublishSync,
        ArtifactStorageStep::CleanupCommit,
    ];
    refuse_an_ingest(store, "owed", steps);
}

fn deletion(key: &str, kind: ArtifactDeletionKind, of: &ArtifactHandle) -> ArtifactDeletionRequest {
    let purge = kind == ArtifactDeletionKind::Purge;
    ArtifactDeletionRequest {
        intent: intent(key),
        identity: ArtifactDeletionIdentity::Digest(of.digest.clone()),
        kind,
        operator_id: purge.then(|| "operator".to_string()),
        target_locator: purge.then(|| "incident://refused".to_string()),
        reason: purge.then(|| "proof".to_string()),
        deleted_at: 42,
    }
}

/// No new artifact write lands while a reservation that no ingest holds stands: a full device that refuses its removal
/// alone, ahead of an ingest, a batch, a purge, a deletion or the receipt of a deletion that finds nothing, refuses
/// that write as well, which lands when it is sent again. A store that writes on past the refused removal at one of
/// them, or asks for none there, commits it beside the reservation. The refused write leaves no temporary file, which
/// an ingest that keeps its staged payload there does.
#[test]
fn no_new_artifact_write_lands_behind_a_refused_owed_removal() {
    use ArtifactDeletionKind::{Delete, Purge};
    install_faults();
    type Write<'a> =
        &'a dyn Fn(&KernelStore, &ArtifactHandle, &ArtifactHandle) -> Result<(), String>;
    let kind = |refused: kernel::ArtifactError| format!("{:?}", refused.kind());
    let delete = |store: &KernelStore, sent| store.delete_artifact(sent).map(drop).map_err(kind);
    let writes: [(&str, Write<'_>); 5] = [
        ("StorageExhausted", &|store, _, _| {
            store
                .ingest_artifact(artifact("next"))
                .map(drop)
                .map_err(kind)
        }),
        ("kernel store I/O failed", &|store, _, _| {
            let requests = vec![artifact("next")];
            store
                .ingest_exact_artifacts_with(intent("batch"), requests, None, |_, _| {
                    Ok(String::new())
                })
                .map(drop)
                .map_err(|refused| refused.to_string())
        }),
        ("ReferenceCommit", &|store, kept, _| {
            delete(store, deletion("purge", Purge, kept))
        }),
        ("ReferenceCommit", &|store, kept, _| {
            delete(store, deletion("delete", Delete, kept))
        }),
        ("ReferenceCommit", &|store, _, gone| {
            delete(store, deletion("finds nothing", Delete, gone))
        }),
    ];
    for (case, (answer, write)) in writes.into_iter().enumerate() {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        insert_domain(&store, "a", 1).unwrap();
        let kept = store.ingest_artifact(artifact("kept")).unwrap();
        let gone = store.ingest_artifact(artifact("gone")).unwrap();
        store
            .delete_artifact(deletion("first", Delete, &gone))
            .unwrap();
        leave_an_owed_reservation(&store);
        let files = Files::of(&store);
        let tip = store.tip().unwrap();
        let fault = fail_log_writes(directory.path(), 1);
        let refused = write(&store, &kept, &gone);
        assert_eq!(
            (refused, fault.failed()),
            (Err(answer.to_string()), 1),
            "{case}"
        );
        assert_eq!(store.tip().unwrap(), tip, "{case}");
        let intents = std::fs::read(directory.path().join("purge-intent.jsonl")).unwrap();
        assert_eq!(intents, b"", "{case}");
        let staged = std::fs::read_dir(directory.path().join("artifacts/tmp")).unwrap();
        assert_eq!(staged.count(), 0, "{case}");
        assert_eq!(references_and_reservations(&files), (2, 1), "{case}");
        write(&store, &kept, &gone).unwrap();
        assert_eq!(store.tip().unwrap(), tip + 1, "{case}");
        assert_eq!(references_and_reservations(&files).1, 0, "{case}");
    }
}

/// A deletion that a commit already recorded replays its receipt and asks for no removal, where its artifact has no
/// live reference and where its bytes were stored again since. While a full device refuses every write of the log
/// the replay writes nothing, and where the device has room it leaves the owed reservation in place: a replay that
/// asks for the removal fails the first where it waits for it, and the second where it does not.
#[test]
fn a_deletions_replay_waits_for_no_owed_removal() {
    install_faults();
    for stored_again in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        insert_domain(&store, "a", 1).unwrap();
        let first = store.ingest_artifact(artifact("first")).unwrap();
        let delete = || deletion("delete", ArtifactDeletionKind::Delete, &first);
        let deleted = store.delete_artifact(delete()).unwrap();
        let again = stored_again.then(|| {
            let mut again = artifact("again");
            again.payload = artifact("first").payload;
            store.ingest_artifact(again).unwrap()
        });
        leave_an_owed_reservation(&store);
        let recorded = kernel::ArtifactDeletionResult {
            already_applied: true,
            ..deleted
        };
        let fault = fail_log_writes(directory.path(), usize::MAX);
        let replayed = store.delete_artifact(delete()).unwrap();
        drop(fault);
        assert_eq!(replayed, recorded, "stored again: {stored_again}");
        let with_room = store.delete_artifact(delete()).unwrap();
        assert_eq!(with_room, recorded, "stored again: {stored_again}");
        let owed = references_and_reservations(&Files::of(&store)).1;
        assert_eq!(owed, 1, "stored again: {stored_again}");
        if let Some(again) = again {
            store.read_artifact(&again).unwrap();
        }
    }
}

/// The bytes of a committed purge leave the disk while the removal of another artifact's reservation is refused, by a
/// purge sent again and by the collector: a purge once committed holds no reservation of its own artifact in the way.
/// The removal is still asked for ahead of them, and pays where the device has room. Behind the bytes the purge sent
/// once more answers too while the removal is refused again; one that waits for the removal there is refused.
#[test]
fn the_bytes_of_a_committed_purge_wait_for_no_owed_removal() {
    install_faults();
    let past_every_grace = 4_000_000_000_000;
    for collector in [false, true] {
        for room in [false, true] {
            let directory = tempfile::tempdir().unwrap();
            let store = KernelStore::open(directory.path()).unwrap();
            insert_domain(&store, "a", 1).unwrap();
            let purged = store.ingest_artifact(artifact("purged")).unwrap();
            let purge = || deletion("purge", ArtifactDeletionKind::Purge, &purged);
            let fault = ArtifactDeletionFault::AfterCommit;
            let pending = store.delete_artifact_with_fault_for_test(purge(), fault);
            let kind = pending.unwrap_err().kind();
            assert_eq!(kind, ArtifactErrorKind::PurgeUnlinkPending);
            let (shard, name) = purged.digest.split_at(2);
            let object = directory
                .path()
                .join("artifacts/objects")
                .join(shard)
                .join(name);
            assert!(object.exists());
            leave_an_owed_reservation(&store);
            let files = Files::of(&store);
            let count = if collector { usize::MAX } else { 1 };
            let fault = fail_log_writes(directory.path(), if room { 0 } else { count });
            if collector {
                let pass = store.run_staging_maintenance(past_every_grace).unwrap();
                let failed = pass.artifact_gc.failed_candidates;
                assert_eq!(
                    failed,
                    usize::from(!room),
                    "its rows stay for the next pass"
                );
            } else {
                store.delete_artifact(purge()).unwrap();
            }
            assert_eq!(fault.failed() == 0, room);
            drop(fault);
            assert!(!object.exists(), "collector {collector}, room {room}");
            let left = references_and_reservations(&files).1;
            assert_eq!(left, i64::from(!room), "collector {collector}, room {room}");
            if !room {
                let fault = fail_log_writes(directory.path(), 1);
                store.delete_artifact(purge()).unwrap();
                assert_eq!(fault.failed(), 1, "collector {collector}");
            }
            let pass = store.run_staging_maintenance(past_every_grace).unwrap();
            assert_eq!(pass.artifact_gc.failed_candidates, 0);
            assert_eq!(references_and_reservations(&files).1, 0);
        }
    }
}

/// A removal that a full device refuses at a candidate of the collector's pass, for a reservation left behind the
/// pass's snapshot, keeps that candidate's object and counts it as failed; the next pass reclaims it. A collector that
/// reclaims on past the refusal removes the object beside the reservation.
#[test]
fn a_candidate_behind_a_refused_owed_removal_is_not_reclaimed() {
    install_faults();
    let past_every_grace = 4_000_000_000_000;
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    insert_domain(&store, "a", 1).unwrap();
    let steps = [
        ArtifactStorageStep::PublishSync,
        ArtifactStorageStep::Unlink,
    ];
    refuse_an_ingest(&store, "unreferenced", steps);
    let files = Files::of(&store);
    assert_eq!(references_and_reservations(&files), (0, 0));
    let mut fault = None;
    let pass = store.run_staging_maintenance_with_hook_for_test(past_every_grace, || {
        leave_an_owed_reservation(&store);
        fault = Some(fail_log_writes(directory.path(), 1));
    });
    let pass = pass.unwrap().artifact_gc;
    assert_eq!((pass.failed_candidates, pass.reclaimed_objects), (1, 0));
    assert_eq!(fault.expect("an armed fault").failed(), 1);
    assert_eq!(references_and_reservations(&files), (0, 1));
    let next = store.run_staging_maintenance(past_every_grace).unwrap();
    assert_eq!(next.artifact_gc.reclaimed_objects, 1);
    assert_eq!(references_and_reservations(&files), (0, 0));
}

/// An ingest that restores the missing bytes of an artifact a reference names, whose directory's sync a full device
/// refuses and whose cleanup's commit it refuses too, keeps the bytes for that reference and owes its reservation: the
/// same ingest sent again is stored,
/// and the reservation is gone behind it. A cleanup that forgets the reservation where its commit is refused leaves
/// the row to its lease.
#[test]
fn a_refused_cleanup_of_restored_bytes_owes_its_reservation() {
    install_faults();
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    insert_domain(&store, "a", 1).unwrap();
    let kept = store.ingest_artifact(artifact("kept")).unwrap();
    let (shard, name) = kept.digest.split_at(2);
    let object = directory
        .path()
        .join("artifacts/objects")
        .join(shard)
        .join(name);
    std::fs::remove_file(&object).unwrap();
    let again = || ArtifactIngestRequest {
        payload: artifact("kept").payload,
        ..artifact("again")
    };
    let mut full = Some(rustix::io::Errno::NOSPC.raw_os_error());
    store.on_storage_step_for_test(ArtifactStorageStep::PublishSync, move || full.take());
    let mut fault = None;
    let refused = store.ingest_artifact_with_protocol_hook_for_test(again(), None, |at| {
        if at == ArtifactIngestHook::AfterReservation {
            fault = Some(fail_log_writes(directory.path(), usize::MAX));
        }
    });
    assert_eq!(fault.expect("an armed fault").failed(), 1, "the cleanup's");
    let kind = refused.unwrap_err().kind();
    assert_eq!(kind, ArtifactErrorKind::StorageExhausted);
    assert!(object.exists());
    let files = Files::of(&store);
    assert_eq!(references_and_reservations(&files), (1, 1));
    store.ingest_artifact(again()).unwrap();
    assert_eq!(references_and_reservations(&files), (2, 0));
}

/// A corrupt page that the engine names at a commit marks the store's writer as one met at a statement does: at the
/// commit of a single ingest's reservation, and at the commit of the removal that an earlier ingest left owed. The
/// writer is replaced at the next hand-out, and the same ingest is stored with no reservation left. A commit whose
/// mapping drops the mark keeps the connection in service.
#[test]
fn a_corrupt_page_at_the_commit_of_a_reservation_or_of_an_owed_removal_replaces_the_writer() {
    install_faults();
    for owed in [false, true] {
        let directory = tempfile::tempdir().unwrap();
        let store = KernelStore::open(directory.path()).unwrap();
        insert_domain(&store, "a", 1).unwrap();
        if owed {
            leave_an_owed_reservation(&store);
        }
        assert_eq!(store.writer_replacements_for_test(), (0, 0));
        let fault = corrupt_log_writes(directory.path(), 1);
        let refused = store.ingest_artifact(artifact("sent")).unwrap_err();
        assert_eq!(fault.failed(), 1, "owed {owed}");
        assert_eq!(refused.kind(), ArtifactErrorKind::ReferenceCommit);
        store.ingest_artifact(artifact("sent")).unwrap();
        assert_eq!(store.writer_replacements_for_test(), (1, 1), "owed {owed}");
        let files = Files::of(&store);
        assert_eq!(references_and_reservations(&files), (1, 0), "owed {owed}");
    }
}

/// One call that sends its requests, and what it answers where the log's sync refuses its commit.
type Entry = (
    fn(&KernelStore, Vec<ArtifactIngestRequest>) -> Result<(), String>,
    &'static str,
);

const BATCH: Entry = (send_a_batch, "kernel store I/O failed");
const SINGLE: Entry = (send_a_single_ingest, "ReferenceCommit");

fn send_a_batch(store: &KernelStore, requests: Vec<ArtifactIngestRequest>) -> Result<(), String> {
    let batch = |_: &mut Envelope<'_>, _: &[ArtifactHandle]| Ok(String::new());
    let sent = store.ingest_exact_artifacts_with(intent("batch"), requests, None, batch);
    sent.map(drop).map_err(|refused| refused.to_string())
}

fn send_a_single_ingest(
    store: &KernelStore,
    requests: Vec<ArtifactIngestRequest>,
) -> Result<(), String> {
    let [request] = <[_; 1]>::try_from(requests).unwrap();
    let sent = store.ingest_artifact(request);
    sent.map(drop)
        .map_err(|refused| format!("{:?}", refused.kind()))
}

fn requests(keys: &[&str]) -> Vec<ArtifactIngestRequest> {
    keys.iter().map(|key| artifact(key)).collect()
}

/// The digest and the length of the payload of `artifact(key)` for each of `keys`, as the shared scan lists objects.
fn payloads(keys: &[&str]) -> Vec<(String, u64)> {
    let payload = |key: &&str| {
        let payload = artifact(key).payload;
        let digest = format!("{:x}", Sha256::digest(&payload));
        (digest, payload.len() as u64)
    };
    let mut payloads: Vec<_> = keys.iter().map(payload).collect();
    payloads.sort();
    payloads
}

/// The object files of the store at `root`, each read and hashed against its name, with no entry of another kind
/// beside them.
fn objects(root: &Path) -> Vec<(String, u64)> {
    assert!(root.join("artifacts/objects").is_dir());
    assert!(canonical_state::scan_unexpected_objects(root).is_empty());
    canonical_state::scan_objects(root)
}

/// The bytes that the store charges to its artifact cap, with no latch from a count that a walk had to repair.
fn charged(store: &KernelStore) -> u64 {
    assert!(!store.artifact_ingestion_fail_closed());
    store.artifact_budget_facts().unwrap().usage_bytes
}

fn lengths(payloads: &[(String, u64)]) -> u64 {
    payloads.iter().map(|(_, length)| length).sum()
}

/// Refuses the one commit of `entry` at the final sync of its frames, on a device that fails every later sync, and
/// closes the store as an exit leaves it. Answers the store's directory and its tip ahead of the commit.
///
/// Behind the reservation another opener's checkpoint moves the whole log, so the commit restarts the log: its header's
/// sync passes, and its frames stand behind the header. The settling write and each cleanup's commit end at the sync
/// of the header that they write, so none of their frames replaces a refused one.
fn exit_behind_a_refused_commit(keys: &[&str], entry: Entry) -> (tempfile::TempDir, i64) {
    install_faults();
    let directory = tempfile::tempdir().unwrap();
    let store = KernelStore::open(directory.path()).unwrap();
    let files = Files::of(&store);
    insert_domain(&store, "a", 1).unwrap();
    let tip = store.tip().unwrap();
    let fault = Arc::new(Mutex::new(None));
    let armed = Arc::clone(&fault);
    let (root, database) = (directory.path().to_path_buf(), files.database.clone());
    // A single ingest takes this step for each of its two directories. The second checkpoint finds the log moved, and
    // the second guard replaces the first, which no sync has reached.
    store.on_storage_step_for_test(ArtifactStorageStep::PublishSync, move || {
        let other = Connection::open(&database).unwrap();
        let sql = "PRAGMA wal_checkpoint(PASSIVE)";
        let ran: (i64, i64, i64) = other
            .query_row(sql, [], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap();
        let (busy, frames, moved) = ran;
        assert!(busy == 0 && frames > 0 && frames == moved, "{ran:?}");
        *armed.lock().unwrap() = Some(fail_log_syncs_behind(&root, 1, usize::MAX));
        None
    });
    let (send, refusal) = entry;
    assert_eq!(send(&store, requests(keys)), Err(refusal.to_string()));
    let fault = fault.lock().unwrap().take().expect("an armed fault");
    let failed = 2 + keys.len();
    assert_eq!(fault.failed(), failed, "commit, settling write, cleanups");
    assert_eq!(store.tip().unwrap(), tip, "the refused commit is unseen");
    // The salts of the log's header are those of its first frame: the refused commit wrote it under the header whose
    // sync passed. A commit refused at that sync leaves the frame of the log's earlier run there.
    let log = files.log_bytes();
    assert_eq!(log[16..24], log[40..48], "the refused commit's first frame");
    assert_eq!(objects(directory.path()), payloads(keys), "the kept bytes");
    assert_eq!(charged(&store), lengths(&payloads(keys)));
    let reader = retained_log::reader_across_a_close(&files.database);
    drop(store);
    drop((reader, fault));
    (directory, tip)
}

/// The reopened store holds the refused commit and reads the bytes that its references name, and the same call sent
/// again replays: it answers with no new commit, no new row and no new object. A cleanup that unlinks the bytes ahead
/// of its own commit, which was refused as well, leaves a store that answers `MissingObject`.
fn a_refused_commit_that_a_reopen_recovers_reads_its_bytes(keys: &[&str], entry: Entry) {
    let (directory, tip) = exit_behind_a_refused_commit(keys, entry);
    let store = KernelStore::open(directory.path()).unwrap();
    assert_eq!(store.tip().unwrap(), tip + 1, "the refused commit stands");
    for key in keys {
        let sent = artifact(key);
        let handle = ArtifactHandle {
            digest: format!("{:x}", Sha256::digest(&sent.payload)),
            evidence_id: sent.evidence_id,
        };
        let read = store.read_artifact(&handle).map_err(|error| error.kind());
        assert_eq!(read, Ok(sent.payload), "{key}");
    }
    // Behind the reads: a single ingest stages its payload again and would restore a missing object.
    let rows = i64::try_from(keys.len()).unwrap();
    for sent in 0..3 {
        if sent > 0 {
            assert_eq!(entry.0(&store, requests(keys)), Ok(()), "sent again");
        }
        let files = Files::of(&store);
        assert_eq!(references_and_reservations(&files), (rows, 0));
        assert_eq!(objects(directory.path()), payloads(keys));
        assert_eq!(store.tip().unwrap(), tip + 1, "a replay is no commit");
    }
}

#[test]
fn a_batch_of_one_that_a_reopen_recovers_behind_its_refusal_reads_its_bytes() {
    a_refused_commit_that_a_reopen_recovers_reads_its_bytes(&["one"], BATCH);
}

/// A repair that keeps the bytes of one request of the batch alone fails here.
#[test]
fn a_batch_of_two_that_a_reopen_recovers_behind_its_refusal_reads_its_bytes() {
    a_refused_commit_that_a_reopen_recovers_reads_its_bytes(&["one", "two"], BATCH);
}

#[test]
fn a_single_ingest_that_a_reopen_recovers_behind_its_refusal_reads_its_bytes() {
    a_refused_commit_that_a_reopen_recovers_reads_its_bytes(&["one"], SINGLE);
}

/// The same refusal and exit where the reopen recovers no commit: the kept bytes stand under the reservations whose
/// release was refused, and the open's own recovery takes both away. The log is cut to its header, which stands in for
/// a device that lost the frames it never synced; such a device would also hold the frames of the log's earlier run
/// behind the header, which no case here lays.
#[test]
fn the_bytes_of_a_refused_commit_that_no_reopen_recovers_go_with_their_reservation() {
    let batch: (&[&str], Entry) = (&["one", "two"], BATCH);
    let single: (&[&str], Entry) = (&["one"], SINGLE);
    for (keys, entry) in [batch, single] {
        let (directory, tip) = exit_behind_a_refused_commit(keys, entry);
        let root = directory.path();
        let log = std::fs::OpenOptions::new()
            .write(true)
            .open(root.join("kernel.sqlite-wal"));
        log.unwrap().set_len(32).unwrap();
        let store = KernelStore::open(root).unwrap();
        assert_eq!(store.tip().unwrap(), tip, "the refused commit is lost");
        assert_eq!(references_and_reservations(&Files::of(&store)), (0, 0));
        assert_eq!(objects(root), []);
        assert_eq!(charged(&store), 0);
    }
}

/// The bytes kept behind a refused commit whose release lands are an orphan with no reservation, charged to the cap
/// until the collector takes them: its pass leaves them a millisecond short of their hour and reclaims them at the
/// hour. The commit is refused at a failed sync, or by its own operation's `Io` with no fault. A batch that keeps its
/// reservations with its bytes, or removes the bytes of either, fails here, as does a collector with another hour.
#[test]
fn the_bytes_kept_behind_a_refused_commit_with_no_reservation_are_the_collectors() {
    install_faults();
    for at_a_sync in [true, false] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let store = KernelStore::open(root).unwrap();
        insert_domain(&store, "a", 1).unwrap();
        let keys = ["one", "two"];
        let mut fault = None;
        let refused =
            store.ingest_exact_artifacts_with(intent("batch"), requests(&keys), None, |_, _| {
                if !at_a_sync {
                    return Err(KernelError::Io);
                }
                fault = Some(fail_log_syncs(root, 1));
                Ok(String::new())
            });
        assert_eq!(refused.map(drop), Err(KernelError::Io));
        let failed = fault.map_or(0, |fault| fault.failed());
        assert_eq!(failed, usize::from(at_a_sync));
        assert_eq!(references_and_reservations(&Files::of(&store)), (0, 0));
        let kept = payloads(&keys);
        assert_eq!(objects(root), kept);
        assert_eq!(charged(&store), lengths(&kept));
        let at = at_the_hour_of(root, &kept);
        for (now, left) in [(at - 1, kept), (at, Vec::new())] {
            let pass = store.run_staging_maintenance(now).unwrap();
            assert_eq!(pass.artifact_gc.failed_candidates, 0);
            assert_eq!(charged(&store), lengths(&left), "at {now}");
            assert_eq!(objects(root), left, "at {now}");
        }
    }
}

/// A batch whose commit a device that stays full refuses at a write of the log removes the bytes that it added, while
/// no write of the log lands: the refused write left no whole commit, and nothing else frees bytes on a full device.
/// Its reservations stay owed until the device has room. Where the batch's operation met the full device at a statement
/// and answered `Ok` behind it, the first storage error says nothing of the commit, and the bytes stay: past their hour
/// the collector takes them only once the device has room. Where the operation answered that statement's error, the
/// bytes go as behind the refused commit. A batch that keeps its bytes behind every `Io` fails the first and the third,
/// and one that reads the first storage error alone fails the second.
///
/// The store refuses the commit of an operation that answered `Ok` behind a failed statement of its own, so the second
/// case holds the bytes of a commit that cannot stand. A storage error that an operation meets elsewhere on its thread
/// and swallows, ahead of a COMMIT refused at its sync, is the case the store guards; no test lays it.
#[test]
fn a_batch_refused_on_a_device_that_stays_full_gives_its_bytes_back() {
    install_faults();
    // Whether the operation meets the full device at a statement of its own, and whether it then answers `Ok`.
    for swallows in [None, Some(true), Some(false)] {
        let directory = tempfile::tempdir().unwrap();
        let root = directory.path();
        let store = KernelStore::open(root).unwrap();
        insert_domain(&store, "a", 1).unwrap();
        let keys = ["one", "two"];
        let mut fault = None;
        let refused = store.ingest_exact_artifacts_with(
            intent("batch"),
            requests(&keys),
            None,
            |envelope, _| {
                let full = fault.insert(fail_log_writes(root, usize::MAX));
                let mut met = Ok(());
                for index in 2..2_000 {
                    if swallows.is_none() || met.is_err() {
                        break;
                    }
                    let wide = envelope.insert_domain(DomainSpec {
                        domain_id: format!("domain-{index}"),
                        object_id: format!("object-{index}"),
                        name: format!("name-{index} {}", "wide ".repeat(4_000)),
                        source_kind: "fixture".to_string(),
                        source_id: format!("source-{index}"),
                        source_revision: index,
                        sensitivity: Sensitivity::Normal,
                    });
                    met = wide.map(drop);
                }
                assert_eq!(full.failed(), usize::from(swallows.is_some()));
                if swallows == Some(false) {
                    met?;
                }
                Ok(String::new())
            },
        );
        assert_eq!(refused.map(drop), Err(KernelError::Io), "{swallows:?}");
        let kept = payloads(&keys[..if swallows == Some(true) { 2 } else { 0 }]);
        assert_eq!(objects(root), kept, "while the device is full");
        assert_eq!(charged(&store), lengths(&kept));
        let files = Files::of(&store);
        assert_eq!(references_and_reservations(&files), (0, 2), "owed");
        // Past the hour of the kept bytes and still full: the collector's step is a write of the log, which is refused, so
        // it takes nothing. With room, the next pass removes the owed reservations and the kept bytes.
        let at = at_the_hour_of(root, &kept);
        let full = store
            .run_staging_maintenance(at)
            .map(|pass| pass.artifact_gc);
        let refused = full.map(|pass| (pass.reclaimed_objects, pass.failed_candidates));
        assert_eq!(refused, Ok((0, kept.len())), "{swallows:?}");
        assert_eq!(objects(root), kept, "past the hour, still full");
        assert_eq!(references_and_reservations(&files), (0, 2));
        drop(fault);
        let pass = store.run_staging_maintenance(at).unwrap().artifact_gc;
        assert_eq!(
            (pass.reclaimed_objects, pass.failed_candidates),
            (kept.len(), 0)
        );
        assert_eq!(objects(root), []);
        assert_eq!(charged(&store), 0);
        assert_eq!(references_and_reservations(&files), (0, 0));
    }
}

/// Sets the file time of each of the objects `kept` and answers the time, in milliseconds, at which they are an hour
/// old.
fn at_the_hour_of(root: &Path, kept: &[(String, u64)]) -> i64 {
    let written_ms = 1_700_000_000_000;
    let written = std::time::UNIX_EPOCH + std::time::Duration::from_millis(written_ms);
    for (digest, _) in kept {
        let (shard, name) = digest.split_at(2);
        let object = root.join("artifacts/objects").join(shard).join(name);
        let object = std::fs::File::options().write(true).open(object);
        object.unwrap().set_modified(written).unwrap();
    }
    i64::try_from(written_ms).unwrap() + 3_600_000
}
