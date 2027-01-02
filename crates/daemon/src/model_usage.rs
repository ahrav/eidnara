//! Bounded accounting for daemon-owned model runs, and for the extraction calls that a harness runs under the daemon's
//! lease and reports with its submit. What a project's calls took stands in this process, and what a session's
//! summaries took in the Memory Store, where the next daemon finds it: Pi's plugin adds it to Pi's own totals.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};
use std::time::{Duration, Instant};

use host_runtime::model_execution::config::MAX_ROUTE_SESSION_BYTES;
use host_runtime::model_execution::usage::{
    MAX_TOKEN_COUNT, RunObservation, TokenUsage, UsageReceipt,
};
use host_runtime::reportln;
use memory_store::summarizer_timeline::FAILED_MODEL_MAX_BYTES;
use memory_store::summary_usage::{SummaryCount, SummaryScope};
use memory_store::{MemoryStore, MemoryStoreError};
use serde::{Deserialize, Serialize};
use storage::StoreError;

use crate::SessionBinding;
use crate::memory_capture::{DELETED_SESSIONS_BYTES_BOUND, DeletedSessions};

const LIMITS: Limits = Limits {
    projects: 64,
    pending: 128,
};
const SCOPE_BYTES: usize = 512;
/// The `summary` rows of a count that name a model. The runs of a further model share the row without a name.
const NAMED_ROWS: usize = 64;
/// A session has one live firing, which registers itself and its attempt, and a host has 1,024 routes.
const SUMMARY_RUNS: usize = 2 * 1024;
/// How long the store's write lock is waited for, which is as long as any other write waits.
const WRITE_WAIT: Duration = Duration::from_secs(5);
/// The same behind one that has waited in vain: short, since a host has ten seconds to end, and a wait keeps every count
/// back.
const NEXT_WAIT: Duration = Duration::from_millis(100);
/// Bounded keys, rows, registrations, and recent deletions. No request text is retained.
pub(crate) const RETAINED_BYTES_BOUND: u64 =
    2048 * (LIMITS.projects + LIMITS.pending + SUMMARY_RUNS) as u64 + DELETED_SESSIONS_BYTES_BOUND;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Summary,
    Sorting,
    Review,
    Extraction,
}

/// The project-wide calls. A summary always belongs to a session instead. An extraction is a harness's own call, and the
/// row adds up those of each harness, session and principal of the project.
pub(crate) enum ProjectKind {
    Sorting,
    Review,
    Extraction,
}

#[derive(Clone, PartialEq, Eq)]
enum Scope {
    Session(SummaryScope),
    Project(String),
}

/// What the counted runs of one kind took, and for a session's summaries those of one model. The store keeps a
/// session's rows in this form.
#[derive(Clone, Serialize, Deserialize)]
struct Row {
    kind: Kind,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<String>,
    calls: u64,
    unreported: u64,
    refused: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    since_ms: Option<i64>,
    #[serde(flatten)]
    tokens: Option<TokenUsage>,
}

impl Row {
    fn observe(&mut self, usage: Option<TokenUsage>) -> bool {
        if self.calls == MAX_TOKEN_COUNT {
            return false;
        }
        let is_first_report = self.calls == self.unreported;
        self.calls += 1;
        match usage {
            None => self.unreported += 1,
            Some(usage) if is_first_report => self.tokens = Some(usage),
            // Behind a sum that was no exact number any more the row has no counts.
            Some(usage) => self.tokens = self.tokens.and_then(|sum| sum.checked_add(usage)),
        }
        true
    }
}

/// The row among `rows` that counts a run of `kind` by `model`, made where there is none yet: the one without a name
/// where [`NAMED_ROWS`] others have theirs.
fn row_of<'a>(rows: &'a mut Vec<Row>, kind: Kind, model: Option<&str>) -> &'a mut Row {
    let names = |row: &Row| row.kind == kind && row.model.as_deref() == model;
    let is_full = rows.iter().filter(|row| row.model.is_some()).count() >= NAMED_ROWS;
    let model = model.filter(|_| !is_full || rows.iter().any(names));
    let held = (rows.iter()).position(|row| row.kind == kind && row.model.as_deref() == model);
    let at = held.unwrap_or_else(|| {
        rows.push(Row {
            kind,
            model: model.map(str::to_owned),
            calls: 0,
            unreported: 0,
            refused: 0,
            since_ms: None,
            tokens: None,
        });
        rows.len() - 1
    });
    &mut rows[at]
}

/// The rows as a status shows them, each with the beginning of its count: those with a name first.
fn shown(mut rows: Vec<Row>, since_ms: Option<i64>) -> Vec<Row> {
    rows.sort_by_key(|row| (row.model.is_none(), row.kind));
    for row in &mut rows {
        row.since_ms = since_ms;
    }
    rows
}

/// Snapshot of observed accounts for one bound route.
#[derive(Serialize)]
pub(crate) struct Status {
    since_ms: i64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    session: Vec<Row>,
    /// The store could not give the session's counts, or has not taken each.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    session_unread: bool,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    project: Vec<Row>,
}

/// What the calls of one project took.
struct Account {
    project: String,
    identity: Arc<()>,
    since_ms: Option<i64>,
    rows: Vec<Row>,
}

/// What a run adds to its count.
#[derive(Clone, Copy)]
enum Change {
    Run(Option<TokenUsage>),
    /// The answer of a run that is counted was of no use.
    Refusal,
}

/// A change to the count of a session's summaries, and the store that holds the count.
struct Summary {
    store: Arc<MemoryStore>,
    scope: SummaryScope,
    model: Option<String>,
    now_ms: i64,
    change: Change,
}

impl Summary {
    /// Makes the change in the count of `daemon`, and begins that with its first run. Each daemon has a count of its own:
    /// a store that is put back from a copy then holds each one as its daemon had left it, and what is counted behind
    /// that has a beginning that no reader has seen.
    fn write(&self, daemon: u64, wait: Duration) -> Result<(), MemoryStoreError> {
        let change = |counts: &mut Vec<SummaryCount<Row>>, earliest_ms: i64| {
            let own = counts.iter().position(|count| count.daemon == daemon);
            if own.is_none() {
                // A deletion has ended the count that held the refused run.
                if matches!(self.change, Change::Refusal) {
                    return;
                }
                // Under a clock that was set back, chance tells two counts apart that no store ever held together.
                let behind = self.now_ms < earliest_ms;
                counts.push(SummaryCount {
                    since_ms: self.now_ms.max(earliest_ms)
                        + i64::from(behind) * (random() % 1_000) as i64,
                    daemon,
                    rows: Vec::new(),
                });
            }
            let at = own.unwrap_or(counts.len() - 1);
            let row = row_of(&mut counts[at].rows, Kind::Summary, self.model.as_deref());
            match self.change {
                Change::Run(usage) => {
                    row.observe(usage);
                }
                Change::Refusal => row.refused = row.calls.min(row.refused + 1),
            }
        };
        (self.store).change_summary_counts(&self.scope, Instant::now() + wait, change)
    }
}

fn random() -> u64 {
    let mut bytes = [0; 8];
    getrandom::getrandom(&mut bytes).expect("OS entropy for a count of summaries");
    u64::from_ne_bytes(bytes)
}

struct Registration {
    scope: Scope,
    kind: Kind,
    /// The model of an attempt at a summary, where a row can name it.
    model: Option<String>,
    identity: Weak<()>,
}

struct Limits {
    projects: usize,
    pending: usize,
}

struct State {
    /// The start of this daemon.
    since_ms: i64,
    /// What tells its counts from those of another that began in the same millisecond.
    daemon: u64,
    limits: Limits,
    pending: Vec<Registration>,
    /// The newest deletions, shared by registration and forgetting without the capture writer's gate.
    forgotten: DeletedSessions,
    /// Oldest observed account first. A status read or an unsent run does not touch it.
    accounts: Vec<Account>,
    partial_projects: bool,
    /// What the store has not taken yet, the oldest first. No firing begins while it takes no write at all.
    unwritten: Vec<Summary>,
}

impl State {
    /// Whether a run of `kind` has room. A summary always has: its firing holds more than its registration does.
    fn registration_room(&mut self, kind: Kind) -> bool {
        self.pending.retain(|run| run.identity.strong_count() != 0);
        let others = self.pending.iter().filter(|run| run.kind != Kind::Summary);
        kind == Kind::Summary || others.count() < self.limits.pending
    }

    fn register(&mut self, scope: Scope, kind: Kind, model: Option<String>) -> Arc<()> {
        let identity = Arc::new(());
        self.pending.push(Registration {
            scope,
            kind,
            model,
            identity: Arc::downgrade(&identity),
        });
        identity
    }

    /// Offers the store what it has not taken, each count's in order. Behind one that it refuses the same count's later ones
    /// wait, and those of other counts do not.
    fn write(&mut self) {
        let mut refused: Vec<SummaryScope> = Vec::new();
        let mut wait = WRITE_WAIT;
        self.unwritten.retain(|next| {
            if refused.contains(&next.scope) {
                return true;
            }
            let Err(error) = next.write(self.daemon, wait) else {
                return false;
            };
            reportln!("daemon: a count of summaries waits for the store: {error}");
            if matches!(error, MemoryStoreError::Store(StoreError::Deadline)) {
                wait = NEXT_WAIT;
            }
            refused.push(next.scope.clone());
            true
        });
    }

    fn observed(
        &mut self,
        project: String,
        kind: Kind,
        usage: Option<TokenUsage>,
        now_ms: i64,
    ) -> Option<Weak<()>> {
        let held = (self.accounts.iter()).position(|account| account.project == project);
        let mut account = if let Some(pos) = held {
            self.accounts.remove(pos)
        } else {
            if self.accounts.len() == self.limits.projects {
                let evicted = self.accounts.remove(0);
                let scope = Scope::Project(evicted.project);
                self.pending.retain(|run| run.scope != scope);
                self.partial_projects = true;
            }
            Account {
                project,
                identity: Arc::new(()),
                since_ms: self.partial_projects.then_some(now_ms),
                rows: Vec::new(),
            }
        };
        let counted = row_of(&mut account.rows, kind, None).observe(usage);
        let identity = counted.then(|| Arc::downgrade(&account.identity));
        self.accounts.push(account);
        identity
    }
}

pub(crate) struct ModelUsage {
    state: Arc<Mutex<State>>,
}

impl Default for ModelUsage {
    fn default() -> Self {
        Self::new(crate::now_ms(), LIMITS)
    }
}

impl ModelUsage {
    fn new(since_ms: i64, limits: Limits) -> Self {
        Self {
            state: Arc::new(Mutex::new(State {
                since_ms,
                daemon: random(),
                limits,
                pending: Vec::new(),
                forgotten: DeletedSessions::default(),
                accounts: Vec::new(),
                partial_projects: false,
                unwritten: Vec::new(),
            })),
        }
    }

    /// Registers the owning session while its binding still admits this run. No call is counted.
    pub(crate) fn prepare_summary(
        &self,
        store: &Arc<MemoryStore>,
        binding: &SessionBinding,
    ) -> Option<PendingCall> {
        self.prepare_session(store, scope_of(binding))
    }

    fn prepare_session(
        &self,
        store: &Arc<MemoryStore>,
        scope: SummaryScope,
    ) -> Option<PendingCall> {
        let (project, session) = (&scope.project, &scope.session);
        if session.len() > MAX_ROUTE_SESSION_BYTES
            || project
                .len()
                .saturating_add(scope.harness.len())
                .saturating_add(session.len())
                > SCOPE_BYTES
        {
            return None;
        }
        let mut call = self.prepare(Kind::Summary, || Scope::Session(scope))?;
        call.store = Some(Arc::clone(store));
        Some(call)
    }

    /// Registers a run owned by the given bound project digest, not by its disposable child session.
    pub(crate) fn prepare_project(&self, project: &str, kind: ProjectKind) -> Option<PendingCall> {
        if project.len() > SCOPE_BYTES {
            return None;
        }
        let kind = match kind {
            ProjectKind::Sorting => Kind::Sorting,
            ProjectKind::Review => Kind::Review,
            ProjectKind::Extraction => Kind::Extraction,
        };
        self.prepare(kind, || Scope::Project(project.to_owned()))
    }

    fn prepare(&self, kind: Kind, scope: impl FnOnce() -> Scope) -> Option<PendingCall> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if !state.registration_room(kind) {
            return None;
        }
        let scope = scope();
        if let Scope::Session(of) = &scope
            && (state.forgotten).contains_in(&of.session, std::slice::from_ref(&of.project))
        {
            return None;
        }
        Some(PendingCall {
            identity: state.register(scope, kind, None),
            state: Arc::downgrade(&self.state),
            store: None,
        })
    }

    /// Holds every count back while the store deletes a session, so none is written between that and
    /// [`Deleting::forget`].
    pub(crate) fn deleting(&self) -> Deleting<'_> {
        Deleting(self.state.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Offers the store once more what it has not taken, as the daemon ends. What it refuses now is lost, and the log says so.
    pub(crate) fn write(&self) {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.write();
        if !state.unwritten.is_empty() {
            let lost = state.unwritten.len();
            reportln!("daemon: {lost} counts of summaries are lost: the store did not take them");
        }
    }

    pub(crate) fn status(&self, store: &MemoryStore, binding: &SessionBinding) -> Option<Status> {
        self.read(store, &scope_of(binding))
    }

    fn read(&self, store: &MemoryStore, scope: &SummaryScope) -> Option<Status> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.write();
        let project = (state.accounts.iter())
            .find(|account| account.project == scope.project)
            .map_or_else(Vec::new, |account| {
                shown(account.rows.clone(), account.since_ms)
            });
        let since_ms = state.since_ms;
        let waits = state.unwritten.iter().any(|run| run.scope == *scope);
        drop(state);
        let counts = store.summary_counts(scope).inspect_err(|error| {
            reportln!("daemon: the counts of a session's summaries not read: {error}");
        });
        let session_unread = waits || counts.is_err();
        let session: Vec<_> = (counts.unwrap_or_default().into_iter())
            .flat_map(|count| shown(count.rows, Some(count.since_ms)))
            .collect();
        if session.is_empty() && project.is_empty() && !session_unread {
            return None;
        }
        Some(Status {
            since_ms,
            session,
            session_unread,
            project,
        })
    }
}

/// The accounting while a session is deleted. Where the deletion fails, it is let go as it stood.
pub(crate) struct Deleting<'a>(MutexGuard<'a, State>);

impl Deleting<'_> {
    /// Forgets the session that the store has deleted, in each of `projects`, which its deletion was for: under each
    /// harness, the runs that had not settled yet and those that wait for the store. Project-wide counts remain. So does
    /// another project's session of the same
    /// id. Once the deletions of the id that the list holds were for more than four projects together, no project
    /// registers a new run of it, and what another project has counted or registered by then stays.
    pub(crate) fn forget(mut self, session: &str, projects: &BTreeSet<String>) {
        let state = &mut *self.0;
        let belongs = |of: &SummaryScope| of.session == session && projects.contains(&of.project);
        if session.len() <= MAX_ROUTE_SESSION_BYTES {
            // Nobody asks this list for a deletion by its number.
            state.forgotten.insert(session, 0, projects.clone());
        }
        (state.pending).retain(|run| !matches!(&run.scope, Scope::Session(of) if belongs(of)));
        state.unwritten.retain(|run| !belongs(&run.scope));
    }
}

fn scope_of(binding: &SessionBinding) -> SummaryScope {
    SummaryScope {
        project: binding.kernel_project.digest().to_owned(),
        harness: binding.harness.clone(),
        session: binding.session.clone(),
    }
}

/// One run reservation. Dropping it without an observation does not touch the counted accounts.
pub(crate) struct PendingCall {
    identity: Arc<()>,
    state: Weak<Mutex<State>>,
    /// Where a summary is counted.
    store: Option<Arc<MemoryStore>>,
}

impl PendingCall {
    /// Reserves another attempt within a still-live firing's scope. A delete or account eviction
    /// that retired the firing's registration also prevents subsequent attempts from reusing it.
    /// The attempt counts in the row of `model`, the chain's name for it, where it is a summary's and the store would
    /// write that name whole and unchanged into `history_summarizer.model_failures`; a name that it would redact or cut
    /// stands in no row. The store's redactors read the whole name, so they read it ahead of the lock, and a name past
    /// the bound not at all.
    pub(crate) fn fork(&self, model: &str) -> Option<Self> {
        let written = (model.len() <= FAILED_MODEL_MAX_BYTES).then(|| {
            memory_store::redacted_prefix_within_serialized_bytes(model, FAILED_MODEL_MAX_BYTES)
        });
        let state = self.state.upgrade()?;
        let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
        let identity = Arc::downgrade(&self.identity);
        let parent = state
            .pending
            .iter()
            .find(|run| run.identity.ptr_eq(&identity))?;
        let (scope, kind) = (parent.scope.clone(), parent.kind);
        if !state.registration_room(kind) {
            return None;
        }
        let named = written.filter(|written| kind == Kind::Summary && written == model);
        Some(Self {
            identity: state.register(scope, kind, named),
            state: self.state.clone(),
            store: self.store.clone(),
        })
    }

    /// Offers the store once more what it has not taken, ahead of the summary's own commit.
    pub(crate) fn write(&self) {
        if let Some(state) = self.state.upgrade() {
            let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
            state.write();
        }
    }

    /// Counts the run once it meets the dispatch rule. A proven-unsent terminal drops the
    /// reservation instead. A missing report never makes the run's count zero.
    pub(crate) fn observe(self, usage: Option<TokenUsage>) -> Option<Call> {
        self.observe_at(usage, crate::now_ms())
    }

    fn observe_at(self, usage: Option<TokenUsage>, now_ms: i64) -> Option<Call> {
        let state = self.state.upgrade()?;
        let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
        let identity = Arc::downgrade(&self.identity);
        let pos = state
            .pending
            .iter()
            .position(|run| run.identity.ptr_eq(&identity))?;
        let Registration {
            scope, kind, model, ..
        } = state.pending.swap_remove(pos);
        let counted = match scope {
            Scope::Project(project) => state
                .observed(project, kind, usage, now_ms)
                .map(Counted::Project),
            Scope::Session(scope) => {
                let store = self.store?;
                let run = |change| Summary {
                    store: Arc::clone(&store),
                    scope: scope.clone(),
                    model: model.clone(),
                    now_ms,
                    change,
                };
                state.unwritten.push(run(Change::Run(usage)));
                Some(Counted::Session(Box::new(run(Change::Refusal))))
            }
        };
        state.write();
        Some(Call {
            counted: counted?,
            state: self.state,
            kind,
        })
    }
}

/// A reservation following its acknowledged host run, including through its existing cleanup.
pub(crate) struct AttachedCall {
    pending: Option<PendingCall>,
    receipt: UsageReceipt,
}

/// Attaches only when there is room to observe the run. An absent receipt is not a call count.
pub(crate) fn attach(
    pending: Option<PendingCall>,
    claim: impl FnOnce() -> Option<UsageReceipt>,
) -> Option<AttachedCall> {
    let pending = pending?;
    Some(AttachedCall {
        pending: Some(pending),
        receipt: claim()?,
    })
}

impl AttachedCall {
    /// Takes the settled run's validation credit, if the host has committed a terminal.
    pub(crate) fn settle(&mut self) -> Option<Call> {
        let observed = self.receipt.observation()?;
        let pending = self.pending.take()?;
        match observed {
            RunObservation::Unsent => None,
            RunObservation::Observed(usage) => pending.observe(usage),
        }
    }
}

impl Drop for AttachedCall {
    fn drop(&mut self) {
        let _ = self.settle();
    }
}

/// The count that holds a run.
enum Counted {
    Project(Weak<()>),
    /// The refusal of the run, for its count.
    Session(Box<Summary>),
}

/// The answer validator can count a whole refused answer only against its original account.
pub(crate) struct Call {
    counted: Counted,
    state: Weak<Mutex<State>>,
    kind: Kind,
}

impl std::fmt::Debug for Call {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Call").field("kind", &self.kind).finish()
    }
}

impl Call {
    pub(crate) fn refuse(self) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
        match self.counted {
            Counted::Project(identity) => {
                let held = |account: &&mut Account| {
                    Arc::as_ptr(&account.identity) == Weak::as_ptr(&identity)
                };
                if let Some(account) = state.accounts.iter_mut().find(held) {
                    row_of(&mut account.rows, self.kind, None).refused += 1;
                }
            }
            // Behind the run itself, where that still waits for the store.
            Counted::Session(refusal) => {
                state.unwritten.push(*refusal);
                state.write();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::*;

    fn tally(input: u64) -> TokenUsage {
        TokenUsage::from_wire(
            &json!({"input": input, "output": 2, "cache_read": 0, "cache_write": 0}),
        )
        .unwrap()
    }

    fn of(project: &str, harness: &str, session: &str) -> SummaryScope {
        SummaryScope {
            project: project.into(),
            harness: harness.into(),
            session: session.into(),
        }
    }

    /// A daemon's accounting beside the store that it counts in.
    struct Rig {
        usage: ModelUsage,
        store: Arc<MemoryStore>,
        dir: tempfile::TempDir,
    }

    fn rig(limits: Limits) -> Rig {
        let dir = tempfile::tempdir().unwrap();
        Rig {
            usage: ModelUsage::new(1, limits),
            store: Arc::new(MemoryStore::open_for_test(dir.path(), "usage")),
            dir,
        }
    }

    impl Rig {
        fn summary(&self, project: &str, harness: &str, session: &str) -> Option<PendingCall> {
            self.usage
                .prepare_session(&self.store, of(project, harness, session))
        }

        /// The rows that a status of the session shows, `null` for none.
        fn rows(&self, project: &str, harness: &str, session: &str) -> Value {
            let status = self.usage.read(&self.store, &of(project, harness, session));
            json!(status)["session"].clone()
        }

        fn project(&self, project: &str) -> Value {
            json!(self.usage.read(&self.store, &of(project, "pi", "none")))
        }

        /// As the daemon deletes a session: the store's own deletion, and then what this process holds.
        fn delete(&self, session: &str, projects: &[&str]) {
            let projects = projects.iter().map(|&project| project.to_owned());
            let (queues, projects): (Vec<_>, BTreeSet<_>) =
                (projects.clone().collect(), projects.collect());
            let asked = memory_store::memory_capture::AskedLineage {
                is_proven: true,
                is_marked: true,
            };
            let counting = self.usage.deleting();
            let store = &self.store;
            let deleted =
                store.delete_session_of(session, "/notes", &queues, asked, projects.clone(), 5);
            assert!(deleted.unwrap().is_some());
            counting.forget(session, &projects);
        }
    }

    fn row(model: &str, since_ms: i64, calls: u64, refused: u64, input: u64) -> Value {
        json!({ "kind": "summary", "model": model, "calls": calls, "unreported": 0, "refused": refused,
            "since_ms": since_ms, "input": input, "output": 2 * calls, "cache_read": 0, "cache_write": 0 })
    }

    #[test]
    fn unobserved_runs_do_not_displace_a_visible_account() {
        let rig = rig(Limits {
            projects: 1,
            pending: 3,
        });
        let sorting = |project: &str| rig.usage.prepare_project(project, ProjectKind::Sorting);
        let first = sorting("a").unwrap();
        let first = first.observe_at(Some(tally(7)), 2).unwrap();
        let original = rig.project("a");
        assert_eq!(
            original,
            json!({
                "since_ms": 1,
                "project": [{ "kind": "sorting", "calls": 1, "unreported": 0, "refused": 0,
                    "input": 7, "output": 2, "cache_read": 0, "cache_write": 0 }]
            })
        );
        drop(sorting("b").unwrap());
        assert_eq!(rig.project("a"), original);
        assert!(rig.project("b").is_null());

        let late = sorting("a").unwrap();
        let replaces = sorting("b").unwrap();
        assert!(replaces.observe_at(None, 4).is_some());
        first.refuse();
        assert!(late.observe_at(Some(tally(5)), 5).is_none());
        assert!(rig.project("a").is_null());
        assert_eq!(
            rig.project("b"),
            json!({
                "since_ms": 1,
                "project": [{ "kind": "sorting", "calls": 1, "unreported": 1, "refused": 0, "since_ms": 4 }]
            })
        );
    }

    /// Each of 300 sessions keeps its count, and the daemon that starts next shows it and goes on from it. Fails for the
    /// build of 2 January 2027, which kept 256 sessions in its own memory.
    #[test]
    fn a_session_keeps_its_count_behind_300_others_and_a_new_daemon() {
        let mut rig = rig(LIMITS);
        for at in 0..300 {
            let firing = rig.summary("root", "pi", &format!("s{at}")).unwrap();
            let run = firing.fork("a/model").unwrap();
            assert!(run.observe_at(Some(tally(1000 + at)), 5).is_some());
        }
        rig.usage = ModelUsage::new(7, LIMITS);
        for at in 0..300 {
            let counted = rig.rows("root", "pi", &format!("s{at}"));
            assert_eq!(counted, json!([row("a/model", 5, 1, 0, 1000 + at)]));
        }
    }

    /// Each daemon begins a count of its own and leaves those of before as they stand, however many, so what it counts is
    /// told from what a store lacks that was put back from an older copy. That two daemons started in one millisecond makes
    /// one count of neither. Fails for one count that grows from daemon to daemon, and for a bound behind which one does.
    #[test]
    fn each_daemon_begins_a_count_of_its_own() {
        let mut rig = rig(LIMITS);
        let mut rows = Vec::new();
        for at in 1..=70 {
            rig.usage = ModelUsage::new(1, LIMITS);
            for input in [1000, 1] {
                let run = (rig.summary("root", "pi", "s").unwrap().fork("a/model")).unwrap();
                let run = run.observe_at(Some(tally(input)), 100 * at).unwrap();
                if input == 1 {
                    run.refuse();
                }
            }
            rows.push(row("a/model", 100 * at, 2, 1, 1001));
        }
        assert_eq!(rig.rows("root", "pi", "s"), json!(rows));
    }

    /// A store that is put back from the copy of a stopped daemon's holds that daemon's count as it ended, and what is
    /// counted next has a beginning that no count had, the one that the copy lacks included: an entry of Pi's for that one
    /// stands for nothing of it. Fails for one count that grows from daemon to daemon, which then holds 1,010 tokens where
    /// Pi's file has entries for 1,500.
    #[test]
    fn a_store_that_is_put_back_counts_what_comes_next_from_nothing() {
        let mut rig = rig(LIMITS);
        let copy = tempfile::tempdir().unwrap();
        let copied = |from: &tempfile::TempDir, to: &tempfile::TempDir| {
            for file in std::fs::read_dir(from.path()).unwrap() {
                let file = file.unwrap();
                std::fs::copy(file.path(), to.path().join(file.file_name())).unwrap();
            }
        };
        let count = |rig: &Rig, input, now_ms| {
            let run = (rig.summary("root", "pi", "s").unwrap().fork("a/model")).unwrap();
            assert!(run.observe_at(Some(tally(input)), now_ms).is_some());
            rig.rows("root", "pi", "s")
        };
        let first = row("a/model", 100, 1, 0, 1000);
        assert_eq!(count(&rig, 1000, 100), json!([first]));
        for (start, input) in [(2, 500), (3, 10)] {
            let (from, to) = if start == 2 {
                (&rig.dir, &copy)
            } else {
                (&copy, &rig.dir)
            };
            // The daemon has stopped.
            rig.usage = ModelUsage::new(start, LIMITS);
            rig.store = Arc::new(MemoryStore::open_for_test(
                tempfile::tempdir().unwrap().path(),
                "usage",
            ));
            copied(from, to);
            rig.store = Arc::new(MemoryStore::open_for_test(rig.dir.path(), "usage"));
            let next = row("a/model", 100 * start, 1, 0, input);
            assert_eq!(count(&rig, input, 100 * start), json!([first, next]));
        }
    }

    /// Two projects, and a second harness, that count one session id in one millisecond each have a count of their own,
    /// and no two begin alike: by the beginning Pi's plugin tells whose entries a file holds. Nor does one that begins
    /// behind them by a clock that was set back; that one begins within a second of the latest, at a time that chance gives,
    /// so two that no store holds together differ as well. Fails for the build of 2 January 2027, whose rows had the one
    /// start of the daemon, and for a beginning that the latest one alone decides.
    #[test]
    fn no_two_counts_of_one_session_id_begin_alike() {
        let rig = rig(LIMITS);
        let began = |project: &str, harness: &str, now_ms| {
            let run = rig.summary(project, harness, "s").unwrap();
            let run = run.fork("a/model").unwrap();
            assert!(run.observe_at(Some(tally(7)), now_ms).is_some());
            let counted = rig.rows(project, harness, "s");
            let began = counted[0]["since_ms"].as_i64().unwrap();
            assert_eq!(
                counted,
                json!([row("a/model", began, 1, 0, 7)]),
                "{project} {harness}"
            );
            began
        };
        assert_eq!(began("a", "pi", 50), 50);
        let mut latest = 50;
        let mut steps = BTreeSet::new();
        for at in 0..20 {
            let (project, harness) = (format!("b{at}"), ["pi", "opencode"][at % 2]);
            let next = began(&project, harness, [50, 20][at % 2]);
            assert!((latest + 1..=latest + 1_000).contains(&next), "{next}");
            steps.insert(next - latest);
            latest = next;
        }
        assert!(steps.len() > 1, "{steps:?}");
        assert_eq!(began("c", "pi", 90_000), 90_000);
    }

    /// What the store does not take when a run is counted it gets later, once and in order: at a status, with the next
    /// run's count, and where the daemon ends. The time is that of the run, and a refusal of the answer goes with it, where
    /// the run waits still and where it was counted by then. A deletion that comes first leaves nothing to write.
    #[test]
    fn a_count_that_the_store_refuses_is_written_when_it_takes_one_again() {
        let rig = rig(LIMITS);
        let count = |session: &str, input, now_ms| {
            let run = rig.summary("root", "pi", session).unwrap();
            let run = run.fork("a/model").unwrap();
            run.observe_at(Some(tally(input)), now_ms).unwrap()
        };
        let sql = |sql: &str| rig.store.execute_tag_sql_for_test(sql).unwrap();
        let takes = |takes: bool| {
            for change in ["INSERT", "UPDATE"] {
                sql(&if takes {
                    format!("DROP TRIGGER refuses_{change}")
                } else {
                    format!(
                        "CREATE TRIGGER refuses_{change} BEFORE {change} ON cache_state
                        BEGIN SELECT RAISE(ABORT, 'full'); END"
                    )
                });
            }
        };
        takes(false);
        count("a", 7, 5).refuse();
        let late = count("a", 11, 6);
        count("deleted", 1, 6).refuse();
        let told = json!(rig.usage.read(&rig.store, &of("root", "pi", "a")));
        assert_eq!(told, json!({ "since_ms": 1, "session_unread": true }));
        takes(true);
        rig.delete("deleted", &["root"]);
        for _ in 0..2 {
            let counted = rig.rows("root", "pi", "a");
            assert_eq!(counted, json!([row("a/model", 5, 2, 1, 18)]));
        }
        takes(false);
        late.refuse();
        let told = json!(rig.usage.read(&rig.store, &of("root", "pi", "a")));
        assert_eq!(
            told,
            json!({ "since_ms": 1, "session": [row("a/model", 5, 2, 1, 18)], "session_unread": true })
        );
        count("b", 3, 8);
        takes(true);
        count("b", 4, 9);
        assert!(rig.rows("root", "pi", "deleted").is_null());
        assert_eq!(
            rig.rows("root", "pi", "a"),
            json!([row("a/model", 5, 2, 2, 18)])
        );
        assert_eq!(
            rig.rows("root", "pi", "b"),
            json!([row("a/model", 8, 2, 0, 7)])
        );
        for is_a_projects in [false, true] {
            takes(false);
            count("c", 5, 10);
            takes(true);
            if is_a_projects {
                let sorting = rig.usage.prepare_project("root", ProjectKind::Sorting);
                sorting.unwrap().observe_at(None, 11).unwrap();
            } else {
                rig.usage.write();
            }
            let counted = rig.store.summary_counts::<Row>(&of("root", "pi", "c"));
            let calls = counted.unwrap()[0].rows[0].calls;
            assert_eq!(calls, 1 + u64::from(is_a_projects));
        }
    }

    /// The count of one session that the store refuses each time holds up no other's: each of those is in the store as
    /// its run has settled. Fails for a daemon that writes what waits in order up to the first refusal.
    #[test]
    fn a_count_that_is_refused_each_time_holds_up_no_other_session() {
        let rig = rig(LIMITS);
        let refuses =
            "CREATE TRIGGER refuses BEFORE INSERT ON cache_state WHEN instr(NEW.session_id, 'bad')
            BEGIN SELECT RAISE(ABORT, 'not this one'); END";
        rig.store.execute_tag_sql_for_test(refuses).unwrap();
        for (session, now_ms) in [("bad", 5), ("good", 6), ("bad", 7), ("good", 8)] {
            let run = rig.summary("root", "pi", session).unwrap();
            run.observe_at(Some(tally(7)), now_ms).unwrap();
        }
        let counted = |session| {
            let scope = of("root", "pi", session);
            let counts = rig.store.summary_counts::<Row>(&scope).unwrap();
            counts.first().map(|count| count.rows[0].calls)
        };
        assert_eq!([counted("bad"), counted("good")], [None, Some(2)]);
        let allows = "DROP TRIGGER refuses";
        rig.store.execute_tag_sql_for_test(allows).unwrap();
        rig.usage.write();
        assert_eq!([counted("bad"), counted("good")], [Some(2); 2]);
    }

    /// While another connection holds the store's lock, the first count waits for it for five seconds and each other for a
    /// moment alone, and one whose turn comes when the lock is free again is written. Fails for a daemon that waits as long
    /// for the second, which then has it behind four seconds, and for one that offers no other behind the first.
    #[test]
    fn a_locked_store_makes_one_count_wait_and_still_gets_the_others() {
        let rig = rig(LIMITS);
        let sql = |sql: &str| rig.store.execute_tag_sql_for_test(sql).unwrap();
        sql(
            "CREATE TRIGGER refuses BEFORE INSERT ON cache_state BEGIN SELECT RAISE(ABORT, 'full'); END",
        );
        let sessions: Vec<_> = (0..100).map(|at| format!("s{at}")).collect();
        for session in &sessions {
            let run = rig.summary("root", "pi", session).unwrap();
            run.observe_at(None, 5).unwrap();
        }
        sql("DROP TRIGGER refuses");
        let file = rig.store.with_conn_for_test(|conn| {
            let file = "SELECT file FROM pragma_database_list WHERE name = 'main'";
            conn.query_row(file, [], |row| row.get::<_, String>(0))
        });
        let other = rusqlite::Connection::open(file.unwrap()).unwrap();
        other.execute_batch("BEGIN IMMEDIATE").unwrap();
        let holds = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(9));
            other.execute_batch("ROLLBACK").unwrap();
        });
        rig.usage.write();
        let is_written = |session: &String| {
            let counts = rig.store.summary_counts::<Row>(&of("root", "pi", session));
            !counts.unwrap().is_empty()
        };
        let written = [&sessions[0], &sessions[1], &sessions[99]].map(is_written);
        assert_eq!(written, [false, false, true]);
        holds.join().unwrap();
        rig.usage.write();
        assert!(sessions.iter().all(is_written));
    }

    /// Counts that cannot be read are told as that, and not as none, whether they are cut short, hold a word where a number
    /// belongs or are no text. The next run begins anew in their place, and no other count of the session id waits behind
    /// them.
    #[test]
    fn counts_that_cannot_be_read_are_told_and_begun_anew() {
        for damage in [
            r#"'{"latest_ms":5,'"#,
            r#"'{"latest_ms":"unknown","counts":[]}'"#,
            "x'ff00'",
        ] {
            let rig = rig(LIMITS);
            let count = |project: &str, now_ms| {
                let run = rig.summary(project, "pi", "s").unwrap();
                let run = run.fork("a/model").unwrap();
                run.observe_at(Some(tally(7)), now_ms).unwrap();
            };
            count("root", 5);
            let sql =
                format!("UPDATE cache_state SET meta = {damage} WHERE meta LIKE '%latest_ms%'");
            rig.store.execute_tag_sql_for_test(&sql).unwrap();
            let scope = of("root", "pi", "s");
            let told = json!(rig.usage.read(&rig.store, &scope));
            let unread = json!({ "since_ms": 1, "session_unread": true });
            assert_eq!(told, unread, "{damage}");
            count("other", 6);
            let other = rig.rows("other", "pi", "s");
            assert_eq!(other, json!([row("a/model", 6, 1, 0, 7)]), "{damage}");
            count("root", 9);
            let told = json!(rig.usage.read(&rig.store, &scope));
            let anew = json!({ "since_ms": 1, "session": [row("a/model", 9, 1, 0, 7)] });
            assert_eq!(told, anew, "{damage}");
        }
    }

    #[test]
    fn deletion_clears_the_session_under_each_harness_and_project_of_it_and_no_project_counts() {
        let rig = rig(LIMITS);
        let summary = |project, harness| rig.summary(project, harness, "s").unwrap();
        let original = summary("linked", "pi").observe(None).unwrap();
        assert!(summary("named", "pi").observe(None).is_some());
        let other_harness = summary("linked", "opencode");
        let elsewhere = summary("other", "pi");
        let firing_scope = summary("named", "pi");
        let pending = firing_scope.fork("a-model").unwrap();
        let review = rig.usage.prepare_project("named", ProjectKind::Review);
        assert!(review.unwrap().observe(None).is_some());
        rig.delete("s", &["linked", "named"]);
        assert!(elsewhere.observe(None).is_some());
        assert!(rig.summary("other", "pi", "s").is_some());
        assert_eq!(rig.rows("other", "pi", "s")[0]["calls"], 1);
        assert!(pending.observe(Some(tally(12))).is_none());
        assert!(other_harness.observe(Some(tally(12))).is_none());
        assert!(firing_scope.fork("a-model").is_none());
        original.refuse();
        for project in ["linked", "named"] {
            assert!(rig.summary(project, "pi", "s").is_none());
            for harness in ["pi", "opencode"] {
                assert!(rig.rows(project, harness, "s").is_null());
                let scope = of(project, harness, "s");
                let held = rig.store.summary_counts::<Row>(&scope).unwrap();
                assert!(held.is_empty(), "{project} {harness}");
            }
        }
        assert_eq!(
            rig.project("named")["project"],
            json!([{ "kind": "review", "calls": 1, "unreported": 1, "refused": 0 }])
        );
        let new = rig.summary("linked", "pi", "new").unwrap();
        assert!(new.observe_at(None, 7).is_some());
        assert_eq!(
            rig.rows("linked", "pi", "new"),
            json!([
                { "kind": "summary", "calls": 1, "unreported": 1, "refused": 0, "since_ms": 7 }
            ])
        );
    }

    /// Whether any file of the store's directory holds `word`: the database and its journals.
    fn holds(rig: &Rig, word: &str) -> bool {
        let files = std::fs::read_dir(rig.dir.path()).unwrap();
        let bytes = files.map(|file| std::fs::read(file.unwrap().path()).unwrap());
        (bytes.flatten().collect::<Vec<u8>>().windows(word.len())).any(|at| at == word.as_bytes())
    }

    /// A session's summaries stand in one row a model: the chain's first, whose answer was refused, its second, whose
    /// answer was refused behind the counts of 62 later models, and those 62. Two more models share the row without a name
    /// with a name that the store would redact and one that it would cut, each call once, and a later call of the first
    /// model still counts in its own row. Fails for one row a session, for a refusal that lands in another model's row, for
    /// a 65th named row, for a row or a file of the store that holds a word of the name that looks like a secret, and for
    /// rows of one count that begin apart.
    /// A named attempt of another kind than a summary counts and is refused in its own kind's row, which names no model.
    #[test]
    fn a_session_has_a_summary_row_for_each_of_its_first_64_models_and_one_for_the_rest() {
        let rig = rig(LIMITS);
        let firing = rig.summary("root", "pi", "s").unwrap();
        let count = |model: &str, input| {
            let attempt = firing.fork(model).unwrap();
            attempt.observe_at(Some(tally(input)), 3).unwrap()
        };
        count("a/first", 7).refuse();
        let second = count("b/second", 11);
        // Ahead of the 64th model, so that no room among the named is what keeps them out.
        count("custom/m/password=hunter-two", 100);
        count(
            &format!("overlong/{}", "m".repeat(FAILED_MODEL_MAX_BYTES)),
            1000,
        );
        let later: Vec<_> = (3..=64).map(|at| format!("later/{at}")).collect();
        for model in &later {
            count(model, 1);
        }
        count("i/65th", 50);
        count("j/66th", 60).refuse();
        second.refuse();
        count("a/first", 30);
        let mut rest = row("", 3, 4, 1, 1210);
        rest.as_object_mut().unwrap().remove("model");
        let mut rows = vec![row("a/first", 3, 2, 1, 37), row("b/second", 3, 1, 1, 11)];
        rows.extend(later.iter().map(|model| row(model, 3, 1, 0, 1)));
        rows.push(rest);
        assert_eq!(rig.rows("root", "pi", "s"), json!(rows));
        assert!(holds(&rig, "a/first") && holds(&rig, "later/64"));
        for word in ["hunter", "custom/m", "overlong", "mmmmmmmm"] {
            assert!(!holds(&rig, word), "{word}");
        }

        let sorting = rig.usage.prepare_project("root", ProjectKind::Sorting);
        let attempt = sorting.unwrap().fork("a/first").unwrap();
        attempt.observe(None).unwrap().refuse();
        assert_eq!(
            rig.project("root"),
            json!({ "since_ms": 1, "project": [{ "kind": "sorting", "calls": 1, "unreported": 1, "refused": 1 }] })
        );
    }

    #[test]
    fn a_poisoned_usage_lock_still_reserves_and_counts_a_call() {
        let rig = rig(LIMITS);
        let held = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _guard = rig.usage.state.lock().unwrap();
            panic!("poison the usage mutex");
        }));
        assert!(held.is_err() && rig.usage.state.is_poisoned());
        let run = rig.summary("root", "pi", "s").unwrap();
        run.observe_at(None, 3).unwrap();
        assert_eq!(
            rig.rows("root", "pi", "s"),
            json!([{ "kind": "summary", "calls": 1, "unreported": 1, "refused": 0, "since_ms": 3 }])
        );
    }

    /// A project's run that finds no slot is not counted. A summary needs none: each of 200 sessions that fold at the same
    /// time has its own run's tokens counted. Fails for the build of 2 January 2027, where the 65th had no place.
    #[test]
    fn a_projects_slots_are_bounded_and_each_summary_has_room() {
        let rig = rig(Limits {
            projects: 1,
            pending: 1,
        });
        let pending = rig.usage.prepare_project("root", ProjectKind::Sorting);
        assert!(pending.is_some());
        let sorting = || rig.usage.prepare_project("root", ProjectKind::Sorting);
        assert!(sorting().is_none());
        let live: Vec<_> = (0..200)
            .map(|at| {
                let firing = rig.summary("root", "pi", &format!("s{at}")).unwrap();
                let run = firing.fork("a/model").unwrap();
                (firing, run)
            })
            .collect();
        assert!(sorting().is_none());
        drop(pending);
        assert!(sorting().is_some());
        for (at, (_firing, run)) in (1000..).zip(live) {
            assert!(run.observe_at(Some(tally(at)), 5).is_some(), "{at}");
        }
        for at in 0..200 {
            let counted = rig.rows("root", "pi", &format!("s{at}"));
            assert_eq!(counted, json!([row("a/model", 5, 1, 0, 1000 + at)]));
        }
    }

    /// Behind deletions for more than four projects no project registers a run of the id, until 4,096 other sessions have
    /// been deleted. What a further project had registered by then still counts. The wire document names both numbers, so
    /// they are written out here. Fails for a list that forgets the id's oldest project instead, and for one that drops
    /// the accounts of a project that no deletion was for.
    #[test]
    fn a_session_deleted_for_five_projects_registers_no_run_until_4096_others_are_deleted() {
        let rig = rig(LIMITS);
        let ahead = rig.summary("sixth", "pi", "s").unwrap();
        rig.delete("s", &["first", "second", "third", "fourth", "fifth"]);
        assert!(rig.summary("sixth", "pi", "s").is_none());
        assert!(ahead.observe(None).is_some());
        assert!(rig.rows("sixth", "pi", "s").is_array());
        for other in 1..=4096 {
            assert!(rig.summary("sixth", "pi", "s").is_none());
            let deleting = rig.usage.deleting();
            deleting.forget(&format!("other-{other}"), &["first".to_owned()].into());
        }
        assert!(rig.summary("sixth", "pi", "s").is_some());
    }

    /// Both for the accounts of this process and for a count in the store, which a later daemon goes on with.
    #[test]
    fn a_whole_refusal_counts_once_and_overflow_never_becomes_a_smaller_total() {
        let rig = rig(LIMITS);
        for input in [Some(MAX_TOKEN_COUNT), Some(1), None, Some(5)] {
            let sorting = rig.usage.prepare_project("root", ProjectKind::Sorting);
            for run in [sorting, rig.summary("root", "pi", "s")] {
                let call = run
                    .unwrap()
                    .observe_at(input.map(tally), 3)
                    .expect("a counted call");
                if input.is_none() {
                    call.refuse();
                }
            }
        }
        assert_eq!(
            json!(rig.usage.read(&rig.store, &of("root", "pi", "s"))),
            json!({
                "since_ms": 1,
                "session": [{ "kind": "summary", "calls": 4, "unreported": 1, "refused": 1, "since_ms": 3 }],
                "project": [{ "kind": "sorting", "calls": 4, "unreported": 1, "refused": 1 }]
            })
        );
        assert!(rig.project("other").is_null());
    }
}
