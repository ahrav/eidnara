//! A folder is the directory behind its name, and a path is one of its names.
//!
//! [`ProjectBinding::new`](super::ProjectBinding::new) names a project by the digest of its root's path, so a folder
//! that is renamed or moved begins with none of its rows, and nothing says that they stand under the old name. A file
//! system tells a name from the thing it names: `rename(2)` changes the name and leaves the inode, a copy is another
//! inode, and a link is a second name of one. This table keeps the thing's identity beside the project: one file of
//! lines beside the kernel root, which a removal of the data root takes with the rows.
//!
//! No row is moved or copied. A route is bound to one digest, as before; only which digest changes, so each row
//! stands in one place and one erase reaches it.
//!
//! A prototype of the outside seat h270 (explore, fields), and no part of the product.

use std::io::Write as _;
use std::os::unix::ffi::OsStrExt as _;
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::UNIX_EPOCH;

use sha2::{Digest as _, Sha256};

/// What a file system says a directory is, whatever it is called: its device, its inode and its birth time. The birth
/// time tells a directory from a later one that was given the inode of a removed one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Folder {
    device: u64,
    inode: u64,
    born_ns: u128,
}

impl Folder {
    /// `None` where the directory cannot be read or its file system keeps no birth time: such a root goes by its
    /// path alone, as before.
    pub(crate) fn at(root: &Path) -> Option<Self> {
        let seen = std::fs::metadata(root).ok()?;
        let born_ns = seen
            .created()
            .ok()?
            .duration_since(UNIX_EPOCH)
            .ok()?
            .as_nanos();
        seen.is_dir().then_some(Self {
            device: seen.dev(),
            inode: seen.ino(),
            born_ns,
        })
    }
}

/// One line of the table: the project that a route of `path` was bound to while `folder` stood there.
struct Seen {
    digest: String,
    folder: Folder,
    path: Vec<u8>,
}

/// The project a route is bound to, and the name that the folder had when the project was first seen, where the
/// route's root is another name of that folder.
pub(crate) struct Bound {
    pub(crate) digest: String,
    pub(crate) known_as: Option<PathBuf>,
}

pub(crate) struct FolderNames {
    file: PathBuf,
}

/// One writer of the table in this process: a bind reads it whole and adds a line.
static TABLE: Mutex<()> = Mutex::new(());

impl FolderNames {
    /// The table of the store whose kernel root is `kernel_root`.
    pub(crate) fn beside(kernel_root: &Path) -> Self {
        Self {
            file: kernel_root.with_file_name("folder-names"),
        }
    }

    /// The digest that a route of `root` is bound to; `path_digest` is the digest of the root's own path.
    ///
    /// - A folder that the table knows is its project, under whatever name it stands now: a renamed or moved folder
    ///   keeps its rows, and a link to it is the folder.
    /// - A folder that the table does not know, at a path that it knows: where the folder that had the path still
    ///   stands under another name, this is a new folder and a new project, of this path and this folder; where it
    ///   does not, this folder takes the path's project, as before (a checkout removed and cloned again).
    /// - A folder and a path that the table does not know: the path's own project, as before. A copy is such a
    ///   folder, and so is the folder's parent.
    pub(crate) fn project_of(&self, root: &Path, path_digest: &str) -> Bound {
        let by_path = || Bound {
            digest: path_digest.to_owned(),
            known_as: None,
        };
        let Some(folder) = Folder::at(root) else {
            return by_path();
        };
        let path = root.as_os_str().as_bytes();
        let _one = TABLE
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let table = self.read();
        if let Some(known) = table.iter().rev().find(|seen| seen.folder == folder) {
            let known_as = (known.path != path).then(|| {
                self.add(&known.digest, folder, path);
                PathBuf::from(std::ffi::OsStr::from_bytes(&known.path))
            });
            return Bound {
                digest: known.digest.clone(),
                known_as,
            };
        }
        let digest = match table.iter().rev().find(|seen| seen.path == path) {
            Some(named) if self.stands_elsewhere(&table, named, path) => {
                let mut fresh = Sha256::new();
                fresh.update(path);
                fresh.update(format!(
                    "\0{}:{}:{}",
                    folder.device, folder.inode, folder.born_ns
                ));
                format!("{:x}", fresh.finalize())
            }
            Some(named) => named.digest.clone(),
            None => path_digest.to_owned(),
        };
        self.add(&digest, folder, path);
        Bound {
            digest,
            known_as: None,
        }
    }

    /// Whether the folder that `named` saw at `path` stands now under another name that the table holds.
    fn stands_elsewhere(&self, table: &[Seen], named: &Seen, path: &[u8]) -> bool {
        table.iter().any(|seen| {
            seen.folder == named.folder
                && seen.path != path
                && Folder::at(Path::new(std::ffi::OsStr::from_bytes(&seen.path)))
                    == Some(seen.folder)
        })
    }

    fn read(&self) -> Vec<Seen> {
        let Ok(text) = std::fs::read_to_string(&self.file) else {
            return Vec::new();
        };
        text.lines().filter_map(parse).collect()
    }

    fn add(&self, digest: &str, folder: Folder, path: &[u8]) {
        let hex: String = path.iter().map(|byte| format!("{byte:02x}")).collect();
        let line = format!(
            "{digest} {} {} {} {hex}\n",
            folder.device, folder.inode, folder.born_ns
        );
        let opened = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.file);
        if let Ok(mut file) = opened {
            let _ = file.write_all(line.as_bytes());
        }
    }
}

fn parse(line: &str) -> Option<Seen> {
    let mut parts = line.split(' ');
    let digest = parts.next()?.to_owned();
    let folder = Folder {
        device: parts.next()?.parse().ok()?,
        inode: parts.next()?.parse().ok()?,
        born_ns: parts.next()?.parse().ok()?,
    };
    let hex = parts.next()?;
    let path = (0..hex.len())
        .step_by(2)
        .map(|at| u8::from_str_radix(hex.get(at..at + 2)?, 16).ok())
        .collect::<Option<Vec<u8>>>()?;
    Some(Seen {
        digest,
        folder,
        path,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const OWN: &str = "1111111111111111111111111111111111111111111111111111111111111111";
    const OTHER: &str = "2222222222222222222222222222222222222222222222222222222222222222";

    /// A table beside a kernel root of its own, and a directory for the folders.
    fn table() -> (tempfile::TempDir, FolderNames) {
        let dir = tempfile::tempdir().unwrap();
        let names = FolderNames::beside(&dir.path().join("kernel"));
        (dir, names)
    }

    #[test]
    fn a_renamed_folder_keeps_its_project_and_a_copy_and_the_parent_have_their_own() {
        let (dir, names) = table();
        let first = dir.path().join("plain");
        std::fs::create_dir(&first).unwrap();
        assert_eq!(names.project_of(&first, OWN).digest, OWN);

        let renamed = dir.path().join("plain-renamed");
        std::fs::rename(&first, &renamed).unwrap();
        let bound = names.project_of(&renamed, OTHER);
        assert_eq!(bound.digest, OWN, "the folder under its new name");
        assert_eq!(bound.known_as.as_deref(), Some(first.as_path()));
        assert_eq!(
            names.project_of(&renamed, OTHER).known_as,
            None,
            "said once"
        );

        let copy = dir.path().join("plain-copy");
        std::fs::create_dir(&copy).unwrap();
        assert_eq!(
            names.project_of(&copy, OTHER).digest,
            OTHER,
            "a copy is another folder"
        );
        assert_eq!(
            names.project_of(dir.path(), OTHER).digest,
            OTHER,
            "and so is the parent"
        );
    }

    #[test]
    fn a_new_folder_at_the_old_name_is_a_new_project_while_the_moved_one_stands() {
        let (dir, names) = table();
        let first = dir.path().join("plain");
        std::fs::create_dir(&first).unwrap();
        names.project_of(&first, OWN);
        let moved = dir.path().join("moved");
        std::fs::rename(&first, &moved).unwrap();
        assert_eq!(names.project_of(&moved, OTHER).digest, OWN);

        std::fs::create_dir(&first).unwrap();
        let stranger = names.project_of(&first, OWN).digest;
        assert_ne!(stranger, OWN, "the old name's project went with the folder");
        assert_eq!(
            names.project_of(&first, OWN).digest,
            stranger,
            "and the new folder keeps the one it got"
        );
        assert_eq!(names.project_of(&moved, OTHER).digest, OWN);
    }

    #[test]
    fn a_folder_made_anew_at_its_path_takes_the_path_s_project_as_before() {
        let (dir, names) = table();
        let first = dir.path().join("plain");
        std::fs::create_dir(&first).unwrap();
        names.project_of(&first, OWN);
        std::fs::remove_dir(&first).unwrap();
        std::fs::create_dir(&first).unwrap();
        assert_eq!(names.project_of(&first, OWN).digest, OWN);
    }
}
