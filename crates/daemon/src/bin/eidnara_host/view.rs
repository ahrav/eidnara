//! The view of a person's home for a daemon that serves the person under a user of its own.
//!
//! Root makes it ahead of the daemon, from a unit of its own. It is a second mount of the home that nobody can write
//! through and that follows no link, in which the files of the person are the daemon's, and a file of anybody else in that
//! home is as shut to the daemon as it is to the person. No mount that lies inside the home is part of it.
#![allow(unsafe_code)]
#![deny(clippy::undocumented_unsafe_blocks)]

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd as _, OwnedFd};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

use rustix::fs::CWD;
use rustix::mount::{MoveMountFlags, OpenTreeFlags, move_mount, open_tree};

/// A user and a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ids {
    pub user: u32,
    pub group: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct View {
    pub home: PathBuf,
    pub place: PathBuf,
    /// The person, who owns the files of `home`.
    pub from: Ids,
    /// The daemon's user, to whom they belong at `place`.
    pub to: Ids,
}

/// `struct mount_attr` of mount_setattr(2), whose attributes are those of `linux/mount.h`.
#[repr(C)]
struct MountAttr {
    set: u64,
    clear: u64,
    propagation: u64,
    user_namespace: u64,
}

const RDONLY: u64 = 0x1;
const NOSUID: u64 = 0x2;
const NODEV: u64 = 0x4;
const IDMAP: u64 = 0x0010_0000;
const NOSYMFOLLOW: u64 = 0x0020_0000;

impl Ids {
    fn parse(text: &OsStr) -> Option<Self> {
        let (user, group) = text.to_str()?.split_once(':')?;
        // No person of this setup is root, and no daemon is.
        let number = |text: &str| text.parse().ok().filter(|number| *number != 0);
        Some(Self {
            user: number(user)?,
            group: number(group)?,
        })
    }
}

impl View {
    /// `<home> <place> <person's uid>:<gid> <daemon's uid>:<gid>`
    pub fn parse(args: &[OsString]) -> Result<Self, String> {
        let view = match args {
            [home, place, from, to]
                if [home, place]
                    .iter()
                    .all(|path| Path::new(path).is_absolute()) =>
            {
                Ids::parse(from).zip(Ids::parse(to)).map(|(from, to)| Self {
                    home: home.into(),
                    place: place.into(),
                    from,
                    to,
                })
            }
            _ => None,
        };
        view.ok_or(
            "view takes two absolute paths, the person's <uid>:<gid> and the daemon's <uid>:<gid>"
                .to_owned(),
        )
    }

    pub fn make(&self) -> io::Result<()> {
        let tree = open_tree(
            CWD,
            &self.home,
            OpenTreeFlags::OPEN_TREE_CLONE | OpenTreeFlags::OPEN_TREE_CLOEXEC,
        )?;
        let names = self.names()?;
        let attr = MountAttr {
            set: RDONLY | NOSUID | NODEV | NOSYMFOLLOW | IDMAP,
            clear: 0,
            propagation: 0,
            user_namespace: names.as_raw_fd().try_into().expect("an open file's number"),
        };
        // SAFETY: both files are open for the call, the path is an empty C string, and `attr` is readable for its size.
        let set = unsafe {
            libc::syscall(
                libc::SYS_mount_setattr,
                tree.as_raw_fd(),
                c"".as_ptr(),
                libc::AT_EMPTY_PATH,
                &raw const attr,
                size_of::<MountAttr>(),
            )
        };
        if set != 0 {
            return Err(io::Error::last_os_error());
        }
        let here = MoveMountFlags::MOVE_MOUNT_F_EMPTY_PATH;
        Ok(move_mount(&tree, "", CWD, &self.place, here)?)
    }

    /// A user namespace that gives `from` the name of `to` and knows nobody else. It lives in a child until it is open.
    fn names(&self) -> io::Result<OwnedFd> {
        let mut holder = Ends(holder()?);
        let of = |file: &str| {
            Path::new("/proc")
                .join(holder.0.id().to_string())
                .join(file)
        };
        let map = |from: u32, to: u32| format!("{from} {to} 1\n");
        std::fs::write(of("uid_map"), map(self.from.user, self.to.user))?;
        std::fs::write(of("gid_map"), map(self.from.group, self.to.group))?;
        let names = File::open(of("ns/user"))?;
        drop(holder.0.stdin.take());
        Ok(names.into())
    }
}

/// A process in a user namespace of its own, which ends with its input.
fn holder() -> io::Result<Child> {
    let mut command = Command::new("/bin/cat");
    command.stdin(Stdio::piped()).stdout(Stdio::null());
    // SAFETY: the closure makes one system call between the fork and the exec, and touches no memory of the parent.
    unsafe {
        command.pre_exec(|| match libc::unshare(libc::CLONE_NEWUSER) {
            0 => Ok(()),
            _ => Err(io::Error::last_os_error()),
        });
    }
    command.spawn()
}

struct Ends(Child);

impl Drop for Ends {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_view_names_two_absolute_places_and_two_accounts_that_are_not_roots() {
        let parse = |line: &str| {
            let words: Vec<OsString> = line.split(' ').map(OsString::from).collect();
            View::parse(&words)
        };
        let view = parse("/home/ann /place 1000:1001 900:901").unwrap();
        assert_eq!(
            (view.home, view.place),
            ("/home/ann".into(), "/place".into())
        );
        let ids = |user, group| Ids { user, group };
        assert_eq!((view.from, view.to), (ids(1000, 1001), ids(900, 901)));
        for line in [
            "",
            "/home/ann /place 1000:1001",
            "/home/ann /place 1000:1001 900:901 more",
            "home/ann /place 1000:1001 900:901",
            "/home/ann place 1000:1001 900:901",
            "/home/ann /place 0:1001 900:901",
            "/home/ann /place 1000:0 900:901",
            "/home/ann /place 1000:1001 0:901",
            "/home/ann /place 1000 900:901",
            "/home/ann /place ann:ann 900:901",
            "/home/ann /place -1:1001 900:901",
        ] {
            assert!(parse(line).is_err(), "{line:?}");
        }
    }
}
