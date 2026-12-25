//! The links on the way to the data root.
//!
//! Every walk below the root refuses a link, so what asks for the root gets one without any. The clients have to find
//! the same directory: `packages/opencode-plugin/src/shared/host-lifecycle/paths.ts` keeps the same rule, and
//! `release/data-root-links.json` holds the cases that the tests of both read.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use rustix::fs::lstat;
use rustix::io::Errno;

use crate::instance::{S_IFLNK, S_IFMT, is_safe_ancestor, mode_bits};

/// A path with more links than this is taken for a loop, as Linux takes it.
const MAX_LINKS: usize = 40;

/// `root` with its links followed, where each of them counts: the running user or root owns the link, its target is
/// UTF-8, every part passed on the way to it is a directory that the walks accept, and the directory that holds it is
/// writable by its owner alone, with the sticky bit or without it. A parent segment asks that the walks accept the
/// parts ahead of it, which the path that is found no longer names. The walks' exception for the user's private group does
/// not count for a link. `root` comes back as it is spelled where it is not
/// UTF-8, and where it holds no link, one that does not count, or an entry that cannot be looked at. The walk that
/// follows refuses the first link that is left on the way, which need not be the one that does not count.
pub(crate) fn follow_links(root: PathBuf) -> PathBuf {
    let user = rustix::process::geteuid().as_raw();
    followed(&root, user).unwrap_or(root)
}

/// [`follow_links`] for the root that the environment names, once in a process for each spelling: a link that is made
/// or turned while a command runs does not part its locks from its files.
pub(crate) fn follow_links_once(root: PathBuf) -> PathBuf {
    // Two paths can be equal and spelled in two ways, so the key is the text.
    static FOUND: Mutex<BTreeMap<OsString, PathBuf>> = Mutex::new(BTreeMap::new());
    let mut found = FOUND.lock().unwrap_or_else(PoisonError::into_inner);
    let spelled = root.as_os_str().to_owned();
    let settled = found.entry(spelled).or_insert_with(|| follow_links(root));
    settled.clone()
}

/// The path behind the links of `root` for a user, or nothing where `root` stands as it is spelled.
fn followed(root: &Path, user: u32) -> Option<PathBuf> {
    // The clients read a path as text, and have to find the same directory.
    root.to_str()?;
    let mut rest = names(root);
    if rest.iter().any(|name| name == "..") {
        return None;
    }
    let mut found = PathBuf::from("/");
    let mut safe = is_safe_ancestor(&lstat(&found).ok()?);
    let mut links = 0;
    while let Some(name) = rest.pop() {
        if name == ".." {
            if !safe {
                return None;
            }
            found.pop();
            continue;
        }
        let next = found.join(name);
        let entry = match lstat(&next) {
            Ok(entry) => entry,
            // The walk makes what is not there, and a parent segment has nothing to leave.
            Err(Errno::NOENT) if links > 0 && !rest.iter().any(|name| name == "..") => {
                found = next;
                found.extend(rest.iter().rev());
                return Some(found);
            }
            Err(_) => return None,
        };
        if mode_bits(&entry) & S_IFMT != S_IFLNK {
            safe &= is_safe_ancestor(&entry);
            found = next;
            continue;
        }
        links += 1;
        let shared = mode_bits(&lstat(&found).ok()?) & 0o022 != 0;
        let foreign = entry.st_uid != user && entry.st_uid != 0;
        if !safe || shared || foreign || links > MAX_LINKS {
            return None;
        }
        let target = std::fs::read_link(&next).ok()?;
        target.to_str()?;
        if target.is_absolute() {
            found = PathBuf::from("/");
        }
        rest.extend(names(&target));
    }
    (links > 0).then_some(found)
}

/// The names of `path` with its parent segments, the last one first.
fn names(path: &Path) -> Vec<OsString> {
    let names = path
        .components()
        .rev()
        .filter(|part| matches!(part, Component::Normal(_) | Component::ParentDir));
    names.map(|part| part.as_os_str().to_owned()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instance::{InstanceError, InstanceGuard, data_dir_path};
    use std::ffi::OsStr;
    use std::fs::{Permissions, create_dir, set_permissions, symlink_metadata};
    use std::os::unix::ffi::OsStrExt;
    use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};

    /// An empty directory and its real path, so that each link below it is one that a test made.
    fn scratch() -> (tempfile::TempDir, PathBuf) {
        let scratch = tempfile::tempdir().expect("an empty directory");
        let path = std::fs::canonicalize(scratch.path()).expect("its real path");
        (scratch, path)
    }

    #[test]
    fn every_case_that_the_clients_read_too_leads_to_its_root() {
        let table = include_str!("../../../release/data-root-links.json");
        let table: serde_json::Value = serde_json::from_str(table).expect("the table");
        let text = |value: &serde_json::Value| value.as_str().expect("a text").to_owned();
        for case in table["cases"].as_array().expect("the cases") {
            let (_scratch, path) = scratch();
            let path = path.to_str().expect("a UTF-8 temporary path");
            for (name, what) in case["tree"].as_object().expect("a tree") {
                let (entry, what) = (format!("{path}/{name}"), text(what));
                if name.ends_with('/') {
                    create_dir(&entry).expect("a directory");
                    let mode = u32::from_str_radix(&what, 8).expect("a mode");
                    set_permissions(&entry, Permissions::from_mode(mode)).expect("its mode");
                } else if what.is_empty() {
                    std::fs::write(&entry, "").expect("a file");
                } else {
                    symlink(what.replace('@', path), &entry).expect("a link");
                }
            }
            let root = format!("{path}/{}", text(&case["root"]));
            assert_eq!(
                follow_links(root.into()).as_os_str(),
                OsStr::new(&format!("{path}/{}", text(&case["found"]))),
                "{}",
                case["name"]
            );
        }
    }

    /// Whoever owns a link chooses where it leads, so a third user's counts for nobody, and root's for everybody.
    #[test]
    fn a_link_counts_by_its_owner() {
        let (_scratch, path) = scratch();
        create_dir(path.join("disk")).expect("a directory");
        symlink("disk", path.join("home")).expect("a link");
        let root = path.join("home/share");
        let user = rustix::process::geteuid().as_raw();
        assert_eq!(followed(&root, user), Some(path.join("disk/share")));
        if user != 0 {
            assert_eq!(followed(&root, user + 1), None);
        }

        // Where the system's programs have one directory, `/bin` is a link that root made.
        if symlink_metadata("/bin").is_ok_and(|entry| entry.is_symlink() && entry.uid() == 0) {
            assert_eq!(
                followed(Path::new("/bin/none"), user + 1),
                Some(PathBuf::from("/usr/bin/none"))
            );
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_path_has_at_most_as_many_links_as_linux_follows() {
        let (_scratch, path) = scratch();
        create_dir(path.join("0")).expect("a directory");
        for link in 1..=41 {
            symlink((link - 1).to_string(), path.join(link.to_string())).expect("a link");
        }
        for (links, found) in [("40", "0"), ("41", "41")] {
            assert_eq!(follow_links(path.join(links)), path.join(found));
            assert_eq!(path.join(links).metadata().is_ok(), found == "0");
        }
    }

    #[test]
    fn a_link_in_the_place_of_the_root_moves_no_command_that_runs() {
        let (_scratch, path) = scratch();
        let home = path.join("home");
        create_dir(&home).expect("a directory");
        assert_eq!(follow_links_once(home.clone()), home);
        std::fs::remove_dir(&home).expect("the directory goes");
        symlink("disk", &home).expect("a link in its place");
        assert_eq!(follow_links_once(home.clone()), home);
        assert_eq!(follow_links(home), path.join("disk"));
    }

    #[test]
    fn each_spelling_of_a_root_has_a_result_of_its_own() {
        let (_scratch, path) = scratch();
        let (one, two) = (path.join("one"), path.join("two"));
        assert_eq!(follow_links_once(one.clone()), one);
        assert_eq!(follow_links_once(two.clone()), two);
        symlink("disk", &one).expect("a link");
        assert_eq!(follow_links_once(one.clone()), one);
        // With a separator at its end it is equal to `one` as a path, and asked for the first time.
        assert_eq!(follow_links_once(one.join("")), path.join("disk"));
    }

    /// The table is text, so it holds the name with a replacement character of its own and not this one.
    #[test]
    fn a_link_to_a_name_that_is_not_utf_8_is_not_followed() {
        let (_scratch, path) = scratch();
        let home = path.join("home");
        symlink(OsStr::from_bytes(b"disk\xff"), &home).expect("a link");
        assert_eq!(follow_links(home.clone()), home);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_root_that_is_not_utf_8_keeps_its_spelling_and_a_link_on_it_is_refused() {
        let (_scratch, path) = scratch();
        create_dir(path.join("disk")).expect("a directory");
        let home = path.join(OsStr::from_bytes(b"home\xff"));
        symlink("disk", &home).expect("a link");
        assert_eq!(follow_links(home.join("share")), home.join("share"));
        let refused = InstanceGuard::acquire(Some(&home), &"a".repeat(64));
        assert!(matches!(refused, Err(InstanceError::Insecure { path, .. }) if path == home));
    }

    /// The setup socket stands in the directory that the link leads to, so that path has to fit, and not the one
    /// that the user spells.
    #[test]
    fn the_bound_on_the_root_is_on_the_path_behind_the_link() {
        let (_scratch, path) = scratch();
        let long = path.join("x".repeat(100));
        create_dir(&long).expect("a directory with a long name");
        symlink(&long, path.join("short")).expect("a link to it");
        symlink(&path, long.join("home")).expect("a link out of it");

        let refused = data_dir_path(Some(&path.join("short"))).expect_err("a root too long");
        assert!(matches!(refused, InstanceError::DataDirTooLong(root) if root == long));
        let root = data_dir_path(Some(&long.join("home/share"))).expect("a root that fits");
        assert_eq!(root, path.join("share"));
    }

    #[test]
    fn a_root_and_a_link_to_it_have_one_host() {
        let (_scratch, path) = scratch();
        create_dir(path.join("disk")).expect("a directory");
        symlink("disk", path.join("home")).expect("a link");
        let digest = "a".repeat(64);
        let host = InstanceGuard::acquire(Some(&path.join("home")), &digest).expect("a host");
        assert_eq!(host.dir_path(), path.join("disk/eidnara/run"));
        let second = InstanceGuard::acquire(Some(&path.join("disk")), &digest);
        assert!(matches!(second, Err(InstanceError::AlreadyRunning)));
    }
}
