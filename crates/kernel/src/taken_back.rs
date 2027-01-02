//! The store's list of the objects that a commit took back or changed, for a reader that holds an older answer.
//!
//! A host can serve what the daemon answered last while the daemon gives no answer (`docs/host-wire-protocol.md`,
//! Section 7.10.4). The list tells it, with no daemon, whether a memory of that answer still holds. It is a file of its
//! own beside the store: 16 bytes that are the time of its making, then entries of 16 bytes, each the first 16 bytes
//! of the SHA-256 of an object id. It is only appended to, by one write for a
//! commit, behind the commit and ahead of the answer that acknowledges it, and a replay appends again. A reader notes
//! the first 16 bytes and the length; what stands behind that length later was taken back or changed since.
//!
//! Its limits:
//! - It is written with no sync. A reader that holds an answer runs on the same host and loses that answer at the
//!   power cut that loses an entry.
//! - A commit that stands while its append failed, or whose process ended between the two, is in the list only
//!   behind the retry that its failed answer asks for.
//! - An open makes the file anew where its length is no whole number of entries or is over [`BOUND_BYTES`]. A
//!   reader then meets other first bytes and cannot tell what was taken back.

use std::fs::File;
use std::io::Write as _;
use std::time::{SystemTime, UNIX_EPOCH};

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
        let open = || durable_fs::open_or_create_append_file(root, TAKEN_BACK_NAME);
        let mut file = open().map_err(|_| KernelError::Io)?;
        let mut length = file.metadata().map_err(|_| KernelError::Io)?.len();
        if length > BOUND_BYTES || length % ENTRY_BYTES as u64 != 0 {
            let anew = durable_fs::durable_unlink(root, TAKEN_BACK_NAME).and_then(|()| open());
            file = anew.map_err(|_| KernelError::Io)?;
            length = 0;
        }
        if length == 0 {
            let made = SystemTime::now().duration_since(UNIX_EPOCH);
            let made = made.map_or(0, |since| since.as_nanos()).to_le_bytes();
            (&file).write_all(&made).map_err(|_| KernelError::Io)?;
        }
        Ok(Self(file))
    }

    /// One write at the file's end, which the kernel makes whole or not at all but for a full disk.
    fn append(&self, entries: &[u8]) -> Result<(), KernelError> {
        (&self.0).write_all(entries).map_err(|_| KernelError::Io)
    }
}

/// The entry of the list for the object `id`, as the 32 hexadecimal digits in which an answer names it.
#[must_use]
pub fn taken_back_entry(id: &str) -> String {
    let digest = Sha256::digest(id);
    let digits = digest[..ENTRY_BYTES]
        .iter()
        .map(|byte| format!("{byte:02x}"));
    digits.collect()
}

impl KernelStore {
    /// Appends the entry of each of `ids`, ahead of an answer that acknowledges the commit which took them back or
    /// changed them. An error means that the commit is durable and not acknowledged: a retry is answered from what
    /// it left and comes here again. The archive of a project changes no row, so its route names the project's scope
    /// here itself, under which no commit names the rows of another scope that the project's block holds.
    pub fn record_taken_back(&self, ids: &[String]) -> Result<(), KernelError> {
        let entry = |id: &String| Sha256::digest(id)[..ENTRY_BYTES].to_vec();
        let entries: Vec<u8> = ids.iter().flat_map(entry).collect();
        if entries.is_empty() {
            return Ok(());
        }
        self.taken_back.append(&entries)
    }
}
