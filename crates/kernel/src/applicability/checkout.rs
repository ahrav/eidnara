//! Checkout snapshots: worktree-aware open, HEAD resolution, and a
//! content-addressed dirty fingerprint, taken once per request.

use std::cell::OnceCell;
use std::collections::BTreeSet;
use std::ffi::{OsStr, OsString};
use std::io::Read;
use std::os::fd::OwnedFd;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Instant;

use gix::bstr::{BStr, ByteSlice};
use rustix::fs::{self as rfs, AtFlags, OFlags};
use sha2::{Digest, Sha256};

const HASH_CHUNK_BYTES: usize = 64 * 1024;

/// A path re-resolved after containment validation can escape if an ancestor
/// is replaced with a symlink before open, because `NOFOLLOW` only ever
/// guards the final component. Walking one component at a time with
/// `NOFOLLOW` refuses a symlink at every level, and each descriptor pins its
/// directory's inode, so the returned parent cannot be moved out from under
/// the caller.
///
/// `PATH` descriptors allow child resolution with directory search
/// permission. Requiring read access would refuse a tracked file under an
/// execute-only directory that git reads fine, and the resulting
/// `out-of-worktree` token would then stop moving when its content changed. A
/// `PATH` descriptor still serves as the base for `openat`, `statat`, and
/// `readlinkat`.
///
/// `workdir` is trusted; its resolved directory is the containment root.
enum ParentDir {
    Opened(OwnedFd, OsString),
    /// An ancestor does not exist, so nothing beneath it exists either. Read
    /// repair needs that separated from a walk that failed: absence is a
    /// definite answer about the checked path, whereas a refused or unreadable
    /// ancestor hides whatever is really there.
    AncestorAbsent,
    Unresolvable,
}

impl ParentDir {
    /// For callers that owe the same answer however the walk stopped.
    fn opened(self) -> Option<(OwnedFd, OsString)> {
        match self {
            Self::Opened(dir, name) => Some((dir, name)),
            Self::AncestorAbsent | Self::Unresolvable => None,
        }
    }
}

fn open_parent_beneath(workdir: &Path, rela_path: &Path) -> ParentDir {
    let mut names = Vec::new();
    for component in rela_path.components() {
        match component {
            Component::Normal(name) => names.push(name),
            Component::CurDir => {}
            // Absolute roots, prefixes, and `..` leave the worktree.
            _ => return ParentDir::Unresolvable,
        }
    }
    let Some((final_name, ancestors)) = names.split_last() else {
        return ParentDir::Unresolvable;
    };
    let Ok(mut dir) = rfs::open(
        workdir,
        OFlags::PATH | OFlags::DIRECTORY | OFlags::CLOEXEC,
        rfs::Mode::empty(),
    ) else {
        return ParentDir::Unresolvable;
    };
    for ancestor in ancestors {
        match rfs::openat(
            &dir,
            *ancestor,
            OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
            rfs::Mode::empty(),
        ) {
            Ok(next) => dir = next,
            // Only absence is definite. `O_PATH` with `NOFOLLOW` opens a
            // symlinked ancestor rather than refusing it, so `O_DIRECTORY`
            // rejects that link as `ENOTDIR` — indistinguishable here from a
            // plain non-directory, and the link hides whatever it points at.
            // Both stay unresolvable.
            Err(rustix::io::Errno::NOENT) => return ParentDir::AncestorAbsent,
            Err(_) => return ParentDir::Unresolvable,
        }
    }
    ParentDir::Opened(dir, (*final_name).to_os_string())
}

/// A path can be replaced after a stat; validate the opened descriptor
/// instead. A swapped-in symlink would move the read outside the checkout,
/// and a FIFO would block the request without reaching another budget poll,
/// so `NOFOLLOW` and `NONBLOCK` refuse both at open time and the
/// descriptor's own mode settles what was reached.
///
/// `Ok(None)` means no regular file is there — it vanished, or it is a
/// symlink, FIFO, directory, or device. `Err` keeps genuine failures
/// distinguishable, since those hide content that still governs the
/// checkout.
fn open_regular_no_follow_at<Fd: std::os::fd::AsFd>(
    dir: Fd,
    name: &OsStr,
) -> Result<Option<std::fs::File>, rustix::io::Errno> {
    let file = match rfs::openat(
        dir,
        name,
        OFlags::RDONLY | OFlags::NOFOLLOW | OFlags::NONBLOCK | OFlags::CLOEXEC,
        rfs::Mode::empty(),
    ) {
        Ok(file) => std::fs::File::from(file),
        // NOENT is a vanished path; LOOP answers NOFOLLOW on a symlink,
        // NXIO answers NONBLOCK on a reader-less FIFO, and ISDIR answers a
        // directory. All four report the absence of a regular file here
        // rather than a failure to scan one.
        Err(
            rustix::io::Errno::NOENT
            | rustix::io::Errno::LOOP
            | rustix::io::Errno::NXIO
            | rustix::io::Errno::ISDIR,
        ) => return Ok(None),
        Err(error) => return Err(error),
    };
    let stat = rfs::fstat(&file)?;
    if !rfs::FileType::from_raw_mode(stat.st_mode).is_file() {
        return Ok(None);
    }
    Ok(Some(file))
}

/// Worker-thread ceiling for the status scan. Spawn and coordination cost
/// grows with core count while the stat-bound scan does not, so an uncapped
/// scan on a many-core host spends more on threads than on the walk. gix
/// clamps the value to available parallelism on smaller hosts.
const STATUS_SCAN_THREAD_CAP: usize = 4;

/// Deadline plus cooperative interrupt flag threaded through every walk the
/// engine performs. The flag is the shape gix status accepts, so an async
/// host can map cancellation onto it without this crate depending on a
/// runtime.
#[derive(Debug, Clone)]
pub struct EvalBudget {
    deadline: Option<Instant>,
    interrupt: Arc<AtomicBool>,
    /// The flag of the budget this one was linked from; raising it exhausts this budget too, while this budget's own flag leaves it untouched.
    parent: Option<Arc<AtomicBool>>,
}

impl EvalBudget {
    pub fn new(deadline: Option<Instant>, interrupt: Arc<AtomicBool>) -> Self {
        Self {
            deadline,
            interrupt,
            parent: None,
        }
    }

    /// The same deadline under a private interrupt that this budget's cancellation still raises: cancelling the linked budget does not cancel this one.
    pub fn linked(&self) -> Self {
        Self {
            deadline: self.deadline,
            interrupt: Arc::new(AtomicBool::new(false)),
            parent: Some(Arc::clone(&self.interrupt)),
        }
    }

    /// Budget with no deadline and a private interrupt flag.
    pub fn unbounded() -> Self {
        Self::new(None, Arc::new(AtomicBool::new(false)))
    }

    /// The flag gix walks poll; exceeding the deadline also raises it so
    /// in-flight scans stop at their next poll.
    pub(super) fn interrupt_flag(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.interrupt)
    }

    /// The absolute deadline every stage under this budget shares, or `None` for a budget bounded only by cancellation.
    pub fn deadline(&self) -> Option<Instant> {
        self.deadline
    }

    /// The same cancellation with the earlier of this deadline and `deadline`. Crossing either deadline raises the shared interrupt, so the bounded budget cannot outlive the one it came from.
    pub fn bounded_by(&self, deadline: Instant) -> Self {
        Self {
            deadline: Some(self.deadline.map_or(deadline, |own| own.min(deadline))),
            interrupt: Arc::clone(&self.interrupt),
            parent: self.parent.clone(),
        }
    }

    /// Cancellation is irreversible: no method clears `interrupt`.
    pub fn cancel(&self) {
        self.interrupt.store(true, Ordering::Relaxed);
    }

    /// Crossing the deadline stores into the interrupt, so a later poll and
    /// every gix walk sharing the flag stop without re-reading the clock.
    pub fn is_exhausted(&self) -> bool {
        if self.interrupt.load(Ordering::Relaxed) {
            return true;
        }
        if self
            .parent
            .as_ref()
            .is_some_and(|parent| parent.load(Ordering::Relaxed))
        {
            self.interrupt.store(true, Ordering::Relaxed);
            return true;
        }
        match self.deadline {
            Some(deadline) if Instant::now() >= deadline => {
                self.interrupt.store(true, Ordering::Relaxed);
                true
            }
            _ => false,
        }
    }

    pub fn check(&self) -> Result<(), SnapshotError> {
        if self.is_exhausted() {
            Err(SnapshotError::BudgetExhausted)
        } else {
            Ok(())
        }
    }

    /// Both cancellation mechanisms as one value, for the store primitives that
    /// wait on a connection. A budget with no deadline still cancels through its
    /// interrupt, so the interrupt travels with the deadline.
    pub(crate) fn acquire_limit(&self) -> crate::open::AcquireLimit {
        crate::open::AcquireLimit::new(self.deadline, Some(Arc::clone(&self.interrupt)))
            .with_parent(self.parent.clone())
    }
}

/// `DeadlineWatchdog` raises `budget`'s interrupt when its deadline passes or,
/// for a linked budget, when its parent is cancelled, so an in-flight gix walk
/// stops at its next poll; the walk polls only the budget's own flag.
///
/// The wait is a condvar rather than a sleep: `drop` has to stop this thread
/// promptly, and a sleeping thread cannot be woken, which would add the
/// remainder of its nap to every snapshot that finishes early.
/// How often the watchdog looks at a linked budget's parent flag.
const PARENT_POLL: std::time::Duration = std::time::Duration::from_millis(5);

struct DeadlineWatchdog {
    stop: Arc<(Mutex<bool>, Condvar)>,
    handle: Option<std::thread::JoinHandle<()>>,
}

impl DeadlineWatchdog {
    /// A refused thread is a scan failure, not a panic: thread creation fails
    /// under process or container thread limits, which is a load condition
    /// this request path has to survive.
    fn arm(budget: &EvalBudget) -> Result<Option<Self>, SnapshotError> {
        let parent = budget.parent.clone();
        if budget.deadline.is_none() && parent.is_none() {
            return Ok(None);
        }
        let deadline = budget.deadline;
        let interrupt = budget.interrupt_flag();
        let stop = Arc::new((Mutex::new(false), Condvar::new()));
        let signal = Arc::clone(&stop);
        let spawned = std::thread::Builder::new()
            .name("applicability-deadline".to_string())
            .spawn(move || {
                let (lock, woken) = &*signal;
                // A poisoned lock still carries the flag, and its only writer sets
                // it to `true`, so an unwind mid-update cannot invent a stop.
                let mut stop = lock.lock().unwrap_or_else(PoisonError::into_inner);
                while !*stop {
                    let now = Instant::now();
                    if deadline.is_some_and(|deadline| now >= deadline)
                        || parent
                            .as_ref()
                            .is_some_and(|parent| parent.load(Ordering::Relaxed))
                    {
                        interrupt.store(true, Ordering::Relaxed);
                        return;
                    }
                    // A parent flag has no wakeup of its own, so it is polled; the deadline is waited for exactly.
                    let until_deadline = deadline.map_or(PARENT_POLL, |deadline| deadline - now);
                    let wait = if parent.is_some() {
                        until_deadline.min(PARENT_POLL)
                    } else {
                        until_deadline
                    };
                    // The guard is held across the deadline test, so a `drop`
                    // racing this wait cannot signal into the gap and be missed.
                    stop = woken
                        .wait_timeout(stop, wait)
                        .unwrap_or_else(PoisonError::into_inner)
                        .0;
                }
            });
        let handle = spawned
            .map_err(|error| SnapshotError::Scan(format!("deadline watchdog thread: {error}")))?;
        Ok(Some(Self {
            stop,
            handle: Some(handle),
        }))
    }
}

impl Drop for DeadlineWatchdog {
    fn drop(&mut self) {
        let (lock, woken) = &*self.stop;
        {
            let mut stop = lock.lock().unwrap_or_else(PoisonError::into_inner);
            *stop = true;
        }
        woken.notify_all();
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
    }
}

/// Why a checkout snapshot could not be taken. Every variant renders the
/// request's objects uncertain; none of them is a store failure.
#[derive(thiserror::Error, Debug, Clone, PartialEq, Eq)]
pub enum SnapshotError {
    /// The path is not a git checkout this engine can open.
    #[error("checkout open failed: {0}")]
    Open(String),
    /// The checkout has no resolvable HEAD commit (unborn branch).
    #[error("checkout has no resolvable HEAD commit")]
    NoHead,
    /// Deadline exceeded or interrupt raised; partial results discarded.
    #[error("evaluation budget exhausted")]
    BudgetExhausted,
    /// The status scan or object access failed mid-walk.
    #[error("checkout status scan failed: {0}")]
    Scan(String),
}

/// One scan's budget together with its submodule nesting depth. Recursing
/// into a dirty gitlink re-enters the scan, so the depth travels with the
/// budget rather than widening four private signatures.
#[derive(Clone, Copy)]
struct ScanCtx<'a> {
    budget: &'a EvalBudget,
    depth: u32,
}

impl<'a> ScanCtx<'a> {
    /// Nesting beyond this depth ends the scan rather than keying a gitlink
    /// whose contents went unread.
    const MAX_SUBMODULE_DEPTH: u32 = 3;

    fn root(budget: &'a EvalBudget) -> Self {
        Self { budget, depth: 0 }
    }

    fn check(&self) -> Result<(), SnapshotError> {
        self.budget.check()
    }

    /// The context one submodule deeper, or `None` at the depth limit.
    fn nested(&self) -> Option<Self> {
        (self.depth < Self::MAX_SUBMODULE_DEPTH).then_some(Self {
            budget: self.budget,
            depth: self.depth + 1,
        })
    }
}

/// One uncommitted entry: repo-relative path, status label, and a content
/// address (blob/content hash, or a fixed token for deletions).
///
/// `path_encoding` distinguishes valid UTF-8 paths from lossy renderings of
/// non-UTF-8 paths. Without it, a file named exactly like some byte path's
/// lossy rendering yields an identical tuple, so the set keeps one entry
/// while the two checkouts it stands for hold different bytes.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct DirtyEntry {
    pub path: String,
    pub path_encoding: PathEncoding,
    /// The path exactly as the repository holds it. `path` is a rendering for
    /// display and fingerprinting and is lossy for bytes that are not valid
    /// UTF-8, so only these bytes identify the file; a rendering cannot say
    /// where loss occurred, which leaves even its prefixes ambiguous.
    pub raw_path: Vec<u8>,
    pub status: &'static str,
    pub content_hash: String,
}

/// Whether `DirtyEntry::path` is the path itself or a lossy rendering of
/// bytes that are not valid UTF-8.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum PathEncoding {
    Utf8,
    /// Lossy rendering with a digest of the raw bytes appended.
    LossyWithDigest,
}

impl DirtyEntry {
    /// Whether this entry records an uncommitted change, as opposed to an index
    /// bookkeeping flag on a path whose worktree state still matches the index.
    ///
    /// `skip_worktree` and `assume_valid` entries are keyed straight from the
    /// index so a fingerprint covers state the walk skips. Git reports both
    /// clean, and a sparse checkout marks every unmaterialized path
    /// `skip_worktree`, so treating them as dirty would gate every object
    /// declaring such a path forever.
    ///
    /// A flagged path whose bytes or mode no longer match the index has a `_modified` status, so this method returns true.
    pub fn is_uncommitted_change(&self) -> bool {
        !matches!(self.status, "skip_worktree" | "assume_valid")
    }
}

impl PathEncoding {
    pub(super) fn as_bytes(self) -> &'static [u8] {
        match self {
            Self::Utf8 => b"utf8",
            Self::LossyWithDigest => b"lossy",
        }
    }
}

/// Frozen view of one checkout, taken once per request: identity, HEAD,
/// repository state, and the dirty state. Cache keys derive from `identity`,
/// `head`, `repository_state`, and the dirty entries an object declares; the
/// open repository handle serves the request's object-database work and is
/// never cached.
pub struct CheckoutSnapshot {
    repo: gix::Repository,
    identity: String,
    head: String,
    repository_state: String,
    dirty_fingerprint: String,
    dirty_entries: Vec<DirtyEntry>,
    /// The index the dirty scan compared against. A check that revalidates a
    /// path against "the index" has to mean this one: a stage after the
    /// snapshot would otherwise agree with the edit it staged.
    index: gix::worktree::Index,
    shallow: bool,
    commit_graph: OnceCell<Option<gix::commitgraph::Graph>>,
}

impl CheckoutSnapshot {
    /// The index the dirty scan compared against.
    pub(super) fn index(&self) -> &gix::index::State {
        &self.index
    }

    /// The submodule at `gitlink`, opened the way the nested scan opened it,
    /// with the index it currently holds. `None` when it cannot be opened.
    pub(super) fn nested_index(&self, gitlink: &str) -> Option<PinnedRepository> {
        let workdir = self.repo.workdir()?;
        let (dir, name) = open_parent_beneath(workdir, Path::new(gitlink)).opened()?;
        submodule_repo_at(&dir, name.as_os_str())
    }

    /// Stable per-worktree identity: the resolved `.git` directory, which
    /// distinguishes linked worktrees sharing one object store. This is
    /// deliberately not a project identity (clones stay distinct).
    pub fn identity(&self) -> &str {
        &self.identity
    }

    /// HEAD commit OID, lower hex.
    pub fn head(&self) -> &str {
        &self.head
    }

    /// `repository_state` digests sparse-checkout configuration and shallow boundary.
    ///
    /// Unshallowing or a sparse-pattern edit moves neither HEAD nor the
    /// worktree, so a cache key for a verdict that read history reach or path
    /// materialization has to carry this generation.
    ///
    /// Object availability is deliberately outside it: a fetch can supply a
    /// missing object without moving HEAD, the worktree, sparse configuration,
    /// or the shallow file, so a verdict that rested on an absent object must
    /// not be retained against this generation at all.
    pub fn repository_state(&self) -> &str {
        &self.repository_state
    }

    /// Whether the repository was shallow when this snapshot was taken.
    ///
    /// A shallow boundary truncates every graph walk, so a negative ancestry
    /// result cannot be trusted. Readers take it from here rather than from
    /// the live repository, which can be deepened or re-truncated after the
    /// fingerprint was fixed.
    pub fn is_shallow(&self) -> bool {
        self.shallow
    }

    /// Whether sparse configuration and the shallow boundary still match the
    /// state this snapshot's cache keys record.
    ///
    /// The keys record that state once, while a graph walk reads the live
    /// repository later. A concurrent fetch between the two makes a walk
    /// answer for a boundary the key does not name, and a boundary that moves
    /// away and back leaves that answer reachable under the original key.
    /// State that cannot be re-read counts as moved: an unverifiable boundary
    /// is no basis for retaining a verdict derived from one.
    pub(super) fn repository_state_still_current(&self, budget: &EvalBudget) -> bool {
        let ctx = ScanCtx::root(budget);
        match repository_state(&self.repo, &ctx) {
            Ok((state, _)) => format!("{state:x}") == self.repository_state,
            Err(_) => false,
        }
    }

    /// Digest over the sorted set of (path, status, content hash) for
    /// staged, unstaged, untracked, and conflicted entries.
    pub fn dirty_fingerprint(&self) -> &str {
        &self.dirty_fingerprint
    }

    pub fn dirty_entries(&self) -> &[DirtyEntry] {
        &self.dirty_entries
    }

    pub(crate) fn repo(&self) -> &gix::Repository {
        &self.repo
    }

    pub(crate) fn revision_graph<T>(
        &self,
    ) -> gix::revwalk::Graph<'_, '_, gix::revwalk::graph::Commit<T>> {
        let commit_graph = self
            .commit_graph
            .get_or_init(|| self.repo.commit_graph_if_enabled().ok().flatten());
        self.repo.revision_graph(commit_graph.as_ref())
    }
}

/// Shape of one worktree entry, established without following a symlink at any
/// level — ancestor or final.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum WorktreeEntry {
    RegularFile {
        /// Owner execute bit, which is what git records as mode 100755.
        executable: bool,
    },
    Absent,
    Symlink,
    Directory,
    /// Present as something no reader can consume: FIFO, socket, device.
    Other,
    /// The declared spelling leaves the worktree, or its ancestors could not be
    /// walked beneath it.
    Unresolvable(String),
}

impl CheckoutSnapshot {
    /// Inspects `rela_path` beneath the worktree without traversing a symlink.
    ///
    /// `open_parent_beneath` pins each ancestor inode, preventing a concurrent
    /// checkout from redirecting `worktree_entry` through a replacement symlink.
    pub(super) fn worktree_entry(&self, rela_path: &str) -> WorktreeEntry {
        let Some(workdir) = self.repo.workdir() else {
            return WorktreeEntry::Unresolvable(format!(
                "path {rela_path} has no worktree to resolve against"
            ));
        };
        // A malformed spelling and an ancestor that cannot be walked both stop
        // `open_parent_beneath`, and read repair needs them distinguished.
        if !Path::new(rela_path)
            .components()
            .all(|component| matches!(component, Component::Normal(_)))
        {
            return WorktreeEntry::Unresolvable(format!(
                "path {rela_path} is not a plain relative path inside the checkout"
            ));
        }
        let (dir, name) = match open_parent_beneath(workdir, Path::new(rela_path)) {
            ParentDir::Opened(dir, name) => (dir, name),
            // Nothing exists beneath a missing ancestor, so the checked path is
            // definitely absent rather than unexamined.
            ParentDir::AncestorAbsent => return WorktreeEntry::Absent,
            ParentDir::Unresolvable => {
                return WorktreeEntry::Unresolvable(format!(
                    "path {rela_path} does not resolve beneath this checkout's worktree"
                ));
            }
        };
        match rfs::statat(&dir, name.as_os_str(), AtFlags::SYMLINK_NOFOLLOW) {
            Ok(stat) => {
                let kind = rfs::FileType::from_raw_mode(stat.st_mode);
                if kind.is_file() {
                    WorktreeEntry::RegularFile {
                        executable: stat.st_mode & 0o100 != 0,
                    }
                } else if kind.is_symlink() {
                    WorktreeEntry::Symlink
                } else if kind.is_dir() {
                    WorktreeEntry::Directory
                } else {
                    WorktreeEntry::Other
                }
            }
            Err(rustix::io::Errno::NOENT) => WorktreeEntry::Absent,
            Err(error) => WorktreeEntry::Unresolvable(format!(
                "path {rela_path} could not be inspected: {error}"
            )),
        }
    }

    /// Opens `rela_path` beneath the worktree as a regular file, following no
    /// symlink at any level. `Ok(None)` means no regular file is there.
    pub(super) fn open_worktree_regular(
        &self,
        rela_path: &str,
    ) -> Result<Option<std::fs::File>, rustix::io::Errno> {
        let Some(workdir) = self.repo.workdir() else {
            return Ok(None);
        };
        let Some((dir, name)) = open_parent_beneath(workdir, Path::new(rela_path)).opened() else {
            return Ok(None);
        };
        open_regular_no_follow_at(&dir, name.as_os_str())
    }
}

impl std::fmt::Debug for CheckoutSnapshot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CheckoutSnapshot")
            .field("identity", &self.identity)
            .field("head", &self.head)
            .field("dirty_fingerprint", &self.dirty_fingerprint)
            .field("dirty_entries", &self.dirty_entries.len())
            .finish()
    }
}

/// Whether each directory that `repo`, opened at `path`, is read from lies in a view where `path` does
/// ([`lease::keeps_to_views`]). Plain words name such a directory: those of a `.git` file, of `commondir`, of
/// `objects/info/alternates` and of `core.worktree`. The open has read the configuration and the head of what they name
/// by then, and whoever can write them can change them behind this look.
pub fn repository_keeps_to_views(path: &Path, repo: &gix::Repository) -> bool {
    if !lease::follows_no_links(path) {
        return true;
    }
    let objects = repo.objects.store_ref().path();
    let alternates = std::env::current_dir()
        .ok()
        .and_then(|cwd| gix::odb::alternate::resolve(objects.to_owned(), &cwd).ok());
    let read = [repo.git_dir(), repo.common_dir(), objects];
    alternates.is_some_and(|alternates| {
        (read.into_iter().chain(repo.workdir()))
            .chain(alternates.iter().map(PathBuf::as_path))
            .all(lease::follows_no_links)
    })
}

/// `Options::isolated()` skips installation, user, and system configuration
/// but still reads `.git/config`; see [`strip_command_config`].
fn open_isolated(path: &Path) -> Result<gix::Repository, SnapshotError> {
    let mut repo = gix::open_opts(path, gix::open::Options::isolated())
        .map_err(|error| SnapshotError::Open(error.to_string()))?;
    if !repository_keeps_to_views(path, &repo) {
        return Err(SnapshotError::Open(
            "the repository lies outside the folders that this daemon serves".to_owned(),
        ));
    }
    strip_command_config(&mut repo)?;
    Ok(repo)
}

/// gix trusts `.git/config` when the current user owns the Git directory.
/// The status walk runs a `filter.<name>.clean` or `filter.<name>.process`
/// command selected by `.gitattributes` while comparing a modified file.
/// The diff and merge keys name commands the same way.
/// The edit is in-memory only: the on-disk config is never rewritten.
fn strip_command_config(repo: &mut gix::Repository) -> Result<(), SnapshotError> {
    let mut config = repo.config_snapshot_mut();
    let filter_ids: Vec<_> = config
        .sections_and_ids_by_name("filter")
        .into_iter()
        .flatten()
        .map(|(_, id)| id)
        .collect();
    for id in filter_ids {
        config.remove_section_by_id(id);
    }
    for (section, keys) in [
        ("diff", &["textconv", "command"][..]),
        ("merge", &["driver"][..]),
    ] {
        let ids: Vec<_> = config
            .sections_and_ids_by_name(section)
            .into_iter()
            .flatten()
            .map(|(_, id)| id)
            .collect();
        for id in ids {
            let Some(mut section) = config.section_mut_by_id(id) else {
                continue;
            };
            for key in keys {
                while section.remove(key).is_some() {}
            }
        }
    }
    config
        .commit()
        .map(|_| ())
        .map_err(|error| SnapshotError::Open(error.to_string()))
}

/// Takes the once-per-request checkout snapshot: HEAD plus a full status
/// scan under `budget`. Interruption or deadline exhaustion discards the
/// partial scan; a fingerprint is never built from a prefix of the walk.
pub fn snapshot_checkout(
    path: &Path,
    budget: &EvalBudget,
) -> Result<CheckoutSnapshot, SnapshotError> {
    budget.check()?;
    let mut repo = open_isolated(path)?;
    // Resolution re-reads the same commits and trees across anchors.
    repo.object_cache_size_if_unset(4 * 1024 * 1024);
    let identity = checkout_identity(&repo)?;
    let head = repo
        .head_id()
        .map_err(|_| SnapshotError::NoHead)?
        .detach()
        .to_string();
    // The scan polls between items and a clean checkout emits none;
    // `DeadlineWatchdog` interrupts the scan at `budget`'s deadline.
    let watchdog = DeadlineWatchdog::arm(budget)?;
    let ctx = ScanCtx::root(budget);
    let (dirty_entries, index) = scan_dirty_entries(&repo, &ctx)?;
    // A concurrent checkout, reset, or branch switch can pair old HEAD with
    // new index/worktree state; the scan rejects that inconsistent snapshot.
    let head_after = repo
        .head_id()
        .map_err(|_| SnapshotError::NoHead)?
        .detach()
        .to_string();
    if head_after != head {
        return Err(SnapshotError::Scan(
            "HEAD moved during the status scan".to_string(),
        ));
    }
    let (repository_state, shallow) = repository_state(&repo, &ctx)?;
    let dirty_fingerprint = fingerprint_entries(&dirty_entries, &repository_state, &ctx)?;
    // Stop the watchdog before the last check, so neither the fingerprint nor
    // the watchdog's own teardown can carry a cacheable snapshot past the
    // deadline that the scan's final poll still satisfied.
    drop(watchdog);
    budget.check()?;
    Ok(CheckoutSnapshot {
        repo,
        identity,
        head,
        repository_state: format!("{repository_state:x}"),
        dirty_fingerprint,
        dirty_entries,
        index,
        shallow,
        commit_graph: OnceCell::new(),
    })
}

fn checkout_identity(repo: &gix::Repository) -> Result<String, SnapshotError> {
    let git_dir = repo
        .git_dir()
        .canonicalize()
        .map_err(|error| SnapshotError::Open(error.to_string()))?;
    // The digest suffix distinguishes non-UTF-8 git-dir paths that share a
    // lossy string, and the tag keeps the two encodings disjoint: a checkout
    // whose valid path reads exactly like some lossy rendering would
    // otherwise share an identity with the bytes it stands for.
    match git_dir.to_str() {
        Some(utf8) => Ok(format!("utf8:{utf8}")),
        None => {
            let raw = git_dir.as_os_str().as_encoded_bytes();
            Ok(format!(
                "lossy:{}#x{:x}",
                git_dir.to_string_lossy(),
                Sha256::digest(raw)
            ))
        }
    }
}

fn scan_dirty_entries(
    repo: &gix::Repository,
    ctx: &ScanCtx<'_>,
) -> Result<(Vec<DirtyEntry>, gix::worktree::Index), SnapshotError> {
    use gix::status::Item;

    // Read before the walk and verified after it, so the index the flagged
    // entries and later checks compare against is the one the walk saw.
    let index = repo
        .index_or_empty()
        .map_err(|error| SnapshotError::Scan(error.to_string()))?;
    let platform = repo
        .status(gix::progress::Discard)
        .map_err(|error| SnapshotError::Scan(error.to_string()))?
        .should_interrupt_owned(ctx.budget.interrupt_flag())
        // Collapsed untracked directories share one content-less fingerprint
        // entry; `Files` also overrides `status.showUntrackedFiles`.
        .untracked_files(gix::status::UntrackedFiles::Files)
        // Rename tracking would fold a delete+add pair into one entry;
        // the fingerprint wants the raw path set.
        .index_worktree_rewrites(None)
        .index_worktree_options_mut(|opts| opts.thread_limit = Some(STATUS_SCAN_THREAD_CAP))
        .tree_index_track_renames(gix::status::tree_index::TrackRenames::Disabled);
    let iter = platform
        .into_iter(None)
        .map_err(|error| SnapshotError::Scan(error.to_string()))?;

    let mut entries = BTreeSet::new();
    for item in iter {
        ctx.check()?;
        let item = item.map_err(|error| SnapshotError::Scan(error.to_string()))?;
        let entry = match item {
            Item::IndexWorktree(item) => index_worktree_entry(repo, item, ctx)?,
            Item::TreeIndex(change) => Some(tree_index_entry(&change)),
        };
        if let Some(entry) = entry {
            entries.insert(entry);
        }
    }
    ctx.check()?;
    // The status walk skips stats for assume-valid entries and reports
    // skip-worktree entries clean whether or not a file is materialized, so
    // both classes are keyed straight from the index instead.
    let index_after = repo
        .index_or_empty()
        .map_err(|error| SnapshotError::Scan(error.to_string()))?;
    if index_after.checksum() != index.checksum() {
        return Err(SnapshotError::Scan(
            "index moved during the status scan".to_string(),
        ));
    }
    let capabilities = repo
        .filesystem_options()
        .map_err(|error| SnapshotError::Scan(error.to_string()))?;
    let mut filters = None;
    for entry in index.entries() {
        use gix::index::entry::Flags;
        // `ctx.check()` precedes classification so every entry observes
        // cancellation during large scans. Ordinary entries reach `continue`
        // without per-entry work, so polling only on the rare classes would
        // walk a whole index past an armed deadline.
        ctx.check()?;
        let (bookkeeping, modified) = if entry.flags.contains(Flags::SKIP_WORKTREE) {
            ("skip_worktree", "skip_worktree_modified")
        } else if entry.flags.contains(Flags::ASSUME_VALID) {
            ("assume_valid", "assume_valid_modified")
        } else {
            continue;
        };
        let rela_path = entry.path(&index);
        let (path, path_encoding, raw_path) = encode_path(rela_path);
        // A chmod moves the git entry mode while the bytes stay equal, so
        // the mode tag participates alongside the content hash. The index
        // blob id separates two absent-file states whose staged content
        // differs.
        let worktree = worktree_hash(repo, rela_path, ctx)?;
        // Git skips index comparisons for SKIP_WORKTREE and ASSUME_VALID.
        let unmaterialized = worktree.missing && bookkeeping == "skip_worktree";
        let status = if unmaterialized
            || worktree.matches_index_entry(entry, capabilities)
            || normalized_blob_matches(
                repo,
                &index,
                &mut filters,
                rela_path,
                entry,
                capabilities,
                ctx,
            )? {
            bookkeeping
        } else {
            modified
        };
        entries.insert(DirtyEntry {
            content_hash: format!("{}:{}:{}", entry.id, worktree.content, worktree.mode),
            path,
            path_encoding,
            raw_path,
            status,
        });
    }
    Ok((entries.into_iter().collect(), index))
}

fn index_worktree_entry(
    repo: &gix::Repository,
    item: gix::status::index_worktree::Item,
    ctx: &ScanCtx<'_>,
) -> Result<Option<DirtyEntry>, SnapshotError> {
    use gix::status::index_worktree::Item;
    use gix::status::plumbing::index_as_worktree::{Change, EntryStatus};

    match item {
        Item::Modification {
            rela_path, status, ..
        } => {
            let (path, path_encoding, raw_path) = encode_path(rela_path.as_ref());
            let entry = match status {
                EntryStatus::Conflict { .. } => Some(DirtyEntry {
                    content_hash: conflict_content_hash(repo, rela_path.as_ref(), ctx)?,
                    path,
                    path_encoding,
                    raw_path,
                    status: "conflicted",
                }),
                EntryStatus::Change(Change::Removed) => Some(DirtyEntry {
                    path,
                    path_encoding,
                    raw_path,
                    status: "removed",
                    content_hash: "absent".to_string(),
                }),
                // The mode tag joins the content hash for the same reason it
                // does on assume-valid and skip-worktree entries: a chmod
                // moves git's worktree mode between 100644 and 100755 while
                // the bytes stay equal, and a file that is already dirty by
                // content would otherwise absorb that move unrecorded.
                EntryStatus::Change(_) => Some(DirtyEntry {
                    content_hash: worktree_hash(repo, rela_path.as_ref(), ctx)?.with_mode(),
                    path,
                    path_encoding,
                    raw_path,
                    status: "modified",
                }),
                EntryStatus::IntentToAdd => Some(DirtyEntry {
                    content_hash: worktree_hash(repo, rela_path.as_ref(), ctx)?.with_mode(),
                    path,
                    path_encoding,
                    raw_path,
                    status: "intent_to_add",
                }),
                // A racy stat with unchanged content is not dirty.
                EntryStatus::NeedsUpdate(_) => None,
            };
            Ok(entry)
        }
        Item::DirectoryContents { entry, .. } => {
            if !matches!(entry.status, gix::dir::entry::Status::Untracked) {
                return Ok(None);
            }
            let (path, path_encoding, raw_path) = encode_path(entry.rela_path.as_ref());
            if entry.disk_kind.is_some_and(|kind| kind.is_dir()) {
                // `UntrackedFiles::Files` emits contained files individually,
                // so directory entries have no content to hash.
                return Ok(Some(DirtyEntry {
                    path,
                    path_encoding,
                    raw_path,
                    status: "untracked",
                    content_hash: "directory".to_string(),
                }));
            }
            Ok(Some(DirtyEntry {
                content_hash: worktree_content_hash(repo, entry.rela_path.as_ref(), ctx)?,
                path,
                path_encoding,
                raw_path,
                status: "untracked",
            }))
        }
        // Rewrites are disabled in the scan configuration.
        Item::Rewrite { .. } => Ok(None),
    }
}

/// The digest suffix distinguishes non-UTF-8 paths that share a lossy
/// string.
fn encode_path(rela_path: &BStr) -> (String, PathEncoding, Vec<u8>) {
    let raw = rela_path.as_bytes().to_vec();
    match rela_path.to_str() {
        Ok(utf8) => (utf8.to_owned(), PathEncoding::Utf8, raw),
        Err(_) => (
            format!(
                "{}#x{:x}",
                rela_path.to_str_lossy(),
                Sha256::digest(rela_path.as_bytes())
            ),
            PathEncoding::LossyWithDigest,
            raw,
        ),
    }
}

fn tree_index_entry(change: &gix::diff::index::Change) -> DirtyEntry {
    use gix::diff::index::Change;
    let (status, location, id): (&'static str, _, _) = match change {
        Change::Addition {
            location,
            id,
            entry_mode,
            ..
        } => (
            "staged_added",
            location,
            format!("{}:{:o}", id.as_ref(), entry_mode.bits()),
        ),
        Change::Deletion { location, .. } => ("staged_removed", location, "absent".to_string()),
        Change::Modification {
            location,
            id,
            entry_mode,
            ..
        } => (
            "staged_modified",
            location,
            format!("{}:{:o}", id.as_ref(), entry_mode.bits()),
        ),
        Change::Rewrite {
            location,
            entry_mode,
            id,
            ..
        } => (
            "staged_rewritten",
            location,
            format!("{}:{:o}", id.as_ref(), entry_mode.bits()),
        ),
    };
    let (path, path_encoding, raw_path) = encode_path(location.as_ref());
    DirtyEntry {
        path,
        path_encoding,
        raw_path,
        status,
        content_hash: id,
    }
}

/// Content hash of a worktree file, so the fingerprint changes exactly when
/// content changes (stat-only churn keeps the same key).
///
/// Symlinks hash their target path rather than the pointee.
/// Non-regular files use a fixed token because opening them can block forever.
fn worktree_content_hash(
    repo: &gix::Repository,
    rela_path: &BStr,
    ctx: &ScanCtx<'_>,
) -> Result<String, SnapshotError> {
    Ok(worktree_hash(repo, rela_path, ctx)?.content)
}

/// Content hash and mode tag of one worktree path, both derived from the same
/// `statat`, so the pair describes one observation of the file rather than two
/// that a concurrent change could split.
struct WorktreeHash {
    content: String,
    /// `symlink`, `dir`, `exec`, `file`, or `absent` for a path that could not
    /// be inspected.
    mode: &'static str,
    /// Git object id for the path (blob id of the bytes or link target, HEAD
    /// of a clean gitlink), or `None` when unavailable.
    object_id: Option<gix::ObjectId>,
    /// The path definitely does not exist. False for every other `absent`
    /// outcome, where a refused or unreadable ancestor hides what is there.
    missing: bool,
}

impl WorktreeHash {
    fn absent(content: &str) -> Self {
        Self {
            content: content.to_string(),
            mode: "absent",
            object_id: None,
            missing: false,
        }
    }

    fn missing(content: &str) -> Self {
        Self {
            missing: true,
            ..Self::absent(content)
        }
    }

    /// `<content>:<mode>`, the dirty-entry key shape for a tracked path.
    fn with_mode(&self) -> String {
        format!("{}:{}", self.content, self.mode)
    }

    fn matches_index_entry(
        &self,
        entry: &gix::index::Entry,
        capabilities: gix::fs::Capabilities,
    ) -> bool {
        tracked_mode_matches(entry.mode, self.mode, capabilities)
            && self.object_id == Some(entry.id)
    }
}

/// Whether an observed worktree kind (`file`, `exec`, `symlink`, `dir`) is the
/// one `mode` records, under the repository's filesystem capabilities: with
/// `core.fileMode=false` git ignores the executable bit, and with
/// `core.symlinks=false` an indexed symlink is checked out as a regular file
/// holding the link target.
pub(super) fn tracked_mode_matches(
    mode: gix::index::entry::Mode,
    observed: &str,
    capabilities: gix::fs::Capabilities,
) -> bool {
    use gix::index::entry::Mode;
    let regular = matches!(observed, "file" | "exec");
    match mode {
        Mode::FILE => observed == "file" || (!capabilities.executable_bit && regular),
        Mode::FILE_EXECUTABLE => observed == "exec" || (!capabilities.executable_bit && regular),
        Mode::SYMLINK => observed == "symlink" || (!capabilities.symlink && regular),
        Mode::COMMIT => observed == "dir",
        _ => false,
    }
}

/// Largest file run through the worktree-to-git conversion; beyond it a raw
/// mismatch stands as modified.
const MAX_NORMALIZED_BLOB_BYTES: u64 = 32 * 1024 * 1024;

/// Blob id of `src` after git's built-in worktree-to-git conversions (`eol`,
/// `ident`, `working-tree-encoding`) for `rela_path`, or `None` when no
/// conversion applies or the result is not usable. A `text eol=crlf` attribute
/// keeps CRLF bytes in the worktree over an LF blob, so raw bytes alone would
/// report a clean file as modified. External drivers are stripped at open, so
/// `Process` cannot occur and is treated as no result.
pub(super) fn normalized_blob_id_in(
    repo: &gix::Repository,
    index: &gix::index::State,
    rela_path: &str,
    bytes: &[u8],
) -> Option<gix::ObjectId> {
    let mut filters = None;
    normalized_blob_id(repo, index, &mut filters, Path::new(rela_path), bytes)
}

fn normalized_blob_id<'repo>(
    repo: &'repo gix::Repository,
    index: &gix::index::State,
    filters: &mut Option<gix::filter::Pipeline<'repo>>,
    rela_path: &Path,
    src: impl Read,
) -> Option<gix::ObjectId> {
    use gix::filter::plumbing::pipeline::convert::ToGitOutcome;

    if filters.is_none() {
        *filters = Some(repo.filter_pipeline(None).ok()?.0);
    }
    let pipeline = filters.as_mut()?;
    let bounded = src.take(MAX_NORMALIZED_BLOB_BYTES + 1);
    let outcome = pipeline.convert_to_git(bounded, rela_path, index).ok()?;
    let ToGitOutcome::Buffer(normalized) = outcome else {
        return None;
    };
    if normalized.len() as u64 > MAX_NORMALIZED_BLOB_BYTES {
        return None;
    }
    gix::objs::compute_hash(repo.object_hash(), gix::objs::Kind::Blob, normalized).ok()
}

/// Whether a regular file whose raw bytes differ from `entry` still equals it
/// after git's built-in worktree-to-git conversions; see [`normalized_blob_id`].
fn normalized_blob_matches<'repo>(
    repo: &'repo gix::Repository,
    index: &gix::index::State,
    filters: &mut Option<gix::filter::Pipeline<'repo>>,
    rela_path: &BStr,
    entry: &gix::index::Entry,
    capabilities: gix::fs::Capabilities,
    ctx: &ScanCtx<'_>,
) -> Result<bool, SnapshotError> {
    use gix::index::entry::Mode;

    if !matches!(entry.mode, Mode::FILE | Mode::FILE_EXECUTABLE) {
        return Ok(false);
    }
    ctx.check()?;
    let Some(workdir) = repo.workdir() else {
        return Ok(false);
    };
    let Ok(path) = gix::path::try_from_bstr(rela_path) else {
        return Ok(false);
    };
    let Some((dir, name)) = open_parent_beneath(workdir, &path).opened() else {
        return Ok(false);
    };
    let Ok(Some(file)) = open_regular_no_follow_at(&dir, name.as_os_str()) else {
        return Ok(false);
    };
    let Ok(stat) = rfs::fstat(&file) else {
        return Ok(false);
    };
    let observed = if stat.st_mode & 0o100 != 0 {
        "exec"
    } else {
        "file"
    };
    if !tracked_mode_matches(entry.mode, observed, capabilities)
        || u64::try_from(stat.st_size).unwrap_or(u64::MAX) > MAX_NORMALIZED_BLOB_BYTES
    {
        return Ok(false);
    }
    Ok(normalized_blob_id(repo, index, filters, &path, file) == Some(entry.id))
}

fn worktree_hash(
    repo: &gix::Repository,
    rela_path: &BStr,
    ctx: &ScanCtx<'_>,
) -> Result<WorktreeHash, SnapshotError> {
    ctx.check()?;
    let Some(workdir) = repo.workdir() else {
        return Ok(WorktreeHash::absent("no-worktree"));
    };
    // A lossy conversion would look up the wrong file for non-UTF-8 names.
    let Ok(rela_path) = gix::path::try_from_bstr(rela_path) else {
        return Ok(WorktreeHash::absent("unreadable"));
    };
    let (dir, name) = match open_parent_beneath(workdir, &rela_path) {
        ParentDir::Opened(dir, name) => (dir, name),
        ParentDir::AncestorAbsent => return Ok(WorktreeHash::missing("out-of-worktree")),
        ParentDir::Unresolvable => return Ok(WorktreeHash::absent("out-of-worktree")),
    };
    // Inspection failures use `unreadable`, distinct from content hashes.
    let stat = match rfs::statat(&dir, name.as_os_str(), AtFlags::SYMLINK_NOFOLLOW) {
        Ok(stat) => stat,
        Err(rustix::io::Errno::NOENT) => return Ok(WorktreeHash::missing("unreadable")),
        Err(_) => return Ok(WorktreeHash::absent("unreadable")),
    };
    let mode = mode_tag(&stat);
    let content = |content: String, object_id: Option<gix::ObjectId>| WorktreeHash {
        content,
        mode,
        object_id,
        missing: false,
    };
    let file_type = rfs::FileType::from_raw_mode(stat.st_mode);
    if file_type.is_symlink() {
        let Ok(target) = rfs::readlinkat(&dir, name.as_os_str(), Vec::new()) else {
            return Ok(content("unreadable".to_string(), None));
        };
        let mut hash = Sha256::new();
        hash.update(b"symlink\0");
        hash.update(target.as_bytes());
        let blob =
            gix::objs::compute_hash(repo.object_hash(), gix::objs::Kind::Blob, target.as_bytes())
                .ok();
        return Ok(content(format!("symlink:{:x}", hash.finalize()), blob));
    }
    if !file_type.is_file() {
        if file_type.is_dir() {
            // A dirty tracked gitlink resolves to a directory; its HEAD and
            // its own uncommitted state are the content that moved.
            let gitlink = submodule_hash_at(&dir, name.as_os_str(), ctx)?;
            return Ok(content(gitlink.content, gitlink.head));
        }
        return Ok(content("not-a-regular-file".to_string(), None));
    }
    let mut file = match open_regular_no_follow_at(&dir, name.as_os_str()) {
        Ok(Some(file)) => file,
        // The path changed kind under the classification above.
        Ok(None) => return Ok(content("unreadable".to_string(), None)),
        // A failure to read hides content that still governs the checkout, so
        // it must not collapse onto a fixed token that two different dirty
        // states would share.
        Err(error) => return Err(SnapshotError::Scan(error.to_string())),
    };
    // A file that grows under the read gets no blob id, which reads as not
    // matching the index: the conservative direction.
    let expected_len = u64::try_from(stat.st_size).unwrap_or(0);
    let mut blob = gix::hash::hasher(repo.object_hash());
    blob.update(&gix::objs::encode::loose_header(
        gix::objs::Kind::Blob,
        expected_len,
    ));
    let mut hash = Sha256::new();
    let folded = fold_open_file(&mut hash, &mut file, ctx, &mut |chunk| blob.update(chunk))?;
    let blob = (folded == expected_len)
        .then(|| blob.try_finalize().ok())
        .flatten();
    Ok(content(format!("{:x}", hash.finalize()), blob))
}

/// Git reads executability from the owner bit alone, so a
/// group-executable-only file has mode 100644.
fn mode_tag(stat: &rfs::Stat) -> &'static str {
    let file_type = rfs::FileType::from_raw_mode(stat.st_mode);
    if file_type.is_symlink() {
        return "symlink";
    }
    if file_type.is_dir() {
        return "dir";
    }
    if stat.st_mode & 0o100 != 0 {
        return "exec";
    }
    "file"
}

/// The hash covers the stage-1/2/3 index entries and the worktree content:
/// replacing a conflict's base, ours, or theirs blob changes the checkout
/// state even when the worktree file is untouched.
fn conflict_content_hash(
    repo: &gix::Repository,
    rela_path: &BStr,
    ctx: &ScanCtx<'_>,
) -> Result<String, SnapshotError> {
    use gix::index::entry::Stage;

    let mut hash = Sha256::new();
    hash.update(b"conflict\0");
    match repo.index_or_empty() {
        Ok(index) => {
            for stage in [Stage::Base, Stage::Ours, Stage::Theirs] {
                match index.entry_by_path_and_stage(rela_path, stage) {
                    Some(entry) => {
                        hash.update(b"stage\0");
                        hash.update(entry.id.as_slice());
                        hash.update(entry.mode.bits().to_le_bytes());
                    }
                    None => hash.update(b"absent\0"),
                }
            }
        }
        Err(_) => hash.update(b"index-unreadable\0"),
    }
    let worktree = worktree_hash(repo, rela_path, ctx)?;
    hash.update(worktree.content.as_bytes());
    // A conflicted path stays conflicted through a chmod, so without the mode
    // tag a 100644 and a 100755 worktree share this hash — the same aliasing
    // the modified and index-keyed entries already record.
    hash.update(b"mode\0");
    hash.update(worktree.mode.as_bytes());
    Ok(format!("conflict:{:x}", hash.finalize()))
}

/// Entries hashed between budget polls; the per-entry work is a few hundred
/// bytes of digest input, so a coarse stride keeps the poll off the hot path.
const FINGERPRINT_POLL_STRIDE: usize = 1024;

fn fingerprint_entries(
    entries: &[DirtyEntry],
    repository_state: &[u8],
    ctx: &ScanCtx<'_>,
) -> Result<String, SnapshotError> {
    let mut hash = Sha256::new();
    hash.update(b"eidnara-dirty-fingerprint-v7\0");
    hash.update(repository_state);
    for (index, entry) in entries.iter().enumerate() {
        if index % FINGERPRINT_POLL_STRIDE == 0 {
            ctx.check()?;
        }
        let DirtyEntry {
            path,
            path_encoding,
            raw_path: _,
            status,
            content_hash,
        } = entry;
        // Length prefixes make adjacent fields unambiguous.
        for field in [
            path.as_bytes(),
            path_encoding.as_bytes(),
            status.as_bytes(),
            content_hash.as_bytes(),
        ] {
            hash.update((field.len() as u64).to_le_bytes());
            hash.update(field);
        }
    }
    Ok(format!("{:x}", hash.finalize()))
}

/// A gitlink's HEAD plus the submodule's own dirty fingerprint. HEAD alone
/// holds still while files under the submodule path are edited, and those
/// files sit inside the superproject worktree where applicability checks
/// read them.
/// The pinned parent descriptor prevents ancestor-path replacement from
/// redirecting the nested scan.
///
/// `gix` opens a repository by path, so the pinned directory is named through
/// `/proc/self/fd`, which resolves to the descriptor's inode however the
/// original pathname is rewritten. The descriptor stays open for the whole
/// nested scan, which is what keeps that name valid.
#[cfg(target_os = "linux")]
fn submodule_hash_at(
    dir: &OwnedFd,
    name: &OsStr,
    ctx: &ScanCtx<'_>,
) -> Result<GitlinkHash, SnapshotError> {
    use std::os::fd::AsRawFd;

    let Ok(gitlink) = rfs::openat(
        dir,
        name,
        OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        rfs::Mode::empty(),
    ) else {
        return Ok(GitlinkHash::unopened("unreadable-gitlink"));
    };
    let pinned = PathBuf::from(format!("/proc/self/fd/{}", gitlink.as_raw_fd()));
    let hashed = submodule_hash(&pinned, ctx);
    drop(gitlink);
    hashed
}

/// A submodule repository named through a pinned `/proc/self/fd` directory,
/// with the index it held when opened. The descriptor is part of the value
/// because every path the repository resolves runs through it.
pub(super) struct PinnedRepository {
    _pin: OwnedFd,
    pub(super) repo: gix::Repository,
    pub(super) index: gix::worktree::Index,
}

/// Opens the repository at the gitlink `name` beneath `dir` through the pinned
/// descriptor, as [`submodule_hash_at`] does, without scanning it.
#[cfg(target_os = "linux")]
fn submodule_repo_at(dir: &OwnedFd, name: &OsStr) -> Option<PinnedRepository> {
    use std::os::fd::AsRawFd;

    let pin = rfs::openat(
        dir,
        name,
        OFlags::PATH | OFlags::DIRECTORY | OFlags::NOFOLLOW | OFlags::CLOEXEC,
        rfs::Mode::empty(),
    )
    .ok()?;
    let pinned = PathBuf::from(format!("/proc/self/fd/{}", pin.as_raw_fd()));
    let repo = open_isolated(&pinned).ok()?;
    let index = repo.index_or_empty().ok()?;
    Some(PinnedRepository {
        _pin: pin,
        repo,
        index,
    })
}

#[cfg(not(target_os = "linux"))]
fn submodule_repo_at(dir: &OwnedFd, name: &OsStr) -> Option<PinnedRepository> {
    let _ = (dir, name);
    None
}

/// Without `/proc`, the pinned directory cannot be named for `gix`, so the
/// gitlink is refused rather than reached through a re-resolved pathname.
#[cfg(not(target_os = "linux"))]
fn submodule_hash_at(
    dir: &OwnedFd,
    name: &OsStr,
    _ctx: &ScanCtx<'_>,
) -> Result<GitlinkHash, SnapshotError> {
    let _ = (dir, name);
    Ok(GitlinkHash::unopened("unreadable-gitlink"))
}

/// Content token of a gitlink plus the HEAD it resolved to, when it opened
/// and its worktree holds no uncommitted change.
struct GitlinkHash {
    content: String,
    head: Option<gix::ObjectId>,
}

impl GitlinkHash {
    fn unopened(content: &str) -> Self {
        Self {
            content: content.to_string(),
            head: None,
        }
    }
}

/// A gitlink's HEAD plus the submodule's own dirty fingerprint. HEAD alone
/// holds still while files under the submodule path are edited, and those
/// files sit inside the superproject worktree where applicability checks
/// read them.
fn submodule_hash(path: &Path, ctx: &ScanCtx<'_>) -> Result<GitlinkHash, SnapshotError> {
    let Some(nested) = ctx.nested() else {
        return Err(SnapshotError::Scan(format!(
            "submodule nesting exceeds {} levels at {}",
            ScanCtx::MAX_SUBMODULE_DEPTH,
            path.display()
        )));
    };
    let Ok(mut submodule) = open_isolated(path) else {
        return Ok(GitlinkHash::unopened("unopenable-gitlink"));
    };
    // The nested scan walks trees exactly as the top-level one does, so it
    // wants the same cache floor.
    submodule.object_cache_size_if_unset(4 * 1024 * 1024);
    let head = submodule.head_id().ok().map(|head| head.detach());
    let head_token = |head: Option<gix::ObjectId>| {
        head.map_or_else(|| "unborn".to_string(), |head| head.to_string())
    };
    let (entries, _) = scan_dirty_entries(&submodule, &nested)?;
    let (state, _) = repository_state(&submodule, &nested)?;
    // The nested scan needs the same HEAD-stability check the top-level one
    // makes: a submodule that switches commits mid-scan would otherwise pair
    // an old HEAD with a new worktree and key that tuple as a clean state.
    let head_after = submodule.head_id().ok().map(|head| head.detach());
    if head_after != head {
        return Err(SnapshotError::Scan(
            "submodule HEAD moved during the status scan".to_string(),
        ));
    }
    // A gitlink whose nested worktree carries uncommitted edits does not
    // match the superproject index even when HEAD equals the recorded id;
    // git reports it as modified content.
    let clean = entries.iter().all(|entry| !entry.is_uncommitted_change());
    Ok(GitlinkHash {
        content: format!(
            "gitlink:{}:{}",
            head_token(head),
            fingerprint_entries(&entries, &state, &nested)?
        ),
        head: head.filter(|_| clean),
    })
}

/// Folds `path`'s bytes into `hash` chunk by chunk, so a large file bounds
/// neither the working set nor the digest.
/// A missing path keys as absent; a symlink, FIFO, or directory at `path` is
/// refused, since opening a FIFO can block indefinitely and a link's target is
/// state this digest cannot see.
fn fold_file(
    hash: &mut Sha256,
    path: &Path,
    ctx: &ScanCtx<'_>,
) -> Result<Option<u64>, SnapshotError> {
    // The open is the sole authority on what is there: a stat first would
    // leave a window for the path to be swapped before the read.
    let mut file = match open_regular_no_follow_at(rfs::CWD, path.as_os_str()) {
        Ok(Some(file)) => file,
        // A refused non-regular path is not absent: the graph readers follow it.
        Ok(None) => match rfs::statat(rfs::CWD, path, AtFlags::SYMLINK_NOFOLLOW) {
            Err(rustix::io::Errno::NOENT) => {
                hash.update(b"absent\0");
                return Ok(None);
            }
            Ok(_) => {
                return Err(SnapshotError::Scan(format!(
                    "{} is not a regular file",
                    path.display()
                )));
            }
            Err(error) => return Err(SnapshotError::Scan(error.to_string())),
        },
        // Any other failure hides content that still governs the checkout.
        Err(error) => return Err(SnapshotError::Scan(error.to_string())),
    };
    hash.update(b"present\0");
    Ok(Some(fold_open_file(hash, &mut file, ctx, &mut |_| {})?))
}

/// A read error propagates rather than truncating: a prefix would key as a
/// genuinely shorter file.
fn fold_open_file(
    hash: &mut Sha256,
    file: &mut std::fs::File,
    ctx: &ScanCtx<'_>,
    tee: &mut dyn FnMut(&[u8]),
) -> Result<u64, SnapshotError> {
    let mut buffer = vec![0u8; HASH_CHUNK_BYTES];
    let mut folded = 0u64;
    loop {
        ctx.check()?;
        match file.read(&mut buffer) {
            Ok(0) => return Ok(folded),
            Ok(read) => {
                hash.update(&buffer[..read]);
                tee(&buffer[..read]);
                folded = folded.saturating_add(read as u64);
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => return Err(SnapshotError::Scan(error.to_string())),
        }
    }
}

/// Repository state beyond HEAD and the dirty set that changes what the engine
/// can see: which paths materialize, and how far history reaches.
///
/// Sparse configuration and patterns decide materialization. The shallow
/// boundary decides whether an ancestry walk can reach a conclusion at all, so
/// unshallowing has to move the generation.
///
/// Object availability stays out of this digest: in a partial clone a fetch
/// materializes a missing blob without touching HEAD, the worktree, sparse
/// configuration, or the shallow file, and no cheap repository read separates
/// "absent" from "absent so far". A cache keyed by this generation therefore
/// must not retain an outcome that an unreadable object produced; such an
/// outcome is transient exactly as a budget-driven one is.
fn repository_state(
    repo: &gix::Repository,
    ctx: &ScanCtx<'_>,
) -> Result<(sha2::digest::Output<Sha256>, bool), SnapshotError> {
    let config = repo.config_snapshot();
    let mut hash = Sha256::new();
    hash.update(b"eidnara-repo-state-v1\0");
    hash.update([
        config.boolean("core.sparseCheckout").unwrap_or(false) as u8,
        config.boolean("core.sparseCheckoutCone").unwrap_or(false) as u8,
    ]);
    hash.update(b"sparse\0");
    fold_file(&mut hash, &repo.git_dir().join("info/sparse-checkout"), ctx)?;
    hash.update(b"shallow\0");
    // The digest and the shallow verdict come from one read, so a shallow file
    // removed between them cannot pair a shallow fingerprint with
    // `shallow == false`. A present-but-empty file is not shallow, which is
    // what gix reports too.
    let shallow = fold_file(&mut hash, &repo.shallow_file(), ctx)?;
    Ok((hash.finalize(), matches!(shallow, Some(bytes) if bytes > 0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_linked_budget_follows_its_parents_cancellation_but_not_the_reverse() {
        let parent = EvalBudget::unbounded();
        let linked = parent.linked();
        linked.cancel();
        assert!(linked.is_exhausted());
        assert!(
            !parent.is_exhausted(),
            "cancelling the link leaves the parent live"
        );
        let linked = parent.linked();
        parent.cancel();
        assert!(
            linked.is_exhausted(),
            "the parent's cancellation reaches the link"
        );
        assert!(linked.acquire_limit().should_stop());
    }

    /// A gix walk polls only the linked budget's own flag, so the watchdog carries the parent's cancellation into it while the walk runs, without waiting for a poll of the budget itself.
    #[test]
    fn the_watchdog_forwards_a_parents_cancellation_into_the_linked_flag() {
        let parent = EvalBudget::unbounded();
        let linked = parent.linked();
        let watchdog = DeadlineWatchdog::arm(&linked).unwrap();
        assert!(
            watchdog.is_some(),
            "a linked budget is watched even without a deadline"
        );
        let flag = linked.interrupt_flag();
        parent.cancel();
        let started = Instant::now();
        while !flag.load(Ordering::Relaxed) {
            assert!(
                started.elapsed() < std::time::Duration::from_secs(2),
                "the parent's cancellation never reached the flag gix polls"
            );
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        drop(watchdog);
    }

    #[test]
    fn bounded_by_keeps_the_earlier_deadline_and_shares_the_interrupt() {
        let now = Instant::now();
        let earlier = now + std::time::Duration::from_secs(10);
        let later = now + std::time::Duration::from_secs(20);
        let unbounded = EvalBudget::unbounded();
        assert_eq!(unbounded.bounded_by(earlier).deadline(), Some(earlier));
        let own_earlier = EvalBudget::new(Some(earlier), Arc::new(AtomicBool::new(false)));
        assert_eq!(own_earlier.bounded_by(later).deadline(), Some(earlier));
        let own_later = EvalBudget::new(Some(later), Arc::new(AtomicBool::new(false)));
        let bounded = own_later.bounded_by(earlier);
        assert_eq!(bounded.deadline(), Some(earlier));
        assert!(!bounded.is_exhausted());
        own_later.cancel();
        assert!(
            bounded.is_exhausted(),
            "cancellation reaches the bounded budget"
        );
    }

    /// The descriptor, not the pathname, decides what a hash reads. Every
    /// case here is what a racing swap would substitute after a stat.
    #[test]
    fn open_regular_no_follow_admits_only_regular_files() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let root_fd = rfs::open(
            root,
            OFlags::RDONLY | OFlags::DIRECTORY | OFlags::CLOEXEC,
            rfs::Mode::empty(),
        )
        .unwrap();

        std::fs::write(root.join("regular"), b"payload").unwrap();
        assert!(
            open_regular_no_follow_at(&root_fd, OsStr::new("regular"))
                .expect("a regular file is not a scan failure")
                .is_some(),
            "a regular file stays readable"
        );

        assert!(
            open_regular_no_follow_at(&root_fd, OsStr::new("missing"))
                .expect("a vanished path is not a scan failure")
                .is_none()
        );

        std::fs::create_dir(root.join("subdir")).unwrap();
        assert!(
            open_regular_no_follow_at(&root_fd, OsStr::new("subdir"))
                .expect("a directory is not a scan failure")
                .is_none()
        );

        std::os::unix::fs::symlink(root.join("regular"), root.join("link")).unwrap();
        assert!(
            open_regular_no_follow_at(&root_fd, OsStr::new("link"))
                .expect("a symlink is not a scan failure")
                .is_none(),
            "following the link would read whatever it points at"
        );

        rfs::mkfifoat(&root_fd, "fifo", rfs::Mode::RUSR | rfs::Mode::WUSR)
            .expect("mkfifo succeeds in a temp dir");
        assert!(
            open_regular_no_follow_at(&root_fd, OsStr::new("fifo"))
                .expect("a FIFO is not a scan failure")
                .is_none(),
            "a blocking open would run past the budget"
        );
    }

    /// `NOFOLLOW` guards only the final component, so ancestor containment has
    /// to survive an ancestor being replaced after the path was validated.
    ///
    /// The swap here is the race made deterministic: resolve first, substitute
    /// the ancestor, then read. A descriptor pins the directory it opened, so
    /// the later read still lands on the originally contained file; a path
    /// re-walked at open time would traverse the substituted link instead.
    #[test]
    fn a_swapped_ancestor_cannot_redirect_a_pinned_parent() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let workdir = root.join("workdir");
        std::fs::create_dir(&workdir).unwrap();
        std::fs::create_dir(workdir.join("real")).unwrap();
        std::fs::write(workdir.join("real/inside"), b"contained").unwrap();

        let outside = root.join("outside");
        std::fs::create_dir(&outside).unwrap();
        std::fs::write(outside.join("inside"), b"escaped").unwrap();

        // Resolve while `real` is a genuine directory, as any check would.
        let ParentDir::Opened(dir_fd, name) =
            open_parent_beneath(&workdir, Path::new("real/inside"))
        else {
            panic!("a real ancestor opens");
        };
        assert_eq!(name, OsStr::new("inside"));

        // The window a path-based open leaves: swap the validated ancestor.
        std::fs::rename(workdir.join("real"), workdir.join("stashed")).unwrap();
        std::os::unix::fs::symlink(&outside, workdir.join("real")).unwrap();

        let mut file = open_regular_no_follow_at(&dir_fd, name.as_os_str())
            .expect("the pinned parent is not a scan failure")
            .expect("the original file is still a regular file");
        let mut read = Vec::new();
        file.read_to_end(&mut read).unwrap();
        assert_eq!(
            read, b"contained",
            "the pinned parent must keep the read inside the checkout"
        );

        // A path re-walked now would traverse the link, which is the escape.
        assert_eq!(
            std::fs::read(workdir.join("real/inside")).unwrap(),
            b"escaped",
            "the swap really does redirect the pathname"
        );

        // A symlinked ancestor present up front is refused outright, and
        // `Unresolvable` rather than `AncestorAbsent`: the link hides whatever
        // it points at, so nothing about the checked path is settled.
        for spelling in ["real/inside", "../outside/inside", ""] {
            assert!(
                matches!(
                    open_parent_beneath(&workdir, Path::new(spelling)),
                    ParentDir::Unresolvable
                ),
                "spelling {spelling:?} must stay unresolvable"
            );
        }
    }

    /// Resolving a known child needs search permission, not read permission,
    /// so a traversal that demanded read access would lose track of a tracked
    /// file that git still reads — and its content edits with it.
    #[test]
    fn an_execute_only_ancestor_still_resolves() {
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let workdir = dir.path();
        std::fs::create_dir(workdir.join("closed")).unwrap();
        std::fs::write(workdir.join("closed/tracked"), b"payload").unwrap();
        // Traversable, not readable — 0o711 would still grant the owner read.
        std::fs::set_permissions(
            workdir.join("closed"),
            std::fs::Permissions::from_mode(0o111),
        )
        .unwrap();

        let resolved = open_parent_beneath(workdir, Path::new("closed/tracked"));
        // Restore before asserting so a failure cannot leave an undeletable dir.
        std::fs::set_permissions(
            workdir.join("closed"),
            std::fs::Permissions::from_mode(0o755),
        )
        .unwrap();

        let ParentDir::Opened(dir_fd, name) = resolved else {
            panic!("an execute-only ancestor is traversable");
        };
        assert!(
            open_regular_no_follow_at(&dir_fd, name.as_os_str())
                .expect("the file is not a scan failure")
                .is_some()
        );
    }

    /// Preimage: `eidnara-dirty-fingerprint-v7\0` followed by 32 zero bytes.
    #[test]
    fn an_empty_dirty_set_pins_the_dirty_fingerprint_v7_preimage() {
        let budget = EvalBudget::unbounded();
        assert_eq!(
            fingerprint_entries(&[], &[0u8; 32], &ScanCtx::root(&budget)).unwrap(),
            "6b467883a21883f73d5b40fe3f0426b629a763b4e21de00d0e4476ca4a7afc35"
        );
    }

    /// A fresh isolated repository has no sparse-checkout file and no shallow
    /// file, so its digest is the `eidnara-repo-state-v1` prefix, two zero
    /// config bytes, and two `absent` markers.
    #[test]
    fn a_fresh_repository_pins_the_repo_state_v1_preimage() {
        let dir = tempfile::tempdir().unwrap();
        gix::init(dir.path()).unwrap();
        let repo = open_isolated(dir.path()).unwrap();
        let budget = EvalBudget::unbounded();
        let (digest, shallow) = repository_state(&repo, &ScanCtx::root(&budget)).unwrap();
        assert!(!shallow);
        assert_eq!(
            format!("{digest:x}"),
            "e3191aa3512b61a9a4d76f9b8e37ea5f34d9e628cd3031a334ac2c99d4172ef5"
        );
    }
}
