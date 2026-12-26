//! The access lists that a directory on the way to a store can carry beside its mode.

use std::os::fd::{AsFd, AsRawFd};

/// Whether an open directory carries an access list beside its mode, or does not tell. The group bits of its mode are the
/// mask of the list then, and another account can have an entry of its own, so the exception of
/// [`crate::others_cannot_rename`] does not hold for such a directory. One without the attribute has no list, and neither
/// has one on a file system that keeps none.
pub fn may_carry_access_list(directory: impl AsFd) -> bool {
    #[cfg(target_os = "linux")]
    {
        // SAFETY: the descriptor is borrowed for the call and the name ends in NUL. A size of zero asks for the length of
        // the value alone, so the call writes through no pointer.
        let length = unsafe {
            libc::fgetxattr(
                directory.as_fd().as_raw_fd(),
                c"system.posix_acl_access".as_ptr(),
                std::ptr::null_mut(),
                0,
            )
        };
        let error = std::io::Error::last_os_error().raw_os_error();
        length >= 0 || !matches!(error, Some(libc::ENODATA | libc::EOPNOTSUPP))
    }
    // The lists of other systems have other names, and nothing here reads them.
    #[cfg(not(target_os = "linux"))]
    {
        let _ = directory.as_fd().as_raw_fd();
        true
    }
}

/// Gives a directory a list with an entry for the running user, so that it says more than a mode, and the mode 0775. A
/// user namespace that maps no other account takes this one. Version 2 stands first, then a tag, the rights and an id for
/// each entry: the owner, that user, the group, the mask and all others.
#[cfg(all(test, target_os = "linux"))]
pub(crate) fn give_access_list(directory: &std::path::Path) {
    use std::os::unix::ffi::OsStrExt;

    let path = std::ffi::CString::new(directory.as_os_str().as_bytes()).expect("a path");
    // SAFETY: `geteuid` reads the effective user id and has no preconditions.
    let user = unsafe { libc::geteuid() };
    let none = u32::MAX;
    let mut list = 2_u32.to_le_bytes().to_vec();
    for (tag, rights, id) in [
        (1, 7, none),
        (2, 7, user),
        (4, 5, none),
        (16, 7, none),
        (32, 5, none),
    ] {
        list.extend(u16::to_le_bytes(tag));
        list.extend(u16::to_le_bytes(rights));
        list.extend(u32::to_le_bytes(id));
    }
    // SAFETY: both texts end in NUL, and the value is valid for its own length.
    let done = unsafe {
        libc::setxattr(
            path.as_ptr(),
            c"system.posix_acl_access".as_ptr(),
            list.as_ptr().cast(),
            list.len(),
            0,
        )
    };
    let error = std::io::Error::last_os_error();
    assert_eq!(
        done, 0,
        "the file system of {directory:?} keeps no access lists: {error}"
    );
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;

    /// A descriptor that only names the directory gives no attribute at all, which is not the answer that there is none.
    #[test]
    fn an_access_list_is_found_and_a_descriptor_that_does_not_tell_counts_as_one() {
        use std::os::unix::fs::OpenOptionsExt;

        let directory = tempfile::tempdir().expect("a directory");
        let opened = std::fs::File::open(directory.path()).expect("open it");
        assert!(!may_carry_access_list(&opened), "a mode alone");
        let named = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_PATH)
            .open(directory.path())
            .expect("name it");
        assert!(may_carry_access_list(&named), "no answer");
        let without = std::fs::File::open("/proc").expect("a file system that keeps no lists");
        assert!(!may_carry_access_list(&without), "no such lists");

        give_access_list(directory.path());
        assert!(may_carry_access_list(&opened), "a list");
    }
}
