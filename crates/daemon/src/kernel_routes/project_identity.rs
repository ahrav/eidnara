//! A project is found by its path and, where the path holds no rows, by its repository.
//!
//! [`ProjectBinding::new`](super::ProjectBinding::new) names a project by the digest of its root, so a checkout that
//! is moved, renamed, cloned a second time or added as a worktree begins with none of its rows, and another
//! repository that is cloned at an old path is served the old one's. A version-control system and a build cache name
//! a thing by its content. This table keeps that name beside the project: two directories of one-line files under
//! the store's directory, beside the kernel root, which a removal of the data root takes with the rows.
//!
//! - `by-path/<digest of a root>` holds the identity of the repository that stood at the root when a route first
//!   opened there, and is empty where none stood there.
//! - `by-repository/<identity>` holds the digest of the first project that repository was seen under.
//!
//! No row is moved or copied. A route is bound to one digest, as before; only which digest changes, so each row
//! stands in one place and one erase reaches it.

use std::io::{ErrorKind, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use sha2::{Digest as _, Sha256};

/// The bound of the one `git` call, as in the plugins' own read of the first commit.
const GIT_BOUND: Duration = Duration::from_secs(5);

pub(crate) struct ProjectIdentities {
    dir: PathBuf,
}

impl ProjectIdentities {
    /// The table of the store whose kernel root is `kernel_root`.
    pub(crate) fn beside(kernel_root: &Path) -> Self {
        Self {
            dir: kernel_root.with_file_name("project-identity"),
        }
    }

    /// The digest that a route of the root with `path_digest` is bound to, where `identity` names the repository
    /// that stands at the root now and `has_rows` says whether the path's own project holds rows.
    ///
    /// - A path that is on record with this identity, or with none, or whose repository cannot be read now, is its
    ///   own project, as before. A plain directory that became a repository takes the identity and stays.
    /// - A path that is on record with another identity holds another repository now: the route is bound to the
    ///   project of that repository, or to a new one of this path and identity, and never to the old one's rows.
    /// - A path that is not on record and holds rows (a store from before this table) is its own project.
    /// - A path that is not on record and holds no rows is bound to the project its repository was first seen under.
    pub(crate) fn digest_for(
        &self,
        root: &[u8],
        path_digest: &str,
        identity: Option<&str>,
        has_rows: impl FnOnce() -> bool,
    ) -> String {
        let by_path = self.dir.join("by-path").join(path_digest);
        let recorded = read_line(&by_path);
        let Some(identity) = identity else {
            if recorded.is_none() {
                put_if_absent(&by_path, "");
            }
            return path_digest.to_string();
        };
        let by_repository = self.dir.join("by-repository").join(identity);
        match recorded.as_deref() {
            Some(on_record) if on_record == identity => path_digest.to_string(),
            Some("") => {
                replace(&by_path, identity);
                put_if_absent(&by_repository, path_digest);
                path_digest.to_string()
            }
            Some(_) => {
                let own = format!(
                    "{:x}",
                    Sha256::new()
                        .chain_update(root)
                        .chain_update([0])
                        .chain_update(identity)
                        .finalize()
                );
                put_if_absent(&by_repository, &own);
                read_line(&by_repository).unwrap_or(own)
            }
            None if has_rows() => {
                put_if_absent(&by_path, identity);
                put_if_absent(&by_repository, path_digest);
                path_digest.to_string()
            }
            None => {
                put_if_absent(&by_repository, path_digest);
                let owner = read_line(&by_repository).unwrap_or_else(|| path_digest.to_string());
                if owner == path_digest {
                    put_if_absent(&by_path, identity);
                }
                owner
            }
        }
    }
}

/// The one line of `path`, or `None` where there is no such file or it holds no digest, identity or empty line.
fn read_line(path: &Path) -> Option<String> {
    let mut text = String::new();
    std::fs::File::open(path)
        .ok()?
        .take(129)
        .read_to_string(&mut text)
        .ok()?;
    let line = text.trim_end_matches('\n');
    is_lower_hex(line, 0).then(|| line.to_string())
}

fn is_lower_hex(text: &str, at_least: usize) -> bool {
    (at_least..=128).contains(&text.len())
        && text
            .bytes()
            .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
}

/// Writes `line` at `path` unless a file stands there: whole or not at all, by a link from a file of its own.
fn put_if_absent(path: &Path, line: &str) {
    let Some(staged) = stage(path, line) else {
        return;
    };
    match std::fs::hard_link(&staged, path) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::AlreadyExists => {}
        Err(error) => reportln!("daemon: a project's identity was not recorded: {error}"),
    }
    let _ = std::fs::remove_file(&staged);
}

fn replace(path: &Path, line: &str) {
    let Some(staged) = stage(path, line) else {
        return;
    };
    if let Err(error) = std::fs::rename(&staged, path) {
        reportln!("daemon: a project's identity was not recorded: {error}");
        let _ = std::fs::remove_file(&staged);
    }
}

fn stage(path: &Path, line: &str) -> Option<PathBuf> {
    let parent = path.parent()?;
    std::fs::create_dir_all(parent).ok()?;
    let staged = parent.join(format!(
        ".{}.{}.{:?}",
        path.file_name()?.to_string_lossy(),
        std::process::id(),
        std::thread::current().id()
    ));
    let mut file = std::fs::File::create(&staged).ok()?;
    file.write_all(line.as_bytes()).ok()?;
    file.sync_all().ok()?;
    Some(staged)
}

/// The repository whose work tree's top is `root`, named by its first commit: the least of the commits without a
/// parent that `HEAD` reaches, as the plugins read it. `None` where `root` holds no `.git`, where the repository has
/// no commit, and where `git` does not answer inside [`GIT_BOUND`]. A directory below the top is not asked: `git`
/// would answer for a repository above it, which may be the one of a home directory.
///
/// With `EIDNARA_PROJECT_IDENTITY_WITH_ORIGIN=1` in the daemon's environment the name also takes the address of the
/// remote `origin`, so that two repositories of one first commit and two addresses are two projects.
pub(crate) fn repository_identity(root: &Path) -> Option<String> {
    if std::fs::symlink_metadata(root.join(".git")).is_err() {
        return None;
    }
    let roots = git(root, &["rev-list", "--max-parents=0", "HEAD"])?;
    let first = roots
        .lines()
        .map(str::trim)
        .filter(|line| is_lower_hex(line, 40))
        .min()?
        .to_string();
    if std::env::var_os("EIDNARA_PROJECT_IDENTITY_WITH_ORIGIN").is_none_or(|value| value != "1") {
        return Some(first);
    }
    let origin = git(root, &["config", "--get", "remote.origin.url"]).unwrap_or_default();
    Some(format!(
        "{:x}",
        Sha256::new()
            .chain_update(&first)
            .chain_update([0])
            .chain_update(origin.trim())
            .finalize()
    ))
}

/// The standard output of `git -C root args`, or `None` where it fails or outlasts [`GIT_BOUND`].
fn git(root: &Path, args: &[&str]) -> Option<String> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let stdout = child.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut text = String::new();
        stdout
            .take(1 << 20)
            .read_to_string(&mut text)
            .ok()
            .map(|_| text)
    });
    let deadline = Instant::now() + GIT_BOUND;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Some(status),
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(2)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    let text = reader.join().ok().flatten()?;
    status?.success().then_some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALPHA: &str = "a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1a1";
    const BETA: &str = "b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2b2";
    const FIRST: &str = "1111111111111111111111111111111111111111";
    const OTHER: &str = "2222222222222222222222222222222222222222";

    fn table() -> (tempfile::TempDir, ProjectIdentities) {
        let dir = tempfile::tempdir().unwrap();
        let table = ProjectIdentities::beside(&dir.path().join("kernel"));
        (dir, table)
    }

    /// A wrong table would go by the path alone (the second checkout gets its own digest) or by the repository alone
    /// (a path with rows of its own loses them to the first).
    #[test]
    fn a_second_checkout_without_rows_is_the_first_ones_project_and_one_with_rows_stays_its_own() {
        let (_dir, table) = table();
        assert_eq!(
            table.digest_for(b"/w/alpha", ALPHA, Some(FIRST), || false),
            ALPHA
        );
        assert_eq!(
            table.digest_for(b"/w/beta", BETA, Some(FIRST), || false),
            ALPHA
        );
        assert_eq!(
            table.digest_for(b"/w/beta", BETA, Some(FIRST), || false),
            ALPHA
        );
        let (_dir, table) = self::table();
        assert_eq!(
            table.digest_for(b"/w/alpha", ALPHA, Some(FIRST), || true),
            ALPHA
        );
        assert_eq!(
            table.digest_for(b"/w/beta", BETA, Some(FIRST), || true),
            BETA
        );
        assert_eq!(
            table.digest_for(b"/w/beta", BETA, Some(FIRST), || false),
            BETA
        );
    }

    /// A wrong table would serve the old repository's project at its path, or give the new one a project that changes
    /// from one open to the next.
    #[test]
    fn another_repository_at_a_recorded_path_is_never_the_old_ones_project() {
        let (_dir, table) = table();
        assert_eq!(
            table.digest_for(b"/w/alpha", ALPHA, Some(FIRST), || false),
            ALPHA
        );
        let fresh = table.digest_for(b"/w/alpha", ALPHA, Some(OTHER), || true);
        assert_ne!(fresh, ALPHA);
        assert!(is_lower_hex(&fresh, 64) && fresh.len() == 64);
        assert_eq!(
            table.digest_for(b"/w/alpha", ALPHA, Some(OTHER), || true),
            fresh
        );
        // The first repository, checked out again elsewhere, still finds its rows.
        assert_eq!(
            table.digest_for(b"/w/gamma", BETA, Some(FIRST), || false),
            ALPHA
        );
    }

    /// A checkout with rows of its own that is moved into the place of another keeps its own project.
    #[test]
    fn a_checkout_moved_into_the_place_of_another_keeps_its_own_rows() {
        let (_dir, table) = table();
        assert_eq!(
            table.digest_for(b"/w/first", ALPHA, Some(FIRST), || false),
            ALPHA
        );
        assert_eq!(
            table.digest_for(b"/w/second", BETA, Some(OTHER), || false),
            BETA
        );
        assert_eq!(
            table.digest_for(b"/w/first", ALPHA, Some(OTHER), || true),
            BETA
        );
    }

    /// A directory that is no repository goes by its path, and keeps its project once it becomes one. A repository
    /// that cannot be read now goes by its path as well, so a `git` that fails takes no rule away.
    #[test]
    fn a_path_without_a_readable_repository_is_its_own_project() {
        let (_dir, table) = table();
        assert_eq!(table.digest_for(b"/w/plain", ALPHA, None, || false), ALPHA);
        assert_eq!(
            table.digest_for(b"/w/plain", ALPHA, Some(FIRST), || true),
            ALPHA
        );
        assert_eq!(table.digest_for(b"/w/plain", ALPHA, None, || true), ALPHA);
        assert_eq!(
            table.digest_for(b"/w/clone", BETA, Some(FIRST), || false),
            ALPHA
        );
    }
}
