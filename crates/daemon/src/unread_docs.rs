//! Markdown documents at the repository root or one level under `docs/`
//! that the `<project-memory>` block lists. The block holds the path and
//! the day of the last commit, not the file text.
//!
//! A file is listed when one bounded git read says the commit that gave
//! the path its current bytes is later than the project's beginning: the
//! oldest memory or named-file row still visible. A project with neither
//! lists nothing. The piece writes no row. A path the named-file recorder
//! could not store as written is not listed. At most [`MAX_LISTED`] paths
//! are listed, newest commit first. One compose reads at most
//! [`MAX_DIR_ENTRIES`] entries of the root and of `docs/` and asks history
//! about the [`HISTORY_ASK_CAP`] governed paths changed on disk last, so a
//! document past either cap is not listed. This build writes no read mark
//! and does not fence a restore.
//!
//! A pass opens the project's root once and reads through that descriptor
//! alone: it lists the root and samples each file through it, and opens
//! `docs/` beneath it to list that. A `docs` that cannot be opened so adds
//! no entry: a link, another mount, and every `docs` on a host that refuses
//! `openat2`, since that open has no fallback. The history reader opens the
//! repository at the root's path and gives a commit's time only where its
//! work tree is the directory that the pass holds. A pass lists nothing
//! where the kernel's name for the descriptor is neither the bound root nor
//! the name that the bind noted for a root that was gone then.

use std::os::fd::{AsFd as _, AsRawFd as _, OwnedFd};

use rustix::fs::OFlags;
use sha2::{Digest as _, Sha256};

use crate::canonical_memory::CanonicalMemory;
use crate::confined_path;
use crate::kernel_routes::{self, ProjectBinding};
use crate::memory_render::UNREAD_DOCS_SECTION;
use crate::named_files::changes::{self, LastChange};

/// How many paths one block lists.
pub(crate) const MAX_LISTED: usize = 3;
/// Directory entries one listing reads before it stops.
const MAX_DIR_ENTRIES: usize = 256;
/// Paths asked of git history after the directory listing is sorted.
const HISTORY_ASK_CAP: usize = 56;

/// A markdown file at the repository root or one level under `docs/` whose
/// path the named-file recorder would store as written.
pub(crate) fn is_governed_markdown(path: &str) -> bool {
    let name = match path.strip_prefix("docs/") {
        Some(rest) if !rest.contains('/') => rest,
        None if !path.contains('/') => path,
        _ => return false,
    };
    let stem = name.strip_suffix(".md").filter(|stem| !stem.is_empty());
    stem.is_some()
        && crate::named_files::is_recordable(path)
        && crate::named_files::is_stored_as_written(path)
}

/// The newest [`MAX_LISTED`] commits first, then the lesser path.
pub(crate) fn choose(mut unread: Vec<(String, i64)>) -> Vec<(String, i64)> {
    unread.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    unread.truncate(MAX_LISTED);
    unread
}

fn rows(chosen: &[(String, i64)]) -> Vec<CanonicalMemory> {
    chosen
        .iter()
        .map(|(path, commit_ms)| CanonicalMemory {
            object_id: format!("urd_{}", &digest(path)[..32]),
            category: UNREAD_DOCS_SECTION.to_owned(),
            mark: String::new(),
            content: format!("{path} (changed {})", day(*commit_ms)),
        })
        .collect()
}

/// The rows the block lists for `project` at `tip`. Empty when its root does
/// not open as the project's own ([`open_own_root`]), the tree has no
/// candidate, the project has no beginning, or no document was committed
/// after that beginning. The git read is the history reader's one wait.
pub(crate) fn lines(
    store: &kernel::KernelStore,
    project: &ProjectBinding,
    tip: i64,
    wait: &changes::PassWait,
) -> Result<Vec<CanonicalMemory>, kernel::KernelError> {
    let Some(root) = open_own_root(project) else {
        return Ok(Vec::new());
    };
    let paths = list_markdown(&root);
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let Some(began_ms) = began(store, project, tip)? else {
        return Ok(Vec::new());
    };
    let borrowed: Vec<&str> = paths.iter().map(String::as_str).collect();
    let found = changes::last_changes(
        changes::History::shared,
        project.root(),
        root.as_fd(),
        &borrowed,
        wait,
    );
    let unread = paths
        .into_iter()
        .zip(found)
        .filter_map(|(path, change)| match change {
            Some(LastChange::Committed(commit_ms)) if commit_ms > began_ms => {
                Some((path, commit_ms))
            }
            _ => None,
        })
        .collect();
    Ok(rows(&choose(unread)))
}

/// The root of `project`, opened once for all that a pass reads of it. The open follows links. `None` where the kernel's
/// name for the directory that it reached is neither the binding's root nor the name that the bind noted for a root that
/// was gone then: a link in the root's place, or above it, can lead to another project. The name is asked of the held
/// descriptor, behind the open, so a link that takes the root's place ahead of the open or behind it does not pass.
fn open_own_root(project: &ProjectBinding) -> Option<OwnedFd> {
    let root = crate::named_files::open_root(project.root())?;
    let name = std::fs::read_link(kernel_link(&root)).ok()?;
    let is_own = |own: &ProjectBinding| name == own.root();
    (is_own(project) || project.named.as_deref().is_some_and(is_own)).then_some(root)
}

/// The kernel's link to the directory that `dir` holds, wherever its path leads by now, for the thread that asks.
fn kernel_link(dir: &OwnedFd) -> String {
    format!("/proc/thread-self/fd/{}", dir.as_raw_fd())
}

fn began(
    store: &kernel::KernelStore,
    project: &ProjectBinding,
    tip: i64,
) -> Result<Option<i64>, kernel::KernelError> {
    let Some((seq, _)) = oldest_row(store, project, tip)? else {
        return Ok(None);
    };
    Ok(store.commits_recorded_at(&[seq])?.get(&seq).copied())
}

fn oldest_row(
    store: &kernel::KernelStore,
    project: &ProjectBinding,
    tip: i64,
) -> Result<Option<(i64, String)>, kernel::KernelError> {
    let mut oldest: Option<(i64, String)> = None;
    for domain in ["memory", crate::named_files::DOMAIN_ID] {
        let (_, _, rows) = kernel_routes::read::domain_decisions_in_serving_order(
            store,
            project,
            kernel::Surface::ExplicitSearch,
            tip,
            domain,
        )?;
        for row in &rows {
            let seq = row.object.created_commit_seq;
            if oldest.as_ref().is_none_or(|(held, _)| seq < *held) {
                oldest = Some((seq, row.object.object_id.clone()));
            }
        }
    }
    Ok(oldest)
}

/// The governed markdown paths of the root and of `docs/`: of the first
/// [`MAX_DIR_ENTRIES`] entries of each directory, the [`HISTORY_ASK_CAP`]
/// changed on disk last, a checkout or a pull setting that time, ties by
/// path. The set is the same from pass to pass at an unchanged tree, so the
/// history reader's kept answers serve it, and a document changed last is
/// asked about however its name sorts.
fn list_markdown(root: &OwnedFd) -> Vec<String> {
    let mut found = Vec::new();
    push_markdown(&mut found, root, "");
    let flags = OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC;
    if let Ok(docs) = confined_path::open_beneath(root.as_fd(), "docs", flags) {
        push_markdown(&mut found, &docs, "docs/");
    }
    found.sort_by(|(left, left_ms), (right, right_ms)| {
        right_ms.cmp(left_ms).then_with(|| left.cmp(right))
    });
    found.truncate(HISTORY_ASK_CAP);
    found.into_iter().map(|(path, _)| path).collect()
}

fn push_markdown(found: &mut Vec<(String, i64)>, dir: &OwnedFd, prefix: &str) {
    let Ok(entries) = std::fs::read_dir(kernel_link(dir)) else {
        return;
    };
    for entry in entries.take(MAX_DIR_ENTRIES) {
        let Some((entry, kind, name)) = entry.ok().and_then(|entry| {
            let kind = entry.file_type().ok()?;
            let name = entry.file_name().into_string().ok()?;
            Some((entry, kind, name))
        }) else {
            continue;
        };
        let path = format!("{prefix}{name}");
        if kind.is_file() && is_governed_markdown(&path) {
            // `DirEntry::metadata` does not follow a link; a governed entry
            // is a regular file here.
            let modified_ms = entry
                .metadata()
                .ok()
                .and_then(|meta| meta.modified().ok())
                .and_then(|at| at.duration_since(std::time::UNIX_EPOCH).ok())
                .map_or(0, |since| {
                    i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
                });
            found.push((path, modified_ms));
        }
    }
}

fn day(at_ms: i64) -> String {
    chrono::DateTime::from_timestamp_millis(at_ms).map_or_else(
        || "an unknown date".to_owned(),
        |at| at.format("%Y-%m-%d").to_string(),
    )
}

fn digest(text: &str) -> String {
    format!("{:x}", Sha256::digest(text.as_bytes()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustix::fs::Mode;
    use std::path::{Path, PathBuf};

    thread_local! {
        /// The directory of a test's fixtures, for a test's own open in the place of `openat2`.
        static AT: std::cell::RefCell<PathBuf> = std::cell::RefCell::default();
    }

    /// The listing of the first pass that lacks no answer of the history
    /// reader. One pass waits at most [`changes::WAIT`] for the reader and can
    /// come back without an answer, and a later pass at the same tree can have
    /// it. No clock here ends the passes: a reader that never answers leaves
    /// the test to the time limit of the job that runs it.
    fn listing_past_partial_passes(
        store: &kernel::KernelStore,
        project: &ProjectBinding,
        tip: i64,
    ) -> Vec<CanonicalMemory> {
        loop {
            let wait = changes::PassWait::default();
            let listed = lines(store, project, tip, &wait).unwrap();
            if !wait.lacks_an_answer() {
                return listed;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    #[test]
    fn a_secret_name_is_not_governed_and_three_lines_is_the_cap() {
        let secret = format!("sk-ant-api03-{}.md", "A1b2C3d4E5f6G7h8".repeat(6));
        assert!(!is_governed_markdown(&secret));
        assert!(is_governed_markdown("NOTES.md"));
        assert!(is_governed_markdown("docs/plan.md"));
        assert!(is_governed_markdown("docs/c++-guide.md"));
        assert!(is_governed_markdown("@scope.md"));
        assert!(!is_governed_markdown("docs/sub/plan.md"));
        let unread = vec![
            ("a.md".to_owned(), 1),
            ("b.md".to_owned(), 4),
            ("c.md".to_owned(), 3),
            ("d.md".to_owned(), 2),
        ];
        let chosen = choose(unread);
        assert_eq!(chosen.len(), 3);
        assert_eq!(chosen[0].0, "b.md");
        assert_eq!(chosen[1].0, "c.md");
        assert_eq!(chosen[2].0, "d.md");
    }

    /// A project with no memory or named-file row lists nothing, even when
    /// a governed document is in the tree.
    #[test]
    fn a_project_with_no_row_lists_nothing() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("NOTES.md"), "x\n").unwrap();
        let store_dir = tempfile::tempdir().unwrap();
        let store = kernel::KernelStore::open(store_dir.path()).unwrap();
        let project = ProjectBinding::new(dir.path());
        let tip = store.tip().unwrap();
        assert!(
            lines(&store, &project, tip, &changes::PassWait::default())
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn changed_docs_lists_only_root_files_when_openat2_is_refused() {
        use crate::confined_path::with_test_openat2;

        let dir = tempfile::tempdir().unwrap();
        let (_store_dir, store, project) = bound(dir.path());
        let files = [
            ("Guide.md", "Root convention.\n"),
            ("docs/Details.md", "Details.\n"),
        ];
        commit_later(dir.path(), &files);
        let candidates = list_markdown(&open_own_root(&project).unwrap());

        let tip = store.tip().unwrap();
        let root = crate::named_files::open_root(project.root()).unwrap();
        let strict = rustix::fs::openat2(
            &root,
            "docs/Details.md",
            OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
            Mode::empty(),
            crate::confined_path::RESOLVE,
        );
        match strict {
            Ok(_) => {
                assert_eq!(candidates.len(), 2);
                assert!(candidates.iter().any(|path| path == "docs/Details.md"));
                let listed = listing_past_partial_passes(&store, &project, tip);
                let paths: Vec<Option<&str>> = listed
                    .iter()
                    .map(|row| row.content.split_once(' ').map(|(path, _)| path))
                    .collect();
                assert!(
                    matches!(
                        paths.as_slice(),
                        [Some("docs/Details.md")] | [Some("Guide.md"), Some("docs/Details.md")]
                    ),
                    "{listed:?}"
                );
            }
            Err(errno) if crate::confined_path::openat2_refused(errno) => {
                eprintln!("openat2 returned {errno}; the real-opener control did not run");
                assert_eq!(candidates, ["Guide.md"]);
            }
            Err(errno) => panic!("strict open of docs/Details.md: {errno}"),
        }

        let listed = with_test_openat2(
            || Err(rustix::io::Errno::NOSYS),
            || {
                assert_eq!(
                    changes::last_changes(
                        changes::History::shared,
                        project.root(),
                        root.as_fd(),
                        &["docs/Details.md"],
                        &changes::PassWait::default(),
                    ),
                    [None],
                    "the refused open samples no docs/Details.md",
                );
                listing_past_partial_passes(&store, &project, tip)
            },
        );
        assert_eq!(listed.len(), 1, "{listed:?}");
        assert!(listed[0].content.starts_with("Guide.md "), "{listed:?}");
    }

    /// A route bound to `root` in a store of its own, with a beginning.
    fn bound(root: &Path) -> (tempfile::TempDir, kernel::KernelStore, ProjectBinding) {
        let store_dir = tempfile::tempdir().unwrap();
        let store = kernel::KernelStore::open(store_dir.path()).unwrap();
        let project = ProjectBinding::new(root);
        kernel_routes::project::tests::lay(&store, &project, &[("noted", None, "Noted.")]);
        (store_dir, store, project)
    }

    /// Makes `root` a repository that holds `files`, committed a day from now: later than any beginning here.
    fn commit_later(root: &Path, files: &[(&str, &str)]) {
        use crate::named_files::change_fixtures::{check_out, commit, repository_at};
        let tomorrow = chrono::Utc::now().timestamp() + 86_400;
        let head = commit(&repository_at(root), tomorrow, &[], files);
        check_out(root, head, files);
    }

    /// Rejects a pass that opens the root by its path and lists what it finds there, and a check of the root behind the
    /// question to the history.
    #[test]
    fn a_link_in_the_roots_place_lists_nothing_of_what_it_names() {
        let dir = tempfile::tempdir().unwrap();
        let [root, away, other] = ["project", "away", "other"].map(|name| dir.path().join(name));
        commit_later(&root, &[("Own.md", "Own.\n")]);
        commit_later(&other, &[("Other.md", "Other.\n")]);
        let (_store_dir, store, project) = bound(&root);
        let tip = store.tip().unwrap();

        std::fs::rename(&root, &away).unwrap();
        std::os::unix::fs::symlink(&other, &root).unwrap();
        let wait = changes::PassWait::default();
        let listed = lines(&store, &project, tip, &wait).unwrap();
        assert!(listed.is_empty(), "{listed:?}");
        // A HEAD that is a pipe gives the history reader no answer, so a pass that asks it lacks one.
        let head = other.join(".git/HEAD");
        std::fs::remove_file(&head).unwrap();
        rustix::fs::mkfifoat(rustix::fs::CWD, &head, Mode::RUSR | Mode::WUSR).unwrap();
        assert!(lines(&store, &project, tip, &wait).unwrap().is_empty());
        assert!(!wait.lacks_an_answer(), "the history was asked");

        std::fs::remove_file(&root).unwrap();
        std::fs::rename(&away, &root).unwrap();
        let listed = listing_past_partial_passes(&store, &project, tip);
        assert!(
            matches!(listed.as_slice(), [row] if row.content.starts_with("Own.md ")),
            "{listed:?}"
        );
    }

    /// Rejects a check of the root's path ahead of an open by it: the exchanges between the two pass that check. Each
    /// exchange is one rename, so the path always leads to one of the two directories.
    #[test]
    fn an_exchange_of_the_root_never_returns_the_other_project() {
        use rustix::fs::{CWD, RenameFlags, fstat, renameat_with};
        use rustix::io::Errno;
        let dir = tempfile::tempdir().unwrap();
        let [root, spare, other] = ["project", "spare", "other"].map(|name| dir.path().join(name));
        std::fs::create_dir(&root).unwrap();
        std::fs::create_dir(&other).unwrap();
        std::os::unix::fs::symlink(&other, &spare).unwrap();
        let exchange = || renameat_with(CWD, &root, CWD, &spare, RenameFlags::EXCHANGE);
        match exchange() {
            Ok(()) => exchange().unwrap(),
            Err(errno @ (Errno::INVAL | Errno::NOSYS | Errno::PERM | Errno::OPNOTSUPP)) => {
                eprintln!(
                    "the file system answered an exchange with {errno}; the test did not run"
                );
                return;
            }
            Err(errno) => panic!("an exchange of the root and a link: {errno}"),
        }
        let project = ProjectBinding::new(&root);
        let own = fstat(open_own_root(&project).unwrap()).unwrap().st_ino;
        let is_own = |root: OwnedFd| fstat(root).is_ok_and(|status| status.st_ino == own);
        let ended = std::sync::atomic::AtomicBool::new(false);
        let relaxed = std::sync::atomic::Ordering::Relaxed;
        std::thread::scope(|scope| {
            let exchanges = scope.spawn(|| {
                while !ended.load(relaxed) {
                    exchange().unwrap();
                }
            });
            let (mut opened, mut refused, mut only_own) = (0, 0, true);
            let is_short = |opened, refused| opened < 2_000 || refused < 2_000;
            while only_own
                && is_short(opened, refused)
                && opened + refused < 2_000_000
                && !exchanges.is_finished()
            {
                match open_own_root(&project) {
                    Some(root) => (opened, only_own) = (opened + 1, is_own(root)),
                    None => refused += 1,
                }
            }
            ended.store(true, relaxed);
            assert!(
                only_own && !is_short(opened, refused),
                "opened {opened}, refused {refused}, the project's own alone: {only_own}"
            );
        });
    }

    /// Rejects a pass that opens the root's path once more for its samples: the root is exchanged for a link behind the
    /// open of its listing.
    #[test]
    fn a_link_that_takes_the_roots_place_amid_a_pass_lists_nothing_of_what_it_names() {
        let dir = tempfile::tempdir().unwrap();
        let [root, away, other] = ["project", "away", "other"].map(|name| dir.path().join(name));
        commit_later(&root, &[("Same.md", "Own.\n")]);
        commit_later(&other, &[("Same.md", "Other.\n")]);
        let (_store_dir, store, project) = bound(&root);
        let tip = store.tip().unwrap();
        AT.set(dir.path().to_owned());
        // An empty listing shows something only of a pass that the history answered. No clock ends the passes.
        loop {
            let wait = changes::PassWait::default();
            let listed = crate::confined_path::with_test_openat2(
                || {
                    let [root, away, other] =
                        ["project", "away", "other"].map(|name| AT.with_borrow(|at| at.join(name)));
                    if !away.exists() {
                        std::fs::rename(&root, &away).unwrap();
                        std::os::unix::fs::symlink(&other, &root).unwrap();
                    }
                    Err(rustix::io::Errno::NOSYS)
                },
                || lines(&store, &project, tip, &wait).unwrap(),
            );
            assert!(root.is_symlink(), "the root was exchanged");
            assert!(listed.is_empty(), "{listed:?}");
            if !wait.lacks_an_answer() {
                break;
            }
            std::fs::remove_file(&root).unwrap();
            std::fs::rename(&away, &root).unwrap();
        }
    }

    /// Rejects a listing of `docs` by its path behind an open of it beneath the root.
    #[test]
    fn docs_is_listed_through_the_descriptor_that_was_opened() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["docs", "held"] {
            std::fs::create_dir(dir.path().join(name)).unwrap();
        }
        std::fs::write(dir.path().join("docs/Path.md"), "Path.\n").unwrap();
        std::fs::write(dir.path().join("held/Held.md"), "Held.\n").unwrap();
        AT.set(dir.path().to_owned());
        let root = open_own_root(&ProjectBinding::new(dir.path())).unwrap();
        let listed = crate::confined_path::with_test_openat2(
            || {
                let held = AT.with_borrow(|at| at.join("held"));
                rustix::fs::open(&held, OFlags::RDONLY | OFlags::DIRECTORY, Mode::empty())
            },
            || list_markdown(&root),
        );
        assert_eq!(listed, ["docs/Held.md"]);
    }

    /// Rejects an open of the root for reading, which such a root refuses.
    #[test]
    fn a_root_that_can_be_searched_and_not_read_lists_its_docs() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        commit_later(&root, &[("docs/Doc.md", "Doc.\n")]);
        let (_store_dir, store, project) = bound(&root);
        let set_mode = |mode| {
            std::fs::set_permissions(&root, std::fs::Permissions::from_mode(mode)).unwrap();
        };
        let held = crate::named_files::open_root(&root).unwrap();
        let docs = confined_path::open_beneath(held.as_fd(), "docs", OFlags::PATH);
        set_mode(0o300);
        if std::fs::read_dir(&root).is_ok() || docs.is_err() {
            set_mode(0o700);
            eprintln!("this user reads every directory, or the host refuses openat2");
            return;
        }
        let tip = store.tip().unwrap();
        let listed = listing_past_partial_passes(&store, &project, tip);
        set_mode(0o700);
        assert!(
            matches!(listed.as_slice(), [row] if row.content.starts_with("docs/Doc.md ")),
            "{listed:?}"
        );
    }

    /// Rejects a listing that follows a link at `docs`.
    #[test]
    fn a_docs_that_is_a_link_adds_no_entry() {
        let dir = tempfile::tempdir().unwrap();
        let [guide, notes] = ["Guide.md", "notes/Note.md"].map(|name| dir.path().join(name));
        std::fs::create_dir(dir.path().join("notes")).unwrap();
        std::fs::write(guide, "Guide.\n").unwrap();
        std::fs::write(notes, "Note.\n").unwrap();
        std::os::unix::fs::symlink("notes", dir.path().join("docs")).unwrap();
        let root = open_own_root(&ProjectBinding::new(dir.path())).unwrap();
        assert_eq!(list_markdown(&root), ["Guide.md"]);
    }

    /// Rejects a refusal of every root whose spelling ever led through a link, and of a root that was gone at the bind;
    /// and, by a link that takes the place of the directory above the root, a refusal of a link at the root alone.
    #[test]
    fn a_root_reached_through_a_link_lists_and_so_does_one_made_anew() {
        for stands_at_the_bind in [true, false] {
            for through_a_link in [true, false] {
                let dir = tempfile::tempdir().unwrap();
                let at = dir.path().canonicalize().unwrap();
                let [real, link, elsewhere] =
                    ["real", "link", "elsewhere"].map(|name| at.join(name));
                commit_later(&elsewhere.join("project"), &[("Other.md", "Other.\n")]);
                std::fs::create_dir(&real).unwrap();
                std::os::unix::fs::symlink(&real, &link).unwrap();
                let root = if through_a_link { &link } else { &real }.join("project");
                if stands_at_the_bind {
                    std::fs::create_dir(&root).unwrap();
                }
                let (_store_dir, store, project) = bound(&root);
                let is_named = !stands_at_the_bind && through_a_link;
                assert_eq!(project.named.is_some(), is_named);
                commit_later(&root, &[("Own.md", "Own.\n")]);
                let tip = store.tip().unwrap();
                let listed = listing_past_partial_passes(&store, &project, tip);
                assert!(
                    matches!(listed.as_slice(), [row] if row.content.starts_with("Own.md ")),
                    "stands {stands_at_the_bind}, link {through_a_link}: {listed:?}"
                );

                std::fs::rename(&real, at.join("away")).unwrap();
                std::os::unix::fs::symlink(&elsewhere, &real).unwrap();
                let wait = changes::PassWait::default();
                let listed = lines(&store, &project, tip, &wait).unwrap();
                assert!(listed.is_empty() && !wait.lacks_an_answer(), "{listed:?}");
            }
        }
    }

    /// Rejects a look at `docs` that is followed by a listing by its path, and an open of `docs` with no confinement.
    #[test]
    fn a_docs_that_cannot_be_opened_beneath_the_root_pushes_no_root_document_out() {
        let dir = tempfile::tempdir().unwrap();
        let (_store_dir, store, project) = bound(dir.path());
        let names: Vec<String> = (0..=HISTORY_ASK_CAP)
            .map(|index| format!("docs/d{index:03}.md"))
            .collect();
        let mut files: Vec<(&str, &str)> = names.iter().map(|name| (&**name, "Doc.\n")).collect();
        files.push(("Guide.md", "Guide.\n"));
        commit_later(dir.path(), &files);
        // Every document of `docs` is changed on disk later than the root's one.
        let guide = std::fs::File::options()
            .write(true)
            .open(dir.path().join("Guide.md"))
            .unwrap();
        guide.set_modified(std::time::UNIX_EPOCH).unwrap();

        let tip = store.tip().unwrap();
        let listed = crate::confined_path::with_test_openat2(
            || Err(rustix::io::Errno::NOSYS),
            || listing_past_partial_passes(&store, &project, tip),
        );
        assert!(
            matches!(listed.as_slice(), [row] if row.content.starts_with("Guide.md ")),
            "{listed:?}"
        );
    }

    #[test]
    fn the_document_changed_last_is_asked_about_past_the_cap() {
        use crate::named_files::change_fixtures::{check_out, commit, repository_at};
        let dir = tempfile::tempdir().unwrap();
        let repo = repository_at(dir.path());
        let names: Vec<String> = (0..=HISTORY_ASK_CAP)
            .map(|index| format!("a{index:03}.md"))
            .collect();
        let early: Vec<(&str, &str)> = names.iter().map(|name| (name.as_str(), "old\n")).collect();
        let first = commit(&repo, 1_700_000_000, &[], &early);
        check_out(dir.path(), first, &early);
        let store_dir = tempfile::tempdir().unwrap();
        let store = kernel::KernelStore::open(store_dir.path()).unwrap();
        let project = ProjectBinding::new(dir.path());
        // This project begins with a named file, and those of the other tests with a memory.
        crate::named_files::record(
            &store,
            &project,
            "session",
            "noted",
            1,
            std::time::Instant::now() + std::time::Duration::from_secs(30),
        )
        .unwrap();
        let last = names.last().unwrap().as_str();
        let mut later = early.clone();
        *later.last_mut().unwrap() = (last, "new\n");
        let now_s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let second = commit(&repo, now_s + 86_400, &[first], &later);
        check_out(dir.path(), second, &[(last, "new\n")]);
        // Changed last by a minute, which a file system that keeps whole seconds tells apart too.
        let changed = std::time::SystemTime::now() + std::time::Duration::from_secs(60);
        std::fs::File::options()
            .write(true)
            .open(dir.path().join(last))
            .and_then(|file| file.set_modified(changed))
            .unwrap();
        assert!(
            list_markdown(&open_own_root(&project).unwrap())
                .iter()
                .any(|path| path == last)
        );
        let tip = store.tip().unwrap();
        let listed = listing_past_partial_passes(&store, &project, tip);
        assert!(
            matches!(listed.as_slice(), [row] if row.content.starts_with(&format!("{last} "))),
            "{listed:?}"
        );
    }
}
