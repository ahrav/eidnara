//! The daemon's connection to the disposable `search.sqlite` projection.
//! The retrieval crate owns the schema and pure mutations.
//! This module owns file placement, the fenced writer, query-only reads,
//! connection checks, and owner-only permissions.
//!
//! This module does not rebuild, delete, or migrate the projection.
//! Lifecycle state, recovery authorization, and replacement selection belong
//! outside this disposable database.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

use retrieval::batch::{BatchBounds, BatchOutcome, BatchStatus, ProjectionBatch};
use retrieval::{BASELINE, ProjectionError};
use storage::{
    GuardedConn, Isolation, SqliteStore, StorageBackend, StorageDescriptor, StoreError, open_sqlite,
};

use crate::request_budget::SharedBudget;
use crate::search_writer::{Quarantine, QuarantineKind};

/// The page cache the projection connection is allowed, in KiB.
pub const CACHE_KIB: u32 = 8 * 1024;
/// The bytes of the database file the projection connection may memory-map (`PRAGMA mmap_size`).
/// A one-million-occurrence projection exceeds the bundled library's default 0x7fff0000-byte cap, so the connection's memory-mapping limit is 16 GiB.
/// `.cargo/config.toml` sets the library's compile-time memory-mapping cap to 16 GiB.
pub const MMAP_BYTES: i64 = 0x4_0000_0000;
/// Pages SQLite may hold in memory for one transient index or sort.
const TEMP_STORE_MEMORY: &str = "MEMORY";
/// The suffixes SQLite appends to a database's whole file name for its write-ahead log, shared-memory index, and rollback journal.
pub const JOURNAL_SUFFIXES: [&str; 3] = ["-wal", "-shm", "-journal"];

/// `path` with `suffix` appended to its whole file name, as SQLite names a database's sidecars; `Path::with_extension` would replace the extension instead.
pub fn sidecar_path(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// What the opened connection was verified to be.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectionFacts {
    pub journal_mode: String,
    /// `PRAGMA synchronous`: 2 is FULL.
    pub synchronous: i64,
    pub foreign_keys: bool,
    /// Negative: KiB of page cache.
    pub cache_size: i64,
    pub temp_store: i64,
    /// `PRAGMA mmap_size` in bytes.
    pub mmap_size: i64,
    /// The engine that answered the FTS5 probe; a build without FTS5 or without the lexical tokenizer never reaches this.
    pub engine: retrieval::lexical::EngineIdentity,
}

#[derive(Debug, thiserror::Error)]
pub enum SearchProjectionError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Projection(#[from] ProjectionError),
    #[error("search.sqlite connection is not in the required state: {0}")]
    Connection(String),
    #[error("the search projection is quarantined: {}", .0.detail)]
    Quarantined(Quarantine),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum StoreFailure {
    Deadline,
    Rejected,
    Integrity,
    Unknown,
}

pub(crate) fn classify_store_failure(error: &StoreError) -> StoreFailure {
    match error {
        StoreError::Deadline => StoreFailure::Deadline,
        StoreError::Baseline(_)
        | StoreError::OtherBaseline { .. }
        | StoreError::FenceCorrupt { .. }
        | StoreError::FenceMissing
        | StoreError::FenceExhausted { .. } => StoreFailure::Integrity,
        StoreError::Fenced { .. } => StoreFailure::Rejected,
        StoreError::Lease(_)
        | StoreError::UnsupportedBackend(_)
        | StoreError::Backend(_)
        | StoreError::Damaged { .. }
        | StoreError::Io(_)
        | StoreError::DurabilityUnknown(_) => StoreFailure::Unknown,
    }
}

/// `<data_home>/search/search.sqlite`.
fn search_database_path(data_home: &Path) -> PathBuf {
    data_home.join("search").join("search.sqlite")
}

/// The descriptor the projection at `data_home` opens under. The storage lease and fence key derive from it, so every operation on the family, opening it or deleting it, must present this same descriptor to contend for the same lease.
///
/// # Errors
///
/// Returns [`StoreError::Io`] when the path is not valid UTF-8.
pub(crate) fn search_descriptor(data_home: &Path) -> Result<StorageDescriptor, StoreError> {
    let path = search_database_path(data_home);
    Ok(StorageDescriptor {
        module_id: "eidnara".to_string(),
        storage_namespace: "search-projection".to_string(),
        isolation: Isolation::Module,
        backend: StorageBackend::Sqlite {
            path: path
                .to_str()
                .ok_or_else(|| {
                    StoreError::Io(std::io::Error::new(
                        std::io::ErrorKind::InvalidInput,
                        "search projection path is not valid UTF-8",
                    ))
                })?
                .to_owned(),
        },
    })
}

pub struct SearchProjection {
    store: SqliteStore,
    path: PathBuf,
    /// Shares one quarantine among the projection's writers.
    quarantine: Mutex<Option<Quarantine>>,
    quarantined: AtomicBool,
}

impl SearchProjection {
    /// Opens `<data_home>/search/search.sqlite` with the storage lease and fence.
    /// A missing file is created; a pristine file receives the retrieval baseline.
    /// An existing initialized file must match the baseline.
    /// The connection's pragmas are pinned and verified.
    /// On Unix, storage keeps the directory, database, and journals owner-only.
    ///
    /// Call [`retrieval::install_identity`] separately with the expected identity.
    /// Opening does not establish projection compatibility or completeness.
    /// A successful open does not authorize serving search.
    ///
    /// # Errors
    ///
    /// Returns [`SearchProjectionError::Store`] on storage or pragma access errors.
    /// A baseline mismatch is a storage error.
    /// Returns [`SearchProjectionError::Connection`] on pragma value mismatches.
    pub fn open(data_home: &Path) -> Result<Self, SearchProjectionError> {
        let path = search_database_path(data_home);
        let descriptor = search_descriptor(data_home)?;
        let store = open_sqlite(&descriptor, BASELINE)?;
        let projection = Self {
            store,
            path,
            quarantine: Mutex::new(None),
            quarantined: AtomicBool::new(false),
        };
        projection.pin_connection()?;
        projection.verify_connection()?;
        Ok(projection)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn quarantine(&self) -> Option<Quarantine> {
        if !self.quarantined.load(Ordering::Acquire) {
            return None;
        }
        self.quarantine
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clone()
    }

    /// The shared quarantine state preserves the first cause so every writer
    /// returns the same [`Quarantine`].
    pub(crate) fn enter_quarantine(
        &self,
        kind: QuarantineKind,
        error: &dyn std::fmt::Display,
    ) -> Quarantine {
        let quarantine = self.publish_quarantine_intent(kind, error);
        self.synchronize_quarantine(quarantine)
    }

    pub(crate) fn publish_quarantine_intent(
        &self,
        kind: QuarantineKind,
        error: &dyn std::fmt::Display,
    ) -> Quarantine {
        let mut state = self
            .quarantine
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let quarantine = state
            .get_or_insert_with(|| Quarantine::new(kind, error))
            .clone();
        self.quarantined.store(true, Ordering::Release);
        quarantine
    }

    pub(crate) fn synchronize_quarantine(&self, quarantine: Quarantine) -> Quarantine {
        // Wait for active transactions so their final quarantine checks can roll back their writes.
        let _ = self.store.with_conn_unfenced(|_| Ok(()));
        quarantine
    }

    pub(crate) fn acknowledgement_guard(&self) -> Option<MutexGuard<'_, Option<Quarantine>>> {
        let state = self
            .quarantine
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        if state.is_some() { None } else { Some(state) }
    }

    /// Forces quarantine without constructing a storage failure, so tests can
    /// place the state change at an exact writer boundary.
    #[cfg(feature = "test-support")]
    pub fn enter_quarantine_for_test(
        &self,
        kind: QuarantineKind,
        error: &dyn std::fmt::Display,
    ) -> Quarantine {
        self.enter_quarantine(kind, error)
    }

    /// Bounds the page cache and keeps transient sort and index storage in
    /// memory, where the bound applies, rather than in unowned temp files.
    /// `secure_delete` has SQLite zero every page and cell that it frees, as
    /// the Kernel's store and the Memory Store have it, so a row that a
    /// cleanup reclaims leaves no bytes behind it in the file.
    fn pin_connection(&self) -> Result<(), SearchProjectionError> {
        self.store.with_conn_unfenced(|conn| {
            conn.pragma_update(None, "cache_size", -i64::from(CACHE_KIB))?;
            conn.pragma_update(None, "temp_store", TEMP_STORE_MEMORY)?;
            conn.pragma_update(None, "mmap_size", MMAP_BYTES)?;
            conn.pragma_update(None, "secure_delete", "ON")?;
            Ok(())
        })?;
        Ok(())
    }

    /// Changes one connection pragma so a test can watch the verification
    /// refuse the state it names.
    #[cfg(feature = "test-support")]
    pub fn set_pragma_for_test(&self, pragma: &str, value: i64) {
        self.store
            .with_conn_unfenced(|conn| conn.pragma_update(None, pragma, value))
            .expect("pragma update");
    }

    /// Closes the connection and returns the path with the database lease still held, so nothing else opens the file until the lease is dropped.
    pub fn close(self) -> (PathBuf, Option<lease::HeldFileLease>) {
        let SearchProjection { store, path, .. } = self;
        (path, store.close())
    }

    /// Runs `PRAGMA wal_checkpoint(TRUNCATE)` outside any transaction and returns SQLite's `(busy, wal_frames, checkpointed_frames)`.
    ///
    /// # Errors
    ///
    /// Returns [`SearchProjectionError::Store`] when the connection is unavailable or the pragma fails; [`StoreError::Deadline`] inside it when `deadline` passed before the checkpoint returned.
    pub fn checkpoint_truncate(
        &self,
        deadline: Instant,
    ) -> Result<(i64, i64, i64), SearchProjectionError> {
        Ok(self.store.with_conn_unfenced_within(deadline, |conn| {
            conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
        })?)
    }

    /// Reads the connection state and refuses anything but a crash-safe,
    /// constraint-enforcing, bounded connection.
    pub fn verify_connection(&self) -> Result<ConnectionFacts, SearchProjectionError> {
        let engine = self
            .store
            .with_conn(|conn| Ok(retrieval::lexical::probe_engine(conn)))??;
        let facts = self.store.with_conn_unfenced(|conn| {
            Ok(ConnectionFacts {
                journal_mode: conn.query_row("PRAGMA journal_mode", [], |row| row.get(0))?,
                synchronous: conn.query_row("PRAGMA synchronous", [], |row| row.get(0))?,
                foreign_keys: conn.query_row("PRAGMA foreign_keys", [], |row| row.get(0))?,
                cache_size: conn.query_row("PRAGMA cache_size", [], |row| row.get(0))?,
                temp_store: conn.query_row("PRAGMA temp_store", [], |row| row.get(0))?,
                mmap_size: conn.query_row("PRAGMA mmap_size", [], |row| row.get(0))?,
                engine,
            })
        })?;
        // 2 is FULL for synchronous and MEMORY for temp_store.
        let expectations: [(&str, bool, String); 6] = [
            (
                "journal_mode",
                facts.journal_mode.eq_ignore_ascii_case("wal"),
                facts.journal_mode.clone(),
            ),
            (
                "synchronous",
                facts.synchronous == 2,
                facts.synchronous.to_string(),
            ),
            (
                "foreign_keys",
                facts.foreign_keys,
                facts.foreign_keys.to_string(),
            ),
            (
                "cache_size",
                facts.cache_size == -i64::from(CACHE_KIB),
                facts.cache_size.to_string(),
            ),
            (
                "temp_store",
                facts.temp_store == 2,
                facts.temp_store.to_string(),
            ),
            (
                "mmap_size",
                facts.mmap_size == MMAP_BYTES,
                facts.mmap_size.to_string(),
            ),
        ];
        if let Some((name, _, actual)) = expectations.iter().find(|(_, holds, _)| !holds) {
            return Err(SearchProjectionError::Connection(format!(
                "{name} is {actual}"
            )));
        }
        Ok(facts)
    }

    /// Applies one complete canonical prefix in one fenced transaction and
    /// returns only after the transaction has committed and released the
    /// connection, so the caller acknowledges kernel progress afterwards and
    /// never while the local transaction is open. Nothing here touches the
    /// kernel.
    pub fn apply_batch(
        &self,
        batch: &ProjectionBatch<'_>,
        bounds: BatchBounds,
        now: i64,
    ) -> Result<BatchOutcome, SearchProjectionError> {
        self.write(|conn| retrieval::batch::apply_batch(conn, batch, bounds, now))
    }

    /// Reconciles a lost commit outcome by reading checkpoint coverage and required batch effects in one transaction.
    /// Conflicting stored identity or payload bytes propagate as projection errors.
    pub fn batch_status(
        &self,
        batch: &ProjectionBatch<'_>,
    ) -> Result<BatchStatus, SearchProjectionError> {
        self.read(|conn| retrieval::batch::batch_status(conn, batch))
    }

    /// One epoch-fenced write transaction. The closure's rows commit together
    /// or not at all, and a store superseded by a newer opener cannot write.
    pub fn write<T>(
        &self,
        f: impl FnOnce(&GuardedConn<'_>) -> Result<T, ProjectionError>,
    ) -> Result<T, SearchProjectionError> {
        self.run(f, Access::Write)
    }

    /// [`Self::write`] whose connection and write-lock acquisition end at `deadline`.
    ///
    /// # Errors
    ///
    /// Returns [`SearchProjectionError::Store`] carrying [`StoreError::Deadline`] when the
    /// connection or the write lock is still held at `deadline`; nothing was written.
    pub fn write_within<T>(
        &self,
        deadline: Instant,
        f: impl FnOnce(&GuardedConn<'_>) -> Result<T, ProjectionError>,
    ) -> Result<T, SearchProjectionError> {
        self.run(f, Access::WriteWithin(deadline))
    }

    /// One query-only read transaction on the same connection; a write inside
    /// it is refused by the store's authorizer.
    pub fn read<T>(
        &self,
        f: impl FnOnce(&GuardedConn<'_>) -> Result<T, ProjectionError>,
    ) -> Result<T, SearchProjectionError> {
        self.run(f, Access::Read)
    }

    /// [`Self::read`] whose connection acquisition ends at `deadline`.
    ///
    /// # Errors
    ///
    /// Returns [`SearchProjectionError::Store`] carrying [`StoreError::Deadline`] when the
    /// connection is still held at `deadline`; nothing was read.
    pub fn read_within<T>(
        &self,
        deadline: Instant,
        f: impl FnOnce(&GuardedConn<'_>) -> Result<T, ProjectionError>,
    ) -> Result<T, SearchProjectionError> {
        self.run(f, Access::ReadWithin(deadline))
    }

    /// [`Self::read_within`] whose acquisition wait and SQLite VM steps also stop on the request's cancellation.
    ///
    /// The progress handler is request-local: the store removes it before the transaction ends and on unwind, so a later request on the same connection is never interrupted by this one.
    ///
    /// # Errors
    ///
    /// Returns [`SearchProjectionError::Store`] carrying [`StoreError::Deadline`] when the budget was exhausted before acquisition, during the wait, or during a statement; the caller reads [`SharedBudget::exhaustion`] to tell cancellation from deadline.
    pub fn read_under<T>(
        &self,
        budget: &SharedBudget,
        f: impl FnOnce(&GuardedConn<'_>) -> Result<T, ProjectionError>,
    ) -> Result<T, SearchProjectionError> {
        self.read_until(budget.deadline(), budget.stop_predicate(), f)
    }

    /// [`Self::read_within`] whose acquisition wait and SQLite VM steps also end once `stop` returns `true`; see [`storage::SqliteStore::with_conn_interruptible`] for the polling contract.
    ///
    /// # Errors
    ///
    /// Returns [`SearchProjectionError::Store`] carrying [`StoreError::Deadline`] when `deadline` passed or `stop` held before acquisition, during the wait, or during a statement.
    pub fn read_until<T>(
        &self,
        deadline: Instant,
        stop: impl FnMut() -> bool + Send + 'static,
        f: impl FnOnce(&GuardedConn<'_>) -> Result<T, ProjectionError>,
    ) -> Result<T, SearchProjectionError> {
        self.run(
            f,
            Access::ReadUnder {
                deadline,
                stop: Box::new(stop),
            },
        )
    }

    /// Runs `f` under the store's transaction of the given access. A refusal
    /// from `f` rolls the transaction back and is returned as itself; a store
    /// failure is returned as the store's.
    ///
    /// An engine interrupt is the caller's budget ending the statement, so
    /// [`ProjectionError::Interrupted`] leaves as [`StoreError::Deadline`] on
    /// every access mode. Consumers that classify a returned
    /// [`SearchProjectionError::Projection`] refusal never see the variant, so a
    /// cancellation is never classified as a storage fault.
    fn run<T>(
        &self,
        f: impl FnOnce(&GuardedConn<'_>) -> Result<T, ProjectionError>,
        access: Access,
    ) -> Result<T, SearchProjectionError> {
        let mut outcome: Option<Result<T, ProjectionError>> = None;
        let mut quarantine = None;
        // Read before the match below moves `access`, whose `ReadUnder` arm owns a boxed predicate.
        let is_read = access.is_read();
        let inner = |conn: &GuardedConn<'_>| -> rusqlite::Result<()> {
            if !is_read && let Some(found) = self.quarantine() {
                quarantine = Some(found);
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            let result = f(conn);
            let failed = result.is_err();
            outcome = Some(result);
            if failed {
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            if !is_read && let Some(found) = self.quarantine() {
                quarantine = Some(found);
                return Err(rusqlite::Error::QueryReturnedNoRows);
            }
            Ok(())
        };
        let store_result = match access {
            Access::Write => self.store.with_conn_fenced(inner),
            Access::WriteWithin(deadline) => self.store.with_conn_fenced_within(deadline, inner),
            Access::Read => self.store.with_conn(inner),
            Access::ReadWithin(deadline) => self.store.with_conn_within(deadline, inner),
            Access::ReadUnder { deadline, stop } => {
                self.store.with_conn_interruptible(deadline, stop, inner)
            }
        };
        if let Some(quarantine) = quarantine {
            return Err(SearchProjectionError::Quarantined(quarantine));
        }
        match outcome {
            Some(Ok(value)) => {
                store_result?;
                Ok(value)
            }
            Some(Err(ProjectionError::Interrupted)) => Err(StoreError::Deadline.into()),
            Some(Err(error)) => Err(error.into()),
            None => {
                store_result?;
                Err(SearchProjectionError::Connection(
                    "the closure did not run".to_string(),
                ))
            }
        }
    }
}

enum Access {
    Write,
    WriteWithin(Instant),
    Read,
    ReadWithin(Instant),
    ReadUnder {
        deadline: Instant,
        stop: Box<dyn FnMut() -> bool + Send + 'static>,
    },
}

impl Access {
    fn is_read(&self) -> bool {
        matches!(
            self,
            Self::Read | Self::ReadWithin(_) | Self::ReadUnder { .. }
        )
    }
}
