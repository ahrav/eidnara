//! The workspace's root, the internal session and the handle. The session and an unmapped root derive from Bind's
//! request alone, or from an entry of a `reach` beside Bind's principal and host session; a mapped root
//! also reads the file system and the home directory, and the handle comes from the operating system's random source.

use std::os::unix::ffi::OsStrExt as _;
use std::path::{Component, Path, PathBuf};

use portable_contract::{BindRequest, Malformed, ReachSource, Refusal, Request, decode_request};
use sha2::{Digest, Sha256};

use crate::GatewayConfig;

/// The directory under which every unmapped workspace's root lies; its presence refuses an unmapped Bind, or a `reach`
/// with an unmapped entry. It lies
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

/// The scope id under which the daemon keeps the rows that every principal of the project at `root` reads: `project:` and
/// the lower-case SHA-256 of the root's bytes. A row that one principal alone reads stands under another.
pub(crate) fn shared_scope(root: &Path) -> String {
    let digest = Sha256::digest(root.as_os_str().as_bytes());
    format!("project:{digest:x}")
}

/// Whether `workspace` is spelled as `shared_scope` names a project. `eidnara projects` prints a project whose path
/// the store does not keep under that name, and an operator's command takes it for no id of a workspace.
pub fn is_listed_name(workspace: &str) -> bool {
    crate::memory_file::is_term(workspace, "project:")
}

/// The term by which the daemon's stores and an export's file name `principal` (`docs/host-wire-protocol.md`, Section 7.2).
pub(crate) fn principal_term(principal: &str) -> String {
    let digest = tagged_digest(b"eidnara.principal.v1", &[principal]);
    format!("principal:{digest}")
}

/// A handle: 256 bits from the operating system's random source, as 64 lower-case hexadecimal characters. It
/// depends on no input of Bind.
pub(crate) fn new_handle() -> String {
    let mut bytes = [0u8; 32];
    getrandom::getrandom(&mut bytes).expect("the operating system's random source serves 32 bytes");
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Refuses a request that the contract's decoder would not read back from its own line, as one built in code can be,
/// with the request id the decoder found valid.
pub(crate) fn decodes(request: &Request) -> Result<(), Malformed> {
    let line = serde_json::to_vec(request).map_err(|_| Malformed { request_id: None })?;
    decode_request(&line).map(drop)
}

/// A workspace as a Bind or an entry of a `reach` names it, for the principal and the host session of the Bind, and
/// what the request states about its identity.
pub(crate) struct Identity<'a> {
    workspace: &'a str,
    principal: &'a str,
    host_session: &'a str,
    statement: Statement<'a>,
    /// Whether the identity's route names the principal to the daemon.
    is_named: bool,
}

enum Statement<'a> {
    /// The workspace is the existing project at this directory.
    Mapped(&'a Path),
    /// The workspace has an identity of its own; a `directory` without the statement plays no part in it.
    Unmapped,
}

impl<'a> Statement<'a> {
    /// The decoder refuses a statement without a directory, so every request it accepts without both is unmapped.
    fn of(directory: Option<&'a str>, existing_project: bool) -> Self {
        match directory {
            Some(directory) if existing_project => Self::Mapped(Path::new(directory)),
            _ => Self::Unmapped,
        }
    }
}

/// Whether a Bind that the contract crate's `decode_request` accepts maps its workspace to an existing project.
pub(crate) fn maps(request: &BindRequest) -> bool {
    let statement = Statement::of(request.directory.as_deref(), request.existing_project);
    matches!(statement, Statement::Mapped(_))
}

impl<'a> Identity<'a> {
    /// Reads the statement of a request the contract crate's `decode_request` accepts, or answers the decoder's
    /// refusal with the request id it found valid. A request built in code is encoded and decoded again, so it is
    /// held to the decoder's rules and an identity no decoded Bind reaches is never derived: a relative directory
    /// never resolves against the process's working directory. A statement of `false` is none.
    pub(crate) fn of(request: &'a BindRequest) -> Result<Self, Malformed> {
        decodes(&Request::Bind(request.clone()))?;
        Ok(Self {
            workspace: &request.workspace,
            principal: &request.principal,
            host_session: &request.host_session,
            statement: Statement::of(request.directory.as_deref(), request.existing_project),
            is_named: false,
        })
    }

    /// The identity of [`Identity::of`] with a route that names the principal, as a binding of version 2 opens. The daemon
    /// takes no principal that holds a NUL, so such a request is refused as malformed.
    pub(crate) fn named(request: &'a BindRequest) -> Result<Self, Malformed> {
        let identity = Self::of(request)?;
        if request.principal.contains('\0') {
            return Err(Malformed {
                request_id: Some(request.request_id.clone()),
            });
        }
        Ok(Self {
            is_named: true,
            ..identity
        })
    }

    /// The identity that `entry`, of a `reach` that [`decodes`], names under Bind's rules, for the `principal` and the
    /// `host_session` of the Bind, a binding of version 2, so its route names the principal too.
    pub(crate) fn of_entry(
        entry: &'a ReachSource,
        principal: &'a str,
        host_session: &'a str,
    ) -> Self {
        Self {
            workspace: &entry.workspace,
            principal,
            host_session,
            statement: Statement::of(entry.directory.as_deref(), entry.existing_project),
            is_named: true,
        }
    }

    /// The root that a mapped directory is mapped to, where the directory's real path lies below it.
    pub(crate) fn root_above(&self, config: &GatewayConfig) -> Option<PathBuf> {
        let Statement::Mapped(directory) = self.statement else {
            return None;
        };
        let (real, root) = real_and_root(directory, config.home())?;
        (real != root).then_some(root)
    }

    /// The internal session of the workspace, the principal and the host session.
    pub(crate) fn session(&self) -> String {
        internal_session(self.workspace, self.principal, self.host_session)
    }

    /// The principal that the identity's route names, where it names one.
    pub(crate) fn route_principal(&self) -> Option<&'a str> {
        self.is_named.then_some(self.principal)
    }

    /// Bind's refusal where the daemon resolved the identity's root to another project than the gateway did: the word
    /// of a directory that moved, or, for a workspace of its own identity, of something that stands at the reserved path.
    pub(crate) fn moved(&self) -> Refusal {
        match self.statement {
            Statement::Mapped(_) => Refusal::DirectoryUnresolved,
            Statement::Unmapped => Refusal::ReservedPathPresent,
        }
    }

    /// The root the daemon's route is opened with, or Bind's refusal for the identity: `reserved_path_present` or
    /// `directory_unresolved`.
    pub(crate) fn resolved(&self, config: &GatewayConfig) -> Result<PathBuf, Refusal> {
        match self.statement {
            Statement::Mapped(directory) => {
                mapped_root(directory, config.home()).ok_or(Refusal::DirectoryUnresolved)
            }
            Statement::Unmapped if reserved_path_present(config.reserved_probe()) => {
                Err(Refusal::ReservedPathPresent)
            }
            Statement::Unmapped => Ok(unmapped_root(self.workspace)),
        }
    }
}

/// The project root a plugin started in `directory` binds, or `None` where the gateway binds none: the directory
/// does not resolve to a directory, its real path is not UTF-8, or its real path or its root is the home
/// directory's real path. The plugins read a path that is not UTF-8 with each invalid part replaced, so they and
/// the gateway could name two roots for it; the root, which lies at or above the real path, is then UTF-8 too, as
/// the daemon's routes take it.
///
/// A `..` component is applied to the spelling before any link is followed, as the plugins' `path.resolve` does
/// ahead of `realpathSync.native`, so `link/..` names the directory that holds the link. The search then starts at
/// the real path and takes the first directory that holds an entry named `.git` that exists through links, as the
/// plugins' `existsSync` tests it: a link named `.git` whose target is absent is no entry, and the search goes on
/// above it.
fn mapped_root(directory: &Path, home: Option<&Path>) -> Option<PathBuf> {
    real_and_root(directory, home).map(|(_, root)| root)
}

/// The real path of `directory` and the root of [`mapped_root`], or `None` where that gives none.
fn real_and_root(directory: &Path, home: Option<&Path>) -> Option<(PathBuf, PathBuf)> {
    let mut lexical = PathBuf::new();
    for component in directory.components() {
        match component {
            Component::ParentDir => {
                lexical.pop();
            }
            other => lexical.push(other),
        }
    }
    let real = std::fs::canonicalize(&lexical).ok()?;
    if !real.is_dir() {
        return None;
    }
    real.to_str()?;
    let mut root = None;
    for candidate in real.ancestors() {
        if holds_git(candidate)? {
            root = Some(candidate);
            break;
        }
    }
    let root = root.unwrap_or(&real).to_path_buf();
    let home = home.and_then(|home| std::fs::canonicalize(home).ok());
    if home.is_some_and(|home| home == real || home == root) {
        return None;
    }
    Some((real, root))
}

/// Whether `directory` holds an entry named `.git` that exists through links, or `None` where the lookup fails for
/// another cause than absence. A link whose target is absent is no entry, and neither is a name below a component
/// that is no directory. Any other failure, as of a mount that stopped answering or a directory the user may not
/// search, says nothing of the entry: read as no entry, it would bind the directory itself, or a checkout above it,
/// as another project.
fn holds_git(directory: &Path) -> Option<bool> {
    use std::io::ErrorKind::{NotADirectory, NotFound};
    match std::fs::metadata(directory.join(".git")) {
        Ok(_) => Some(true),
        Err(error) if matches!(error.kind(), NotFound | NotADirectory) => Some(false),
        Err(_) => None,
    }
}

/// Whether anything stands at `probe`, a link whose target is absent among it. A probe that fails for another
/// reason than absence counts as present, so an unreadable parent refuses the Bind rather than admitting it.
fn reserved_path_present(probe: &Path) -> bool {
    !matches!(std::fs::symlink_metadata(probe), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
}

#[cfg(all(test, unix))]
mod tests {
    use std::collections::BTreeSet;
    use std::path::{Path, PathBuf};

    use serde_json::Value;

    use super::{mapped_root, new_handle};

    /// ID1: every character of a handle comes from the random source. Across 32 handles no position holds one
    /// value alone, which a handle with a fixed part would; a random position does so once in 16^31 runs.
    #[test]
    fn every_character_of_a_handle_is_random() {
        let handles: Vec<String> = (0..32).map(|_| new_handle()).collect();
        for position in 0..64 {
            let seen: BTreeSet<u8> = handles
                .iter()
                .map(|handle| handle.as_bytes()[position])
                .collect();
            assert!(seen.len() > 1, "position {position} holds one value");
        }
    }

    /// The fixture's tree under a fresh directory, removed when the test ends.
    struct Tree(PathBuf);

    impl Tree {
        fn build(entries: &[Value]) -> Self {
            let made = std::env::temp_dir().join(format!("root-parity-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&made);
            std::fs::create_dir(&made).expect("the tree's directory is new");
            let tree = Self(std::fs::canonicalize(&made).expect("the tree's directory resolves"));
            // A `.git` above the tree would be the root of every case that expects none.
            for above in tree.0.ancestors() {
                assert!(
                    !above.join(".git").exists(),
                    "{} holds .git; point TMPDIR outside every checkout",
                    above.display()
                );
            }
            for entry in entries {
                if let Some(dir) = entry["dir"].as_str() {
                    std::fs::create_dir_all(tree.0.join(dir)).expect("a directory is made");
                } else if let Some(file) = entry["file"].as_str() {
                    std::fs::write(tree.0.join(file), "gitdir: elsewhere\n")
                        .expect("a file is written");
                } else {
                    let link = entry["link"]
                        .as_str()
                        .expect("an entry is a dir, a file or a link");
                    let to = entry["to"].as_str().expect("a link names its target");
                    std::os::unix::fs::symlink(to, tree.0.join(link)).expect("a link is made");
                }
            }
            tree
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// ID2: the gateway's side of `tests/fixtures/root-parity.json`, the root vectors that the plugin's own
    /// function runs too, in `packages/opencode-plugin/src/features/context/project-root-parity.test.ts`. A case
    /// with `root` holds the plugin and the gateway together; a case with `plugin` and `crate` holds a named
    /// difference in place, and `crate` is the gateway's answer.
    #[test]
    fn the_root_vectors_the_plugin_runs_too() {
        let fixture: Value =
            serde_json::from_str(include_str!("../tests/fixtures/root-parity.json"))
                .expect("the fixture parses");
        let tree = Tree::build(fixture["tree"].as_array().expect("tree is a list"));
        let cases = fixture["cases"].as_array().expect("cases is a list");
        assert_eq!(cases.len(), 21, "the fixture's cases");
        for case in cases {
            let expected = if case.get("root").is_some() {
                assert!(
                    case.get("plugin").is_none() && case.get("crate").is_none(),
                    "{case}"
                );
                &case["root"]
            } else {
                // The case compares the gateway's answer alone, and a missing `crate` reads as null, a refusal:
                // both members must stand.
                assert!(
                    case.get("plugin").is_some()
                        && case.get("crate").is_some()
                        && case["why"].is_string()
                        && case["plugin"] != case["crate"],
                    "{case}"
                );
                &case["crate"]
            };
            // `Path::join` keeps a parent component, as the spelling a host sends holds it.
            let directory = tree.0.join(
                case["directory"]
                    .as_str()
                    .expect("a case names a directory"),
            );
            let home = case["home"].as_str().map(|home| tree.0.join(home));
            let got = mapped_root(&directory, home.as_deref()).map(|root| {
                let relative: &Path = root
                    .strip_prefix(&tree.0)
                    .expect("the root lies in the tree");
                Value::from(relative.to_str().expect("the tree's names are UTF-8"))
            });
            assert_eq!(got.unwrap_or(Value::Null), *expected, "{}", case["name"]);
        }
    }

    /// A tree of one test's own under the temporary directory. Its removal opens `closed` again first, so that it
    /// reaches below it.
    struct Closed {
        root: PathBuf,
        closed: PathBuf,
    }

    impl Drop for Closed {
        fn drop(&mut self) {
            use std::os::unix::fs::PermissionsExt as _;
            let open = std::fs::Permissions::from_mode(0o700);
            let _ = std::fs::set_permissions(&self.closed, open);
            let _ = std::fs::remove_dir_all(&self.root);
        }
    }

    /// A `.git` whose lookup fails for another cause than absence says nothing of the checkout, so the Bind is
    /// refused. Here `.git` is a link into a directory that the user may not search, which answers `EACCES`, as a
    /// mount that stopped answering answers `EIO` for the entry itself. Rejects a search that reads the failed lookup
    /// as no entry and binds the directory itself, or the checkout above it, as another project: a `write` under
    /// such a binding is stored there, also where the checkout's own file turns memory off. The link whose target
    /// is absent is the control: it is no entry, and the search goes on above it.
    #[test]
    fn a_git_lookup_that_fails_for_another_cause_than_absence_refuses_the_bind() {
        use std::os::unix::fs::{MetadataExt as _, PermissionsExt as _};
        let made = std::env::temp_dir().join(format!("git-lookup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&made);
        std::fs::create_dir(&made).expect("the tree's directory is new");
        let root = std::fs::canonicalize(&made).expect("the tree's directory resolves");
        let tree = Closed {
            closed: root.join("closed"),
            root,
        };
        let root = &tree.root;
        for above in root.ancestors() {
            assert!(
                !above.join(".git").exists(),
                "{} holds .git; point TMPDIR outside every checkout",
                above.display()
            );
        }
        for dir in [
            "closed/gitdir",
            "repo/pkg/app",
            "outer/.git",
            "outer/inner/src",
            "absent/pkg/app",
        ] {
            std::fs::create_dir_all(root.join(dir)).expect("a directory is made");
        }
        let unreadable = root.join("closed/gitdir");
        std::os::unix::fs::symlink(&unreadable, root.join("repo/.git")).expect("a link is made");
        std::os::unix::fs::symlink(&unreadable, root.join("outer/inner/.git"))
            .expect("a link is made");
        std::os::unix::fs::symlink("gone", root.join("absent/.git")).expect("a link is made");
        std::fs::set_permissions(&tree.closed, std::fs::Permissions::from_mode(0o000))
            .expect("the directory is closed");
        let lookup = std::fs::metadata(root.join("repo/.git"));
        let fails =
            matches!(&lookup, Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied);
        // A user that may search every directory, as root may, meets no failed lookup here, and the test shows nothing.
        let is_root = std::fs::metadata(root).is_ok_and(|made| made.uid() == 0);
        assert!(
            fails || is_root,
            "the lookup through a closed directory answered {lookup:?}"
        );
        if !fails {
            return;
        }
        assert_eq!(
            mapped_root(&root.join("repo/pkg/app"), None),
            None,
            "a folder below a checkout whose .git cannot be looked up"
        );
        assert_eq!(
            mapped_root(&root.join("outer/inner/src"), None),
            None,
            "a checkout inside a checkout, whose own .git cannot be looked up"
        );
        assert_eq!(
            mapped_root(&root.join("absent/pkg/app"), None),
            Some(root.join("absent/pkg/app")),
            "a link whose target is absent is no entry"
        );
    }
}
