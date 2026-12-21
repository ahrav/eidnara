#![cfg(unix)]
//! A pooled connection that met wrong bytes once is replaced once (W1 to W3 of MD2).
//!
//! The fault is the outside seat's: a store dropped behind a read leaves its log as it is, so a store opened
//! again over it holds none of the log's pages in its pooled readers; zeros are then written over the log's frames
//! on disk, and the log is written back byte for byte. A connection that read a page of zeros keeps it after the
//! log is whole again, until the store changes. Each test first asserts that the use inside the fault failed, so a
//! run in which no use met the zeros fails.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::{Duration, Instant};

use kernel::applicability::EvalBudget;
use kernel::{CommitIntent, DomainSpec, KernelError, KernelStore, Sensitivity};
use rusqlite::Connection;

/// The domains the store holds before its cold start.
const RECORDS: i64 = 24;

/// The bytes at the head of a SQLite log that hold no page: its header.
const LOG_HEADER_BYTES: usize = 32;

/// Past the kernel's interval between two replacements of one slot, a working value of one second.
const PAST_THE_INTERVAL: Duration = Duration::from_millis(1_100);

/// The pooled readers a store holds (`READ_POOL_SIZE` in `crates/kernel/src/open.rs`), so that a use inside the
/// fault meets each of them; [`Cold::start`] checks the store holds as many.
const POOLED_READERS: usize = 2;

/// The bytes of the database file each pooled reader memory-maps (`READER_MMAP_BYTES` in the same file).
const READER_MMAP_BYTES: i64 = 0x4_0000_0000;

fn intent(key: &str) -> CommitIntent {
    CommitIntent {
        producer: "wrong-bytes-once".to_string(),
        operation_key: key.to_string(),
        request_digest: "c".repeat(64),
        actor: "test".to_string(),
        cause: "wrong-bytes-once".to_string(),
    }
}

fn insert_domain(store: &KernelStore, index: i64) -> Result<(), KernelError> {
    commit_domain(store, &format!("domain-{index}"), index)
}

/// Commits the domain of `index` under the operation key `key`.
fn commit_domain(store: &KernelStore, key: &str, index: i64) -> Result<(), KernelError> {
    store
        .commit(intent(key), |envelope| {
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
        .map(|_| ())
}

fn objects() -> Vec<String> {
    (0..RECORDS)
        .map(|index| format!("object-{index}"))
        .collect()
}

/// A budget with a deadline, so that the bounded hand-outs take the reader or the writer.
fn budget() -> EvalBudget {
    EvalBudget::new(
        Some(Instant::now() + Duration::from_secs(5)),
        Arc::new(AtomicBool::new(false)),
    )
}

/// A store opened again over a log of [`RECORDS`] commits, none of whose pages stand in its pooled readers. The
/// store's root is `store` below `parent`, so that a test can put another directory in its place.
struct Cold {
    store: KernelStore,
    log: PathBuf,
    parent: tempfile::TempDir,
}

impl Cold {
    fn start() -> Self {
        let parent = tempfile::tempdir().unwrap();
        let root = parent.path().join("store");
        {
            let store = KernelStore::open(&root).unwrap();
            for index in 0..RECORDS {
                insert_domain(&store, index).unwrap();
            }
            // A read-only reader that has read keeps the closes from checkpointing or removing the log.
            store.object_states(&objects()).unwrap();
        }
        let store = KernelStore::open(&root).unwrap();
        assert_eq!(store.reader_mmap_sizes_for_test().len(), POOLED_READERS);
        let mut log = store.db_path_for_test().as_os_str().to_owned();
        log.push("-wal");
        Self {
            store,
            log: log.into(),
            parent,
        }
    }

    /// Writes zeros over the log's frames and returns the log as it was, to be written back.
    fn zeros(&self) -> Vec<u8> {
        let whole = std::fs::read(&self.log).unwrap();
        assert!(
            whole.len() > LOG_HEADER_BYTES,
            "the log holds the records' pages"
        );
        overwrite(
            &self.log,
            LOG_HEADER_BYTES,
            &vec![0; whole.len() - LOG_HEADER_BYTES],
        );
        whole
    }

    /// Writes `whole` back over the log; the store must not have written to it during the fault.
    fn whole_again(&self, whole: &[u8]) {
        assert_eq!(
            std::fs::read(&self.log).unwrap().len(),
            whole.len(),
            "the store wrote to its log during the fault, so the test shows nothing"
        );
        overwrite(&self.log, 0, whole);
        assert!(std::fs::read(&self.log).unwrap() == whole);
    }

    /// The bytes of the database and of its log.
    fn family(&self) -> Vec<Vec<u8>> {
        [self.store.db_path_for_test(), self.log.as_path()]
            .into_iter()
            .map(|path| std::fs::read(path).unwrap())
            .collect()
    }

    /// The bytes of every file of the store's lease directory, by name.
    fn leases(&self) -> Vec<(PathBuf, Vec<u8>)> {
        let directory = self
            .store
            .db_path_for_test()
            .parent()
            .unwrap()
            .join("leases");
        let mut files: Vec<_> = std::fs::read_dir(directory)
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_file())
            .map(|path| {
                let bytes = std::fs::read(&path).unwrap();
                (path, bytes)
            })
            .collect();
        assert!(!files.is_empty(), "the store holds a lease");
        files.sort();
        files
    }

    /// The durable writer epoch, read on a connection of the test's own.
    fn durable_epoch(&self) -> u64 {
        let connection = Connection::open(self.store.db_path_for_test()).unwrap();
        let epoch: i64 = connection
            .query_row(
                "SELECT writer_epoch FROM writer_fence WHERE id=0",
                [],
                |row| row.get(0),
            )
            .unwrap();
        u64::try_from(epoch).unwrap()
    }

    /// Moves the durable writer epoch by `step` on a connection of the test's own, as another writer would.
    fn move_durable_epoch(&self, step: i64) {
        let connection = Connection::open(self.store.db_path_for_test()).unwrap();
        connection.busy_timeout(Duration::from_secs(5)).unwrap();
        connection
            .execute(
                "UPDATE writer_fence SET writer_epoch=writer_epoch+?1 WHERE id=0",
                [step],
            )
            .unwrap();
    }
}

/// Writes `bytes` over `file` from `offset` on, in place: the file keeps its length and its identity.
fn overwrite(file: &Path, offset: usize, bytes: &[u8]) {
    use std::io::{Seek as _, SeekFrom, Write as _};
    let mut handle = std::fs::OpenOptions::new().write(true).open(file).unwrap();
    handle
        .seek(SeekFrom::Start(u64::try_from(offset).unwrap()))
        .unwrap();
    handle.write_all(bytes).unwrap();
    handle.sync_all().unwrap();
}

/// One use of one of the pool's hand-outs, and how many slots that hand-out serves.
struct Use {
    name: &'static str,
    slots: usize,
    run: fn(&KernelStore, i64) -> Result<(), KernelError>,
}

const PLAIN_READER: Use = Use {
    name: "the plain reader",
    slots: POOLED_READERS,
    run: |store, _| store.object_states(&objects()).map(|_| ()),
};

/// The bounded reader of `kernel.read`'s gate, which reads the tip and the outbox's lag.
const GATE_READER: Use = Use {
    name: "the bounded reader of the read's gate",
    slots: POOLED_READERS,
    run: |store, _| {
        let budget = budget();
        store.snapshot_tip_within_budget(&budget)?;
        store
            .outbox_lag_excluding_within_budget(0, &[], &budget)
            .map(|_| ())
    },
};

/// The bounded preview `kernel.chain` reads its chains through.
const CHAIN_PREVIEW: Use = Use {
    name: "the bounded preview of the chain route",
    slots: POOLED_READERS,
    run: |store, _| {
        store
            .preview_within_budget(&budget(), |preview| {
                for object in objects() {
                    preview.object_state(&object)?;
                }
                Ok(())
            })
            .map(|_| ())
    },
};

/// A commit, whose `index` names a domain of its own.
const WRITER: Use = Use {
    name: "the writer",
    slots: 1,
    run: |store, index| insert_domain(store, RECORDS + index),
};

/// W1: a use of `kind` inside the fault fails on each of its slots, as a use of an unavailable store fails, and with
/// the log whole again the next use on each slot, with no other call between, succeeds.
fn serves_again_behind_one_use_over_wrong_bytes(kind: &Use) {
    let cold = Cold::start();
    let whole = cold.zeros();
    for slot in 0..kind.slots {
        let inside = (kind.run)(&cold.store, i64::try_from(slot).unwrap());
        assert_eq!(
            inside,
            Err(KernelError::Io),
            "{} over a log of zeros answered other than an unavailable store, or met none of them",
            kind.name
        );
    }
    cold.whole_again(&whole);
    for slot in 0..kind.slots {
        let behind = (kind.run)(&cold.store, i64::try_from(kind.slots + slot).unwrap());
        assert_eq!(behind, Ok(()), "{} over the whole log", kind.name);
    }
    assert_eq!(
        cold.store.reader_mmap_sizes_for_test(),
        vec![READER_MMAP_BYTES; POOLED_READERS],
        "a replaced reader lost the pool's settings"
    );
}

#[test]
fn the_plain_reader_serves_again_behind_one_use_over_wrong_bytes() {
    serves_again_behind_one_use_over_wrong_bytes(&PLAIN_READER);
}

#[test]
fn the_gates_bounded_reader_serves_again_behind_one_use_over_wrong_bytes() {
    serves_again_behind_one_use_over_wrong_bytes(&GATE_READER);
}

#[test]
fn the_chain_routes_preview_serves_again_behind_one_use_over_wrong_bytes() {
    serves_again_behind_one_use_over_wrong_bytes(&CHAIN_PREVIEW);
}

#[test]
fn the_writer_serves_again_behind_one_use_over_wrong_bytes() {
    serves_again_behind_one_use_over_wrong_bytes(&WRITER);
}

/// W2: under a fault that stands, each use of `kind` fails, and the uses, a quarter of a second apart, replace each of
/// its slots at most once for each interval started since the first of them; `replacements` counts the replacements
/// started. With the log whole again, the next use on each slot after the interval replaces it once more and
/// succeeds.
fn replaces_each_slot_once_an_interval(
    kind: &Use,
    replacements: fn(&KernelStore) -> (usize, usize),
) {
    let cold = Cold::start();
    let whole = cold.zeros();
    let uses = 4 * kind.slots;
    let first = Instant::now();
    for index in 0..uses {
        if index > 0 {
            std::thread::sleep(Duration::from_millis(250));
        }
        let answer = (kind.run)(&cold.store, i64::try_from(index).unwrap());
        assert_eq!(answer, Err(KernelError::Io), "use {index} of {}", kind.name);
    }
    let intervals = usize::try_from(first.elapsed().as_secs()).unwrap() + 1;
    let (started, _) = replacements(&cold.store);
    assert!(
        (kind.slots..=kind.slots * intervals).contains(&started),
        "{uses} failing uses of {} over {intervals} started intervals started {started} replacements of its {} \
         slots",
        kind.name,
        kind.slots
    );
    cold.whole_again(&whole);
    std::thread::sleep(PAST_THE_INTERVAL);
    for slot in 0..kind.slots {
        let behind = (kind.run)(&cold.store, i64::try_from(uses + slot).unwrap());
        assert_eq!(behind, Ok(()), "{} after the interval", kind.name);
    }
    assert_eq!(
        replacements(&cold.store).0,
        started + kind.slots,
        "each slot of {} was replaced once more after the interval",
        kind.name
    );
}

#[test]
fn failing_reads_under_a_standing_fault_replace_each_reader_once_an_interval() {
    replaces_each_slot_once_an_interval(&PLAIN_READER, KernelStore::reader_replacements_for_test);
}

#[test]
fn failing_commits_under_a_standing_fault_replace_the_writer_once_an_interval() {
    replaces_each_slot_once_an_interval(&WRITER, KernelStore::writer_replacements_for_test);
}

/// W2: behind a fault that spans two commits, the second of which replaced the writer inside the fault, a commit
/// after the interval is written on a writer replaced once more.
#[test]
fn a_commit_after_the_interval_is_written_behind_a_fault_that_spans_two_commits() {
    let cold = Cold::start();
    let whole = cold.zeros();
    for index in 0..2 {
        assert_eq!(
            (WRITER.run)(&cold.store, index),
            Err(KernelError::Io),
            "commit {index} inside the fault"
        );
    }
    assert_eq!(cold.store.writer_replacements_for_test().0, 1);
    cold.whole_again(&whole);
    std::thread::sleep(PAST_THE_INTERVAL);
    assert_eq!(
        (WRITER.run)(&cold.store, 2),
        Ok(()),
        "the commit after the interval"
    );
    assert_eq!(cold.store.writer_replacements_for_test(), (2, 1));
}

/// W3: with the durable epoch moved away from the store's, above it and then below it, a marked writer is not put
/// into service, the commit answers the fence-lost error and no byte of the family is written, so the fence is not
/// raised. With the epoch the store's again, a commit after the interval is written on the replaced writer, under
/// the same lease and with the fence where it stood.
#[test]
fn a_writer_whose_fence_names_another_epoch_is_not_put_into_service() {
    let cold = Cold::start();
    let epoch = cold.store.lease_epoch();
    let leases = cold.leases();
    let whole = cold.zeros();
    assert_eq!(
        (WRITER.run)(&cold.store, 0),
        Err(KernelError::Io),
        "the commit inside the fault"
    );
    cold.whole_again(&whole);
    assert_eq!(cold.durable_epoch(), epoch);
    for (step, refused) in [(1, 1), (-2, 2)] {
        cold.move_durable_epoch(step);
        let durable = cold.durable_epoch();
        let family = cold.family();
        std::thread::sleep(PAST_THE_INTERVAL);
        assert_eq!(
            (WRITER.run)(&cold.store, refused),
            Err(KernelError::FenceLost),
            "the commit behind a durable epoch of {durable}, the store's being {epoch}"
        );
        assert!(
            cold.family() == family,
            "the refused replacement wrote to the store"
        );
        assert_eq!(cold.durable_epoch(), durable);
        assert_eq!(
            cold.store.writer_replacements_for_test(),
            (usize::try_from(refused).unwrap(), 0),
            "a writer whose fence names the epoch {durable} was put into service"
        );
    }
    cold.move_durable_epoch(1);
    std::thread::sleep(PAST_THE_INTERVAL);
    assert_eq!(
        (WRITER.run)(&cold.store, 3),
        Ok(()),
        "the commit after the interval"
    );
    assert_eq!(cold.store.writer_replacements_for_test(), (3, 1));
    assert_eq!(
        cold.durable_epoch(),
        epoch,
        "the replacement raised the fence"
    );
    assert!(
        cold.leases() == leases,
        "the replacement acquired the lease again"
    );
}

/// W4, and the corrupt class alone: on a store with no fault, uses of every hand-out and a commit refused as a
/// conflict replace no connection.
#[test]
fn a_store_with_no_fault_replaces_no_connection() {
    let cold = Cold::start();
    let kinds = [&PLAIN_READER, &GATE_READER, &CHAIN_PREVIEW, &WRITER];
    let uses = |round: i64| {
        for kind in kinds {
            for slot in 0..kind.slots {
                let index = 10 * round + i64::try_from(slot).unwrap();
                assert_eq!((kind.run)(&cold.store, index), Ok(()), "{}", kind.name);
            }
        }
    };
    uses(0);
    assert_eq!(
        commit_domain(&cold.store, "a-second-domain-0", 0),
        Err(KernelError::Conflict),
        "a domain that exists is refused as a conflict"
    );
    uses(1);
    assert_eq!(cold.store.writer_replacements_for_test(), (0, 0));
    assert_eq!(cold.store.reader_replacements_for_test(), (0, 0));
}

/// W1 under contention: a bounded read that takes the second reader while the first is held marks the slot of the
/// reader it took, so the next bounded read on that reader serves.
#[test]
fn a_bounded_read_marks_the_slot_of_the_reader_it_took() {
    let cold = Cold::start();
    let held = std::sync::Barrier::new(2);
    let hold = Duration::from_secs(3);
    std::thread::scope(|scope| {
        scope.spawn(|| cold.store.hold_first_reader_for_test(&held, hold));
        held.wait();
        let holding = Instant::now();
        let whole = cold.zeros();
        assert_eq!(
            (CHAIN_PREVIEW.run)(&cold.store, 0),
            Err(KernelError::Io),
            "the preview over a log of zeros on the second reader"
        );
        cold.whole_again(&whole);
        assert_eq!(
            (CHAIN_PREVIEW.run)(&cold.store, 1),
            Ok(()),
            "the next preview on the second reader, the first still held"
        );
        assert!(
            holding.elapsed() < hold,
            "the first reader was free again before the second preview, so the test shows nothing"
        );
    });
}

/// A replaced connection is checked to be the held root's store file: with another directory that holds a copy of the
/// store put in the root's place, the replacements of the marked reader and of the marked writer are refused, their
/// uses answer as an unavailable store and no byte of either store is written, while the reader opened with the store
/// serves.
#[test]
fn a_replaced_connection_is_the_held_roots_store_file() {
    let cold = Cold::start();
    let whole = cold.zeros();
    assert_eq!(
        (PLAIN_READER.run)(&cold.store, 0),
        Err(KernelError::Io),
        "the read over a log of zeros on the first reader"
    );
    assert_eq!(
        (WRITER.run)(&cold.store, 0),
        Err(KernelError::Io),
        "the commit over a log of zeros"
    );
    cold.whole_again(&whole);
    let root = cold.parent.path().join("store");
    let moved = cold.parent.path().join("moved");
    std::fs::rename(&root, &moved).unwrap();
    std::fs::create_dir(&root).unwrap();
    let names = ["kernel.sqlite", "kernel.sqlite-wal"];
    for name in names {
        std::fs::copy(moved.join(name), root.join(name)).unwrap();
    }
    let bytes = || {
        [&root, &moved]
            .into_iter()
            .flat_map(|directory| names.map(|name| std::fs::read(directory.join(name)).unwrap()))
            .collect::<Vec<_>>()
    };
    let before = bytes();
    assert_eq!(
        (PLAIN_READER.run)(&cold.store, 1),
        Ok(()),
        "the second reader, opened with the store, serves"
    );
    assert_eq!(
        (PLAIN_READER.run)(&cold.store, 2),
        Err(KernelError::Io),
        "the first reader was replaced by a connection to another root's store"
    );
    assert_eq!(
        (WRITER.run)(&cold.store, 1),
        Err(KernelError::Io),
        "the writer was replaced by a connection to another root's store"
    );
    assert_eq!(cold.store.reader_replacements_for_test(), (1, 0));
    assert_eq!(cold.store.writer_replacements_for_test(), (1, 0));
    assert!(bytes() == before, "a refused replacement wrote to a store");
}
