//! The store's list of the objects that a commit took back or changed, for a reader that holds an older answer.
//!
//! A host can serve what the daemon answered last while the daemon gives no answer (`docs/host-wire-protocol.md`,
//! Section 7.10.4). The list tells it, with no daemon, whether a memory of that answer still holds. It is a file of its
//! own beside the store: 16 random bytes that name it, then entries of 16 bytes, each the first 16 bytes
//! of the SHA-256 of an object id. It is only appended to: by one write ahead of a commit, so that no commit stands
//! without its entries, by one more behind it, for a reader that noted the list between the two, and by one at each
//! replay. A reader notes the name and the length; what stands behind that length later was taken back or changed
//! since.
//!
//! Its limits:
//! - It is written with no sync. A reader that holds an answer runs on the same host and loses that answer at the
//!   power cut that loses an entry.
//! - An entry stands also where the store refused its commit, which can come to stand behind a process exit. A reader
//!   leaves the object out of an older answer that it serves once more, until the daemon answers again. The entries
//!   of a transaction that ends ahead of its commit are voided, each by 16 bytes of ones and the entry once more.
//! - An open names the list anew and empties it where its length is no whole number of entries or is over
//!   [`BOUND_BYTES`], and so does a restore, ahead of the displacement of the store that stands. A reader then meets
//!   another name and cannot tell what was taken back.

use std::fs::File;
use std::io::Write as _;
use std::os::unix::fs::{FileExt as _, MetadataExt as _};

use sha2::{Digest, Sha256};

use super::durable_fs;
use super::{KernelError, KernelStore};

const TAKEN_BACK_NAME: &str = "taken-back";
const ENTRY_BYTES: usize = 16;
/// The length over which an open makes the list anew: 65,535 entries.
const BOUND_BYTES: u64 = 1 << 20;

/// The list of an open store.
#[derive(Debug)]
pub(crate) struct TakenBack(File);

impl TakenBack {
    /// Opens the list in `root`, which only a handle that holds the root's lease does.
    pub(crate) fn open(root: &File) -> Result<Self, KernelError> {
        let file = durable_fs::open_or_create_append_file(root, TAKEN_BACK_NAME);
        let list = Self(file.map_err(|_| KernelError::Io)?);
        let length = list.0.metadata().map_err(|_| KernelError::Io)?.len();
        if length == 0 || length > BOUND_BYTES || length % ENTRY_BYTES as u64 != 0 {
            list.make_anew()?;
        }
        Ok(list)
    }

    /// Empties the list and names it anew. The name is random, so that no two lists of a root share one.
    pub(crate) fn make_anew(&self) -> Result<(), KernelError> {
        let mut name = [0; ENTRY_BYTES];
        getrandom::getrandom(&mut name).map_err(|_| KernelError::Io)?;
        self.0.set_len(0).map_err(|_| KernelError::Io)?;
        self.append(&name)
    }

    /// One write at the file's end, which the kernel makes whole or not at all but for a full disk.
    fn append(&self, entries: &[u8]) -> Result<(), KernelError> {
        (&self.0).write_all(entries).map_err(|_| KernelError::Io)
    }
}

/// The entries of a commit that is under way, which stand in the list ahead of it. Dropped ahead of
/// [`Listed::stands`], it takes each of them back: an entry of 16 bytes of ones voids the entry behind it for a reader
/// that has met that one, so that a
/// transaction which ended ahead of its commit takes no object out of an answer.
pub(crate) struct Listed<'a> {
    list: &'a TakenBack,
    entries: Vec<u8>,
}

impl Listed<'_> {
    /// The commit is asked for, and the entries stay whatever comes of it.
    pub(crate) fn stands(mut self) {
        self.entries.clear();
    }
}

impl Drop for Listed<'_> {
    fn drop(&mut self) {
        let entries = self.entries.chunks(ENTRY_BYTES);
        let void: Vec<u8> = entries
            .flat_map(|entry| [&[0xff; ENTRY_BYTES], entry].concat())
            .collect();
        if !void.is_empty() {
            // Where this fails too, the entries stand: a reader leaves the objects out until the daemon answers.
            let _ = self.list.append(&void);
        }
    }
}

fn digits(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The entry of the list for the object `id`, as the 32 hexadecimal digits in which an answer names it.
#[must_use]
pub fn taken_back_entry(id: &str) -> String {
    digits(&Sha256::digest(id)[..ENTRY_BYTES])
}

impl KernelStore {
    /// Appends the entry of each of `ids`, ahead of the commit that takes them back or changes them and behind it. An
    /// error ahead of it means that nothing was committed. The archive and the delete of a project name the project's
    /// scope here themselves:
    /// under it no commit names the rows of another scope, or the files, that the project's block holds.
    pub fn record_taken_back(&self, ids: &[String]) -> Result<(), KernelError> {
        self.list_taken_back(ids).map(Listed::stands)
    }

    /// [`Self::record_taken_back`] ahead of a commit whose transaction can still fail: the entries stand, and the value
    /// that is returned takes them back where the transaction ends ahead of its commit.
    pub(crate) fn list_taken_back(&self, ids: &[String]) -> Result<Listed<'_>, KernelError> {
        let entry = |id: &String| Sha256::digest(id)[..ENTRY_BYTES].to_vec();
        let entries: Vec<u8> = ids.iter().flat_map(entry).collect();
        if !entries.is_empty() {
            self.taken_back.append(&entries)?;
        }
        let list = &self.taken_back;
        Ok(Listed { list, entries })
    }

    /// The list as an answer names it, for a reader that finds the file by itself: the 32 hexadecimal digits of its
    /// name and the 16 of its file's inode number. A list under another name is that of another store, and a file
    /// under another number is a copy, which this store does not write to.
    pub fn taken_back_list(&self) -> Result<String, KernelError> {
        let mut name = [0; ENTRY_BYTES];
        let file = &self.taken_back.0;
        let read = file.read_exact_at(&mut name, 0);
        let inode = read.and_then(|()| file.metadata()).map(|file| file.ino());
        inode
            .map(|inode| format!("{}{inode:016x}", digits(&name)))
            .map_err(|_| KernelError::Io)
    }
}
