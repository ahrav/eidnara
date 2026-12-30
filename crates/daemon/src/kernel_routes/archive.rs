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
use serde_json::{Value, json};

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
/// an archive.
pub(super) fn set(
    store: &KernelStore,
    project: &ProjectBinding,
    (operator_id, archived, may_restore): (&str, bool, bool),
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
    let committed =
        store.commit_with_cancellable_wait(budget.eval(), stopped, intent, false, |envelope| {
            // The log holds this commit too by now, so what stood is what the others say.
            let mut commits = envelope.commits_of(PRODUCER, digest)?;
            commits.retain(|commit| commit.operation_key != operation_key);
            let before = read(commits).remove(digest).unwrap_or_default();
            stood = before.is_archived() == archived || !archived && !may_restore;
            if stood {
                return Err(KernelError::NotFound);
            }
            Ok(String::new())
        });
    // A commit whose acknowledgement could not be recorded answers an error and stands, so the routes are set by the log
    // ahead of that answer. The read has a time of its own; where it fails too, a repeat sets the routes.
    let mut archives = load(store, digest)?;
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
    use super::*;
    use crate::StoreOpenPolicy;
    use crate::kernel_routes::KernelOpenCoordinator;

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
        let cancel = tokio_util::sync::CancellationToken::new();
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
