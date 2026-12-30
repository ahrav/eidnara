//! Whether a project's root still names the directory that its memory was first bound in.
//!
//! A project is the digest of its root's path (`project.rs`), so a directory that takes the place of another at one
//! path is served the other's memory: a folder deleted and made again, a checkout moved away and another moved in, a
//! volume mounted there. The path cannot tell the two apart. The file system can: a directory keeps its inode number
//! and its creation time for as long as it lives, whatever is written inside it and wherever it is moved on its
//! volume. The first bind of a project pins the two beside the Kernel root, and a later bind whose root shows another
//! pair is of another directory, which is bound as a project of its own (`ProjectBinding::of_place`).
//!
//! This is an outside seat's prototype. The pin is a file here; a state of the project that every reader must agree on
//! is the daemon's own commit in the Kernel log, as the archive's is (`archive.rs`).

use std::fs;
use std::io::Write;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

/// What sits beside the Kernel root and holds one pin for each project that was bound.
const DIRECTORY: &str = "place-pins";

/// The pins of one data root.
#[derive(Debug)]
pub(crate) struct Pins {
    directory: PathBuf,
}

impl Pins {
    /// The pins that stand beside `kernel_root`.
    pub(crate) fn beside(kernel_root: &Path) -> Self {
        Self {
            directory: kernel_root.with_file_name(DIRECTORY),
        }
    }

    /// The place of `root`, the resolved root of the project `digest`, where it is another directory than the one
    /// pinned for the project; `None` where it is that one. The first bind pins what it finds and is of that
    /// directory. A root that cannot be read, a volume that gives no inode number, and a pin that cannot be read or
    /// written say nothing, and the bind goes on as it did before there were pins.
    pub(crate) fn other_place(&self, digest: &str, root: &Path) -> Option<String> {
        let found = place_of(told_by(root))?;
        let pin = self.directory.join(digest);
        let pinned = match fs::read_to_string(&pin) {
            Ok(pinned) => pinned,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => self.pin(&pin, &found)?,
            Err(_) => return None,
        };
        (pinned != found).then_some(found)
    }

    /// Writes `found` as the pin at `pin` unless one stands, and returns the pin that stands then: of two first binds
    /// at once one pins, and both read that one. The pin is whole before it has its name.
    fn pin(&self, pin: &Path, found: &str) -> Option<String> {
        fs::create_dir_all(&self.directory).ok()?;
        let mut nonce = [0u8; 8];
        getrandom::getrandom(&mut nonce).ok()?;
        let draft = pin.with_extension(format!("{:016x}.draft", u64::from_ne_bytes(nonce)));
        let written = (fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&draft))
        .and_then(|mut file| {
            file.write_all(found.as_bytes())
                .and_then(|()| file.sync_all())
        });
        // A hard link fails where the name stands, so the first pin is never replaced.
        let _ = written.and_then(|()| fs::hard_link(&draft, pin));
        let _ = fs::remove_file(&draft);
        fs::read_to_string(pin).ok()
    }
}

/// The directory whose place tells of `root`: the nearest one at or above it that holds an entry named `.git`, or
/// `root` where none does. Git removes a folder below a checkout's root and makes it again, as where a branch without
/// it is checked out and then the first one, and the checkout is the same; a session of OpenCode that is started in
/// such a folder has it as its project's root.
fn told_by(root: &Path) -> &Path {
    let checkout = root.ancestors().find(|above| above.join(".git").exists());
    checkout.unwrap_or(root)
}

/// The inode number of the directory at `root` and its creation time, as text. `None` for what is no directory, cannot
/// be read, or has the inode number zero. Two directories made in one tick of the clock can share the time, and a
/// volume can give a freed number to the next directory made, so the pair is compared and neither alone.
fn place_of(root: &Path) -> Option<String> {
    let found = fs::metadata(root).ok().filter(fs::Metadata::is_dir)?;
    let inode = found.ino();
    let born = (found.created().ok())
        .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
        .map_or_else(|| "-".to_owned(), |at| at.as_nanos().to_string());
    (inode != 0).then(|| format!("{inode} {born}\n"))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A folder below a checkout's root is told by the checkout: made again by git it is of the same place, and below
    /// another checkout at the path it is of another. Rejects a pin of the folder itself, to which a branch switch
    /// that removes the folder and makes it again is another directory.
    #[test]
    fn a_folder_below_a_checkout_is_another_place_only_with_another_checkout() {
        let home = tempfile::tempdir().unwrap();
        let pins = Pins::beside(&home.path().join("kernel"));
        let checkout = home.path().join("checkout");
        let folder = checkout.join("packages/x");
        let made = || {
            fs::create_dir_all(&folder).unwrap();
            fs::create_dir(checkout.join(".git")).unwrap();
        };
        let another = || pins.other_place("folder", &folder).is_some();
        made();
        assert!(!another(), "the first bind pins the checkout");
        fs::remove_dir(&folder).unwrap();
        fs::create_dir(&folder).unwrap();
        assert!(!another(), "made again below the same checkout");
        fs::rename(&checkout, home.path().join("aside")).unwrap();
        made();
        assert!(another(), "another checkout holds the path");
    }

    /// The acts are the file system's own: a directory made again or put in another's place is another one, and one
    /// that is written into, moved away and moved back is the same. Rejects a pin that compares the path alone (no act
    /// here changes it), one that follows the newest bind (the first directory would then be another on its return),
    /// and one that takes a change inside the directory for a change of the directory.
    #[test]
    fn a_root_is_another_directory_only_where_another_one_holds_its_path() {
        let home = tempfile::tempdir().unwrap();
        let pins = Pins::beside(&home.path().join("kernel"));
        let root = home.path().join("project");
        let aside = home.path().join("aside");
        fs::create_dir(&root).unwrap();
        let another = |digest: &str| pins.other_place(digest, &root).is_some();

        assert!(!another("first"), "the first bind pins the directory");
        fs::write(root.join("README.md"), "changed inside").unwrap();
        fs::create_dir(root.join("src")).unwrap();
        assert!(
            !another("first"),
            "a change inside is no change of the directory"
        );
        fs::rename(&root, &aside).unwrap();
        fs::rename(&aside, &root).unwrap();
        assert!(
            !another("first"),
            "moved away and back, it is the same directory"
        );

        fs::rename(&root, &aside).unwrap();
        fs::create_dir(&root).unwrap();
        assert!(
            another("first"),
            "a directory made at the path is another one"
        );
        assert!(another("first"), "and stays another: the first pin stands");
        assert!(
            !another("second"),
            "a project with no pin takes what it finds"
        );

        fs::remove_dir(&root).unwrap();
        assert!(!another("first"), "a root that is gone says nothing");
        fs::rename(&aside, &root).unwrap();
        assert!(
            !another("first"),
            "the first directory is itself on its return"
        );
    }
}
