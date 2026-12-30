//! The generation of a workspace's names: a prototype of the outside seat h310, on a branch of its own and in no
//! ticket's change.
//!
//! Every identity that the gateway derives is a function of a name: an unmapped root of the workspace id, a key and
//! an object id of the root and the statement's name. A workspace that is deleted and made again under the same id
//! is therefore the same workspace to the store, and the receipts of the first one answer the second one's
//! statements: a `put` under a name that the first one used is refused with `operation_key_reused` for as long as
//! the store stands. A file system meets the same question where an inode number is used again, and answers it with
//! a generation beside the number: a handle of the old file is stale, and the new file starts clean.
//!
//! The rule here is that one: `workspace delete-memory` ends a generation of the workspace whose memory it took. The
//! generation is a count, 0 until the first delete that answers `done` and one more for each, kept in one small file
//! for each root under the data root's managed directory. A seeding statement may state `generation`. One that
//! states the workspace's present generation takes its keys and its object ids from that generation, so each name
//! is free again behind a delete; one that states another generation is refused with `generation_is_<present>` and
//! writes nothing; one that states none is judged as it was before this module, under generation 0, so a statement
//! sent again behind a delete is still refused as a reused key.
//!
//! What the prototype leaves open: the count is the gateway's, so a daemon that restores an older store does not
//! take the file back with it; a delete that answers `done` for a workspace that held nothing still ends a
//! generation; and two deletes that run at once can count one generation for both.

use std::io::{self, Write as _};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::GatewayConfig;

/// The directory of the generation files, beside the daemon's `run` directory.
const DIRECTORY: &str = "portable-generations";

/// The file that holds the generation of the workspace at `root`: the lower-case SHA-256 of the root's bytes, under
/// [`DIRECTORY`] in the managed directory that holds the connection file's own directory.
fn file_of(config: &GatewayConfig, root: &Path) -> Option<PathBuf> {
    let managed = config.connection_file().parent()?.parent()?;
    let name = format!("{:x}", Sha256::digest(root.as_os_str().as_encoded_bytes()));
    Some(managed.join(DIRECTORY).join(name))
}

/// The present generation of the workspace at `root`: 0 where no delete has ended one.
pub(crate) fn present(config: &GatewayConfig, root: &Path) -> io::Result<u64> {
    let Some(file) = file_of(config, root) else {
        return Ok(0);
    };
    match std::fs::read_to_string(file) {
        Ok(text) => text
            .trim()
            .parse()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "no generation")),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(0),
        Err(error) => Err(error),
    }
}

/// Ends the present generation of the workspace at `root` and returns the one that begins. The file is replaced by
/// a rename, and both it and its directory are synced, so a reader sees the old count or the new one.
pub(crate) fn begin_next(config: &GatewayConfig, root: &Path) -> io::Result<u64> {
    let absent = || io::Error::new(io::ErrorKind::NotFound, "no managed directory");
    let file = file_of(config, root).ok_or_else(absent)?;
    let directory = file.parent().ok_or_else(absent)?;
    let next = present(config, root)?
        .checked_add(1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "no next generation"))?;
    std::fs::create_dir_all(directory)?;
    let staged = file.with_extension("next");
    let mut out = std::fs::File::create(&staged)?;
    out.write_all(next.to_string().as_bytes())?;
    out.sync_all()?;
    std::fs::rename(&staged, &file)?;
    std::fs::File::open(directory)?.sync_all()?;
    Ok(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The count starts at 0, each end adds one, and two roots under one data root count apart. It rejects a count
    /// that is kept for the data root as a whole, under which a delete of one workspace would end its neighbour's
    /// generation too, and one that a second end leaves at 1.
    #[test]
    fn each_root_counts_its_own_generations() {
        let home =
            std::env::temp_dir().join(format!("eidnara-generation-test-{}", std::process::id()));
        let run = home.join("eidnara/run");
        std::fs::create_dir_all(&run).expect("the run directory");
        let config = GatewayConfig::new(run.join("connection.json"));
        let (ours, theirs) = (Path::new("/work/a"), Path::new("/work/b"));
        assert_eq!(present(&config, ours).expect("a count"), 0);
        assert_eq!(begin_next(&config, ours).expect("an end"), 1);
        assert_eq!(begin_next(&config, ours).expect("an end"), 2);
        assert_eq!(present(&config, ours).expect("a count"), 2);
        assert_eq!(present(&config, theirs).expect("a count"), 0);
        std::fs::remove_dir_all(&home).expect("the directory goes");
    }
}
