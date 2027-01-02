//! When a project file last changed, for the lines of the `NAMED_FILES`
//! element.
//!
//! A file whose bytes are the blob HEAD holds for its path last changed
//! with the newest commit after which that blob stayed. The history is
//! read from HEAD through the first parent that holds the same blob, as
//! `git log` simplifies the history of one file, and the commit none of
//! whose parents holds the blob is the change. Its committer time is the
//! time the change entered this history: a clone or a checkout writes the
//! file anew and leaves that time as it is. A history the read does not
//! follow to that commit gives no time. Every other file shows its
//! modification time on disk: a file HEAD holds no blob for, a file whose
//! bytes differ from that blob, a file whose bytes the pass did not read
//! whole, and a file of a project whose root is the work tree of no
//! SHA-1 repository or whose HEAD names no commit the reader reads.
//!
//! A pass reads the file and no repository. One thread, the reader, owns
//! the queue of the passes' questions and the answers kept for each root,
//! and reads no repository: for each question it takes from the queue, a
//! worker thread observes HEAD, checks the work tree, and walks the paths
//! it keeps no answer for, with a copy of that root's kept answers, and the
//! reader takes the copy back when the worker answers in time. A pass
//! waits at most [`WAIT`] for its answer; the worker checks a walk
//! deadline [`GRACE`] later before each object it reads; and the reader
//! waits for the worker [`WORKER_SLACK`] past that. None of the three
//! cancels a repository call that blocks. A worker that has not answered by
//! then, held by a pipe where HEAD or a reference should be or by a file
//! system that stops answering, is left parked in its read, its result is
//! dropped when it comes, and its root gets no worker until it returns; at
//! [`MAX_PARKED`] parked workers no root gets one. The reader takes one
//! question at a time, so while it waits on a worker that blocks, a pass of
//! another root can spend its wait in the queue and show times on disk; a
//! later pass of that root is read. The pass's own reads of the listed
//! files have no deadline, as its reads of the project's documents have
//! none. A worker looks for the repository from the directory that the pass
//! opened, by a descriptor of its own, and not by the root's path. It takes
//! HEAD through
//! [`crate::memory_capture::observe_head_in`], the read behind
//! [`crate::memory_capture::observe_head`], which capture calls for every
//! session it captures, and each commit and tree through the attestation
//! verifier's object reader, which returns an object whose bytes hash to
//! its id. Those two readers read the repository's own files, its HEAD,
//! references, configuration, and object and pack files, with the bounds
//! and the file mappings they have for capture and for verification, under
//! the cooperative-file model `vector_reader` states: a pack or object
//! file truncated while it is mapped raises `SIGBUS` in the daemon, as it
//! does during capture's read. This module bounds the parents a walk
//! reads, the time a worker works for a pass, the workers left parked, and
//! the answers kept.

use std::collections::{HashMap, VecDeque};
use std::io::Read as _;
use std::os::fd::{AsFd as _, BorrowedFd, OwnedFd};
use std::os::unix::fs::MetadataExt as _;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::attestation_verifier::{ALLOCATION_LIMIT, INDEX_SLOTS, ObjectClass, Objects};
use crate::confined_path::{NamedFileAccess, open_named_file};
use crate::memory_capture::{FrozenHead, observe_head_in};

/// When a file last changed, as one delivery reads it. A time is in
/// milliseconds since the Unix epoch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum LastChange {
    /// The committer time of the commit that gave the file its bytes.
    Committed(i64),
    /// The reader read HEAD's commit, and the history it read does not
    /// show which commit gave the file its bytes: the walk would read a
    /// parent past its bound, or met a commit or a tree it could not read.
    HistoryUnread,
    /// The modification time of the file on disk.
    OnDisk(i64),
}

/// Parents one file's walk reads.
const MAX_PARENTS_READ: usize = 256;
/// The largest file whose bytes are hashed against the blob HEAD holds.
const MAX_HASHED_BYTES: u64 = 256 * 1024;
/// How long a pass waits for the reader's answers, in all: the asks of one
/// pass share one [`PassWait`]. The wait is in the pass's first unit,
/// beside an emergency pass's
/// [`crate::history_summarizer::EMERGENCY_WAIT_BUDGET`].
pub(crate) const WAIT: Duration = Duration::from_millis(500);

/// The one history wait of a pass: its deadline starts at the pass's first
/// real question to the reader, and every later ask of the pass waits only
/// for what is left of it, so a pass that asks twice, for the
/// `NAMED_FILES` lines and for the document listing, waits at most
/// [`WAIT`] in all. The second member says whether a file that the pass
/// asked about got no answer.
#[derive(Default)]
pub(crate) struct PassWait(std::cell::Cell<Option<Instant>>, std::cell::Cell<bool>);

impl PassWait {
    /// The pass's deadline, started now when no ask has started it.
    fn until(&self) -> Instant {
        let until = self.0.get().unwrap_or_else(|| Instant::now() + WAIT);
        self.0.set(Some(until));
        until
    }

    /// Whether a file that the pass asked about got no answer.
    pub(crate) fn lacks_an_answer(&self) -> bool {
        self.1.get()
    }
}
/// How long past a pass's wait a worker works on the pass's files, so a
/// walk that needs longer than the wait settles for the next pass. The
/// reader takes up no job whose pass has stopped waiting, and the worker
/// checks the time before it opens the repository and before each object it
/// reads.
const GRACE: Duration = Duration::from_millis(500);
/// Jobs that wait in the queue beside the one the reader works on. A pass
/// that finds the queue full asks nothing.
const QUEUE: usize = 4;
/// Project roots whose answers the reader keeps.
const KEPT_ROOTS: usize = 64;
/// Paths of one root whose answers the reader keeps.
const KEPT_FILES: usize = 64;

/// The bytes one root's kept answers hold at their bound: its path and,
/// for each of [`KEPT_FILES`] files, a path of at most 256 bytes, a blob
/// id, and an answer.
const KEPT_ROOT_BYTES: u64 = 8 * 1024 + (KEPT_FILES as u64) * 512;
/// The bytes one job holds: a root path and eight files.
const JOB_BYTES: u64 = 16 * 1024;
/// An estimate, not a bound, of the heap one worker's read of a repository
/// holds: four times [`ALLOCATION_LIMIT`], gix's limit on one commit, tree
/// or delta base, for the object being read and its decode, and 64 KiB for
/// the repository's metadata in an ordinary repository. gix enforces the
/// limit per object and nothing in aggregate: the parser's vectors (a
/// commit's headers), the own-pack and the fallback store's decode buffers,
/// delta tables, repository freelists, a second repository a walk or a
/// resize opens, and the metadata (the parsed configuration, HEAD and
/// reference text, the alternates and pack lists) are sized from the
/// repository with no byte cap, as the single reader of earlier builds,
/// capture's head observation and the verifier read them. A repository
/// whose content needs more holds more than this figure while at most
/// [`MAX_PARKED`] workers run or stay parked. The pack and index files the
/// object store maps are file-backed and outside it, as they are for
/// capture's and the verifier's reads.
const WORKER_GIT_BYTES: u64 = 4 * ALLOCATION_LIMIT.get() + 64 * 1024;

/// The resident bytes the kept answers, the queue and the workers hold at
/// their bounds: [`KEPT_ROOTS`] roots' kept answers; for each of [`QUEUE`]
/// waiting jobs and the one the reader works on, a job; and for each of the
/// at most [`MAX_PARKED`] workers, running or parked, which a blocking read
/// can hold after it has allocated, a copy of its job and of one root's
/// kept answers and the estimate of its read's heap, [`WORKER_GIT_BYTES`],
/// which bounds no repository whose content needs more.
pub(crate) const RETAINED_BYTES_BOUND: u64 = (KEPT_ROOTS as u64) * KEPT_ROOT_BYTES
    + (QUEUE as u64 + 1) * JOB_BYTES
    + (MAX_PARKED as u64) * (JOB_BYTES + KEPT_ROOT_BYTES + WORKER_GIT_BYTES);

/// What HEAD's history says of one file: the path and the blob a pass read
/// on disk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Found {
    /// The commit that gave the path this blob has this committer time.
    Committed(i64),
    /// HEAD's commit was read, and the read ended before it showed the
    /// commit that gave the path the blob.
    Unread,
    /// HEAD holds no such blob at the path, or no HEAD commit was read.
    NotHeld,
}

/// How one file's read ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Walked {
    /// The objects read show this answer, and every later read at the same
    /// HEAD shows it too.
    Settled(Found),
    /// An object the read needs could not be read. A repository that gains
    /// the object, as a shallow clone does when it fetches more history,
    /// answers otherwise at the same HEAD.
    Unreadable(Found),
    /// The time the reader had for the walk ended first.
    Stopped,
}

impl Walked {
    fn answer(self) -> Option<Found> {
        match self {
            Self::Settled(found) | Self::Unreadable(found) => Some(found),
            Self::Stopped => None,
        }
    }
}

/// A directory as the file system identifies it: its device and inode.
type Directory = (u64, u64);

/// The settled answers of one root: the directory and the HEAD commit they
/// were read at and, for a path, the blob and the answer.
#[derive(Clone)]
struct Kept {
    directory: Directory,
    head: gix::ObjectId,
    files: HashMap<String, (gix::ObjectId, Found)>,
}

/// The settled answers kept for the [`KEPT_ROOTS`] roots answered at a
/// HEAD commit last. An answer stands for its path and blob while the root
/// is the same directory at the same HEAD commit, so a job at an unchanged
/// HEAD costs its worker the reads of HEAD and of the work tree's identity,
/// and a walk for the paths and blobs no answer is kept for. The reader
/// thread owns them; a worker reads and writes a copy of one root's, which
/// the reader takes back.
#[derive(Default)]
struct Answers {
    roots: HashMap<PathBuf, Kept>,
    /// The kept roots, the one answered at a HEAD commit longest ago first.
    order: VecDeque<PathBuf>,
    /// Whether a job was answered at a HEAD commit with these answers, so a
    /// worker's copy that was not is not taken back.
    answered_at_head: bool,
}

impl Answers {
    fn holds_every(
        &self,
        root: &Path,
        directory: Directory,
        head: gix::ObjectId,
        files: &[(String, gix::ObjectId)],
    ) -> bool {
        self.roots.get(root).is_some_and(|kept| {
            (kept.directory, kept.head) == (directory, head)
                && files
                    .iter()
                    .all(|(path, blob)| kept.files.get(path).is_some_and(|(held, _)| held == blob))
        })
    }

    /// The answers kept for `root`, made the root answered last: those
    /// read in `directory` at `head`, or none after another directory or
    /// HEAD. A 65th root takes the place of the one answered longest ago.
    fn at(
        &mut self,
        root: &Path,
        directory: Directory,
        head: gix::ObjectId,
    ) -> &mut HashMap<String, (gix::ObjectId, Found)> {
        self.answered_at_head = true;
        self.order.retain(|kept| kept != root);
        if self.order.len() == KEPT_ROOTS
            && let Some(oldest) = self.order.pop_front()
        {
            self.roots.remove(&oldest);
        }
        self.order.push_back(root.to_owned());
        let kept = self.roots.entry(root.to_owned()).or_insert_with(|| Kept {
            directory,
            head,
            files: HashMap::new(),
        });
        if (kept.directory, kept.head) != (directory, head) {
            kept.directory = directory;
            kept.head = head;
            kept.files.clear();
        }
        &mut kept.files
    }

    /// A copy of the answers kept for `root`, for a worker that reads its
    /// repository.
    fn copy_of(&self, root: &Path) -> Answers {
        let mut copy = Answers::default();
        if let Some(kept) = self.roots.get(root) {
            copy.roots.insert(root.to_owned(), kept.clone());
            copy.order.push_back(root.to_owned());
        }
        copy
    }

    /// Takes in the answers a worker kept for `root`, made the root
    /// answered last, when the worker answered at a HEAD commit; a copy
    /// the worker never answered with changes nothing.
    fn take_in(&mut self, root: &Path, mut worked: Answers) {
        if !worked.answered_at_head {
            return;
        }
        if let Some(kept) = worked.roots.remove(root) {
            *self.at(root, kept.directory, kept.head) = kept.files;
        }
    }
}

/// Keeps `found` for `path` and `blob`. A root at its file bound starts
/// anew.
fn keep(
    files: &mut HashMap<String, (gix::ObjectId, Found)>,
    path: &str,
    blob: gix::ObjectId,
    found: Found,
) {
    if files.len() == KEPT_FILES && !files.contains_key(path) {
        files.clear();
    }
    files.insert(path.to_owned(), (blob, found));
}

/// One pass's question to the reader: the files of `root`, which the pass
/// opened as `directory`, whose bytes on disk hash to these blobs. The
/// pass waits for the answer until `until`, and the reader works on the
/// job until [`GRACE`] after that. The repository is looked for from `held`,
/// the job's own descriptor of that directory, which a worker keeps open until
/// it returns; `root` is the key of the kept answers and of the parked workers
/// alone. What a `.git` file, a `commondir` or an alternate names from there is
/// read where it leads.
#[derive(Clone)]
struct Job {
    root: PathBuf,
    directory: Directory,
    held: Arc<OwnedFd>,
    files: Vec<(String, gix::ObjectId)>,
    until: Instant,
    answer: SyncSender<Vec<Option<Found>>>,
}

/// The queue of the reader thread.
#[derive(Clone)]
pub(crate) struct History {
    jobs: SyncSender<Job>,
}

impl History {
    /// Starts a reader thread, and reports a start the system refuses.
    fn start() -> std::io::Result<Self> {
        let (jobs, queued) = sync_channel::<Job>(QUEUE);
        std::thread::Builder::new()
            .name("named-file-history".to_owned())
            .spawn(move || read_jobs(&queued))
            .inspect_err(|error| {
                reportln!("daemon: named file history reader did not start: {error}");
            })?;
        Ok(Self { jobs })
    }

    /// The daemon's reader, started when it is first asked for. `None` where
    /// it does not start: that question goes unanswered, and the next one
    /// starts it.
    pub(crate) fn shared() -> Option<Self> {
        static SHARED: Mutex<Option<History>> = Mutex::new(None);
        host_runtime::keep_started(&SHARED, Self::start).ok()
    }

    /// What HEAD's history says of each of `files` of `root`, which the
    /// pass opened as `directory`: the reader's answer by `until`. `None`
    /// for a file the reader gave no answer for by then, and for every file
    /// when the queue is full or `until` has passed.
    fn ask(
        &self,
        root: &Path,
        directory: Directory,
        held: OwnedFd,
        files: &[(&str, gix::ObjectId)],
        until: Instant,
    ) -> Vec<Option<Found>> {
        if Instant::now() >= until {
            return vec![None; files.len()];
        }
        let (answer, answered) = sync_channel(1);
        let job = Job {
            root: root.to_owned(),
            directory,
            held: Arc::new(held),
            files: files
                .iter()
                .map(|(path, blob)| ((*path).to_owned(), *blob))
                .collect(),
            until,
            answer,
        };
        let answers = self.jobs.try_send(job).ok().and_then(|()| {
            answered
                .recv_timeout(until.saturating_duration_since(Instant::now()))
                .ok()
        });
        answers.unwrap_or_else(|| vec![None; files.len()])
    }
}

/// The reader thread: answers each queued job whose pass still waits, and
/// keeps the answers a HEAD settles.
fn read_jobs(queued: &Receiver<Job>) {
    let mut answers = Answers::default();
    let mut parked = Parked::default();
    for job in queued {
        if Instant::now() < job.until {
            let found = worked(&mut answers, &mut parked, &job)
                .unwrap_or_else(|| vec![None; job.files.len()]);
            let _ = job.answer.try_send(found);
        }
    }
}

/// Workers left reading a repository past their job's time, across every
/// root. At the bound, jobs are answered unread until one of them returns,
/// so no more than this many workers, running or parked, exist at once.
const MAX_PARKED: usize = 4;
/// Workers the reader could not start, each leaving its job unread.
static WORKERS_NOT_STARTED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// How long past a job's end the reader still waits for its worker. A
/// worker that reads no blocking file stops its walks at the job's end
/// ([`Reader`]'s deadline), so it answers within this slack and its settled
/// answers are kept; one that has not answered by then is held by a read
/// that blocks.
const WORKER_SLACK: Duration = Duration::from_millis(250);

/// What a worker sends back: its answer for each file and the answers it
/// kept for the job's root.
type WorkerAnswer = (Vec<Option<Found>>, Answers);

/// The workers the reader stopped waiting for: for each root, the channel
/// its worker answers on when its blocking read returns.
#[derive(Default)]
struct Parked {
    roots: HashMap<PathBuf, Receiver<WorkerAnswer>>,
}

impl Parked {
    /// Forgets the workers that have returned, so their roots are read
    /// again. What such a worker found is dropped unread: its job was
    /// answered already.
    fn reap(&mut self) {
        self.roots
            .retain(|_, done| matches!(done.try_recv(), Err(std::sync::mpsc::TryRecvError::Empty)));
    }

    /// Whether the reader starts no worker for `root` now: one of its
    /// workers is still parked, or [`MAX_PARKED`] are.
    fn refuses(&self, root: &Path) -> bool {
        self.roots.contains_key(root) || self.roots.len() >= MAX_PARKED
    }
}

/// [`answer`] for `job`, run on a worker thread with a copy of the answers
/// kept for the job's root, which the reader takes back when the worker
/// answers by the job's end ([`GRACE`] after its `until`) and
/// [`WORKER_SLACK`] more. `None` when no worker runs for the root
/// ([`Parked::refuses`]), when the worker cannot start or panics, and when
/// it has not answered by then: the job is then answered unread, and a
/// late worker is left parked until its read returns.
fn worked(answers: &mut Answers, parked: &mut Parked, job: &Job) -> Option<Vec<Option<Found>>> {
    parked.reap();
    if parked.refuses(&job.root) {
        return None;
    }
    let (answer_to, answered) = sync_channel(1);
    let mut copy = answers.copy_of(&job.root);
    // The worker's copy of the job answers no pass: the reader does.
    let asked = Job {
        answer: sync_channel(1).0,
        ..job.clone()
    };
    let started = std::thread::Builder::new()
        .name("nf-history-walk".to_owned())
        .spawn(move || {
            let found = answer(&mut copy, &asked);
            let _ = answer_to.send((found, copy));
        });
    // The reader writes nothing to standard error: a blocked or closed
    // stream would hold or stop the one thread every root needs. A worker
    // that does not start is counted and leaves its job unread.
    if started.is_err() {
        WORKERS_NOT_STARTED.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        return None;
    }
    let end = job.until + GRACE + WORKER_SLACK;
    match answered.recv_timeout(end.saturating_duration_since(Instant::now())) {
        Ok((found, worked)) => {
            answers.take_in(&job.root, worked);
            Some(found)
        }
        Err(std::sync::mpsc::RecvTimeoutError::Timeout) => {
            parked.roots.insert(job.root.clone(), answered);
            None
        }
        Err(std::sync::mpsc::RecvTimeoutError::Disconnected) => None,
    }
}

/// The answer to `job`: for each file the kept answer of its path and
/// blob at the HEAD commit read now, or what a walk from that commit
/// finds, which is kept when it is settled. Every file is
/// [`Found::NotHeld`] when [`observe_head_in`] reads no SHA-1 commit at
/// HEAD. A mismatch between `work_tree(&observed)` and
/// `Some(job.directory)` yields `Some(Found::NotHeld)` for every file,
/// before the worker checks any kept answer. [`work_tree_repository`] runs
/// only for a job with a file to walk, and its `None` yields
/// `Some(Found::NotHeld)` for every file. If the job expires during the
/// HEAD read, every file's answer is `None`.
fn answer(answers: &mut Answers, job: &Job) -> Vec<Option<Found>> {
    let not_held = || vec![Some(Found::NotHeld); job.files.len()];
    let held = PathBuf::from(crate::unread_docs::fd_link(job.held.as_fd()));
    let (FrozenHead::Commit(head), Some(observed)) = observe_head_in(&held) else {
        return not_held();
    };
    let Some(head) = crate::git_sources::parse_oid(&head, gix::hash::Kind::Sha1) else {
        return not_held();
    };
    let end = job.until + GRACE;
    if Instant::now() >= end {
        return vec![None; job.files.len()];
    }
    if work_tree(&observed) != Some(job.directory) {
        return not_held();
    }
    drop(observed);
    let walked_repo = if answers.holds_every(&job.root, job.directory, head, &job.files) {
        None
    } else {
        let Some(repo) = work_tree_repository(&held, job.directory) else {
            return not_held();
        };
        Some(repo)
    };
    let kept = answers.at(&job.root, job.directory, head);
    let mut found: Vec<Option<Walked>> = job
        .files
        .iter()
        .map(|(path, blob)| {
            kept.get(path)
                .filter(|(held, _)| held == blob)
                .map(|(_, found)| Walked::Settled(*found))
        })
        .collect();
    if let Some(repo) = &walked_repo {
        let asked: Vec<&(String, gix::ObjectId)> = job
            .files
            .iter()
            .zip(&found)
            .filter_map(|(file, found)| found.is_none().then_some(file))
            .collect();
        let mut walked = read_history(&held, repo, head, &asked, end).into_iter();
        for ((path, blob), slot) in job.files.iter().zip(&mut found) {
            if slot.is_none() {
                let walked = walked.next().expect("an answer for each file asked");
                if let Walked::Settled(found) = walked {
                    keep(kept, path, *blob, found);
                }
                *slot = Some(walked);
            }
        }
    }
    found
        .into_iter()
        .map(|walked| walked.and_then(Walked::answer))
        .collect()
}

fn millis(seconds: i64) -> i64 {
    seconds.saturating_mul(1_000)
}

/// A commit as the walk reads it.
#[derive(Clone)]
struct Commit {
    tree: gix::ObjectId,
    parents: Vec<gix::ObjectId>,
    committed_ms: i64,
}

/// Why a read of an object ended without the object.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ended {
    /// The object could not be read whole as its kind.
    Unreadable,
    /// The time the reader had for the read ended.
    Expired,
}

impl Ended {
    /// How a walk ends here, where an unreadable object leaves `found`.
    fn walked(self, found: Found) -> Walked {
        match self {
            Self::Unreadable => Walked::Unreadable(found),
            Self::Expired => Walked::Stopped,
        }
    }
}

/// Reads commits and trees of one repository until `until`.
struct Reader<'repo> {
    objects: Objects<'repo>,
    hash: gix::hash::Kind,
    until: Instant,
}

impl Reader<'_> {
    fn expired(&self) -> Result<(), Ended> {
        if Instant::now() < self.until {
            Ok(())
        } else {
            Err(Ended::Expired)
        }
    }

    /// The commit `id`: its whole object decodes, is a commit, hashes to
    /// `id`, and states a committer time that parses.
    fn commit(&mut self, id: gix::ObjectId) -> Result<Commit, Ended> {
        self.expired()?;
        let bytes = self
            .objects
            .read(id, ObjectClass::Commit, &mut 0)
            .map_err(|_| Ended::Unreadable)?;
        let commit =
            gix::objs::CommitRef::from_bytes(bytes, self.hash).map_err(|_| Ended::Unreadable)?;
        let committer = commit.committer().map_err(|_| Ended::Unreadable)?;
        Ok(Commit {
            tree: commit.tree(),
            parents: commit.parents().collect(),
            committed_ms: millis(committer.time().map_err(|_| Ended::Unreadable)?.seconds),
        })
    }

    /// The blob the tree `id` holds at `path`: a regular or executable
    /// file. `Ok(None)` for a path the tree holds nothing or another kind
    /// of entry at.
    fn blob_at(
        &mut self,
        mut id: gix::ObjectId,
        path: &str,
    ) -> Result<Option<gix::ObjectId>, Ended> {
        use gix::objs::tree::EntryKind;
        let mut components = path.split('/').peekable();
        while let Some(component) = components.next() {
            self.expired()?;
            let tree = self
                .objects
                .read(id, ObjectClass::Tree, &mut 0)
                .map_err(|_| Ended::Unreadable)?;
            let mut entry = None;
            for decoded in gix::objs::TreeRefIter::from_bytes(tree, self.hash) {
                let decoded = decoded.map_err(|_| Ended::Unreadable)?;
                if entry.is_none() && decoded.filename == component.as_bytes() {
                    entry = Some((decoded.mode.kind(), decoded.oid.to_owned()));
                }
            }
            let last = components.peek().is_none();
            match (entry, last) {
                (Some((EntryKind::Tree, next)), false) => id = next,
                (Some((EntryKind::Blob | EntryKind::BlobExecutable, blob)), true) => {
                    return Ok(Some(blob));
                }
                _ => return Ok(None),
            }
        }
        Ok(None)
    }

    /// What the history of the commit `head` says of `path`, whose bytes
    /// on disk hash to `blob`. The walk starts at `head` and moves to the
    /// first parent that holds `blob` at the path. It ends at a commit
    /// none of whose parents holds it, which is the commit that gave the
    /// path the blob. It ends unread at a tree of `head` or a parent
    /// commit or tree it cannot read, as a shallow clone has, and where it
    /// would read a parent past [`MAX_PARENTS_READ`].
    fn walk(&mut self, head: &Commit, path: &str, blob: gix::ObjectId) -> Walked {
        match self.blob_at(head.tree, path) {
            Ok(Some(held)) if held == blob => {}
            Ok(_) => return Walked::Settled(Found::NotHeld),
            Err(ended) => return ended.walked(Found::Unread),
        }
        let mut commit = head.clone();
        let mut read = 0;
        loop {
            let mut same = None;
            for parent in &commit.parents {
                if read == MAX_PARENTS_READ {
                    return Walked::Settled(Found::Unread);
                }
                read += 1;
                let parent = match self.commit(*parent) {
                    Ok(parent) => parent,
                    Err(ended) => return ended.walked(Found::Unread),
                };
                match self.blob_at(parent.tree, path) {
                    Ok(Some(held)) if held == blob => {
                        same = Some(parent);
                        break;
                    }
                    Ok(_) => {}
                    Err(ended) => return ended.walked(Found::Unread),
                }
            }
            match same {
                Some(parent) => commit = parent,
                None => return Walked::Settled(Found::Committed(commit.committed_ms)),
            }
        }
    }
}

fn work_tree(repo: &gix::Repository) -> Option<Directory> {
    let status = std::fs::metadata(repo.workdir()?).ok()?;
    Some((status.dev(), status.ino()))
}

/// The SHA-1 repository that opens at `root`, when its work tree is
/// `directory`, the directory a pass opened as the root.
fn work_tree_repository(root: &Path, directory: Directory) -> Option<gix::Repository> {
    let slots = gix::odb::store::init::Slots::Given(INDEX_SLOTS);
    let repo = crate::git_sources::open_with_slots(root, ALLOCATION_LIMIT, slots).ok()?;
    (repo.object_hash() == gix::hash::Kind::Sha1 && work_tree(&repo) == Some(directory))
        .then_some(repo)
}

/// When the walk of the next of `files_left` files ends: an equal share of
/// the time from `now` to `end`, so a file whose walk is slow leaves the
/// files after it their own time.
fn share(now: Instant, end: Instant, files_left: usize) -> Instant {
    let files_left = u32::try_from(files_left.max(1)).unwrap_or(u32::MAX);
    now + end.saturating_duration_since(now) / files_left
}

/// What the history of the commit `head` says of each of `files` of
/// `repo`, which opened at `root`, read until `end`. Every file is
/// [`Found::NotHeld`], unsettled, when the commit `head` cannot be read.
/// Each file's walk has its [`share`] of the time left.
fn read_history(
    root: &Path,
    repo: &gix::Repository,
    head: gix::ObjectId,
    files: &[&(String, gix::ObjectId)],
    end: Instant,
) -> Vec<Walked> {
    let mut reader = Reader {
        objects: Objects::new(root, repo),
        hash: repo.object_hash(),
        until: end,
    };
    let head = match reader.commit(head) {
        Ok(head) => head,
        Err(ended) => return vec![ended.walked(Found::NotHeld); files.len()],
    };
    files
        .iter()
        .enumerate()
        .map(|(index, (path, blob))| {
            reader.until = share(Instant::now(), end, files.len() - index);
            reader.walk(&head, path, *blob)
        })
        .collect()
}

/// One reading of a file on disk: its modification time and, for a file of
/// at most [`MAX_HASHED_BYTES`] whose bytes were read whole, the Git blob
/// id of those bytes.
struct Sample {
    modified_ms: i64,
    blob: Option<gix::ObjectId>,
}

fn modified_ms(status: &rustix::fs::Stat) -> i64 {
    status
        .st_mtime
        .saturating_mul(1_000)
        .saturating_add(i64::try_from(status.st_mtime_nsec / 1_000_000).unwrap_or(0))
}

fn is_regular(status: &rustix::fs::Stat) -> bool {
    rustix::fs::FileType::from_raw_mode(status.st_mode) == rustix::fs::FileType::RegularFile
}

/// Whether a reading holds: the statuses its descriptor had before and
/// after the read agree in inode, link count, size, and modification and
/// change times, and the read took as many bytes as they state.
fn is_whole(before: &rustix::fs::Stat, after: &rustix::fs::Stat, read: usize) -> bool {
    let version = |status: &rustix::fs::Stat| {
        (
            status.st_ino,
            status.st_nlink,
            status.st_size,
            status.st_mtime,
            status.st_mtime_nsec,
            status.st_ctime,
            status.st_ctime_nsec,
        )
    };
    version(before) == version(after) && u64::try_from(before.st_size) == Ok(read as u64)
}

/// Reads the regular file at `relative` beneath `root`.
fn sample(root: BorrowedFd<'_>, relative: &str) -> Option<Sample> {
    sample_with_open(root, relative, &mut || {}, open_named_file)
}

#[cfg(test)]
fn sample_between(
    root: BorrowedFd<'_>,
    relative: &str,
    between: &mut dyn FnMut(),
) -> Option<Sample> {
    sample_with_open(root, relative, between, open_named_file)
}

/// [`sample`], with `between` called after the first status of each
/// reading, where a test changes the file.
///
/// A reading takes the file's status, at most [`MAX_HASHED_BYTES`] and one
/// byte, and the status again through one descriptor, and holds when
/// [`is_whole`] does. A reading whose statuses differ, as a write during
/// the read leaves, is taken once more; a write that leaves every compared
/// field as it was, as one of the same size within one tick of the file
/// system's clock, goes unseen. A file past [`MAX_HASHED_BYTES`] gives the
/// time of its one status and no blob. A file whose bytes no reading holds, one that
/// does not open for reading or that changed during both, gives the
/// modification time of one status taken then and no blob. `None` for a
/// path that names no regular file beneath the root through no symbolic
/// link. `open` selects a read or a metadata-only descriptor.
fn sample_with_open(
    root: BorrowedFd<'_>,
    relative: &str,
    between: &mut dyn FnMut(),
    open: impl Fn(BorrowedFd<'_>, &str, NamedFileAccess) -> rustix::io::Result<OwnedFd>,
) -> Option<Sample> {
    for _ in 0..2 {
        let Ok(fd) = open(root, relative, NamedFileAccess::Read) else {
            break;
        };
        let Ok(before) = rustix::fs::fstat(&fd) else {
            break;
        };
        if !is_regular(&before) {
            return None;
        }
        let Ok(size) = u64::try_from(before.st_size) else {
            break;
        };
        if size > MAX_HASHED_BYTES {
            return Some(Sample {
                modified_ms: modified_ms(&before),
                blob: None,
            });
        }
        between();
        // One byte past the size shows a file that grew since its status.
        let mut bytes = Vec::with_capacity(size as usize + 1);
        let mut file = std::fs::File::from(fd);
        if (&mut file).take(size + 1).read_to_end(&mut bytes).is_err() {
            break;
        }
        let Ok(after) = rustix::fs::fstat(&file) else {
            break;
        };
        if is_whole(&before, &after, bytes.len()) {
            let blob =
                gix::objs::compute_hash(gix::hash::Kind::Sha1, gix::objs::Kind::Blob, &bytes).ok();
            return Some(Sample {
                modified_ms: modified_ms(&before),
                blob,
            });
        }
    }
    let fd = open(root, relative, NamedFileAccess::Metadata).ok()?;
    let status = rustix::fs::fstat(&fd).ok()?;
    is_regular(&status).then(|| Sample {
        modified_ms: modified_ms(&status),
        blob: None,
    })
}

/// When each of `paths`, relative to `root`, last changed. `root_fd` is
/// `root`, opened. `None` for a path [`sample`] reads no file at. A file
/// whose bytes HEAD's history gives a commit for shows that commit's time;
/// one whose history the reader answered as unread shows
/// [`LastChange::HistoryUnread`]; any other, a file the reader gave no
/// answer for among them, shows the modification time its sample read. The
/// reader is asked when a sample holds a blob, and waited for until what is
/// left of the pass's `wait`. `history` is called for that question alone,
/// and where it gives no reader no file has an answer.
pub(crate) fn last_changes(
    history: impl FnOnce() -> Option<History>,
    root: &Path,
    root_fd: BorrowedFd<'_>,
    paths: &[&str],
    wait: &PassWait,
) -> Vec<Option<LastChange>> {
    let samples: Vec<Option<Sample>> = paths.iter().map(|path| sample(root_fd, path)).collect();
    let mut found: Vec<Option<Found>> = vec![None; paths.len()];
    let hashed: Vec<(usize, (&str, gix::ObjectId))> = samples
        .iter()
        .enumerate()
        .filter_map(|(index, sample)| Some((index, (paths[index], sample.as_ref()?.blob?))))
        .collect();
    if !hashed.is_empty()
        && let Ok(status) = rustix::fs::fstat(root_fd)
        && let Ok(held) = root_fd.try_clone_to_owned()
        && let Some(history) = history()
    {
        let files: Vec<(&str, gix::ObjectId)> = hashed.iter().map(|(_, file)| *file).collect();
        let answers = history.ask(
            root,
            (status.st_dev, status.st_ino),
            held,
            &files,
            wait.until(),
        );
        for ((index, _), answer) in hashed.iter().zip(answers) {
            found[*index] = answer;
        }
    }
    if hashed.iter().any(|(index, _)| found[*index].is_none()) {
        wait.1.set(true);
    }
    samples
        .into_iter()
        .zip(found)
        .map(|(sample, found)| {
            let sample = sample?;
            Some(match found {
                Some(Found::Committed(at_ms)) => LastChange::Committed(at_ms),
                Some(Found::Unread) => LastChange::HistoryUnread,
                Some(Found::NotHeld) | None => LastChange::OnDisk(sample.modified_ms),
            })
        })
        .collect()
}

/// Repositories for the tests of the last change: commits with chosen
/// committer times, written through gix's object APIs.
#[cfg(test)]
pub(crate) mod fixtures {
    use std::path::Path;

    fn signature(seconds: i64) -> gix::actor::Signature {
        gix::actor::Signature {
            name: "fixture".into(),
            email: "fixture@example.com".into(),
            time: gix::date::Time::new(seconds, 0),
        }
    }

    /// Commits `files` as the whole tree, with the committer time
    /// `seconds` and the author time 1, on `parents`, and returns the
    /// commit. A file is a path of at most two components and its text.
    pub(crate) fn commit(
        repo: &gix::Repository,
        seconds: i64,
        parents: &[gix::ObjectId],
        files: &[(&str, &str)],
    ) -> gix::ObjectId {
        use gix::objs::tree::{Entry, EntryKind};
        let blob = |text: &str| repo.write_blob(text).unwrap().detach();
        let mut top: Vec<Entry> = Vec::new();
        let mut dirs: std::collections::BTreeMap<&str, Vec<Entry>> = Default::default();
        for (path, text) in files {
            let entry = |name: &str| Entry {
                mode: EntryKind::Blob.into(),
                filename: name.into(),
                oid: blob(text),
            };
            match path.split_once('/') {
                Some((dir, name)) => dirs.entry(dir).or_default().push(entry(name)),
                None => top.push(entry(path)),
            }
        }
        for (dir, mut entries) in dirs {
            entries.sort();
            let tree = repo
                .write_object(gix::objs::Tree { entries })
                .unwrap()
                .detach();
            top.push(Entry {
                mode: EntryKind::Tree.into(),
                filename: dir.into(),
                oid: tree,
            });
        }
        top.sort();
        let tree = repo
            .write_object(gix::objs::Tree { entries: top })
            .unwrap()
            .detach();
        let commit = gix::objs::Commit {
            tree,
            parents: parents.iter().copied().collect(),
            author: signature(1),
            committer: signature(seconds),
            encoding: None,
            message: "fixture".into(),
            extra_headers: Vec::new(),
        };
        repo.write_object(commit).unwrap().detach()
    }

    /// Makes `commit` the commit HEAD names and writes `files` to the work
    /// tree.
    pub(crate) fn check_out(root: &Path, commit: gix::ObjectId, files: &[(&str, &str)]) {
        std::fs::write(root.join(".git/HEAD"), format!("{commit}\n")).unwrap();
        for (path, text) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
    }

    /// Makes `root` the work tree of a new repository.
    pub(crate) fn repository_at(root: &Path) -> gix::Repository {
        gix::init(root).unwrap();
        gix::open_opts(root, gix::open::Options::isolated()).unwrap()
    }
}

#[cfg(test)]
mod tests {
    use super::fixtures::{check_out, commit, repository_at};
    use super::*;

    fn repository() -> (tempfile::TempDir, gix::Repository) {
        let dir = tempfile::tempdir().unwrap();
        let repo = repository_at(dir.path());
        (dir, repo)
    }

    /// The last change of each of `paths`, asked of `history`.
    fn changes_of(history: &History, root: &Path, paths: &[&str]) -> Vec<Option<LastChange>> {
        let fd = std::fs::File::open(root).unwrap();
        last_changes(
            || Some(history.clone()),
            root,
            fd.as_fd(),
            paths,
            &PassWait::default(),
        )
    }

    /// The last change of each of `paths`, asked of a reader of this call's
    /// own.
    fn changes(root: &Path, paths: &[&str]) -> Vec<Option<LastChange>> {
        changes_of(&History::start().unwrap(), root, paths)
    }

    /// The modification time the file system holds for `path`.
    fn on_disk(root: &Path, path: &str) -> Option<LastChange> {
        let modified = std::fs::metadata(root.join(path))
            .unwrap()
            .modified()
            .unwrap();
        let since = modified.duration_since(std::time::UNIX_EPOCH).unwrap();
        Some(LastChange::OnDisk(since.as_millis() as i64))
    }

    fn committed(seconds: i64) -> Option<LastChange> {
        Some(LastChange::Committed(seconds * 1_000))
    }

    fn blob_of(text: &str) -> gix::ObjectId {
        gix::objs::compute_hash(
            gix::hash::Kind::Sha1,
            gix::objs::Kind::Blob,
            text.as_bytes(),
        )
        .unwrap()
    }

    /// The file that holds the loose object `id`.
    fn loose(root: &Path, id: gix::ObjectId) -> PathBuf {
        let hex = id.to_string();
        root.join(".git/objects").join(&hex[..2]).join(&hex[2..])
    }

    /// A question about `files` of `root`, each a path and its text on
    /// disk, whose pass waits `wait` more, and the channel of its answer.
    fn job(root: &Path, files: &[(&str, &str)], wait: Duration) -> Job {
        let status = std::fs::metadata(root).unwrap();
        Job {
            root: root.to_owned(),
            directory: (status.dev(), status.ino()),
            held: Arc::new(std::fs::File::open(root).unwrap().into()),
            files: files
                .iter()
                .map(|(path, text)| ((*path).to_owned(), blob_of(text)))
                .collect(),
            until: Instant::now() + wait,
            answer: sync_channel(1).0,
        }
    }

    /// [`job`] for a pass that stopped waiting two seconds ago, so the
    /// reader's time for it has ended.
    fn ended_job(root: &Path, files: &[(&str, &str)]) -> Job {
        let mut job = job(root, files, Duration::ZERO);
        job.until = Instant::now()
            .checked_sub(Duration::from_secs(2))
            .expect("a clock two seconds old");
        job
    }

    /// What a reader of this call's own answers about `files` of `root`.
    fn asked(root: &Path, files: &[(&str, &str)]) -> Vec<Option<Found>> {
        let job = job(root, files, AMPLE);
        let files: Vec<(&str, gix::ObjectId)> = job
            .files
            .iter()
            .map(|(path, blob)| (path.as_str(), *blob))
            .collect();
        History::start().unwrap().ask(
            root,
            job.directory,
            std::fs::File::open(root).unwrap().into(),
            &files,
            Instant::now() + WAIT,
        )
    }

    const DAY: i64 = 86_400;
    const AMPLE: Duration = Duration::from_secs(60);

    /// A file last changed with the newest commit after which HEAD's blob
    /// stayed, whatever later commits changed beside it and whatever the
    /// commit's author time is. A file HEAD does not hold and a file whose
    /// bytes differ from HEAD's blob show the modification time of the
    /// file read, and a directory, a symbolic link, and an absent path show
    /// nothing.
    #[test]
    fn a_committed_file_changed_with_the_commit_that_gave_it_its_bytes() {
        let (dir, repo) = repository();
        let root = dir.path();
        let first = commit(
            &repo,
            DAY,
            &[],
            &[("docs/style.md", "one\n"), ("README.md", "r\n")],
        );
        let second = commit(
            &repo,
            2 * DAY,
            &[first],
            &[("docs/style.md", "two\n"), ("README.md", "r\n")],
        );
        let third = commit(
            &repo,
            3 * DAY,
            &[second],
            &[
                ("docs/style.md", "two\n"),
                ("README.md", "r\n"),
                ("tools/check.sh", "exit 0\n"),
            ],
        );
        check_out(
            root,
            third,
            &[
                ("docs/style.md", "two\n"),
                ("README.md", "edited\n"),
                ("tools/check.sh", "exit 0\n"),
                ("notes.txt", "untracked\n"),
            ],
        );
        std::os::unix::fs::symlink("notes.txt", root.join("link.txt")).unwrap();
        assert_eq!(
            changes(
                root,
                &[
                    "docs/style.md",
                    "README.md",
                    "tools/check.sh",
                    "notes.txt",
                    "docs",
                    "absent.md",
                    "link.txt"
                ]
            ),
            [
                committed(2 * DAY),
                on_disk(root, "README.md"),
                committed(3 * DAY),
                on_disk(root, "notes.txt"),
                None,
                None,
                None,
            ]
        );
        // One reader, asked about a file and then about that file, an absent
        // path, and another file, answers each at its own place. The first
        // commit is gone by then, so the first file's answer is the kept
        // one: a walk for it would end unread.
        let history = History::start().unwrap();
        assert_eq!(
            changes_of(&history, root, &["docs/style.md"]),
            [committed(2 * DAY)]
        );
        std::fs::remove_file(loose(root, first)).unwrap();
        assert_eq!(
            changes_of(
                &history,
                root,
                &["docs/style.md", "absent.md", "tools/check.sh"]
            ),
            [committed(2 * DAY), None, committed(3 * DAY)]
        );
        assert_eq!(
            changes(root, &["docs/style.md"]),
            [Some(LastChange::HistoryUnread)]
        );

        let fourth = commit(
            &repo,
            4 * DAY,
            &[third],
            &[("docs/style.md", "four\n"), ("README.md", "r\n")],
        );
        check_out(root, fourth, &[("docs/style.md", "four\n")]);
        assert_eq!(
            changes(root, &["docs/style.md", "tools/check.sh"]),
            [committed(4 * DAY), on_disk(root, "tools/check.sh")]
        );
    }

    /// A merge that takes a file from one parent leaves the file's change
    /// with that parent's history; a merge that writes bytes neither parent
    /// holds is the change.
    #[test]
    fn a_merge_follows_the_parent_that_holds_the_same_bytes() {
        let (dir, repo) = repository();
        let root = dir.path();
        let base = commit(&repo, DAY, &[], &[("a.md", "base\n"), ("b.md", "base\n")]);
        let left = commit(
            &repo,
            2 * DAY,
            &[base],
            &[("a.md", "left\n"), ("b.md", "base\n")],
        );
        let right = commit(
            &repo,
            3 * DAY,
            &[base],
            &[("a.md", "base\n"), ("b.md", "right\n")],
        );
        let merged = [("a.md", "left\n"), ("b.md", "merged\n")];
        let merge = commit(&repo, 4 * DAY, &[right, left], &merged);
        check_out(root, merge, &merged);
        assert_eq!(
            changes(root, &["a.md", "b.md"]),
            [committed(2 * DAY), committed(4 * DAY)]
        );

        // Both parents hold the file's bytes, each from a commit of its own:
        // the walk follows the first.
        let (dir, repo) = repository();
        let root = dir.path();
        let files = [("a.md", "same\n")];
        let first = commit(&repo, 5 * DAY, &[], &files);
        let second = commit(&repo, 6 * DAY, &[], &files);
        let merge = commit(&repo, 7 * DAY, &[first, second], &files);
        check_out(root, merge, &files);
        assert_eq!(changes(root, &["a.md"]), [committed(5 * DAY)]);
        let merge = commit(&repo, 8 * DAY, &[second, first], &files);
        check_out(root, merge, &files);
        assert_eq!(changes(root, &["a.md"]), [committed(6 * DAY)]);
    }

    /// A walk reads 256 parents: a file whose bytes 257 ancestors hold
    /// gives no time, and with 256 the walk reads them all and gives the
    /// first commit's.
    #[test]
    fn a_walk_that_would_read_a_257th_parent_gives_no_time() {
        let (dir, repo) = repository();
        let root = dir.path();
        let files = [("a.md", "same\n")];
        let mut tip = commit(&repo, DAY, &[], &files);
        for index in 0..=256 {
            tip = commit(&repo, DAY + 1 + index, &[tip], &files);
        }
        check_out(root, tip, &files);
        // The tip is the 258th commit: the walk reads its 256 ancestors at
        // DAY + 256 down to DAY + 1 and stops with the first commit unread.
        assert_eq!(changes(root, &["a.md"]), [Some(LastChange::HistoryUnread)]);
        // The reader keeps the answer the bound gave.
        let mut answers = Answers::default();
        assert_eq!(
            answer(&mut answers, &job(root, &files, AMPLE)),
            [Some(Found::Unread)]
        );
        assert_eq!(
            answers.roots[root].files["a.md"],
            (blob_of("same\n"), Found::Unread)
        );
        let one_fewer = repo.find_commit(tip).unwrap().parent_ids().next().unwrap();
        check_out(root, one_fewer.detach(), &files);
        assert_eq!(changes(root, &["a.md"]), [committed(DAY)]);
    }

    /// A commit with the tree `tree`, written with no check of what the
    /// tree names.
    fn commit_of_tree(repo: &gix::Repository, seconds: i64, tree: gix::ObjectId) -> gix::ObjectId {
        let signature = gix::actor::Signature {
            name: "fixture".into(),
            email: "fixture@example.com".into(),
            time: gix::date::Time::new(seconds, 0),
        };
        repo.write_object(gix::objs::Commit {
            tree,
            parents: Default::default(),
            author: signature.clone(),
            committer: signature,
            encoding: None,
            message: "fixture".into(),
            extra_headers: Vec::new(),
        })
        .unwrap()
        .detach()
    }

    /// A walk ends unread at the first parent it cannot read, also when a
    /// later parent holds the same bytes, at a parent whose tree it cannot
    /// read, and at a tree of HEAD's own commit it cannot read. A parent
    /// that introduced the bytes with a later committer time than its child
    /// gives its own time once it is read.
    #[test]
    fn a_walk_ends_unread_at_the_first_parent_or_tree_it_cannot_read() {
        let files = [("docs/a.md", "same\n")];
        let absent = gix::ObjectId::from_hex(b"1111111111111111111111111111111111111111").unwrap();

        let (dir, repo) = repository();
        let shallow = commit(&repo, 5 * DAY, &[absent], &files);
        check_out(dir.path(), shallow, &files);
        assert_eq!(
            changes(dir.path(), &["docs/a.md"]),
            [Some(LastChange::HistoryUnread)]
        );

        // The first parent is absent and the second, readable, holds the
        // bytes with an earlier time.
        let (dir, repo) = repository();
        let earlier = commit(&repo, DAY, &[], &files);
        let merge = commit(&repo, 5 * DAY, &[absent, earlier], &files);
        check_out(dir.path(), merge, &files);
        assert_eq!(
            changes(dir.path(), &["docs/a.md"]),
            [Some(LastChange::HistoryUnread)]
        );

        // The parent commit is present and the subtree of the path is not.
        let (dir, repo) = repository();
        let tree = repo
            .write_object(gix::objs::Tree {
                entries: vec![gix::objs::tree::Entry {
                    mode: gix::objs::tree::EntryKind::Tree.into(),
                    filename: "docs".into(),
                    oid: absent,
                }],
            })
            .unwrap()
            .detach();
        let parent = commit_of_tree(&repo, DAY, tree);
        let child = commit(&repo, 5 * DAY, &[parent], &files);
        check_out(dir.path(), child, &files);
        assert_eq!(
            changes(dir.path(), &["docs/a.md"]),
            [Some(LastChange::HistoryUnread)]
        );

        // HEAD's own commit is read and the subtree of the path is not.
        check_out(dir.path(), parent, &files);
        assert_eq!(
            changes(dir.path(), &["docs/a.md"]),
            [Some(LastChange::HistoryUnread)]
        );

        // A parent dated after its child gave the file its bytes.
        let (dir, repo) = repository();
        let later = commit(&repo, 9 * DAY, &[], &files);
        let child = commit(&repo, 5 * DAY, &[later], &files);
        check_out(dir.path(), child, &files);
        assert_eq!(changes(dir.path(), &["docs/a.md"]), [committed(9 * DAY)]);
    }

    /// A commit object over the tree of `like`, with the parents `parents`,
    /// whose committer line states `time` where a commit states its seconds
    /// and offset.
    fn commit_stating(
        repo: &gix::Repository,
        like: gix::ObjectId,
        parents: &[gix::ObjectId],
        time: &str,
    ) -> gix::ObjectId {
        use gix::objs::Write as _;
        let tree = repo.find_commit(like).unwrap().tree_id().unwrap().detach();
        let mut body = format!("tree {tree}\n");
        for parent in parents {
            body.push_str(&format!("parent {parent}\n"));
        }
        body.push_str("author fixture <fixture@example.com> 1 +0000\n");
        body.push_str(&format!(
            "committer fixture <fixture@example.com> {time}\n\nfixture\n"
        ));
        repo.write_buf(gix::object::Kind::Commit, body.as_bytes())
            .unwrap()
    }

    /// A commit whose committer line states no seconds, or seconds past 64
    /// bits, dates nothing: at HEAD the file shows its modification time,
    /// and as the parent that gave the bytes it leaves the history unread.
    /// A commit that states the second 0 gives that time.
    #[test]
    fn a_committer_time_that_does_not_parse_dates_nothing() {
        let files = [("a.md", "same\n")];
        for time in ["", "99999999999999999999999 +0000"] {
            let (dir, repo) = repository();
            let root = dir.path();
            let plain = commit(&repo, DAY, &[], &files);
            let undated = commit_stating(&repo, plain, &[], time);
            check_out(root, undated, &files);
            let history = History::start().unwrap();
            assert_eq!(
                changes_of(&history, root, &["a.md"]),
                [on_disk(root, "a.md")],
                "{time:?}"
            );
            let child = commit(&repo, 2 * DAY, &[undated], &files);
            check_out(root, child, &files);
            assert_eq!(
                changes_of(&history, root, &["a.md"]),
                [Some(LastChange::HistoryUnread)],
                "{time:?}"
            );
            // The same reader dates a commit that states its time.
            check_out(root, plain, &files);
            assert_eq!(
                changes_of(&history, root, &["a.md"]),
                [committed(DAY)],
                "{time:?}"
            );
        }
        let (dir, repo) = repository();
        let plain = commit(&repo, DAY, &[], &files);
        let epoch = commit_stating(&repo, plain, &[], "0 +0000");
        check_out(dir.path(), epoch, &files);
        assert_eq!(changes(dir.path(), &["a.md"]), [committed(0)]);
    }

    /// A directory that opens as no repository, a repository with no
    /// commit, a HEAD that names a tag object, and a file past the hashed
    /// size show the modification time. The reader that met the tag
    /// answers for a commit after it.
    #[test]
    fn a_file_without_readable_history_shows_its_modification_time() {
        // In each case the reader answers that HEAD holds no such blob.
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.md"), "text\n").unwrap();
        assert_eq!(
            changes(dir.path(), &["a.md"]),
            [on_disk(dir.path(), "a.md")]
        );
        assert_eq!(
            asked(dir.path(), &[("a.md", "text\n")]),
            [Some(Found::NotHeld)]
        );

        let (dir, repo) = repository();
        let root = dir.path();
        std::fs::write(root.join("a.md"), "text\n").unwrap();
        assert_eq!(changes(root, &["a.md"]), [on_disk(root, "a.md")]);
        assert_eq!(asked(root, &[("a.md", "text\n")]), [Some(Found::NotHeld)]);

        let at_bound = "x".repeat(256 * 1024);
        let past_bound = format!("{at_bound}x");
        let files = [("at.txt", at_bound.as_str()), ("past.txt", &past_bound)];
        let only = commit(&repo, DAY, &[], &files);
        check_out(root, only, &files);
        assert_eq!(
            changes(root, &["at.txt", "past.txt"]),
            [committed(DAY), on_disk(root, "past.txt")]
        );

        // A detached HEAD at a tag object whose body is no tag.
        let tag = {
            use gix::objs::Write as _;
            repo.write_buf(gix::object::Kind::Tag, b"no tag header\n")
                .unwrap()
        };
        let history = History::start().unwrap();
        std::fs::write(root.join(".git/HEAD"), format!("{tag}\n")).unwrap();
        assert_eq!(
            changes_of(&history, root, &["at.txt"]),
            [on_disk(root, "at.txt")]
        );
        std::fs::write(root.join(".git/HEAD"), format!("{only}\n")).unwrap();
        assert_eq!(changes_of(&history, root, &["at.txt"]), [committed(DAY)]);
    }

    /// A HEAD commit, and a parent commit, stored in a pack as a delta that
    /// names itself as its base: the reader ends the read, so the file of
    /// the first shows its modification time and the file of the second no
    /// time. A commit packed whole gives its time, and the reader that met
    /// each delta answers for a commit after it.
    #[test]
    fn a_delta_chain_that_revisits_an_entry_ends_the_read() {
        use crate::memory_capture::head_fixtures::{Delta, pack_objects};
        let files = [("a.md", "same\n")];
        let pack = |root: &Path, id: gix::ObjectId, delta: Option<Delta>| {
            pack_objects(root, &[&id.to_string()], delta);
        };

        let (dir, repo) = repository();
        let head = commit(&repo, DAY, &[], &files);
        check_out(dir.path(), head, &files);
        pack(dir.path(), head, None);
        assert_eq!(changes(dir.path(), &["a.md"]), [committed(DAY)]);

        let (dir, repo) = repository();
        let root = dir.path();
        let head = commit(&repo, DAY, &[], &files);
        check_out(root, head, &files);
        pack(root, head, Some(Delta::SelfId));
        let history = History::start().unwrap();
        assert_eq!(
            changes_of(&history, root, &["a.md"]),
            [on_disk(root, "a.md")]
        );
        let whole = commit(&repo, 3 * DAY, &[], &files);
        check_out(root, whole, &files);
        assert_eq!(changes_of(&history, root, &["a.md"]), [committed(3 * DAY)]);

        let (dir, repo) = repository();
        let root = dir.path();
        let parent = commit(&repo, DAY, &[], &files);
        let head = commit(&repo, 2 * DAY, &[parent], &files);
        check_out(root, head, &files);
        pack(root, parent, Some(Delta::SelfId));
        let history = History::start().unwrap();
        assert_eq!(
            changes_of(&history, root, &["a.md"]),
            [Some(LastChange::HistoryUnread)]
        );
        let whole = commit(&repo, 3 * DAY, &[], &files);
        check_out(root, whole, &files);
        assert_eq!(changes_of(&history, root, &["a.md"]), [committed(3 * DAY)]);
    }

    /// Makes `path` a pipe nobody writes.
    fn fifo_at(path: &Path) {
        let _ = std::fs::remove_file(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        rustix::fs::mknodat(
            rustix::fs::CWD,
            path,
            rustix::fs::FileType::Fifo,
            rustix::fs::Mode::from_raw_mode(0o600),
            0,
        )
        .unwrap();
    }

    /// A repository at `files` whose HEAD is the symbolic `refs/heads/main`,
    /// with that loose reference a pipe nobody writes; the commit it should
    /// name.
    fn repository_with_a_piped_ref(files: &[(&str, &str)]) -> (tempfile::TempDir, gix::ObjectId) {
        let (dir, repo) = repository();
        let head = commit(&repo, DAY, &[], files);
        check_out(dir.path(), head, files);
        std::fs::write(dir.path().join(".git/HEAD"), "ref: refs/heads/main\n").unwrap();
        fifo_at(&dir.path().join(".git/refs/heads/main"));
        (dir, head)
    }

    /// A repository that blocks a read, at a pipe where HEAD, a loose
    /// reference, or a linked work tree's administrative HEAD should be,
    /// costs its pass its wait and holds one worker, not the reader: the
    /// root's next pass is answered at once, and another root still gets its
    /// commit from the same reader. No path asks nothing and waits for
    /// nothing.
    #[test]
    fn a_repository_that_blocks_a_read_holds_one_worker_and_not_the_reader() {
        let files = [("a.md", "same\n")];
        let (head_dir, repo) = repository();
        let piped_head = head_dir.path();
        let first = commit(&repo, DAY, &[], &files);
        check_out(piped_head, first, &files);
        fifo_at(&piped_head.join(".git/HEAD"));
        let (ref_dir, _) = repository_with_a_piped_ref(&files);
        let (main_dir, main_repo) = repository();
        let main_head = commit(&main_repo, DAY, &[], &files);
        check_out(main_dir.path(), main_head, &files);
        let admin = main_dir.path().join(".git/worktrees/linked");
        std::fs::create_dir_all(&admin).unwrap();
        std::fs::write(admin.join("commondir"), "../..\n").unwrap();
        fifo_at(&admin.join("HEAD"));
        let linked_dir = tempfile::tempdir().unwrap();
        let linked = linked_dir.path();
        std::fs::write(
            linked.join(".git"),
            format!("gitdir: {}\n", admin.display()),
        )
        .unwrap();
        std::fs::write(
            admin.join("gitdir"),
            format!("{}\n", linked.join(".git").display()),
        )
        .unwrap();
        std::fs::write(linked.join("a.md"), "same\n").unwrap();
        let (other_dir, other_repo) = repository();
        let other = other_dir.path();
        let other_head = commit(&other_repo, 2 * DAY, &[], &files);
        check_out(other, other_head, &files);

        let history = History::start().unwrap();
        for root in [piped_head, ref_dir.path(), linked] {
            let started = Instant::now();
            assert_eq!(
                changes_of(&history, root, &["a.md"]),
                [on_disk(root, "a.md")]
            );
            assert!(started.elapsed() < WAIT + GRACE, "{:?}", started.elapsed());
            // The reader moves on at the job's end; then it takes the next job.
            std::thread::sleep(GRACE + WORKER_SLACK);
            let started = Instant::now();
            assert_eq!(
                changes_of(&history, root, &["a.md"]),
                [on_disk(root, "a.md")]
            );
            assert!(
                started.elapsed() < WAIT,
                "a parked root is answered at once"
            );
            assert_eq!(changes_of(&history, other, &["a.md"]), [committed(2 * DAY)]);
        }
        let started = Instant::now();
        assert!(changes_of(&history, other, &[]).is_empty());
        assert!(started.elapsed() < WAIT);
    }

    /// The asks of one pass share one wait: with a root whose HEAD is a pipe
    /// costing the first ask its wait, a second ask of the same pass, of a
    /// root with an answerable file, waits for nothing and gives no answer;
    /// a fresh pass asks again.
    #[test]
    fn two_asks_of_one_pass_wait_one_wait_together() {
        let files = [("a.md", "same\n")];
        let (piped_dir, repo) = repository();
        let piped = piped_dir.path();
        let first = commit(&repo, DAY, &[], &files);
        check_out(piped, first, &files);
        fifo_at(&piped.join(".git/HEAD"));
        let (other_dir, other_repo) = repository();
        let other = other_dir.path();
        let other_head = commit(&other_repo, 2 * DAY, &[], &files);
        check_out(other, other_head, &files);
        let history = History::start().unwrap();
        let ask = |root: &Path, wait: &PassWait| {
            let fd = std::fs::File::open(root).unwrap();
            last_changes(|| Some(history.clone()), root, fd.as_fd(), &["a.md"], wait)
        };
        let pass = PassWait::default();
        let started = Instant::now();
        assert_eq!(ask(piped, &pass), [on_disk(piped, "a.md")]);
        assert_eq!(ask(other, &pass), [on_disk(other, "a.md")]);
        let waited = started.elapsed();
        assert!(
            waited >= WAIT && waited < WAIT + Duration::from_millis(250),
            "{waited:?}"
        );
        // The reader moves on at the piped job's end; a fresh pass asks again.
        std::thread::sleep(GRACE + WORKER_SLACK);
        let fresh = PassWait::default();
        assert_eq!(ask(other, &fresh), [committed(2 * DAY)]);
        assert!(pass.lacks_an_answer() && !fresh.lacks_an_answer());
    }

    /// Parked workers are bounded: once [`MAX_PARKED`] roots each hold one, a
    /// job for another root is answered at once and starts no worker; a
    /// parked worker whose read returns frees its root, which is read again.
    #[test]
    fn parked_workers_are_bounded_and_a_returned_one_frees_its_root() {
        let files = [("a.md", "same\n")];
        let stalled: Vec<(tempfile::TempDir, gix::ObjectId)> = (0..=MAX_PARKED)
            .map(|_| repository_with_a_piped_ref(&files))
            .collect();
        let mut answers = Answers::default();
        let mut parked = Parked::default();
        let quick = Duration::from_millis(20);
        for (dir, _) in &stalled[..MAX_PARKED] {
            let job = job(dir.path(), &files, quick);
            assert_eq!(worked(&mut answers, &mut parked, &job), None);
        }
        assert_eq!(parked.roots.len(), MAX_PARKED);
        let (fifth, _) = &stalled[MAX_PARKED];
        let started = Instant::now();
        assert_eq!(
            worked(&mut answers, &mut parked, &job(fifth.path(), &files, AMPLE)),
            None
        );
        assert!(started.elapsed() < quick, "{:?}", started.elapsed());
        assert_eq!(parked.roots.len(), MAX_PARKED);

        // The first stalled root's reference gets a writer and its commit:
        // the parked worker's read returns, and the root is read again.
        let (first, head) = &stalled[0];
        let piped = first.path().join(".git/refs/heads/main");
        std::fs::write(&piped, format!("{head}\n")).unwrap();
        std::fs::remove_file(&piped).unwrap();
        std::fs::write(&piped, format!("{head}\n")).unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while parked.roots.contains_key(first.path()) {
            assert!(Instant::now() < deadline, "the returned worker is reaped");
            std::thread::sleep(Duration::from_millis(10));
            parked.reap();
        }
        let found = worked(&mut answers, &mut parked, &job(first.path(), &files, AMPLE))
            .expect("a freed root is read");
        assert_eq!(found, [Some(Found::Committed(DAY * 1_000))]);
    }

    /// One reader, asked at a commit and then at a later HEAD that holds
    /// the same bytes again after a commit that changed them, gives the
    /// commit that restored them; at a HEAD that no longer holds the path
    /// it gives the time on disk.
    #[test]
    fn a_head_that_moved_is_read_anew() {
        let (dir, repo) = repository();
        let root = dir.path();
        let first = commit(&repo, DAY, &[], &[("a.md", "one\n")]);
        check_out(root, first, &[("a.md", "one\n")]);
        let history = History::start().unwrap();
        let ask = || changes_of(&history, root, &["a.md"]);
        assert_eq!(ask(), [committed(DAY)]);
        let edited = commit(&repo, 2 * DAY, &[first], &[("a.md", "two\n")]);
        let restored = commit(&repo, 3 * DAY, &[edited], &[("a.md", "one\n")]);
        check_out(root, restored, &[]);
        assert_eq!(ask(), [committed(3 * DAY)]);
        let removed = commit(&repo, 4 * DAY, &[restored], &[("b.md", "b\n")]);
        check_out(root, removed, &[]);
        assert_eq!(ask(), [on_disk(root, "a.md")]);
    }

    /// The reader keeps what a HEAD settles and reads no object for it
    /// again: a commit time and a path HEAD holds other bytes for stand
    /// once the parent commit and HEAD's tree are gone. A blob the reader
    /// holds no answer for is asked of the repository, and an answer an
    /// unreadable object gave is asked again.
    #[test]
    fn the_reader_keeps_the_answers_a_head_settles() {
        let (dir, repo) = repository();
        let root = dir.path();
        let files = [("a.md", "same\n")];
        let parent = commit(&repo, DAY, &[], &files);
        let head = commit(&repo, 2 * DAY, &[parent], &files);
        check_out(root, head, &files);
        let tree = repo.find_commit(head).unwrap().tree_id().unwrap().detach();
        let asked = [("a.md", "same\n"), ("b.md", "untracked\n")];
        let settled = [Some(Found::Committed(DAY * 1_000)), Some(Found::NotHeld)];
        let mut answers = Answers::default();
        assert_eq!(answer(&mut answers, &job(root, &asked, AMPLE)), settled);

        let held_parent = std::fs::read(loose(root, parent)).unwrap();
        std::fs::remove_file(loose(root, parent)).unwrap();
        let held_tree = std::fs::read(loose(root, tree)).unwrap();
        std::fs::remove_file(loose(root, tree)).unwrap();
        assert_eq!(answer(&mut answers, &job(root, &asked, AMPLE)), settled);

        // Other bytes at a path are asked of the repository, whose tree is
        // gone, and the unreadable tree's answer is not kept.
        let other = [("b.md", "other\n")];
        assert_eq!(
            answer(&mut answers, &job(root, &other, AMPLE)),
            [Some(Found::Unread)]
        );
        std::fs::write(loose(root, tree), held_tree).unwrap();
        assert_eq!(
            answer(&mut answers, &job(root, &other, AMPLE)),
            [Some(Found::NotHeld)]
        );

        // A reader with nothing kept meets the absent parent, and reads the
        // parent once it is back.
        let mut answers = Answers::default();
        let one = [("a.md", "same\n")];
        assert_eq!(
            answer(&mut answers, &job(root, &one, AMPLE)),
            [Some(Found::Unread)]
        );
        std::fs::write(loose(root, parent), held_parent).unwrap();
        assert_eq!(
            answer(&mut answers, &job(root, &one, AMPLE)),
            [Some(Found::Committed(DAY * 1_000))]
        );
    }

    /// One reader thread keeps its answers from job to job: asked again at
    /// the same HEAD once the parent commit and HEAD's tree are gone, it
    /// gives the commit time it found, where a reader with nothing kept
    /// finds the history unread.
    #[test]
    fn one_reader_answers_a_second_job_from_what_it_kept() {
        let (dir, repo) = repository();
        let root = dir.path();
        let files = [("a.md", "same\n")];
        let parent = commit(&repo, DAY, &[], &files);
        let head = commit(&repo, 2 * DAY, &[parent], &files);
        check_out(root, head, &files);
        let tree = repo.find_commit(head).unwrap().tree_id().unwrap().detach();
        let history = History::start().unwrap();
        assert_eq!(changes_of(&history, root, &["a.md"]), [committed(DAY)]);
        std::fs::remove_file(loose(root, parent)).unwrap();
        std::fs::remove_file(loose(root, tree)).unwrap();
        assert_eq!(changes_of(&history, root, &["a.md"]), [committed(DAY)]);
        assert_eq!(changes(root, &["a.md"]), [Some(LastChange::HistoryUnread)]);
    }

    /// The reader loop takes up no job whose pass has stopped waiting: it
    /// sends that job nothing and answers the job after it. A job whose
    /// time ended while HEAD was read is answered nothing, before the
    /// repository is opened for it, and leaves nothing kept.
    #[test]
    fn the_reader_works_for_no_pass_that_stopped_waiting() {
        let (dir, repo) = repository();
        let root = dir.path();
        let files = [("a.md", "same\n")];
        let head = commit(&repo, DAY, &[], &files);
        check_out(root, head, &files);

        let (jobs, queued) = sync_channel::<Job>(2);
        let (answer_late, late) = sync_channel(1);
        let (answer_live, live) = sync_channel(1);
        let mut stopped = ended_job(root, &files);
        stopped.answer = answer_late;
        let mut waiting = job(root, &files, AMPLE);
        waiting.answer = answer_live;
        jobs.send(stopped).unwrap();
        jobs.send(waiting).unwrap();
        drop(jobs);
        read_jobs(&queued);
        assert_eq!(
            late.try_recv(),
            Err(std::sync::mpsc::TryRecvError::Disconnected)
        );
        assert_eq!(
            live.try_recv(),
            Ok(vec![Some(Found::Committed(DAY * 1_000))])
        );

        let mut answers = Answers::default();
        assert_eq!(answer(&mut answers, &ended_job(root, &files)), [None]);
        assert!(answers.roots.is_empty());
        assert_eq!(
            answer(&mut answers, &job(root, &files, AMPLE)),
            [Some(Found::Committed(DAY * 1_000))]
        );
    }

    /// A reader whose time has ended reads neither a commit nor a tree, and
    /// a walk it starts then stops with no answer; with time left it reads
    /// both.
    #[test]
    fn a_reader_past_its_time_reads_no_object() {
        let (dir, repo) = repository();
        let root = dir.path();
        let files = [("docs/a.md", "same\n")];
        let head = commit(&repo, DAY, &[], &files);
        check_out(root, head, &files);
        let opened = gix::open_opts(root, gix::open::Options::isolated()).unwrap();
        let reader_until = |until: Instant| Reader {
            objects: Objects::new(root, &opened),
            hash: gix::hash::Kind::Sha1,
            until,
        };
        let mut live = reader_until(Instant::now() + AMPLE);
        let read = live.commit(head).unwrap();
        assert_eq!(
            live.blob_at(read.tree, "docs/a.md"),
            Ok(Some(blob_of("same\n")))
        );
        let mut late = reader_until(Instant::now());
        assert_eq!(late.commit(head).err(), Some(Ended::Expired));
        assert_eq!(late.blob_at(read.tree, "docs/a.md"), Err(Ended::Expired));
        assert_eq!(
            late.walk(&read, "docs/a.md", blob_of("same\n")),
            Walked::Stopped
        );
    }

    /// Each file's walk has an equal share of the time left, so the files
    /// after a slow one keep their own.
    #[test]
    fn each_files_walk_has_an_equal_share_of_the_time_left() {
        let now = Instant::now();
        let end = now + Duration::from_secs(8);
        assert_eq!(share(now, end, 8), now + Duration::from_secs(1));
        assert_eq!(share(now, end, 1), end);
        assert_eq!(share(now, end, 0), end);
        assert_eq!(share(end, now, 3), end);
    }

    /// A reading holds when its two statuses agree and the read took as
    /// many bytes as they state: with equal statuses, one byte fewer and
    /// one byte more do not hold, and neither does the stated count beside
    /// a status another write left.
    #[test]
    fn a_reading_holds_when_its_statuses_and_its_byte_count_agree() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.md");
        write_at(&path, "four", 1_000);
        let status = rustix::fs::stat(&path).unwrap();
        assert!(is_whole(&status, &status, 4));
        assert!(!is_whole(&status, &status, 3));
        assert!(!is_whole(&status, &status, 5));
        write_at(&path, "more", 2_000);
        let rewritten = rustix::fs::stat(&path).unwrap();
        assert!(!is_whole(&status, &rewritten, 4));
    }

    /// A root whose repository names another directory as its work tree
    /// shows times on disk, also for bytes HEAD holds; the same repository
    /// with its own root as the work tree, and a linked work tree of it,
    /// give the commit's time.
    #[test]
    fn a_root_that_is_not_the_repositorys_work_tree_shows_times_on_disk() {
        let (dir, repo) = repository();
        let root = dir.path();
        let files = [("a.md", "same\n"), ("b.md", "other\n")];
        let head = commit(&repo, DAY, &[], &files);
        check_out(root, head, &files);
        assert_eq!(
            changes(root, &["a.md", "b.md"]),
            [committed(DAY), committed(DAY)]
        );

        // A linked work tree, whose `.git` file names its directory in the
        // repository, is the work tree of that repository.
        let linked = tempfile::tempdir().unwrap();
        let admin = root.join(".git/worktrees/linked");
        std::fs::create_dir_all(&admin).unwrap();
        std::fs::write(admin.join("HEAD"), format!("{head}\n")).unwrap();
        std::fs::write(admin.join("commondir"), "../..\n").unwrap();
        let gitfile = linked.path().join(".git");
        std::fs::write(admin.join("gitdir"), format!("{}\n", gitfile.display())).unwrap();
        std::fs::write(&gitfile, format!("gitdir: {}\n", admin.display())).unwrap();
        std::fs::write(linked.path().join("a.md"), "same\n").unwrap();
        assert_eq!(changes(linked.path(), &["a.md"]), [committed(DAY)]);

        // A reader that keeps the file's commit time for this root and HEAD
        // gives the time on disk once the repository names another work
        // tree, for the file it kept and for one it was never asked about.
        let history = History::start().unwrap();
        assert_eq!(changes_of(&history, root, &["a.md"]), [committed(DAY)]);
        let elsewhere = tempfile::tempdir().unwrap();
        let config = root.join(".git/config");
        let mut text = std::fs::read_to_string(&config).unwrap();
        text.push_str(&format!(
            "[core]\n\tworktree = {}\n",
            elsewhere.path().display()
        ));
        std::fs::write(&config, text).unwrap();
        // The kept answer for `a.md` covers the entire single-file job.
        assert_eq!(
            changes_of(&history, root, &["a.md"]),
            [on_disk(root, "a.md")]
        );
        assert_eq!(
            changes_of(&history, root, &["a.md", "b.md"]),
            [on_disk(root, "a.md"), on_disk(root, "b.md")]
        );
        assert_eq!(changes(root, &["a.md"]), [on_disk(root, "a.md")]);
    }

    /// The history is that of the directory that the pass holds, whatever stands at the root's path when the worker
    /// opens it: another repository that names this directory as its own work tree dates nothing, and neither does a
    /// path that leads nowhere. A linked work tree whose `.git` file leads to its repository by a relative path is read
    /// from the directory held too. Rejects a read of HEAD by the root's path, which gives the other repository's day
    /// for the same bytes.
    #[test]
    fn the_history_is_read_from_the_directory_that_the_pass_holds() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str| dir.path().join(name);
        let files = [("a.md", "same\n")];
        for (name, day) in [("own", DAY), ("other", 3 * DAY)] {
            std::fs::create_dir(at(name)).unwrap();
            let head = commit(&repository_at(&at(name)), day, &[], &files);
            check_out(&at(name), head, &files);
        }
        let admin = at("own/.git/worktrees/linked");
        std::fs::create_dir_all(&admin).unwrap();
        std::fs::create_dir(at("linked")).unwrap();
        std::fs::copy(at("own/.git/HEAD"), admin.join("HEAD")).unwrap();
        std::fs::write(admin.join("commondir"), "../..\n").unwrap();
        let gitfile = at("linked/.git").display().to_string();
        std::fs::write(admin.join("gitdir"), gitfile + "\n").unwrap();
        std::fs::write(at("linked/.git"), "gitdir: ../own/.git/worktrees/linked\n").unwrap();
        std::fs::write(at("linked/a.md"), "same\n").unwrap();
        assert_eq!(changes(&at("linked"), &["a.md"]), [committed(DAY)]);

        let held = std::fs::File::open(at("own")).unwrap();
        let dated = |history: &History| {
            let wait = PassWait::default();
            let history = || Some(history.clone());
            last_changes(history, &at("own"), held.as_fd(), &["a.md"], &wait)
        };
        std::fs::rename(at("own"), at("moved")).unwrap();
        std::fs::rename(at("other"), at("own")).unwrap();
        let moved = at("moved").display().to_string();
        let config = at("own/.git/config");
        let text = std::fs::read_to_string(&config).unwrap();
        std::fs::write(&config, format!("{text}[core]\n\tworktree = {moved}\n")).unwrap();
        let history = History::start().unwrap();
        assert_eq!(dated(&history), [committed(DAY)]);
        std::fs::rename(at("own"), at("other")).unwrap();
        for reader in [history, History::start().unwrap()] {
            assert_eq!(dated(&reader), [committed(DAY)]);
        }
    }

    /// The reader keeps 64 roots, the one asked about longest ago leaving
    /// first, and 64 paths of each; another HEAD or another directory at a
    /// root starts the root anew.
    #[test]
    fn the_reader_keeps_64_roots_and_64_paths_of_each() {
        let id = |byte: u8| gix::ObjectId::from_bytes_or_panic(&[byte; 20]);
        let here: Directory = (1, 1);
        let root = |index: usize| PathBuf::from(format!("/r{index}"));
        let mut answers = Answers::default();
        for index in 0..64 {
            keep(
                answers.at(&root(index), here, id(9)),
                "a.md",
                id(1),
                Found::NotHeld,
            );
        }
        // Answering the first root again makes the second the oldest.
        assert_eq!(answers.at(&root(0), here, id(9)).len(), 1);
        answers.at(&root(64), here, id(9));
        assert_eq!((answers.roots.len(), answers.order.len()), (64, 64));
        assert!(answers.roots.contains_key(&root(0)));
        assert!(!answers.roots.contains_key(&root(1)));
        assert!(answers.roots.contains_key(&root(2)));

        // Another HEAD, and another directory, start a root anew.
        assert_eq!(answers.at(&root(2), here, id(9)).len(), 1);
        assert!(answers.at(&root(2), here, id(8)).is_empty());
        keep(
            answers.at(&root(2), here, id(8)),
            "a.md",
            id(1),
            Found::Unread,
        );
        assert!(answers.at(&root(2), (1, 2), id(8)).is_empty());

        // The kept answers cover a job when the root keeps, for the job's
        // directory and HEAD, each of its paths with the blob the pass read.
        let kept = |path: &str, blob: u8| (path.to_owned(), id(blob));
        keep(
            answers.at(&root(2), here, id(8)),
            "a.md",
            id(1),
            Found::Unread,
        );
        let one = [kept("a.md", 1)];
        assert!(answers.holds_every(&root(2), here, id(8), &one));
        assert!(!answers.holds_every(&root(2), (1, 2), id(8), &one));
        assert!(!answers.holds_every(&root(2), here, id(9), &one));
        assert!(!answers.holds_every(&root(1), here, id(8), &one));
        assert!(!answers.holds_every(&root(2), here, id(8), &[kept("a.md", 4)]));
        let two = [kept("a.md", 1), kept("b.md", 1)];
        assert!(!answers.holds_every(&root(2), here, id(8), &two));

        // A path's new blob takes the place of its old one, and the 65th
        // path of a root starts the root anew.
        let files = answers.at(&root(3), here, id(9));
        for index in 1..64 {
            keep(files, &format!("f{index}.md"), id(1), Found::NotHeld);
        }
        assert_eq!(files.len(), 64);
        keep(files, "f1.md", id(4), Found::Committed(8));
        assert_eq!(files.len(), 64);
        assert_eq!(files["f1.md"], (id(4), Found::Committed(8)));
        keep(files, "one-more.md", id(1), Found::NotHeld);
        assert_eq!(files.len(), 1);

        // A job whose root has no HEAD commit to read is answered at none,
        // so its root, the oldest, keeps its place and leaves next.
        let (oldest, next) = (answers.order[0].clone(), answers.order[1].clone());
        let no_repository = tempfile::tempdir().unwrap();
        let unread = Job {
            root: oldest.clone(),
            directory: here,
            held: Arc::new(std::fs::File::open(no_repository.path()).unwrap().into()),
            files: vec![("a.md".to_owned(), id(1))],
            until: Instant::now() + AMPLE,
            answer: sync_channel(1).0,
        };
        assert_eq!(answer(&mut answers, &unread), [Some(Found::NotHeld)]);
        answers.at(&root(99), here, id(9));
        assert!(!answers.roots.contains_key(&oldest));
        assert!(answers.roots.contains_key(&next));
    }

    /// Writes `text` to `path` and gives the file the modification time
    /// `seconds` after the epoch.
    fn write_at(path: &Path, text: &str, seconds: u64) {
        std::fs::write(path, text).unwrap();
        let file = std::fs::File::options().write(true).open(path).unwrap();
        file.set_modified(std::time::UNIX_EPOCH + Duration::from_secs(seconds))
            .unwrap();
    }

    /// A reading a write crosses is taken again, and the sample holds the
    /// bytes and the time of the reading that held. A file a write crosses
    /// in both readings, and one that grew past the hashed size during a
    /// reading, give the time of a status taken after and no blob.
    #[test]
    fn a_reading_a_write_crosses_is_taken_again() {
        let dir = tempfile::tempdir().unwrap();
        let root = std::fs::File::open(dir.path()).unwrap();
        let path = dir.path().join("a.md");

        write_at(&path, "one\n", 1_000);
        let mut crossings = 0;
        let sample = sample_between(root.as_fd(), "a.md", &mut || {
            crossings += 1;
            if crossings == 1 {
                write_at(&path, "two\n", 2_000);
            }
        })
        .unwrap();
        assert_eq!(crossings, 2);
        assert_eq!(
            (sample.modified_ms, sample.blob),
            (2_000_000, Some(blob_of("two\n")))
        );

        let mut crossings = 0;
        let sample = sample_between(root.as_fd(), "a.md", &mut || {
            crossings += 1;
            write_at(&path, "new\n", 3_000 + crossings);
        })
        .unwrap();
        assert_eq!(crossings, 2);
        assert_eq!((sample.modified_ms, sample.blob), (3_002_000, None));

        let at_bound = "x".repeat(256 * 1024);
        write_at(&path, &at_bound, 4_000);
        let mut crossings = 0;
        let sample = sample_between(root.as_fd(), "a.md", &mut || {
            crossings += 1;
            write_at(&path, &format!("{at_bound}x"), 5_000);
        })
        .unwrap();
        assert_eq!(crossings, 1);
        assert_eq!((sample.modified_ms, sample.blob), (5_000_000, None));

        // A file unlinked during the reading, with no file at its path
        // afterwards, has no sample.
        write_at(&path, "one\n", 1_000);
        let gone = sample_between(root.as_fd(), "a.md", &mut || {
            let _ = std::fs::remove_file(&path);
            std::fs::write(&path, "again\n").unwrap();
            std::fs::remove_file(&path).unwrap();
        });
        assert!(gone.is_none());
    }

    #[test]
    fn a_refused_openat2_still_samples_a_regular_root_file() {
        use crate::confined_path::open_named_file_without_openat2;

        let dir = tempfile::tempdir().unwrap();
        let root = std::fs::File::open(dir.path()).unwrap();
        write_at(
            &dir.path().join("Guide.md"),
            "Update the release notes.\n",
            1_000,
        );
        let sample = sample_with_open(
            root.as_fd(),
            "Guide.md",
            &mut || {},
            open_named_file_without_openat2,
        )
        .unwrap();
        assert_eq!(sample.modified_ms, 1_000_000);
        assert_eq!(sample.blob, Some(blob_of("Update the release notes.\n")));

        let sample = sample_with_open(
            root.as_fd(),
            "Guide.md",
            &mut || {},
            |root, name, access| match access {
                NamedFileAccess::Read => Err(rustix::io::Errno::ACCESS),
                NamedFileAccess::Metadata => open_named_file_without_openat2(root, name, access),
            },
        )
        .unwrap();
        assert_eq!((sample.modified_ms, sample.blob), (1_000_000, None));
    }

    /// A pass whose reader does not start, since the system gives the process no new thread, shows
    /// the time on disk and leaves one report. A pass behind that moment starts the reader and shows
    /// the commit's time. The daemon's one reader and the process's limit are the subject, so the
    /// test runs itself again as a child. Where the first start's outcome is kept, no later pass
    /// shows the commit's time.
    #[cfg(target_os = "linux")]
    #[test]
    fn the_shared_reader_answers_behind_a_moment_in_which_it_did_not_start() {
        use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
        const CHILD: &str = "EIDNARA_HISTORY_SHORTAGE_TEST_CHILD";
        const END: &str = "end of the child's reports";
        const UNBOUND: &str = "the lowered limit refused no thread, so this run shows nothing";
        if std::env::var_os(CHILD).is_some() {
            // The child's own bound, past its wait for the commit's time: a parent reads until the child ends.
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_secs(30));
                std::process::exit(1);
            });
            // The log's writer starts ahead of the moment, so it takes the reader's report.
            reportln!("start of the child's reports");
            let (dir, repo) = repository();
            let root = dir.path();
            let files = [("a.md", "same\n")];
            check_out(root, commit(&repo, DAY, &[], &files), &files);
            let fd = std::fs::File::open(root).unwrap();
            let ask = || {
                let wait = PassWait::default();
                last_changes(History::shared, root, fd.as_fd(), &["a.md"], &wait)
            };
            let whole = getrlimit(Resource::Nproc);
            let short = Rlimit {
                current: Some(1),
                maximum: whole.maximum,
            };
            setrlimit(Resource::Nproc, short).unwrap();
            let refused = std::thread::Builder::new().spawn(|| {}).is_err();
            // A pass with no file to ask about starts no reader and reports nothing.
            let wait = PassWait::default();
            let absent = last_changes(History::shared, root, fd.as_fd(), &["b.md"], &wait);
            assert_eq!(absent, [None]);
            let inside = ask();
            setrlimit(Resource::Nproc, whole).unwrap();
            if refused {
                assert_eq!(inside, [on_disk(root, "a.md")]);
                assert!(History::shared().is_some(), "the next question starts it");
                // A pass that a loaded host delays past its wait is asked again.
                let deadline = Instant::now() + Duration::from_secs(10);
                let mut behind = ask();
                while behind != [committed(DAY)] && Instant::now() < deadline {
                    behind = ask();
                }
                assert_eq!(behind, [committed(DAY)]);
            } else {
                // The limit does not bind root or a process that holds CAP_SYS_RESOURCE or CAP_SYS_ADMIN.
                reportln!("{UNBOUND}");
            }
            reportln!("{END}");
            // The process stays until the parent has read: an exit drops what is still queued.
            let _ = std::io::stdin().read(&mut [0]);
            return;
        }
        // libtest names tests without the crate segment that `module_path!` includes.
        let module = module_path!()
            .split_once("::")
            .map_or(module_path!(), |(_, rest)| rest);
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg(format!(
                "{module}::{}",
                stringify!(the_shared_reader_answers_behind_a_moment_in_which_it_did_not_start)
            ))
            .arg("--nocapture")
            .env(CHILD, "1")
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let log = std::io::BufReader::new(child.stderr.take().unwrap());
        let mut ended = false;
        let logged: Vec<String> = std::io::BufRead::lines(log)
            .map_while(Result::ok)
            .map(|line| (line.split_once("Z ")).map_or(line.clone(), |(_, text)| text.to_owned()))
            .take_while(|line| {
                ended = line == END;
                !ended
            })
            .collect();
        assert!(ended, "the child's last report did not arrive: {logged:#?}");
        // `wait_with_output` closes the child's standard input first.
        let child = child.wait_with_output().unwrap();
        let stdout = String::from_utf8_lossy(&child.stdout);
        assert!(child.status.success(), "{stdout}\n{logged:#?}");
        assert!(
            stdout.contains("1 passed"),
            "the child must run exactly this test:\n{stdout}"
        );
        if logged.iter().any(|line| line == UNBOUND) {
            assert!(std::env::var_os("CI").is_none(), "{UNBOUND}");
            eprintln!("{UNBOUND}");
            return;
        }
        let refusals = logged
            .iter()
            .filter(|line| line.starts_with("daemon: named file history reader did not start: "));
        assert_eq!(refusals.count(), 1, "{logged:#?}");
    }

    /// A file that does not open for reading keeps its line: it shows its
    /// modification time, and the reader is asked nothing about it.
    #[test]
    fn a_file_that_does_not_open_for_reading_shows_its_time_on_disk() {
        use std::os::unix::fs::PermissionsExt as _;
        let (dir, repo) = repository();
        let root = dir.path();
        let files = [("a.md", "same\n")];
        let head = commit(&repo, DAY, &[], &files);
        check_out(root, head, &files);
        let path = root.join("a.md");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o000)).unwrap();
        if std::fs::File::open(&path).is_ok() {
            // This user opens a file of any mode, so no mode shows the case.
            return;
        }
        assert_eq!(changes(root, &["a.md"]), [on_disk(root, "a.md")]);
    }
}
