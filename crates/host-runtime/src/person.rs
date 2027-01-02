//! The one person whom a host under a user of its own serves, beside the operator.
//!
//! Such a host has no key. The kernel names the user of whoever dials one of its sockets, and that user is the operator,
//! the person, or nobody.

use std::fs::Permissions;
use std::io;
use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use tokio::net::{UnixListener, UnixStream};

use crate::connection_file::KEY_LEN;
use crate::instance::{CONNECTION_FILE_NAME, SETUP_SOCKET_NAME};

/// What a host without a key publishes in its place. It proves nothing, and no socket of the host goes by it.
pub const NO_KEY: [u8; KEY_LEN] = [0; KEY_LEN];

/// The code of a command that is the operator's and that a person gave.
pub const OPERATOR_ONLY: &str = "operator_only";
/// The code of a person's route to a project that lies in none of the person's homes.
pub(crate) const OUTSIDE_HOME: &str = "outside_home";
/// Whether statfs(2) names a mount `ST_RDONLY` and `ST_NOSYMFOLLOW`.
fn is_sealed(flags: u64) -> bool {
    const BOTH: u64 = 0x1 | 0x2000;
    flags & BOTH == BOTH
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
    /// The user id of the operator in place of the host's own, since a test has one user alone.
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

impl Caller {
    /// Whether the caller may give `command`. A command that the list does not name is the operator's.
    pub fn may(self, command: &str) -> bool {
        self == Self::Operator || PERSON_MAY.contains(&command)
    }
}

/// Every command that a person may give: an operation of the control channel, a target of `route.open`, a method or a
/// tool of the `context` target, and an operation of `kernel.commit`.
const PERSON_MAY: &[&str] = &[
    // The control channel.
    "catalog.list",
    "host.projects",
    "host.status",
    "route.open",
    "context",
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
    // The operations of `kernel.commit`.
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
        #[cfg(feature = "test-support")]
        let operator = self.operator;
        #[cfg(not(feature = "test-support"))]
        let operator = None;
        let own = operator.unwrap_or_else(|| rustix::process::geteuid().as_raw());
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

    /// Whether `root` lies in one of the person's homes. The words of the path tell it: no link of a home is followed
    /// ([`Self::check`]), so such a path leads nowhere else, also where the person changes it later.
    pub(crate) fn holds(&self, root: &Path) -> bool {
        crate::instance::normal_components(root).is_some()
            && self.homes.iter().any(|home| root.starts_with(home))
    }

    /// Refuses a person who is the operator. Refuses a home that the host could write, or one whose links it would follow:
    /// a link of the person would then lead the host to a file that the host may read and the person may not, its own
    /// store first.
    pub fn check(&self) -> io::Result<()> {
        if self.caller(self.uid) != Some(Caller::Person) {
            return Err(io::Error::other(
                "the person is root or the daemon's own user",
            ));
        }
        let sealed = |home: &PathBuf| {
            let flags = rustix::fs::statfs(home).map_or(0, |found| found.f_flags as u64);
            home.is_absolute() && is_sealed(flags)
        };
        if let Some(open) = self.homes.iter().find(|home| !sealed(home)) {
            let what = format!("{} is not mounted with ro and nosymfollow", open.display());
            return Err(io::Error::other(what));
        }
        Ok(())
    }
}

/// The open door: the person's socket and the connection file beside it. Both end with it.
pub(crate) struct Door {
    pub(crate) socket: PathBuf,
    file: PathBuf,
}

impl Door {
    /// Binds the person's socket in `dir`, where nobody but the host may put a name. Anyone may dial it, and
    /// [`Person::caller_of`] judges each that does.
    pub(crate) fn open(dir: &Path) -> io::Result<(Self, UnixListener)> {
        let found = dir.symlink_metadata()?;
        let own = found.is_dir() && found.uid() == rustix::process::geteuid().as_raw();
        if !own || found.mode() & 0o022 != 0 {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        let door = Self {
            socket: dir.join(SETUP_SOCKET_NAME),
            file: dir.join(CONNECTION_FILE_NAME),
        };
        let listener = crate::setup_socket::bind_owner_only(&door.socket)?;
        std::fs::set_permissions(&door.socket, Permissions::from_mode(0o666))?;
        Ok((door, listener))
    }

    /// Writes the connection file whole, for everyone to read.
    pub(crate) fn publish(&self, json: &[u8]) -> io::Result<()> {
        let part = self.file.with_extension("part");
        std::fs::write(&part, json)?;
        std::fs::set_permissions(&part, Permissions::from_mode(0o644))?;
        std::fs::rename(&part, &self.file)
    }
}

impl Drop for Door {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.file);
        let _ = std::fs::remove_file(&self.socket);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_sealed_mount_is_read_only_and_follows_no_link() {
        // As /proc/self/mountinfo gives them: `rw`, `ro`, `rw,nosymfollow`, and `ro,nosuid,nodev,nosymfollow`.
        for (flags, sealed) in [(0, false), (0x1, false), (0x2000, false), (0x2007, true)] {
            assert_eq!(super::is_sealed(flags), sealed, "{flags:#x}");
        }
    }
}
