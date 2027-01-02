//! The store's list of the objects that a commit took back or changed, for a reader that holds an older answer.
//!
//! A host can serve what the daemon answered last while the daemon gives no answer (`docs/host-wire-protocol.md`,
//! Section 7.10.4). The list tells it, with no daemon, whether a memory of that answer still holds. It is a file of its
//! own beside the store: 16 random bytes that name it, then entries of 16 bytes, each the first 16 bytes
//! of the SHA-256 of an object id. It is only appended to, by one write for a
//! commit and ahead of that commit, so that no commit stands without its entries. A reader notes
//! the name and the length; what stands behind that length later was taken back or changed since.
//!
//! Its limits:
//! - It is written with no sync. A reader that holds an answer runs on the same host and loses that answer at the
//!   power cut that loses an entry.
//! - An entry stands also where its commit then failed. A reader leaves the object out of an older answer that it
//!   serves once more, until the daemon answers again.
//! - An open names the list anew and empties it where its length is no whole number of entries or is over
//!   [`BOUND_BYTES`], and so does a restore, behind which the store is another. A reader then meets another name
//!   and cannot tell what was taken back.

use std::fs::File;
use std::io::Write as _;
use std::os::unix::fs::FileExt as _;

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

fn digits(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// The entry of the list for the object `id`, as the 32 hexadecimal digits in which an answer names it.
#[must_use]
pub fn taken_back_entry(id: &str) -> String {
    digits(&Sha256::digest(id)[..ENTRY_BYTES])
}

impl KernelStore {
    /// Appends the entry of each of `ids`, ahead of the commit that takes them back or changes them. An error means
    /// that nothing was committed. The archive and the delete of a project name the project's scope here themselves:
    /// under it no commit names the rows of another scope, or the files, that the project's block holds.
    pub fn record_taken_back(&self, ids: &[String]) -> Result<(), KernelError> {
        let entry = |id: &String| Sha256::digest(id)[..ENTRY_BYTES].to_vec();
        let entries: Vec<u8> = ids.iter().flat_map(entry).collect();
        if entries.is_empty() {
            return Ok(());
        }
        self.taken_back.append(&entries)
    }

    /// The name of the list as it stands, in 32 hexadecimal digits, for an answer whose reader finds the list by
    /// itself: a list under another name is not the one of the store that answered.
    pub fn taken_back_list(&self) -> Result<String, KernelError> {
        let mut name = [0; ENTRY_BYTES];
        let read = self.taken_back.0.read_exact_at(&mut name, 0);
        read.map(|()| digits(&name)).map_err(|_| KernelError::Io)
    }
}
