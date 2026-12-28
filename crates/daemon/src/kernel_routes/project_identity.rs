//! A project is found by its path and, where the path holds no rows, by its repository.
//!
//! [`ProjectBinding::new`](super::ProjectBinding::new) names a project by the digest of its root, so a checkout that
//! is moved, renamed, cloned a second time or added as a worktree begins with none of its rows, and another
//! repository that is cloned at an old path is served the old one's. A version-control system and a build cache name
//! a thing by its content. This table keeps such a name beside the project: two directories of one-line files under
//! the store's directory, beside the kernel root, which a removal of the data root takes with the rows.
//!
//! - `by-path/<digest of a root>` holds the first commit of the repository that stood at the root when a route first
//!   opened there, and is empty where none stood there. It tells another repository at an old path from the old one.
//! - `by-repository/<name>` holds the digest of the first project that name was seen under. [`Adoption`] says which
//!   names there are: the first commit, the first commit with the remote's address, the checkout's own name.
//!
//! No row is moved or copied. A route is bound to one digest, as before; only which digest changes, so each row
//! stands in one place and one erase reaches it.

use std::io::{ErrorKind, Read as _, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use sha2::{Digest as _, Sha256};

/// The bound of one `git` call, as in the plugins' own read of the first commit.
const GIT_BOUND: Duration = Duration::from_secs(5);

/// The file in a repository's common directory that holds the checkout's own name.
const CHECKOUT_NAME_FILE: &str = "eidnara-project";

/// What leads a root without rows to its project. It is the prototype's switch for the comparison of the
/// candidates, read from `EIDNARA_PROJECT_ADOPTION` in the daemon's environment, and no setting of the product.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Adoption {
    /// `first-commit`: every checkout of one first commit is one project. Two clones are, and so are a fork and two
    /// repositories made from one template. `git` reads the history at each open.
    FirstCommit,
    /// `first-commit+origin`: one first commit and one address of the remote `origin`.
    FirstCommitAndOrigin,
    /// `checkout`: the checkout's own name, a line that the first open writes into its common git directory. A
    /// checkout that is moved, renamed or copied keeps it and its worktrees share it; a clone has another. An open
    /// of a checkout on record reads no history.
    Checkout,
    /// `checkout+first-commit`: the checkout's own name where it is on record, and the first commit at the first
    /// sight of a checkout.
    CheckoutThenFirstCommit,
    /// `checkout+first-commit+origin`, also where the variable is unset: the checkout's own name where it is on
    /// record, and at the first sight of a checkout the first commit with the address of the remote `origin`, where
    /// there is one. Two clones of one remote are one project; a fork with a remote of its own and a repository
    /// without a remote are their own.
    CheckoutThenFirstCommitAndOrigin,
}

impl Adoption {
    pub(crate) fn from_env() -> Self {
        match std::env::var("EIDNARA_PROJECT_ADOPTION").as_deref() {
            Ok("first-commit") => Self::FirstCommit,
            Ok("first-commit+origin") => Self::FirstCommitAndOrigin,
            Ok("checkout") => Self::Checkout,
            Ok("checkout+first-commit") => Self::CheckoutThenFirstCommit,
            _ => Self::CheckoutThenFirstCommitAndOrigin,
        }
    }

    fn by_checkout(self) -> bool {
        !matches!(self, Self::FirstCommit | Self::FirstCommitAndOrigin)
    }
}

/// What `git` says of the repository at a root.
pub(crate) struct Repository {
    /// The least of the commits without a parent that `HEAD` reaches, as the plugins read it.
    pub(crate) first_commit: String,
    /// The name that the checkouts of one project share, where the [`Adoption`] has one.
    pub(crate) shared: Option<String>,
}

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

    /// The digest that a route of `root` is bound to, for the [`Adoption`] of the daemon's environment.
    pub(crate) fn digest_of(
        &self,
        root: &Path,
        root_bytes: &[u8],
        path_digest: &str,
        has_rows: impl FnOnce() -> bool,
    ) -> String {
        let adoption = Adoption::from_env();
        let top = work_tree_top(root);
        let top = top.as_deref().unwrap_or(root);
        let checkout = adoption.by_checkout().then(|| checkout_name(top)).flatten();
        self.digest_for(
            root_bytes,
            path_digest,
            checkout.as_deref(),
            || repository(top, adoption),
            has_rows,
        )
    }

    /// The digest that a route of the root with `path_digest` is bound to. `checkout` is the checkout's own name
    /// where the table goes by it, `repository` reads the repository that stands at the root now, and `has_rows`
    /// says whether the path's own project holds rows.
    ///
    /// - A checkout whose own name is on record is that record's project, wherever it stands; `repository` is not
    ///   asked.
    /// - A path that is on record with this first commit, or with none, or whose repository cannot be read now, is
    ///   its own project, as before. A plain directory that became a repository takes the first commit and stays.
    /// - A path that is on record with another first commit holds another repository now: the route is bound to the
    ///   project of that repository, or to a new one of this path and first commit, and never to the old one's rows.
    /// - A path that is not on record and holds rows (a store from before this table) is its own project.
    /// - A path that is not on record and holds no rows is bound to the project that its shared name was first seen
    ///   under, and is its own project where it has no such name or the name is new.
    pub(crate) fn digest_for(
        &self,
        root: &[u8],
        path_digest: &str,
        checkout: Option<&str>,
        repository: impl FnOnce() -> Option<Repository>,
        has_rows: impl FnOnce() -> bool,
    ) -> String {
        let by_repository = |name: &str| self.dir.join("by-repository").join(name);
        if let Some(owner) = checkout.and_then(|name| read_line(&by_repository(name))) {
            return owner;
        }
        let by_path = self.dir.join("by-path").join(path_digest);
        let recorded = read_line(&by_path);
        let Some(Repository {
            first_commit,
            shared,
        }) = repository()
        else {
            if recorded.is_none() {
                put_if_absent(&by_path, "");
            }
            return path_digest.to_string();
        };
        // The project that the shared name leads to, which is `digest` where the name is new.
        let led_to = |digest: String| match shared.as_deref() {
            Some(name) => {
                put_if_absent(&by_repository(name), &digest);
                read_line(&by_repository(name)).unwrap_or(digest)
            }
            None => digest,
        };
        let digest = match recorded.as_deref() {
            Some(on_record) if on_record == first_commit => path_digest.to_string(),
            Some("") => {
                replace(&by_path, &first_commit);
                path_digest.to_string()
            }
            Some(_) => led_to(format!(
                "{:x}",
                Sha256::new()
                    .chain_update(root)
                    .chain_update([0])
                    .chain_update(&first_commit)
                    .finalize()
            )),
            None if has_rows() => {
                put_if_absent(&by_path, &first_commit);
                path_digest.to_string()
            }
            None => {
                let owner = led_to(path_digest.to_string());
                if owner == path_digest {
                    put_if_absent(&by_path, &first_commit);
                }
                owner
            }
        };
        for name in [checkout, shared.as_deref()].into_iter().flatten() {
            put_if_absent(&by_repository(name), &digest);
        }
        digest
    }
}

/// The one line of `path`, or `None` where there is no such file or it holds no digest, name or empty line.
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

/// The work tree's top that a route of `root` is read at, where that is not `root`. Without the switch there is
/// none: a directory below a top is its own project, as before, since `git` would answer there for a repository
/// above it, which may be the one of a home directory. With `EIDNARA_PROJECT_BELOW_TOP=1` in the daemon's
/// environment, for the comparison alone, it is the nearest directory above a `root` without a `.git` that holds
/// one, unless that is the home directory: a session that opens below a checkout's top, as one of OpenCode's does,
/// is then the checkout's project where the directory holds no rows of its own.
fn work_tree_top(root: &Path) -> Option<PathBuf> {
    let below = std::env::var_os("EIDNARA_PROJECT_BELOW_TOP").is_some_and(|value| value == "1");
    if !below || std::fs::symlink_metadata(root.join(".git")).is_ok() {
        return None;
    }
    let home = std::env::var_os("HOME").and_then(|home| std::fs::canonicalize(home).ok());
    root.ancestors()
        .skip(1)
        .find(|above| std::fs::symlink_metadata(above.join(".git")).is_ok())
        .filter(|top| home.as_deref() != Some(*top))
        .map(Path::to_path_buf)
}

/// The common git directory of the repository whose work tree's top is `root`: `.git` itself, or what a worktree's
/// or a submodule's `.git` file and its `commondir` name. `None` where `root` holds no `.git`. A directory below
/// the top is not asked: `git` would answer for a repository above it, which may be the one of a home directory.
fn common_git_dir(root: &Path) -> Option<PathBuf> {
    let dot_git = root.join(".git");
    let git_dir = if std::fs::metadata(&dot_git).ok()?.is_dir() {
        dot_git
    } else {
        let text = std::fs::read_to_string(&dot_git).ok()?;
        root.join(text.strip_prefix("gitdir:")?.trim())
    };
    Some(match std::fs::read_to_string(git_dir.join("commondir")) {
        Ok(common) => git_dir.join(common.trim()),
        Err(_) => git_dir,
    })
}

/// The checkout's own name: 32 hexadecimal digits in [`CHECKOUT_NAME_FILE`] of its common git directory, written
/// here at the first open. `None` where `root` is no work tree's top or the directory takes no file.
pub(crate) fn checkout_name(root: &Path) -> Option<String> {
    let file = common_git_dir(root)?.join(CHECKOUT_NAME_FILE);
    let named = || read_line(&file).filter(|line| line.len() == 32);
    named().or_else(|| {
        let mut random = [0_u8; 16];
        std::fs::File::open("/dev/urandom")
            .ok()?
            .read_exact(&mut random)
            .ok()?;
        let name: String = random.iter().map(|byte| format!("{byte:02x}")).collect();
        put_if_absent(&file, &name);
        named()
    })
}

/// The repository whose work tree's top is `root`. `None` where `root` holds no `.git`, where the repository has no
/// commit, and where `git` does not answer inside [`GIT_BOUND`].
pub(crate) fn repository(root: &Path, adoption: Adoption) -> Option<Repository> {
    std::fs::symlink_metadata(root.join(".git")).ok()?;
    let roots = git(root, &["rev-list", "--max-parents=0", "HEAD"])?;
    let first_commit = roots
        .lines()
        .map(str::trim)
        .filter(|line| is_lower_hex(line, 40))
        .min()?
        .to_string();
    let with_origin = |needs_address: bool| {
        let origin = git(root, &["config", "--get", "remote.origin.url"]).unwrap_or_default();
        (!needs_address || !origin.trim().is_empty()).then(|| {
            format!(
                "{:x}",
                Sha256::new()
                    .chain_update(&first_commit)
                    .chain_update([0])
                    .chain_update(origin.trim())
                    .finalize()
            )
        })
    };
    let shared = match adoption {
        Adoption::FirstCommit | Adoption::CheckoutThenFirstCommit => Some(first_commit.clone()),
        Adoption::FirstCommitAndOrigin => with_origin(false),
        Adoption::CheckoutThenFirstCommitAndOrigin => with_origin(true),
        Adoption::Checkout => None,
    };
    Some(Repository {
        first_commit,
        shared,
    })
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
    const HERE: &str = "cccccccccccccccccccccccccccccccc";
    const THERE: &str = "dddddddddddddddddddddddddddddddd";

    fn table() -> (tempfile::TempDir, ProjectIdentities) {
        let dir = tempfile::tempdir().unwrap();
        let table = ProjectIdentities::beside(&dir.path().join("kernel"));
        (dir, table)
    }

    /// A repository that every checkout of its first commit shares, as [`Adoption::FirstCommit`] reads one.
    fn shared(first_commit: &str) -> impl FnOnce() -> Option<Repository> {
        let first_commit = first_commit.to_string();
        || {
            Some(Repository {
                shared: Some(first_commit.clone()),
                first_commit,
            })
        }
    }

    /// A repository without a shared name, as [`Adoption::Checkout`] reads one.
    fn unshared(first_commit: &str) -> impl FnOnce() -> Option<Repository> {
        let first_commit = first_commit.to_string();
        || {
            Some(Repository {
                first_commit,
                shared: None,
            })
        }
    }

    fn unread() -> Option<Repository> {
        panic!("a checkout on record is found without a look at its history")
    }

    /// A wrong table would go by the path alone (the second checkout gets its own digest) or by the repository alone
    /// (a path with rows of its own loses them to the first).
    #[test]
    fn a_second_checkout_without_rows_is_the_first_ones_project_and_one_with_rows_stays_its_own() {
        let (_dir, table) = table();
        let at = |root: &[u8], digest: &str, rows: bool| {
            table.digest_for(root, digest, None, shared(FIRST), || rows)
        };
        assert_eq!(at(b"/w/alpha", ALPHA, false), ALPHA);
        assert_eq!(at(b"/w/beta", BETA, false), ALPHA);
        assert_eq!(at(b"/w/beta", BETA, false), ALPHA);
        let (_dir, table) = self::table();
        let at = |root: &[u8], digest: &str, rows: bool| {
            table.digest_for(root, digest, None, shared(FIRST), || rows)
        };
        assert_eq!(at(b"/w/alpha", ALPHA, true), ALPHA);
        assert_eq!(at(b"/w/beta", BETA, true), BETA);
        assert_eq!(at(b"/w/beta", BETA, false), BETA);
    }

    /// A wrong table would serve the old repository's project at its path, or give the new one a project that changes
    /// from one open to the next.
    #[test]
    fn another_repository_at_a_recorded_path_is_never_the_old_ones_project() {
        let (_dir, table) = table();
        assert_eq!(
            table.digest_for(b"/w/alpha", ALPHA, None, shared(FIRST), || false),
            ALPHA
        );
        let fresh = table.digest_for(b"/w/alpha", ALPHA, None, shared(OTHER), || true);
        assert_ne!(fresh, ALPHA);
        assert_eq!(fresh.len(), 64);
        assert_eq!(
            table.digest_for(b"/w/alpha", ALPHA, None, shared(OTHER), || true),
            fresh
        );
        // The first repository, checked out again elsewhere, still finds its rows.
        assert_eq!(
            table.digest_for(b"/w/gamma", BETA, None, shared(FIRST), || false),
            ALPHA
        );
    }

    /// A checkout with rows of its own that is moved into the place of another keeps its own project.
    #[test]
    fn a_checkout_moved_into_the_place_of_another_keeps_its_own_rows() {
        let (_dir, table) = table();
        assert_eq!(
            table.digest_for(b"/w/first", ALPHA, None, shared(FIRST), || false),
            ALPHA
        );
        assert_eq!(
            table.digest_for(b"/w/second", BETA, None, shared(OTHER), || false),
            BETA
        );
        assert_eq!(
            table.digest_for(b"/w/first", ALPHA, None, shared(OTHER), || true),
            BETA
        );
    }

    /// A directory that is no repository goes by its path, and keeps its project once it becomes one. A repository
    /// that cannot be read now goes by its path as well, so a `git` that fails takes no rule away.
    #[test]
    fn a_path_without_a_readable_repository_is_its_own_project() {
        let (_dir, table) = table();
        assert_eq!(
            table.digest_for(b"/w/plain", ALPHA, None, || None, || false),
            ALPHA
        );
        assert_eq!(
            table.digest_for(b"/w/plain", ALPHA, None, shared(FIRST), || true),
            ALPHA
        );
        assert_eq!(
            table.digest_for(b"/w/plain", ALPHA, None, || None, || true),
            ALPHA
        );
        assert_eq!(
            table.digest_for(b"/w/clone", BETA, None, shared(FIRST), || false),
            ALPHA
        );
    }

    /// By the checkout's own name, a checkout on record is its project at any path and on any branch, and its
    /// history is not read; a wrong table would read the first commit again, and lose the project where `HEAD` moved
    /// to a branch of unrelated history.
    #[test]
    fn a_checkout_on_record_is_its_project_wherever_it_stands() {
        let (_dir, table) = table();
        assert_eq!(
            table.digest_for(b"/w/before", ALPHA, Some(HERE), unshared(FIRST), || false),
            ALPHA
        );
        assert_eq!(
            table.digest_for(b"/w/after", BETA, Some(HERE), unread, || false),
            ALPHA
        );
        assert_eq!(
            table.digest_for(b"/w/before", ALPHA, Some(HERE), unread, || true),
            ALPHA
        );
    }

    /// By the checkout's own name alone, two repositories of one first commit are two projects: a second clone, a
    /// fork, a copy of a template. One that is cloned again at its path keeps the path's project, and another
    /// repository there does not get it.
    #[test]
    fn by_its_own_name_alone_a_checkout_shares_no_project_with_another_of_its_first_commit() {
        let (_dir, table) = table();
        assert_eq!(
            table.digest_for(b"/w/up", ALPHA, Some(HERE), unshared(FIRST), || false),
            ALPHA
        );
        assert_eq!(
            table.digest_for(b"/w/fork", BETA, Some(THERE), unshared(FIRST), || false),
            BETA
        );
        let again = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
        assert_eq!(
            table.digest_for(b"/w/up", ALPHA, Some(again), unshared(FIRST), || true),
            ALPHA
        );
        let other = "ffffffffffffffffffffffffffffffff";
        let fresh = table.digest_for(b"/w/up", ALPHA, Some(other), unshared(OTHER), || true);
        assert_ne!(fresh, ALPHA);
        assert_eq!(
            table.digest_for(b"/w/up", ALPHA, Some(other), unread, || true),
            fresh
        );
    }

    /// The name is written once into the common directory, and a linked worktree reads the same one.
    #[test]
    fn a_checkout_and_its_worktree_have_one_name() {
        let dir = tempfile::tempdir().unwrap();
        let (main, linked) = (dir.path().join("main"), dir.path().join("linked"));
        std::fs::create_dir_all(main.join(".git/worktrees/linked")).unwrap();
        std::fs::create_dir_all(&linked).unwrap();
        std::fs::write(main.join(".git/worktrees/linked/commondir"), "../..\n").unwrap();
        std::fs::write(
            linked.join(".git"),
            format!("gitdir: {}\n", main.join(".git/worktrees/linked").display()),
        )
        .unwrap();
        let name = checkout_name(&main).unwrap();
        assert_eq!(name.len(), 32);
        assert_eq!(checkout_name(&main).unwrap(), name);
        assert_eq!(checkout_name(&linked).unwrap(), name);
        assert_eq!(checkout_name(dir.path()), None);
    }

    fn run_git(dir: &Path, args: &[&str]) {
        let done = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args([
                "-c",
                "init.defaultBranch=main",
                "-c",
                "commit.gpgsign=false",
            ])
            .args(args)
            .env("GIT_AUTHOR_NAME", "test")
            .env("GIT_AUTHOR_EMAIL", "test@example.invalid")
            .env("GIT_COMMITTER_NAME", "test")
            .env("GIT_COMMITTER_EMAIL", "test@example.invalid")
            .output()
            .unwrap();
        assert!(done.status.success(), "git {args:?}: {done:?}");
    }

    /// As `git` reads them: two clones of one remote share a name, and a repository without a remote shares none,
    /// though the three have one first commit. By the first commit alone all three would share.
    #[test]
    fn clones_of_one_remote_share_a_name_and_a_repository_without_a_remote_shares_none() {
        let dir = tempfile::tempdir().unwrap();
        let [seed, one, two] = ["seed", "one", "two"].map(|name| dir.path().join(name));
        std::fs::create_dir(&seed).unwrap();
        run_git(&seed, &["init", "-q"]);
        run_git(&seed, &["commit", "-q", "--allow-empty", "-m", "first"]);
        for clone in [&one, &two] {
            run_git(
                dir.path(),
                &["clone", "-q", "seed", clone.to_str().unwrap()],
            );
        }
        let chosen = Adoption::CheckoutThenFirstCommitAndOrigin;
        let read = |root: &Path, adoption| repository(root, adoption).unwrap();
        let (first, second, alone) = (read(&one, chosen), read(&two, chosen), read(&seed, chosen));
        assert_eq!(first.first_commit, alone.first_commit);
        assert_eq!(second.first_commit, alone.first_commit);
        assert!(first.shared.is_some());
        assert_eq!(first.shared, second.shared);
        assert_eq!(alone.shared, None);
        assert_eq!(
            read(&seed, Adoption::FirstCommit).shared,
            Some(alone.first_commit)
        );
        assert!(repository(dir.path(), chosen).is_none());
    }
}
