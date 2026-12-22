//! The workspace's root, the internal session and the handle. The session and an unmapped root derive from Bind's
//! request alone; a mapped root also reads the file system and the home directory, and the handle comes from the
//! operating system's random source.

use std::path::{Component, Path, PathBuf};

use portable_contract::{BindRequest, Malformed, Refusal, Request, decode_request};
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

/// A Bind request the contract's decoder accepts, and what it states about its workspace's identity.
pub(crate) struct Identity<'a> {
    request: &'a BindRequest,
    statement: Statement<'a>,
}

enum Statement<'a> {
    /// The workspace is the existing project at this directory.
    Mapped(&'a Path),
    /// The workspace has an identity of its own; a `directory` without the statement plays no part in it.
    Unmapped(&'a str),
}

impl<'a> Identity<'a> {
    /// Reads the statement of a request the contract crate's `decode_request` accepts, or answers the decoder's
    /// refusal with the request id it found valid. A request built in code is encoded and decoded again, so it is
    /// held to the decoder's rules and an identity no decoded Bind reaches is never derived: a relative directory
    /// never resolves against the process's working directory. A statement of `false` is none.
    pub(crate) fn of(request: &'a BindRequest) -> Result<Self, Malformed> {
        let line = serde_json::to_vec(&Request::Bind(request.clone()))
            .map_err(|_| Malformed { request_id: None })?;
        decode_request(&line)?;
        // The decoder refuses a statement without a directory, so every other request is unmapped.
        let statement = match (request.existing_project, request.directory.as_deref()) {
            (true, Some(directory)) => Statement::Mapped(Path::new(directory)),
            _ => Statement::Unmapped(&request.workspace),
        };
        Ok(Self { request, statement })
    }

    /// The internal session of the request's workspace, principal and host session.
    pub(crate) fn session(&self) -> String {
        internal_session(
            &self.request.workspace,
            &self.request.principal,
            &self.request.host_session,
        )
    }

    /// Refuses an unmapped identity while anything stands at the configured probe.
    pub(crate) fn check_reserved(&self, config: &GatewayConfig) -> Result<(), Refusal> {
        match self.statement {
            Statement::Unmapped(_) if reserved_path_present(config.reserved_probe()) => {
                Err(Refusal::ReservedPathPresent)
            }
            _ => Ok(()),
        }
    }

    /// The root the daemon's route is opened with, or `directory_unresolved`.
    pub(crate) fn project_root(&self, config: &GatewayConfig) -> Result<PathBuf, Refusal> {
        match self.statement {
            Statement::Mapped(directory) => {
                mapped_root(directory, config.home()).ok_or(Refusal::DirectoryUnresolved)
            }
            Statement::Unmapped(workspace) => Ok(unmapped_root(workspace)),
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
        assert_eq!(cases.len(), 24, "the fixture's cases");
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

    /// `root` as seen from `base`, both real paths: the spelling Node's `path.relative` gives it, `.` for `base`.
    fn relative(base: &Path, root: &Path) -> String {
        let (base, root): (Vec<_>, Vec<_>) =
            (base.components().collect(), root.components().collect());
        let shared = base.iter().zip(&root).take_while(|(a, b)| a == b).count();
        let mut parts = vec![".."; base.len() - shared];
        parts.extend(
            root[shared..]
                .iter()
                .map(|part| part.as_os_str().to_str().expect("UTF-8")),
        );
        if parts.is_empty() {
            ".".to_owned()
        } else {
            parts.join("/")
        }
    }

    /// An outside seat's lane (h80, attack, review), which no check runs: the gateway's side of the generated root
    /// vectors of `tests/generated-roots`, whose `README.md` says how they are made and run. `GENERATED_ROOT_VECTORS`
    /// names a file that `gen.ts` wrote, `GENERATED_ROOT_TREES` the directory its trees stand under, and
    /// `GENERATED_ROOT_ANSWERS` a file that takes the gateway's answers for `check.ts`. A case's `expected` is the
    /// answer the contract gives the gateway, worked from the plugin's own functions under the runtime that
    /// generated it: the plugin's root, and nothing where the folded spelling does not resolve to a directory. The
    /// lane fails on a case that differs, less the cases whose home directory is spelled with a parent component,
    /// which `check.ts` counts: there the plugin under Bun reads another home directory than `mapped_root`.
    #[test]
    #[ignore = "an outside seat's lane: it reads the vectors that GENERATED_ROOT_VECTORS names"]
    fn the_generated_root_vectors() {
        let vectors =
            std::env::var("GENERATED_ROOT_VECTORS").expect("GENERATED_ROOT_VECTORS names a file");
        let trees =
            std::env::var("GENERATED_ROOT_TREES").expect("GENERATED_ROOT_TREES names a directory");
        let trees = std::fs::canonicalize(trees).expect("the trees' directory resolves");
        let vectors: Value =
            serde_json::from_slice(&std::fs::read(vectors).expect("the vectors are read"))
                .expect("the vectors parse");
        let (mut cases, mut bound, mut under_parent, mut differing) =
            (0usize, 0usize, 0usize, Vec::new());
        let mut answers = Vec::new();
        for tree in vectors["trees"].as_array().expect("trees is a list") {
            let base = trees.join(tree["name"].as_str().expect("a tree has a name"));
            // `Path::join` keeps a parent component, as the spelling a host sends holds it.
            let spelled = |spelling: &Value| spelling.as_str().map(|spelling| base.join(spelling));
            for case in tree["cases"].as_array().expect("cases is a list") {
                let directory = spelled(&case["directory"]).expect("a case names a directory");
                let home = spelled(&case["home"]);
                let got = mapped_root(&directory, home.as_deref())
                    .map_or(Value::Null, |root| Value::from(relative(&base, &root)));
                cases += 1;
                bound += usize::from(!got.is_null());
                if got != case["expected"] {
                    let home = case["home"].as_str().unwrap_or_default();
                    if home.split('/').any(|part| part == "..") {
                        under_parent += 1;
                    } else {
                        differing.push(format!(
                            "the gateway answers {got} in {} for {case}",
                            tree["name"]
                        ));
                    }
                }
                answers.push(got);
            }
        }
        if let Ok(file) = std::env::var("GENERATED_ROOT_ANSWERS") {
            let answers = serde_json::to_vec(&answers).expect("the answers encode");
            std::fs::write(file, answers).expect("the answers are written");
        }
        // The crate prints nothing, its tests included: the counts stand in the failure, and `check.ts` prints them.
        assert!(
            differing.is_empty(),
            "of {cases} generated cases, {bound} bound by the gateway, {under_parent} differ under a home directory \
             spelled with a parent component and {} differ otherwise:\n{}",
            differing.len(),
            differing.join("\n")
        );
    }
}
