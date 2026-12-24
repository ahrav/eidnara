//! The store's record of the newest commit it acknowledged, which an open compares with the store it finds.
//!
//! Until a checkpoint, acknowledged commits stand in `kernel.sqlite-wal` alone, and SQLite opens a store whose log is
//! gone, emptied, cut or altered as the older store, with no error. The record is a file of its own beside the store:
//! two slots written in turn, each a commit position and its complement, so a write cut inside one slot leaves the
//! other. A receipt returns only behind the record's write, the record only grows, a commit's position is the
//! `AUTOINCREMENT` key of `commit_log`, and a damaged log loses a suffix of commits. A store that lost an acknowledged
//! commit therefore stands below its record, and one that lost none does not.
//!
//! Its limits:
//! - It is written with no sync and synced at a clean close, so behind a power cut it is a lower bound: a store at or
//!   past what the disk kept of it opens, also where that store is behind acknowledged commits.
//! - A store whose record is lost with its log opens as the older store.
//! - A store that a build without the record wrote has none and opens as it stands. Where such a build restores a
//!   backup beside a record, it leaves the record, and the restored store is refused while it stands below it.
//! - It compares a position, not pages: behind a checkpoint that a kill or a reader left partial and a lost log, a
//!   store whose newest `commit_log` page reached the main file opens without the pages that did not.
//!
//! A write that adds no row to `commit_log` has no position and is not covered.

use std::fs::File;
use std::io::{ErrorKind, Read as _};
use std::os::unix::fs::FileExt as _;
use std::sync::{MutexGuard, PoisonError};

use rusqlite::Connection;

use super::durable_fs::{self, StorageError};
use super::{KernelError, KernelStore};

pub(crate) const COMMIT_RECORD_NAME: &str = "acknowledged-commits";
const SLOT_BYTES: usize = 16;

/// The record of an open store. Dropped behind the store's writer, it is synced once.
#[derive(Debug)]
pub(crate) struct CommitRecord {
    file: File,
    position: i64,
    next_slot: u64,
}

impl CommitRecord {
    /// Refuses, as a store whose identity cannot be established, a store whose highest commit is `highest` beside a
    /// record in `root` that stands above it or holds no whole slot. Writes nothing.
    pub(crate) fn check(root: &File, highest: i64) -> Result<(), KernelError> {
        match durable_fs::open_regular_nofollow(root, COMMIT_RECORD_NAME) {
            Ok(file) => newest_slot(&file, highest).map(drop),
            Err(StorageError::Other(source)) if source.kind() == ErrorKind::NotFound => Ok(()),
            Err(_) => Err(KernelError::Io),
        }
    }

    /// Opens the record in `root` for a store whose highest commit is `highest`, refused as [`Self::check`] refuses
    /// it, and raises it to that commit. A root with no record, or with one of no bytes, whose creation ended ahead of
    /// its write, gets one at `highest`, synced with its directory.
    pub(crate) fn open(root: &File, highest: i64) -> Result<Self, KernelError> {
        let file = match durable_fs::create_new_file_rw(root, COMMIT_RECORD_NAME) {
            Err(StorageError::Other(source)) if source.kind() == ErrorKind::AlreadyExists => {
                durable_fs::open_regular_nofollow_rw(root, COMMIT_RECORD_NAME)
            }
            created => created,
        }
        .map_err(|_| KernelError::Io)?;
        let (position, next_slot) = if let Some((position, slot)) = newest_slot(&file, highest)? {
            (position, slot ^ 1)
        } else {
            file.write_all_at(&[slot_bytes(highest); 2].concat(), 0)
                .and_then(|()| file.sync_all())
                .map_err(|_| KernelError::Io)?;
            durable_fs::sync_directory(root).map_err(|_| KernelError::Io)?;
            (highest, 0)
        };
        let mut record = Self {
            file,
            position,
            next_slot,
        };
        record.raise(highest)?;
        Ok(record)
    }

    /// Writes `position` over the older slot where the record stands below it. A write that fails leaves the newer
    /// slot, and the next raise writes the same slot again.
    fn raise(&mut self, position: i64) -> Result<(), KernelError> {
        if position > self.position {
            self.file
                .write_all_at(&slot_bytes(position), self.next_slot * SLOT_BYTES as u64)
                .map_err(|_| KernelError::Io)?;
            self.position = position;
            self.next_slot ^= 1;
        }
        Ok(())
    }
}

impl Drop for CommitRecord {
    fn drop(&mut self) {
        let _ = self.file.sync_all();
    }
}

fn slot_bytes(position: i64) -> [u8; SLOT_BYTES] {
    let mut bytes = [0; SLOT_BYTES];
    bytes[..8].copy_from_slice(&position.to_le_bytes());
    bytes[8..].copy_from_slice(&(!position).to_le_bytes());
    bytes
}

/// The highest position of a whole slot of `file` with that slot's index, or `None` for a file of no bytes. No whole
/// slot, or a position above `highest`, is [`KernelError::Inconclusive`].
fn newest_slot(file: &File, highest: i64) -> Result<Option<(i64, u64)>, KernelError> {
    let mut bytes = Vec::with_capacity(2 * SLOT_BYTES);
    file.take(2 * SLOT_BYTES as u64)
        .read_to_end(&mut bytes)
        .map_err(|_| KernelError::Io)?;
    if bytes.is_empty() {
        return Ok(None);
    }
    (0..)
        .zip(bytes.as_chunks::<SLOT_BYTES>().0)
        .filter_map(|(slot, bytes)| {
            let position = i64::from_le_bytes(*bytes.first_chunk()?);
            (slot_bytes(position) == *bytes).then_some((position, slot))
        })
        .max()
        .filter(|&(position, _)| position <= highest)
        .map(Some)
        .ok_or(KernelError::Inconclusive)
}

impl KernelStore {
    /// The record, whose lock is taken inside a connection's and never around one.
    pub(crate) fn commit_record(&self) -> MutexGuard<'_, CommitRecord> {
        self.commit_record
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /// Records `position` ahead of an answer that acknowledges the commit at it. The caller saw that commit on a
    /// connection of this store that it still holds, so no restore stands between the two. An error means that the
    /// commit is durable and not acknowledged: a retry is answered from what it left and comes here again.
    pub(crate) fn record_acknowledged(&self, position: i64) -> Result<(), KernelError> {
        self.commit_record().raise(position)
    }

    /// [`Self::record_acknowledged`] for an answer read from stored rows: it rests on any commit that `connection`
    /// sees, a receipt's own or a later one, so the highest is recorded.
    pub(crate) fn record_acknowledged_tip(
        &self,
        connection: &Connection,
    ) -> Result<(), KernelError> {
        self.record_acknowledged(Self::tip_on(connection)?)
    }

    /// Makes each write of the record fail, or lets it pass again, as a device that refuses the record's page would.
    #[cfg(feature = "test-support")]
    pub fn fail_commit_record_writes_for_test(&self, fail: bool) {
        let open = if fail {
            durable_fs::open_regular_nofollow
        } else {
            durable_fs::open_regular_nofollow_rw
        };
        self.commit_record().file = open(&self.root_directory, COMMIT_RECORD_NAME).unwrap();
    }
}
