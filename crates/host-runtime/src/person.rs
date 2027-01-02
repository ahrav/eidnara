//! The one person whom a host under a user of its own serves, beside the operator.
//!
//! Such a host has no key. The kernel names the user of whoever dials one of its sockets, and that user is the operator,
//! the person, or nobody.

use std::io;
use std::os::fd::{AsRawFd as _, OwnedFd};
use std::os::unix::ffi::OsStringExt as _;
use std::path::{Path, PathBuf};

use lease::is_sealed;
use rustix::fs::{AtFlags, FlockOperation, Mode, OFlags};
use rustix::io::Errno;
use serde::{Deserialize, Serialize};
use tokio::net::{UnixListener, UnixStream};

use crate::connection_file::KEY_LEN;
use crate::instance::{CONNECTION_FILE_NAME, InstanceError, SETUP_SOCKET_NAME};

/// What a host without a key publishes in its place. It proves nothing, and no socket of the host goes by it.
pub const NO_KEY: [u8; KEY_LEN] = [0; KEY_LEN];

/// The code of a command that is the operator's and that a person gave.
pub const OPERATOR_ONLY: &str = "operator_only";
/// The code of a person's route to a project that lies in none of the person's homes.
pub(crate) const OUTSIDE_HOME: &str = "outside_home";
/// Where the portable gateway puts the root of a workspace without a folder. It lies under the process file system, so
/// nothing can stand at it or below.
pub const NO_FOLDER: &str = "/proc/eidnara-workspace";

/// The mounts of this process at or below `home`, by `/proc/self/mountinfo`.
fn mounts_in(home: &Path, mountinfo: &[u8]) -> Vec<PathBuf> {
    let place = |line: &[u8]| {
        let field = line.split(|byte| *byte == b' ').nth(4)?;
        // A blank, a tab, a line's end and a backslash stand there as a backslash and three octal digits.
        let (mut path, mut rest) = (Vec::new(), field);
        while let Some((first, tail)) = rest.split_first() {
            let code = tail.get(..3).filter(|_| *first == b'\\');
            let code = code.and_then(|code| std::str::from_utf8(code).ok());
            let code = code.and_then(|code| u8::from_str_radix(code, 8).ok());
            path.push(code.unwrap_or(*first));
            rest = if code.is_some() { &tail[3..] } else { tail };
        }
        Some(PathBuf::from(std::ffi::OsString::from_vec(path)))
    };
    let places = mountinfo.split(|byte| *byte == b'\n').filter_map(place);
    places.filter(|place| place.starts_with(home)).collect()
}

/// Whom the host serves, and where.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Person {
    /// The person's user id.
    pub uid: u32,
    /// The directory of the person's socket and connection file, `eidnara/run` of what the person names as data root.
    pub door: PathBuf,
    /// Where the person's projects lie. A route of the person names a project in one of them.
    pub homes: Vec<PathBuf>,
    /// The user id of the operator in place of the host's own, since a test has one user alone. Each home counts as sealed
    /// beside it, since such a test may mount nothing.
    #[cfg(feature = "test-support")]
    #[serde(skip)]
    pub operator: Option<u32>,
}

/// Who dialed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caller {
    /// The host's own user or root, and every caller of a host that serves the user that it runs as.
    Operator,
    Person,
}

/// Where a command is given. One name can mean another command at another place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    /// An operation of the control channel.
    Control,
    /// A target of `route.open`.
    Target,
    /// A method or a tool of the `context` target.
    Context,
    /// An operation of `kernel.commit`.
    Commit,
}

impl Caller {
    /// Whether the caller may give `command` at `place`. A command that the list does not name there is the operator's.
    pub fn may(self, place: Place, command: &str) -> bool {
        let listed = match place {
            Place::Control => {
                ["catalog.list", "host.projects", "host.status", "route.open"].as_slice()
            }
            Place::Target => &["context"],
            Place::Context => CONTEXT,
            Place::Commit => COMMIT,
        };
        self == Self::Operator || listed.contains(&command)
    }
}

/// Every method and tool of the `context` target that a person may give.
const CONTEXT: &[&str] = &[
    // A session.
    "agent_drops.append",
    "guidance.get",
    "session.delete",
    "session.flush",
    "session.recomp",
    "session.status",
    "session.wrapup",
    "state_sync",
    "status",
    "todo_state.set",
    "transform",
    "transform.ack",
    "transform.boundary",
    "transform.nack",
    // The agent's tools.
    "eidnara_memory",
    "eidnara_note",
    "eidnara_reduce",
    "eidnara_search",
    "note.evaluation.abandon",
    "note.evaluation.complete",
    "note.evaluation.heartbeat",
    "note.evaluation.next",
    "note.evaluation.register",
    "note.evaluation.renew",
    "note.evaluation.unregister",
    // Memory.
    "kernel.artifact.ingest.begin",
    "kernel.artifact.ingest.finish",
    "kernel.artifact.ingest.page",
    "kernel.chain",
    "kernel.commit",
    "kernel.egress.decide",
    "kernel.eligibility.batch",
    "kernel.project.show",
    "kernel.read",
    "memory.capture",
    "memory.capture.drop",
    "memory.capture.next",
    "memory.capture.status",
    "memory.capture.submit",
    "memory.review.classify.next",
    "memory.review.classify.submit",
    "retrieval.apply",
    "retrieval.confirm",
    "retrieval.prepare",
    "retrieval.query",
    "review.candidates",
    "review.list",
    "review.read",
    "review.use_outcome",
];

/// Every operation of `kernel.commit` that a person may give.
const COMMIT: &[&str] = &[
    "disposition",
    "insert_decision",
    "insert_observation",
    "refer_reference",
    "retire_decision",
    "retire_reference",
    "supersede_decision",
];

impl Person {
    /// Who the user `uid` is to this host; `None` is nobody.
    fn caller(&self, uid: u32) -> Option<Caller> {
        let own = rustix::process::geteuid().as_raw();
        #[cfg(feature = "test-support")]
        let own = self.operator.unwrap_or(own);
        if uid == own || uid == 0 {
            Some(Caller::Operator)
        } else if uid == self.uid {
            Some(Caller::Person)
        } else {
            None
        }
    }

    /// Who dialed `stream`, by the user that the kernel names for it.
    pub(crate) fn caller_of(&self, stream: &UnixStream) -> Option<Caller> {
        self.caller(stream.peer_cred().ok()?.uid())
    }

    /// Whether the person may have a route to `root`: a place in one of the homes that no link leads to and whose mount is
    /// sealed at this instant, or the root of a workspace without a folder. It asks the file system, which can take long.
    pub(crate) fn holds(&self, root: &Path) -> bool {
        #[cfg(feature = "test-support")]
        let is_sealed = |root: &Path| self.operator.is_some() || is_sealed(root);
        let in_a_home = || self.homes.iter().any(|home| root.starts_with(home));
        crate::instance::normal_components(root).is_some()
            && (root.starts_with(NO_FOLDER) || in_a_home() && is_sealed(root))
    }

    /// Refuses a person whom the kernel's name for a caller does not tell from the operator or from strangers, and a door
    /// that is none. Refuses a home that the host could write, or one whose links it would follow: a link of the person
    /// would then lead the host to a file that the host may read and the person may not, its own store first. It sees
    /// the mounts of this instant.
    pub fn check(&self) -> io::Result<()> {
        let refuse = |why: String| Err(io::Error::other(why));
        if self.caller(self.uid) != Some(Caller::Person) {
            return refuse("the person is root or the daemon's own user".to_owned());
        }
        // The kernel gives this id for each user whom the user namespace does not map.
        let overflow = std::fs::read_to_string("/proc/sys/kernel/overflowuid");
        let overflow = overflow.map_or(lease::OVERFLOW_ID, |id| {
            id.trim().parse().unwrap_or(lease::OVERFLOW_ID)
        });
        if [self.uid, crate::instance::owner_uid()].contains(&overflow) {
            return refuse(format!("the user {overflow} stands for many users"));
        }
        Door::directory(&self.door).map_err(io::Error::other)?;
        #[cfg(feature = "test-support")]
        if self.operator.is_some() {
            return Ok(());
        }
        let mounts = std::fs::read("/proc/self/mountinfo")?;
        for home in &self.homes {
            let sealed = |place: &PathBuf| home.is_absolute() && is_sealed(place);
            let mut places = vec![home.clone()];
            places.extend(mounts_in(home, &mounts));
            if let Some(open) = places.iter().find(|place| !sealed(place)) {
                let open = open.display();
                return refuse(format!("{open} is not mounted with ro and nosymfollow"));
            }
        }
        Ok(())
    }
}

/// The open door: the person's socket and the connection file beside it. Each step goes through the one directory that
/// was judged, whatever its name leads to by then.
pub(crate) struct Door {
    directory: OwnedFd,
    path: PathBuf,
    /// What this host made there. Each entry is held open, so that no later file gets its inode.
    made: Vec<(&'static str, OwnedFd)>,
    /// Keeps the door from every other host until what this one made is gone. It is a file that only the host's user can
    /// open, and it stays: a host that waited for one that is removed would hold another lock than the next.
    _lock: OwnedFd,
}

impl Door {
    /// The directory of a door, by a walk that follows no link. Nobody but the host's user may put a name in it, and
    /// nobody but that user and root its own name into the directory above it.
    fn directory(path: &Path) -> Result<OwnedFd, InstanceError> {
        let insecure = || InstanceError::Insecure {
            what: "door",
            path: path.to_path_buf(),
        };
        let absolute = path.is_absolute().then_some(path).ok_or_else(insecure)?;
        let directory =
            crate::instance::open_secure_dir_existing(absolute)?.ok_or_else(insecure)?;
        let failed = |errno: Errno| door_error("stat_door", path, errno.into());
        let found = rustix::fs::fstat(&directory).map_err(failed)?;
        let above = rustix::fs::statat(&directory, "..", AtFlags::empty()).map_err(failed)?;
        let closed = crate::instance::mode_bits(&above) & 0o022 == 0;
        let is_door = crate::instance::is_tightened_dir(&found) && closed;
        is_door.then_some(directory).ok_or_else(insecure)
    }

    /// Binds the person's socket in the directory `path`, which is another one than `private`, the host's own. Anyone may
    /// dial it, and [`Person::caller_of`] judges each that does. Where another host has the door, or where something
    /// stands at the socket's name that no host left there, all stays as it is.
    pub(crate) fn open(
        path: &Path,
        private: &OwnedFd,
    ) -> Result<(Self, UnixListener), InstanceError> {
        let directory = Self::directory(path)?;
        let failed = |op| move |errno: Errno| door_error(op, path, errno.into());
        let identity = |directory: &OwnedFd| {
            let found = rustix::fs::fstat(directory).map_err(failed("stat_door"))?;
            Ok::<_, InstanceError>(crate::instance::stat_identity(&found))
        };
        if identity(&directory)? == identity(private)? {
            return Err(InstanceError::Insecure {
                what: "door in the daemon's own directory",
                path: path.to_path_buf(),
            });
        }
        let flags = OFlags::CREATE | OFlags::RDWR | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let lock = rustix::fs::openat(&directory, "door.lock", flags, Mode::from_raw_mode(0o600))
            .map_err(failed("open_lock"))?;
        let exclusive = FlockOperation::NonBlockingLockExclusive;
        if !crate::instance::flock_nonblocking(&lock, path, "lock_door", exclusive)? {
            let taken = io::Error::other("another daemon has this door");
            return Err(door_error("lock_door", path, taken));
        }
        let through = PathBuf::from(format!("/proc/self/fd/{}", directory.as_raw_fd()));
        crate::instance::sweep_stale_temps(&directory, &through);
        let listener = crate::setup_socket::bind_owner_only(&through.join(SETUP_SOCKET_NAME))
            .map_err(|source| door_error("bind_door", path, source))?;
        let mut door = Self {
            directory,
            path: path.to_path_buf(),
            made: Vec::new(),
            _lock: lock,
        };
        door.hold(SETUP_SOCKET_NAME)?;
        let everyone = Mode::from_raw_mode(0o666);
        rustix::fs::chmodat(
            &door.directory,
            SETUP_SOCKET_NAME,
            everyone,
            AtFlags::empty(),
        )
        .map_err(failed("chmod_socket"))?;
        Ok((door, listener))
    }

    /// The name of the socket for the clients.
    pub(crate) fn socket(&self) -> PathBuf {
        self.path.join(SETUP_SOCKET_NAME)
    }

    /// Writes the connection file whole, for everyone to read.
    pub(crate) fn publish(&mut self, json: &[u8]) -> Result<(), InstanceError> {
        let (directory, path) = (&self.directory, &self.path);
        crate::instance::write_atomic(directory, path, CONNECTION_FILE_NAME, json, 0o644)?;
        self.hold(CONNECTION_FILE_NAME)
    }

    /// Takes the entry `name` for one that this host just made.
    fn hold(&mut self, name: &'static str) -> Result<(), InstanceError> {
        let flags = OFlags::PATH | OFlags::NOFOLLOW | OFlags::CLOEXEC;
        let made = rustix::fs::openat(&self.directory, name, flags, Mode::empty());
        let made = made.map_err(|errno| door_error("open_made", &self.path, errno.into()))?;
        self.made.push((name, made));
        Ok(())
    }
}

fn door_error(op: &'static str, path: &Path, source: io::Error) -> InstanceError {
    InstanceError::Io {
        op,
        path: path.to_path_buf(),
        source,
    }
}

impl Drop for Door {
    /// Removes what this host made and nobody replaced, the file ahead of the socket that it names.
    fn drop(&mut self) {
        let identity = |found: rustix::io::Result<rustix::fs::Stat>| {
            found
                .ok()
                .map(|found| crate::instance::stat_identity(&found))
        };
        for (name, made) in self.made.iter().rev() {
            let stands = rustix::fs::statat(&self.directory, *name, AtFlags::SYMLINK_NOFOLLOW);
            let made = identity(rustix::fs::fstat(made));
            if made.is_some() && identity(stands) == made {
                let _ = rustix::fs::unlinkat(&self.directory, *name, AtFlags::empty());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lines are those of a kernel, with a home of two words.
    #[test]
    fn the_mounts_at_and_below_a_home_are_found_by_their_places() {
        let table = b"22 1 8:1 / / rw,relatime - ext4 /dev/root rw\n\
            40 22 8:1 /home/ann\\040b /home/ann\\040b ro,nosymfollow - ext4 /dev/root rw\n\
            41 40 0:50 / /home/ann\\040b/p\\134q\\011 rw,relatime - tmpfs none rw\n\
            42 22 0:51 / /home/ann\\040bc rw,relatime - tmpfs none rw\n\n";
        let found = mounts_in(Path::new("/home/ann b"), table);
        assert_eq!(
            found,
            [Path::new("/home/ann b"), Path::new("/home/ann b/p\\q\t")]
        );
    }
}
