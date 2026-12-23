//! Whether the store's last intent commit was refused for storage, and since when.
//!
//! The kernel's two mappings of an engine error, `map_sqlite` and `map_sqlite_to_io`, fold a full device and an input
//! or output error into one answer, so `note` keeps which of the two it was, for the calling thread, ahead of that fold.
//! `KernelStore::watch_commit` runs one intent commit, reads the note behind the transaction's end and keeps the
//! state. Every other write of the store runs outside it and changes nothing. The state lives in the process alone.
//!
//! A statement of a caller's closure whose error passes neither mapping notes nothing.

use std::cell::Cell;
use std::sync::{Mutex, OnceLock, PoisonError};

use rusqlite::ffi::ErrorCode;

use crate::{CommitReceipt, KernelError, KernelStore, current_time_ms};

/// Why the store's files refused a commit, by the engine's code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageRefusal {
    /// The engine found the device full.
    NoSpace,
    /// The engine met an input or output error; an exhausted quota is one.
    IoError,
}

impl StorageRefusal {
    /// The word of the wire and of the daemon's log.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::NoSpace => "no_space",
            Self::IoError => "io_error",
        }
    }
}

/// The intent commits refused for storage since the last one that landed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefusedCommits {
    /// The cause of the last of them.
    pub cause: StorageRefusal,
    pub count: u64,
    /// When the first of them was refused, in milliseconds since the Unix epoch.
    pub first_at_ms: i64,
}

/// A change of the state that the store's observer is told of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitTransition {
    /// A commit was refused for storage, the first since one landed.
    Refused(RefusedCommits),
    /// A commit landed behind these.
    Landed(RefusedCommits),
}

type Observer = Box<dyn Fn(&KernelStore, CommitTransition) + Send + Sync>;

#[derive(Default)]
pub(crate) struct CommitRefusals {
    /// Locked for a read or a change of the value alone, never across a statement or the observer.
    standing: Mutex<Option<RefusedCommits>>,
    observer: OnceLock<Observer>,
}

thread_local! {
    /// The first storage error an engine statement met on this thread since a commit's watch began.
    static NOTED: Cell<Option<StorageRefusal>> = const { Cell::new(None) };
}

/// Notes `error` for the calling thread where the engine names a full device or an input or output error.
pub(crate) fn note(error: &rusqlite::Error) {
    let refusal = match error.sqlite_error_code() {
        Some(ErrorCode::DiskFull) => StorageRefusal::NoSpace,
        Some(ErrorCode::SystemIoFailure) => StorageRefusal::IoError,
        _ => return,
    };
    NOTED.set(NOTED.get().or(Some(refusal)));
}

/// Runs `work`, whose storage errors are none of the watched commit's.
pub(crate) fn unnoted<T>(work: impl FnOnce() -> T) -> T {
    let noted = NOTED.get();
    let done = work();
    NOTED.set(noted);
    done
}

impl KernelStore {
    /// The intent commits refused for storage since the last one that landed, `None` where there is none. A replayed
    /// receipt and a commit refused for another reason leave it as it is. Reads memory alone.
    pub fn refused_commits(&self) -> Option<RefusedCommits> {
        *self
            .commit_refusals
            .standing
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Gives the store the one observer of its [`CommitTransition`]s; a later call changes nothing. The committing
    /// thread calls it behind the transaction's end and under the store's writer lock, so it sees the transitions in
    /// order, must not write to the store, and must not wait.
    pub fn observe_refused_commits(
        &self,
        observer: impl Fn(&KernelStore, CommitTransition) + Send + Sync + 'static,
    ) {
        let _ = self.commit_refusals.observer.set(Box::new(observer));
    }

    /// Runs one intent commit, whose transaction has ended when `commit` returns, and keeps the state from its end.
    pub(crate) fn watch_commit(
        &self,
        commit: impl FnOnce() -> Result<CommitReceipt, KernelError>,
    ) -> Result<CommitReceipt, KernelError> {
        NOTED.set(None);
        let ended = commit();
        let noted = NOTED.take();
        let transition = {
            let mut standing = self
                .commit_refusals
                .standing
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            match (&ended, noted) {
                (Ok(receipt), _) if !receipt.replayed => {
                    standing.take().map(CommitTransition::Landed)
                }
                (Err(_), Some(cause)) => {
                    let refused = RefusedCommits {
                        cause,
                        count: standing.map_or(0, |before| before.count).saturating_add(1),
                        first_at_ms: standing
                            .map_or_else(current_time_ms, |before| before.first_at_ms),
                    };
                    let first = standing.replace(refused).is_none();
                    first.then_some(CommitTransition::Refused(refused))
                }
                _ => None,
            }
        };
        if let (Some(transition), Some(observer)) =
            (transition, self.commit_refusals.observer.get())
        {
            observer(self, transition);
        }
        ended
    }
}

#[cfg(test)]
mod tests {
    use super::{StorageRefusal, unnoted};
    use crate::{KernelStore, map_sqlite, map_sqlite_to_io};
    use rusqlite::ffi;

    fn engine_error(code: std::ffi::c_int) -> rusqlite::Error {
        rusqlite::Error::SqliteFailure(ffi::Error::new(code), None)
    }

    /// Both mappings keep the class of a storage error and of no other, the first error of a commit gives its cause,
    /// and an error of the settling write gives none.
    #[test]
    fn a_commits_cause_is_its_first_storage_error() {
        let root = tempfile::tempdir().unwrap();
        for (code, cause) in [
            (ffi::SQLITE_FULL, Some(StorageRefusal::NoSpace)),
            (ffi::SQLITE_IOERR, Some(StorageRefusal::IoError)),
            (ffi::SQLITE_IOERR_WRITE, Some(StorageRefusal::IoError)),
            (ffi::SQLITE_CORRUPT, None),
            (ffi::SQLITE_READONLY, None),
            (ffi::SQLITE_CONSTRAINT, None),
            (ffi::SQLITE_BUSY, None),
        ] {
            for map in [map_sqlite, map_sqlite_to_io] {
                let store = KernelStore::open(root.path()).unwrap();
                let refused = store.watch_commit(|| {
                    let first = map(engine_error(code));
                    if cause.is_some() {
                        let _ = map_sqlite(engine_error(ffi::SQLITE_FULL));
                        let _ = map_sqlite(engine_error(ffi::SQLITE_IOERR));
                    }
                    let _ = unnoted(|| map_sqlite(engine_error(ffi::SQLITE_IOERR)));
                    Err(first)
                });
                assert!(refused.is_err());
                let noted = store.refused_commits().map(|refused| refused.cause);
                assert_eq!(noted, cause, "code {code}");
            }
        }
    }
}
