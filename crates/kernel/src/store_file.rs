//! Whether `kernel.sqlite` is the file that this store made, and the floor of its revisions.
//!
//! A store that is put back from a copy goes on from an earlier state. Were its next revisions counted on from there, a pair
//! of a memory's key and a revision that the time behind the copy gave would come to name a later text. So a store that
//! finds itself in another file than the one it wrote down draws a floor, and every revision of a memory that it stores from
//! then on lies above it. In a store that was never put back the floor is 0, and each revision is the last one and one.
//!
//! The record is a file of its own beside the store, so it goes with a copy of the store's directory: the inode and the
//! birth time of `kernel.sqlite`, and the floor. A rename keeps both, and a copy has others. A store with no record, as one
//! that an earlier build wrote, goes by the time at which the store was made, which it holds: a copy is a younger file.
//!
//! Its limits:
//! - A copy written over the bytes of the store's own files, and a snapshot of the whole disk that is rolled back, leave the
//!   file what it was. An operator says so with [`tell_put_back`].
//! - On a file system that keeps no birth time the inode alone tells, which a copy on another one can have by chance, and a
//!   store with no record is taken for the one that was made there, as is a copy that was made within two seconds of it.
//! - The floor is for what is stored from then on. A record that was written behind a copy ahead of it stands as it is.
//! - A store that is moved to another file system is a copy, and draws a floor once.
//! - Where the record cannot be written the store serves all the same, and one that was put back draws another floor at
//!   each open.

use std::fs::{self, File};
use std::io::{ErrorKind, Write as _};
use std::os::unix::fs::{MetadataExt as _, OpenOptionsExt as _};
use std::path::Path;
use std::time::{Duration, UNIX_EPOCH};

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use super::{Envelope, KernelError, KernelStore};

const RECORD_NAME: &str = "store-file";
const UNPUBLISHED_NAME: &str = ".store-file.tmp";

/// The domain of the memories, whose revisions the floor holds.
const MEMORY_DOMAIN: &str = "memory";
/// The largest revision that a memory's reader can be given, `2^53 - 1`.
const MAX_MEMORY_REVISION: i64 = (1 << 53) - 1;
/// A memory at or above this revision, as an import can bring one, does not raise the floor: it would leave no room above.
const HIGHEST_COUNTED: i64 = 1 << 52;
/// How much younger than its store a file can be that the store was made in.
const MAKING: Duration = Duration::from_secs(2);

#[derive(Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
struct Record {
    inode: u64,
    /// Nanoseconds since the Unix epoch, as text, since they pass what a JSON number keeps.
    born: Option<String>,
    floor: i64,
}

/// Empties the record of the store in `root`, so that it names no file and the next open draws a floor.
pub fn tell_put_back(root: &Path) -> std::io::Result<()> {
    fs::metadata(root.join("kernel.sqlite"))?;
    publish(root, b"")
}

/// Puts `record` in the place of the one in `root`. It is written to a new file, so a link that stands at either name is
/// followed by no write.
fn publish(root: &Path, record: &[u8]) -> std::io::Result<()> {
    let unpublished = root.join(UNPUBLISHED_NAME);
    match fs::remove_file(&unpublished) {
        Err(error) if error.kind() != ErrorKind::NotFound => return Err(error),
        _ => {}
    }
    let mut file = (fs::OpenOptions::new().write(true).create_new(true))
        .mode(0o600)
        .open(&unpublished)?;
    file.write_all(record)?;
    file.sync_all()?;
    fs::rename(&unpublished, root.join(RECORD_NAME))?;
    File::open(root)?.sync_all()
}

/// The floor of the store at `path`, whose record stands beside it, and whether the record names the store's file. The floor
/// is drawn and written down here where the store was put back; `connection` is open on the store.
pub(crate) fn settle(path: &Path, connection: &Connection) -> Result<(i64, bool), KernelError> {
    let io = |_| KernelError::Io;
    let found = fs::symlink_metadata(path).map_err(io)?;
    let born = found.created().ok();
    let born_ns = born.and_then(|born| born.duration_since(UNIX_EPOCH).ok());
    let born_ns = born_ns.map(|born| born.as_nanos().to_string());
    let record_path = path.with_file_name(RECORD_NAME);
    let record: Option<Record> = match fs::symlink_metadata(&record_path) {
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        // One that cannot be read names no file, as what is no small file does.
        found => Some(
            (found.ok().filter(|it| it.is_file() && it.len() < 1_024))
                .and_then(|_| fs::read(&record_path).ok())
                .and_then(|record| serde_json::from_slice(&record).ok())
                .unwrap_or_default(),
        ),
    };
    let put_back = match &record {
        Some(record) if record.inode == found.ino() && record.born == born_ns => {
            return Ok((record.floor, true));
        }
        Some(_) => true,
        None => {
            let sql = "SELECT created_at FROM kernel_format_marker WHERE singleton=1";
            let made: i64 = (connection.query_row(sql, [], |row| row.get(0))).map_err(map)?;
            let made = UNIX_EPOCH + Duration::from_millis(u64::try_from(made).unwrap_or(0));
            born.is_some_and(|born| born > made + MAKING)
        }
    };
    let floor = match put_back {
        true => drawn_above(record.map_or(0, |record| record.floor), connection)?,
        false => 0,
    };
    let record = Record {
        inode: found.ino(),
        born: born_ns,
        floor,
    };
    let record = serde_json::to_vec(&record).map_err(|_| KernelError::Io)?;
    let root = path.parent().ok_or(KernelError::Io)?;
    Ok((floor, publish(root, &record).is_ok()))
}

fn map(_: rusqlite::Error) -> KernelError {
    KernelError::Io
}

/// A floor above `floor` and above every memory's revision that the store holds: one of the next `2^43` numbers, or of a
/// 1,024th of those left where that is less. So each later time behind a copy counts through numbers of its own.
fn drawn_above(floor: i64, connection: &Connection) -> Result<i64, KernelError> {
    let (highest, drawn): (i64, i64) = connection
        .query_row(
            "SELECT COALESCE(MAX(source_revision),0),random() FROM object_registry
             WHERE domain_id=?1 AND source_revision<?2",
            (MEMORY_DOMAIN, HIGHEST_COUNTED),
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .map_err(map)?;
    let above = floor.max(highest);
    Ok(above + 1 + drawn.rem_euclid((MAX_MEMORY_REVISION - above) / 1_024 + 1))
}

impl KernelStore {
    /// The floor that this store drew when it was last put back from a copy, 0 where it never was. Every revision of a memory
    /// that it stores lies above it.
    pub fn revision_floor(&self) -> i64 {
        self.revision_floor
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Whether the record beside the store names its file since the store was opened.
    pub fn names_its_file(&self) -> bool {
        self.names_its_file
    }
}

impl Envelope<'_> {
    /// Has this commit store each revision as it is sent, also below the floor and past the last one that a reader can be
    /// given: the records of an exported file keep theirs.
    pub fn keep_revisions(&mut self) {
        self.revision_floor = None;
    }

    /// Whether the store was put back from a copy, and this commit gives its memories revisions above the floor.
    pub fn is_above_a_floor(&self) -> bool {
        self.revision_floor > Some(0)
    }

    /// The revision at which a decision of `domain` is stored that a writer sends at `sent`.
    pub(crate) fn above_floor(&self, domain: &str, sent: i64) -> i64 {
        match self.revision_floor {
            Some(floor @ 1..) if domain == MEMORY_DOMAIN => sent.max(floor + 1),
            _ => sent,
        }
    }

    /// Whether a decision of `domain` at `old` can have a successor at `next`. A memory has none past the last revision that
    /// a reader can be given, unless `old` stands past it already.
    pub(crate) fn can_follow(&self, domain: &str, old: i64, next: i64) -> bool {
        let passes = (old..next).contains(&MAX_MEMORY_REVISION);
        self.revision_floor.is_none() || domain != MEMORY_DOMAIN || !passes
    }
}
