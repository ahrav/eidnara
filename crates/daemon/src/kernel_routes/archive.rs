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
use super::project::ProjectBinding;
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

/// Reads every project's state.
pub(super) fn load(store: &KernelStore, deadline: Instant) -> Result<Archives, KernelError> {
    let (_, commits) = store.preview(deadline, |preview| preview.commits_of(PRODUCER))?;
    Ok(read(commits))
}

fn read(commits: Vec<LoggedCommit>) -> Archives {
    let mut archives = Archives::new();
    for commit in commits {
        // A caller can name this producer, and its key has another word in the family's place.
        let mut parts = commit.operation_key.splitn(4, ':');
        let (Some(digest), Some(FAMILY), Some(state)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let is_archive = state == ARCHIVED;
        let of_project = archives.entry(digest.to_owned()).or_default();
        let act = if is_archive {
            &mut of_project.archived
        } else {
            &mut of_project.restored
        };
        *act = Some(commit);
    }
    archives
}

/// The member `archive` of the project `digest` in the snapshot of `envelope`.
pub(super) fn state_in(envelope: &Envelope<'_>, digest: &str) -> Result<Value, KernelError> {
    let mut archives = read(envelope.commits_of(PRODUCER)?);
    Ok(archives.remove(digest).unwrap_or_default().member())
}

/// [`refuse_write`] over a read of its own, for work that is about to begin or to write by a commit which takes no check.
/// `Busy` says that the project is archived; a read that fails says so too, as nobody can tell then.
pub(crate) fn refuse(store: &KernelStore, digest: &str) -> Result<(), KernelError> {
    let deadline = Instant::now() + super::erase::READ_WAIT;
    let read = |preview: &mut kernel::Preview<'_>| refuse_write(preview, digest, KernelError::Busy);
    store.preview(deadline, read).map(|(_, ())| ())
}

/// Refuses a write into the archived project `digest` with `error`, inside the write's own transaction: a request or a
/// background job that began ahead of the archive can reach the store behind it.
pub(crate) fn refuse_write(
    envelope: &Envelope<'_>,
    digest: &str,
    error: KernelError,
) -> Result<(), KernelError> {
    let newest = |state| envelope.newest_commit_under(PRODUCER, &key(digest, state));
    if newest(ARCHIVED)? > newest(OPEN)? {
        return Err(error);
    }
    Ok(())
}

/// Sets the project's state, puts what then stands on its bound routes, and answers the reply's `archive` member. It runs
/// behind the request's commit on each call, a replay among them. A project that has the state already gets no commit.
/// The end of an archive first abandons what was queued under it; where that fails, the archive stands.
pub(super) fn set(
    store: &KernelStore,
    project: &ProjectBinding,
    (operator_id, archived): (&str, bool),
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
    let mut stood = false;
    let stopped = || budget.is_exhausted();
    // No publication holds a plan of what is abandoned under the gate. It is held until the commit has ended: nothing is
    // queued meanwhile, so an archive that comes behind the read leaves nothing to abandon, and of two restores the later
    // one reads the project as open and abandons nothing that was queued since.
    let gate = (!archived)
        .then(|| waiting.hold_gate(budget).ok_or(KernelError::Deadline))
        .transpose()?;
    if gate.is_some()
        && let Some(archive) = load(store, budget.deadline())?.get(digest)
        && let Some(act) = archive.standing()
    {
        let archived_at_ms = act.recorded_at;
        let restore = OperatorAct::Restore { archived_at_ms };
        (waiting.abandon_by(restore, digest, budget)).ok_or(KernelError::Io)?;
    }
    let committed =
        store.commit_with_cancellable_wait(budget.eval(), stopped, intent, false, |envelope| {
            // The log holds this commit too by now, so what stood is what the others say.
            let mut commits = envelope.commits_of(PRODUCER)?;
            commits.retain(|commit| commit.operation_key != operation_key);
            let before = read(commits).remove(digest).unwrap_or_default();
            stood = before.is_archived() == archived;
            if stood {
                return Err(KernelError::NotFound);
            }
            Ok(String::new())
        });
    drop(gate);
    // A commit whose acknowledgement could not be recorded answers an error and stands, so the routes are set by the log
    // ahead of that answer. The read has a time of its own; where it fails too, a repeat sets the routes.
    let mut archives = load(store, Instant::now() + super::erase::READ_WAIT)?;
    let archive = archives.remove(digest).unwrap_or_default();
    let member = archive.member();
    let mut bindings = bindings.lock().expect("bindings mutex");
    bindings.set_archive(digest, archive);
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

    /// A restore that cannot abandon what was queued under the archive fails as a store that is not ready does, and the
    /// archive stands with no commit behind it: over a Memory Store that is not open, which no route reaches a Kernel store
    /// beside, over one whose write does not come in time, and while a publication holds the gate. A restore of an open
    /// project asks nothing of that store. Rejects a restore that opens the project over messages it left, and one beside
    /// which a publication can write what it abandoned.
    #[test]
    fn a_restore_that_cannot_abandon_what_waits_changes_no_state() {
        let dir = tempfile::tempdir().unwrap();
        let store = KernelStore::open(dir.path().join("kernel")).unwrap();
        let project = ProjectBinding::new(dir.path());
        let queue = Arc::new(MemoryStore::open_for_test(dir.path(), "queue"));
        let bindings = Mutex::default();
        let gate = Arc::<CommitGate>::default();
        let restore = |queue: Option<&Arc<MemoryStore>>, within_ms: u64| {
            let waiting = WaitingMessages {
                store: queue.cloned(),
                gate: Arc::clone(&gate),
                held: Arc::default(),
            };
            let cancel = CancelSignal::observing(CancellationToken::new());
            let longest = Some(Duration::from_secs(30));
            let budget = RequestBudget::derive(cancel, Some(within_ms), longest).unwrap();
            let to = ("operator-1", false);
            set(&store, &project, to, &waiting, &bindings, budget.shared())
        };
        let open = json!({"state": OPEN});
        assert_eq!(restore(None, 30_000), Ok(open.clone()));
        log_archive(&store, project.digest(), ARCHIVED, 0);
        let tip = store.tip().unwrap();
        assert_eq!(restore(None, 30_000), Err(KernelError::Io));
        let held = queue.hold_unread_captures();
        assert!(restore(Some(&queue), 100).is_err());
        drop(held);
        let publishes = gate.lock().unwrap();
        assert!(restore(Some(&queue), 100).is_err());
        drop(publishes);
        assert_eq!(store.tip().unwrap(), tip);
        assert_eq!(
            bindings.lock().unwrap().restored_at_ms(project.digest()),
            None
        );
        assert_eq!(restore(Some(&queue), 30_000), Ok(open));
        let bindings = bindings.lock().unwrap();
        assert!(bindings.restored_at_ms(project.digest()).is_some());
    }

    /// The routes keep the state of the newest commit where an older reading of the log comes behind it, as that of a call
    /// which another one overtook. The open hands the stored states over ahead of the moment at which a route finds the
    /// store. Rejects a memory that the last caller wins, and a load behind the store's publication.
    #[tokio::test]
    async fn the_newest_state_stands_and_is_known_before_the_store_is_ready() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("kernel");
        let store = KernelStore::open(&root).unwrap();
        let deadline = || Instant::now() + super::super::erase::READ_WAIT;
        log_archive(&store, "digest", ARCHIVED, 0);
        let mut older = load(&store, deadline()).unwrap();
        log_archive(&store, "digest", OPEN, 0);
        let mut newer = load(&store, deadline()).unwrap();
        let mut bindings = RouteBindings::default();
        for archives in [&mut newer, &mut older] {
            bindings.set_archive("digest", archives.remove("digest").unwrap());
            assert!(!bindings.is_archived("digest"));
        }
        log_archive(&store, "digest", ARCHIVED, 1);
        drop(store);

        let coordinator = KernelOpenCoordinator::new();
        let mut loaded = None;
        let cancel = CancellationToken::new();
        let keep = |archives: Archives| {
            assert!(coordinator.kernel_store().is_err());
            loaded = Some(archives["digest"].is_archived());
        };
        let policy = StoreOpenPolicy::default();
        coordinator.open_with(root, policy, cancel, keep).await;
        assert!(coordinator.kernel_store().is_ok());
        assert_eq!(loaded, Some(true));
    }
}
