//! Markdown documents at the repository root or one level under `docs/`
//! that the `<project-memory>` block lists. The block holds the path and
//! the day of the last commit, not the file text.
//!
//! A file is listed when one bounded git read says the commit that gave
//! the path its current bytes is later than the project's beginning: the
//! oldest memory or named-file row still visible, or the beginning row
//! written when the project had neither. A path the named-file recorder
//! could not store as written is not listed. At most [`MAX_LISTED`] paths
//! are listed, newest commit first. One compose reads at most
//! [`MAX_DIR_ENTRIES`] entries of the root and of `docs/` and asks history
//! about the [`HISTORY_ASK_CAP`] governed paths changed on disk last, so a
//! document past either cap is not listed.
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

/// Whether the project still has no memory or named-file row at a budgeted
/// read, and if so writes the beginning. `false` when a row is visible, the
/// deadline passes, or a read fails: nothing is written, and a later pass
/// retries. The caller holds the publication gate.
fn begin_under_gate(store: &kernel::KernelStore, project: &ProjectBinding, until: Instant) -> bool {
    if Instant::now() >= until {
        return false;
    }
    let budget = kernel::applicability::EvalBudget::new(
        Some(until),
        Arc::new(std::sync::atomic::AtomicBool::new(false)),
    );
    let Ok(tip) = store.tip_within_budget(&budget) else {
        return false;
    };
    match project_has_a_row(store, project, tip, &budget) {
        Ok(false) => {}
        _ => return false,
    }
    if Instant::now() >= until {
        return false;
    }
    crate::named_files::record_project_began(store, project, until).is_ok()
}

/// Whether `project` has a visible memory or named-file decision at `tip`.
/// The read keeps the project's scope and explicit-search visibility, and
/// stops at `budget`.
fn project_has_a_row(
    store: &kernel::KernelStore,
    project: &ProjectBinding,
    tip: i64,
    budget: &kernel::applicability::EvalBudget,
) -> Result<bool, kernel::KernelError> {
    for domain in ["memory", crate::named_files::DOMAIN_ID] {
        let visible = store.visible_domain_decisions_as_of_in_scope_within_budget(
            kernel::Surface::ExplicitSearch,
            tip,
            domain,
            Some(project.scope_term()),
            budget,
        )?;
        if !visible.rows.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// How many beginning jobs may be queued or running at once.
const BEGIN_FLIGHTS: usize = 4;

struct BeginFlights {
    slots: Arc<tokio::sync::Semaphore>,
    projects: std::sync::Mutex<std::collections::HashSet<String>>,
}

fn begin_flights() -> &'static BeginFlights {
    static FLIGHTS: std::sync::OnceLock<BeginFlights> = std::sync::OnceLock::new();
    FLIGHTS.get_or_init(|| BeginFlights {
        slots: Arc::new(tokio::sync::Semaphore::new(BEGIN_FLIGHTS)),
        projects: std::sync::Mutex::new(std::collections::HashSet::new()),
    })
}

/// One project's beginning job. Dropping it, including when the spawn is
/// refused or the job returns early, lets a later pass try again.
struct BeginFlight {
    project: String,
    _slot: tokio::sync::OwnedSemaphorePermit,
}

fn reserve_beginning(project: &str) -> Option<BeginFlight> {
    let flights = begin_flights();
    let slot = Arc::clone(&flights.slots).try_acquire_owned().ok()?;
    let mut projects = flights.projects.lock().expect("beginning jobs");
    if !projects.insert(project.to_owned()) {
        return None;
    }
    Some(BeginFlight {
        project: project.to_owned(),
        _slot: slot,
    })
}

impl Drop for BeginFlight {
    fn drop(&mut self) {
        begin_flights()
            .projects
            .lock()
            .expect("beginning jobs")
            .remove(&self.project);
    }
}

impl crate::HandlerCore {
    /// After a pass whose memory is on, writes the project's beginning when
    /// the tree has a candidate file and the project has no memory or
    /// named-file row. One deadline, taken before the publication gate,
    /// bounds the wait for the gate, the recheck under it, and the start of
    /// the write. The recheck reads the tip and the two domains through that
    /// deadline. When it passes, the job writes nothing and drops the gate;
    /// a later pass tries again. A transaction the write has already started
    /// is not stopped.
    pub(crate) fn begin_unread_docs(&self, binding: &crate::SessionBinding) {
        if !binding.config.memory_enabled {
            return;
        }
        let project = binding.kernel_project.clone();
        let Some(flight) = reserve_beginning(project.digest()) else {
            return;
        };
        let kernel = Arc::clone(&self.kernel);
        let gate = Arc::clone(&self.capture_commit_gate);
        let _ = self.admission().spawn_blocking(move || {
            let _flight = flight;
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
            let until = Instant::now() + COMMIT_WAIT;
            let Some(_held) = publication_gate(&gate, until) else {
                return;
            };
            let _ = begin_under_gate(&store, &project, until);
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

    #[test]
    fn one_beginning_job_runs_per_project_and_four_at_once() {
        let held: Vec<_> = (0..BEGIN_FLIGHTS)
            .map(|index| reserve_beginning(&format!("project-{index}")).expect("a free slot"))
            .collect();
        assert!(reserve_beginning("project-0").is_none());
        assert!(reserve_beginning("project-extra").is_none());
        drop(held);
        let again = reserve_beginning("project-0").expect("a dropped job can be retried");
        drop(again);
    }

    fn decision_kinds(store: &kernel::KernelStore, project: &ProjectBinding) -> Vec<String> {
        let tip = store.tip().unwrap();
        let read = kernel_routes::read::read_visible_within(
            store,
            project,
            kernel::Surface::ExplicitSearch,
            Some(tip),
            kernel_routes::read::RowSelection::DomainDecisions(crate::named_files::DOMAIN_ID),
            (64, 1 << 20),
        )
        .unwrap();
        let mut kinds: Vec<String> = read
            .decisions
            .values()
            .map(|decision| decision.decision_kind.clone())
            .collect();
        kinds.sort();
        kinds
    }

    /// The beginning row has an identity of its own, so a session named
    /// `project` that uses a root file named `began` records its use in
    /// either order, and a second beginning still replays the first.
    #[test]
    fn the_beginning_row_shares_no_identity_with_a_use() {
        let deadline = || Instant::now() + std::time::Duration::from_secs(2);
        for marker_first in [true, false] {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join("began"), "x\n").unwrap();
            let store_dir = tempfile::tempdir().unwrap();
            let store = kernel::KernelStore::open(store_dir.path()).unwrap();
            let project = ProjectBinding::new(dir.path());
            let began = || crate::named_files::record_project_began(&store, &project, deadline());
            let used =
                || crate::named_files::record(&store, &project, "project", "began", 1, deadline());
            if marker_first {
                began().unwrap();
                used().unwrap();
            } else {
                used().unwrap();
                began().unwrap();
            }
            let tip = store.tip().unwrap();
            began().unwrap();
            used().unwrap();
            assert_eq!(store.tip().unwrap(), tip, "a repeat of either replays");
            assert_eq!(
                decision_kinds(&store, &project),
                ["named_file_use", "unread_project_began"],
                "marker first: {marker_first}"
            );
        }
    }

    /// A project with more governed documents than one compose asks about
    /// still lists the one changed last, wherever its name sorts.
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
        crate::named_files::record_project_began(
            &store,
            &project,
            Instant::now() + std::time::Duration::from_secs(2),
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
        let listed = lines(&store, &project, tip, &changes::PassWait::default()).unwrap();
        assert!(
            listed.iter().any(|row| row.content.starts_with(last)),
            "{listed:?}"
        );
    }

    /// Readers held through the recheck make the one deadline pass. The
    /// publication gate is free again while those readers are still held,
    /// and no beginning row is written.
    #[test]
    fn a_held_reader_releases_the_beginning_gate_without_a_marker() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("NOTES.md"), "x\n").unwrap();
        let store_dir = tempfile::tempdir().unwrap();
        let store = std::sync::Arc::new(kernel::KernelStore::open(store_dir.path()).unwrap());
        let project = ProjectBinding::new(dir.path());
        let gate = std::sync::Mutex::new(());
        let until = Instant::now() + std::time::Duration::from_millis(400);
        let held_gate = publication_gate(&gate, until).expect("the test takes the gate");
        let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
        let held_store = std::sync::Arc::clone(&store);
        let held_barrier = std::sync::Arc::clone(&barrier);
        let holder = std::thread::spawn(move || {
            held_store.hold_readers_for_test(&held_barrier, std::time::Duration::from_secs(3));
        });
        barrier.wait();
        let started = Instant::now();
        assert!(!begin_under_gate(&store, &project, until));
        drop(held_gate);
        let released = started.elapsed();
        assert!(
            released < COMMIT_WAIT + std::time::Duration::from_millis(250),
            "{released:?}"
        );
        assert!(
            publication_gate(
                &gate,
                Instant::now() + std::time::Duration::from_millis(200)
            )
            .is_some(),
            "the gate stays taken while the readers are held"
        );
        holder.join().unwrap();
        let tip = store.tip().unwrap();
        assert!(oldest_row(&store, &project, tip).unwrap().is_none());
    }
}
