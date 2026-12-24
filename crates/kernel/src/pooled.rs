//! The guard a pooled connection is handed out in, and the rule that replaces a connection that met wrong bytes.
//!
//! A connection that reads a page of wrong bytes from the store's log keeps that page after the log is whole
//! again: SQLite verifies the log's checksums when it recovers the log's index, which a connection that finds the
//! index whole does not run again, and it keeps the pages it holds until the store changes or a page leaves its
//! cache. [`crate::note_corrupt`] notes an engine error of the corrupt class on the calling thread; a
//! [`PooledConnection`] taken and returned on that thread moves the note into its slot's state, and the slot's next
//! hand-out replaces the connection first, at most once in each [`REPLACEMENT_INTERVAL`]. The rule sees
//! the class only where an engine error reaches that note: a statement on a pooled reader answers its error through
//! [`crate::map_sqlite`], through [`crate::map_sqlite_to_io`] where every engine error answers `Io`, or through a
//! mapping of its own that calls the note first. An error dropped without it leaves its connection in service until a
//! noted error meets the class.
//!
//! The note is the thread's, not the connection's: a guard out while another guard's use, or another store's use on
//! the same thread, meets the class is marked as well. Each such mark costs one needless replacement of its slot,
//! which answers as any replacement does. A restore takes the writer as it stands, installs new connections and
//! clears the slots' marks; a slot keeps the time of its last replacement.

use std::cell::Cell;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use rusqlite::Connection;

use super::KernelError;

/// The least time between two replacements of one slot: a store that keeps failing costs each slot one open in
/// each interval, not one for each failed use.
const REPLACEMENT_INTERVAL: Duration = Duration::from_secs(1);

thread_local! {
    /// How many engine errors of the corrupt class this thread has met. A count rather than a flag, so that a
    /// guard taken inside another guard's use leaves the outer guard's note in place.
    static CORRUPT_CLASS_ERRORS: Cell<u64> = const { Cell::new(0) };
}

/// Notes, for the calling thread, that an engine error of the corrupt class was met; [`crate::note_corrupt`] owns
/// which errors are of the class.
pub(crate) fn note_corrupt_class() {
    CORRUPT_CLASS_ERRORS.with(|count| count.set(count.get().wrapping_add(1)));
}

fn corrupt_class_errors() -> u64 {
    CORRUPT_CLASS_ERRORS.with(Cell::get)
}

/// What one pool slot remembers between its hand-outs. It is locked only while its connection's lock is held.
#[derive(Debug, Default)]
pub(crate) struct SlotState {
    /// A use of the slot's connection met an error of the corrupt class.
    marked: bool,
    /// When the slot's last replacement started, whether or not it put a connection into service.
    replaced_at: Option<Instant>,
}

impl SlotState {
    /// Clears the mark of a connection a restore displaced; the last replacement's time stands.
    pub(crate) fn clear_mark(&mut self) {
        self.marked = false;
    }
}

/// How many pooled connections have been handed back in this process, under [`HAND_BACK_GATE`]; [`HANDED_BACK`] is
/// signalled behind each. The count is the process's, not a store's: a hand-back of another store wakes a waiter,
/// which looks at its own pool again.
static HAND_BACK_GATE: Mutex<u64> = Mutex::new(0);
static HANDED_BACK: Condvar = Condvar::new();

/// The count of hand-backs so far, which a caller reads ahead of its look at a pool and passes to
/// [`await_hand_back`].
pub(crate) fn hand_backs() -> u64 {
    *HAND_BACK_GATE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/// Parks the thread until a pooled connection has been handed back since the count stood at `seen`, or `bound`
/// passes, whichever comes first. A hand-back behind the caller's reading of `seen` returns at once, so no hand-back
/// between the caller's look at the pool and this call is slept through.
pub(crate) fn await_hand_back(seen: u64, bound: Duration) {
    let count = HAND_BACK_GATE
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    drop(HANDED_BACK.wait_timeout_while(count, bound, |count| *count == seen));
}

/// Counts a hand-back and wakes the threads that wait for a pooled connection. A [`PooledConnection`] holds it as
/// its last field, so it runs behind the release of the connection's lock.
struct HandBack;

impl Drop for HandBack {
    fn drop(&mut self) {
        *HAND_BACK_GATE
            .lock()
            .unwrap_or_else(PoisonError::into_inner) += 1;
        HANDED_BACK.notify_all();
    }
}

/// A pooled connection, handed out under its slot's lock. Returned, it marks its slot where an error of the
/// corrupt class was noted on this thread while it was out, so it is returned on the thread that took it: the marker
/// keeps it from crossing threads whatever the lock's guard allows. Its `Debug` shows the connection alone, so the
/// slot's state is visible nowhere outside the kernel.
pub(crate) struct PooledConnection<'a> {
    connection: MutexGuard<'a, Connection>,
    slot: &'a Mutex<SlotState>,
    errors_at_take: u64,
    on_its_thread: std::marker::PhantomData<*const ()>,
    _handed_back: HandBack,
}

impl std::fmt::Debug for PooledConnection<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PooledConnection")
            .field("connection", &*self.connection)
            .finish_non_exhaustive()
    }
}

impl<'a> PooledConnection<'a> {
    /// Hands out `connection`. Where its slot is marked and the slot's last replacement started an interval ago
    /// or never, `replace` opens a new connection first, and the old one is dropped once the new one stands in its
    /// place; a `replace` that fails leaves the slot marked and its error is the use's answer. A marked slot
    /// replaced within the interval hands out the connection it holds.
    pub(crate) fn hand_out(
        mut connection: MutexGuard<'a, Connection>,
        slot: &'a Mutex<SlotState>,
        replace: impl FnOnce() -> Result<Connection, KernelError>,
    ) -> Result<Self, KernelError> {
        let mut state = slot.lock().unwrap_or_else(PoisonError::into_inner);
        if state.marked {
            let now = Instant::now();
            if state
                .replaced_at
                .is_none_or(|at| now.duration_since(at) >= REPLACEMENT_INTERVAL)
            {
                state.replaced_at = Some(now);
                *connection = replace()?;
                state.marked = false;
            }
        }
        drop(state);
        Ok(Self {
            connection,
            slot,
            errors_at_take: corrupt_class_errors(),
            on_its_thread: std::marker::PhantomData,
            _handed_back: HandBack,
        })
    }
}

impl std::ops::Deref for PooledConnection<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        &self.connection
    }
}

impl std::ops::DerefMut for PooledConnection<'_> {
    fn deref_mut(&mut self) -> &mut Connection {
        &mut self.connection
    }
}

impl Drop for PooledConnection<'_> {
    fn drop(&mut self) {
        if corrupt_class_errors() != self.errors_at_take {
            self.slot
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .marked = true;
        }
    }
}

/// How many replacements of one kind of slot started, and how many of them put a connection into service.
#[cfg(feature = "test-support")]
#[derive(Debug, Default)]
pub(crate) struct ReplacementCounters {
    started: std::sync::atomic::AtomicUsize,
    in_service: std::sync::atomic::AtomicUsize,
}

#[cfg(feature = "test-support")]
impl ReplacementCounters {
    /// Counts one replacement through `replace`, and counts it as in service where `replace` succeeds.
    pub(crate) fn count(
        &self,
        replace: impl FnOnce() -> Result<Connection, KernelError>,
    ) -> Result<Connection, KernelError> {
        use std::sync::atomic::Ordering;
        self.started.fetch_add(1, Ordering::SeqCst);
        let replaced = replace()?;
        self.in_service.fetch_add(1, Ordering::SeqCst);
        Ok(replaced)
    }

    /// The replacements started so far and those of them that put a connection into service.
    pub(crate) fn read(&self) -> (usize, usize) {
        use std::sync::atomic::Ordering;
        (
            self.started.load(Ordering::SeqCst),
            self.in_service.load(Ordering::SeqCst),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::corrupt_class_errors;
    use crate::KernelError;

    /// A limit stopped while a marked connection is replaced answers `Deadline` from both bounded hand-outs, with
    /// the replacement in service and its slot free: each old connection stops the limit when a replacement drops
    /// it, behind the hand-out's last poll for a lock.
    #[cfg(feature = "test-support")]
    #[test]
    fn a_limit_stopped_during_a_replacement_answers_deadline_on_both_bounded_hand_outs() {
        use crate::open::AcquireLimit;
        use std::sync::Arc;
        use std::sync::atomic::{AtomicBool, Ordering};
        struct StopOnDrop(Arc<AtomicBool>);
        impl Drop for StopOnDrop {
            fn drop(&mut self) {
                self.0.store(true, Ordering::SeqCst);
            }
        }
        let root = tempfile::tempdir().unwrap();
        let store = crate::KernelStore::open(root.path()).unwrap();
        let stop = Arc::new(AtomicBool::new(false));
        let mark = |connection: &rusqlite::Connection| {
            let stopper = StopOnDrop(Arc::clone(&stop));
            let never = move || std::ptr::eq(&raw const stopper, std::ptr::null());
            connection.progress_handler(1, Some(never)).unwrap();
            super::note_corrupt_class();
        };
        mark(&store.lock_writer().unwrap());
        mark(&store.lock_reader().unwrap());
        mark(&store.lock_reader().unwrap());
        let limit = || AcquireLimit::new(None, Some(Arc::clone(&stop)));
        let stopped = Err(KernelError::Deadline);
        assert_eq!(store.lock_writer_within(&limit()).map(drop), stopped);
        assert_eq!(store.writer_replacements_for_test(), (1, 1));
        stop.store(false, Ordering::SeqCst);
        assert_eq!(store.lock_reader_within(&limit()).map(drop), stopped);
        assert_eq!(store.reader_replacements_for_test(), (1, 1));
        let free = AcquireLimit::new(None, None);
        assert!(store.lock_writer_within(&free).is_ok() && store.lock_reader_within(&free).is_ok());
    }

    /// A restore takes the writer as it stands and clears the marks of the connections it displaces: the restore
    /// and the hand-outs behind it start no replacement. It records the store file it installed, so connections
    /// marked behind it are replaced.
    #[cfg(all(unix, feature = "test-support"))]
    #[test]
    fn a_restore_replaces_no_connection_and_leaves_none_marked() {
        use std::os::unix::fs::PermissionsExt as _;
        let (root, destination) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        std::fs::set_permissions(destination.path(), std::fs::Permissions::from_mode(0o700))
            .unwrap();
        let store = crate::KernelStore::open(root.path()).unwrap();
        let request = crate::BackupRequest {
            destination_directory: destination.path().to_path_buf(),
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(30),
            capture_pin_expires_at: None,
        };
        let backup = store.backup(request).unwrap();
        let mark = || {
            let _writer = store.lock_writer().unwrap();
            let _readers = [store.lock_reader().unwrap(), store.lock_reader().unwrap()];
            super::note_corrupt_class();
        };
        let replaced = || {
            drop(store.lock_writer().unwrap());
            drop([store.lock_reader().unwrap(), store.lock_reader().unwrap()]);
            let readers = store.reader_replacements_for_test();
            [store.writer_replacements_for_test(), readers]
        };
        mark();
        store.restore(&backup.destination_path).unwrap();
        assert_eq!(replaced(), [(0, 0), (0, 0)]);
        mark();
        assert_eq!(replaced(), [(1, 1), (2, 2)]);
    }

    /// A guard taken inside another guard's use, behind the error that use met, leaves the outer guard's note in
    /// place: the outer slot is marked and replaced at its next hand-out, and the inner guard's slot is not.
    #[cfg(feature = "test-support")]
    #[test]
    fn a_guard_taken_inside_another_guards_use_leaves_the_outer_note() {
        let root = tempfile::tempdir().unwrap();
        let store = crate::KernelStore::open(root.path()).unwrap();
        {
            let _outer = store.lock_writer().unwrap();
            super::note_corrupt_class();
            drop(store.lock_reader().unwrap());
        }
        drop(store.lock_writer().unwrap());
        drop([store.lock_reader().unwrap(), store.lock_reader().unwrap()]);
        assert_eq!(store.writer_replacements_for_test(), (1, 1));
        assert_eq!(store.reader_replacements_for_test(), (0, 0));
    }

    /// The gap is each slot's own, read from its state: a marked slot whose last replacement started 900 ms ago
    /// hands out the connection it holds and keeps that replacement's time, so that hand-outs inside the interval
    /// put off no replacement, and one whose last replacement started a second ago is replaced.
    #[test]
    fn a_marked_slot_is_replaced_a_second_behind_its_last_replacement_and_not_before() {
        use super::{PooledConnection, SlotState};
        use std::time::{Duration, Instant};
        let memory = || rusqlite::Connection::open_in_memory().map_err(|_| KernelError::Io);
        let connection = std::sync::Mutex::new(memory().unwrap());
        for (ago, replaced) in [(900, false), (1_000, true)] {
            let last = Instant::now().checked_sub(Duration::from_millis(ago));
            let slot = std::sync::Mutex::new(SlotState {
                marked: true,
                replaced_at: Some(last.expect("a clock a second old")),
            });
            let mut started = false;
            let replace = || {
                started = true;
                memory()
            };
            drop(PooledConnection::hand_out(connection.lock().unwrap(), &slot, replace).unwrap());
            assert_eq!(started, replaced, "a slot last replaced {ago} ms ago");
            let kept = slot.into_inner().unwrap().replaced_at == last;
            assert_eq!(kept, !replaced, "the time of a slot replaced {ago} ms ago");
        }
    }

    /// A wait for a hand-back ends when a pooled connection is handed back, also where the hand-back came between
    /// the waiter's reading of the count and its wait. Both waits carry a bound of 30 s and must end inside 10 s:
    /// a wait that sleeps its bound out, as the pool's bounded hand-outs slept each millisecond's poll, fails the
    /// first, and a wait that parks without the count fails the second.
    #[test]
    fn a_wait_for_a_hand_back_ends_at_the_hand_back() {
        use super::{PooledConnection, SlotState, await_hand_back, hand_backs};
        use std::time::{Duration, Instant};
        let memory = || rusqlite::Connection::open_in_memory().map_err(|_| KernelError::Io);
        let connection = std::sync::Mutex::new(memory().unwrap());
        let slot = std::sync::Mutex::new(SlotState::default());
        let out = PooledConnection::hand_out(connection.lock().unwrap(), &slot, memory).unwrap();
        let seen = hand_backs();
        let waited = std::thread::scope(|scope| {
            let waiter = scope.spawn(|| {
                let began = Instant::now();
                await_hand_back(seen, Duration::from_secs(30));
                began.elapsed()
            });
            std::thread::sleep(Duration::from_millis(20));
            drop(out);
            waiter.join().unwrap()
        });
        assert!(
            waited < Duration::from_secs(10),
            "the wait ended after {waited:?}"
        );

        let began = Instant::now();
        await_hand_back(seen, Duration::from_secs(30));
        let waited = began.elapsed();
        assert!(
            waited < Duration::from_secs(10),
            "the wait behind the hand-back ended after {waited:?}"
        );
    }

    fn engine_error(code: std::ffi::c_int) -> rusqlite::Error {
        rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None)
    }

    /// The class is `SQLITE_CORRUPT` with its extended codes and `SQLITE_NOTADB`, each answered `Io` and noted once;
    /// a constraint, a busy or locked database, an interrupt and an I/O error are answered as before and noted not
    /// at all. The mapping that answers `Io` alone, the repair's, which keeps an interrupt's `Deadline`, and the
    /// artifact reads', which answers an unavailable reference, note the same codes. An error that holds no engine
    /// code, as a query that returned no row, is noted by none of them.
    #[test]
    fn the_mapping_notes_the_corrupt_class_alone() {
        use crate::applicability::repair::scan_error;
        use crate::cas::{ArtifactErrorKind, read::metadata_unavailable};
        use rusqlite::ffi;
        fn noted_by<T>(map: fn(rusqlite::Error) -> T, code: std::ffi::c_int) -> (T, u64) {
            let before = corrupt_class_errors();
            (map(engine_error(code)), corrupt_class_errors() - before)
        }
        for (code, answer, noted) in [
            (ffi::SQLITE_CORRUPT, KernelError::Io, 1),
            (ffi::SQLITE_CORRUPT_INDEX, KernelError::Io, 1),
            (ffi::SQLITE_NOTADB, KernelError::Io, 1),
            (ffi::SQLITE_CONSTRAINT, KernelError::Conflict, 0),
            (ffi::SQLITE_BUSY, KernelError::Busy, 0),
            (ffi::SQLITE_LOCKED, KernelError::Busy, 0),
            (ffi::SQLITE_INTERRUPT, KernelError::Deadline, 0),
            (ffi::SQLITE_IOERR, KernelError::Io, 0),
        ] {
            let before = corrupt_class_errors();
            assert_eq!(crate::map_sqlite(engine_error(code)), answer, "code {code}");
            assert_eq!(corrupt_class_errors() - before, noted, "code {code}");
            let to_io = noted_by(crate::map_sqlite_to_io, code);
            assert_eq!(to_io, (KernelError::Io, noted), "code {code}, to `Io`");
            let scanned = match code {
                ffi::SQLITE_INTERRUPT => KernelError::Deadline,
                _ => KernelError::Io,
            };
            let scan = noted_by(scan_error, code);
            assert_eq!(scan, (scanned, noted), "code {code}, in the repair");
            let artifact = noted_by(|error| metadata_unavailable(error).kind(), code);
            let unavailable = (ArtifactErrorKind::ReferenceUnavailable, noted);
            assert_eq!(artifact, unavailable, "code {code}, in an artifact read");
        }
        let before = corrupt_class_errors();
        let no_row = || rusqlite::Error::QueryReturnedNoRows;
        assert_eq!(crate::map_sqlite(no_row()), KernelError::Io);
        assert_eq!(crate::map_sqlite_to_io(no_row()), KernelError::Io);
        assert_eq!(scan_error(no_row()), KernelError::Io);
        let artifact = metadata_unavailable(no_row()).kind();
        assert_eq!(artifact, ArtifactErrorKind::ReferenceUnavailable);
        assert_eq!(corrupt_class_errors(), before, "no engine code");
    }
}
