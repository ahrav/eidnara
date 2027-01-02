//! The state *archived* of a project: how it is stored, how the daemon holds it, and what refuses a write under it.
//!
//! Each change of the state is one commit of the daemon's own, and the newest one says the state. Its key opens with the
//! project's digest and names the state, its actor is the operator's id, and it changes no row.
//! `docs/host-wire-protocol.md` states the operation `archive_project` in the section on archiving a project's memory.

use std::collections::HashMap;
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
/// an archive. The end of an archive first abandons what was queued under it; where that fails, the archive stands.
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
    let operation_key = format!("{}{:032x}", key(digest, state), u128::from_ne_bytes(nonce));
    let intent = CommitIntent {
        producer: PRODUCER.to_owned(),
        request_digest: identity_digest(operation_key.as_bytes()),
        operation_key: operation_key.clone(),
        actor: operator_id.to_owned(),
        cause: "operator's archive or restore of a project".to_owned(),
    };
    let (mut stood, mut seen) = (false, None);
    let stopped = || budget.is_exhausted();
    let stored = |until| {
        let (_, commits) = store.preview(until, |preview| preview.commits_of(PRODUCER, digest))?;
        Ok(read(commits).remove(digest).unwrap_or_default())
    };
    // The answer is what the routes then have, which is a later act's state where one overtook this call.
    let publish = |archive: Archive| {
        let mut bindings = bindings.lock().expect("bindings mutex");
        bindings.set_archive(digest, archive);
        let held = bindings.archives.get(digest);
        held.map_or_else(|| Archive::default().member(), Archive::member)
    };
    // No publication holds a plan of what is abandoned under the gate. It is held until the routes have the restore's time:
    // nothing is queued meanwhile, each writer that waits for it meets that time, and of two restores the later one reads
    // the project as open and abandons nothing that was queued since. A restore alone ends an archive, so the one that is
    // read here stands until the commit. An open project is left as it is, and asks for neither the gate nor that store.
    let mut gate = None;
    if !archived {
        let mut archive: Archive = stored(budget.deadline())?;
        #[cfg(test)]
        crate::memory_capture::step_for_test(&waiting.held, "read");
        if archive.is_archived() && may_restore {
            gate = Some(waiting.hold_gate(budget).ok_or(KernelError::Deadline)?);
            archive = stored(budget.deadline())?;
        }
        let (Some(act), Some(gate)) = (archive.standing(), &gate) else {
            return Ok(publish(archive));
        };
        let archived_at_ms = act.recorded_at;
        let restore = OperatorAct::Restore { archived_at_ms };
        (waiting.abandon_by(gate, restore, digest, budget)).ok_or(KernelError::Io)?;
    }
    let committed =
        store.commit_with_cancellable_wait(budget.eval(), stopped, intent, false, |envelope| {
            // The log holds this commit too by now, so what stood is what the others say.
            let mut commits = envelope.commits_of(PRODUCER, digest)?;
            let own = commits.pop_if(|commit| commit.operation_key == operation_key);
            let mut state = read(commits).remove(digest).unwrap_or_default();
            stood = state.is_archived() == archived;
            if !stood && archived {
                state.archived = own;
            } else if !stood {
                state.restored = own;
            }
            seen = Some(state);
            if stood {
                return Err(KernelError::NotFound);
            }
            Ok(String::new())
        });
    // A commit whose acknowledgement could not be recorded answers an error and stands, so the routes are set by the log
    // ahead of that answer. The read has a time of its own. Where it fails behind a commit that is known to stand, or behind
    // a state that stood, the routes are set by what the commit saw of the log; else a repeat sets them.
    let read_back = stored(Instant::now() + super::erase::READ_WAIT);
    let known = seen.filter(|_| stood || committed.is_ok());
    let member = publish(read_back.or_else(|error| known.ok_or(error))?);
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

    /// An archive whose commit stands withholds the project also where no reader of the Kernel is free behind the commit
    /// for as long as the read of the log may wait, and so does a repeat behind an archive that the routes never learned
    /// of. Each answers with the act that stands. Where a later restore is at the routes by then, they keep it, and the
    /// answer is that state. Rejects a daemon that leaves the routes open there until somebody repeats the request, as each
    /// read served the archived project's memory meanwhile, and one that answers a state which the routes do not have.
    #[test]
    fn an_archive_that_stands_is_at_the_routes_where_the_log_cannot_be_read_behind_it() {
        let dir = tempfile::tempdir().unwrap();
        let store = Arc::new(KernelStore::open(dir.path().join("kernel")).unwrap());
        let projects = ["new", "stood", "overtaken"].map(|name| {
            std::fs::create_dir(dir.path().join(name)).unwrap();
            ProjectBinding::new(&dir.path().join(name))
        });
        log_archive(&store, projects[1].digest(), ARCHIVED, 0);
        let bindings = Mutex::<RouteBindings>::default();
        let later = Archive {
            archived: None,
            restored: Some(LoggedCommit {
                commit_seq: i64::MAX,
                operation_key: String::new(),
                actor: "operator-3".to_owned(),
                recorded_at: 0,
            }),
        };
        let overtaken = projects[2].digest();
        bindings.lock().unwrap().set_archive(overtaken, later);
        let archive = |project: &ProjectBinding| {
            let waiting = WaitingMessages {
                store: None,
                gate: Arc::default(),
                held: Arc::default(),
                routes: Arc::default(),
            };
            let cancel = CancelSignal::observing(CancellationToken::new());
            let longest = Some(Duration::from_secs(30));
            let budget = RequestBudget::derive(cancel, Some(30_000), longest).unwrap();
            let act = ("operator-2", true, true);
            set(&store, project, act, &waiting, &bindings, budget.shared())
        };
        let answers = store.with_readers_held_for_test(|| {
            std::thread::scope(|scope| {
                let acts = projects.each_ref().map(|it| scope.spawn(|| archive(it)));
                acts.map(|act| act.join().unwrap().unwrap())
            })
        });
        assert_eq!(answers[2], json!({"state": OPEN}));
        let operators = answers.map(|answer| answer["operator_id"].clone());
        assert_eq!(operators[..2], ["operator-2", "operator-1"]);
        let bindings = bindings.into_inner().unwrap();
        assert!(!bindings.is_archived(overtaken));
        for project in &projects[..2] {
            assert!(bindings.is_archived(project.digest()));
            let stored = load(&store, project.digest()).unwrap();
            let newest = stored[project.digest()].newest();
            assert_eq!(bindings.archives[project.digest()].newest(), newest);
        }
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
