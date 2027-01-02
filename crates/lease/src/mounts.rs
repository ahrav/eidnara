//! What a mount lets a process do at a path: a daemon under a user of its own has the home of the person whom it serves
//! in a mount that is read-only and follows no symbolic link, called a view here.

use std::io;
use std::path::Path;

/// `ST_RDONLY` and `ST_NOSYMFOLLOW` of statfs(2).
const READ_ONLY: u64 = 0x1;
const NO_LINKS: u64 = 0x2000;

/// The flags of the mount that `path` lies on. What is not there lies on the mount of what holds it.
fn flags(path: &Path) -> io::Result<u64> {
    #[cfg(target_os = "linux")]
    for at in path.ancestors() {
        match rustix::fs::statfs(at) {
            Ok(mount) => return Ok(mount.f_flags as u64),
            Err(rustix::io::Errno::NOENT | rustix::io::Errno::NOTDIR) => {}
            Err(errno) => return Err(errno.into()),
        }
    }
    let _ = path;
    Err(io::ErrorKind::Unsupported.into())
}

/// Whether the mount that `path` lies on is read-only and follows no link.
pub fn is_sealed(path: &Path) -> bool {
    flags(path).is_ok_and(|flags| flags & READ_ONLY != 0 && flags & NO_LINKS != 0)
}

/// Whether the kernel follows no link where `path` lies, or has just refused to follow one on the way there. A program
/// that reads a link's text for itself would go where no file of the view is.
pub fn follows_no_links(path: &Path) -> bool {
    match flags(path) {
        Ok(flags) => flags & NO_LINKS != 0,
        Err(error) => error.raw_os_error() == Some(libc::ELOOP),
    }
}

/// Whether `named` may be read for `by`, a file or a folder whose words name it or that it was found from. What lies in
/// a view names nothing outside one: whoever wrote it may write there and may not read all that the process may. It is
/// so at this instant alone, and a name that is changed behind it is not seen.
pub fn keeps_to_views(by: &Path, named: &Path) -> bool {
    !follows_no_links(by) || follows_no_links(named)
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    /// Every answer for a place that is in no view, which each machine has. The tests of the daemon that mount a view
    /// have the others.
    #[test]
    fn an_ordinary_mount_is_no_view_and_holds_nothing_back() {
        let directory = tempfile::tempdir().unwrap();
        let absent = directory.path().join("absent").join("deeper");
        for path in [directory.path(), &*absent] {
            assert!(!is_sealed(path) && !follows_no_links(path), "{path:?}");
            assert!(keeps_to_views(path, Path::new("/proc")), "{path:?}");
        }
    }
}
