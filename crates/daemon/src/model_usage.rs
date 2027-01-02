//! Bounded, process-local accounting for daemon-owned model runs, and for the extraction calls that a harness runs
//! under the daemon's lease and reports with its submit.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, PoisonError, Weak};

use host_runtime::model_execution::config::MAX_ROUTE_SESSION_BYTES;
use host_runtime::model_execution::usage::{
    MAX_TOKEN_COUNT, RunObservation, TokenUsage, UsageReceipt,
};
use memory_store::summarizer_timeline::FAILED_MODEL_MAX_BYTES;
use serde::Serialize;

use crate::SessionBinding;
use crate::memory_capture::{DELETED_SESSIONS_BYTES_BOUND, DeletedSessions};

const LIMITS: Limits = Limits {
    sessions: 256,
    projects: 64,
    pending: 128,
};
const SCOPE_BYTES: usize = 512;
/// The `summary` rows of a session that name a model. The runs of a further model share the row without a name.
const NAMED_ROWS: usize = 8;
/// Bounded keys, rows, pending registrations, and recent deletions. No request text is retained.
pub(crate) const RETAINED_BYTES_BOUND: u64 = 2048
    * (LIMITS.sessions + LIMITS.projects + LIMITS.pending) as u64
    + (LIMITS.sessions * NAMED_ROWS * 2 * FAILED_MODEL_MAX_BYTES) as u64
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
    /// The bytes that the runs without a report were sent, where the daemon wrote the request: the size of what the
    /// provider was given and never counted for the daemon. It stops at its bound and does not wrap.
    unreported_sent: u64,
}

impl Counts {
    fn observe(&mut self, usage: Option<TokenUsage>, sent: u64) -> bool {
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
            self.unreported_sent = self
                .unreported_sent
                .saturating_add(sent)
                .min(MAX_TOKEN_COUNT);
        }
        true
    }
}

#[derive(Serialize)]
struct Row {
    kind: Kind,
    #[serde(skip_serializing_if = "Option::is_none")]
    model: Option<String>,
    calls: u64,
    unreported: u64,
    refused: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    since_ms: Option<i64>,
    /// An estimate's base, and no count: what the row's runs without a report were sent, in bytes.
    #[serde(skip_serializing_if = "Option::is_none")]
    unreported_sent_bytes: Option<u64>,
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
    /// A session's summaries by model, in the order of each one's first counted run, [`NAMED_ROWS`] at most.
    named: Vec<(String, Counts)>,
}

impl Account {
    fn rows(&self) -> Vec<Row> {
        let named =
            (self.named.iter()).map(|(model, counts)| (Kind::Summary, Some(model), *counts));
        let unnamed =
            (Kind::ALL.into_iter().zip(self.counts)).map(|(kind, counts)| (kind, None, counts));
        named
            .chain(unnamed)
            .filter(|(_, _, counts)| counts.calls != 0)
            .map(|(kind, model, counts)| Row {
                kind,
                model: model.cloned(),
                calls: counts.calls,
                unreported: counts.unreported,
                refused: counts.refused,
                since_ms: self.since_ms,
                unreported_sent_bytes: (counts.unreported_sent != 0)
                    .then_some(counts.unreported_sent),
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
    /// The model of an attempt at a summary, where a row can name it.
    model: Option<String>,
    /// The bytes of the request that the daemon wrote for the run, or zero where it did not say.
    sent: u64,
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

    fn register(&mut self, scope: Scope, kind: Kind, model: Option<String>, sent: u64) -> Arc<()> {
        let identity = Arc::new(());
        self.pending.push(Registration {
            scope,
            kind,
            model,
            sent,
            identity: Arc::downgrade(&identity),
        });
        identity
    }

    /// Counts a run in the row of its model, or in the one without a name, and says which: the place among the named.
    fn observed(
        &mut self,
        scope: Scope,
        kind: Kind,
        model: Option<String>,
        usage: Option<TokenUsage>,
        sent: u64,
        now_ms: i64,
    ) -> Option<(Weak<()>, Option<usize>)> {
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
                    named: Vec::new(),
                }
            };
        let named = &mut account.named;
        let row = model.and_then(|model| {
            let held = named.iter().position(|(name, _)| *name == model);
            if held.is_none() && named.len() < NAMED_ROWS {
                named.push((model, Counts::default()));
                return Some(named.len() - 1);
            }
            held
        });
        let counts = match row {
            Some(at) => &mut named[at].1,
            None => &mut account.counts[kind as usize],
        };
        let counted = counts.observe(usage, sent);
        let identity = counted.then(|| (Arc::downgrade(&account.identity), row));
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
        self.prepare(Kind::Summary, 0, || Scope::Session {
            project: project.to_owned(),
            harness: harness.to_owned(),
            session: session.to_owned(),
        })
    }

    /// Registers a run owned by the given bound project digest, not by its disposable child session.
    pub(crate) fn prepare_project(&self, project: &str, kind: ProjectKind) -> Option<PendingCall> {
        self.prepare_project_sized(project, kind, 0)
    }

    /// Registers a project's run whose request the daemon wrote: `sent` is the bytes of that request, which the
    /// project's row adds up where the run ends without a report. A harness's own reading gives zero.
    pub(crate) fn prepare_project_sized(
        &self,
        project: &str,
        kind: ProjectKind,
        sent: u64,
    ) -> Option<PendingCall> {
        if project.len() > SCOPE_BYTES {
            return None;
        }
        let kind = match kind {
            ProjectKind::Sorting => Kind::Sorting,
            ProjectKind::Review => Kind::Review,
            ProjectKind::Extraction => Kind::Extraction,
        };
        self.prepare(kind, sent, || Scope::Project(project.to_owned()))
    }

    fn prepare(&self, kind: Kind, sent: u64, scope: impl FnOnce() -> Scope) -> Option<PendingCall> {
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
            identity: state.register(scope, kind, None, sent),
            state: Arc::downgrade(&self.state),
        })
    }

    /// Forgets a successfully deleted session in each of `projects`, which its deletion was for: under each harness, and
    /// with the runs that had not settled yet. Project-wide counts remain. So does another project's session of the same
    /// id. Once the deletions of the id that the list holds were for more than four projects together, no project
    /// registers a new run of it, and what another project has counted or registered by then stays.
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
    /// The attempt counts in the row of `model`, the chain's name for it, where it is a summary's and the store would
    /// write that name whole and unchanged into `history_summarizer.model_failures`; a name that it would redact or cut
    /// stands in no row. The store's redactors read the whole name, so they read it ahead of the lock, and a name past
    /// the bound not at all.
    #[cfg(test)]
    pub(crate) fn fork(&self, model: &str) -> Option<Self> {
        self.fork_sized(model, 0)
    }

    /// [`Self::fork`] for an attempt whose request the daemon wrote: `sent` is the bytes of that request. Where the
    /// attempt ends without a report, its row says how many bytes its runs without one were sent.
    pub(crate) fn fork_sized(&self, model: &str, sent: u64) -> Option<Self> {
        let written = (model.len() <= FAILED_MODEL_MAX_BYTES).then(|| {
            memory_store::redacted_prefix_within_serialized_bytes(model, FAILED_MODEL_MAX_BYTES)
        });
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
        let named = written.filter(|written| kind == Kind::Summary && written == model);
        Some(Self {
            identity: state.register(scope, kind, named, sent),
            state: self.state.clone(),
        })
    }

    /// Takes the attempt's bytes out of what its row says of runs without a report: its end showed that no provider
    /// was reached, so nothing of the request was sent.
    fn sent_nothing(&self) {
        let Some(state) = self.state.upgrade() else {
            return;
        };
        let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
        let identity = Arc::downgrade(&self.identity);
        if let Some(run) = (state.pending.iter_mut()).find(|run| run.identity.ptr_eq(&identity)) {
            run.sent = 0;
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
        let run = state.pending.swap_remove(pos);
        let (account, named) =
            state.observed(run.scope, run.kind, run.model, usage, run.sent, now_ms)?;
        Some(Call {
            account,
            state: self.state,
            kind: run.kind,
            named,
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
    /// The run's end said that no provider was reached: its request is in no estimate of what was sent.
    pub(crate) fn sent_nothing(&self) {
        if let Some(pending) = &self.pending {
            pending.sent_nothing();
        }
    }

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
    /// The place of the run's row among the account's named ones.
    named: Option<usize>,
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
            let counts = match self.named {
                Some(at) => &mut entry.named[at].1,
                None => &mut entry.counts[self.kind as usize],
            };
            counts.refused += 1;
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
        let pending = firing_scope.fork("a-model").unwrap();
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
        assert!(firing_scope.fork("a-model").is_none());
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

    /// A session's summaries stand in one row a model: the chain's first, whose answer was refused, its second, whose
    /// answer was refused behind the counts of six later models, and the six of a chain that took its place while the
    /// session ran. A ninth and a tenth model share the row without a name with a name that the store would redact and
    /// one that it would cut, each call once, and a later call of the first model still counts in its own row. Fails for
    /// one row a session, for a refusal that lands in another model's row, for a ninth named row, and for a row that
    /// names what `model_failures` hides. Behind an eviction the rows of a session's two models carry the one start of
    /// their account. A named attempt of another kind than a summary counts and is refused in its own kind's row, which
    /// names no model.
    #[test]
    fn a_session_has_a_summary_row_for_each_of_its_first_eight_models_and_one_for_the_rest() {
        let row = |model: &str, calls: u64, refused: u64, input: u64| {
            json!({ "kind": "summary", "model": model, "calls": calls, "unreported": 0, "refused": refused,
                "input": input, "output": 2 * calls, "cache_read": 0, "cache_write": 0 })
        };
        let usage = ModelUsage::new(1, LIMITS);
        let firing = usage.prepare_session("root", "pi", "s").unwrap();
        let count = |model: &str, input| {
            let attempt = firing.fork(model).unwrap();
            attempt.observe(Some(tally(input))).unwrap()
        };
        count("a/first", 7).refuse();
        let second = count("b/second", 11);
        // Ahead of the eighth model, so that no room among the named is what keeps them out.
        count("custom/m/password=hunter-two", 100);
        count(&"m".repeat(FAILED_MODEL_MAX_BYTES + 1), 1000);
        let later = ["c", "d", "e", "f", "g", "h"];
        for model in later {
            count(model, 1);
        }
        count("i/ninth", 50);
        count("j/tenth", 60).refuse();
        second.refuse();
        count("a/first", 30);
        let mut rest = row("", 4, 1, 1210);
        rest.as_object_mut().unwrap().remove("model");
        let mut rows = vec![row("a/first", 2, 1, 37), row("b/second", 1, 1, 11)];
        rows.extend(later.map(|model| row(model, 1, 0, 1)));
        rows.push(rest);
        assert_eq!(
            json!(usage.read("root", "pi", "s").unwrap())["session"],
            json!(rows)
        );

        let one = Limits {
            sessions: 1,
            projects: 1,
            pending: 3,
        };
        let usage = ModelUsage::new(1, one);
        let evicted = usage.prepare_session("root", "pi", "a").unwrap();
        assert!(evicted.fork("x").unwrap().observe_at(None, 2).is_some());
        let firing = usage.prepare_session("root", "pi", "b").unwrap();
        assert!(firing.fork("y").unwrap().observe_at(None, 3).is_some());
        assert!(firing.fork("z").unwrap().observe_at(None, 5).is_some());
        let began = |model: &str| json!({ "kind": "summary", "model": model, "calls": 1, "unreported": 1, "refused": 0, "since_ms": 3 });
        assert_eq!(
            json!(usage.read("root", "pi", "b").unwrap())["session"],
            json!([began("y"), began("z")])
        );

        let sorting = usage.prepare_project("root", ProjectKind::Sorting).unwrap();
        sorting
            .fork("a/first")
            .unwrap()
            .observe(None)
            .unwrap()
            .refuse();
        assert_eq!(
            json!(usage.read("root", "pi", "none").unwrap()),
            json!({ "since_ms": 1, "project": [{ "kind": "sorting", "calls": 1, "unreported": 1, "refused": 1 }] })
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
    /// A run that ends without a report adds the bytes of its request to its row's `unreported_sent_bytes`, and a run
    /// with a report adds none: the sums are 1,000 and then 1,700 for requests of 1,000, 2,500 and 700 bytes of which
    /// the second was reported. A row whose runs were all reported has no such member. Rejects a count of every run's
    /// bytes (4,200), of the last run alone (700), and a member of zero on a row without an unreported run.
    #[test]
    fn a_row_says_how_many_bytes_its_runs_without_a_report_were_sent() {
        let usage = ModelUsage::new(1, LIMITS);
        let firing = usage.prepare_session("root", "pi", "s").unwrap();
        let run = |model: &str, sent: u64, report: Option<TokenUsage>| {
            firing
                .fork_sized(model, sent)
                .unwrap()
                .observe(report)
                .unwrap()
        };
        run("a/first", 1_000, None);
        run("a/first", 2_500, Some(tally(7)));
        run("b/second", 900, Some(tally(11)));
        let rows = || json!(usage.read("root", "pi", "s").unwrap())["session"].clone();
        assert_eq!(
            rows(),
            json!([
                { "kind": "summary", "model": "a/first", "calls": 2, "unreported": 1, "refused": 0,
                    "unreported_sent_bytes": 1_000, "input": 7, "output": 2, "cache_read": 0, "cache_write": 0 },
                { "kind": "summary", "model": "b/second", "calls": 1, "unreported": 0, "refused": 0,
                    "input": 11, "output": 2, "cache_read": 0, "cache_write": 0 },
            ])
        );
        run("a/first", 700, None);
        assert_eq!(rows()[0]["unreported_sent_bytes"], json!(1_700));
        assert_eq!(rows()[0]["unreported"], json!(2));
        // A run that reached no provider counts as a call without a report, and its 800 bytes were not sent.
        let unreached = firing.fork_sized("a/first", 800).unwrap();
        unreached.sent_nothing();
        unreached.observe(None).unwrap();
        assert_eq!(rows()[0]["unreported_sent_bytes"], json!(1_700));
        assert_eq!(rows()[0]["unreported"], json!(3));
        // A project's run says its bytes as a session's does: a sorting of 7,000 bytes without a report.
        let sorting = usage.prepare_project_sized("root", ProjectKind::Sorting, 7_000);
        sorting.unwrap().observe(None).unwrap();
        assert_eq!(
            json!(usage.read("root", "pi", "s").unwrap())["project"],
            json!([{ "kind": "sorting", "calls": 1, "unreported": 1, "refused": 0, "unreported_sent_bytes": 7_000 }])
        );
    }
}
