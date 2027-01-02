//! The state *archived* of a project: how it is stored, how the daemon holds it, and what refuses a write under it.
//!
//! Each change of the state is one commit of the daemon's own, and the newest one says the state. Its key opens with the
//! project's digest and names the state, its actor is the operator's id, and it changes no row.
//! `docs/host-wire-protocol.md` states the operation `archive_project` in the section on archiving a project's memory.

use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;
use std::sync::Mutex;
use std::time::Instant;

use kernel::source_identity::identity_digest;
use kernel::{CommitIntent, Envelope, KernelError, KernelStore, LoggedCommit};
use memory_store::memory_capture::OperatorAct;
use serde_json::{Value, json};

use super::erase::WaitingMessages;
use super::project::{ProjectBinding, SCOPE_ID_PREFIX};
use crate::RouteBindings;
use crate::request_budget::SharedBudget;

const PRODUCER: &str = "eidnara-daemon/kernel-archive";
/// Stands in a key where a caller's names the family of its request, so no caller makes such a key.
const FAMILY: &str = "archive_state";
const ARCHIVED: &str = "archived";
const OPEN: &str = "open";

/// The newest archive and the newest restore of one project, each with its operator and its time.
#[derive(Debug, Clone, Default)]
pub(crate) struct Archive {
    archived: Option<LoggedCommit>,
    restored: Option<LoggedCommit>,
}

impl Archive {
    /// The archive that stands.
    fn standing(&self) -> Option<&LoggedCommit> {
        let restored = self.restored.as_ref().map(|act| act.commit_seq);
        (self.archived.as_ref()).filter(|act| Some(act.commit_seq) > restored)
    }

    pub(crate) fn is_archived(&self) -> bool {
        self.standing().is_some()
    }

    /// When the project was restored last.
    pub(crate) fn restored_at_ms(&self) -> Option<i64> {
        self.restored.as_ref().map(|act| act.recorded_at)
    }

    /// The commit behind which this is the project's state.
    pub(crate) fn newest(&self) -> Option<i64> {
        let acts = [&self.archived, &self.restored].into_iter().flatten();
        acts.map(|act| act.commit_seq).max()
    }

    /// The member `archive` of an answer.
    fn member(&self) -> Value {
        match self.standing() {
            Some(act) => json!({
                "state": ARCHIVED,
                "operator_id": act.actor,
                "at_ms": act.recorded_at,
            }),
            None => json!({"state": OPEN}),
        }
    }
}

/// What the daemon's own commits say of each project that has one, by the project's digest.
pub(crate) type Archives = HashMap<String, Archive>;

/// What the key of an archive ends with: the last message of the project that waited in the queue as the archive was made,
/// and [`process_mark`]. `None` where the archive kept none. The message's time is needed in a later process alone: within
/// one the store gives no number of a row out again.
fn waited_through(archive: &LoggedCommit) -> Option<(i64, Option<i64>)> {
    let mut parts = archive.operation_key.split(':').skip(4);
    let (row, at_ms) = (parts.next()?.parse().ok()?, parts.next()?.parse().ok()?);
    Some((
        row,
        (parts.next()? != process_mark(row, at_ms)).then_some(at_ms),
    ))
}

/// Tells a place that this process wrote from that of an earlier one.
fn process_mark(row: i64, at_ms: i64) -> String {
    static KEYED: std::sync::LazyLock<RandomState> = std::sync::LazyLock::new(RandomState::new);
    format!("{:016x}", KEYED.hash_one((row, at_ms)))
}

/// The start of the key of each commit that sets the project's state to `state`.
fn key(digest: &str, state: &str) -> String {
    format!("{digest}:{FAMILY}:{state}:")
}

/// Reads the state of each project whose digest begins with `digest`: of one, or of all for an empty text.
pub(super) fn load(store: &KernelStore, digest: &str) -> Result<Archives, KernelError> {
    let deadline = Instant::now() + super::erase::READ_WAIT;
    let (_, commits) = store.preview(deadline, |preview| preview.commits_of(PRODUCER, digest))?;
    Ok(read(commits))
}

fn read(commits: Vec<LoggedCommit>) -> Archives {
    let mut archives = Archives::new();
    for commit in commits {
        // A caller can name this producer, and its key has another word in the family's place.
        let mut parts = commit.operation_key.splitn(4, ':');
        let (Some(digest), Some(FAMILY), state, Some(_)) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let of_project = archives.entry(digest.to_owned()).or_default();
        let act = match state {
            Some(ARCHIVED) => &mut of_project.archived,
            Some(OPEN) => &mut of_project.restored,
            _ => continue,
        };
        *act = Some(commit);
    }
    archives
}

/// The member `archive` of the project `digest` in the snapshot of `envelope`.
pub(super) fn state_in(envelope: &Envelope<'_>, digest: &str) -> Result<Value, KernelError> {
    let mut archives = read(envelope.commits_of(PRODUCER, digest)?);
    Ok(archives.remove(digest).unwrap_or_default().member())
}

/// [`refuse_write`] over a read of its own, for work that is about to begin. `Err(None)` says that the project is
/// archived. A read that fails refuses too, as nobody can tell then, and `Err(Some(_))` has its failure, which can be
/// that of a busy store.
pub(crate) fn refuse(store: &KernelStore, digest: &str) -> Result<(), Option<KernelError>> {
    let deadline = Instant::now() + super::erase::READ_WAIT;
    let read = |preview: &mut kernel::Preview<'_>| is_archived_in(preview, digest);
    let (_, archived) = store.preview(deadline, read).map_err(Some)?;
    if archived { Err(None) } else { Ok(()) }
}

/// Whether the project `digest` is archived in the snapshot of `envelope`.
fn is_archived_in(envelope: &Envelope<'_>, digest: &str) -> Result<bool, KernelError> {
    let newest = |state| envelope.newest_commit_under(PRODUCER, &key(digest, state));
    Ok(newest(ARCHIVED)? > newest(OPEN)?)
}

/// Refuses a write into the archived project `digest` with `error`, inside the write's own transaction: a request or a
/// background job that began ahead of the archive can reach the store behind it.
pub(crate) fn refuse_write(
    envelope: &Envelope<'_>,
    digest: &str,
    error: KernelError,
) -> Result<(), KernelError> {
    if is_archived_in(envelope, digest)? {
        return Err(error);
    }
    Ok(())
}

/// [`refuse_write`] with `Busy` for the project of the scope `scope_id`, its own or that of one of its principals.
pub(crate) fn refuse_in_scope(
    envelope: &Envelope<'_>,
    scope_id: Option<&str>,
) -> Result<(), KernelError> {
    let of_project = scope_id.and_then(|id| id.strip_prefix(SCOPE_ID_PREFIX));
    let digest = of_project.and_then(|id| id.split(':').next());
    refuse_write(envelope, digest.unwrap_or_default(), KernelError::Busy)
}

/// Sets the project's state, puts what then stands on its bound routes, and answers the reply's `archive` member. It runs
/// behind the request's commit on each call, a replay among them. A project that has the state already gets no commit, and
/// a restore of a route that `may_restore` is false for changes nothing: one admitted on an open project can come behind
/// an archive. An archive keeps its place behind what waits in the queue, if it gets the gate and that store's answer in
/// half of its time. Its end first abandons what was queued behind that place, and not ahead of its time; where that fails,
/// the archive stands.
pub(super) fn set(
    store: &KernelStore,
    project: &ProjectBinding,
    (operator_id, archived, may_restore): (&str, bool, bool),
    waiting: &WaitingMessages,
    bindings: &Mutex<RouteBindings>,
    budget: &SharedBudget,
) -> Result<Value, KernelError> {
    let digest = project.digest();
    let state = if archived { ARCHIVED } else { OPEN };
    // Under a key of a call alone, so that no receipt answers for another call's change.
    let mut nonce = [0u8; 16];
    getrandom::getrandom(&mut nonce).map_err(|_| KernelError::Io)?;
    let mut operation_key = format!("{}{:032x}", key(digest, state), u128::from_ne_bytes(nonce));
    let mut stood = false;
    let stopped = || budget.is_exhausted();
    let stored = |until| {
        let (_, commits) = store.preview(until, |preview| preview.commits_of(PRODUCER, digest))?;
        Ok(read(commits).remove(digest).unwrap_or_default())
    };
    let publish = |archive: Archive| {
        let member = archive.member();
        let mut bindings = bindings.lock().expect("bindings mutex");
        bindings.set_archive(digest, archive);
        member
    };
    // No publication holds a plan of what is abandoned under the gate. It is held until the routes have the restore's time:
    // nothing is queued meanwhile, each writer that waits for it meets that time, and of two restores the later one reads
    // the project as open and abandons nothing that was queued since. A restore alone ends an archive, so the one that is
    // read here stands until the commit. An open project is left as it is, and asks for neither the gate nor that store.
    //
    // An archive holds it from its look at the queue until the routes know of it, so nothing is queued ahead of it behind
    // that look. One that stands already is left as it is too, with no commit that could make another one behind a restore. A
    // writer can hold the gate or that store for longer than an
    // archive may wait: behind half of its time it goes on and keeps no place.
    let mut gate = None;
    if archived {
        let archive: Archive = stored(budget.deadline())?;
        #[cfg(test)]
        crate::memory_capture::step_for_test(&waiting.held, "read");
        if archive.is_archived() {
            return Ok(publish(archive));
        }
        let now = Instant::now();
        let until = now + budget.deadline().saturating_duration_since(now) / 2;
        gate = waiting.hold_gate(&|| stopped() || Instant::now() >= until);
        let last = (gate.as_ref()).and_then(|_| waiting.last_of(digest, until, budget));
        if let Some((row, at_ms)) = last {
            let mark = process_mark(row, at_ms);
            operation_key = format!("{operation_key}:{row}:{at_ms}:{mark}");
        }
    } else {
        let mut archive: Archive = stored(budget.deadline())?;
        #[cfg(test)]
        crate::memory_capture::step_for_test(&waiting.held, "read");
        if archive.is_archived() && may_restore {
            gate = Some(waiting.hold_gate(&stopped).ok_or(KernelError::Deadline)?);
            archive = stored(budget.deadline())?;
        }
        let (Some(act), Some(gate)) = (archive.standing(), &gate) else {
            return Ok(publish(archive));
        };
        let restore = OperatorAct::Restore {
            archived_at_ms: act.recorded_at,
            waited_through: waited_through(act),
        };
        (waiting.abandon_by(gate, restore, digest, budget)).ok_or(KernelError::Io)?;
    }
    let intent = CommitIntent {
        producer: PRODUCER.to_owned(),
        request_digest: identity_digest(operation_key.as_bytes()),
        operation_key: operation_key.clone(),
        actor: operator_id.to_owned(),
        cause: "operator's archive or restore of a project".to_owned(),
    };
    let committed =
        store.commit_with_cancellable_wait(budget.eval(), stopped, intent, false, |envelope| {
            // The log holds this commit too by now, so what stood is what the others say.
            let mut commits = envelope.commits_of(PRODUCER, digest)?;
            commits.retain(|commit| commit.operation_key != operation_key);
            let before = read(commits).remove(digest).unwrap_or_default();
            stood = before.is_archived() == archived;
            if stood {
                return Err(KernelError::NotFound);
            }
            Ok(String::new())
        });
    // A commit whose acknowledgement could not be recorded answers an error and stands, so the routes are set by the log
    // ahead of that answer. The read has a time of its own; where it fails too, a repeat sets the routes.
    let member = publish(stored(Instant::now() + super::erase::READ_WAIT)?);
    #[cfg(test)]
    crate::memory_capture::step_for_test(&waiting.held, "published");
    drop(gate);
    if !stood {
        committed?;
    }
    Ok(member)
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use host_runtime::CancelSignal;
    use memory_store::MemoryStore;
    use tokio_util::sync::CancellationToken;

    use super::*;
    use crate::StoreOpenPolicy;
    use crate::kernel_routes::KernelOpenCoordinator;
    use crate::memory_capture::CommitGate;
    use crate::request_budget::RequestBudget;

    /// The daemon's own commit that archives the project `digest` or ends its archive, written past the daemon and so met
    /// by no route of it. `call` tells it from the others.
    pub(crate) fn log_archive(store: &KernelStore, digest: &str, state: &str, call: u8) {
        let intent = CommitIntent {
            producer: "eidnara-daemon/kernel-archive".to_owned(),
            operation_key: format!("{digest}:archive_state:{state}:{call}"),
            request_digest: "0".repeat(64),
            actor: "operator-1".to_owned(),
            cause: "test".to_owned(),
        };
        store.commit(intent, |_| Ok(String::new())).unwrap();
    }

    /// Archives the project `digest` past the daemon, and restores it where `restored` says so, and sets the routes as the
    /// handler of the act does.
    pub(crate) fn act_at_the_routes(
        store: &KernelStore,
        digest: &str,
        restored: bool,
        bindings: &Mutex<RouteBindings>,
    ) {
        for state in [ARCHIVED, OPEN].into_iter().take(1 + usize::from(restored)) {
            log_archive(store, digest, state, 9);
        }
        let mut archives = load(store, digest).unwrap();
        let archive = archives.remove(digest).unwrap();
        bindings.lock().unwrap().set_archive(digest, archive);
    }

    /// A restore that cannot abandon what was queued under the archive fails as a store that is not ready does, and the
    /// archive stands with no commit behind it: over a Memory Store that is not open, which no route reaches a Kernel store
    /// beside, over one whose write does not come in time, and while a publication holds the gate. A restore of an open
    /// project, or of a route that may not end an archive, asks for neither and makes no commit, and an archive that comes
    /// behind its read stands. One that waits for a reader of the Kernel under the gate lets the gate go at its own
    /// deadline. The one that ends the archive holds the gate until the routes have its time. Rejects a restore that opens
    /// the project over messages it left, one beside which a publication can write what it abandoned, one that lets a
    /// writer in between the abandonment and the time at the routes, one that waits where there is nothing to do, one that
    /// keeps the gate for as long as a read behind a commit may wait, and one that ends an archive whose messages it did not
    /// abandon.
    #[test]
    fn a_restore_that_cannot_abandon_what_waits_changes_no_state() {
        let dir = tempfile::tempdir().unwrap();
        let store = KernelStore::open(dir.path().join("kernel")).unwrap();
        let project = ProjectBinding::new(dir.path());
        let queue = Arc::new(MemoryStore::open_for_test(dir.path(), "queue"));
        let bindings = Mutex::default();
        let gate = Arc::<CommitGate>::default();
        let store = Arc::new(store);
        // An archive that comes behind a restore's first read, where one is asked for.
        let comes_behind = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let held_behind = Arc::new(Mutex::new(Vec::new()));
        // Another call takes every reader of the Kernel there, where one is asked for, and lets them go behind the second
        // that the restore has.
        let takes_readers = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let step: Arc<dyn Fn(&'static str) + Send + Sync> = {
            let (gate, seen) = (Arc::clone(&gate), Arc::clone(&held_behind));
            let (store, comes) = (Arc::clone(&store), Arc::clone(&comes_behind));
            let takes = Arc::clone(&takes_readers);
            let digest = project.digest().to_owned();
            Arc::new(move |step| {
                if step == "published" {
                    seen.lock().unwrap().push(gate.try_lock().is_err());
                } else if comes.swap(false, std::sync::atomic::Ordering::SeqCst) {
                    log_archive(&store, &digest, ARCHIVED, 0);
                } else if takes.swap(false, std::sync::atomic::Ordering::SeqCst) {
                    let (store, held) = (Arc::clone(&store), Arc::new(std::sync::Barrier::new(2)));
                    let holds = Arc::clone(&held);
                    std::thread::spawn(move || {
                        store.hold_readers_for_test(&holds, Duration::from_millis(1_500));
                    });
                    held.wait();
                }
            })
        };
        let may_restore = std::cell::Cell::new(true);
        let restore = |queue: Option<&Arc<MemoryStore>>, within_ms: u64| {
            let mut held = crate::memory_capture::NativeCaptureState::default();
            held.step_for_test = Some(Arc::clone(&step));
            let waiting = WaitingMessages {
                store: queue.cloned(),
                gate: Arc::clone(&gate),
                held: Arc::new(Mutex::new(held)),
                routes: Arc::default(),
            };
            let cancel = CancelSignal::observing(CancellationToken::new());
            let longest = Some(Duration::from_secs(30));
            let budget = RequestBudget::derive(cancel, Some(within_ms), longest).unwrap();
            let to = ("operator-1", false, may_restore.get());
            set(&store, &project, to, &waiting, &bindings, budget.shared())
        };
        let open = json!({"state": OPEN});
        let (publishes, tip) = (gate.lock().unwrap(), store.tip().unwrap());
        assert_eq!(restore(None, 30_000), Ok(open.clone()));
        assert_eq!(store.tip().unwrap(), tip);
        drop(publishes);
        comes_behind.store(true, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(restore(None, 30_000), Ok(open.clone()));
        assert_eq!(refuse(&store, project.digest()), Err(None));
        let tip = store.tip().unwrap();
        may_restore.set(false);
        assert_eq!(restore(None, 30_000).unwrap()["state"], ARCHIVED);
        may_restore.set(true);
        assert_eq!(restore(None, 30_000), Err(KernelError::Io));
        let held = queue.hold_unread_captures();
        assert!(restore(Some(&queue), 100).is_err());
        drop(held);
        let publishes = gate.lock().unwrap();
        assert!(restore(Some(&queue), 100).is_err());
        drop(publishes);
        takes_readers.store(true, std::sync::atomic::Ordering::SeqCst);
        assert_eq!(restore(Some(&queue), 1_000), Err(KernelError::Deadline));
        assert!(gate.try_lock().is_ok());
        assert_eq!(store.tip().unwrap(), tip);
        assert_eq!(
            bindings.lock().unwrap().restored_at_ms(project.digest()),
            None
        );
        assert_eq!(*held_behind.lock().unwrap(), [false; 0]);
        assert_eq!(restore(Some(&queue), 30_000), Ok(open));
        assert_eq!(*held_behind.lock().unwrap(), [true]);
        assert!(gate.try_lock().is_ok());
        let bindings = bindings.lock().unwrap();
        assert!(bindings.restored_at_ms(project.digest()).is_some());
    }

    /// An archive keeps its place behind the last message that waits, and holds the gate from that look until the routes know
    /// of it, so each message that is queued behind the look is queued behind the archive. It keeps none while another holds
    /// the gate beyond half of its time or where that store is closed, and is made all the same. One of a project that is
    /// archived already changes nothing, also where a restore comes right behind its read. Rejects an archive that takes no
    /// gate, one that lets it go ahead of the routes, one
    /// that keeps another row, or one without the gate, one that fails where it keeps none, and one that is made behind such a
    /// restore with no place.
    #[test]
    fn an_archive_keeps_its_place_behind_what_waits() {
        use memory_store::memory_capture::{CaptureEnqueue, CaptureSource};
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(KernelStore::open(dir.path().join("kernel")).unwrap());
        let queue = Arc::new(MemoryStore::open_for_test(dir.path(), "queue"));
        let [named, held, closed] = ["named", "held", "closed"].map(|name| {
            let root = dir.path().join(name);
            std::fs::create_dir(&root).unwrap();
            ProjectBinding::new(&root)
        });
        let offer = |message_id: &str, at_ms: i64| {
            let source = CaptureSource {
                project: named.digest(),
                harness: "pi",
                session_id: "session",
                message_id,
                role: "user",
                text: "Use port 4321 for staging.",
            };
            let queued = queue.enqueue_memory_capture(source, at_ms).unwrap();
            assert!(matches!(queued, CaptureEnqueue::Accepted { .. }));
        };
        offer("first", 12);
        offer("last", 11);
        let (bindings, gate) = (Mutex::default(), Arc::<CommitGate>::default());
        let held_behind = Arc::new(Mutex::new(Vec::new()));
        // A restore that comes behind an archive's read, where one is asked for.
        let is_restored = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let archive = |project: &ProjectBinding, queue: Option<&Arc<MemoryStore>>, within_ms| {
            let mut held = crate::memory_capture::NativeCaptureState::default();
            let (looks, seen) = (Arc::clone(&gate), Arc::clone(&held_behind));
            let (kernel, restored) = (Arc::clone(&store), Arc::clone(&is_restored));
            let digest = project.digest().to_owned();
            held.step_for_test = Some(Arc::new(move |step| {
                if step == "published" {
                    seen.lock().unwrap().push(looks.try_lock().is_err());
                } else if restored.load(std::sync::atomic::Ordering::Relaxed) {
                    log_archive(&kernel, &digest, OPEN, 1);
                }
            }));
            let waiting = WaitingMessages {
                store: queue.cloned(),
                gate: Arc::clone(&gate),
                held: Arc::new(Mutex::new(held)),
                routes: Arc::default(),
            };
            let cancel = CancelSignal::observing(CancellationToken::new());
            let longest = Some(Duration::from_secs(30));
            let budget = RequestBudget::derive(cancel, Some(within_ms), longest).unwrap();
            let to = ("operator-1", true, true);
            set(&store, project, to, &waiting, &bindings, budget.shared())
        };
        let place = |project: &ProjectBinding| {
            let archives = load(&store, project.digest()).unwrap();
            waited_through(archives[project.digest()].standing().unwrap())
        };
        let publishes = gate.lock().unwrap();
        let beside = archive(&held, Some(&queue), 6_000).unwrap();
        assert_eq!((&beside["state"], place(&held)), (&json!(ARCHIVED), None));
        drop(publishes);
        held_behind.lock().unwrap().clear();
        assert_eq!(
            archive(&named, Some(&queue), 30_000).unwrap()["state"],
            ARCHIVED
        );
        assert_eq!(*held_behind.lock().unwrap(), [true]);
        assert!(gate.try_lock().is_ok());
        let soon = Instant::now() + Duration::from_secs(60);
        let last = queue.last_waiting_of_project(named.digest(), soon, || false);
        let last = last.unwrap();
        assert_eq!(last.1, 11);
        let last = (last.0, None);
        assert_eq!(place(&named), Some(last));
        offer("behind", 13);
        let publishes = gate.lock().unwrap();
        let tip = store.tip().unwrap();
        assert_eq!(
            archive(&named, Some(&queue), 30_000).unwrap()["state"],
            ARCHIVED
        );
        assert_eq!((store.tip().unwrap(), place(&named)), (tip, Some(last)));
        drop(publishes);
        assert_eq!(archive(&closed, None, 30_000).unwrap()["state"], ARCHIVED);
        assert_eq!(place(&closed), None);

        is_restored.store(true, std::sync::atomic::Ordering::Relaxed);
        archive(&named, Some(&queue), 30_000).unwrap();
        assert_eq!(store.tip().unwrap(), tip + 2);
        let stands = load(&store, named.digest()).unwrap();
        assert!(!stands[named.digest()].is_archived(), "the restore's state");
    }

    /// The routes keep the state of the newest commit where an older reading of the log comes behind it, as that of a call
    /// which another one overtook. The open hands the stored states over ahead of the moment at which a route finds the
    /// store. Rejects a memory that the last caller wins, a load behind the store's publication, and work that begins
    /// where nobody can tell of an archive.
    #[tokio::test]
    async fn the_newest_state_stands_and_is_known_before_the_store_is_ready() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("kernel");
        let store = KernelStore::open(&root).unwrap();
        log_archive(&store, "digest", ARCHIVED, 1);
        let mut older = load(&store, "digest").unwrap();
        log_archive(&store, "digest", OPEN, 0);
        let mut newer = load(&store, "digest").unwrap();
        let mut bindings = RouteBindings::default();
        for archives in [&mut newer, &mut older] {
            bindings.set_archive("digest", archives.remove("digest").unwrap());
            assert!(!bindings.is_archived("digest"));
        }
        log_archive(&store, "digest", ARCHIVED, 0);
        log_archive(&store, "digest", "another-word", 0);
        log_archive(&store, "another", ARCHIVED, 0);
        assert_eq!(load(&store, "digest").unwrap().len(), 1);
        // Neither reader takes another word, or a key with no fourth part, for a restore.
        let short = CommitIntent {
            producer: PRODUCER.to_owned(),
            operation_key: "digest:archive_state:open".to_owned(),
            request_digest: "0".repeat(64),
            actor: "operator-1".to_owned(),
            cause: "test".to_owned(),
        };
        store.commit(short, |_| Ok(String::new())).unwrap();
        assert_eq!(refuse(&store, "digest"), Err(None));
        assert!(load(&store, "digest").unwrap()["digest"].is_archived());
        drop(store);

        let coordinator = KernelOpenCoordinator::new();
        let mut loaded = None;
        let cancel = CancellationToken::new();
        let keep = |archives: Archives| {
            assert!(coordinator.kernel_store().is_err());
            loaded = Some(["digest", "another"].map(|digest| archives[digest].is_archived()));
        };
        let policy = StoreOpenPolicy::default();
        coordinator
            .open_with(root.clone(), policy, cancel, keep)
            .await;
        assert_eq!(loaded, Some([true, true]));

        // Where the log cannot be read, work on an open project is held as well.
        let store = coordinator.kernel_store().unwrap();
        assert_eq!(refuse(&store, "open"), Ok(()));
        let log = rusqlite::Connection::open(root.join("kernel.sqlite")).unwrap();
        log.execute_batch("ALTER TABLE commit_log RENAME TO away")
            .unwrap();
        assert!(refuse(&store, "open").is_err());
    }
}
