//! Which directories on the way to a store leave the renaming of their entries to the user alone.

use std::path::Path;

/// The directories that Eidnara makes in a data root: `sqlite_store_path` in `storage-types` and the host's runtime
/// directory stand below the first, the lifecycle locks below the second.
pub const MANAGED_DIR_NAMES: [&str; 2] = ["eidnara", ".eidnara-coordination"];

const STICKY: u32 = 0o1000;

/// The id that Linux shows for every user and every group that a user namespace does not map.
pub const OVERFLOW_ID: u32 = 65_534;

/// Whether `directory` gets no exception for the user's private group, so that [`others_cannot_rename`] is asked about it
/// as `strict`: the file system's root, a directory that has the name of one that Eidnara makes, and all below such a one.
/// Eidnara makes those with no write bit for the group, and no program of the user made the root. A relative path does
/// not name what lies above it, so each directory of one is held strictly too.
///
/// The spelling of a path shows nothing about who made it, so a name only ever takes the exception away, and once it has,
/// it does so for all that lies below.
pub fn is_held_strictly(directory: &Path) -> bool {
    !directory.is_absolute()
        || directory.parent().is_none()
        || directory.components().any(|component| {
            MANAGED_DIR_NAMES
                .iter()
                .any(|made| component.as_os_str() == *made)
        })
}

/// Whether a directory belongs to the user or root and nobody else can rename its entries. `owner` and `user` are a
/// user id and a group id each; those of `user` are the effective ones of the process.
///
/// The sticky bit leaves the renaming of an entry to its owner. Unless `strict` holds, the group's write bit passes
/// where the group is the user's private one, whose id is the process's group and equals the user's: a umask of 002
/// leaves that bit on each directory that a program makes, `~/.local/share` among them. Root's group can have members, and
/// the overflow id stands for many groups. `mode` tells nothing of an access list, which the caller asks for itself with
/// `may_carry_access_list` of the crate `lease`.
///
/// `othersCanRename` in `packages/opencode-plugin/src/shared/safe-ancestor.ts` is the same rule, and
/// `crates/host-runtime/tests/fixtures/ancestor-vectors.json` holds the cases of both.
pub fn others_cannot_rename(mode: u32, owner: (u32, u32), user: (u32, u32), strict: bool) -> bool {
    let (uid, gid) = user;
    let private_group = uid != 0 && uid != OVERFLOW_ID && uid == gid && owner.1 == uid;
    let writable = if private_group && !strict {
        0o002
    } else {
        0o022
    };
    (owner.0 == uid || owner.0 == 0) && (mode & writable == 0 || mode & STICKY != 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A relative path is one below any directory of this process, one of our own among them.
    #[cfg(unix)]
    #[test]
    fn the_root_a_relative_path_and_all_from_the_first_managed_name_down_are_held_strictly() {
        for directory in ["/home", "/home/u/.local/share", "/srv/eidnara-data/run"] {
            assert!(!is_held_strictly(Path::new(directory)), "{directory}");
        }
        for directory in [
            "/",
            "/home/u/.local/share/eidnara",
            "/home/u/.local/share/eidnara/memory",
            "/home/u/.local/share/.eidnara-coordination",
            // A second such name below makes nothing above it milder.
            "/srv/eidnara",
            "/srv/eidnara/other",
            "/srv/eidnara/other/eidnara/run",
            "",
            "share",
            "home/u/.local/share",
        ] {
            assert!(is_held_strictly(Path::new(directory)), "{directory}");
        }
    }
}
