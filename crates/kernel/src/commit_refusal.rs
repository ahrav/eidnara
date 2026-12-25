//! Whether an intent commit was refused for storage since the last one that landed, and since when.
//!
//! The kernel's two mappings of an engine error, `map_sqlite` and `map_sqlite_to_io`, fold a full device and an input
//! or output error into one answer, so `note` keeps the engine's error, for the calling thread, ahead of that fold.
//! `KernelStore::watch_commit` runs one intent commit, reads the note behind the transaction's end and keeps the
//! state, in the process alone. An artifact ingest reads the note behind its own commit too, by `noted`. Every other
//! write of the store runs outside the watch and changes nothing, an artifact ingest's and a purge's writes ahead of
//! their intent commit among them.
//!
//! A statement of a commit's closure whose error passes neither mapping notes nothing; some of the crate's own artifact
//! ingest, artifact deletion and scope lookup are such. The note is the thread's and names no store: a closure's storage
//! error on another connection that refuses the commit counts too. A closure that handled such an error and refused for
//! another reason, or committed to a second store, would mislead it; none here does, and the daemon opens one store.

use std::cell::Cell;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Mutex, OnceLock, PoisonError};

use rusqlite::ffi::{self, ErrorCode};
use rustix::process::{Resource, getrlimit};

use crate::{CommitReceipt, KernelError, KernelStore, current_time_ms};

/// Why the store's files refused a commit, by the engine's code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StorageRefusal {
    /// The engine found the device full.
    NoSpace,
    /// The engine met an input or output error; an exhausted quota is one, and so is a full device that it meets at a
    /// sync of its log or while it extends the log's index.
    IoError,
}

impl StorageRefusal {
    fn of(error: ffi::Error) -> Option<Self> {
        match error.code {
            ErrorCode::DiskFull => Some(Self::NoSpace),
            ErrorCode::SystemIoFailure => Some(Self::IoError),
            _ => None,
        }
    }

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

/// Takes the transition, and whether the artifact store is latched as it is told.
type Observer = Box<dyn Fn(CommitTransition, bool) + Send + Sync>;

#[derive(Default)]
pub(crate) struct CommitRefusals {
    /// Locked for a read or a change of the value alone, never across a statement or the observer.
    standing: Mutex<Option<RefusedCommits>>,
    observer: OnceLock<Observer>,
}

thread_local! {
    /// The first storage error an engine statement met on this thread since a commit's watch began.
    static NOTED: Cell<Option<Noted>> = const { Cell::new(None) };
}

/// A storage error as an engine statement met it, with the process's soft file-size limit read then: the engine's code
/// does not name the limit, and it can be lifted behind the error.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Noted {
    pub(crate) error: ffi::Error,
    pub(crate) file_size_limit: Option<u64>,
}

impl Noted {
    /// `None` where the engine names neither a full device nor an input or output error.
    pub(crate) fn of(error: &rusqlite::Error) -> Option<Self> {
        let error = *error.sqlite_error()?;
        StorageRefusal::of(error)?;
        let file_size_limit = getrlimit(Resource::Fsize).current;
        Some(Self {
            error,
            file_size_limit,
        })
    }
}

/// Notes `error` for the calling thread where the engine names a full device or an input or output error.
pub(crate) fn note(error: &rusqlite::Error) {
    NOTED.set(NOTED.get().or_else(|| Noted::of(error)));
}

/// The first storage error of the last watched commit on this thread, for a caller that asks directly behind it.
pub(crate) fn noted() -> Option<Noted> {
    NOTED.get()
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
    /// thread calls it behind the transaction's end and under the store's writer lock, with whether the artifact store
    /// is latched then, so it sees the transitions in order, must not write to the store, wait or panic. A panic that
    /// unwinds loses its report alone, and the commit's own answer stands; where a panic aborts, the process ends.
    pub fn observe_refused_commits(
        &self,
        observer: impl Fn(CommitTransition, bool) + Send + Sync + 'static,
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
        let noted = noted().and_then(|noted| StorageRefusal::of(noted.error));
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
                    let first = standing.is_none();
                    let refused = standing.get_or_insert_with(|| RefusedCommits {
                        cause,
                        count: 0,
                        first_at_ms: current_time_ms(),
                    });
                    refused.cause = cause;
                    refused.count += 1;
                    first.then_some(CommitTransition::Refused(*refused))
                }
                _ => None,
            }
        };
        if let (Some(transition), Some(observer)) =
            (transition, self.commit_refusals.observer.get())
        {
            let latched = self.artifact_ingestion_fail_closed();
            // A commit of the observer's own on another store leaves this commit's note in place.
            let told = unnoted(|| catch_unwind(AssertUnwindSafe(|| observer(transition, latched))));
            // A payload's own drop can panic, so it is left undropped.
            let _ = told.map_err(std::mem::forget);
        }
        ended
    }
}

#[cfg(test)]
mod tests {
    use super::{StorageRefusal, noted, unnoted};
    use crate::{CommitReceipt, KernelStore, map_sqlite, map_sqlite_to_io};
    use rusqlite::ffi;
    use std::sync::{Arc, Mutex};

    fn engine_error(code: std::ffi::c_int) -> rusqlite::Error {
        rusqlite::Error::SqliteFailure(ffi::Error::new(code), None)
    }

    /// Both mappings keep the class of a storage error and of no other, the first storage error of a commit gives its
    /// cause, also behind an error of another class, and an error met under `unnoted` gives none.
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
                    let _ = map(engine_error(ffi::SQLITE_CONSTRAINT));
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

    /// The observer is told at each end of a run whether the artifact store is latched at that call: the second run's
    /// landing commit latches it inside its own call, behind that run's refusal. A constant in the latch's place, a
    /// latch read ahead of the commit and one kept from the run's first refusal fail here.
    #[test]
    fn the_observer_is_told_whether_the_artifact_store_is_latched_at_its_call() {
        let root = tempfile::tempdir().unwrap();
        let store = KernelStore::open(root.path()).unwrap();
        let told = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&told);
        store.observe_refused_commits(move |_, latched| seen.lock().unwrap().push(latched));
        let run = |latches: bool| {
            let refused = store.watch_commit(|| Err(map_sqlite(engine_error(ffi::SQLITE_FULL))));
            assert!(refused.is_err());
            let landed = store.watch_commit(|| {
                if latches {
                    store.latch_cas_failure();
                }
                Ok(CommitReceipt {
                    commit_seq: 1,
                    result: String::new(),
                    replayed: false,
                })
            });
            assert!(landed.is_ok());
        };
        run(false);
        run(true);
        run(false);
        let latched = [false, false, false, true, true, true];
        assert_eq!(*told.lock().unwrap(), latched);
    }

    /// A commit that the observer runs on another store leaves the note of the refused commit, which the ingest behind
    /// it reads for its retry.
    #[test]
    fn a_commit_of_the_observer_on_another_store_leaves_the_refused_commits_note() {
        let (root, elsewhere) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let store = KernelStore::open(root.path()).unwrap();
        let other = KernelStore::open(elsewhere.path()).unwrap();
        let landed = Arc::new(Mutex::new(false));
        let seen = Arc::clone(&landed);
        store.observe_refused_commits(move |_, _| {
            let intent = crate::CommitIntent {
                producer: "test".to_string(),
                operation_key: "other".to_string(),
                request_digest: "a".repeat(64),
                actor: "test".to_string(),
                cause: "proof".to_string(),
            };
            *seen.lock().unwrap() = other.commit(intent, |_| Ok(String::new())).is_ok();
        });
        let refused = store.watch_commit(|| Err(map_sqlite(engine_error(ffi::SQLITE_FULL))));
        assert!(refused.is_err() && *landed.lock().unwrap());
        let noted = noted().map(|noted| noted.error.extended_code);
        assert_eq!(noted, Some(ffi::SQLITE_FULL));
    }
}
