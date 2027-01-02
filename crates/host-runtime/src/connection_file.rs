//!
//! Reads remain anchored to open directory and file descriptors.
//! Traversal never follows links.
//! Reads reject canonical-name replacement.
//! Connection key bytes never appear in formatting or errors.

use std::{
    error::Error,
    ffi::OsString,
    fmt, io,
    path::{Path, PathBuf},
};

use rustix::{
    fd::OwnedFd,
    fs::{Mode, OFlags, openat},
};
use serde::{Deserialize, Serialize};
use shm_transport::setup_auth::DAEMON_VER_PREFIX;

use crate::instance::{
    S_IFDIR, S_IFMT, S_IFREG, is_safe_component, mode_bits, owner_uid, read_all_fd,
};
use crate::store_fs::same_snapshot;

pub const MIN_KEY_LEN: usize = 32;
pub const KEY_LEN: usize = 32;
pub const DAEMON_ID_LEN: usize = 16;
pub const MAX_CONNECTION_FILE_LEN: usize = 65_536;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectionInfo {
    pub setup_socket: String,
    pub key: Vec<u8>,
    pub daemon_id: [u8; DAEMON_ID_LEN],
    pub pid: u32,
    pub daemon_ver: String,
    /// The host's wire word (protocol §1); `None` where the file names none, or one of another form, which rejects no file.
    /// A file that repeats the member is rejected, as for every other member.
    #[serde(
        default,
        deserialize_with = "crate::wire_digest::published",
        skip_serializing_if = "Option::is_none"
    )]
    pub wire_digest: Option<String>,
}

impl fmt::Debug for ConnectionInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ConnectionInfo")
            .field("setup_socket", &self.setup_socket)
            .field("key", &format_args!("<{} bytes redacted>", self.key.len()))
            .field("daemon_id", &self.daemon_id)
            .field("pid", &self.pid)
            .field("daemon_ver", &self.daemon_ver)
            .field("wire_digest", &self.wire_digest)
            .finish()
    }
}

impl ConnectionInfo {
    pub fn validate(&self) -> Result<(), ConnectionFileError> {
        if self.setup_socket.is_empty() || !Path::new(&self.setup_socket).is_absolute() {
            return Err(ConnectionFileError::Invalid("invalid setup socket path"));
        }
        if self.key.len() != KEY_LEN {
            return Err(ConnectionFileError::InvalidKeyLength {
                len: self.key.len(),
                expected: KEY_LEN,
            });
        }
        if self.daemon_ver.is_empty() {
            return Err(ConnectionFileError::Invalid("empty daemon version"));
        }
        // The client later authenticates whatever version the file names, so a file that
        // escapes the published prefix must be refused here rather than trusted downstream.
        if !self.daemon_ver.starts_with(DAEMON_VER_PREFIX) {
            return Err(ConnectionFileError::Invalid(
                "daemon version lacks the published prefix",
            ));
        }
        // The client requires the authenticated version to equal this value, and the server
        // cannot send a `ServerProof` above `MAX_AUTH_MESSAGE_LEN`, so such a file can never
        // complete a handshake.
        if crate::auth::server_proof_message_bytes(&self.daemon_ver)
            > crate::auth::MAX_AUTH_MESSAGE_LEN as usize
        {
            return Err(ConnectionFileError::Invalid(
                "daemon version cannot fit the authentication frame",
            ));
        }
        Ok(())
    }
}

#[derive(Debug)]
pub enum ConnectionFileError {
    InvalidPath {
        path: PathBuf,
    },
    Io {
        op: &'static str,
        path: PathBuf,
        source: io::Error,
    },
    Insecure {
        path: PathBuf,
    },
    TooLarge {
        path: PathBuf,
        max: usize,
    },
    Replaced {
        path: PathBuf,
    },
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
    Invalid(&'static str),
    InvalidKeyLength {
        len: usize,
        expected: usize,
    },
}

impl fmt::Display for ConnectionFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPath { path } => {
                write!(f, "invalid connection file path {}", path.display())
            }
            Self::Io { op, path, source } => {
                write!(
                    f,
                    "connection file {op} failed for {}: {source}",
                    path.display()
                )
            }
            Self::Insecure { path } => write!(
                f,
                "refusing insecure connection file at {}: wrong type, owner, mode, or link count",
                path.display()
            ),
            Self::TooLarge { path, max } => write!(
                f,
                "connection file {} exceeds {max} byte limit",
                path.display()
            ),
            Self::Replaced { path } => {
                write!(
                    f,
                    "connection file {} changed while reading",
                    path.display()
                )
            }
            Self::Json { path, source } => write!(
                f,
                "connection file JSON read failed for {}: {source}",
                path.display()
            ),
            Self::Invalid(reason) => write!(f, "invalid connection file: {reason}"),
            Self::InvalidKeyLength { len, expected } => write!(
                f,
                "connection file key is {len} bytes; expected exactly {expected}"
            ),
        }
    }
}

impl Error for ConnectionFileError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Json { source, .. } => Some(source),
            _ => None,
        }
    }
}

pub fn read_for_client(path: impl AsRef<Path>) -> Result<ConnectionInfo, ConnectionFileError> {
    read_with_host(path.as_ref()).map(|(info, _)| info)
}

/// The connection file at `path`, and the user whom it is of. The host that wrote it runs as that user.
pub(crate) fn read_with_host(path: &Path) -> Result<(ConnectionInfo, u32), ConnectionFileError> {
    let (parent, name, holder) = open_parent(path)?;
    let fd = open_file(&parent, &name, path)?;
    let before = checked_stat(&fd, path, holder)?;
    if before.st_size < 0 || before.st_size as u64 > MAX_CONNECTION_FILE_LEN as u64 {
        return Err(ConnectionFileError::TooLarge {
            path: path.to_path_buf(),
            max: MAX_CONNECTION_FILE_LEN,
        });
    }
    let bytes = read_all_fd(&fd, MAX_CONNECTION_FILE_LEN).map_err(|source| {
        if source.kind() == io::ErrorKind::InvalidData {
            ConnectionFileError::TooLarge {
                path: path.to_path_buf(),
                max: MAX_CONNECTION_FILE_LEN,
            }
        } else {
            io_error("read", path, source)
        }
    })?;
    let after = rustix::fs::fstat(&fd)
        .map_err(|source| io_error("fstat_after_read", path, source.into()))?;
    let current = open_file(&parent, &name, path)?;
    let current = checked_stat(&current, path, holder)?;
    if !same_snapshot(&before, &after) || !same_snapshot(&before, &current) {
        return Err(ConnectionFileError::Replaced {
            path: path.to_path_buf(),
        });
    }

    let info = serde_json::from_slice::<ConnectionInfo>(&bytes).map_err(|source| {
        ConnectionFileError::Json {
            path: path.to_path_buf(),
            source,
        }
    })?;
    info.validate()?;
    // Everyone can read the file of a door, so a key in it would be no secret.
    if holder.door && info.key != crate::person::NO_KEY {
        return Err(ConnectionFileError::Insecure {
            path: path.to_path_buf(),
        });
    }
    Ok((info, holder.uid))
}

/// Whose directory holds the connection file: this user's own, closed to everybody else, or the `door` of a host under
/// another user ([`crate::person`]), which nobody else changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Holder {
    uid: u32,
    door: bool,
}

impl Holder {
    /// Whom `stat`, of a directory below one of the mode `above`, holds a connection file for, as the user `own` reads
    /// it. A name can be made in a sticky directory that others can write, so below such a one a directory shows
    /// nothing but that somebody made it. The overflow id stands for every user whom the user namespace does not map.
    fn of(stat: &rustix::fs::Stat, above: u32, own: u32) -> Option<Self> {
        let (uid, mode) = (stat.st_uid, mode_bits(stat));
        let door = uid != own;
        let closed = if door {
            (mode | above) & 0o022 == 0 && uid != lease::OVERFLOW_ID
        } else {
            mode & 0o077 == 0
        };
        (mode & S_IFMT == S_IFDIR && closed).then_some(Self { uid, door })
    }

    /// Whether `stat` is a regular file of the holder's with this one name, which nobody else can write. Nobody else can
    /// read one outside a door.
    fn holds(self, stat: &rustix::fs::Stat) -> bool {
        let others = if self.door { 0o022 } else { 0o077 };
        mode_bits(stat) & (S_IFMT | others) == S_IFREG
            && stat.st_uid == self.uid
            && stat.st_nlink == 1
    }
}

/// Walks to the directory of `path` from the root of the file system, also where `path` is relative.
fn open_parent(path: &Path) -> Result<(OwnedFd, OsString, Holder), ConnectionFileError> {
    let name = path
        .file_name()
        .filter(|name| !name.is_empty())
        .ok_or_else(|| ConnectionFileError::InvalidPath {
            path: path.to_path_buf(),
        })?
        .to_os_string();
    let insecure = || ConnectionFileError::Insecure {
        path: path.to_path_buf(),
    };
    let whole =
        std::path::absolute(path).map_err(|source| io_error("absolute_path", path, source))?;
    let components = whole
        .parent()
        .and_then(crate::instance::normal_components)
        .ok_or_else(|| ConnectionFileError::InvalidPath {
            path: path.to_path_buf(),
        })?;
    let mut current = crate::instance::open_safe_anchor(&whole)
        .map_err(|source| io_error("open_anchor", path, source.into()))?
        .ok_or_else(insecure)?;
    let mut walked = PathBuf::from("/");
    let fstat = |fd: &OwnedFd| {
        rustix::fs::fstat(fd).map_err(|source| io_error("fstat_parent", path, source.into()))
    };
    let mut above = 0;
    for component in components {
        let stat = fstat(&current)?;
        if !is_safe_component(&current, &stat, &walked) {
            return Err(insecure());
        }
        above = mode_bits(&stat);
        walked.push(component);
        current = openat(
            &current,
            component,
            crate::instance::HARDENED_DIR_FLAGS,
            Mode::empty(),
        )
        .map_err(|source| io_error("open_parent", path, source.into()))?;
    }
    let holder = Holder::of(&fstat(&current)?, above, owner_uid()).ok_or_else(insecure)?;
    Ok((current, name, holder))
}

fn open_file(
    parent: &OwnedFd,
    name: &OsString,
    path: &Path,
) -> Result<OwnedFd, ConnectionFileError> {
    // Opening a FIFO for reading blocks until a writer appears.
    // `checked_stat` cannot reject a FIFO until `open` returns.
    openat(
        parent,
        name,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::CLOEXEC | OFlags::NONBLOCK,
        Mode::empty(),
    )
    .map_err(|source| io_error("open", path, source.into()))
}

fn checked_stat(
    fd: &OwnedFd,
    path: &Path,
    holder: Holder,
) -> Result<rustix::fs::Stat, ConnectionFileError> {
    let stat = rustix::fs::fstat(fd).map_err(|source| io_error("fstat", path, source.into()))?;
    if !holder.holds(&stat) {
        return Err(ConnectionFileError::Insecure {
            path: path.to_path_buf(),
        });
    }
    Ok(stat)
}

fn io_error(op: &'static str, path: &Path, source: io::Error) -> ConnectionFileError {
    ConnectionFileError::Io {
        op,
        path: path.to_path_buf(),
        source,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `mode_bits` widens `st_mode` to match this crate's `u32` mode constants on Darwin and Linux.
    #[test]
    fn mode_arithmetic_goes_through_the_portable_accessor() {
        for source in [
            include_str!("connection_file.rs"),
            include_str!("instance.rs"),
        ] {
            let production = source
                .split("#[cfg(test)]\nmod tests {")
                .next()
                .expect("production source");
            for (number, line) in production.lines().enumerate() {
                let code = line.split("//").next().unwrap_or("");
                if code.contains("u32::from(stat.st_mode)") || code.trim() == "stat.st_mode" {
                    continue;
                }
                assert!(
                    !code.contains(".st_mode"),
                    "line {} reads st_mode directly instead of mode_bits(): {}",
                    number + 1,
                    line.trim()
                );
            }
        }
    }

    fn info() -> ConnectionInfo {
        ConnectionInfo {
            setup_socket: "/tmp/eidnara-host.sock".to_owned(),
            key: vec![7; KEY_LEN],
            daemon_id: [8; DAEMON_ID_LEN],
            pid: 9,
            daemon_ver: format!("{DAEMON_VER_PREFIX}test"),
            wire_digest: None,
        }
    }

    /// A publication carrying fields outside the shape still decodes; a stale daemon's file is
    /// then refused by its proofs, never by a field check.
    #[test]
    fn extra_publication_fields_are_ignored() {
        let mut value = serde_json::to_value(info()).unwrap();
        value["schema"] = 2.into();
        value["former_field"] = 4.into();
        let decoded: ConnectionInfo = serde_json::from_value(value).unwrap();
        assert!(decoded == info());
        assert!(decoded.validate().is_ok());
    }

    /// The ids of the account that runs the test decide which answer is right for a directory above a connection file, wherever the file lies. A directory with the name of one that the product makes is refused under every account.
    #[test]
    fn a_group_writable_directory_above_is_walked_through_in_a_private_group_alone() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};

        let outer = tempfile::tempdir().expect("outer");
        let root = outer.path().join("share");
        let set_mode = |path: &Path, mode| {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).expect("a mode");
        };
        let write = |directory: &Path| {
            std::fs::create_dir_all(directory).expect("directories");
            set_mode(directory, 0o700);
            let file = directory.join(crate::CONNECTION_FILE_NAME);
            std::fs::write(&file, serde_json::to_vec(&info()).expect("serialize")).expect("write");
            set_mode(&file, 0o600);
            file
        };
        let made = root.join(crate::MANAGED_DIR_NAME);
        let published = write(&made.join(crate::RUNTIME_DIR_NAME));
        let elsewhere = write(&root.join("elsewhere"));
        // A second such name further down makes the first one no milder.
        let nested = made.join("other").join(crate::MANAGED_DIR_NAME);
        let below = write(&nested.join(crate::RUNTIME_DIR_NAME));
        for directory in [made.join("other"), nested] {
            set_mode(&directory, 0o700);
        }
        set_mode(&made, 0o700);

        set_mode(&root, 0o775);
        let uid = rustix::process::geteuid().as_raw();
        let gid = rustix::process::getegid().as_raw();
        let group = std::fs::metadata(&root).expect("stat").gid();
        let private_group = ![0, 65_534].contains(&uid) && uid == gid && uid == group;
        for file in [&published, &elsewhere] {
            assert_eq!(
                read_for_client(file).is_ok(),
                private_group,
                "{file:?}: uid {uid}, gid {gid}, group {group}"
            );
        }
        set_mode(&root, 0o777);
        assert!(read_for_client(&elsewhere).is_err());

        set_mode(&root, 0o700);
        assert!(read_for_client(&elsewhere).is_ok());
        for file in [&published, &below] {
            assert!(read_for_client(file).is_ok(), "{file:?}");
        }
        set_mode(&made, 0o775);
        for file in [&published, &below] {
            assert!(read_for_client(file).is_err(), "{file:?}");
        }
        set_mode(&made, 0o700);
        set_mode(&root.join("elsewhere"), 0o770);
        assert!(
            read_for_client(&elsewhere).is_err(),
            "the file's own directory"
        );
    }

    #[test]
    fn daemon_version_must_carry_the_published_prefix() {
        assert!(info().validate().is_ok());
        for daemon_ver in ["", "test", "v1", "eidnara-host", "Eidnara-host/1"] {
            let mut candidate = info();
            candidate.daemon_ver = daemon_ver.to_owned();
            assert!(
                matches!(candidate.validate(), Err(ConnectionFileError::Invalid(_))),
                "daemon_ver {daemon_ver:?} must fail validation"
            );
        }
    }

    #[test]
    fn daemon_version_must_fit_the_authentication_frame() {
        let versioned = |len: usize| format!("{DAEMON_VER_PREFIX}{}", "v".repeat(len));
        let cap = crate::auth::MAX_AUTH_MESSAGE_LEN as usize;
        let first_rejected = (0..=cap)
            .find(|&len| crate::auth::server_proof_message_bytes(&versioned(len)) > cap)
            .expect("some prefixed version exceeds the auth frame");

        let mut fits = info();
        fits.daemon_ver = versioned(first_rejected - 1);
        assert!(fits.validate().is_ok());

        let mut oversized = info();
        oversized.daemon_ver = versioned(first_rejected);
        assert!(
            serde_json::to_vec_pretty(&oversized)
                .expect("serialize")
                .len()
                < MAX_CONNECTION_FILE_LEN,
            "the file itself is under the file cap, so only the auth bound can reject it"
        );
        assert!(matches!(
            oversized.validate(),
            Err(ConnectionFileError::Invalid(_))
        ));
    }

    /// Each rule of a door alone, by the stat of a real directory and a real file with one thing changed. The reader is
    /// another user than the one who owns both.
    #[test]
    fn a_door_is_taken_by_every_rule_and_by_none_less() {
        let directory = tempfile::tempdir().expect("a directory");
        let file = directory.path().join("connection.json");
        std::fs::write(&file, "{}").expect("write");
        let (directory, file) = [directory.path(), &file]
            .map(|path| rustix::fs::stat(path).expect("stat"))
            .into();
        let (daemon, reader) = (directory.st_uid, directory.st_uid.wrapping_add(1));
        let with = |stat: rustix::fs::Stat, mode: u32, uid: u32| {
            let mut stat = stat;
            stat.st_mode = (stat.st_mode & S_IFMT) | mode;
            stat.st_uid = uid;
            stat
        };
        let of = |mode, uid, above| Holder::of(&with(directory, mode, uid), above, reader);
        let door = Holder {
            uid: daemon,
            door: true,
        };
        assert_eq!(of(0o755, daemon, 0o755), Some(door));
        for (mode, uid, above) in [
            (0o775, daemon, 0o755),
            (0o757, daemon, 0o755),
            (0o755, daemon, 0o775),
            // As `/tmp` is: nobody else can rename the door, and anybody can have made it.
            (0o755, daemon, 0o1777),
            (0o755, lease::OVERFLOW_ID, 0o755),
        ] {
            assert_eq!(of(mode, uid, above), None, "{mode:o} {uid} {above:o}");
        }
        assert_eq!(Holder::of(&with(file, 0o755, daemon), 0o755, reader), None);
        // The reader's own directory has to be closed, and may lie in a sticky one.
        let own = Holder {
            uid: reader,
            door: false,
        };
        assert_eq!(of(0o700, reader, 0o1777), Some(own));
        assert_eq!(of(0o755, reader, 0o755), None);

        let holds = |holder: Holder, mode, uid| holder.holds(&with(file, mode, uid));
        assert!(holds(door, 0o644, daemon) && holds(own, 0o600, reader));
        for (holder, mode, uid) in [
            (door, 0o664, daemon),
            (door, 0o646, daemon),
            (door, 0o644, daemon.wrapping_add(2)),
            (own, 0o644, reader),
            (own, 0o600, daemon),
        ] {
            assert!(!holds(holder, mode, uid), "{holder:?} {mode:o} {uid}");
        }
        let mut linked = with(file, 0o644, daemon);
        linked.st_nlink = 2;
        assert!(!door.holds(&linked) && !door.holds(&with(directory, 0o644, daemon)));
    }

    /// A FIFO at the configured path must be rejected rather than waited on.
    /// `NONBLOCK` lets metadata validation reject a FIFO before `open` blocks.
    ///
    /// `open_parent` rejects a default-mode temp directory before `open_file` runs.
    /// `open_parent` rejects a group- or world-writable leaf parent.
    #[test]
    fn a_fifo_is_rejected_rather_than_blocking_the_open() {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!("fifo-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("scratch dir");
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700))
            .expect("owner-only scratch dir");
        let path = dir.join("connection.json");
        let _ = std::fs::remove_file(&path);
        let made = std::process::Command::new("mkfifo")
            .arg(&path)
            .status()
            .expect("mkfifo is a POSIX utility present on every supported platform");
        assert!(made.success(), "mkfifo failed: {made:?}");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))
            .expect("owner-only fifo");

        // Parent validation must succeed on its own before the FIFO is probed. Both the parent
        // and the file checks report `Insecure`, so otherwise `read_for_client` could reject an
        // insecure parent before it ever checks that `path` is a FIFO.
        let (_parent, name, _holder) =
            open_parent(&path).expect("owner-only scratch dir passes validation");
        assert_eq!(name, "connection.json");

        // No writer is ever opened, so a blocking open can never complete.
        // A worker thread lets the test fail on a blocking FIFO open without wedging the suite.
        let (tx, rx) = std::sync::mpsc::channel();
        let probe = path.clone();
        std::thread::spawn(move || {
            let _ = tx.send(read_for_client(&probe));
        });
        let outcome = rx.recv_timeout(std::time::Duration::from_secs(5));

        let _ = std::fs::remove_file(&path);
        let _ = std::fs::remove_dir(&dir);

        let outcome = outcome.expect("the open must not block on a writer that never arrives");
        let error = outcome.expect_err("a FIFO is not a connection file");
        match error {
            ConnectionFileError::Insecure { path: rejected } => assert_eq!(rejected, path),
            other => panic!("expected an insecure-type rejection of the FIFO, got {other:?}"),
        }
    }

    #[test]
    fn debug_redacts_key() {
        let rendered = format!("{:?}", info());
        assert!(rendered.contains("redacted"));
        assert!(!rendered.contains("7, 7"));
    }
}
