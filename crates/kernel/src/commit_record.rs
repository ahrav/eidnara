//! The store's record of the newest commit it acknowledged, which an open compares with the store it finds.
//!
//! Until a checkpoint, acknowledged commits stand in `kernel.sqlite-wal` alone, and SQLite opens a store whose log is
//! gone, emptied, cut or altered as the older store, with no error. The record is a file of its own beside the store:
//! two slots written in turn, each a commit position and its complement, so a write cut inside one slot leaves the
//! other. A receipt returns only behind the record's write, the record only grows, a commit's position is the
//! `AUTOINCREMENT` key of `commit_log`, and SQLite's recovery of a damaged log loses a suffix of commits. A store that
//! lost an acknowledged commit therefore stands below its record. The record can also name a commit that is durable
//! and that no receipt acknowledged, as one that an open found, so a store below it may have lost only such commits.
//!
//! Its limits:
//! - It is written with no sync and synced at a clean close, so behind a power cut it is a lower bound: a store at or
//!   past what the disk kept of it opens, also where that store is behind acknowledged commits.
//! - A store whose record is lost with its log opens as the older store.
//! - A store that a build without the record wrote has none and opens as it stands. Where such a build restores a
//!   backup beside a record, it leaves the record, and the restored store is refused while it stands below it.
//! - It compares a position, not pages: behind a checkpoint that a kill or a reader left partial and a lost log, a
//!   store whose newest `commit_log` page reached the main file opens without the pages that did not.
//! - It rests on that recovery. While another process keeps the log's index alive across a kill, SQLite reads the log
//!   with no checksum, and an altered byte of a page is served as it stands.
//! - A record that holds bytes and no whole slot refuses its store, also one that lost nothing.
//!
//! An answer acknowledges a commit where it returns or rests on proof that the caller's own write committed: a receipt,
//! fresh or replayed, a settlement, a deletion's stored outcome, a count of a producer's keys, or a consumer's
//! registration. Each records the commit first. A read of what the store holds acknowledges nothing.
//!
//! A write that adds no row to `commit_log` has no position and is not covered.

use std::fs::File;
use std::io::{ErrorKind, Read as _, Seek as _};
use std::os::unix::fs::FileExt as _;
use std::sync::{MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use rusqlite::Connection;
use rustix::fs::{self as rfs, AtFlags, FlockOperation, OFlags};
use rustix::io::Errno;

use super::durable_fs::{self, StorageError};
use super::{KernelError, KernelStore};

pub(crate) const COMMIT_RECORD_NAME: &str = "acknowledged-commits";
const UNPUBLISHED_NAME: &str = ".acknowledged-commits.tmp";
const SLOT_BYTES: usize = 16;

/// The record of an open store. Dropped behind the store's writer, it is synced once.
#[derive(Debug)]
pub(crate) struct CommitRecord {
    file: File,
    /// A position that the file is known to hold or to stand above.
    position: i64,
}

impl CommitRecord {
    /// Removes the publication's name where it is a second link of the record's own file. A file system that takes no
    /// rename without replacement publishes by a link and an unlink, and a cut between the two, or an unlink that
    /// failed, leaves the record with two links, which no reader takes: every later open would refuse a store that
    /// lost nothing. To be called under the lease ahead of the open's first look. Nothing else is removed: a second
    /// link under any other name stays and refuses the store as before, and a file of its own under the publication's
    /// name stays until the next publication.
    pub(crate) fn clear_cut_publication(root: &File) {
        let entry = |name: &str| crate::open::regular_entry_identity(root, name.as_ref()).ok();
        let record = entry(COMMIT_RECORD_NAME);
        if record.is_some() && record == entry(UNPUBLISHED_NAME) {
            let _ = rfs::unlinkat(root, UNPUBLISHED_NAME, AtFlags::empty());
        }
    }

    /// The position recorded in `root`, or `None` where no record stands or it is of no bytes. A record that cannot be
    /// read or that holds no whole slot is [`KernelError::Inconclusive`]: absence alone lets a store open unguarded. A
    /// caller reads this ahead of the store's highest commit that it compares with the record: the record trails the
    /// store, so a store that another handle is still writing is not taken for one below its record.
    pub(crate) fn position(root: &File) -> Result<Option<i64>, KernelError> {
        match durable_fs::open_regular_nofollow(root, COMMIT_RECORD_NAME) {
            Ok(file) => Ok(newest_slot(&file)?.map(|(position, _)| position)),
            Err(StorageError::Other(source)) if source.kind() == ErrorKind::NotFound => Ok(None),
            Err(_) => Err(KernelError::Inconclusive),
        }
    }

    /// Opens the record in `root` for a store whose highest commit is `highest` and raises it to that commit, or
    /// refuses the store below it. A root with none gets one at `highest`, and a record of no bytes is made whole at
    /// `highest` where it stands and synced, as a creation's is. The store is compared with the file that this handle
    /// keeps, and one that appears behind the first look is never replaced.
    pub(crate) fn open(root: &File, highest: i64) -> Result<Self, KernelError> {
        // A store whose keys are all negative counts as one of no commit, since no slot holds such a position.
        let highest = highest.max(0);
        // A record that cannot be read refuses the store here, as inconclusive; the open below answers a failed write.
        Self::position(root)?;
        let open =
            || durable_fs::open_regular_nofollow_with(root, COMMIT_RECORD_NAME, OFlags::RDWR);
        let file = match open() {
            // Only where no record stands is one published: a publication replaces no file, also none of no bytes.
            Err(StorageError::Other(source)) if source.kind() == ErrorKind::NotFound => {
                publish(root, highest).and_then(|()| open())
            }
            opened => opened,
        }
        .map_err(|_| KernelError::Io)?;
        match newest_slot(&file)? {
            Some((position, _)) if position > highest => return Err(KernelError::Inconclusive),
            Some(_) => {}
            // Left to the raise, a record of no bytes would hold one slot that no sync covers.
            None => {
                let whole = [slot_bytes(highest); 2].concat();
                let filled = file.write_all_at(&whole, 0).and_then(|()| file.sync_all());
                filled.map_err(|_| KernelError::Io)?;
                durable_fs::sync_directory(root).map_err(|_| KernelError::Io)?;
            }
        }
        let mut record = Self { file, position: -1 };
        record.raise(highest)?;
        Ok(record)
    }

    /// Writes `position` over the older slot where the file stands below it. The slots are read again under the file's
    /// lock, since a handle that has lost the writer's fence can still come here beside its successor's. A lock that
    /// another holder keeps is a failed write, as a refused one is, and either leaves the newer slot.
    fn raise(&mut self, position: i64) -> Result<(), KernelError> {
        if position <= self.position {
            return Ok(());
        }
        // A holder that raises keeps the lock for one read and one write.
        let until = Instant::now() + Duration::from_millis(250);
        while let Err(errno) = rfs::flock(&self.file, FlockOperation::NonBlockingLockExclusive) {
            if errno != Errno::WOULDBLOCK || Instant::now() >= until {
                return Err(KernelError::Io);
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let raised = match newest_slot(&self.file) {
            Ok(Some((newest, _))) if newest >= position => Ok(()),
            Ok(newest) => {
                let slot = newest.map_or(0, |(_, slot)| slot ^ 1);
                let bytes = slot_bytes(position);
                self.file.write_all_at(&bytes, slot * SLOT_BYTES as u64)
            }
            Err(_) => Err(ErrorKind::InvalidData.into()),
        };
        let _ = rfs::flock(&self.file, FlockOperation::Unlock);
        raised.map_err(|_| KernelError::Io)?;
        self.position = position;
        Ok(())
    }
}

impl Drop for CommitRecord {
    fn drop(&mut self) {
        let _ = self.file.sync_all();
    }
}

/// Makes the record at `position` whole and synced under another name, then gives it its own where none stands and
/// syncs the directory, so that no cut leaves a record with no whole slot beside a store that lost nothing.
fn publish(root: &File, position: i64) -> Result<(), StorageError> {
    let _ = rfs::unlinkat(root, UNPUBLISHED_NAME, AtFlags::empty());
    let mut file = durable_fs::create_new_file(root, UNPUBLISHED_NAME)?;
    durable_fs::write_and_sync(&mut file, &[slot_bytes(position); 2].concat())?;
    durable_fs::publish_noreplace_locked(root, UNPUBLISHED_NAME, COMMIT_RECORD_NAME)?;
    let _ = rfs::unlinkat(root, UNPUBLISHED_NAME, AtFlags::empty());
    durable_fs::sync_directory(root)
}

fn slot_bytes(position: i64) -> [u8; SLOT_BYTES] {
    let mut bytes = [0; SLOT_BYTES];
    bytes[..8].copy_from_slice(&position.to_le_bytes());
    bytes[8..].copy_from_slice(&(!position).to_le_bytes());
    bytes
}

/// The highest position of a whole slot of `file` with that slot's index, or `None` for a file of no bytes. A slot is
/// whole where its complement stands behind a position, which is no negative number. A file that cannot be read, or
/// that holds no whole slot, is [`KernelError::Inconclusive`].
fn newest_slot(mut file: &File) -> Result<Option<(i64, u64)>, KernelError> {
    let mut bytes = Vec::new();
    file.rewind()
        .and_then(|()| file.take(2 * SLOT_BYTES as u64).read_to_end(&mut bytes))
        .map_err(|_| KernelError::Inconclusive)?;
    if bytes.is_empty() {
        return Ok(None);
    }
    (0..)
        .zip(bytes.as_chunks::<SLOT_BYTES>().0)
        .filter_map(|(slot, bytes)| {
            let position = i64::from_le_bytes(*bytes.first_chunk()?);
            (position >= 0 && slot_bytes(position) == *bytes).then_some((position, slot))
        })
        .max()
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
        let access = if fail { OFlags::RDONLY } else { OFlags::RDWR };
        let root = &self.root_directory;
        self.commit_record().file =
            durable_fs::open_regular_nofollow_with(root, COMMIT_RECORD_NAME, access).unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A record that appears between an open's look for one and its publication stands above the store, as one that a
    /// recovery puts back does. It is left as it is, and the open refuses the store below it.
    #[test]
    fn a_record_that_appears_ahead_of_the_publication_is_kept_and_refuses_the_store_below_it() {
        let root = tempfile::tempdir().unwrap();
        let directory = File::open(root.path()).unwrap();
        let name = root.path().join("acknowledged-commits");
        publish(&directory, 5).unwrap();
        let put_back = std::fs::read(&name).unwrap();
        publish(&directory, 2).unwrap();
        assert_eq!(std::fs::read(&name).unwrap(), put_back);
        let opened = CommitRecord::open(&directory, 2).map(drop);
        assert_eq!(opened, Err(KernelError::Inconclusive));
        assert_eq!(std::fs::read(&name).unwrap(), put_back);
    }
}
