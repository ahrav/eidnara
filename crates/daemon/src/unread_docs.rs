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
//! every file through that descriptor. It lists nothing where the kernel
//! names the descriptor otherwise than the binding does, as where a link
//! has taken the root's place. The history reader opens the repository by
//! the root's path and answers only where its work tree is the directory
//! that the pass opened. `docs/` is opened beneath the root: one that
//! is a link or another mount adds no path, and neither does any on a host
//! that refuses `openat2`.

use std::os::fd::{AsFd as _, AsRawFd as _, BorrowedFd};

use rustix::fs::OFlags;
use sha2::{Digest as _, Sha256};

use crate::canonical_memory::CanonicalMemory;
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
/// How a directory is opened to be listed.
const DIR_FLAGS: OFlags = OFlags::RDONLY
    .union(OFlags::DIRECTORY)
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
/// [`kernel::KernelStore::require_incarnation`] behind its last read. Empty when the root's
/// path leads to another directory than the binding's, the tree has no
/// candidate, the project has no beginning, or no document was committed
/// after that beginning. The git read is the history reader's one wait.
pub(crate) fn lines(
    store: &kernel::KernelStore,
    project: &ProjectBinding,
    at: kernel::CommitReadTarget,
    kept: Option<&KeptLists>,
    wait: &changes::PassWait,
) -> Result<Vec<CanonicalMemory>, kernel::KernelError> {
    let Some(root) = crate::named_files::open_root(project) else {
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

/// The kernel's own link to the directory that `dir` holds, whatever stands at
/// that directory's path by now. It names that directory while `dir` is open.
pub(crate) fn fd_link(dir: BorrowedFd<'_>) -> String {
    format!("/proc/self/fd/{}", dir.as_raw_fd())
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
/// path. The set is the same from pass to pass at an unchanged tree, so the
/// history reader's kept answers serve it, and a document changed last is
/// asked about however its name sorts. Empty where the root cannot be listed.
fn list_markdown(root: BorrowedFd<'_>) -> Vec<String> {
    let mut found = Vec::new();
    if push_markdown(&mut found, root, "")
        && let Ok(docs) = crate::confined_path::open_beneath(root, "docs", DIR_FLAGS)
    {
        push_markdown(&mut found, docs.as_fd(), "docs/");
    }
    found.sort_by(|(left, left_ms), (right, right_ms)| {
        right_ms.cmp(left_ms).then_with(|| left.cmp(right))
    });
    found.truncate(HISTORY_ASK_CAP);
    found.into_iter().map(|(path, _)| path).collect()
}

/// Adds the governed files of `dir`. `false` where it cannot be listed.
fn push_markdown(found: &mut Vec<(String, i64)>, dir: BorrowedFd<'_>, prefix: &str) -> bool {
    let Ok(entries) = std::fs::read_dir(fd_link(dir)) else {
        return false;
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
    true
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
    use crate::named_files::open_root;
    use rustix::fs::Mode;
    use std::os::unix::fs::{MetadataExt as _, symlink};
    use std::path::Path;

    /// One pass waits at most [`changes::WAIT`] for the history reader and can
    /// come back without an answer. A later pass at the same tree can list the
    /// document. Each retry gets its own [`changes::WAIT`] budget. A pass
    /// repeats while its listing is empty or is the one row naming `partial`,
    /// a bare path. After each pass that meets the retry condition, the helper
    /// checks the 30-second cutoff, and at the cutoff it returns that listing.
    fn listing_past_partial_passes(
        store: &kernel::KernelStore,
        project: &ProjectBinding,
        at: kernel::CommitReadTarget,
        partial: Option<&str>,
    ) -> Vec<CanonicalMemory> {
        let read_by = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            let listed = lines(store, project, at, None, &changes::PassWait::default()).unwrap();
            let repeats = match listed.as_slice() {
                [] => true,
                [row] => partial.is_some_and(|path| row.content.starts_with(&format!("{path} "))),
                _ => false,
            };
            if !repeats || std::time::Instant::now() >= read_by {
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
        let candidates = list_markdown(open_root(&project).unwrap().as_fd());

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
                let listed = listing_past_partial_passes(&store, &project, at, Some("Guide.md"));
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
                listing_past_partial_passes(&store, &project, at, None)
            },
        );
        assert_eq!(listed.len(), 1, "{listed:?}");
        assert!(listed[0].content.starts_with("Guide.md "), "{listed:?}");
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
    /// listing of the root. Rejects a second open of the root by its path for
    /// the samples.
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
        let (_store_dir, store, project) = begun(&root);
        let at = store.capture_commit_read_target().unwrap();
        for _ in 0..60 {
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
            assert!(listed.is_empty(), "{listed:?}");
            assert_eq!(std::fs::read_link(&root).unwrap(), other);
            if !wait.lacks_an_answer() {
                return;
            }
            std::fs::remove_file(&root).unwrap();
            std::fs::rename(dir.path().join("moved"), &root).unwrap();
        }
        panic!("the history answered no pass");
    }

    /// Rejects a look at the root's path ahead of an open by that path.
    #[test]
    fn a_root_exchanged_during_the_open_is_never_the_other_directory() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        std::fs::create_dir(at("own")).unwrap();
        std::fs::create_dir(at("other")).unwrap();
        symlink(at("other"), at("link")).unwrap();
        let project = ProjectBinding::new(&at("own"));
        let own = std::fs::metadata(at("own")).unwrap().ino();
        let opened = || {
            let root = open_root(&project)?;
            Some(std::fs::File::from(root).metadata().unwrap().ino())
        };
        let done = AtomicBool::new(false);
        std::thread::scope(|scope| {
            let exchanges = scope.spawn(|| {
                while !done.load(Ordering::Relaxed) {
                    for (from, to) in [
                        ("own", "moved"),
                        ("link", "own"),
                        ("own", "link"),
                        ("moved", "own"),
                    ] {
                        std::fs::rename(at(from), at(to)).unwrap();
                    }
                }
            });
            // Counted by the opens that an exchange had refused.
            let (mut refused, mut others) = (0, 0);
            while refused < 40_000 && !exchanges.is_finished() {
                match opened() {
                    Some(ino) => others += u32::from(ino != own),
                    None => refused += 1,
                }
            }
            done.store(true, Ordering::Relaxed);
            assert_eq!(others, 0);
        });
        assert_eq!(opened(), Some(own));
    }

    /// A root reached through a link above it at the bind lists, and so does
    /// one whose directory was gone at the bind and is made anew. Where that
    /// link then leads to another directory, a root bound by that spelling
    /// opens no more. Rejects a refusal of every path that ever held a link, and
    /// a check that takes any directory for a root that was gone.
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
            let listed = listing_past_partial_passes(&store, &project, at, None);
            assert!(
                matches!(listed.as_slice(), [row] if row.content.starts_with("Own.md ")),
                "{listed:?}"
            );

            std::fs::create_dir_all(dir.path().join("second/own")).unwrap();
            std::fs::remove_file(dir.path().join("above")).unwrap();
            symlink(dir.path().join("second"), dir.path().join("above")).unwrap();
            assert_eq!(open_root(&project).is_none(), gone_at_the_bind);
        }
    }

    /// A root whose own entry is a link to a directory that is gone at the
    /// bind has no name noted, spelled plainly and under a link above it, so
    /// that directory is not taken once it is made. A binding taken anew gets
    /// it. Rejects a bind that notes the link's target as the second name, and
    /// one that notes a name for every root under a link.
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
            let anew = ProjectBinding::new(&at(spelled));
            assert!(open_root(&anew).is_some(), "{spelled}");
        }
    }

    /// A root that can be searched and not read lists nothing, though `docs`
    /// beneath it can be. Rejects a listing of `docs` behind a root that gave
    /// no listing. A user that reads every directory shows nothing here, so
    /// the row ends early.
    #[test]
    fn a_root_that_can_be_searched_and_not_read_lists_no_document() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("own");
        std::fs::create_dir_all(root.join("docs")).unwrap();
        std::fs::write(root.join("docs/Details.md"), "Made up.\n").unwrap();
        let project = ProjectBinding::new(&root);
        let opened = open_root(&project).unwrap();
        assert_eq!(list_markdown(opened.as_fd()), ["docs/Details.md"]);
        let mode = |mode| std::fs::set_permissions(&root, std::fs::Permissions::from_mode(mode));
        mode(0o300).unwrap();
        let readable = std::fs::read_dir(&root).is_ok();
        let listed = open_root(&project).map(|opened| list_markdown(opened.as_fd()));
        mode(0o700).unwrap();
        if readable {
            eprintln!("this user reads every directory; the row shows nothing");
            return;
        }
        assert_eq!(listed, Some(Vec::new()));
    }

    /// More documents changed last than history is asked about, in a `docs`
    /// that is a link and then in one that cannot be opened beneath the root,
    /// leave the root's document listed. Rejects a look at whether `docs` is a
    /// link followed by a listing by its path.
    #[test]
    fn docs_not_opened_beneath_the_root_push_no_root_document_out() {
        let dir = tempfile::tempdir().unwrap();
        let (root, elsewhere) = (dir.path().join("own"), dir.path().join("elsewhere"));
        repository_with(&root, "Guide.md");
        let guide = std::fs::File::options()
            .write(true)
            .open(root.join("Guide.md"));
        let long_ago = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1);
        guide.unwrap().set_modified(long_ago).unwrap();
        std::fs::create_dir(&elsewhere).unwrap();
        for index in 0..=HISTORY_ASK_CAP {
            std::fs::write(elsewhere.join(format!("d{index}.md")), "Made up.\n").unwrap();
        }
        let (_store_dir, store, project) = begun(&root);
        symlink(&elsewhere, root.join("docs")).unwrap();
        let opened = open_root(&project).unwrap();
        assert_eq!(list_markdown(opened.as_fd()), ["Guide.md"]);

        std::fs::remove_file(root.join("docs")).unwrap();
        std::fs::rename(&elsewhere, root.join("docs")).unwrap();
        let at = store.capture_commit_read_target().unwrap();
        let listed = crate::confined_path::with_test_openat2(
            || Err(rustix::io::Errno::NOSYS),
            || listing_past_partial_passes(&store, &project, at, None),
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
        let candidates = list_markdown(open_root(&project).unwrap().as_fd());
        assert!(candidates.iter().any(|path| path == last));
        let at = store.capture_commit_read_target().unwrap();
        let listed = listing_past_partial_passes(&store, &project, at, None);
        assert!(
            matches!(listed.as_slice(), [row] if row.content.starts_with(&format!("{last} "))),
            "{listed:?}"
        );
    }
}
