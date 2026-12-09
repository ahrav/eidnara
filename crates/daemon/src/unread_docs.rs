//! Markdown documents at the repository root or one level under `docs/`
//! that the `<project-memory>` block lists. The block holds the path and
//! the day of the last commit, not the file text.
//!
//! A file is listed when one bounded git read says the commit that gave
//! the path its current bytes is later than the project's beginning: the
//! oldest memory or named-file row still visible, or the beginning row
//! written when the project had neither. A path the named-file recorder
//! could not store as written is not listed. At most [`MAX_LISTED`] paths
//! are listed, newest commit first.
//!
//! The beginning is written off the reply path, after a pass whose memory
//! is on, when the tree has a candidate file and the project has no such
//! row. The pass that writes it lists nothing. This build writes no read
//! mark and does not fence a restore.

use std::os::fd::AsFd as _;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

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
/// How long the beginning write waits for the Kernel's writer.
const COMMIT_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

/// A markdown file at the repository root or one level under `docs/` whose
/// path the named-file recorder would store as written.
pub(crate) fn is_governed_markdown(path: &str) -> bool {
    let name = match path.strip_prefix("docs/") {
        Some(rest) if !rest.contains('/') => rest,
        None if !path.contains('/') => path,
        _ => return false,
    };
    let stem = name.strip_suffix(".md").filter(|stem| !stem.is_empty());
    stem.is_some_and(|stem| {
        stem.chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '_' | '-'))
    }) && crate::named_files::is_recordable(path)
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
pub(crate) fn lines(
    store: &kernel::KernelStore,
    project: &ProjectBinding,
    tip: i64,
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

fn list_markdown(root: &Path) -> Vec<String> {
    let mut found = Vec::new();
    push_markdown(&mut found, root, "");
    push_markdown(&mut found, &root.join("docs"), "docs/");
    found.sort();
    found.truncate(HISTORY_ASK_CAP);
    found
}

fn push_markdown(found: &mut Vec<String>, dir: &Path, prefix: &str) {
    if !prefix.is_empty()
        && std::fs::symlink_metadata(dir).is_ok_and(|meta| meta.file_type().is_symlink())
    {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.take(MAX_DIR_ENTRIES) {
        let Some((kind, name)) = entry.ok().and_then(|entry| {
            Some((
                entry.file_type().ok()?,
                entry.file_name().into_string().ok()?,
            ))
        }) else {
            continue;
        };
        let path = format!("{prefix}{name}");
        if kind.is_file() && is_governed_markdown(&path) {
            found.push(path);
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

fn publication_gate(
    gate: &std::sync::Mutex<()>,
    until: Instant,
) -> Option<std::sync::MutexGuard<'_, ()>> {
    loop {
        match gate.try_lock() {
            Ok(held) => return Some(held),
            Err(std::sync::TryLockError::Poisoned(_)) => panic!("capture publication mutex"),
            Err(std::sync::TryLockError::WouldBlock) if Instant::now() >= until => return None,
            Err(std::sync::TryLockError::WouldBlock) => {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
    }
}

impl crate::HandlerCore {
    /// After a pass whose memory is on, writes the project's beginning when
    /// the tree has a candidate file and the project has no memory or
    /// named-file row. The job runs on the blocking pool and gives up the
    /// publication gate after [`COMMIT_WAIT`].
    pub(crate) fn begin_unread_docs(&self, binding: &crate::SessionBinding) {
        if !binding.config.memory_enabled {
            return;
        }
        let project = binding.kernel_project.clone();
        let kernel = Arc::clone(&self.kernel);
        let gate = Arc::clone(&self.capture_commit_gate);
        let _ = self.admission().spawn_blocking(move || {
            let Ok(store) = kernel.kernel_store() else {
                return;
            };
            if list_markdown(project.root()).is_empty() {
                return;
            }
            let Ok(tip) = store.tip() else {
                return;
            };
            let Ok(existing) = oldest_row(&store, &project, tip) else {
                return;
            };
            if existing.is_some() {
                return;
            }
            let Some(_held) = publication_gate(&gate, Instant::now() + COMMIT_WAIT) else {
                return;
            };
            let Ok(tip) = store.tip() else {
                return;
            };
            let Ok(existing) = oldest_row(&store, &project, tip) else {
                return;
            };
            if existing.is_some() {
                return;
            }
            let _ = crate::named_files::record_project_began(
                &store,
                &project,
                Instant::now() + COMMIT_WAIT,
            );
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_secret_name_is_not_governed_and_three_lines_is_the_cap() {
        let secret = format!("sk-ant-api03-{}.md", "A1b2C3d4E5f6G7h8".repeat(6));
        assert!(!is_governed_markdown(&secret));
        assert!(is_governed_markdown("NOTES.md"));
        assert!(is_governed_markdown("docs/plan.md"));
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
}
