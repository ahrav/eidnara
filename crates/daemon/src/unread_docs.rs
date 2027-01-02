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
//! A pass opens the project's root once and reads both directories and
//! every file through one descriptor of it: the one that the open gave, or
//! where the kernel gives that directory another name, one that the bound
//! place gives ([`own`]). It opens no link in the root's own place, and it
//! lists nothing where the opened directory is not the binding's, as where a
//! link above the root leads elsewhere. The history reader opens the
//! repository from that same directory and answers only where its work tree
//! is that directory. `docs/` is opened beneath the root: one that
//! is a link or another mount adds no path, and neither does any on a host
//! that refuses `openat2`.

use std::os::fd::{AsFd as _, AsRawFd as _, BorrowedFd, OwnedFd};
use std::os::unix::fs::MetadataExt as _;
use std::path::Path;

use rustix::fs::{Mode, OFlags};
use sha2::{Digest as _, Sha256};

use crate::canonical_memory::CanonicalMemory;
use crate::confined_path::{NamedFileAccess, open_named_file};
use crate::kernel_routes::ProjectBinding;
use crate::kernel_routes::kept_lists::{self, KeptLists};
use crate::memory_render::UNREAD_DOCS_SECTION;
use crate::named_files::changes::{self, LastChange};

/// How many paths one block lists.
pub(crate) const MAX_LISTED: usize = 3;
/// Directory entries one listing reads before it stops.
const MAX_DIR_ENTRIES: usize = 256;
/// Paths asked of git history after the directory listing is sorted.
const HISTORY_ASK_CAP: usize = 56;
/// How the root and `docs/` are held. Each is listed through the kernel's link
/// to it, so a directory that cannot be read hides its own entries alone.
const DIR_FLAGS: OFlags = OFlags::PATH
    .union(OFlags::DIRECTORY)
    .union(OFlags::NOFOLLOW)
    .union(OFlags::CLOEXEC);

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

/// The rows the block lists for `project` at `at`, the commit that the pass captured from `store`; the pass calls
/// [`kernel::KernelStore::require_incarnation`] behind its last read. Empty when the root's path leads to another
/// directory than the binding's, the tree has no candidate, the project has no beginning, or no document was committed
/// after that beginning. The git read is the history reader's one wait.
pub(crate) fn lines(
    store: &kernel::KernelStore,
    project: &ProjectBinding,
    at: kernel::CommitReadTarget,
    kept: Option<&KeptLists>,
    wait: &changes::PassWait,
) -> Result<Vec<CanonicalMemory>, kernel::KernelError> {
    let Some(root) = open_root(project) else {
        return Ok(Vec::new());
    };
    let paths = list_markdown(root.as_fd());
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let Some(began_ms) = began(store, project, at, kept)? else {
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

/// The project's root directory, opened once for a pass of the scan, of the
/// recorder of named files or of the block's lines, also where it can be
/// searched and not read. `None` where the root does not open, where the
/// kernel's name for the opened directory cannot be read, which takes the root
/// of a healthy project too, and where the directory is not the binding's
/// ([`own`]).
pub(crate) fn open_root(project: &ProjectBinding) -> Option<OwnedFd> {
    open_own_root(project, open_dir)
}

/// The project's root as `open` gives it. `None` where the opened directory
/// is not the binding's ([`own`]). The kernel's name is asked of the
/// descriptor, behind the open, so no exchange of the path changes which
/// directory the pass lists and samples.
fn open_own_root(
    project: &ProjectBinding,
    open: impl FnOnce(&Path) -> Option<OwnedFd>,
) -> Option<OwnedFd> {
    let root = open(project.root())?;
    let name = std::fs::read_link(fd_link(root.as_fd())).ok();
    own(project, root, name.as_deref())
}

/// The directory that `held` holds, where it is the binding's: the kernel names
/// it `name`, and that is the place where the bind found the root's directory to
/// lie. The kernel can name it otherwise, as under a directory that folds the
/// case of letters. It is the root's too where that place leads to it through
/// no link, and is then taken as that path gives it, since another mount can
/// show the same directory with other files. A host that refuses `openat2` does
/// not say so. `None` where the bind found no such place.
fn own(project: &ProjectBinding, held: OwnedFd, name: Option<&Path>) -> Option<OwnedFd> {
    let (place, name) = (project.place.as_deref()?, name?);
    if name == place {
        return Some(held);
    }
    let inode = |dir: &OwnedFd| rustix::fs::fstat(dir).map(|at| (at.st_dev, at.st_ino));
    let there = crate::confined_path::open_through_no_link(place, DIR_FLAGS).ok()?;
    (inode(&there).ok()? == inode(&held).ok()?).then_some(there)
}

/// Opens the directory at `root`, and no link that has taken its place. A
/// trailing `/` or `/.` would have the kernel follow that link, and is dropped.
fn open_dir(root: &Path) -> Option<OwnedFd> {
    rustix::fs::open(root.components().as_path(), DIR_FLAGS, Mode::empty()).ok()
}

/// The kernel's own link to the directory that `dir` holds, whatever stands at
/// that directory's path by now. It names that directory while `dir` is open,
/// for the thread that holds it: a thread can have a descriptor table of its own.
pub(crate) fn fd_link(dir: BorrowedFd<'_>) -> String {
    format!("/proc/thread-self/fd/{}", dir.as_raw_fd())
}

fn began(
    store: &kernel::KernelStore,
    project: &ProjectBinding,
    at: kernel::CommitReadTarget,
    kept: Option<&KeptLists>,
) -> Result<Option<i64>, kernel::KernelError> {
    let Some((seq, _)) = oldest_row(store, project, at, kept)? else {
        return Ok(None);
    };
    Ok(store.commits_recorded_at(&[seq])?.get(&seq).copied())
}

fn oldest_row(
    store: &kernel::KernelStore,
    project: &ProjectBinding,
    at: kernel::CommitReadTarget,
    kept: Option<&KeptLists>,
) -> Result<Option<(i64, String)>, kernel::KernelError> {
    let mut oldest: Option<(i64, String)> = None;
    for domain in ["memory", crate::named_files::DOMAIN_ID] {
        let surface = kernel::Surface::ExplicitSearch;
        let rows = kept_lists::decisions(kept, store, project, surface, at, domain)?;
        for row in rows.iter() {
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
/// path. One that does not open for reading under the confinement beneath
/// the root, which no sample could read, takes no place. The set is the same from pass to pass at an unchanged tree, so the
/// history reader's kept answers serve it, and a document changed last is
/// asked about however its name sorts.
fn list_markdown(root: BorrowedFd<'_>) -> Vec<String> {
    let mut found = Vec::new();
    push_markdown(&mut found, root, "");
    if let Ok(docs) = crate::confined_path::open_beneath(root, "docs", DIR_FLAGS) {
        push_markdown(&mut found, docs.as_fd(), "docs/");
    }
    found.sort_by(|(left, left_ms), (right, right_ms)| {
        right_ms.cmp(left_ms).then_with(|| left.cmp(right))
    });
    let paths = found.into_iter().map(|(path, _)| path);
    let opens = |path: &String| open_named_file(root, path, NamedFileAccess::Read).is_ok();
    paths.filter(opens).take(HISTORY_ASK_CAP).collect()
}

fn push_markdown(found: &mut Vec<(String, i64)>, dir: BorrowedFd<'_>, prefix: &str) {
    let Ok(entries) = std::fs::read_dir(fd_link(dir)) else {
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
        // `DirEntry::metadata` does not follow a link; a governed entry is a
        // regular file here.
        if kind.is_file()
            && is_governed_markdown(&path)
            && let Ok(meta) = entry.metadata()
        {
            let ms = meta.mtime_nsec() / 1_000_000;
            let modified_ms = meta.mtime().saturating_mul(1_000).saturating_add(ms);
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
    use std::os::unix::fs::symlink;

    /// How long a test repeats a pass for the history reader's answers. A
    /// pass waits [`changes::WAIT`] itself, and a machine at work can need
    /// longer; this time ends only a run whose reader does not answer.
    const AMPLE: std::time::Duration = std::time::Duration::from_secs(300);

    /// One pass waits at most [`changes::WAIT`] for the history reader and can
    /// come back without an answer for a file it asked about, which is a
    /// valid pass. A later pass at the same tree gets the answer that the
    /// reader kept. The helper repeats the pass until the reader has answered
    /// for every file asked about and returns that pass's listing; behind
    /// [`AMPLE`] it returns the listing of a pass that lacked an answer.
    fn listing_past_partial_passes(
        store: &kernel::KernelStore,
        project: &ProjectBinding,
        at: kernel::CommitReadTarget,
    ) -> Vec<CanonicalMemory> {
        let read_by = std::time::Instant::now() + AMPLE;
        loop {
            let wait = changes::PassWait::default();
            let listed = lines(store, project, at, None, &wait).unwrap();
            if !wait.lacks_an_answer() || std::time::Instant::now() >= read_by {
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
        let at = store.capture_commit_read_target().unwrap();
        assert!(
            lines(&store, &project, at, None, &changes::PassWait::default())
                .unwrap()
                .is_empty()
        );
    }

    /// The project's beginning behind two kept lists is that of a fresh read, where the older row is the `memory` domain's
    /// and where it is the `named-files` domain's.
    #[test]
    fn the_beginning_behind_two_kept_lists_is_that_of_a_fresh_read() {
        use crate::kernel_route_fixtures as fixtures;
        for file_first in [true, false] {
            let store_dir = tempfile::tempdir().unwrap();
            let store = kernel::KernelStore::open(store_dir.path()).unwrap();
            let project = ProjectBinding::new(std::path::Path::new("/work/app"));
            let file = || {
                let by = std::time::Instant::now() + std::time::Duration::from_secs(2);
                crate::named_files::record(&store, &project, "session", "seen.txt", 1, by).unwrap();
            };
            let rule = || {
                let commit = store.commit(fixtures::intent("rule"), |envelope| {
                    let scope = project.scope_spec("memory");
                    let id = &scope.scope_id;
                    let spec =
                        fixtures::memory_decision_spec("rule", id, "PROJECT_RULES", "A rule.");
                    fixtures::ensure_domain(envelope, "memory")?;
                    // The record of the file has inserted the scope of the project.
                    if !file_first {
                        envelope.insert_scope(scope)?;
                    }
                    envelope.insert_decision(spec)?;
                    fixtures::verify_decision(envelope, "rule")?;
                    Ok(String::new())
                });
                commit.unwrap();
            };
            if file_first {
                file();
                rule();
            } else {
                rule();
                file();
            }
            let at = store.capture_commit_read_target().unwrap();
            let kept = KeptLists::default();
            let oldest = |kept| oldest_row(&store, &project, at, kept).unwrap();
            let (seq, id) = oldest(None).unwrap();
            assert_eq!(id == "rule", !file_first);
            for replays in [0, 2] {
                assert_eq!(oldest(Some(&kept)), Some((seq, id.clone())));
                assert_eq!(kept.replays(), replays);
            }
        }
    }

    /// The record of a file that is kept for one person begins the list for that person alone, also where her read has
    /// filled the kept lists.
    #[test]
    fn a_persons_record_of_a_file_begins_no_other_readers_list() {
        let store_dir = tempfile::tempdir().unwrap();
        let store = kernel::KernelStore::open(store_dir.path()).unwrap();
        let project = ProjectBinding::new(std::path::Path::new("/work/app"));
        let read_by = |who| project.clone().read_by(who);
        let by = std::time::Instant::now() + std::time::Duration::from_secs(2);
        let hers = read_by(Some("alice"));
        crate::named_files::record(&store, &hers, "session", "seen.txt", 1, by).unwrap();
        let at = store.capture_commit_read_target().unwrap();
        let kept = KeptLists::default();
        for kept in [None, Some(&kept)] {
            let begins = |who| {
                oldest_row(&store, &read_by(who), at, kept)
                    .unwrap()
                    .is_some()
            };
            let [hers, his, nobodys] = [Some("alice"), Some("bob"), None].map(begins);
            assert_eq!((hers, his, nobodys), (true, false, false));
        }
        // Her read filled both lists, and is answered from them.
        assert_eq!(kept.replays(), 0);
        assert!(
            oldest_row(&store, &hers, at, Some(&kept))
                .unwrap()
                .is_some()
        );
        assert_eq!(kept.replays(), 2);
    }

    #[test]
    fn changed_docs_lists_only_root_files_when_openat2_is_refused() {
        use crate::confined_path::with_test_openat2;
        use crate::named_files::change_fixtures::{check_out, commit, repository_at};
        use rustix::fs::{Mode, OFlags};

        let dir = tempfile::tempdir().unwrap();
        let store_dir = tempfile::tempdir().unwrap();
        let store = kernel::KernelStore::open(store_dir.path()).unwrap();
        let project = ProjectBinding::new(dir.path());
        crate::named_files::record(
            &store,
            &project,
            "session",
            "seen.txt",
            1,
            std::time::Instant::now() + std::time::Duration::from_secs(2),
        )
        .unwrap();

        let repo = repository_at(dir.path());
        let files = [
            ("Guide.md", "Root convention.\n"),
            ("docs/Details.md", "Details.\n"),
        ];
        let now_s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let head = commit(&repo, now_s + 86_400, &[], &files);
        check_out(dir.path(), head, &files);
        let candidates = list_markdown(open_own_root(&project, open_dir).unwrap().as_fd());

        let at = store.capture_commit_read_target().unwrap();
        let root = open_root(&project).unwrap();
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
                let listed = listing_past_partial_passes(&store, &project, at);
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
                assert_eq!(candidates, ["Guide.md"]);
                eprintln!("openat2 returned {errno}; the real-opener control did not run");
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
                listing_past_partial_passes(&store, &project, at)
            },
        );
        assert_eq!(listed.len(), 1, "{listed:?}");
        assert!(listed[0].content.starts_with("Guide.md "), "{listed:?}");
    }

    /// Sets when `file` changed on disk, in seconds from 1970.
    fn aged(file: &Path, at_s: i64) {
        let by = std::time::Duration::from_secs(at_s.unsigned_abs());
        let epoch = std::time::UNIX_EPOCH;
        let at = if at_s < 0 { epoch - by } else { epoch + by };
        let file = std::fs::File::options().write(true).open(file).unwrap();
        file.set_modified(at).unwrap();
    }

    /// A store and the project of `root` with a beginning in it.
    fn begun(root: &Path) -> (tempfile::TempDir, kernel::KernelStore, ProjectBinding) {
        let store_dir = tempfile::tempdir().unwrap();
        let store = kernel::KernelStore::open(store_dir.path()).unwrap();
        let project = ProjectBinding::new(root);
        let by = std::time::Instant::now() + std::time::Duration::from_secs(2);
        crate::named_files::record(&store, &project, "session", "seen.txt", 1, by).unwrap();
        (store_dir, store, project)
    }

    /// Makes `root` a repository whose HEAD holds `name`, committed a day from now.
    fn repository_with(root: &Path, name: &str) {
        use crate::named_files::change_fixtures::{check_out, commit, repository_at};
        std::fs::create_dir_all(root).unwrap();
        let files = [(name, "Made up.\n")];
        let tomorrow = chrono::Utc::now().timestamp() + 86_400;
        let head = commit(&repository_at(root), tomorrow, &[], &files);
        check_out(root, head, &files);
    }

    #[test]
    fn a_link_in_the_roots_place_lists_nothing_of_what_it_names() {
        let dir = tempfile::tempdir().unwrap();
        let (root, other) = (dir.path().join("own"), dir.path().join("other"));
        repository_with(&root, "Own.md");
        repository_with(&other, "Other.md");
        let (_store_dir, store, project) = begun(&root);
        let at = store.capture_commit_read_target().unwrap();
        std::fs::rename(&root, dir.path().join("moved")).unwrap();
        symlink(&other, &root).unwrap();
        let passes = || {
            let wait = changes::PassWait::default();
            let listed = lines(&store, &project, at, None, &wait).unwrap();
            assert!(listed.is_empty(), "{listed:?}");
            assert!(!wait.lacks_an_answer(), "the history was asked");
        };
        passes();

        // With a pipe that nobody writes as its HEAD, a question about the
        // other repository would get no answer, which a pass's wait shows.
        let head = other.join(".git/HEAD");
        std::fs::remove_file(&head).unwrap();
        rustix::fs::mkfifoat(rustix::fs::CWD, &head, Mode::RUSR | Mode::WUSR).unwrap();
        passes();
        let wait = changes::PassWait::default();
        let opened = std::fs::File::open(&other).unwrap();
        changes::last_changes(|| None, &other, opened.as_fd(), &["Other.md"], &wait);
        assert!(wait.lacks_an_answer(), "a question shows in the wait");
    }

    /// The root is exchanged for a link while a pass opens `docs`, behind the
    /// listing of the root. The pass goes on in the directory that it holds and
    /// lists the root's own document by its own history. Rejects an unchecked
    /// second open of the root by its path for the samples, which reads the
    /// other repository's bytes, or for the history.
    #[test]
    fn a_root_exchanged_during_the_pass_lists_nothing_of_the_other_repository() {
        thread_local! {
            static EXCHANGED_IN: std::cell::RefCell<std::path::PathBuf> = std::cell::RefCell::default();
        }
        let dir = tempfile::tempdir().unwrap();
        let (root, other) = (dir.path().join("own"), dir.path().join("other"));
        EXCHANGED_IN.set(dir.path().to_owned());
        repository_with(&root, "Guide.md");
        repository_with(&other, "Guide.md");
        std::fs::write(other.join("Guide.md"), "Other.\n").unwrap();
        let (_store_dir, store, project) = begun(&root);
        let at = store.capture_commit_read_target().unwrap();
        let read_by = std::time::Instant::now() + AMPLE;
        while std::time::Instant::now() < read_by {
            let wait = changes::PassWait::default();
            let listed = crate::confined_path::with_test_openat2(
                || {
                    let dir = EXCHANGED_IN.with_borrow(Clone::clone);
                    // Only a pass's first refused open finds the directory to move.
                    if std::fs::rename(dir.join("own"), dir.join("moved")).is_ok() {
                        symlink(dir.join("other"), dir.join("own")).unwrap();
                    }
                    Err(rustix::io::Errno::NOSYS)
                },
                || lines(&store, &project, at, None, &wait).unwrap(),
            );
            assert_eq!(std::fs::read_link(&root).unwrap(), other);
            if !wait.lacks_an_answer() {
                assert!(
                    matches!(listed.as_slice(), [row] if row.content.starts_with("Guide.md ")),
                    "{listed:?}"
                );
                return;
            }
            assert!(listed.is_empty(), "{listed:?}");
            std::fs::remove_file(&root).unwrap();
            std::fs::rename(dir.path().join("moved"), &root).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        panic!("the history answered no pass");
    }

    /// The root is exchanged for the other directory through a link above it
    /// ahead of the open, and is back in its place behind it. Rejects a look at
    /// the root's path on either side of the open.
    #[test]
    fn a_root_exchanged_during_the_open_is_not_taken() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        std::fs::create_dir_all(at("above/own")).unwrap();
        std::fs::create_dir_all(at("second/own")).unwrap();
        let project = ProjectBinding::new(&at("above/own"));
        let exchanged = open_own_root(&project, |root| {
            std::fs::rename(at("above"), at("moved")).unwrap();
            symlink(at("second"), at("above")).unwrap();
            let opened = std::fs::File::from(open_dir(root).unwrap());
            std::fs::remove_file(at("above")).unwrap();
            std::fs::rename(at("moved"), at("above")).unwrap();
            let second = std::fs::metadata(at("second/own")).unwrap();
            assert_eq!(opened.metadata().unwrap().ino(), second.ino());
            Some(opened.into())
        });
        assert!(exchanged.is_none());
        assert!(open_own_root(&project, open_dir).is_some());

        symlink(at("second/own"), at("link")).unwrap();
        assert!(open_dir(&at("link")).is_none(), "a link is not opened");
    }

    /// Rejects an open of the root for reading, which loses the documents of a
    /// `docs` that can be listed.
    #[test]
    fn a_root_that_cannot_be_listed_still_lists_its_docs() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        repository_with(dir.path(), "docs/Plan.md");
        let (_store_dir, store, project) = begun(dir.path());
        let mode = |bits| {
            let bits = std::fs::Permissions::from_mode(bits);
            std::fs::set_permissions(dir.path(), bits).unwrap();
        };
        mode(0o300);
        let root = open_dir(dir.path()).unwrap();
        let docs = crate::confined_path::open_beneath(root.as_fd(), "docs", DIR_FLAGS);
        let refused = docs.is_err_and(crate::confined_path::openat2_refused);
        if refused || std::fs::read_dir(dir.path()).is_ok() {
            mode(0o700);
            eprintln!(
                "the host refuses openat2, or this user lists any directory; nothing was shown"
            );
            return;
        }
        let at = store.capture_commit_read_target().unwrap();
        let listed = listing_past_partial_passes(&store, &project, at);
        mode(0o700);
        assert!(
            matches!(listed.as_slice(), [row] if row.content.starts_with("docs/Plan.md ")),
            "{listed:?}"
        );
    }

    /// A root reached through a link above it at the bind lists, and so does
    /// one whose directory was gone at the bind and is made anew. Where that
    /// link then leads to another repository, a root bound by that spelling
    /// opens no more, and a pass lists nothing. Rejects a refusal of every path
    /// that ever held a link, a check that takes any directory for a root that
    /// was gone, and a pass that makes no check.
    #[test]
    fn a_root_reached_through_a_link_above_it_lists() {
        for gone_at_the_bind in [false, true] {
            let dir = tempfile::tempdir().unwrap();
            let (real, spelled) = (dir.path().join("real/own"), dir.path().join("above/own"));
            std::fs::create_dir(dir.path().join("real")).unwrap();
            symlink(dir.path().join("real"), dir.path().join("above")).unwrap();
            if !gone_at_the_bind {
                std::fs::create_dir(&real).unwrap();
            }
            let (_store_dir, store, project) = begun(&spelled);
            assert_eq!(project.named.is_some(), gone_at_the_bind);
            repository_with(&real, "Own.md");
            let at = store.capture_commit_read_target().unwrap();
            let listed = listing_past_partial_passes(&store, &project, at);
            assert!(
                matches!(listed.as_slice(), [row] if row.content.starts_with("Own.md ")),
                "{listed:?}"
            );

            repository_with(&dir.path().join("second/own"), "Other.md");
            std::fs::remove_file(dir.path().join("above")).unwrap();
            symlink(dir.path().join("second"), dir.path().join("above")).unwrap();
            let opened = open_own_root(&project, open_dir);
            assert_eq!(opened.is_none(), gone_at_the_bind);
            if gone_at_the_bind {
                let wait = changes::PassWait::default();
                let listed = lines(&store, &project, at, None, &wait).unwrap();
                assert!(listed.is_empty(), "{listed:?}");
                assert!(!wait.lacks_an_answer(), "the history was asked");
            }
        }
    }

    /// A root whose own entry is a link to a directory that is gone at the
    /// bind has no name noted, spelled plainly and under a link above it. Once
    /// that directory is made the root is still not taken, however the spelling
    /// ends, and a binding taken anew gets it. Rejects a bind that notes the
    /// link's target as the second name, one that notes a name for every root
    /// under a link, and an open that follows the link for a trailing slash.
    #[test]
    fn a_root_that_is_a_link_to_a_gone_directory_is_not_taken_once_it_is_made() {
        for spelled in ["plain/own", "above/own"] {
            let dir = tempfile::tempdir().unwrap();
            let at = |name: &str| dir.path().join(name);
            std::fs::create_dir(at("plain")).unwrap();
            symlink(at("plain"), at("above")).unwrap();
            symlink(at("target"), at("plain/own")).unwrap();
            let project = ProjectBinding::new(&at(spelled));
            assert!(project.named.is_none(), "{spelled}");
            std::fs::create_dir(at("target")).unwrap();
            assert!(open_root(&project).is_none(), "{spelled}");
            for end in ["", "/", "/."] {
                let root = at(&format!("{spelled}{end}"));
                assert!(open_dir(&root).is_none(), "{root:?}");
            }
            let anew = ProjectBinding::new(&at(spelled));
            assert!(open_root(&anew).is_some(), "{spelled}");
        }
    }

    /// A root that was gone at the bind keeps the `/` or `/.` that its spelling
    /// ends with, and is taken when its directory is made. Rejects an open that
    /// drops more than that ending, or a name compared with it.
    #[test]
    fn a_root_bound_by_a_spelling_with_a_trailing_slash_is_taken() {
        for end in ["/", "/."] {
            let dir = tempfile::tempdir().unwrap();
            let own = dir.path().canonicalize().unwrap().join("own.");
            let spelled = format!("{}{end}", own.display());
            let project = ProjectBinding::new(Path::new(&spelled));
            assert_eq!(project.root().as_os_str(), &*spelled);
            std::fs::create_dir(&own).unwrap();
            let opened = std::fs::File::from(open_root(&project).unwrap());
            let made = std::fs::metadata(&own).unwrap();
            assert_eq!(opened.metadata().unwrap().ino(), made.ino());
        }
    }

    /// The kernel names no directory whose path is longer than a page, and one
    /// without a name is not taken, the root's own among them. Rejects an open
    /// that takes a directory whose name cannot be read, and one that then goes
    /// by the bound path.
    #[test]
    fn a_directory_that_the_kernel_cannot_name_is_not_taken() {
        let dir = tempfile::tempdir().unwrap();
        let name = "d".repeat(250);
        let mut deep = open_dir(dir.path()).unwrap();
        for _ in 0..20 {
            rustix::fs::mkdirat(&deep, &name, Mode::RWXU).unwrap();
            deep = rustix::fs::openat(&deep, &name, DIR_FLAGS, Mode::empty()).unwrap();
        }
        assert!(std::fs::read_link(fd_link(deep.as_fd())).is_err());
        let project = ProjectBinding::new(dir.path());
        assert!(open_own_root(&project, |_| Some(deep)).is_none());
        assert!(own(&project, open_dir(dir.path()).unwrap(), None).is_none());
        assert!(open_root(&project).is_some());
    }

    /// A path that leads through a file at the bind names no place, and the
    /// root is not taken once the file has made way for a directory. A binding
    /// taken anew gets it. Rejects a comparison with the spelling where the
    /// bind found no place.
    #[test]
    fn a_root_behind_a_file_at_the_bind_is_not_taken_once_it_opens() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().canonicalize().unwrap().join(name);
        std::fs::create_dir(at("own")).unwrap();
        std::fs::write(at("file"), "").unwrap();
        let project = ProjectBinding::new(&at("file/../own"));
        std::fs::remove_file(at("file")).unwrap();
        std::fs::create_dir(at("file")).unwrap();
        assert!(open_dir(project.root()).is_some());
        assert!(open_root(&project).is_none());
        assert!(open_root(&ProjectBinding::new(&at("file/../own"))).is_some());
    }

    /// A thread can have a descriptor table of its own. The root is taken there
    /// and both directories are listed. Rejects a name that is asked of the
    /// table of the process's first thread.
    #[test]
    fn a_thread_with_its_own_descriptors_takes_the_root() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("docs")).unwrap();
        for path in ["Guide.md", "docs/Plan.md"] {
            std::fs::write(dir.path().join(path), "Made up.\n").unwrap();
        }
        let project = ProjectBinding::new(dir.path());
        let listed = std::thread::spawn(move || {
            // This thread opens, uses and closes each descriptor that it sees from here on.
            #[allow(deprecated)]
            let own_table = rustix::thread::unshare(rustix::thread::UnshareFlags::FILES);
            if let Err(refused) = own_table {
                eprintln!("the host refuses unshare: {refused}; nothing was shown");
                return None;
            }
            let taken: Vec<_> = (0..64).map(|_| open_dir(project.root())).collect();
            let root = open_root(&project).unwrap();
            let first_threads = format!("/proc/self/fd/{}", root.as_raw_fd());
            let own_name = std::fs::read_link(fd_link(root.as_fd())).unwrap();
            assert!(std::fs::read_link(first_threads).map_or(true, |name| name != own_name));
            drop(taken);
            let docs = crate::confined_path::open_beneath(root.as_fd(), "docs", DIR_FLAGS);
            let mut listed = list_markdown(root.as_fd());
            listed.sort();
            Some((listed, docs.is_ok()))
        });
        if let Some((listed, docs_open)) = listed.join().unwrap() {
            let both = ["Guide.md", "docs/Plan.md"];
            assert_eq!(listed, both[..1 + usize::from(docs_open)]);
        }
    }

    /// A directory that folds the case of letters can give the root another name
    /// than it was bound by. The root is then told by the bound path, where that
    /// leads through no link to the directory that is held, and is taken as that
    /// path gives it. A host that refuses `openat2` takes the root by its name
    /// alone. Rejects a comparison of names alone, one that takes another
    /// directory, one that follows a link in the root's place or above it, and
    /// one that keeps what another path gave.
    #[test]
    fn a_root_under_another_name_is_told_by_the_bound_path() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().canonicalize().unwrap().join(name);
        std::fs::create_dir_all(at("above/own/docs")).unwrap();
        std::fs::create_dir_all(at("second/own")).unwrap();
        let [held, second] = ["above/own", "second/own"].map(|name| open_dir(&at(name)).unwrap());
        let project = ProjectBinding::new(&at("above/own"));
        let taken = |name: &str, held: &OwnedFd| {
            let held = held.try_clone().unwrap();
            let number = held.as_raw_fd();
            let root = own(&project, held, Some(&at(name)))?;
            Some(root.as_raw_fd() == number)
        };
        assert_eq!(taken("above/own", &held), Some(true));
        crate::confined_path::with_test_openat2(
            || Err(rustix::io::Errno::NOSYS),
            || {
                assert_eq!(taken("above/own", &held), Some(true));
                assert_eq!(taken("above/OWN", &held), None);
            },
        );
        let docs = crate::confined_path::open_beneath(held.as_fd(), "docs", DIR_FLAGS);
        if docs.is_err_and(crate::confined_path::openat2_refused) {
            eprintln!("the host refuses openat2; the rest was not shown");
            return;
        }
        assert_eq!(taken("above/OWN", &held), Some(false));
        assert_eq!(taken("above/OWN", &second), None);

        std::fs::rename(at("above"), at("moved")).unwrap();
        symlink(at("second"), at("above")).unwrap();
        assert_eq!(taken("second/own", &second), None, "a link above it");
        assert_eq!(taken("moved/own", &held), None);
        std::fs::remove_file(at("above")).unwrap();
        std::fs::create_dir(at("above")).unwrap();
        symlink(at("second/own"), at("above/own")).unwrap();
        assert_eq!(taken("second/own", &second), None, "a link in its place");
    }

    /// A root that was gone at the bind and is spelled with `..` beneath what
    /// stood then lists when its directories are made, whether or not a link
    /// above leads to it. Where a link then stands in the place of the name
    /// ahead of the `..`, the spelling leads elsewhere and is not taken.
    /// Rejects a comparison of the kernel's name with the spelling as it was
    /// bound, and one that follows the spelling through that link. Where a
    /// link ahead of the `..` stood at the bind and has turned since, the pass
    /// lists nothing of the checkout that the spelling names without it.
    /// Rejects a comparison with the bound spelling where a name was noted.
    #[test]
    fn a_root_bound_by_a_spelling_with_two_dots_lists() {
        for above in ["real", "above"] {
            let dir = tempfile::tempdir().unwrap();
            let at = |name: &str| dir.path().canonicalize().unwrap().join(name);
            std::fs::create_dir(at("real")).unwrap();
            symlink(at("real"), at("above")).unwrap();
            let (_store_dir, store, project) = begun(&at(above).join("gone/../own"));
            assert_eq!(project.named.is_some(), above == "above");
            repository_with(&at("real/own"), "Own.md");
            std::fs::create_dir(at("real/gone")).unwrap();
            let at_commit = store.capture_commit_read_target().unwrap();
            let listed = listing_past_partial_passes(&store, &project, at_commit);
            assert!(
                matches!(listed.as_slice(), [row] if row.content.starts_with("Own.md ")),
                "{listed:?}"
            );

            std::fs::create_dir_all(at("second/inner")).unwrap();
            std::fs::create_dir(at("second/own")).unwrap();
            std::fs::remove_dir(at("real/gone")).unwrap();
            symlink(at("second/inner"), at("real/gone")).unwrap();
            let second = std::fs::metadata(at("second/own")).unwrap().ino();
            let opened = open_own_root(&project, |root| {
                let opened = std::fs::File::from(open_dir(root)?);
                assert_eq!(opened.metadata().unwrap().ino(), second);
                Some(opened.into())
            });
            assert!(opened.is_none());
        }

        // A link ahead of the `..` that stood at the bind and has turned since.
        // The spelling read without that link names a second checkout, which
        // is not the directory that the bind noted.
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().canonicalize().unwrap().join(name);
        std::fs::create_dir_all(at("real/sub")).unwrap();
        std::fs::create_dir_all(at("spelled/inner")).unwrap();
        symlink(at("real/sub"), at("spelled/link")).unwrap();
        let (_store_dir, store, project) = begun(&at("spelled/link/../own"));
        repository_with(&at("real/own"), "Own.md");
        repository_with(&at("spelled/own"), "Other.md");
        let at_commit = store.capture_commit_read_target().unwrap();
        let listed = listing_past_partial_passes(&store, &project, at_commit);
        assert!(
            matches!(listed.as_slice(), [row] if row.content.starts_with("Own.md ")),
            "{listed:?}"
        );
        std::fs::remove_file(at("spelled/link")).unwrap();
        symlink(at("spelled/inner"), at("spelled/link")).unwrap();
        let wait = changes::PassWait::default();
        let listed = lines(&store, &project, at_commit, None, &wait).unwrap();
        assert!(listed.is_empty(), "{listed:?}");
        assert!(!wait.lacks_an_answer(), "the history was asked");
    }

    /// More documents changed last than history is asked about, in a `docs`
    /// that is a link and then in one that cannot be opened beneath the root,
    /// leave the root's document listed. Rejects a listing of `docs` by its path
    /// that ranks what no sample could read.
    #[test]
    fn docs_not_opened_beneath_the_root_push_no_root_document_out() {
        let dir = tempfile::tempdir().unwrap();
        let (root, elsewhere) = (dir.path().join("own"), dir.path().join("elsewhere"));
        repository_with(&root, "Guide.md");
        aged(&root.join("Guide.md"), 1);
        std::fs::create_dir(&elsewhere).unwrap();
        for index in 0..=HISTORY_ASK_CAP {
            std::fs::write(elsewhere.join(format!("d{index}.md")), "Made up.\n").unwrap();
        }
        let (_store_dir, store, project) = begun(&root);
        symlink(&elsewhere, root.join("docs")).unwrap();
        let opened = open_own_root(&project, open_dir).unwrap();
        assert_eq!(list_markdown(opened.as_fd()), ["Guide.md"]);

        std::fs::remove_file(root.join("docs")).unwrap();
        std::fs::rename(&elsewhere, root.join("docs")).unwrap();
        let at = store.capture_commit_read_target().unwrap();
        let listed = crate::confined_path::with_test_openat2(
            || Err(rustix::io::Errno::NOSYS),
            || listing_past_partial_passes(&store, &project, at),
        );
        assert!(
            matches!(listed.as_slice(), [row] if row.content.starts_with("Guide.md ")),
            "{listed:?}"
        );
    }

    thread_local! {
        static SCRIPT: std::cell::RefCell<std::collections::VecDeque<rustix::io::Result<OwnedFd>>> =
            std::cell::RefCell::default();
    }

    /// The answers that [`scripted`] gives, the next one first. Behind the last, each open is refused.
    fn script(answers: impl IntoIterator<Item = rustix::io::Result<OwnedFd>>) {
        SCRIPT.set(answers.into_iter().collect());
    }

    fn scripted() -> rustix::io::Result<OwnedFd> {
        SCRIPT
            .with_borrow_mut(std::collections::VecDeque::pop_front)
            .unwrap_or(Err(rustix::io::Errno::NOSYS))
    }

    /// The candidates of `root` where the confinement answers as [`script`] says.
    fn scripted_candidates(root: &Path) -> Vec<String> {
        let root = open_dir(root).unwrap();
        crate::confined_path::with_test_openat2(scripted, || list_markdown(root.as_fd()))
    }

    /// The `docs` that the confinement opened is listed, whatever stands at
    /// that path by then. Rejects a listing by the path, behind that open or in
    /// its place.
    #[test]
    fn docs_are_listed_through_the_directory_that_was_opened() {
        let dir = tempfile::tempdir().unwrap();
        let (held, docs) = (dir.path().join("held"), dir.path().join("docs"));
        for (at, name) in [(&held, "Held.md"), (&docs, "Different.md")] {
            std::fs::create_dir(at).unwrap();
            std::fs::write(at.join(name), "Made up.\n").unwrap();
        }
        let file = std::fs::File::open(held.join("Held.md")).unwrap();
        script([Ok(open_dir(&held).unwrap()), Ok(file.into())]);
        assert_eq!(scripted_candidates(dir.path()), ["docs/Held.md"]);
    }

    /// Files that do not open beneath the root, as where each is a mount, push
    /// no older document of the root out, whether they stand at the root or in a
    /// `docs` that opens. Neither do files that this user may not read. Rejects
    /// a ranking of what no sample could read, and a check that opens a file
    /// without the right to read it.
    #[test]
    fn files_that_do_not_open_beneath_the_root_take_no_place() {
        let more = HISTORY_ASK_CAP + 1;
        for refused_in in ["", "docs"] {
            let dir = tempfile::tempdir().unwrap();
            let (root, docs) = (dir.path(), dir.path().join("docs"));
            std::fs::create_dir(&docs).unwrap();
            std::fs::write(root.join("Guide.md"), "Made up.\n").unwrap();
            aged(&root.join("Guide.md"), 1);
            for index in 0..more {
                let refused = root.join(refused_in).join(format!("d{index}.md"));
                std::fs::write(refused, "Made up.\n").unwrap();
            }
            // Behind those the script is at its end, and `Guide.md` has the fallback of a file at the root.
            let refusals = (0..more).map(|_| Err(rustix::io::Errno::XDEV));
            script(std::iter::once(Ok(open_dir(&docs).unwrap())).chain(refusals));
            assert_eq!(scripted_candidates(root), ["Guide.md"], "{refused_in:?}");
        }

        // Files that this user may not read, which no sample could read either.
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("Guide.md"), "Made up.\n").unwrap();
        aged(&dir.path().join("Guide.md"), 1);
        for index in 0..more {
            let unread = dir.path().join(format!("d{index}.md"));
            std::fs::write(&unread, "Made up.\n").unwrap();
            std::fs::set_permissions(&unread, std::fs::Permissions::from_mode(0o000)).unwrap();
        }
        if std::fs::File::open(dir.path().join("d0.md")).is_ok() {
            eprintln!("this user reads any file; nothing was shown of a file that may not be read");
            return;
        }
        let root = open_dir(dir.path()).unwrap();
        assert_eq!(list_markdown(root.as_fd()), ["Guide.md"]);
    }

    /// Of more documents than history is asked about, each changed at a time of
    /// its own ahead of 1970, those changed last are the candidates, the last
    /// one first. Rejects a listing that is not cut, and one that takes every
    /// such time for the same.
    #[test]
    fn the_candidates_are_the_56_changed_last() {
        let dir = tempfile::tempdir().unwrap();
        let names: Vec<String> = (0..60).map(|index| format!("a{index}.md")).collect();
        for (name, at_s) in names.iter().zip(-1_000..) {
            std::fs::write(dir.path().join(name), "Made up.\n").unwrap();
            aged(&dir.path().join(name), at_s);
        }
        let root = open_dir(dir.path()).unwrap();
        let last: Vec<&String> = names.iter().rev().take(56).collect();
        assert_eq!(list_markdown(root.as_fd()).iter().collect::<Vec<_>>(), last);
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
        crate::named_files::record(
            &store,
            &project,
            "session",
            "noted",
            1,
            std::time::Instant::now() + std::time::Duration::from_secs(2),
        )
        .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(20));
        let last = names.last().unwrap().as_str();
        let mut later = early.clone();
        *later.last_mut().unwrap() = (last, "new\n");
        let now_s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let second = commit(&repo, now_s + 86_400, &[first], &later);
        check_out(dir.path(), second, &[(last, "new\n")]);
        let candidates = list_markdown(open_own_root(&project, open_dir).unwrap().as_fd());
        assert!(candidates.iter().any(|path| path == last));
        let at = store.capture_commit_read_target().unwrap();
        let listed = listing_past_partial_passes(&store, &project, at);
        assert!(
            matches!(listed.as_slice(), [row] if row.content.starts_with(&format!("{last} "))),
            "{listed:?}"
        );
    }
}
