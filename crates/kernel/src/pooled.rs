//! The guard a pooled connection is handed out in, and the rule that replaces a connection that met wrong bytes.
//!
//! A connection that reads a page of wrong bytes from the store's log keeps that page after the log is whole
//! again: SQLite verifies the log's checksums when it recovers the log, which a connection already open does not
//! run again, and it keeps the pages it holds until the store changes or a page leaves its cache. [`crate::map_sqlite`]
//! notes an engine error of the corrupt class on the calling thread; a [`PooledConnection`] taken and returned on that
//! thread moves the note into its slot's state, and the slot's next hand-out replaces the connection first, at most
//! once in each [`REPLACEMENT_INTERVAL`].
//!
//! The note is the thread's, not the connection's: a guard out while another guard's use, or another store's use on
//! the same thread, meets the class is marked as well, and a restore installs new connections and leaves the marks
//! in place. Each such mark costs one needless replacement of its slot, which answers as any replacement does.

use std::cell::Cell;
use std::sync::{Mutex, MutexGuard, PoisonError};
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

/// Notes, for the calling thread, that an engine error of the corrupt class reached the kernel's error mapping.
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

/// A pooled connection, handed out under its slot's lock. Returned, it marks its slot where an error of the
/// corrupt class reached the kernel's mapping on this thread while it was out. Its `Debug` shows the connection
/// alone, so the slot's state is visible nowhere outside the kernel.
pub(crate) struct PooledConnection<'a> {
    connection: MutexGuard<'a, Connection>,
    slot: &'a Mutex<SlotState>,
    errors_at_take: u64,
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

    fn engine_error(code: std::ffi::c_int) -> rusqlite::Error {
        rusqlite::Error::SqliteFailure(rusqlite::ffi::Error::new(code), None)
    }

    /// The class is `SQLITE_CORRUPT` with its extended codes and `SQLITE_NOTADB`, each answered `Io` and noted once;
    /// a constraint, a busy lock and an I/O error are answered as before and noted not at all.
    #[test]
    fn the_mapping_notes_the_corrupt_class_alone() {
        use rusqlite::ffi;
        for (code, answer, noted) in [
            (ffi::SQLITE_CORRUPT, KernelError::Io, 1),
            (ffi::SQLITE_CORRUPT_INDEX, KernelError::Io, 1),
            (ffi::SQLITE_NOTADB, KernelError::Io, 1),
            (ffi::SQLITE_CONSTRAINT, KernelError::Conflict, 0),
            (ffi::SQLITE_BUSY, KernelError::Busy, 0),
            (ffi::SQLITE_IOERR, KernelError::Io, 0),
        ] {
            let before = corrupt_class_errors();
            assert_eq!(crate::map_sqlite(engine_error(code)), answer, "code {code}");
            assert_eq!(corrupt_class_errors() - before, noted, "code {code}");
        }
    }
}
