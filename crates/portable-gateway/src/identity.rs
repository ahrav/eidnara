//! The workspace's root and the internal session, derived from Bind's request alone.

use std::path::{Component, Path, PathBuf};

use portable_contract::{BindRequest, MAX_DIRECTORY_BYTES, NAME_BYTES, Refusal};
use sha2::{Digest, Sha256};

use crate::GatewayConfig;

/// The directory under which every unmapped workspace's root lies; its presence refuses an unmapped Bind. It lies
/// under the process file system, which holds only the names the kernel gives it, so on Linux no one can make it.
pub const RESERVED_PATH: &str = "/proc/eidnara-workspace";

/// The domain tag of the unmapped root's digest.
const WORKSPACE_TAG: &[u8] = b"eidnara.portable.workspace.v1";

/// The domain tag of the internal session's digest.
const SESSION_TAG: &[u8] = b"eidnara.portable.session.v1";

/// The root of a workspace no statement maps: [`RESERVED_PATH`], `/./` and the lower-case SHA-256 of the bytes
/// `eidnara.portable.workspace.v1`, one zero byte and the workspace id.
///
/// No directory can stand at this root where `/proc` is the process file system, and the `.` component is kept
/// in the bytes the daemon hashes while a resolved path never holds one, so no directory and no plugin produces
/// this root. `Path` equality skips `.` components, so compare this root by its bytes.
pub fn unmapped_root(workspace: &str) -> PathBuf {
    let mut digest = Sha256::new();
    digest.update(WORKSPACE_TAG);
    digest.update([0]);
    digest.update(workspace.as_bytes());
    PathBuf::from(format!("{RESERVED_PATH}/./{:x}", digest.finalize()))
}

/// The session the gateway binds with the daemon: `gw-` and the lower-case SHA-256 of the bytes
/// `eidnara.portable.session.v1` followed by the workspace id, the principal and the host session, each preceded
/// by its length as eight big-endian bytes. The lengths keep `("ab", "c")` apart from `("a", "bc")`.
pub fn internal_session(workspace: &str, principal: &str, host_session: &str) -> String {
    format!(
        "gw-{}",
        tagged_digest(SESSION_TAG, &[workspace, principal, host_session])
    )
}

/// The lower-case SHA-256 of `tag` followed by each part, preceded by its length as eight big-endian bytes.
pub(crate) fn tagged_digest(tag: &[u8], parts: &[&str]) -> String {
    let mut digest = Sha256::new();
    digest.update(tag);
    for part in parts {
        digest.update((part.len() as u64).to_be_bytes());
        digest.update(part.as_bytes());
    }
    format!("{:x}", digest.finalize())
}

/// A handle: 256 bits from the operating system's random source, as 64 lower-case hexadecimal characters. It
/// depends on no input of Bind.
pub(crate) fn new_handle() -> String {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).expect("the operating system's random source serves 32 bytes");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// What a Bind request states about its workspace's identity.
pub(crate) enum Identity<'a> {
    /// The workspace is the existing project at this directory.
    Mapped(&'a Path),
    /// The workspace has an identity of its own; a `directory` without the statement plays no part in it.
    Unmapped(&'a str),
}

impl<'a> Identity<'a> {
    /// Reads the statement. A workspace, principal or host session outside its bounds is malformed, and so is a
    /// statement without `directory`, or with a directory that is not absolute, holds a NUL or passes its bound: the
    /// contract crate's decoding refuses each, and a request built in code is held to the same rules, so an identity
    /// no decoded Bind reaches is never derived, and a relative directory never resolves against the process's
    /// working directory. A statement of `false` is none.
    pub(crate) fn of(request: &'a BindRequest) -> Result<Self, Refusal> {
        let (fewest, most) = NAME_BYTES;
        let names = [
            &request.workspace,
            &request.principal,
            &request.host_session,
        ];
        if !names
            .iter()
            .all(|name| (fewest..=most).contains(&name.len()))
        {
            return Err(Refusal::MalformedRequest);
        }
        match (request.existing_project, request.directory.as_deref()) {
            (false, _) => Ok(Self::Unmapped(&request.workspace)),
            (true, Some(directory))
                if directory.starts_with('/')
                    && !directory.contains('\0')
                    && directory.len() <= MAX_DIRECTORY_BYTES =>
            {
                Ok(Self::Mapped(Path::new(directory)))
            }
            _ => Err(Refusal::MalformedRequest),
        }
    }

    /// Refuses an unmapped identity while anything stands at the configured probe.
    pub(crate) fn check_reserved(&self, config: &GatewayConfig) -> Result<(), Refusal> {
        match self {
            Self::Unmapped(_) if reserved_path_present(config.reserved_probe()) => {
                Err(Refusal::ReservedPathPresent)
            }
            _ => Ok(()),
        }
    }

    /// The root the daemon's route is opened with, or the refusal that applies.
    pub(crate) fn project_root(&self, config: &GatewayConfig) -> Result<PathBuf, Refusal> {
        self.check_reserved(config)?;
        match *self {
            Self::Mapped(directory) => {
                mapped_root(directory, config.home()).ok_or(Refusal::DirectoryUnresolved)
            }
            Self::Unmapped(workspace) => Ok(unmapped_root(workspace)),
        }
    }
}

/// The project root a plugin started in `directory` binds, or `None` where the gateway binds none: the directory
/// does not resolve to a directory whose real path is UTF-8, as the daemon's routes take it, or its real path or
/// its root is the home directory's real path.
///
/// The search starts at the real path and takes the first directory that holds an entry named `.git` that
/// exists through links, as the plugins' `existsSync` tests it: a link named `.git` whose target is absent is no
/// entry, and the search goes on above it.
fn mapped_root(directory: &Path, home: Option<&Path>) -> Option<PathBuf> {
    // `mapped_root` treats `..` lexically, so `link/..` names the link's parent.
    let mut lexical = PathBuf::new();
    for component in directory.components() {
        match component {
            Component::ParentDir => {
                lexical.pop();
            }
            Component::CurDir => {}
            other => lexical.push(other),
        }
    }
    let real = std::fs::canonicalize(&lexical).ok()?;
    if !real.is_dir() || real.to_str().is_none() {
        return None;
    }
    let root = real
        .ancestors()
        .find(|candidate| candidate.join(".git").exists())
        .unwrap_or(&real)
        .to_path_buf();
    let home = home.and_then(|home| std::fs::canonicalize(home).ok());
    if home.is_some_and(|home| home == real || home == root) {
        return None;
    }
    Some(root)
}

/// Whether anything stands at `probe`, a link whose target is absent among it. A probe that fails for another
/// reason than absence counts as present, so an unreadable parent refuses the Bind rather than admitting it.
fn reserved_path_present(probe: &Path) -> bool {
    !matches!(std::fs::symlink_metadata(probe), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
}
