//! Bounded, process-local accounting for daemon-owned model runs, and for the extraction calls that a harness runs
//! under the daemon's lease and reports with its submit.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use host_runtime::model_execution::config::MAX_ROUTE_SESSION_BYTES;
use host_runtime::model_execution::usage::{
    MAX_TOKEN_COUNT, RunObservation, TokenUsage, UsageReceipt,
};
use serde::Serialize;

use crate::SessionBinding;
use crate::memory_capture::{DELETED_SESSIONS_BYTES_BOUND, DeletedSessions};

const LIMITS: Limits = Limits {
    sessions: 256,
    projects: 64,
    pending: 128,
};
const SCOPE_BYTES: usize = 512;
/// Bounded keys, rows, pending registrations, and recent deletions. No request text is retained.
pub(crate) const RETAINED_BYTES_BOUND: u64 = 2048
    * (LIMITS.sessions + LIMITS.projects + LIMITS.pending) as u64
    + DELETED_SESSIONS_BYTES_BOUND;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Summary,
    Sorting,
    Review,
    Extraction,
}

impl Kind {
    const ALL: [Self; 4] = [Self::Summary, Self::Sorting, Self::Review, Self::Extraction];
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
    Session {
        project: String,
        harness: String,
        session: String,
    },
    Project(String),
}

impl Scope {
    fn matches_session(&self, project: &str, harness: &str, session: &str) -> bool {
        matches!(self, Self::Session { project: p, harness: h, session: s }
            if p == project && h == harness && s == session)
    }

    fn is_session(&self) -> bool {
        matches!(self, Self::Session { .. })
    }
}

#[derive(Clone, Copy, Default)]
enum Totals {
    #[default]
    Empty,
    Reported(TokenUsage),
    Overflow,
}

#[derive(Clone, Copy, Default)]
struct Counts {
    calls: u64,
    unreported: u64,
    refused: u64,
    totals: Totals,
}

impl Counts {
    fn observe(&mut self, usage: Option<TokenUsage>) -> bool {
        if self.calls == MAX_TOKEN_COUNT {
            return false;
        }
        self.calls += 1;
        if let Some(usage) = usage {
            self.totals = match self.totals {
                Totals::Empty => Totals::Reported(usage),
                Totals::Reported(total) => total
                    .checked_add(usage)
                    .map_or(Totals::Overflow, Totals::Reported),
                Totals::Overflow => Totals::Overflow,
            };
        } else {
            self.unreported += 1;
        }
        true
    }
}

#[derive(Serialize)]
struct Row {
    kind: Kind,
    calls: u64,
    unreported: u64,
    refused: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    since_ms: Option<i64>,
    #[serde(flatten)]
    tokens: Option<TokenUsage>,
}

/// Snapshot of observed accounts for one bound route.
#[derive(Serialize)]
pub(crate) struct Status {
    since_ms: i64,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    session: Vec<Row>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    project: Vec<Row>,
}

struct Account {
    scope: Scope,
    identity: Arc<()>,
    since_ms: Option<i64>,
    counts: [Counts; Kind::ALL.len()],
}

impl Account {
    fn rows(&self) -> Vec<Row> {
        Kind::ALL
            .into_iter()
            .zip(self.counts)
            .filter(|(_, counts)| counts.calls != 0)
            .map(|(kind, counts)| Row {
                kind,
                calls: counts.calls,
                unreported: counts.unreported,
                refused: counts.refused,
                since_ms: self.since_ms,
                tokens: match counts.totals {
                    Totals::Reported(tally) => Some(tally),
                    Totals::Empty | Totals::Overflow => None,
                },
            })
            .collect()
    }
}

struct Registration {
    scope: Scope,
    kind: Kind,
    identity: Weak<()>,
}

struct Limits {
    sessions: usize,
    projects: usize,
    pending: usize,
}

struct State {
    limits: Limits,
    pending: Vec<Registration>,
    /// The newest deletions, shared by registration and forgetting without the capture writer's gate.
    forgotten: DeletedSessions,
    /// Oldest observed account first. A status read or an unsent run does not touch it.
    accounts: Vec<Account>,
    partial_sessions: bool,
    partial_projects: bool,
}

impl State {
    fn registration_room(&mut self) -> bool {
        self.pending.retain(|run| run.identity.strong_count() != 0);
        self.pending.len() < self.limits.pending
    }

    fn register(&mut self, scope: Scope, kind: Kind) -> Arc<()> {
        let identity = Arc::new(());
        self.pending.push(Registration {
            scope,
            kind,
            identity: Arc::downgrade(&identity),
        });
        identity
    }

    fn observed(
        &mut self,
        scope: Scope,
        kind: Kind,
        usage: Option<TokenUsage>,
        now_ms: i64,
    ) -> Option<Weak<()>> {
        let mut account =
            if let Some(pos) = self.accounts.iter().position(|kept| kept.scope == scope) {
                self.accounts.remove(pos)
            } else {
                let session = scope.is_session();
                let capacity = if session {
                    self.limits.sessions
                } else {
                    self.limits.projects
                };
                if capacity == 0 {
                    return None;
                }
                let same_class = |account: &Account| account.scope.is_session() == session;
                if self
                    .accounts
                    .iter()
                    .filter(|account| same_class(account))
                    .count()
                    == capacity
                {
                    let pos = self.accounts.iter().position(same_class)?;
                    let evicted = self.accounts.remove(pos);
                    self.pending.retain(|run| run.scope != evicted.scope);
                    if session {
                        self.partial_sessions = true;
                    } else {
                        self.partial_projects = true;
                    }
                }
                let partial = if session {
                    self.partial_sessions
                } else {
                    self.partial_projects
                };
                Account {
                    scope,
                    identity: Arc::new(()),
                    since_ms: partial.then_some(now_ms),
                    counts: [Counts::default(); Kind::ALL.len()],
                }
            };
        let counted = account.counts[kind as usize].observe(usage);
        let identity = counted.then(|| Arc::downgrade(&account.identity));
        self.accounts.push(account);
        identity
    }
}

pub(crate) struct ModelUsage {
    since_ms: i64,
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
            since_ms,
            state: Arc::new(Mutex::new(State {
                limits,
                pending: Vec::new(),
                forgotten: DeletedSessions::default(),
                accounts: Vec::new(),
                partial_sessions: false,
                partial_projects: false,
            })),
        }
    }

    /// Registers the owning session while its binding still admits this run. No call is counted.
    pub(crate) fn prepare_summary(&self, binding: &SessionBinding) -> Option<PendingCall> {
        self.prepare_session(
            binding.kernel_project.digest(),
            &binding.harness,
            &binding.session,
        )
    }

    fn prepare_session(&self, project: &str, harness: &str, session: &str) -> Option<PendingCall> {
        if session.len() > MAX_ROUTE_SESSION_BYTES
            || project
                .len()
                .saturating_add(harness.len())
                .saturating_add(session.len())
                > SCOPE_BYTES
        {
            return None;
        }
        self.prepare(Kind::Summary, || Scope::Session {
            project: project.to_owned(),
            harness: harness.to_owned(),
            session: session.to_owned(),
        })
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
        if !state.registration_room() {
            return None;
        }
        let scope = scope();
        if let Scope::Session {
            project, session, ..
        } = &scope
            && (state.forgotten).contains_in(session, std::slice::from_ref(project))
        {
            return None;
        }
        Some(PendingCall {
            identity: state.register(scope, kind),
            state: Arc::downgrade(&self.state),
        })
    }

    /// Forgets a successfully deleted session in each of `projects`, which its deletion was for: under each harness, and
    /// with the runs that had not settled yet. Project-wide sorting and review counts remain, and so does another
    /// project's session of the same id. Once the deletions of the id that the list holds were for more than four projects
    /// together, no project registers a new run of it, and what another project has counted or registered by then stays.
    pub(crate) fn forget_session(&self, session: &str, projects: &BTreeSet<String>) {
        let belongs = |scope: &Scope| {
            matches!(scope, Scope::Session { project, session: kept, .. }
                if kept == session && projects.contains(project))
        };
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if session.len() <= MAX_ROUTE_SESSION_BYTES {
            // Nobody asks this list for a deletion by its number.
            state.forgotten.insert(session, 0, projects.clone());
        }
        state.pending.retain(|run| !belongs(&run.scope));
        let before = state.accounts.len();
        state.accounts.retain(|account| !belongs(&account.scope));
        state.partial_sessions |= state.accounts.len() != before;
    }

    pub(crate) fn status(&self, binding: &SessionBinding) -> Option<Status> {
        self.read(
            binding.kernel_project.digest(),
            &binding.harness,
            &binding.session,
        )
    }

    fn read(&self, project: &str, harness: &str, session: &str) -> Option<Status> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let session = state
            .accounts
            .iter()
            .find(|entry| entry.scope.matches_session(project, harness, session))
            .map_or_else(Vec::new, Account::rows);
        let project = state
            .accounts
            .iter()
            .find(|entry| matches!(&entry.scope, Scope::Project(digest) if digest == project))
            .map_or_else(Vec::new, Account::rows);
        if session.is_empty() && project.is_empty() {
            return None;
        }
        Some(Status {
            since_ms: self.since_ms,
            session,
            project,
        })
    }
}

/// One run reservation. Dropping it without an observation does not touch the counted accounts.
pub(crate) struct PendingCall {
    identity: Arc<()>,
    state: Weak<Mutex<State>>,
}

impl PendingCall {
    /// Reserves another attempt within a still-live firing's scope. A delete or account eviction
    /// that retired the firing's registration also prevents subsequent attempts from reusing it.
    pub(crate) fn fork(&self) -> Option<Self> {
        let state = self.state.upgrade()?;
        let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
        if !state.registration_room() {
            return None;
        }
        let identity = Arc::downgrade(&self.identity);
        let parent = state
            .pending
            .iter()
            .find(|run| run.identity.ptr_eq(&identity))?;
        let (scope, kind) = (parent.scope.clone(), parent.kind);
        Some(Self {
            identity: state.register(scope, kind),
            state: self.state.clone(),
        })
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
        let run = state.pending.swap_remove(pos);
        let account = state.observed(run.scope, run.kind, usage, now_ms)?;
        Some(Call {
            account,
            state: self.state,
            kind: run.kind,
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

/// The answer validator can count a whole refused answer only against its original account.
#[derive(Debug)]
pub(crate) struct Call {
    account: Weak<()>,
    state: Weak<Mutex<State>>,
    kind: Kind,
}

impl Call {
    pub(crate) fn refuse(self) {
        let (Some(account), Some(state)) = (self.account.upgrade(), self.state.upgrade()) else {
            return;
        };
        let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(entry) = state
            .accounts
            .iter_mut()
            .find(|entry| Arc::ptr_eq(&entry.identity, &account))
        {
            entry.counts[self.kind as usize].refused += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn tally(input: u64) -> TokenUsage {
        TokenUsage::from_wire(
            &json!({"input": input, "output": 2, "cache_read": 0, "cache_write": 0}),
        )
        .unwrap()
    }

    #[test]
    fn unobserved_runs_do_not_displace_a_visible_account() {
        let usage = ModelUsage::new(
            1,
            Limits {
                sessions: 1,
                projects: 1,
                pending: 3,
            },
        );
        let first = usage.prepare_session("root", "pi", "a").unwrap();
        let first = first.observe_at(Some(tally(7)), 2).unwrap();
        let original = json!(usage.read("root", "pi", "a").unwrap());
        assert_eq!(
            original,
            json!({
                "since_ms": 1,
                "session": [{ "kind": "summary", "calls": 1, "unreported": 0, "refused": 0,
                    "input": 7, "output": 2, "cache_read": 0, "cache_write": 0 }]
            })
        );
        let unsent = usage.prepare_session("root", "pi", "b").unwrap();
        drop(unsent);
        assert_eq!(json!(usage.read("root", "pi", "a").unwrap()), original);
        assert!(usage.read("root", "pi", "b").is_none());

        let late = usage.prepare_session("root", "pi", "a").unwrap();
        let replaces = usage.prepare_session("root", "pi", "b").unwrap();
        assert!(replaces.observe_at(None, 4).is_some());
        first.refuse();
        assert!(late.observe_at(Some(tally(5)), 5).is_none());
        assert!(usage.read("root", "pi", "a").is_none());
        assert_eq!(
            json!(usage.read("root", "pi", "b").unwrap()),
            json!({
                "since_ms": 1,
                "session": [{ "kind": "summary", "calls": 1, "unreported": 1, "refused": 0, "since_ms": 4 }]
            })
        );
    }

    #[test]
    fn deletion_clears_the_session_under_each_harness_and_project_of_it_and_no_project_counts() {
        let usage = ModelUsage::default();
        let original = usage
            .prepare_session("linked", "pi", "s")
            .unwrap()
            .observe(None)
            .unwrap();
        assert!(
            usage
                .prepare_session("named", "pi", "s")
                .unwrap()
                .observe(None)
                .is_some()
        );
        let other_harness = usage.prepare_session("linked", "opencode", "s").unwrap();
        let elsewhere = usage.prepare_session("other", "pi", "s").unwrap();
        let firing_scope = usage.prepare_session("named", "pi", "s").unwrap();
        let pending = firing_scope.fork().unwrap();
        assert!(
            usage
                .prepare_project("named", ProjectKind::Review)
                .unwrap()
                .observe(None)
                .is_some()
        );
        usage.forget_session("s", &["linked", "named"].map(String::from).into());
        assert!(elsewhere.observe(None).is_some());
        assert!(usage.prepare_session("other", "pi", "s").is_some());
        assert!(usage.read("linked", "pi", "s").is_none());
        let named = json!(usage.read("named", "pi", "s").unwrap());
        assert!(named.get("session").is_none());
        assert_eq!(
            named["project"],
            json!([{ "kind": "review", "calls": 1, "unreported": 1, "refused": 0 }])
        );
        assert!(pending.observe(Some(tally(12))).is_none());
        assert!(other_harness.observe(Some(tally(12))).is_none());
        assert!(firing_scope.fork().is_none());
        assert!(usage.prepare_session("linked", "pi", "s").is_none());
        assert!(usage.prepare_session("named", "pi", "s").is_none());
        assert!(
            usage
                .prepare_session("linked", "pi", "new")
                .unwrap()
                .observe_at(None, 7)
                .is_some()
        );
        original.refuse();
        assert_eq!(
            json!(usage.read("linked", "pi", "new").unwrap())["session"],
            json!([
                { "kind": "summary", "calls": 1, "unreported": 1, "refused": 0, "since_ms": 7 }
            ])
        );
    }

    #[test]
    fn a_poisoned_usage_lock_still_reserves_and_counts_a_call() {
        let usage = ModelUsage::new(1, LIMITS);
        let held = std::panic::catch_unwind(|| {
            let _guard = usage.state.lock().unwrap();
            panic!("poison the usage mutex");
        });
        assert!(held.is_err() && usage.state.is_poisoned());
        usage
            .prepare_session("root", "pi", "s")
            .unwrap()
            .observe(None)
            .unwrap();
        assert_eq!(
            json!(usage.read("root", "pi", "s").unwrap())["session"],
            json!([{ "kind": "summary", "calls": 1, "unreported": 1, "refused": 0 }])
        );
    }

    #[test]
    fn pending_slots_are_bounded_and_a_discarded_preparation_frees_its_slot() {
        let usage = ModelUsage::new(
            1,
            Limits {
                sessions: 1,
                projects: 1,
                pending: 1,
            },
        );
        let pending = usage.prepare_project("root", ProjectKind::Sorting).unwrap();
        assert!(usage.prepare_session("root", "pi", "s").is_none());
        assert!(usage.read("root", "pi", "s").is_none());
        drop(pending);
        assert!(usage.prepare_session("root", "pi", "s").is_some());
        assert!(usage.read("root", "pi", "s").is_none());
    }

    /// Behind deletions for more than four projects no project registers a run of the id, until 4,096 other sessions have
    /// been deleted. What a further project had registered by then still counts. The wire document names both numbers, so
    /// they are written out here. Fails for a list that forgets the id's oldest project instead, and for one that drops
    /// the accounts of a project that no deletion was for.
    #[test]
    fn a_session_deleted_for_five_projects_registers_no_run_until_4096_others_are_deleted() {
        let usage = ModelUsage::default();
        let ahead = usage.prepare_session("sixth", "pi", "s").unwrap();
        let five = ["first", "second", "third", "fourth", "fifth"];
        usage.forget_session("s", &five.map(String::from).into());
        assert!(usage.prepare_session("sixth", "pi", "s").is_none());
        assert!(ahead.observe(None).is_some());
        assert!(usage.read("sixth", "pi", "s").is_some());
        for other in 1..=4096 {
            assert!(usage.prepare_session("sixth", "pi", "s").is_none());
            usage.forget_session(&format!("other-{other}"), &["first".to_owned()].into());
        }
        assert!(usage.prepare_session("sixth", "pi", "s").is_some());
    }

    #[test]
    fn a_whole_refusal_counts_once_and_overflow_never_becomes_a_smaller_total() {
        let usage = ModelUsage::new(1, LIMITS);
        for input in [Some(MAX_TOKEN_COUNT), Some(1), None, Some(5)] {
            let call = usage
                .prepare_project("root", ProjectKind::Sorting)
                .unwrap()
                .observe(input.map(tally))
                .unwrap();
            if input.is_none() {
                call.refuse();
            }
        }
        assert_eq!(
            json!(usage.read("root", "opencode", "s").unwrap()),
            json!({
                "since_ms": 1,
                "project": [{ "kind": "sorting", "calls": 4, "unreported": 1, "refused": 1 }]
            })
        );
        assert!(usage.read("other", "opencode", "s").is_none());
    }
}
