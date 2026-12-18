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

use std::os::fd::AsFd as _;
use std::path::Path;

use sha2::{Digest as _, Sha256};

use crate::canonical_memory::CanonicalMemory;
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
            content: format!("{path} (changed {})", day(*commit_ms)),
        })
        .collect()
}

/// The rows the block lists for `project` at `tip`. Empty when the tree has
/// no candidate, the project has no beginning, or no document was committed
/// after that beginning. The git read is the history reader's one wait.
/// `wait` bounds the history reads of the whole pass ([`changes::PassWait`]).
/// The pass lists a candidate only when the history reader returns a
/// qualifying commit for it within that wait, and the reader's worker gives
/// each file's walk an equal share of the time it has left for the pass, so
/// one pass can list fewer candidates or none. A later pass at the same root,
/// HEAD, and file bytes can list a candidate an earlier pass left out, from
/// the settled answers the reader kept.
pub(crate) fn lines(
    store: &kernel::KernelStore,
    project: &ProjectBinding,
    tip: i64,
    wait: &changes::PassWait,
) -> Result<Vec<CanonicalMemory>, kernel::KernelError> {
    let paths = list_markdown(project.root());
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    let Some(began_ms) = began(store, project, tip)? else {
        return Ok(Vec::new());
    };
    let Some(opened) = crate::named_files::open_root(project.root()) else {
        return Ok(Vec::new());
    };
    let borrowed: Vec<&str> = paths.iter().map(String::as_str).collect();
    let found = changes::last_changes(
        changes::History::shared(),
        project.root(),
        opened.as_fd(),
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
fn list_markdown(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    push_markdown(&mut found, root, "");
    push_markdown(&mut found, &root.join("docs"), "docs/");
    found.sort_by(|(left, left_ms), (right, right_ms)| {
        right_ms.cmp(left_ms).then_with(|| left.cmp(right))
    });
    found.truncate(HISTORY_ASK_CAP);
    found.into_iter().map(|(path, _)| path).collect()
}

fn push_markdown(found: &mut Vec<(String, i64)>, dir: &Path, prefix: &str) {
    if !prefix.is_empty()
        && std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.file_type().is_symlink())
    {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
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

    /// One pass can miss a committed document: it waits at most
    /// [`changes::WAIT`] for the history reader, and the reader's worker gives
    /// each file's walk an equal share of the time it has left for the pass.
    /// The reader keeps the answers a walk settles, so a later pass at the same
    /// root, HEAD, and file bytes can list the document from them; that pass
    /// can also miss it. Each pass gets a new [`changes::PassWait`], since one
    /// wait keeps the deadline its first ask set.
    ///
    /// A row matches a name when its content starts with that name. The helper
    /// repeats a listing that is empty or whose rows all match `others`, and
    /// returns any other listing at once for the caller's assertions.
    /// Repeating only those listings relies on these fixtures, where every
    /// candidate other than `document` and `others` is ineligible; with no
    /// `others`, only an empty listing repeats. The 30 second bound is checked
    /// after each pass, and at the bound the caller gets that pass's listing,
    /// even without a match.
    fn listing_naming(
        store: &kernel::KernelStore,
        project: &ProjectBinding,
        tip: i64,
        document: &str,
        others: &[&str],
    ) -> Vec<CanonicalMemory> {
        let read_by = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let matches = |row: &CanonicalMemory, name: &str| row.content.starts_with(name);
        loop {
            let listed = lines(store, project, tip, &changes::PassWait::default()).unwrap();
            let repeats = listed.iter().all(|row| {
                !matches(row, document) && others.iter().any(|&other| matches(row, other))
            });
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
        let candidates = list_markdown(dir.path());
        assert_eq!(candidates.len(), 2);
        assert!(candidates.iter().any(|path| path == "docs/Details.md"));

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
                let listed =
                    listing_naming(&store, &project, tip, "docs/Details.md ", &["Guide.md "]);
                assert!(
                    listed
                        .iter()
                        .any(|row| row.content.starts_with("docs/Details.md ")),
                    "{listed:?}"
                );
            }
            Err(errno) if crate::confined_path::openat2_refused(errno) => {}
            Err(errno) => panic!("strict open of docs/Details.md: {errno}"),
        }

        let listed = with_test_openat2(
            || Err(rustix::io::Errno::NOSYS),
            || {
                assert_eq!(
                    changes::last_changes(
                        changes::History::shared(),
                        project.root(),
                        std::os::fd::AsFd::as_fd(&root),
                        &["docs/Details.md"],
                        &changes::PassWait::default(),
                    ),
                    [None],
                    "the refused open samples no docs/Details.md",
                );
                listing_naming(&store, &project, tip, "Guide.md ", &[])
            },
        );
        assert_eq!(listed.len(), 1, "{listed:?}");
        assert!(listed[0].content.starts_with("Guide.md "), "{listed:?}");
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
        assert!(list_markdown(dir.path()).iter().any(|path| path == last));
        let tip = store.tip().unwrap();
        let listed = listing_naming(&store, &project, tip, last, &[]);
        assert!(
            listed.iter().any(|row| row.content.starts_with(last)),
            "{listed:?}"
        );
    }
}
