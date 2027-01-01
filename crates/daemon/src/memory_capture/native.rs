//! Native harnesses own model/auth execution. The daemon owns source leases,
//! validation, frozen plans, and publication; no credentials cross this API.

use super::*;
use crate::config::{CaptureModels, StatementReadingConfig};
use crate::model_usage::{Call, ProjectKind};
use host_runtime::model_execution::usage::TokenUsage;
use memory_store::MemoryStoreError;
use memory_store::memory_capture::RipeSource;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

pub(crate) const LEASE_DURATION: Duration = Duration::from_secs(180);
/// How long a claim waits for a Kernel store that is still opening. An OpenCode that closes waits for a claim under way, and
/// its terminal ends it five seconds into a quit. Behind this the message waits for a later claim.
const STORE_OPENING_WAIT: Duration = Duration::from_secs(3);
/// What a preparation says that met the Kernel store while it was opening. No other failure of it is waited for.
pub(super) const STORE_OPENING: &str = "kernel_store_opening";
const MAX_NATIVE_PROMPT_BYTES: usize = 240 * 1024;

mod compact_references;
use compact_references::ReferenceIds;
mod unanswered;
/// The ends without an answer, and the quotations of the dropped links.
pub(super) const RETAINED_BYTES_BOUND: u64 =
    unanswered::RETAINED_BYTES_BOUND + (MAX_HELD_IDS * MAX_CAPTURE_MEMORY_BYTES) as u64;

// The comparison build changes this encoding policy to measure extraction cost and
// quality; canonical fallbacks still protect individual requests.
const COMPACT_CAPTURE_REFERENCES: bool = true;

/// A prototype of the outside seat h493: how far a source that a conflict at the commit released is planned again
/// from the answer in hand, in place of a further extraction ([`CaptureWork::plan_again_from_the_answer`]). The
/// request that the queue would send for the released sources next is prepared at once, from the project's rows as
/// they stand, and the daemon's own part then runs again on those rows; what is kept is the model's part alone.
///
/// - 0: never, as on the default branch.
/// - 1: where every source of the answered request was released and the next request is the one that was answered,
///   byte for byte. A model that read it again would be asked nothing new.
/// - 2: also where that request offers the same rows in another order. A rewrite that keeps a statement's text gives
///   the row a new id and a new commit, and both decide the place of a row among rows of equal rank
///   (`select_existing_memories`). This rests on more than step 1: that an answer does not turn on the order of the
///   offered rows.
/// - 3: also where only some sources of the request were released, or the next request offers other rows, and each
///   row that the answer names for a released source is offered again and shows what it showed
///   ([`NativePlan::answer_for`]). This is the rule by which the default branch commits a first plan: the rows that
///   the plan names stand as they were read, whatever else the project has gained since. It rests on more again:
///   that the answer for a message holds without the messages that were read beside it.
const PLAN_AGAIN_STEPS: u8 = 3;

type LeaseKey = (String, String);

/// The ids held at most of each member of an answer, over all sessions, and the dropped links.
const MAX_HELD_IDS: usize = 64;

#[derive(Default)]
pub(crate) struct NativeCaptureState {
    leases: HashMap<LeaseKey, NativeLease>,
    waits: CaptureWaits,
    /// The statement readings of sources awaiting extraction.
    readings: super::reading::Readings,
    /// The sources whose last extractions got no answer.
    unanswered: unanswered::Unanswered,
    /// The memories a session is to be told of, oldest first, until the
    /// session where one was named ends a drain.
    held: std::collections::VecDeque<HeldId>,
    /// The links that the last parse of a source dropped, each behind the source's row and its session, given by
    /// [`session_in`], until it commits.
    pub(super) unlinked: std::collections::VecDeque<(i64, String, Unlinked)>,
    /// How often an erase dropped starts. A publication reads it ahead of its commit ([`Self::hold`]).
    pub(super) erases: u64,
    #[cfg(test)]
    pub(crate) compact_for_test: Option<bool>,
    /// [`PLAN_AGAIN_STEPS`] for this state.
    #[cfg(test)]
    pub(crate) plan_again_steps_for_test: Option<u8>,
    /// Runs in each claim before it looks for work.
    #[cfg(test)]
    pub(crate) preparing_for_test: Option<Arc<dyn Fn() + Send + Sync>>,
    /// Runs ahead of each `batch` of a project's erase, behind each publication's commit, ahead of the `hold` of its repeats,
    /// and in a restore behind its first `read` and once its time is `published` to the routes.
    #[cfg(test)]
    pub(crate) step_for_test: Option<Arc<dyn Fn(&'static str) + Send + Sync>>,
}

#[cfg(test)]
pub(crate) fn step_for_test(state: &Mutex<NativeCaptureState>, step: &'static str) {
    let run = (state.lock().unwrap_or_else(PoisonError::into_inner))
        .step_for_test
        .clone();
    if let Some(run) = run {
        run(step);
    }
}

/// How long capture publication waits: one call's shared allowance for
/// committing frozen plans, the longest one publication waits for the capture
/// gate and the Kernel writer, and how long it scans the project's statement
/// records. `word_holds` is how long the last look at the queue may wait behind
/// the word of the user's file, which can change meanwhile.
#[derive(Clone, Copy)]
pub(crate) struct CaptureWaits {
    pub(crate) plan_commit_budget: Duration,
    pub(crate) commit_wait: Duration,
    pub(crate) statement_scan: Duration,
    pub(crate) word_holds: Duration,
}

impl Default for CaptureWaits {
    fn default() -> Self {
        Self {
            plan_commit_budget: super::PLAN_COMMIT_BUDGET,
            commit_wait: super::COMMIT_WAIT,
            statement_scan: super::STATEMENT_SCAN,
            word_holds: Duration::from_secs(1),
        }
    }
}

#[cfg(test)]
impl CaptureWaits {
    /// The product's, but for a word that a loaded host does not outlast between two steps of a claim.
    pub(crate) fn for_test() -> Self {
        Self {
            word_holds: Duration::from_secs(600),
            ..Self::default()
        }
    }
}

impl NativeCaptureState {
    /// Releases what is held of a source that completed: its reading, its ends without an answer and its dropped links.
    pub(crate) fn forget_reading(&mut self, rowid: i64) {
        self.readings.forget(rowid);
        self.unanswered.forget(rowid);
        self.unlinked.retain(|held| held.0 != rowid);
    }

    /// Holds the `links` that a parse of `job` dropped, in place of those of an earlier one. Past the bound the oldest
    /// go.
    pub(super) fn hold_unlinked(&mut self, job: &CaptureJob, links: Vec<Unlinked>) {
        self.unlinked.retain(|held| held.0 != job.rowid);
        let of_job = |link| (job.rowid, session_in(&job.project, &job.session_id), link);
        self.unlinked.extend(links.into_iter().map(of_job));
        let over = self.unlinked.len().saturating_sub(MAX_HELD_IDS);
        self.unlinked.drain(..over);
    }

    /// Holds, for the session of `job`, the memories that its commit `told` of. One that
    /// already waits for the session is held once, with the start of the sentence that was
    /// committed last. An erase that ran since `erases` was read can have overwritten that
    /// sentence, so its start is left out.
    pub(super) fn hold(&mut self, job: &CaptureJob, told: Vec<NamedMemory>, erases: u64) {
        for NamedMemory {
            member,
            memory,
            row,
            start,
        } in told
        {
            let id = HeldId {
                member,
                key: (job.project.clone(), job.harness.clone()),
                session: job.session_id.clone(),
                memory,
                row,
                start: start.filter(|_| erases == self.erases),
                is_logged: false,
            };
            let mut held = self.held.iter_mut();
            if let Some(held) = held.find(|held| held.is_of(&id)) {
                // It was stated once more, so an unattended caller hears of it once more too.
                *held = id;
                continue;
            }
            let of_member = |held: &&HeldId| held.member == member;
            if self.held.iter().filter(of_member).count() == MAX_HELD_IDS {
                let oldest = self.held.iter().position(|held| of_member(&held));
                oldest.and_then(|at| self.held.remove(at));
            }
            self.held.push_back(id);
        }
    }

    /// `answer`, which ends a drain of `session`, with the memories the session is
    /// to be told of. They are given once, and once before that to a
    /// caller that `is_unattended`: what its log has is still for the user's terminal.
    ///
    /// `looked` is what [`CaptureWork::look_at_left`] found. A rule left standing goes by the row that it stands under
    /// now, which an unattended caller has not heard of, and one that stands under none is dropped. One that was not
    /// looked at waits on.
    fn end_of_drain(
        &mut self,
        (key, session, is_unattended): (&LeaseKey, &str, bool),
        looked: Option<Standing>,
        mut answer: Value,
    ) -> PreparedOutcome {
        let mut told: HashMap<&str, Vec<String>> = HashMap::new();
        let mut starts = serde_json::Map::new();
        self.held.retain_mut(|held| {
            if held.key != *key || held.session != session {
                return true;
            }
            if held.member == "not_replaced" {
                match looked.as_ref().and_then(|looked| looked.get(&held.memory)) {
                    None => return true,
                    Some(None) => return false,
                    Some(Some(row)) if *row == held.memory => {}
                    Some(Some(row)) => {
                        held.memory.clone_from(row);
                        held.is_logged = false;
                    }
                }
            }
            let ids = told.entry(held.member).or_default();
            // Two of its corrections can have named one rule under two of its rows.
            if ids.contains(&held.memory) {
                return false;
            }
            if !(is_unattended && held.is_logged) {
                ids.push(held.memory.clone());
                if let Some(start) = &held.start {
                    starts.insert(held.memory.clone(), json!(start));
                }
                held.is_logged = true;
            }
            is_unattended
        });
        told.retain(|_, ids| !ids.is_empty());
        for (member, ids) in told {
            answer[member] = json!(ids);
        }
        if !starts.is_empty() {
            answer["rejected_repeat_starts"] = Value::Object(starts);
        }
        respond(answer)
    }

    /// Drops the start held for a repeat of `project`, those of each principal among them, where `is_erased` says of the rejected memory, or of the row that
    /// holds the repeat, that its text was erased. The id still waits for its session.
    pub(crate) fn drop_starts(&mut self, project: &str, is_erased: impl Fn(&str) -> bool) {
        self.erases += 1;
        // A held link does not say what project its quotation is of, so an erase takes them all.
        self.unlinked.clear();
        for repeat in &mut self.held {
            if repeat.key.0.split(':').next() == Some(project) {
                (repeat.start).take_if(|_| is_erased(&repeat.memory) || is_erased(&repeat.row));
            }
        }
    }

    /// Releases what is held for a deleted session in each of `projects`, which its deletion was for: its sources' readings,
    /// their ends without an answer and their dropped links, and the memories it was to be told of, of each person of the
    /// project.
    pub(crate) fn forget_session(&mut self, session_id: &str, projects: &BTreeSet<String>) {
        for project in projects {
            let session = session_in(project, session_id);
            self.readings.forget_session(&session);
            self.unanswered.forget_session(&session);
            self.unlinked.retain(|held| held.1 != session);
            self.held
                .retain(|held| session_in(&held.key.0, &held.session) != session);
        }
    }

    /// Leaves the leases that `route` claimed to the next claim of their queue. A harness can lose
    /// or close a route and go on, so its answer is taken until such a claim gets work.
    pub(crate) fn route_gone(&mut self, route: RouteHandle) {
        for lease in self.leases.values_mut() {
            if lease.route == Some(route) {
                lease.route = None;
            }
        }
    }

    /// The rows of the sources under a lease that holds issued work and has not run out, for the health report. A lease
    /// that a claim displaced while it looks for work is one of them, since it stands again where the claim gets none.
    pub(crate) fn leased_rows(&self) -> std::collections::HashSet<i64> {
        let now = Instant::now();
        self.leases
            .values()
            .flat_map(|lease| {
                let displaced = lease.displaced.as_ref().map(|displaced| &*displaced.lease);
                std::iter::once(lease).chain(displaced)
            })
            .filter(|lease| lease.expires > now)
            .filter_map(|lease| lease.plan.as_ref())
            .flat_map(|plan| plan.jobs.iter().map(|job| job.rowid))
            .collect()
    }
}

#[cfg(test)]
impl NativeCaptureState {
    pub(crate) fn for_test() -> Self {
        Self {
            waits: CaptureWaits::for_test(),
            ..Self::default()
        }
    }

    /// How many sources have an end without an answer noted.
    pub(crate) fn unanswered_for_test(&self) -> usize {
        self.unanswered.held_for_test()
    }

    pub(crate) fn set_waits_for_test(&mut self, waits: CaptureWaits) {
        self.waits = waits;
    }

    pub(crate) fn expire_ready_for_test(&mut self) {
        for lease in self.leases.values_mut() {
            if lease.plan.is_some() {
                lease.expires = Instant::now();
            }
        }
    }

    pub(crate) fn expire_all_for_test(&mut self) {
        for lease in self.leases.values_mut() {
            lease.expires = Instant::now();
        }
    }

    pub(crate) fn reserved_for_test(&self) -> usize {
        self.leases.len()
    }

    /// The rejected memories that wait to be named to a session, oldest first.
    pub(crate) fn held_repeats_for_test(&self) -> Vec<String> {
        self.held_ids_for_test("rejected_repeats")
    }

    /// The memories of `member` that wait to be named to a session, oldest first.
    pub(crate) fn held_ids_for_test(&self, member: &str) -> Vec<String> {
        (self.held.iter())
            .filter(|held| held.member == member)
            .map(|held| held.memory.clone())
            .collect()
    }

    /// Holds a repeat of `memory` in `project` with a start.
    pub(crate) fn hold_start_for_test(&mut self, project: &str, memory: &str) {
        self.held.push_back(HeldId {
            member: "rejected_repeats",
            key: (project.to_owned(), "pi".to_owned()),
            session: "session".to_owned(),
            memory: memory.to_owned(),
            row: "row".to_owned(),
            start: Some("Use port 4321".to_owned()),
            is_logged: false,
        });
    }

    /// The rejected memories whose repeats are held with a start.
    pub(crate) fn held_starts_for_test(&self) -> Vec<String> {
        (self.held.iter())
            .filter(|held| held.start.is_some())
            .map(|held| held.memory.clone())
            .collect()
    }

    /// The count of sources that hold a reading.
    pub(crate) fn held_readings_for_test(&self) -> usize {
        self.readings.held_for_test()
    }

    /// The shortest time a lease holding issued work has left.
    pub(crate) fn shortest_ready_lease_for_test(&self) -> Option<Duration> {
        self.leases
            .values()
            .filter(|lease| lease.plan.is_some())
            .map(|lease| lease.expires.saturating_duration_since(Instant::now()))
            .min()
    }
}

/// Each memory that was looked at, with the row that it stands under, if any.
type Standing = HashMap<String, Option<String>>;

/// A memory that `session` is to be told of.
struct HeldId {
    /// The member of the answer that names it.
    member: &'static str,
    key: LeaseKey,
    session: String,
    memory: String,
    /// See [`NamedMemory::row`].
    row: String,
    /// How that sentence starts ([`NamedMemory::start`]).
    start: Option<String>,
    /// Whether an unattended caller was answered with it.
    is_logged: bool,
}

impl HeldId {
    fn is_of(&self, other: &Self) -> bool {
        (self.member, &self.key, &self.session, &self.memory)
            == (other.member, &other.key, &other.session, &other.memory)
    }
}

/// Whether `request` says that nobody sees what its answer tells: a run of a script or an editor asks, which has a log at
/// most. `None` where that member is no boolean.
fn is_unattended(request: &Value) -> Option<bool> {
    request
        .get("unattended")
        .map_or(Some(false), Value::as_bool)
}

fn unattended_refusal() -> PreparedOutcome {
    invalid_params_error("native capture takes unattended as a boolean")
}

struct NativeLease {
    token: String,
    session: String,
    /// The route that claimed the lease, until it is gone.
    route: Option<RouteHandle>,
    expires: Instant,
    plan: Option<NativePlan>,
    /// The SHA-256 of the prompt that the lease's work carried; all zero until work is issued.
    asked: [u8; 32],
    /// The lease of this queue whose route was gone, while the claim that made this one looks for work. With work it is
    /// over; without, it stands again.
    displaced: Option<Displaced>,
}

impl NativeLease {
    fn is_held_by(&self, token: &str, session: &str) -> bool {
        self.token == token && self.session == session && self.expires > Instant::now()
    }
}

struct Displaced {
    lease: Box<NativeLease>,
    /// Cancelled once the claim has ended, whatever it got.
    decided: CancellationToken,
}

struct NativePlan {
    reference_ids: ReferenceIds,
    jobs: Vec<CaptureJob>,
    messages: Vec<CaptureMessage>,
    existing: Vec<ExistingCaptureMemory>,
    /// The selected rows a source's request left out of its prompt at the
    /// stage of two, and `None` at the earlier stages. Acceptance reads them
    /// behind the rows of the prompt as the candidates of the word-for-word
    /// duplicate link a frozen memory names, which publication judges like a
    /// link the extractor named.
    withheld: Option<Vec<ExistingCaptureMemory>>,
    /// The model that the work names; none on an observational route, whose host runs the work on one of its own.
    model: Option<String>,
    /// What the plan's request asks. A reading and a change reading hold
    /// one source; their answers are recorded for the source's
    /// extraction and write nothing.
    kind: PlanKind,
    /// For each job, whether this dispatch is its last attempt
    /// ([`is_last_attempt`]): a model or output failure of it pauses the
    /// source or abandons it.
    last_attempt: Vec<bool>,
    /// For an extraction plan, the statements read for each job: none for
    /// a job with no reading and while the statement reading is off.
    read: Vec<Vec<CapturedMemory>>,
}

impl NativePlan {
    /// For a plan whose request named its rows by their place: each row as the request offered it.
    fn offered_as(&self) -> Option<Vec<OfferedRow>> {
        let ReferenceIds::Ordinals(names) = &self.reference_ids else {
            return None;
        };
        let offered = names
            .iter()
            .zip(&self.existing)
            .map(|(name, row)| OfferedRow {
                name: name.clone(),
                shown: shown_of(row),
                id: row.id.clone(),
            });
        Some(offered.collect())
    }

    /// The names under which `offered`, the rows of an answered request, showed the rows of this plan, in this plan's
    /// order: `None` unless both requests name their rows by their place and show the same rows, each once.
    fn names_as_offered(&self, offered: &[OfferedRow]) -> Option<Vec<String>> {
        let ReferenceIds::Ordinals(_) = &self.reference_ids else {
            return None;
        };
        if self.existing.len() != offered.len() {
            return None;
        }
        let mut names = Vec::with_capacity(offered.len());
        for row in &self.existing {
            let shown = shown_of(row);
            let mut same = offered.iter().filter(|was| was.shown == shown);
            let name = &same.next()?.name;
            if same.next().is_some() || names.contains(name) {
                return None;
            }
            names.push(name.clone());
        }
        Some(names)
    }

    /// For the third step of [`PLAN_AGAIN_STEPS`]: what `output`, the answer to a request that offered `offered`,
    /// says of this plan's sources, which stood at `places` in that request, as an answer to this plan's request, and
    /// the names that it is read under. A row of this plan has the name of the one row of `offered` that showed what
    /// it shows, and a name that no answer holds where there is none or more than one. `None` unless the answer holds
    /// one decision for each source, and each row that those decisions name, and each of `held_to`, the rows that
    /// the sources' released plans named, is such a row of this plan.
    fn answer_for(
        &self,
        places: &[usize],
        offered: &[OfferedRow],
        held_to: &[String],
        output: &str,
    ) -> Option<(Vec<String>, String)> {
        let ReferenceIds::Ordinals(_) = &self.reference_ids else {
            return None;
        };
        let document: Value = serde_json::from_str(super::capture_json_text(output).ok()?).ok()?;
        let decisions = document.get("decisions")?.as_array()?;
        let (mut kept, mut named) = (Vec::new(), Vec::new());
        for (at, place) in places.iter().enumerate() {
            let id = format!("source_{}", place + 1);
            let is_of_source =
                |decision: &&Value| decision.get("message_id").and_then(Value::as_str) == Some(&id);
            let mut of_source = decisions.iter().filter(is_of_source);
            let mut decision = of_source.next()?.clone();
            if of_source.next().is_some() {
                return None;
            }
            for memory in decision.get("memories")?.as_array()? {
                let one = ["replaces", "duplicate_of"].map(|link| memory.get(link));
                let several = ["also_replaces", "contests"].map(|link| memory.get(link));
                let several = several.into_iter().flatten().filter_map(Value::as_array);
                let links = one.into_iter().flatten().chain(several.flatten());
                named.extend(links.filter_map(Value::as_str).map(str::to_owned));
            }
            decision["message_id"] = json!(format!("source_{}", at + 1));
            kept.push(decision);
        }
        for id in held_to {
            named.push(offered.iter().find(|row| row.id == *id)?.name.clone());
        }
        let shown: Vec<String> = self.existing.iter().map(shown_of).collect();
        let names: Vec<String> = (shown.iter().enumerate())
            .map(|(at, row)| {
                let mut same = offered.iter().filter(|was| was.shown == *row);
                let once = shown.iter().filter(|other| *other == row).count() == 1;
                match (same.next(), same.next()) {
                    (Some(was), None) if once => was.name.clone(),
                    _ => format!("-{at}"),
                }
            })
            .collect();
        if !named.iter().all(|name| names.contains(name)) {
            return None;
        }
        let answer = json!({"version": document.get("version")?, "decisions": kept});
        Some((names, answer.to_string()))
    }

    /// Whether the user's file lets this work go out as it stands now, behind a claim that made it under `reading`. Work
    /// that names no model goes back also where it carries what a reading named that the file has turned off since. A
    /// plugin's extraction goes out with that.
    fn is_permitted(&self, named: &CaptureModels, reading: &StatementReadingConfig) -> bool {
        let (reads, reads_changes) = named.readings();
        let is_revoked = !reads || (reading.changes && !reads_changes);
        let carries_a_reading = self.read.iter().any(|statements| !statements.is_empty());
        !(self.model.is_none() && carries_a_reading && is_revoked)
            && self.kind.permits(named, self.model.as_deref())
    }

    /// [`class_copy`] among the rows selected for the request: those its
    /// prompt carries, then those it left out.
    fn selected_copy(
        &self,
        states_whole: bool,
        prose: &super::Prose<'_>,
        memory: &CapturedMemory,
    ) -> Option<String> {
        std::iter::once(&self.existing)
            .chain(&self.withheld)
            .find_map(|rows| class_copy(rows, states_whole, prose, memory))
    }
}

/// A row of an answered request that named its rows by their place: its name there, what the request showed of it
/// ([`shown_of`]), and its id.
struct OfferedRow {
    name: String,
    shown: String,
    id: String,
}

/// What a request that names its rows by their place shows of `row`, beside its name.
fn shown_of(row: &ExistingCaptureMemory) -> String {
    let marks = [
        row.can_replace,
        row.automatic,
        row.contested,
        row.current_work,
    ];
    format!("{}\0{}\0{marks:?}", row.category, row.content)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlanKind {
    Extraction,
    /// The statement reading of one user message.
    Reading,
    /// The change reading of one user message; the plan's `existing`
    /// holds the delivered statements the request shows.
    Changes,
}

impl PlanKind {
    /// Whether the user's file asks this work, and gives it to `model` where the work names one.
    fn permits(self, named: &CaptureModels, model: Option<&str>) -> bool {
        let (reads, reads_changes) = named.readings();
        match self {
            Self::Extraction => {
                model.map_or(named.permit_a_hosts_own(), |model| named.permits(model))
            }
            Self::Reading => reads && model.is_none_or(|model| named.permits_reading(model)),
            Self::Changes => {
                reads_changes && model.is_none_or(|model| named.permits_reading(model))
            }
        }
    }
}

// Removing a completed/abandoned reservation must never remove its successor.
struct LeaseGuard {
    state: Arc<Mutex<NativeCaptureState>>,
    key: LeaseKey,
    token: String,
    retained: bool,
    /// For a claim, what an answer to the lease that it displaced waits for.
    decided: Option<CancellationToken>,
}

impl Drop for LeaseGuard {
    /// Runs also while a holder that met the poisoned leases unwinds, where a second panic would end the process.
    fn drop(&mut self) {
        if !self.retained {
            let mut state = self
                .state
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if state
                .leases
                .get(&self.key)
                .is_some_and(|lease| lease.token == self.token)
            {
                let ended = state.leases.remove(&self.key);
                let displaced = ended.and_then(|lease| lease.displaced);
                if let Some(Displaced { lease, .. }) = displaced
                    && lease.expires > Instant::now()
                {
                    state.leases.insert(self.key.clone(), *lease);
                }
            }
        }
        if let Some(decided) = &self.decided {
            decided.cancel();
        }
    }
}

fn messages_for(jobs: &[CaptureJob]) -> Vec<CaptureMessage> {
    jobs.iter()
        .enumerate()
        .map(|(index, job)| CaptureMessage {
            id: format!("source_{}", index + 1),
            role: if super::is_user_source(job) {
                CaptureRole::User
            } else {
                CaptureRole::Assistant
            },
            text: job.text.clone(),
            own_id: !super::cite::is_hashed_source_id(&job.message_id),
        })
        .collect()
}

/// Dropped with a request future; the blocking claim reads it before it
/// records a dispatch, so a request nobody is waiting on issues no work.
struct DeliveryWatch(Arc<AtomicBool>);

impl Drop for DeliveryWatch {
    fn drop(&mut self) {
        self.0.store(false, Ordering::Release);
    }
}

/// What one blocking-pool claim produced: a plan to lease, or the final reply.
enum NextStep {
    Work(Box<NativePlan>, String),
    Done(Value),
    /// The preparation met the Kernel store while it was opening. The caller waits for the end of that.
    StoreOpening,
}

impl HandlerCore {
    /// What each job session's source publish reached before this submit's
    /// citation lookups, or `None` when the daemon was cancelled during a
    /// wait. A plan spans its queue's pending jobs, so every distinct job
    /// session is observed, all under one lock: one publication slot means at
    /// most one of them is `Running`, so the waits end by its deadline. No
    /// wait runs for an error submit, for the submit of a statement
    /// reading, with consent off, or for a job whose source id cannot join.
    async fn capture_settlements(
        &self,
        binding: &SessionBinding,
        plan: &NativePlan,
        error: bool,
    ) -> Option<JobSettlements> {
        if error || plan.kind != PlanKind::Extraction || !citation_consent(binding) {
            return Some(JobSettlements::new());
        }
        let mut sessions = Vec::new();
        for key in plan.jobs.iter().filter_map(super::cite::settlement_key) {
            if !sessions.contains(&key) {
                sessions.push(key);
            }
        }
        let observed = self.source_capture.observe_settlements(&sessions);
        let mut settlements = JobSettlements::with_capacity(sessions.len());
        for (session, observed) in sessions.into_iter().zip(observed) {
            let outcome = tokio::select! {
                biased;
                () = self.cancel.cancelled() => return None,
                outcome = crate::source_capture::settle(observed) => outcome,
            };
            settlements.push((session, outcome));
        }
        Some(settlements)
    }

    fn native_capture_work(&self, store: Arc<MemoryStore>, binding: SessionBinding) -> CaptureWork {
        let waits = self
            .native_capture
            .lock()
            .expect("native capture mutex")
            .waits;
        // The host of an observational route runs the work on a model of its own.
        let runs_its_own = binding.is_observational();
        let config = &binding.config;
        let (models, model) = if runs_its_own {
            (Vec::new(), None)
        } else {
            (
                config.model_chain.clone(),
                config.statement_reading.model.clone(),
            )
        };
        let reading = StatementReadingConfig {
            model,
            ..config.statement_reading
        };
        CaptureWork {
            runs_its_own,
            store,
            kernel: Arc::clone(&self.kernel),
            models,
            reading,
            native: Arc::clone(&self.native_capture),
            reader: binding.reader(),
            binding,
            cancel: self.cancel.clone(),
            commit_gate: Arc::clone(&self.capture_commit_gate),
            source_capture: Arc::clone(&self.source_capture),
            plan_commit_budget: waits.plan_commit_budget,
            commit_wait: waits.commit_wait,
            statement_scan: waits.statement_scan,
            word_holds: waits.word_holds,
            judging: self.block_order_starter(),
            pasted_text: self.pasted_text.clone(),
            capture_consent: self.capture_consent.clone(),
            released: Mutex::default(),
        }
    }

    /// `answer` with the count of messages given up and [`beside_given_up`]. The harness that asks for work or submits it is
    /// told, whatever its project, and once more a day later, since a terminal can close at the first answer. One that is
    /// unattended by its `request` is told as well, and takes nothing from what the next one with a user is told.
    fn telling_of_given_up(&self, answer: PreparedOutcome, request: &Value) -> PreparedOutcome {
        let is_unattended = is_unattended(request).unwrap_or_default();
        let mut told = ToldGivenUp::default();
        let mut answer = answer.with_member("given_up", || {
            told = self
                .store()?
                .take_given_up_captures(now_ms(), is_unattended)?;
            Some(told.sources.into())
        });
        for (name, member) in beside_given_up(told) {
            answer = answer.with_member(name, || Some(member));
        }
        answer
    }

    pub(crate) async fn handle_native_capture_next(
        &self,
        channel: RouteHandle,
        request: &Value,
    ) -> PreparedOutcome {
        let met_opening = Arc::new(AtomicBool::new(false));
        let mut answer = self
            .claim_native_capture(channel, request, &met_opening)
            .await;
        // At a daemon's first start a message can come ahead of the store, and no harness asks again before the next
        // message. The first claim has given its lease back, so another one of the queue finds none in its way.
        if met_opening.load(Ordering::Acquire) {
            let _ = tokio::time::timeout(STORE_OPENING_WAIT, self.kernel.open_ended()).await;
            if self.kernel.state() == kernel_routes::KernelState::Ready {
                answer = self
                    .claim_native_capture(channel, request, &met_opening)
                    .await;
            } else {
                reportln!("daemon: native memory capture preparation failed: kernel_unavailable");
            }
        }
        self.telling_of_given_up(answer, request)
    }

    /// Claims one bounded batch for a connected harness. Expired leases can be
    /// replaced; stale replies cannot publish against the replacement lease.
    /// Sets `met_opening` where the preparation met the Kernel store while it was opening, and answers `pending` then.
    async fn claim_native_capture(
        &self,
        channel: RouteHandle,
        request: &Value,
        met_opening: &Arc<AtomicBool>,
    ) -> PreparedOutcome {
        let (session, binding) = match self.memory_capture_binding(
            channel,
            request,
            "memory.capture.next",
            &["model", "unattended"],
        ) {
            Ok(bound) => bound,
            Err(error) => return error,
        };
        let Some(is_unattended) = is_unattended(request) else {
            return unattended_refusal();
        };
        if !capture_enabled(&binding) {
            return respond(json!({"state":"disabled"}));
        }
        let key = (capture_project(&binding), binding.harness.clone());
        let caller = (&key, session.as_str(), is_unattended);
        // The handler uses the request's `model` only for format validation.
        let _model = match request.get("model") {
            None => None,
            Some(Value::String(model)) if valid_capture_model(model) => Some(model.as_str()),
            _ => return invalid_params_error("capture model must be a provider/model string"),
        };
        // Text a transform admitted but has not yet stored is not drained
        // work yet, and the drain is not done either.
        if self
            .capture_memo
            .lock()
            .expect("capture memo mutex")
            .outstanding(&key.0)
            > 0
        {
            return self
                .native_capture
                .lock()
                .expect("native capture leases mutex")
                .end_of_drain(caller, None, json!({"state":"pending"}));
        }
        let Some(store) = self.store() else {
            return store_unavailable_error();
        };
        let mut nonce = [0_u8; 16];
        if getrandom::getrandom(&mut nonce).is_err() {
            return respond(json!({"state":"unavailable"}));
        }
        let token: String = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
        let decided = CancellationToken::new();
        let compact_references = {
            let mut state = self
                .native_capture
                .lock()
                .expect("native capture leases mutex");
            state
                .leases
                .retain(|_, lease| lease.plan.is_none() || lease.expires > Instant::now());
            // The harness of a route that is gone may be gone too, so its queue does not wait for
            // the lease to expire. It may be there still, so its lease is over only once this claim
            // gets work.
            let is_left_behind = state
                .leases
                .get(&key)
                .is_some_and(|lease| lease.plan.is_some() && lease.route.is_none());
            let displaced = is_left_behind
                .then(|| state.leases.remove(&key))
                .flatten()
                .map(|lease| Displaced {
                    lease: Box::new(lease),
                    decided: decided.clone(),
                });
            if state.leases.contains_key(&key) || state.leases.len() >= MAX_CAPTURE_WORKERS {
                return state.end_of_drain(caller, None, json!({"state":"pending"}));
            }
            state.leases.insert(
                key.clone(),
                NativeLease {
                    token: token.clone(),
                    session: session.clone(),
                    route: Some(channel),
                    expires: Instant::now() + LEASE_DURATION,
                    plan: None,
                    asked: [0; 32],
                    displaced,
                },
            );
            let compact = COMPACT_CAPTURE_REFERENCES;
            #[cfg(test)]
            let compact = state.compact_for_test.unwrap_or(compact);
            compact
        };
        let guard = LeaseGuard {
            state: Arc::clone(&self.native_capture),
            key,
            token: token.clone(),
            retained: false,
            decided: Some(decided),
        };
        let consent = self
            .capture_consent
            .for_session(&binding.config.session_keys);
        let last_restore = self.last_restore(&binding);
        let mut work = self.native_capture_work(store, binding);
        let wanted = Arc::new(AtomicBool::new(true));
        let _watch = DeliveryWatch(Arc::clone(&wanted));
        let state = Arc::clone(&self.native_capture);
        let met_opening = Arc::clone(met_opening);
        // The guard travels with the blocking work: a request future dropped
        // mid-claim keeps the reservation until that work has finished, and
        // the batch's model dispatch is recorded only once the work is
        // issued. A frozen plan the claim commits and the Kernel refuses
        // records its own dispatch during the claim and keeps it.
        kernel_routes::blocking(move || {
            let mut guard = guard;
            #[cfg(test)]
            {
                let preparing = state
                    .lock()
                    .expect("native capture leases mutex")
                    .preparing_for_test
                    .clone();
                if let Some(preparing) = preparing {
                    preparing();
                }
            }
            let word = consent.word();
            let Some(named) = word.models() else {
                return word.refusal();
            };
            work.keep_named_models(named);
            let (plan, prompt) = match work.claim(compact_references) {
                NextStep::Work(plan, prompt) => (*plan, prompt),
                NextStep::StoreOpening => {
                    met_opening.store(true, Ordering::Release);
                    return respond(work.left_waiting());
                }
                // A caller that went away, or whose drain failed, is told nothing, so its repeats
                // stay held.
                NextStep::Done(answer)
                    if !wanted.load(Ordering::Acquire) || answer["state"] == "store_failed" =>
                {
                    return respond(answer);
                }
                NextStep::Done(answer) => {
                    let looked = work.look_at_left(&guard.key, &session);
                    #[cfg(test)]
                    step_for_test(&state, "looked");
                    let mut state = state.lock().expect("native capture leases mutex");
                    // It can have gone away while the store was asked.
                    if !wanted.load(Ordering::Acquire) {
                        return respond(answer);
                    }
                    let caller = (&guard.key, &*session, is_unattended);
                    return state.end_of_drain(caller, looked, answer);
                }
            };
            if !wanted.load(Ordering::Acquire) {
                return respond(json!({"state":"pending"}));
            }
            // A reservation that lapsed during preparation issues nothing, so
            // it records nothing either.
            if !state
                .lock()
                .expect("native capture leases mutex")
                .leases
                .get(&guard.key)
                .is_some_and(|lease| lease.token == guard.token && lease.expires > Instant::now())
            {
                return respond(json!({"state":"stale"}));
            }
            // One dispatch for the whole batch or none: a source swept since
            // the queue was read leaves the others' counts untouched.
            // Issued work carries its own retry deadline, so a lease lost to a
            // restart is retried after the dispatch backoff, not at once.
            let now = now_ms();
            let jobs: Vec<_> = plan
                .jobs
                .iter()
                .map(|job| {
                    (
                        job.row(),
                        now.saturating_add(capture_retry_delay_ms(job.attempts)),
                    )
                })
                .collect();
            // A reading is no extraction attempt: it leaves the source's
            // dispatch count and backoff as they are, and its own issue
            // count bounds it ([`super::reading::MAX_READING_ISSUES`]). Its
            // source is read from the queue again here, so a source swept
            // or frozen since the claim read the queue is sent to no model.
            match plan.kind {
                PlanKind::Extraction => match work.store.begin_memory_capture_attempts(&jobs) {
                    Ok(true) => {}
                    Ok(false) => return respond(json!({"state":"pending"})),
                    Err(_) => return respond(json!({"state":"store_failed"})),
                },
                PlanKind::Reading | PlanKind::Changes => match work.awaits_extraction(&plan.jobs) {
                    Ok(true) => {}
                    Ok(false) => return respond(json!({"state":"pending"})),
                    Err(_) => return respond(json!({"state":"store_failed"})),
                },
            }
            let (system, max_output_tokens) = match plan.kind {
                PlanKind::Reading => (
                    super::reading::STATEMENT_READING_SYSTEM_PROMPT,
                    super::reading::READING_MAX_OUTPUT_TOKENS,
                ),
                PlanKind::Changes => (
                    super::reading::STATEMENT_CHANGE_SYSTEM_PROMPT,
                    super::reading::CHANGE_MAX_OUTPUT_TOKENS,
                ),
                PlanKind::Extraction => (CAPTURE_SYSTEM_PROMPT, 8192),
            };
            let mut response = json!({"state":"work", "lease":guard.token,
                "system":system,"prompt":prompt,
                "max_output_tokens":max_output_tokens,"max_output_bytes":MAX_CAPTURE_OUTPUT_BYTES,"max_duration_ms":90_000});
            let asked_prompt: [u8; 32] = {
                use sha2::Digest;
                sha2::Sha256::digest(prompt.as_bytes()).into()
            };
            if let Some(model) = &plan.model {
                response["model"] = json!(model);
            }
            // The claim and the record of the dispatch can each wait for another writer, so the user's file is asked behind
            // them. That can last as well, and meanwhile a drop, a deletion, a restore or its age can take a source out of the queue.
            // So the queue is asked behind the file, and the routes behind that, since an archive takes no source out. A wait
            // at either ends the word of the file. Nobody may wait for the batch any more by then.
            let word = consent.word();
            let asked = Instant::now();
            let is_permitted =
                (word.models()).is_some_and(|named| plan.is_permitted(named, &work.reading));
            let is_open;
            let unissued = {
                // None of them takes a source out while this lock is held, from the question to the queue until
                // the work is issued. So one of them has come ahead of both, or it comes behind both and cannot call it
                // back. The capture commit gate would do that too, but a publication or a deletion can hold it long.
                let _issuing = work.store.hold_unread_captures();
                let awaits =
                    is_permitted && work.awaits_extraction(&plan.jobs).unwrap_or(false);
                is_open = !last_restore.is_archived();
                let is_due = awaits && asked.elapsed() <= work.word_holds;
                let mut state = state.lock().expect("native capture leases mutex");
                let lease = (state.leases.get_mut(&guard.key)).filter(|lease| {
                    lease.token == guard.token && lease.expires > Instant::now()
                });
                match lease {
                    Some(lease) if is_due && is_open && wanted.load(Ordering::Acquire) => {
                        // The lease clock starts when work is issued, so the advertised
                        // execution window fits however long preparation waited.
                        lease.expires = Instant::now() + LEASE_DURATION;
                        // A reading counts as issued once its work is handed out.
                        let (kind, read) = (plan.kind, plan.jobs.first().map(|job| job.rowid));
                        lease.plan = Some(plan);
                        lease.asked = asked_prompt;
                        lease.displaced = None;
                        match (kind, read) {
                            (PlanKind::Reading, Some(rowid)) => state.readings.issue(rowid),
                            (PlanKind::Changes, Some(rowid)) => state.readings.issue_changes(rowid),
                            (PlanKind::Extraction, _) | (_, None) => {}
                        }
                        None
                    }
                    lease => Some((plan, lease.is_none())),
                }
            };
            // A batch that goes to nobody takes its record back: behind a no, for a model that the user has taken out
            // meanwhile, for a source that is gone, for an archived project, where the request was cancelled, and where its
            // lease lapsed.
            if let Some((plan, is_stale)) = unissued {
                if plan.kind == PlanKind::Extraction {
                    for job in &plan.jobs {
                        if let Err(error) = work.store.withdraw_memory_capture_attempt(job.row()) {
                            reportln!(
                                "daemon: a memory capture attempt that went to no model stays counted: {error}"
                            );
                        }
                    }
                }
                return if !word.is_yes() {
                    word.refusal()
                } else if !is_open {
                    respond(json!({"state":"disabled"}))
                } else if is_stale {
                    respond(json!({"state":"stale"}))
                } else {
                    respond(json!({"state":"pending"}))
                };
            }
            guard.retained = true;
            respond(response)
        })
        .await
        .unwrap_or_else(|_| {
            reportln!("daemon: native memory capture preparation failed: pool_unavailable");
            respond(json!({"state":"pending"}))
        })
    }

    pub(crate) async fn handle_native_capture_submit(
        &self,
        channel: RouteHandle,
        request: &Value,
    ) -> PreparedOutcome {
        let answer = self.settle_native_capture(channel, request).await;
        self.telling_of_given_up(answer, request)
    }

    /// Accepts only a matching, unexpired lease from the same project, harness,
    /// session, and principal where one is named. Model output remains an untrusted proposal.
    async fn settle_native_capture(
        &self,
        channel: RouteHandle,
        request: &Value,
    ) -> PreparedOutcome {
        let (session, binding) = match self.memory_capture_binding(
            channel,
            request,
            "memory.capture.submit",
            &["lease", "model", "output", "error", "unattended", "usage"],
        ) {
            Ok(bound) => bound,
            Err(error) => return error,
        };
        if is_unattended(request).is_none() {
            return unattended_refusal();
        }
        let Some(token) = request
            .get("lease")
            .and_then(Value::as_str)
            .filter(|token| {
                token.len() == 32
                    && token
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            })
        else {
            return invalid_params_error("native capture requires a lease token");
        };
        let output = request.get("output").and_then(Value::as_str);
        let error = request.get("error").and_then(Value::as_str);
        if request.get("output").is_some() != output.is_some()
            || request.get("error").is_some() != error.is_some()
            || !matches!(
                (output, error),
                (Some(_), None)
                    | (
                        None,
                        Some(
                            "cancelled" | "provider_unavailable" | "model_failed" | "output_limit"
                        )
                    )
            )
            || output.is_some_and(|text| text.len() > MAX_CAPTURE_OUTPUT_BYTES)
        {
            return invalid_params_error(
                "native capture requires bounded output or a recognized error",
            );
        }
        let key = (capture_project(&binding), binding.harness.clone());
        let (plan, asked) = loop {
            let decided = {
                let mut state = self
                    .native_capture
                    .lock()
                    .expect("native capture leases mutex");
                let Some(lease) = state.leases.get_mut(&key) else {
                    return respond(json!({"state":"stale"}));
                };
                if lease.is_held_by(token, &session) {
                    if output.is_some()
                        && lease.plan.as_ref().is_some_and(|plan| {
                            request.get("model") != plan.model.as_deref().map(Value::from).as_ref()
                        })
                    {
                        return invalid_params_error(
                            "native capture model does not match its lease",
                        );
                    }
                    let Some(plan) = lease.plan.take() else {
                        return respond(json!({"state":"pending"}));
                    };
                    break (plan, lease.asked);
                }
                match &lease.displaced {
                    Some(displaced) if displaced.lease.is_held_by(token, &session) => {
                        displaced.decided.clone()
                    }
                    _ => return respond(json!({"state":"stale"})),
                }
            };
            // Another claim looks for work in the place of this lease. The answer is stored once that
            // claim got none, and is stale where it got some; the two never run beside each other.
            tokio::select! {
                biased;
                () = self.cancel.cancelled() => return respond(json!({"state":"pending"})),
                () = decided.cancelled() => {}
            }
        };
        let guard = LeaseGuard {
            state: Arc::clone(&self.native_capture),
            key,
            token: token.into(),
            retained: false,
            decided: None,
        };
        let counted = self.count_harness_call(&binding, error, request.get("usage"));
        if !capture_enabled(&binding) {
            return respond(json!({"state":"disabled"}));
        }
        // The wait runs here, before the blocking hop that takes the capture
        // commit gate. A cancel returns with nothing recorded; the guard then
        // releases the lease and the jobs stay eligible.
        let Some(settlements) = self
            .capture_settlements(&binding, &plan, error.is_some())
            .await
        else {
            return respond(json!({"state":"pending"}));
        };
        let Some(store) = self.store() else {
            return store_unavailable_error();
        };
        let work = self.native_capture_work(store, binding);
        let output = output.map(str::to_owned);
        let error = error.map(str::to_owned);
        // A stale reply cannot publish against a successor: the reservation
        // outlives a dropped request future for as long as this work runs.
        let consent = self.capture_consent.clone();
        match kernel_routes::blocking(move || {
            let _guard = guard;
            // The model has answered, and nothing of the answer is kept behind a no.
            let word = consent.word();
            if !word.is_yes() {
                return word.refusal();
            }
            work.settle(
                plan,
                asked,
                output.as_deref(),
                error.as_deref(),
                &settlements,
                counted,
            )
        })
        .await
        {
            Ok(outcome) => outcome,
            // Nothing was recorded, so the jobs stay eligible for a later drain.
            Err(_) => respond(json!({"state":"store_failed"})),
        }
    }

    /// Counts the call that a harness ran itself, once for the submit that took its lease's plan: with the tally that
    /// the harness reports, or as a call without one. A cancelled call was given up. A plugin says
    /// `provider_unavailable` also where it sent no request, so that counts by its tally alone. A contract host counts
    /// its work on its own meter. Returns the call where the parser can still refuse its answer.
    fn count_harness_call(
        &self,
        binding: &SessionBinding,
        error: Option<&str>,
        usage: Option<&Value>,
    ) -> Option<Call> {
        let tally = usage.and_then(TokenUsage::from_wire);
        let is_call = match error {
            Some("cancelled") => false,
            Some("provider_unavailable") => tally.is_some(),
            _ => true,
        };
        if !is_call || binding.is_observational() {
            return None;
        }
        let project = binding.kernel_project.digest();
        let pending = (self.model_usage).prepare_project(project, ProjectKind::Extraction)?;
        let call = pending.observe(tally)?;
        if error == Some("output_limit") {
            call.refuse();
            return None;
        }
        Some(call)
    }
}

/// Counts the answer of `counted` as one that Eidnara could not use at all.
fn refuse(counted: Option<Call>) {
    if let Some(call) = counted {
        call.refuse();
    }
}

/// Gives the user's proposals that quote one paragraph written without spaces,
/// which is one statement whatever facts it holds, one quotation and one
/// category, so [`collapse_quotations`] freezes them as one memory. The
/// quotation is the paragraph without the whitespace around it. The category is
/// that of the first one that replaces a memory, which a correction shares with
/// what it corrects, or else that of the first. One that replaces another memory
/// keeps its own.
pub(super) fn unify_paragraphs(prose: &super::Prose<'_>, proposed: &mut [CapturedMemory]) {
    let whole: Vec<bool> = proposed
        .iter()
        .map(|memory| {
            super::speaks_for_user(memory)
                && super::is_unspaced(&memory.quote)
                && super::quotes_a_paragraph(prose, &memory.quote)
        })
        .collect();
    for index in (0..proposed.len()).filter(|&index| whole[index]) {
        let same = (0..proposed.len()).filter(|&other| {
            whole[other] && proposed[other].quote.trim() == proposed[index].quote.trim()
        });
        let leads = same.min_by_key(|&other| proposed[other].replaces.is_none());
        let lead = &proposed[leads.unwrap_or(index)];
        if proposed[index].replaces.is_none() || proposed[index].replaces == lead.replaces {
            proposed[index].category = lead.category.clone();
        }
        proposed[index].quote = proposed[index].quote.trim().to_owned();
    }
}

/// Gives proposals of one category that quote one sentence with and without
/// its closing mark ([`super::quotation_key`]) one of their quotations, so
/// [`collapse_quotations`] freezes them as one memory: one that is whole
/// statements before one that is not, then the longer. Proposals that replace
/// two different memories keep their own.
fn share_quotations(prose: &super::Prose<'_>, proposed: &mut [CapturedMemory]) {
    let rank = |quote: &str| {
        (
            super::quotes_whole_statements(prose, quote),
            quote.trim().len(),
        )
    };
    for index in 0..proposed.len() {
        let memory = &proposed[index];
        let shared = proposed
            .iter()
            .filter(|other| {
                other.quote != memory.quote
                    && other.category == memory.category
                    && super::quotation_key(&other.quote) == super::quotation_key(&memory.quote)
                    && (other.replaces.is_none()
                        || memory.replaces.is_none()
                        || other.replaces == memory.replaces)
            })
            .max_by_key(|other| rank(&other.quote))
            .filter(|other| rank(&other.quote) > rank(&memory.quote))
            .map(|other| other.quote.clone());
        if let Some(quote) = shared {
            proposed[index].quote = quote;
        }
    }
}

/// Memories of one source sharing a category and quotation freeze as one.
/// A replacement target survives the collapse so the correction it carries
/// is not lost; one quotation superseding two memories keeps one entry per
/// target, since a decision supersedes exactly one predecessor. The
/// collapsed memory is a duplicate only when every memory it joins names
/// the same duplicate target: a memory that names none carries a fact the
/// store does not hold, and that fact is written.
pub(super) fn collapse_quotations(
    attribution: &str,
    proposed: Vec<CapturedMemory>,
) -> Vec<CapturedMemory> {
    let mut memories: Vec<CapturedMemory> = Vec::new();
    for mut memory in proposed {
        memory.content = format!("{attribution}: {}", memory.quote);
        match memories.iter_mut().find(|kept| {
            kept.category == memory.category
                && kept.content == memory.content
                && (kept.replaces.is_none()
                    || memory.replaces.is_none()
                    || kept.replaces == memory.replaces)
        }) {
            Some(kept) => {
                // One quotation proposed under two classes is joined under
                // the one that holds longer, or under none when either
                // carries none. A run of joined sentences names its copy
                // by that class before this collapse ([`run_copy`]). A
                // user's joined memory is classed again by the contests it
                // keeps.
                kept.lifetime = joined_class(kept.lifetime, memory.lifetime);
                kept.speaker = super::joined_speaker(kept.speaker, memory.speaker);
                // A change a reading named keeps its judgement when a
                // proposal of the extractor quotes the same words.
                kept.stands_alone |= memory.stands_alone;
                if kept.replaces.is_none() && memory.replaces.is_some() {
                    kept.replaces = memory.replaces;
                    kept.also_replaces = memory.also_replaces;
                    kept.duplicate_of = None;
                } else if kept.duplicate_of != memory.duplicate_of {
                    kept.duplicate_of = None;
                }
                for target in memory.contests {
                    if !kept.contests.contains(&target) {
                        kept.contests.push(target);
                    }
                }
            }
            None => memories.push(memory),
        }
    }
    memories
}

/// Keeps for search ([`super::keep_for_search`]) each proposal of the same
/// words ([`super::quotation_key`]) as one that the user typed before a later
/// statement, whatever category or link it names. The words that one proposal
/// gives as the older side of a correction so stay out of the block. It runs
/// ahead of the widening, which leaves such a proposal as quoted, and again on
/// the widened quotations.
fn keep_late_words(proposed: &mut [CapturedMemory]) {
    let late: Vec<(String, String)> = proposed
        .iter()
        .filter_map(|memory| {
            let later = memory.typed_before.clone()?;
            Some((memory.quote.clone(), later))
        })
        .collect();
    for memory in proposed {
        let words = super::quotation_key(&memory.quote);
        let same = |(quote, _): &&(String, String)| super::quotation_key(quote) == words;
        if memory.typed_before.is_none()
            && let Some((_, later)) = late.iter().find(same)
        {
            super::keep_for_search(memory, later.clone());
        }
    }
}

/// Gives the class `request`, which settles no contest, to each memory of the
/// source at `index` that repeats word for word a contested statement which the
/// user stated behind it. It runs once each duplicate link of the source is made.
fn class_earlier_repeats(memories: &mut [CapturedMemory], plan: &NativePlan, index: usize) {
    for memory in memories {
        let repeats = |row: &ExistingCaptureMemory| {
            memory.duplicate_of.as_ref() == Some(&row.id)
                && row.contested
                && row.is_later_statement_for(&plan.messages[index])
                && super::statement_text(&row.content) == super::statement_text(&memory.content)
        };
        let withheld = plan.withheld.iter().flatten();
        if plan.existing.iter().chain(withheld).any(repeats) {
            memory.lifetime = Some(Lifetime::Request);
        }
    }
}

/// The repeats that the user message at `index` holds and that its answer, which brought no memory, passes over: a
/// memory for each stored statement of the user among the rows offered to its request whose words are whole sentences
/// of the message that read as statements ([`super::states_whole_sentences`]): the stored quotation as it stands,
/// and otherwise as [`super::statement_text`] compares a repeat, without its closing
/// marks. The statement is served as
/// approved, is not contested, and is one that the route's capture may change; work in progress counts where the message
/// holds its words alone, and the memory takes its class, for a commit that finds the plan approved no more. The memory
/// quotes the words and names the statement as its copy, so the commit judges it as a repeat that an answer names: it
/// writes no fact for it while the statement is served as approved, judges whether the message states the words and
/// whether the repeat is recorded as the statement's newest, and meets a conflict where a commit of the pass moved the
/// statement, so that the message is read again against the row that stands. `judged` holds the message's speaker
/// evidence: its proposals and the quotations settled as another source's or as nobody's
/// ([`super::CapturedMessage::evidence`]). Words that one of them gives to another speaker or to none are no repeat
/// of the user's.
fn held_repeats(
    plan: &NativePlan,
    index: usize,
    judged: [&[CapturedMemory]; 2],
) -> Vec<CapturedMemory> {
    let text = &plan.messages[index].text;
    let relayed = judged.map(|memories| super::Relayed::of(text, memories));
    let repeat = |row: &ExistingCaptureMemory| {
        let stored = super::after_user_label(&row.content)?.trim();
        let forms = [stored, super::statement_text(stored)];
        let quote = forms
            .into_iter()
            .find(|form| super::states_whole_sentences(text, form))?;
        let alone = super::statement_text(text) == super::statement_text(stored);
        let stands =
            row.automatic && row.can_replace && !row.contested && (alone || !row.current_work);
        let users = !relayed.iter().any(|relayed| relayed.quoted_by(quote));
        (stands && users && !quote.is_empty()).then(|| CapturedMemory {
            category: row.category.clone(),
            content: format!("{}: {quote}", super::USER_STATED),
            quote: quote.to_owned(),
            duplicate_of: Some(row.id.clone()),
            speaker: Some(super::Speaker::User),
            lifetime: row.current_work.then_some(Lifetime::CurrentWork),
            ..CapturedMemory::default()
        })
    };
    plan.existing.iter().filter_map(repeat).collect()
}

/// Settles the links of one source's memories after collapse and conversion
/// have joined or moved them, so the frozen plan names each target for one
/// purpose. A memory contests no memory it replaces, retires, or duplicates,
/// and names each contest once. A target some memory of the source replaces
/// or retires is contested by none of them, and a memory that only
/// duplicates such a target is dropped: its fact is the one the sibling
/// replaces. A duplicate of such a target that also contests other memories
/// is kept for its contests and written as its own memory. Each target is
/// contested by the first memory that names it.
///
/// Returns, for each memory kept, whether it is such a duplicate kept for
/// its contests; the batch pass drops it when it strips them, and so does
/// the freeze when a later message's commit moved what it contests.
pub(super) fn settle_links(memories: &mut Vec<CapturedMemory>) -> Vec<bool> {
    let removed: Vec<String> = memories
        .iter()
        .flat_map(|memory| memory.replaces.iter().chain(&memory.also_replaces))
        .cloned()
        .collect();
    let mut contested: Vec<String> = Vec::new();
    let mut kept_for_contests = Vec::new();
    memories.retain_mut(|memory| {
        let replaced_duplicate = memory
            .duplicate_of
            .as_ref()
            .is_some_and(|target| removed.contains(target));
        if replaced_duplicate {
            memory.duplicate_of = None;
        }
        let duplicate = memory.duplicate_of.clone();
        // Collapse and conversion can join the contests of several
        // proposals; the joined memory keeps the first
        // `MAX_CONTESTS_PER_MEMORY` it may name.
        let mut named = 0;
        memory.contests.retain(|target| {
            let kept = named < super::MAX_CONTESTS_PER_MEMORY
                && !removed.contains(target)
                && duplicate.as_ref() != Some(target)
                && !contested.contains(target);
            if kept {
                named += 1;
                contested.push(target.clone());
            }
            kept
        });
        let kept = !replaced_duplicate || !memory.contests.is_empty();
        if kept {
            kept_for_contests.push(replaced_duplicate);
        }
        kept
    });
    kept_for_contests
}

/// Those of `shared`, the rows that a named person's capture may not change,
/// that the user of a source contradicts, each beside the source's index. Only
/// a contest that the freeze keeps counts; the parse has cleared those of
/// others' words. The row stands, and its words are an old value to that person.
fn contradicted_rows(
    sources: &[(usize, &CaptureJob, super::CapturedMessage, bool)],
    proses: &[super::Prose<'_>],
    shared: &[&ExistingCaptureMemory],
) -> Vec<(usize, String)> {
    let mut contradicted = Vec::new();
    for (index, job, decision, _) in sources {
        let whole = super::states_whole_message(job);
        contradicted.extend(shared.iter().filter_map(|row| {
            let changes = |memory: &CapturedMemory| {
                memory.contests.contains(&row.id)
                    && super::is_user_source(job)
                    && (super::outlives_its_task(memory) || row.current_work)
                    && !super::asks(&memory.quote)
                    && keeps_contests(&proses[*index], whole, memory)
            };
            (decision.memories.iter().any(changes)).then(|| (*index, row.id.clone()))
        }));
    }
    contradicted
}

/// Whether a quotation of a user source is shown beside what it contests: whole
/// sentences, or the user's statement by a reading that it stands alone.
fn keeps_contests(prose: &super::Prose<'_>, states_whole: bool, memory: &CapturedMemory) -> bool {
    super::whole_sentences(prose, &memory.quote, true)
        || (memory.stands_alone && super::states_whole_statements(states_whole, prose, memory))
}

/// Takes the rows of `shared` ([`contradicted_rows`]) out of what answers for a
/// named person's own statements, once a source's links are settled. A statement
/// that names such a row, an approved statement, as its copy loses the link and is
/// looked up among the person's own records; a note that is not approved keeps the
/// link, which says beside what the statement was recorded. One that repeats a row whose words are an old value
/// (`is_old`) is dropped, as [`settle_links`] drops the repeat of a replaced row.
/// A repeat that no link names is one in the row's words, lead and delivery class.
/// Two repeats of an old value stay: a run that replaces a row, and one that contests
/// a row which is none of `shared`. A run that contests the row beside the repeat
/// holds the correction and is no repeat of it.
fn part_from_shared_rows(
    memories: &mut Vec<CapturedMemory>,
    shared: &[&ExistingCaptureMemory],
    stated: impl Fn(&CapturedMemory) -> bool,
    is_old: impl Fn(&str) -> bool,
) {
    memories.retain_mut(|memory| {
        if shared.is_empty() || !stated(memory) {
            return true;
        }
        // The words as capture stores them: the comparison takes off capture's label alone, and none that she typed.
        let label = super::quotation_attribution(memory.speaker);
        let said = format!("{label}: {}", memory.quote);
        // The class by which a copy is named ([`class_copy`]): a lasting rule is no repeat of work in progress,
        // whether the extractor or a reading calls it lasting.
        let work = super::has_eligible_lifetime(memory)
            .then_some(memory.lifetime == Some(Lifetime::CurrentWork));
        let repeats = |row: &&&ExistingCaptureMemory| {
            let held = (row.content.as_str(), row.lead.as_deref());
            let linked = memory.duplicate_of.as_ref() == Some(&row.id);
            let same = || super::is_same_statement(held, &said, memory.lead.as_deref());
            !memory.contests.contains(&row.id)
                && (linked || (matches_delivery_class(work, row.current_work) && same()))
        };
        // Both are read ahead of the link's removal: the settlement marks an old clause by its link alone.
        let old = shared
            .iter()
            .filter(|row| is_old(&row.id))
            .any(|row| repeats(&row));
        let is_shared = |id: &String| shared.iter().any(|row| row.id == *id);
        let corrects = memory.replaces.is_some() || !memory.contests.iter().all(is_shared);
        let approved = |id: &String| shared.iter().any(|row| row.automatic && row.id == *id);
        memory.duplicate_of.take_if(|id| approved(id));
        !old || corrects
    });
}

/// The answer for one source with each further target restored that the
/// release of unsupported targets dropped for an earlier source's claim
/// ([`super::CapturedMessage::given_way`]), beside the targets restored.
/// A target is restored to the memory that replaces the target it was
/// named beside, once, and only where no memory of the source claims it.
/// `None` and no target when none is restored.
fn given_way_targets(
    decision: &super::CapturedMessage,
) -> (Option<super::CapturedMessage>, Vec<String>) {
    let mut restored = decision.clone();
    let mut targets = Vec::new();
    for (primary, further) in &decision.given_way {
        if restored
            .memories
            .iter()
            .any(|memory| claimed_rows(memory).contains(further))
        {
            continue;
        }
        let replacing = restored
            .memories
            .iter_mut()
            .find(|memory| memory.replaces.as_ref() == Some(primary));
        if let Some(memory) = replacing {
            memory.also_replaces.push(further.clone());
            targets.push(further.clone());
        }
    }
    ((!targets.is_empty()).then_some(restored), targets)
}

/// Settles the contests of one batch across its sources, after each source
/// settled its own links. A target any source of the batch replaces or
/// retires is contested by none of them, so the replacement commits against
/// the row the plan named. A target is contested by the first source that
/// names it, so two sources leave one record on it. A memory its source
/// kept only for its contests (see [`settle_links`]) is dropped when this
/// pass strips them; every other memory is still written.
///
/// Returns, for each source, the targets it gave way on: those whose
/// contest it lost to another source's replacement or retirement.
pub(super) fn settle_batch_contests(
    batch: &mut [(Vec<CapturedMemory>, Vec<bool>)],
) -> Vec<Vec<String>> {
    let removed: Vec<String> = batch
        .iter()
        .flat_map(|(memories, _)| memories)
        .flat_map(|memory| memory.replaces.iter().chain(&memory.also_replaces))
        .cloned()
        .collect();
    let mut contested: Vec<String> = Vec::new();
    batch
        .iter_mut()
        .map(|(memories, kept_for_contests)| {
            let yielded = settle_source_contests(memories, kept_for_contests, &removed, &contested);
            contested.extend(memories.iter().flat_map(|memory| memory.contests.clone()));
            yielded
        })
        .collect()
}

/// Settles the contests of one source of a batch: a memory contests no
/// target of `removed` and none of `contested`, the targets other sources
/// contest. A memory its source kept only for its contests
/// (`kept_for_contests`, see [`settle_links`]) is dropped when this strips
/// them, and `kept_for_contests` then holds the flags of the memories kept.
///
/// Returns the targets whose contest `removed` stripped.
fn settle_source_contests(
    memories: &mut Vec<CapturedMemory>,
    kept_for_contests: &mut Vec<bool>,
    removed: &[String],
    contested: &[String],
) -> Vec<String> {
    let mut yielded = Vec::new();
    let mut flags = std::mem::take(kept_for_contests).into_iter();
    memories.retain_mut(|memory| {
        memory.contests.retain(|target| {
            if removed.contains(target) {
                yielded.push(target.clone());
                return false;
            }
            !contested.contains(target)
        });
        let flag = flags.next().unwrap_or(false);
        let kept = !(flag && memory.contests.is_empty());
        kept_for_contests.extend(kept.then_some(flag));
        kept
    });
    yielded
}

/// The rows a memory replaces or retires.
fn claimed_rows(memory: &CapturedMemory) -> Vec<String> {
    let mut rows = memory.also_replaces.clone();
    rows.extend(memory.replaces.clone());
    rows
}

/// The position in `waiting` of the source that freezes next, of sources
/// given as indexes into `gave_way` and `repeats`: the targets each gave way
/// on, and the rows it repeats. Sources freeze in
/// message order, but a source that gave way on a target follows each
/// waiting source whose links (`claims`) claim the target, unless a plan of
/// the pass committed it (`committed`) or both name it in their own links and
/// gave way on it, the other with no retirement (`restores`) this one lacks:
/// two sources that restore it, or two whose contests of it gave way, do not
/// wait on one another. A repeat follows each earlier waiting source whose
/// links claim its row and no later one, also where its own source gave way
/// on that row, unless a plan of the pass committed the row. The walk reaches
/// all the earliest
/// waiting one waits on, through all their claims, and takes the earliest
/// that waits on none, else the earliest of the cycle its first claims reach.
fn next_source(
    waiting: &[usize],
    gave_way: &[Vec<String>],
    repeats: &[Vec<String>],
    claims: &[Vec<String>],
    restores: &[Vec<String>],
    committed: &[String],
) -> usize {
    let blockers = |at: usize| {
        let source = waiting[at];
        (0..waiting.len()).filter(move |&by| {
            let other = waiting[by];
            let lacks = |t: &String| restores[other].contains(t) && !restores[source].contains(t);
            let restored =
                |t: &String| claims[source].contains(t) && gave_way[other].contains(t) && !lacks(t);
            let open = |t: &String| claims[other].contains(t) && !committed.contains(t);
            let ceded = (gave_way[source].iter()).any(|t| open(t) && !restored(t));
            by != at && (ceded || (other < source && repeats[source].iter().any(open)))
        })
    };
    let mut reached = vec![0];
    for step in 0.. {
        let Some(&at) = reached.get(step) else { break };
        let waits: Vec<usize> = blockers(at).filter(|by| !reached.contains(by)).collect();
        reached.extend(waits);
    }
    let free = (reached.into_iter()).filter(|&at| blockers(at).next().is_none());
    if let Some(at) = free.min() {
        return at;
    }
    let (mut at, mut seen) = (0, Vec::new());
    while let Some(by) = blockers(at).next().filter(|_| !seen.contains(&at)) {
        seen.push(at);
        at = by;
    }
    let entered = (seen.iter().position(|&member| member == at)).unwrap_or(seen.len());
    seen[entered..].iter().copied().min().unwrap_or(at)
}

/// Whether the dispatch about to be issued is the source's last attempt:
/// a model or output failure of it would be the source's third or sixth
/// recorded one, which pauses it, or its ninth, which abandons it.
pub(super) fn is_last_attempt(job: &CaptureJob) -> bool {
    job.failures_since_pause() + 1 == memory_store::memory_capture::MAX_CAPTURE_FAILURES
}

/// The stored rows a request keeps at the stage of two.
const MAX_KEPT_ROWS: usize = 8;
/// The bytes of the contents of those rows together.
const MAX_KEPT_BYTES: usize = 4096;

/// Parts `selected` into the rows a correction can name, kept in their order
/// inside [`MAX_KEPT_ROWS`] and [`MAX_KEPT_BYTES`], and all others. A row
/// that does not fit is left out alone; a smaller one behind it is kept.
fn keep_replaceable(
    selected: Vec<ExistingCaptureMemory>,
) -> (Vec<ExistingCaptureMemory>, Vec<ExistingCaptureMemory>) {
    let (mut kept, mut room) = (0, MAX_KEPT_BYTES);
    selected.into_iter().partition(|row| {
        let keeps = row.can_replace && kept < MAX_KEPT_ROWS && row.content.len() <= room;
        if keeps {
            kept += 1;
            room -= row.content.len();
        }
        keeps
    })
}

/// Widens each cut quotation of a user message to the whole sentence that
/// holds it, so the stored statement keeps a lead-in, a negation, or a
/// condition the extractor left out (see [`super::widened_statements`]).
/// `evidence` holds the quotations settled as another source's or as
/// nobody's that are no memory ([`super::CapturedMessage::evidence`]),
/// which no sentence a quotation widens to may hold.
fn widen_cut_quotations(
    prose: &super::Prose<'_>,
    proposed: &mut [CapturedMemory],
    evidence: &[CapturedMemory],
    repeated_parts: &mut Vec<RepeatPart>,
) {
    let widened = super::widened_with_evidence(prose, proposed, evidence);
    for (memory, statement) in proposed.iter_mut().zip(widened) {
        if let Some(statement) = statement {
            if let Some(target) = &memory.duplicate_of {
                repeated_parts.extend(RepeatPart::of_expansion(&memory.quote, statement, target));
            }
            memory.quote = statement.to_owned();
        }
    }
}

impl CaptureWork {
    fn project(&self) -> String {
        self.reader.reader_key()
    }

    /// Leaves of the models that the route was opened with those that the user's file still names, in their order. A
    /// statement reading whose own model is gone is asked of the chain, and one that the file turns off is asked of
    /// nobody, as is a change reading. With no model left a plugin's queue waits for a session that was opened behind the change.
    /// An observational route has no model to leave, and gets no extraction either where the file turns the summarizer off.
    fn keep_named_models(&mut self, named: &CaptureModels) {
        self.runs_its_own &= named.permit_a_hosts_own();
        self.models.retain(|model| named.permits(model));
        let (reads, reads_changes) = named.readings();
        self.reading.enabled &= reads;
        self.reading.changes &= reads_changes;
        (self.reading.model).take_if(|model| !named.permits_reading(model));
    }

    /// Whether what waits in the project is all for others: nobody gets a source of another harness, and a session that
    /// keeps to its own sources ([`SessionBinding::capture_keeps_to`]) gets none of those that are kept for another one.
    fn waits_for_others_alone(&self) -> bool {
        let harness = &self.binding.harness;
        let keeps_to = self.binding.capture_keeps_to();
        let waits = (self.store).memory_capture_waits_for(&self.project(), harness, keeps_to);
        !waits.unwrap_or(true)
    }

    /// Says in `answer` since when the oldest unread source of this queue waits, and nothing of the other queues.
    fn date_what_waits(&self, answer: &mut Value) {
        let queue = (self.store).unprepared_in_queue(&self.project(), &self.binding.harness);
        if let Ok((_, Some(oldest))) = queue {
            answer["oldest_unread_at_ms"] = json!(oldest);
        }
    }

    /// Each memory that `session` is to be told of as left standing, with the row that it stands under now, if any. A
    /// contest and its settlement write a rule again on the approval that it has, and a statement that replaces a rule
    /// has an approval of its own, so the live row behind a memory is that memory where the two rest on one approval.
    /// None where the store does not answer in time.
    fn look_at_left(&self, key: &LeaseKey, session: &str) -> Option<Standing> {
        let native = self.native.lock().expect("native capture leases mutex");
        let is_left = |held: &&HeldId| {
            held.member == "not_replaced" && held.key == *key && held.session == session
        };
        let left = native.held.iter().filter(is_left);
        let left: Vec<String> = left.map(|held| held.memory.clone()).collect();
        drop(native);
        let kernel = (self.kernel.kernel_store().ok()).filter(|_| !left.is_empty())?;
        let deadline = Instant::now() + super::STATEMENT_SCAN;
        let budget = kernel::applicability::EvalBudget::new(Some(deadline), Arc::default());
        let looked = kernel.preview_within_budget(&budget, |preview| {
            let approval = |id: &str| {
                let own = preview.subject_admission(id)?;
                Ok(own.and_then(|(_, record)| record))
            };
            let mut looked = HashMap::new();
            for id in left {
                let row = match super::live_successor(preview, &self.reader, &id)? {
                    super::Successor::Live(row) if super::approved(preview, &row)? => Some(row),
                    _ => None,
                };
                let stands = match row {
                    Some(row) if row != id => {
                        let own = approval(&row)?;
                        (own.is_some() && own == approval(&id)?).then_some(row)
                    }
                    row => row,
                };
                looked.insert(id, stands);
            }
            Ok(looked)
        });
        looked.ok().map(|(_, looked)| looked)
    }

    fn claim(&self, compact_references: bool) -> NextStep {
        match self.next_native_plan(compact_references) {
            Err(STORE_OPENING) => NextStep::StoreOpening,
            Ok(Some((plan, prompt))) => NextStep::Work(Box::new(plan), prompt),
            Ok(None) => NextStep::Done(match self.store.memory_capture_status(&self.project()) {
                Ok(status) => {
                    // One condition answers `ready` and starts the judging
                    // of the project's lasting rows: the queue is drained.
                    let drained = status.pending == 0;
                    if drained {
                        self.judge_drained();
                    }
                    // For what waits for others alone this session has nothing to come back for.
                    let is_done = drained || self.waits_for_others_alone();
                    let mut answer = json!({"state":if is_done { "ready" } else { "pending" },
                        "pending":status.pending,"failed":status.failed,"completed":status.completed});
                    // Without a chain no plugin's session reads what waits, and the store drops it by its age. A session
                    // whose models the user has taken out leaves it to the next one, and is no such case. The wire asks
                    // for the date by the chain alone, so an observational route, whose host reads without one, has it too.
                    if self.binding.config.model_chain.is_empty() {
                        self.date_what_waits(&mut answer);
                    }
                    answer
                }
                Err(_) => json!({"state":"store_failed"}),
            }),
            Err(code) => {
                reportln!("daemon: native memory capture preparation failed: {code}");
                NextStep::Done(if code == "store_failed" {
                    json!({"state": "store_failed"})
                } else {
                    self.left_waiting()
                })
            }
        }
    }

    /// `pending` with what the queue holds, for a claim that read the queue and prepared nothing of it.
    fn left_waiting(&self) -> Value {
        let Ok(status) = self.store.memory_capture_status(&self.project()) else {
            return json!({"state":"store_failed"});
        };
        let mut answer = json!({"state":"pending", "pending":status.pending,
            "failed":status.failed, "completed":status.completed});
        if self.binding.config.model_chain.is_empty() {
            self.date_what_waits(&mut answer);
        }
        answer
    }

    fn settle(
        &self,
        plan: NativePlan,
        asked: [u8; 32],
        output: Option<&str>,
        error: Option<&str>,
        settlements: &JobSettlements,
        counted: Option<Call>,
    ) -> PreparedOutcome {
        let now = now_ms();
        match plan.kind {
            // A reading that answered, or whose model failed, is settled:
            // the reply is `processed`, and the next work is another
            // reading of the batch or, once each is settled, their
            // extraction. A cancelled request or an unavailable provider
            // leaves the reading to be issued again, and the reply is
            // `pending`.
            PlanKind::Reading => {
                return respond(match self.record_reading(&plan, output, error, counted) {
                    Ok(true) => json!({"state":"processed"}),
                    Ok(false) => json!({"state":"pending"}),
                    Err(_) => json!({"state":"store_failed"}),
                });
            }
            PlanKind::Changes => {
                return respond(match self.record_changes(&plan, output, error, counted) {
                    Ok(true) => json!({"state":"processed"}),
                    Ok(false) => json!({"state":"pending"}),
                    Err(_) => json!({"state":"store_failed"}),
                });
            }
            PlanKind::Extraction => {}
        }
        if let Some(error) = error {
            for job in &plan.jobs {
                let failed = self.store.fail_memory_capture(
                    job.row(),
                    error,
                    // Every dispatch backs off, cancellation included, so a
                    // claim/cancel loop cannot spin the store.
                    now.saturating_add(capture_retry_delay_ms(job.attempts)),
                    // Both stand in `GIVEN_UP_ERRORS`, as each code here does that can end a source.
                    matches!(error, "model_failed" | "output_limit"),
                    now,
                );
                match failed {
                    Ok(true) => super::report_abandoned_source(error),
                    Ok(false) => {}
                    Err(_) => return respond(json!({"state":"store_failed"})),
                }
            }
            if error == "provider_unavailable" && self.rest_behind_silence(&plan.jobs, now).is_err()
            {
                return respond(json!({"state":"store_failed"}));
            }
            let mut answer = json!({"state":"pending"});
            // Such a failure abandons no source, so its text is kept and tried again until it expires.
            if error == "provider_unavailable" {
                self.date_what_waits(&mut answer);
            }
            return respond(answer);
        }
        // An unrecorded store error would leave these jobs immediately eligible again.
        let jobs = plan.jobs.clone();
        let offered = plan.offered_as();
        let output = output.unwrap_or_default();
        match self.accept_native_output(plan, output, now, settlements, counted) {
            Ok(answered) => {
                self.end_doubtful_rests(&answered, now);
                if self.plan_again_steps() > 0
                    && let Err(code) = self.plan_again_from_the_answer(
                        &jobs,
                        (asked, offered),
                        output,
                        settlements,
                        now,
                    )
                {
                    reportln!("daemon: native memory capture plan not made again: {code}");
                }
                respond(json!({"state":"processed"}))
            }
            Err(code) => {
                reportln!("daemon: native memory capture submission failed: {code}");
                if self.failed(&jobs, "store_failed", now).is_err() {
                    return respond(json!({"state":"store_failed"}));
                }
                respond(json!({"state":"pending"}))
            }
        }
    }

    /// [`PLAN_AGAIN_STEPS`], as this work's state has it.
    fn plan_again_steps(&self) -> u8 {
        #[cfg(test)]
        if let Some(steps) = (self.native.lock())
            .expect("native capture leases mutex")
            .plan_again_steps_for_test
        {
            return steps;
        }
        PLAN_AGAIN_STEPS
    }

    /// A prototype of the outside seat h493 ([`PLAN_AGAIN_STEPS`]). `jobs` are the sources of a request that the
    /// host's model answered with `output`; `asked` is the digest of that request's prompt, and beside it stand the
    /// rows that it offered by their place. The sources among them whose plans a conflict at the commit released are
    /// planned again from that answer where a step allows it, and the host is charged no second call. In every other
    /// case they wait for their next extraction, as without this. It runs once for a submission, so a plan that
    /// meets a conflict again is released, and the plan count bounds it as it bounds every plan.
    fn plan_again_from_the_answer(
        &self,
        jobs: &[CaptureJob],
        (asked, offered): ([u8; 32], Option<Vec<OfferedRow>>),
        output: &str,
        settlements: &JobSettlements,
        now: i64,
    ) -> Result<(), &'static str> {
        let steps = self.plan_again_steps();
        let released = std::mem::take(
            &mut *(self.released.lock()).unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        let released_plan = |job: &CaptureJob| released.iter().find(|(row, _)| *row == job.rowid);
        // Where each released source stood in the answered request.
        let places: Vec<usize> = (0..jobs.len())
            .filter(|&at| released_plan(&jobs[at]).is_some())
            .collect();
        let is_whole = places.len() == jobs.len();
        if places.is_empty() || (!is_whole && steps < 3) {
            return Ok(());
        }
        let again: Vec<CaptureJob> = places.iter().map(|&at| jobs[at].clone()).collect();
        // The rows that the released plans named, and `None` where one of the plans cannot be read.
        let held_to: Option<Vec<String>> = (again.iter())
            .map(|job| released_plan(job).and_then(|(_, named)| named.clone()))
            .collect::<Option<Vec<_>>>()
            .map(|named| named.concat());
        let (stage, compact) = {
            let state = self.native.lock().expect("native capture leases mutex");
            let compact = COMPACT_CAPTURE_REFERENCES;
            #[cfg(test)]
            let compact = state.compact_for_test.unwrap_or(compact);
            (state.unanswered.stage(&again[0]), compact)
        };
        let model = self.model_at(stage)?;
        let sources = again.len();
        let Some((mut plan, prompt)) = self.extraction_request(again, stage, model, compact)?
        else {
            return Ok(());
        };
        if plan.jobs.len() != sources {
            return Ok(());
        }
        let next: [u8; 32] = {
            use sha2::Digest;
            sha2::Sha256::digest(prompt.as_bytes()).into()
        };
        if is_whole && next == asked {
            return self
                .accept_native_output(plan, output, now, settlements, None)
                .map(|_| ());
        }
        let Some(offered) = offered.filter(|_| steps >= 2) else {
            return Ok(());
        };
        if is_whole && let Some(names) = plan.names_as_offered(&offered) {
            plan.reference_ids = ReferenceIds::Ordinals(names);
            return self
                .accept_native_output(plan, output, now, settlements, None)
                .map(|_| ());
        }
        let Some(held_to) = held_to.filter(|_| steps >= 3) else {
            return Ok(());
        };
        let Some((names, output)) = plan.answer_for(&places, &offered, &held_to, output) else {
            return Ok(());
        };
        plan.reference_ids = ReferenceIds::Ordinals(names);
        self.accept_native_output(plan, &output, now, settlements, None)
            .map(|_| ())
    }

    /// Moves the stage of each of `jobs`, whose extraction got no answer, and pauses those of them that rest now
    /// ([`unanswered`]).
    fn rest_behind_silence(&self, jobs: &[CaptureJob], now: i64) -> Result<(), MemoryStoreError> {
        let queue = self.unanswered_queue();
        let resting = {
            let mut state = self.native.lock().expect("native capture leases mutex");
            state.unanswered.note_silence(queue, jobs, now)
        };
        for (job, until_ms) in resting {
            self.store.pause_memory_capture(job.row(), until_ms)?;
        }
        // One whose session was deleted while the call was out has been let go of ahead of this.
        for job in jobs {
            if !self.store.memory_capture_awaits_extraction(job.row())? {
                let mut state = self.native.lock().expect("native capture leases mutex");
                state.unanswered.forget(job.rowid);
            }
        }
        Ok(())
    }

    /// A model has answered for the sources of the rows `answered`, so each rest of another one that an outage can have
    /// brought ends. One that the store does not end goes on, and the next answer ends it.
    fn end_doubtful_rests(&self, answered: &[i64], now: i64) {
        let queue = self.unanswered_queue();
        let ended = {
            let mut state = self.native.lock().expect("native capture leases mutex");
            state.unanswered.note_answer(queue, answered, now)
        };
        let project = self.project();
        for rest in ended {
            let row = memory_store::memory_capture::CaptureRow {
                project: &project,
                job_id: &rest.job_id,
                rowid: rest.rowid,
            };
            let has_ended = self.store.end_memory_capture_pause(row, rest.until_ms);
            if has_ended.is_err() {
                let mut state = self.native.lock().expect("native capture leases mutex");
                state.unanswered.owe(&rest);
                reportln!(
                    "daemon: native memory capture: a source goes on resting behind an outage"
                );
            }
        }
    }

    /// Whether every job of `jobs` is still queued and awaits extraction,
    /// whenever its next attempt is due.
    fn awaits_extraction(&self, jobs: &[CaptureJob]) -> Result<bool, MemoryStoreError> {
        for job in jobs {
            if !self.store.memory_capture_awaits_extraction(job.row())? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// The key of this work's queue among the held readings.
    fn reading_queue(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        self.project().hash(&mut hasher);
        self.binding.harness.hash(&mut hasher);
        hasher.finish()
    }

    /// The key under which the sources of this work that got no answer stand beside those that were answered: its queue,
    /// and on an observational route its session of that queue. The caller of such a route runs the work on a model of
    /// its own, so an answer that one session's caller got says nothing of what another session's caller can reach.
    fn unanswered_queue(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let queue = self.reading_queue();
        if !self.binding.is_observational() {
            return queue;
        }
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        (queue, &self.binding.session).hash(&mut hasher);
        hasher.finish()
    }

    /// Records the answer of a statement reading for its source. An
    /// unusable answer and a model failure record a reading that names no
    /// statement, so the statement reading adds nothing to the source's
    /// extraction. A cancelled request or an unavailable provider
    /// records nothing, and the reading is issued again within its issue
    /// count. An answer for a source that no longer awaits extraction is
    /// dropped.
    ///
    /// Returns whether the reading is settled, or the store's error when
    /// the source's state cannot be read.
    fn record_reading(
        &self,
        plan: &NativePlan,
        output: Option<&str>,
        error: Option<&str>,
        counted: Option<Call>,
    ) -> Result<bool, MemoryStoreError> {
        let Some(job) = plan.jobs.first() else {
            return Ok(true);
        };
        let statements = match (output, error) {
            (Some(output), _) => super::reading::parse_reading(output, &job.text)
                .inspect_err(|reason| {
                    reportln!("daemon: statement reading rejected: {reason}");
                    refuse(counted);
                })
                .unwrap_or_default(),
            (None, Some(code @ ("model_failed" | "output_limit"))) => {
                reportln!("daemon: statement reading failed: {code}");
                Vec::new()
            }
            (None, _) => return Ok(false),
        };
        if self.awaits_extraction(&plan.jobs)? {
            self.native
                .lock()
                .expect("native capture leases mutex")
                .readings
                .record(job.rowid, statements);
        }
        Ok(true)
    }

    /// Settles a source's change reading with the answer of its request.
    /// An unusable answer and a model failure settle it with no change: the
    /// source's read statements are delivered as read. A cancelled request
    /// or an unavailable provider settles nothing, and the change reading
    /// is issued again within its issue count. An answer for a source that
    /// no longer awaits extraction is dropped.
    ///
    /// Returns whether the change reading is settled, or the store's error
    /// when the source's state cannot be read.
    fn record_changes(
        &self,
        plan: &NativePlan,
        output: Option<&str>,
        error: Option<&str>,
        counted: Option<Call>,
    ) -> Result<bool, MemoryStoreError> {
        let Some(job) = plan.jobs.first() else {
            return Ok(true);
        };
        let changes = match (output, error) {
            (Some(output), _) => super::reading::parse_changes(output, &job.text, &plan.existing)
                .inspect_err(|reason| {
                    reportln!("daemon: change reading rejected: {reason}");
                    refuse(counted);
                })
                .unwrap_or_default(),
            (None, Some(code @ ("model_failed" | "output_limit"))) => {
                reportln!("daemon: change reading failed: {code}");
                Vec::new()
            }
            (None, _) => return Ok(false),
        };
        if self.awaits_extraction(&plan.jobs)? {
            self.native
                .lock()
                .expect("native capture leases mutex")
                .readings
                .settle_changes(job.rowid, changes);
        }
        Ok(true)
    }

    /// Whether each of `jobs` goes behind the other sources. Behind a start of the daemon the store stands in for the
    /// ends without an answer that were noted before it.
    fn recall_and_ask_if_all_go_behind(&self, jobs: &[CaptureJob]) -> Result<bool, &'static str> {
        let mut got_no_answer = Vec::new();
        for job in jobs {
            let has_forgotten = {
                let state = self.native.lock().expect("native capture leases mutex");
                state.unanswered.has_forgotten(job)
            };
            if has_forgotten
                && (self.store.last_extraction_got_no_answer(job.row()))
                    .map_err(|_| "store_failed")?
            {
                got_no_answer.push(job.rowid);
            }
        }
        let mut state = self.native.lock().expect("native capture leases mutex");
        let unanswered = &mut state.unanswered;
        unanswered.recall(self.unanswered_queue(), jobs, &got_no_answer, now_ms());
        Ok(jobs.iter().all(|job| unanswered.goes_behind(job)))
    }

    /// The first window of the sources behind `window` that do not go behind the others. The rest of the queue is listed
    /// once, without its texts.
    fn others_behind(
        &self,
        window: &[CaptureJob],
        session: Option<&str>,
    ) -> Result<Vec<CaptureJob>, &'static str> {
        let Some(last) = window.last() else {
            return Ok(Vec::new());
        };
        let (project, harness, now) = (self.project(), &self.binding.harness, now_ms());
        let ripe = (self.store)
            .ripe_memory_capture_sources_behind(&project, harness, now, session, last.rowid)
            .map_err(|_| "store_failed")?;
        let others: Vec<_> = {
            let state = self.native.lock().expect("native capture leases mutex");
            let is_other = |ripe: &&RipeSource| !state.unanswered.would_go_behind(ripe);
            ripe.iter()
                .filter(is_other)
                .map(|ripe| ripe.rowid)
                .collect()
        };
        if others.is_empty() {
            return Ok(Vec::new());
        }
        let others = (self.store)
            .pending_memory_captures_of(&project, harness, now, &others)
            .map_err(|_| "store_failed")?;
        self.recall_and_ask_if_all_go_behind(&others)?;
        Ok(others)
    }

    /// The model of the chain that a request at the failure stage `stage`
    /// names, or none where the chain is empty. A member of the chain that no
    /// request can name gives way to the first, with a report, since it is
    /// never asked.
    fn model_at(&self, stage: u32) -> Result<Option<String>, &'static str> {
        let models = &self.models;
        if models.is_empty() {
            return Ok(None);
        }
        let next = stage as usize % models.len();
        let mut model = &models[next];
        if !valid_capture_model(model) {
            model = &models[0];
            if !valid_capture_model(model) {
                return Err("invalid_model_configuration");
            }
            reportln!(
                "daemon: native memory capture: model {} of the chain is no provider/model, so no request names it",
                next + 1
            );
        }
        Ok(Some(model.clone()))
    }

    fn next_native_plan(
        &self,
        compact_references: bool,
    ) -> Result<Option<(NativePlan, String)>, &'static str> {
        let project = self.project();
        let session = self.binding.capture_keeps_to();
        let (harness, now) = (&self.binding.harness, now_ms());
        let had = (self.store)
            .cap_memory_capture_pauses(&project, harness, now)
            .map_err(|_| "store_failed")?;
        if !had.is_empty() {
            let mut state = self.native.lock().expect("native capture leases mutex");
            state.unanswered.note_capped_pauses(&had, now);
        }
        let jobs = self
            .store
            .pending_memory_captures_for(&project, harness, now, session)
            .map_err(|_| "store_failed")?;
        // Once the held readings are at a bound, the slots of this queue's
        // sources that left the queue with no completion are released.
        if self.reading.enabled
            && self
                .native
                .lock()
                .expect("native capture leases mutex")
                .readings
                .crowded()
        {
            let queued: std::collections::HashSet<i64> = self
                .store
                .queued_memory_capture_rowids(&project, &self.binding.harness)
                .map_err(|_| "store_failed")?
                .into_iter()
                .collect();
            self.native
                .lock()
                .expect("native capture leases mutex")
                .readings
                .reclaim(self.reading_queue(), &|rowid| queued.contains(&rowid));
        }
        let mut unprepared = Vec::new();
        // The frozen plans share one budget, so a busy Kernel writer delays
        // the extraction window by that budget at most. A plan the budget
        // does not reach stays ripe for the next call.
        let budget = Instant::now() + self.plan_commit_budget;
        // While the store opens they are left for the claim behind that, which has the whole budget then.
        let is_opening = self.kernel.state() == kernel_routes::KernelState::Starting;
        let leaves_plans = is_opening && jobs.iter().any(|job| job.prepared.is_some());
        let nothing_new = if leaves_plans {
            Err(STORE_OPENING)
        } else {
            Ok(None)
        };
        for job in jobs {
            if job.prepared.is_none() {
                unprepared.push(job);
            } else if !is_opening && Instant::now() < budget {
                // A replayed plan reads its session's record without waiting.
                let settlement = super::cite::settlement_key(&job)
                    .map_or(SettlementOutcome::Settled, |key| {
                        self.source_capture.settlement_now(&key)
                    });
                let deadline = budget.min(Instant::now() + self.commit_wait);
                self.publish_or_recover(&job, settlement, deadline)?;
            }
        }
        if unprepared.is_empty() {
            return nothing_new;
        }
        // Only the configured summarizer chain reads captured text. An empty
        // chain leaves unprepared sources queued, but for those of an
        // observational route, whose host reads them unless the user has turned
        // the summarizer off. `claim` reports `pending` when the store reports
        // pending work.
        if self.models.is_empty() && !self.runs_its_own {
            return nothing_new;
        }
        // A source that goes behind the others waits while there are any, so such
        // sources come to be the oldest and can fill the window. Then a window of
        // the others takes its place.
        if self.recall_and_ask_if_all_go_behind(&unprepared)? {
            let others = self.others_behind(&unprepared, session)?;
            if !others.is_empty() {
                unprepared = others;
            }
        }
        // The model and the request shape follow the head's failures since its
        // last pause and its ends without an answer ([`unanswered`]); a batch
        // shares both, so it holds only sources at the head's stage. The rest
        // wait for the next drain call rather than skipping their own primary
        // attempt.
        let stage = {
            let state = self.native.lock().expect("native capture leases mutex");
            let unanswered = &state.unanswered;
            // One that goes behind the others joins none of them either.
            let turn = |job: &CaptureJob| (unanswered.goes_behind(job), unanswered.stage(job));
            unprepared.sort_by_key(|job| turn(job).0);
            let first = turn(&unprepared[0]);
            unprepared.retain(|job| turn(job) == first);
            first.1
        };
        // A provider that stops an answer judges the whole request, so a
        // failure bounds the next one. After one failure the head source
        // leaves its batch: the sources that failed beside it keep
        // their place in the queue and are each extracted alone by a later
        // call. After two, its prompt keeps only the stored rows a correction
        // can name, inside a bound ([`keep_replaceable`]). The
        // third failure pauses the source, and the pause ends at a batch
        // unless the source has ends without an answer counted, or a request
        // that was out when the clock was set back failed meanwhile; the
        // ninth of all abandons it.
        if stage >= 1 {
            unprepared.truncate(1);
        }
        // A batch stands in the order of arrival, whoever leads it.
        unprepared.sort_by_key(|job| job.rowid);
        let model = self.model_at(stage)?;
        // Each user message held whole is read for its standing statements
        // before it is extracted, one message per request.
        if self.reading.enabled {
            let queue = self.reading_queue();
            let mut state = self.native.lock().expect("native capture leases mutex");
            for job in &unprepared {
                if !super::states_whole_message(job)
                    || state.readings.settled(job.rowid)
                    // A source that finds no slot is extracted on the
                    // extractor's proposals alone.
                    || !state
                        .readings
                        .reserve(job.rowid, queue, &session_in(&job.project, &job.session_id))
                {
                    continue;
                }
                let prompt = super::reading::render_reading_prompt(&job.text);
                // So is a message whose reading request would pass the
                // prompt ceiling.
                if prompt.len() > MAX_NATIVE_PROMPT_BYTES {
                    state.readings.record(job.rowid, Vec::new());
                    continue;
                }
                let model = self.reading.model.clone().or(model);
                return Ok(Some((
                    NativePlan {
                        reference_ids: ReferenceIds::Canonical,
                        jobs: vec![job.clone()],
                        messages: Vec::new(),
                        existing: Vec::new(),
                        withheld: None,
                        model,
                        kind: PlanKind::Reading,
                        last_attempt: Vec::new(),
                        read: Vec::new(),
                    },
                    prompt,
                )));
            }
            drop(state);
            // Each such message is then read beside the statements the
            // project delivers, for the words that change one of them, in
            // a request of its own.
            if self.reading.changes {
                let awaits = |job: &CaptureJob| {
                    super::states_whole_message(job)
                        && self
                            .native
                            .lock()
                            .expect("native capture leases mutex")
                            .readings
                            .awaits_changes(job.rowid)
                };
                for job in unprepared.iter().filter(|job| awaits(job)) {
                    let delivered = super::reading::change_candidates(self.existing_memories(
                        &messages_for(std::slice::from_ref(job)),
                        std::slice::from_ref(job),
                    )?);
                    let prompt = super::reading::render_change_prompt(&job.text, &delivered);
                    // A message with no delivered statement to compare
                    // with, and one whose request would pass the prompt
                    // ceiling, has no change reading.
                    if delivered.is_empty() || prompt.len() > MAX_NATIVE_PROMPT_BYTES {
                        self.native
                            .lock()
                            .expect("native capture leases mutex")
                            .readings
                            .settle_changes(job.rowid, Vec::new());
                        continue;
                    }
                    let model = self.reading.model.clone().or(model);
                    return Ok(Some((
                        NativePlan {
                            reference_ids: ReferenceIds::Canonical,
                            jobs: vec![job.clone()],
                            messages: Vec::new(),
                            existing: delivered,
                            withheld: None,
                            model,
                            kind: PlanKind::Changes,
                            last_attempt: Vec::new(),
                            read: Vec::new(),
                        },
                        prompt,
                    )));
                }
            }
        }
        self.extraction_request(unprepared, stage, model, compact_references)
    }

    /// The extraction request of `unprepared`, sources of one `stage` in the order of their arrival, for `model`: its
    /// plan and its prompt, made from the project's rows as they stand now.
    fn extraction_request(
        &self,
        mut unprepared: Vec<CaptureJob>,
        stage: u32,
        model: Option<String>,
        compact_references: bool,
    ) -> Result<Option<(NativePlan, String)>, &'static str> {
        let mut messages = messages_for(&unprepared);
        let mut existing = self.existing_memories(&messages, &unprepared)?;
        let mut withheld = None;
        if stage >= 2 {
            let (kept, mut left_out) = keep_replaceable(existing);
            existing = kept;
            // A row that a named person's capture may not change answers for none of the person's words.
            left_out.retain(|row| row.can_replace || self.reader.principal().is_none());
            withheld = Some(left_out);
        }
        let prompt = loop {
            let prompt = render_capture_prompt_with_existing(&messages, &existing)?;
            if prompt.len() <= MAX_NATIVE_PROMPT_BYTES {
                break prompt;
            }
            if let Some(row) = existing.pop() {
                if let Some(withheld) = &mut withheld {
                    // A dropped row keeps its place ahead of the other rows
                    // a copy is looked for among.
                    withheld.insert(0, row);
                }
            } else {
                if let [job] = unprepared.as_mut_slice() {
                    // Alone and still too large, this source can never be
                    // prepared. Recording the dispatch and a model failure
                    // moves it off the queue head on the same allowance any
                    // other unusable source consumes, instead of re-selecting
                    // it forever ahead of every later source.
                    self.store
                        .begin_memory_capture_attempt(job.row(), now_ms())
                        .map_err(|_| "store_failed")?;
                    job.attempts += 1;
                    self.failed(std::slice::from_ref(job), "source_too_large", now_ms())?;
                    return Err("source_too_large");
                }
                unprepared.pop();
                messages = messages_for(&unprepared);
            }
        };
        // The statements a reading named apply while the statement reading
        // is on for the route that extracts the source. A change applies
        // when the extraction carries the statement it names, as a row a
        // change may name: the candidates were read for this plan, so a
        // statement the project has since replaced or hidden is none. A
        // statement has one successor: when a source's change replaces a
        // statement, every change an earlier source of the batch makes to
        // that statement, a replacement or a narrowing, is left out. A
        // change whose words are no statement of the user's replaces
        // nothing, so it leaves no earlier one out.
        let read = if self.reading.enabled {
            let state = self.native.lock().expect("native capture leases mutex");
            let mut replaced: Vec<String> = Vec::new();
            let mut read: Vec<Vec<CapturedMemory>> = unprepared
                .iter()
                .rev()
                .map(|job| {
                    let carried = |target: &str| {
                        !replaced.iter().any(|claimed| claimed == target)
                            && existing
                                .iter()
                                .any(|row| row.id == target && super::reading::can_change(row))
                    };
                    let statements = state.readings.statements(
                        job.rowid,
                        &job.text,
                        self.reading
                            .changes
                            .then_some(&carried as &dyn Fn(&str) -> bool),
                    );
                    let prose = super::Prose::of(&job.text);
                    let states_whole = super::states_whole_message(job);
                    replaced.extend(statements.iter().filter_map(|statement| {
                        let target = statement.replaces.as_ref()?;
                        super::states_whole_statements(states_whole, &prose, statement)
                            .then(|| target.clone())
                    }));
                    statements
                })
                .collect();
            read.reverse();
            read
        } else {
            vec![Vec::new(); unprepared.len()]
        };
        let last_attempt = unprepared.iter().map(is_last_attempt).collect();
        // `read` names link targets by canonical id, and `ReferenceIds::parse`
        // maps offered names alone back to canonical ids, so a batch whose read
        // statements set `replaces`, `also_replaces`, `duplicate_of` or
        // `contests` is offered canonical ids.
        let linked = read.iter().flatten().any(|statement| {
            statement.replaces.is_some()
                || !statement.also_replaces.is_empty()
                || statement.duplicate_of.is_some()
                || !statement.contests.is_empty()
        });
        let (reference_ids, prompt) =
            ReferenceIds::offer(compact_references && !linked, &messages, &existing, prompt);
        Ok(Some((
            NativePlan {
                reference_ids,
                jobs: unprepared,
                messages,
                existing,
                withheld,
                model,
                kind: PlanKind::Extraction,
                last_attempt,
                read,
            },
            prompt,
        )))
    }

    /// Returns the rows of the sources that the answer could be read for.
    fn accept_native_output(
        &self,
        mut plan: NativePlan,
        output: &str,
        now: i64,
        settlements: &JobSettlements,
        counted: Option<Call>,
    ) -> Result<Vec<i64>, &'static str> {
        // The queue is read as it stands at the answer: a message can have entered or left it since the claim.
        for rows in std::iter::once(&mut plan.existing).chain(&mut plan.withheld) {
            self.place_statements(rows, &plan.messages, &plan.jobs)?;
        }
        // If `states` rejects a quotation that has standing, its approved
        // replacement targets become contest candidates.
        let proses: Vec<super::Prose<'_>> = plan
            .jobs
            .iter()
            .map(|job| super::Prose::of(&job.text))
            .collect();
        let states = |index: usize, memory: &CapturedMemory| {
            let (job, prose) = (&plan.jobs[index], &proses[index]);
            super::states_whole_statements(super::states_whole_message(job), prose, memory)
        };
        let read = |index: usize| plan.read.get(index).cloned().unwrap_or_default();
        let decisions = match plan.reference_ids.parse(
            output,
            &plan.messages,
            &plan.existing,
            &states,
            &read,
            &|index| plan.last_attempt.get(index).copied().unwrap_or(false),
        ) {
            Ok(decisions) => decisions,
            Err(reason) => {
                refuse(counted);
                reportln!("daemon: native memory capture output rejected: {reason}");
                self.failed(&plan.jobs, "extraction_failed", now)?;
                return Ok(Vec::new());
            }
        };
        let answered: Vec<i64> = (plan.jobs.iter().zip(&decisions))
            .filter(|(_, decision)| decision.is_ok())
            .map(|(job, _)| job.rowid)
            .collect();
        if answered.is_empty() {
            refuse(counted);
        }
        // One read per submission, so every plan it freezes names one HEAD.
        let head = observe_head(self.binding.kernel_project.root());
        self.freeze_and_publish(&plan, &proses, decisions, &head, settlements, now)?;
        Ok(answered)
    }

    /// Settles the answer's links across the sources that are still queued,
    /// then freezes a plan for each and publishes it, one source after the
    /// other, so a source that gave way freezes behind the outcome of the claim
    /// it gave way to. It holds no gate: a source that leaves the queue
    /// after it settled gets no plan; a source that gave way to its claim then
    /// keeps its own contest or retirement, and a contest it held as the first
    /// to name a target is stored nowhere. The batch shares one budget; a plan
    /// the budget does not reach stays frozen for the next drain's plan window.
    fn freeze_and_publish(
        &self,
        plan: &NativePlan,
        proses: &[super::Prose<'_>],
        decisions: Vec<Result<super::CapturedMessage, &'static str>>,
        head: &FrozenHead,
        settlements: &JobSettlements,
        now: i64,
    ) -> Result<(), &'static str> {
        // Each source's memories are settled first, then the batch's
        // contests across sources, and only then is any plan frozen. A
        // source whose further target an earlier source's claim holds is
        // prepared once more with that target restored
        // ([`given_way_targets`]), for publication to freeze when no plan
        // it commits claims the target. Those own links are settled when the
        // source freezes, once the restored targets that still stand are
        // known, so a memory that duplicates one of them is kept.
        let mut accepted = Vec::new();
        let mut settled = Vec::new();
        let mut reads = Vec::new();
        let (mut sources, mut gave_way) = (Vec::new(), Vec::new());
        for (index, (job, decision)) in plan.jobs.iter().zip(decisions).enumerate() {
            // A source that left the queue since its dispatch, by a deletion or an
            // expiry, settles nothing: a contest or a replacement it took would be
            // taken from the others and stored nowhere.
            if !self
                .awaits_extraction(std::slice::from_ref(job))
                .map_err(|_| "store_failed")?
            {
                continue;
            }
            let mut decision = match decision {
                Ok(decision) => decision,
                Err(reason) => {
                    reportln!("daemon: native memory capture source rejected: {reason}");
                    self.failed(std::slice::from_ref(job), "extraction_failed", now)?;
                    continue;
                }
            };
            (self.native.lock())
                .expect("native capture leases mutex")
                .hold_unlinked(job, std::mem::take(&mut decision.unlinked));
            let (restored, targets) = given_way_targets(&decision);
            sources.push((index, job, decision, false));
            sources.extend(restored.map(|restored| (index, job, restored, true)));
            gave_way.push(targets);
        }
        // The rows a source of this batch names as replaced or retired, of those
        // that are still in the queue. A sentence beside such a change mostly
        // gives the old value in other words.
        let corrected: std::collections::HashSet<String> = (sources.iter())
            .flat_map(|(_, _, decision, _)| &decision.memories)
            .flat_map(|memory| memory.replaces.iter().chain(&memory.also_replaces))
            .cloned()
            .collect();
        let by_name = self.reader.principal().is_some();
        let shared = plan
            .existing
            .iter()
            .filter(|row| by_name && !row.can_replace);
        let shared: Vec<_> = shared.collect();
        // The listed rows as a statement of this route may name them as its copy. A row of the workspace is no
        // approved copy of a named person's words: it answers for none of them ([`part_from_shared_rows`]).
        let copies: Vec<_> = (plan.existing.iter())
            .map(|row| ExistingCaptureMemory {
                automatic: row.automatic && !shared.iter().any(|held| held.id == row.id),
                ..row.clone()
            })
            .collect();
        let contradicted = contradicted_rows(&sources, proses, &shared);
        let mut own = Vec::new();
        for (index, job, decision, restored) in sources {
            let user_source = super::is_user_source(job);
            let attribution = if user_source {
                USER_STATED
            } else {
                super::ASSISTANT_REPORTED
            };
            let prose = &proses[index];
            let states_whole = super::states_whole_message(job);
            // The statements a reading named wait until every link and
            // class of the extractor's proposals is final
            // ([`join_read_statements`]), so those proposals are widened,
            // collapsed and settled as they are with the reading off, but for
            // the copies, the contests of a memory's own words and the rules
            // it gives way to at the stage of two (`judged`, below). A change a
            // reading named carries a link and is settled among the
            // proposals.
            let evidence = decision.evidence;
            let mut repeated_parts = decision.repeated_parts;
            // Words of a fence, a tag block or a wrapped file alone have no
            // settled speaker, whatever the model named, and are stored as text
            // the user relays.
            let mut memories = decision.memories;
            if user_source {
                for memory in &mut memories {
                    if !prose.holds_in_user_prose(&memory.quote) {
                        memory.speaker = None;
                    }
                }
            }
            // The repeats that the daemon adds where the source freezes no memory, judged here, where the
            // message's speaker evidence stands.
            let unnamed = match states_whole {
                true => held_repeats(plan, index, [&memories, &evidence]),
                false => Vec::new(),
            };
            let (mut read, mut proposed): (Vec<_>, Vec<_>) = memories
                .into_iter()
                .partition(|memory| memory.stands_alone && !super::keeps_quotation(memory));
            keep_late_words(&mut proposed);
            if user_source && !super::cite::is_hashed_source_id(&job.message_id) {
                widen_cut_quotations(prose, &mut proposed, &evidence, &mut repeated_parts);
                unify_paragraphs(prose, &mut proposed);
                keep_late_words(&mut proposed);
            }
            share_quotations(prose, &mut proposed);
            // The categories and quotations of the extractor's proposals. A
            // memory with one of them takes part in the placing of failure
            // lines, as it does with the readings off; a change that no
            // proposal of the extractor shares its text with takes none.
            let extracted: Vec<(String, String)> = proposed
                .iter()
                .filter(|memory| !memory.stands_alone)
                .map(|memory| (memory.category.clone(), memory.quote.clone()))
                .collect();
            let approved_target = |target: &str| {
                plan.existing
                    .iter()
                    .find(|row| row.automatic && row.id == target)
            };
            // A collapse can clear the delivery link when members disagree.
            // Keep each approved row they originally named for the chronology check.
            let repeats: Vec<_> = proposed
                .iter()
                .filter_map(|memory| {
                    let target = approved_target(memory.duplicate_of.as_deref()?)?;
                    Some((
                        memory.category.clone(),
                        super::quotation_key(&memory.quote).to_owned(),
                        target,
                    ))
                })
                .collect();
            let repeated_parts: Vec<_> = repeated_parts
                .into_iter()
                .filter_map(|part| {
                    let target = approved_target(&part.target)?;
                    Some((part, target))
                })
                .collect();
            // The stored text is the attributed quotation, so two facts citing
            // one clause collapse here; the parse-time check saw the model's
            // paraphrases, which can differ.
            let mut memories = collapse_quotations(attribution, proposed);
            // A quotation of a user source is the user's statement only
            // under the speaker the collapse joined; any other is stored as
            // text the user relays ([`super::quotation_attribution`]).
            if user_source {
                for memory in &mut memories {
                    let label = super::quotation_attribution(memory.speaker);
                    memory.content = format!("{label}: {}", memory.quote);
                }
            }
            // A user's contest shows whole sentences of the user's message
            // beside the statement, such as a question or a correction in a
            // sentence after a colon. A colon can introduce another
            // author's words, so the excerpt may be reported text, and
            // keeping the contest approves the quotation as no statement.
            // A clause cut out of a sentence can say the opposite of that
            // sentence and contests nothing.
            if user_source {
                for memory in &mut memories {
                    if !memory.contests.is_empty() && !keeps_contests(prose, states_whole, memory) {
                        memory.contests.clear();
                    }
                }
            }
            let is_old =
                |id: &str| (contradicted.iter()).any(|(by, row)| *by >= index && row == id);
            let mut written_beside = Vec::new();
            // Each memory as it is judged. At the stage of two it is as the
            // join gives it, with its standing, lead and class, once the links
            // that go are gone: one to another text as its copy, and the
            // extractor's contest of a row in the memory's own words. At the
            // earlier stages it is judged as it is.
            let mut judged = memories.clone();
            if let Some(withheld) = &plan.withheld {
                for memory in &mut judged {
                    let is_other = |id: &String| {
                        approved_target(id).map(|row| {
                            let lead = memory.lead.as_deref();
                            super::is_another_approved_text(row, &memory.content, lead)
                        })
                    };
                    memory.duplicate_of.take_if(|id| is_other(id) == Some(true));
                    if !memory.stands_alone {
                        memory.contests.retain(|id| is_other(id) != Some(false));
                    }
                }
                judged = join_read_statements(
                    &job.text,
                    states_whole,
                    prose,
                    judged,
                    read.clone(),
                    [copies.as_slice(), withheld],
                    &[],
                );
            }
            let mut settle_repeat = |memory: &mut CapturedMemory,
                                     joined: &CapturedMemory,
                                     reading,
                                     outlives| {
                // A run can itself carry the replacement of the old value.
                if memory.replaces.is_some() {
                    return true;
                }
                let key = super::quotation_key(&memory.quote);
                let named = repeats
                    .iter()
                    .filter_map(|(category, quote, row)| {
                        (quote == key && (reading || *category == memory.category)).then_some(*row)
                    })
                    .chain(repeated_parts.iter().filter_map(|(part, row)| {
                        (reading && part.original == key).then_some(*row)
                    }));
                // The whole can say the opposite of the linked part. That part is not evidence
                // about the class of the whole, or of a separate quotation naming the same row.
                let is_part = |row: &ExistingCaptureMemory| {
                    repeated_parts
                        .iter()
                        .any(|(part, target)| part.expanded == key && target.id == row.id)
                };
                let has_named = named.clone().next().is_some();
                let stated = has_named && super::user_stated(states_whole, prose, joined);
                let different = named.filter(|row| {
                    (stated || is_part(row))
                        && super::is_another_approved_text(
                            row,
                            &joined.content,
                            joined.lead.as_deref(),
                        )
                });
                if different.clone().next().is_some() {
                    if let Some(copy) = plan.selected_copy(states_whole, prose, joined) {
                        memory.duplicate_of = Some(copy);
                        memory.lifetime = joined.lifetime;
                        return true;
                    }
                    let stands = outlives || super::outlives_its_task(joined);
                    if let Some(held) = different.clone().find(|row| {
                        let gives_way = (!stands && !is_part(row)) || corrected.contains(&row.id);
                        stated && (is_old(&row.id) || (!row.contested && gives_way))
                    }) {
                        memory.duplicate_of = Some(held.id.clone());
                        return false;
                    }
                    if stated {
                        written_beside.extend(
                            different
                                .filter(|row| !row.contested)
                                .map(|row| row.id.clone()),
                        );
                    }
                    memory.duplicate_of = None;
                } else if !reading
                    && (memory
                        .duplicate_of
                        .as_deref()
                        .is_some_and(|id| approved_target(id).is_none())
                        || (memory.duplicate_of.is_none() && stated))
                    && let Some(copy) = plan.selected_copy(states_whole, prose, joined)
                {
                    // The named copy can be an unapproved note, or the collapse can lose the link.
                    memory.duplicate_of = Some(copy);
                }
                true
            };
            for (memory, joined) in memories.iter_mut().zip(&judged) {
                let mut outlives = false;
                if plan.withheld.is_some() {
                    // Words that a reading of the memory's category calls
                    // lasting give way to no rule of another text for the
                    // memory's own class. An old value still goes.
                    outlives = read.iter().any(|said| {
                        said.quote == memory.quote
                            && said.category == memory.category
                            && super::outlives_its_task(said)
                    });
                    // A statement contests no row that holds its own words.
                    // The contest goes before the links are settled, so it
                    // takes the row from no other memory and gives work in
                    // progress no class. A change keeps its contest in the
                    // join and has the lead that it gives it; any other memory
                    // gets one only once this contest is gone.
                    let lead = if memory.stands_alone {
                        &joined.lead
                    } else {
                        &memory.lead
                    };
                    memory.contests.retain(|id| {
                        let row = approved_target(id);
                        super::approved_copy(row, &memory.content, lead.as_deref()).is_none()
                    });
                }
                settle_repeat(memory, joined, false, outlives);
            }
            // A reading of the same words under another category must not write
            // the old value the extractor just suppressed.
            if !repeats.is_empty() || !repeated_parts.is_empty() {
                read.retain_mut(|statement| {
                    let label = super::quotation_attribution(statement.speaker);
                    statement.content = format!("{label}: {}", statement.quote);
                    settle_repeat(statement, &statement.clone(), true, true)
                });
            }
            let whole = |memory: &CapturedMemory| {
                super::states_whole_statements(states_whole, prose, memory)
            };
            part_from_shared_rows(&mut memories, &shared, whole, is_old);
            part_from_shared_rows(&mut read, &shared, whole, is_old);
            written_beside.sort_unstable();
            written_beside.dedup();
            if restored {
                *own.last_mut().expect("the source settled as validated") = memories;
                continue;
            }
            own.push(memories.clone());
            let kept_for_contests = settle_links(&mut memories);
            accepted.push((index, job.clone()));
            settled.push((memories, kept_for_contests));
            reads.push((read, extracted, written_beside, unnamed));
        }
        for (targets, contests) in gave_way.iter_mut().zip(settle_batch_contests(&mut settled)) {
            targets.extend(contests);
        }
        // The user's setting as it stands at this submission decides for
        // every plan it freezes, whichever session sent the source and
        // whatever this route's settings held when it was bound.
        let pasted_text = self.pasted_text.enabled();
        let budget = Instant::now() + self.plan_commit_budget;
        // The rows the plans frozen so far replace or retire, in the order
        // they commit, each beside its source. Publication supersedes such a row, so a later
        // source's statement that repeats it names no copy and adds
        // nothing. A source whose plan the store did not freeze adds none.
        // A row an earlier plan only contests or names as its copy may
        // stay as it is, so a later statement still names it, and
        // publication judges that link as it judges an extractor's.
        let mut changed: Vec<(usize, String)> = Vec::new();
        // A source that gave way on a target freezes after the sources that
        // claim it ([`next_source`]). Where a plan committed in the pass or
        // a source still to freeze claims each such target, it freezes as
        // the batch settled it. Otherwise it is settled again from its own
        // links against those claims and the earlier contests, and keeps its
        // contest or its retirement; behind a claim the gate or the budget
        // left frozen, or one frozen behind such a claim, it waits for the
        // later drains, which attempt each as it falls due. A source still to
        // freeze claims such a target only in a cycle of claims; its
        // validated claim stands, and so does a retirement it restores that
        // the source freezing does not restore too, so the cycle settles in
        // one pass, and the change given up here is not kept if that source
        // is then refused.
        let rows = |settlements: &[(Vec<CapturedMemory>, Vec<bool>)],
                    of: fn(&CapturedMemory) -> Vec<String>|
         -> Vec<Vec<String>> {
            let of_source = |(memories, _): &(Vec<CapturedMemory>, Vec<bool>)| {
                memories.iter().flat_map(of).collect()
            };
            settlements.iter().map(of_source).collect()
        };
        // `restores` holds each row a source's own links replace or retire, its batch claims
        // (`claimed`) among them. Those, its repeats of rows earlier sources claim or contest
        // where the row is an approved statement, and such contests that gave way order it; its
        // batch claims and the retirements it alone restores stand for sources that freeze first.
        let approved =
            |row: &String| (plan.existing.iter()).any(|known| known.id == *row && known.automatic);
        let (claimed, named) = (
            rows(&settled, claimed_rows),
            rows(&settled, |memory| memory.contests.clone()),
        );
        let restores: Vec<Vec<String>> = (own.iter())
            .map(|memories| memories.iter().flat_map(claimed_rows).collect())
            .collect();
        let mut claims = restores.clone();
        for ((rows, contests), gave_way) in claims.iter_mut().zip(&named).zip(&gave_way) {
            let contests = contests.iter().chain(gave_way);
            rows.extend(contests.filter(|row| approved(row)).cloned());
        }
        let mut repeats = vec![Vec::new(); settled.len()];
        for (at, (memories, _)) in settled.iter().enumerate() {
            // A source repeats the rows its plan would name as copies: those its
            // memories name and those of the statements a reading named that
            // join them ([`join_read_statements`]), a row it claims left out.
            let (index, job) = &accepted[at];
            let whole = super::states_whole_message(job);
            let (prose, read) = (&proses[*index], reads[at].0.clone());
            let rows = [copies.as_slice(), &[]];
            let joined = join_read_statements(
                &job.text,
                whole,
                prose,
                memories.clone(),
                read,
                rows,
                &claimed[at],
            );
            repeats[at].extend(joined.into_iter().filter_map(|memory| memory.duplicate_of));
        }
        let mut sources: Vec<_> = (accepted.into_iter().zip(settled).zip(reads))
            .zip(own.into_iter().zip(&gave_way))
            .map(Some)
            .collect();
        let mut waiting: Vec<usize> = (0..sources.len()).collect();
        let [mut committed, mut contested, mut kept]: [Vec<String>; 3] = Default::default();
        // Each row a completed plan's commit moved (replaced, retired or
        // rewrote) or contests, beside the index of its source.
        let mut moved: Vec<(usize, String)> = Vec::new();
        // The first error a publication returned. Its source is read as held;
        // the sources behind it are still frozen, with no publication, and the
        // error is returned last, for the caller to record on each of them.
        let mut failed = None;
        while !waiting.is_empty() {
            let next = next_source(
                &waiting, &gave_way, &repeats, &claims, &restores, &committed,
            );
            let at = waiting.remove(next);
            let (
                (
                    ((index, mut job), (batch, flags)),
                    (read, extracted, mut written_beside, unnamed),
                ),
                (own, gave_way),
            ) = sources[at].take().expect("each source freezes once");
            let mut standing = committed.clone();
            for &by in &waiting {
                let stands =
                    |row: &&String| claimed[by].contains(row) || !restores[at].contains(row);
                standing.extend(restores[by].iter().filter(stands).cloned());
            }
            let (mut quoted, flags) = if gave_way.iter().all(|target| standing.contains(target)) {
                (batch, flags)
            } else {
                let mut memories = own;
                // A target it gave way on stays given up where a claim of it
                // stands; a contest that never gave way is kept and meets the
                // move of its row at publication.
                let ceded: Vec<String> = (gave_way.iter().filter(|row| standing.contains(row)))
                    .cloned()
                    .collect();
                for memory in &mut memories {
                    memory.also_replaces.retain(|row| !ceded.contains(row));
                }
                let mut flags = settle_links(&mut memories);
                let earlier = contested.iter().chain(named[..at].iter().flatten());
                let earlier: Vec<String> = earlier.cloned().collect();
                settle_source_contests(&mut memories, &mut flags, &ceded, &earlier);
                (memories, flags)
            };
            // A memory that only repeats a row a plan of a later message
            // committed ahead of it moved repeats
            // a value that moved, as in [`settle_links`], where the row is an
            // approved statement: a repeat writes nothing beside one, and a
            // contest moves no other row. One that also contests keeps its link;
            // a repeat of another row that moved keeps a user's words as a fact, and
            // a contest of a row such a plan moved is dropped, with a memory its
            // source kept only for its contests when none is left.
            let user = super::is_user_source(&job);
            let mut flags = flags.into_iter();
            quoted.retain_mut(|memory| {
                let later =
                    |row: &String| (moved.iter()).any(|(by, moved)| *by > at && moved == row);
                memory.contests.retain(|target| !later(target));
                let moved_row = (memory.duplicate_of.as_ref()).is_some_and(later);
                let words = user && memory.speaker == Some(super::Speaker::User);
                memory
                    .duplicate_of
                    .take_if(|row| moved_row && words && !approved(row));
                let for_contests =
                    flags.next().unwrap_or(false) || (moved_row && memory.duplicate_of.is_some());
                !(for_contests && memory.contests.is_empty())
            });
            // Work in progress takes its class from the contests it is frozen
            // with, behind the last strip. A class changes nothing on a memory
            // of an assistant source, which keeps the class its proposal carried.
            if user {
                super::class_contesting_work(&mut quoted, &plan.existing, by_name);
            }
            let waits = gave_way.iter().any(|target| kept.contains(target));
            // A statement a reading named adds nothing when the row that
            // holds it word for word is one this source or an earlier source's
            // frozen plan replaces or retires, or one a later message's
            // committed plan moved, by a contest among its ways: its words are
            // the ones that change settles.
            let links = |memory: &CapturedMemory| {
                memory
                    .replaces
                    .iter()
                    .chain(&memory.also_replaces)
                    .cloned()
                    .collect::<Vec<_>>()
            };
            let settled_rows: Vec<String> = (changed.iter().filter(|(by, _)| *by < at))
                .chain(moved.iter().filter(|(by, _)| *by > at))
                .map(|(_, row)| row.clone())
                .chain(quoted.iter().flat_map(links))
                .collect();
            // Failure lines are placed among the memories the extractor's
            // proposals settled into, as with the readings off. A change a
            // reading named frames and takes no line unless a proposal of
            // the extractor stores the same text.
            let competes = |memory: &CapturedMemory| {
                !memory.stands_alone
                    || extracted.iter().any(|(category, quote)| {
                        *category == memory.category && *quote == memory.quote
                    })
            };
            let mut lined: Vec<CapturedMemory> = quoted
                .iter()
                .filter(|memory| competes(memory))
                .cloned()
                .collect();
            failure_evidence::attach(&job.text, &mut lined);
            let mut lined = lined.into_iter();
            let mut memories: Vec<CapturedMemory> = quoted
                .iter()
                .map(|memory| {
                    competes(memory)
                        .then(|| lined.next())
                        .flatten()
                        .unwrap_or_else(|| memory.clone())
                })
                .collect();
            let attached = keep_statement_text(&job, &proses[index], &quoted, &mut memories);
            // A source at the stage of two names no target its prompt left
            // out. Its memory that names no `duplicate_of` or `replaces`, and
            // whose frozen text a selected row served automatically holds
            // word for word, names that row, and publication judges the link
            // like one the extractor named. The links are then settled again,
            // so one that only repeats a row a sibling replaces is dropped.
            // A memory that gained failure lines the row lacks names none, and
            // neither does one kept for search ([`super::keep_for_search`]):
            // a plan that links it is refused.
            // A statement eligible for approval names a row of its own
            // delivery class ([`copy_of_class`]). The class and the lead are
            // those that the join gives the memory, so the join runs once to
            // tell them and once more behind the mark.
            let states_whole = super::states_whole_message(&job);
            let withheld = plan.withheld.as_deref().unwrap_or_default();
            let join = |memories: Vec<CapturedMemory>| {
                join_read_statements(
                    &job.text,
                    states_whole,
                    &proses[index],
                    memories,
                    read.clone(),
                    [copies.as_slice(), withheld],
                    &settled_rows,
                )
            };
            // The extractor's memories take their failure lines first, as with
            // the reading off, and at the stage of two their selected copies,
            // and the statements a reading named join what that leaves.
            let finish = |mut memories: Vec<CapturedMemory>| {
                if plan.withheld.is_some() {
                    // One source alone stands at this stage, so no other one's
                    // links are left to settle against.
                    debug_assert_eq!(plan.jobs.len(), 1);
                    let judged = join(memories.clone());
                    for (memory, joined) in memories.iter_mut().zip(judged) {
                        let is_named = memory.duplicate_of.is_some() || memory.replaces.is_some();
                        if is_named || memory.typed_before.is_some() {
                            continue;
                        }
                        let copy = plan.selected_copy(states_whole, &proses[index], &joined);
                        if copy.is_some() {
                            *memory = joined;
                            memory.duplicate_of = copy;
                        }
                    }
                    settle_links(&mut memories);
                }
                join(memories)
            };
            // A statement is kept for search on the word of a later rule, which
            // the commit then finds as it was offered, or takes nothing.
            let late = (quoted.iter()).filter_map(|memory| memory.typed_before.clone());
            written_beside.extend(late);
            let referenced = |memories: &[CapturedMemory]| -> Vec<_> {
                // A user's repeat can write its row anew, and a contested row offered beside it can name that
                // row as what contests it: the plan lists the contested rows, for the commit to read.
                let user = Some(super::Speaker::User);
                let restates = (memories.iter())
                    .any(|memory| memory.duplicate_of.is_some() && memory.speaker == user);
                plan.existing
                    .iter()
                    .chain(plan.withheld.iter().flatten())
                    .filter(|previous| {
                        written_beside.contains(&previous.id)
                            || (restates && previous.contested)
                            || memories.iter().any(|memory| {
                                memory.replaces.as_deref() == Some(&previous.id)
                                    || memory.also_replaces.contains(&previous.id)
                                    || memory.duplicate_of.as_deref() == Some(&previous.id)
                                    || memory.contests.contains(&previous.id)
                            })
                    })
                    .cloned()
                    .collect()
            };
            // The pasted blocks of a whole user message follow the source's
            // other memories, so each of those keeps its place in the plan
            // and with it the id publication gives it. They name no target,
            // and a plan holds them only within the bound on one answer's
            // memories. A fragment of a long message is no whole message
            // and stores none; a whole message is bounded by the route
            // that takes it (`validate_capture_messages`).
            let blocks = if pasted_text && states_whole {
                pasted_text::memories(&job.text)
            } else {
                Vec::new()
            };
            let refused = |prepared: &Result<Option<String>, MemoryStoreError>| {
                matches!(
                    prepared,
                    Err(MemoryStoreError::Serde(_) | MemoryStoreError::Redaction(_))
                )
            };
            let freeze = |output: &PreparedCapture| {
                let frozen = serde_json::to_string(output).map_err(|_| "output_encoding_failed")?;
                Ok::<_, &'static str>(self.store.prepare_memory_capture(job.row(), &frozen))
            };
            // Freezes the plan of one set of the extractor's memories: with
            // the pasted blocks after them, and, when the store refuses that
            // plan, without the blocks. The store's secret scan can find in a
            // block what it did not find in the source, since a block that is
            // cut stands beside text it was not beside there, and the blocks add
            // to the plan's size.
            let freeze_with_blocks = |memories: Vec<CapturedMemory>| {
                let mut memories = finish(memories);
                // A repeat of a row that a later message's committed plan moved repeats a value that
                // moved, as above, so the daemon adds none for it.
                if memories.is_empty() {
                    let later =
                        |row: &String| (moved.iter()).any(|(by, moved)| *by > at && moved == row);
                    let stands =
                        |memory: &&CapturedMemory| !memory.duplicate_of.as_ref().is_some_and(later);
                    memories = unnamed.iter().filter(stands).cloned().collect();
                }
                class_earlier_repeats(&mut memories, plan, index);
                let existing = referenced(&memories);
                let extracted = memories.len();
                let room = super::MAX_CAPTURE_MEMORIES.saturating_sub(extracted);
                memories.extend(blocks.iter().take(room).cloned());
                let mut output = PreparedCapture {
                    version: super::CAPTURE_PLAN_VERSION,
                    model: plan.model.clone().unwrap_or_default(),
                    existing,
                    memories,
                    beside: written_beside.clone(),
                    head: head.clone(),
                };
                let prepared = freeze(&output)?;
                if output.memories.len() > extracted && refused(&prepared) {
                    output.memories.truncate(extracted);
                    return freeze(&output);
                }
                Ok(prepared)
            };
            // The store may refuse a plan for one of the two additions to
            // the extractor's quotations, and a refusal does not say which.
            // Appended lines sit beside text they were not beside in the
            // redacted source, so the scan or the size bound may refuse a
            // plan its quotations alone pass. The plans are tried in this
            // order and the first one the store takes is the source's plan:
            // the memories with their appended lines, with and then without
            // the pasted blocks; the quotations alone, with and then without
            // the pasted blocks. So an addition the store would take is
            // dropped only where the other one is kept.
            let mut prepared = freeze_with_blocks(memories)?;
            if attached && refused(&prepared) {
                prepared = freeze_with_blocks(quoted)?;
            }
            let prepared = match prepared {
                Ok(prepared) => prepared,
                Err(MemoryStoreError::Serde(_) | MemoryStoreError::Redaction(_)) => {
                    reportln!("daemon: native memory capture plan refused by the store");
                    self.failed(std::slice::from_ref(&job), "extraction_failed", now)?;
                    continue;
                }
                Err(_) => return Err("store_failed"),
            };
            if let Some(frozen) = prepared {
                // The rows the plan the store holds replaces or retires. The
                // store returns the plan it froze, which on a replay is the
                // one an earlier submission froze, so the ledger reads the
                // returned plan.
                let held = serde_json::from_str::<PreparedCapture>(&frozen)
                    .map(|plan| plan.memories)
                    .unwrap_or_default();
                changed.extend(held.iter().flat_map(links).map(|row| (at, row)));
                // The plan's copy of the job predates the dispatch that
                // produced this output; the backoff counts that dispatch.
                job.attempts += 1;
                // The batch shares one budget: every plan is frozen, and a
                // plan the budget does not reach, or one behind a claim left
                // frozen, stays ripe for later drains, tried in queue order.
                let published = if waits || failed.is_some() || Instant::now() >= budget {
                    super::Published::Held
                } else {
                    let deadline = budget.min(Instant::now() + self.commit_wait);
                    (self.publish_or_recover(&job, job_settlement(settlements, &job), deadline))
                        .unwrap_or_else(|error| {
                            failed = Some(error);
                            super::Published::Held
                        })
                };
                let rows = held.iter().flat_map(links);
                match published {
                    super::Published::Completed(seq) => {
                        contested.extend(held.iter().flat_map(|memory| memory.contests.clone()));
                        // The offered rows the commit moved, its links' and others';
                        // where the states cannot be read, the rows its links and
                        // contests name. The read waits for a Kernel reader with no
                        // deadline, so it is made only where a source is left to
                        // freeze and the plan names a row its commit can have moved.
                        let ids: Vec<String> = (plan.existing.iter())
                            .map(|known| known.id.clone())
                            .collect();
                        let names = |memory: &CapturedMemory| {
                            memory.duplicate_of.is_some() || !memory.contests.is_empty()
                        };
                        let read = !waiting.is_empty()
                            && (rows.clone().next().is_some() || held.iter().any(names));
                        let states = (read.then(|| self.kernel.kernel_store().ok()).flatten())
                            .and_then(|kernel| kernel.object_states(&ids).ok());
                        let gone: Vec<String> = match states {
                            Some((_, states)) => (ids.into_iter().zip(states))
                                .filter(|(_, state)| {
                                    state.as_ref().is_some_and(|state| {
                                        state.object.invalidated_commit_seq == Some(seq)
                                    })
                                })
                                .map(|(id, _)| id)
                                .collect(),
                            None => (rows.clone())
                                .chain(held.iter().flat_map(|memory| memory.contests.clone()))
                                .collect(),
                        };
                        // A contest of an approved statement counts with the moves, also
                        // where it left the row as it stood: an earlier source's repeat of
                        // the row adds nothing.
                        let doubted = held.iter().flat_map(|memory| &memory.contests);
                        let doubted = doubted.filter(|row| approved(row));
                        moved.extend(gone.iter().chain(doubted).map(|row| (at, row.clone())));
                        committed.extend(rows.chain(gone));
                    }
                    super::Published::Held => kept.extend(rows),
                    super::Published::Recovered => {}
                }
            }
        }
        failed.map_or(Ok(()), Err)
    }
}

/// Joins the statements a reading named to the memories the extractor's
/// proposals of the same message settled into. The run that freezes the source
/// comes once every link and class of those memories is final and they hold
/// their failure lines and selected copies, so each is read here as publication
/// writes it, but for the lead and the class that a statement gives one here.
///
/// Other runs tell what the join would give. The ordering of a batch asks it
/// for the rows a source repeats. At the stage of two one run stands ahead of
/// the settlement: its memories hold no failure lines, their links are as
/// collapsed but for those that are gone ahead of it, and `settled_rows` is empty. A
/// link to an approved row of another text as a memory's copy is gone, and one to a
/// row that is not served automatically stays. A contest of a memory's own words is
/// gone only where the memory does not stand alone: a change a reading named comes here
/// with that contest, on which the first rule below rests. A second
/// stands ahead of the selected copies: a memory without a link may still get
/// one. Of those two only the memories given are read, so the join keeps them in
/// their order, ahead of any it adds.
///
/// `read` holds the statements in message order, `memories` the settled
/// memories of the source, and `text` the message. For each statement, the
/// first of these that applies decides:
///
/// - A memory that is kept for search as typed before a later statement
///   ([`super::keep_for_search`]) holds the words. The statement adds nothing.
/// - A change a reading named stores the statement's quotation and still
///   names a memory. The statement adds nothing. Unless another memory
///   delivers the words (next), the change takes the statement's lead and,
///   when it only contests, the class that holds longer.
/// - A memory delivers the statement's words: it is eligible for approval
///   as the user's statement ([`user_attributed`]), it holds the words at
///   every place the message has them ([`super::holds_in_place`]), and
///   publication writes it or it names a copy that holds its own text word
///   for word. The statement adds nothing.
/// - A memory has the statement's category and quotation. When it names no
///   other memory, it takes the reading's judgement that the words stand
///   alone, the lead, the class that holds longer and the joined speaker,
///   and stores the quotation alone, so one quotation is stored once per
///   category. A memory that names another is stored as the extractor
///   linked it, and the statement adds nothing.
/// - The statement joins as a memory of its own while the source holds
///   fewer than [`MAX_CAPTURE_MEMORIES`] and no memory of its category
///   stores its text.
///
/// The last two rules pass over a memory publication never writes:
/// one that names a copy and is no statement of the user.
///
/// A memory that gained the judgement, and a statement that joins, names
/// the approved memory of its delivery class that holds it word for word
/// ([`class_copy`]), so a statement the user repeats is delivered once.
/// `rows` holds the rows a copy is looked for among, in order: the
/// reference rows, then the withheld rows. When that copy is one of
/// `settled_rows`, the rows this source or an earlier source's frozen plan replaces or
/// retires and the rows a later message's committed plan moved, the statement adds
/// nothing and no memory
/// takes its judgement: the words repeat a row the batch supersedes, as a
/// proposal that only duplicates a replaced row does ([`settle_links`]).
///
/// Returns the memories the source freezes.
pub(super) fn join_read_statements(
    text: &str,
    states_whole: bool,
    prose: &super::Prose<'_>,
    mut memories: Vec<CapturedMemory>,
    read: Vec<CapturedMemory>,
    rows: [&[ExistingCaptureMemory]; 2],
    settled_rows: &[String],
) -> Vec<CapturedMemory> {
    let copy = |memory: &CapturedMemory| {
        rows.iter()
            .find_map(|rows| class_copy(rows, states_whole, prose, memory))
    };
    // Publication writes a memory that names a copy only as the user's own
    // statement beside a row that is none. A copy that is an approved
    // statement delivers the words when it holds the memory's text word
    // for word, under the statement's lead when the statement has one.
    let delivers = |memory: &CapturedMemory, lead: Option<&str>| {
        user_attributed(states_whole, prose, memory)
            && memory.duplicate_of.as_ref().is_none_or(|target| {
                rows.iter()
                    .flat_map(|rows| rows.iter())
                    .find(|row| row.id == *target)
                    .is_some_and(|row| {
                        !super::is_another_approved_text(
                            row,
                            &memory.content,
                            lead.or(memory.lead.as_deref()),
                        )
                    })
            })
    };
    let unwritten = |memory: &CapturedMemory| {
        memory.duplicate_of.is_some() && !super::user_stated(states_whole, prose, memory)
    };
    let settled = |target: &Option<String>| {
        target
            .as_ref()
            .is_some_and(|target| settled_rows.contains(target))
    };
    let late: Vec<String> = (memories.iter())
        .filter(|memory| memory.typed_before.is_some())
        .map(|memory| memory.quote.clone())
        .collect();
    for mut statement in read {
        // Words that are kept for search, since the user typed them before a
        // rule that stands, are delivered under no reading either. A block shows
        // a lead ahead of its statement, so no lead brings them in.
        if (late.iter()).any(|late| super::holds_in_place(text, late, &statement.quote)) {
            continue;
        }
        statement.lead = statement.lead.filter(|lead| {
            !late.iter().any(|late| {
                super::holds_in_place(text, lead, late) || super::holds_in_place(text, late, lead)
            })
        });
        let label = super::quotation_attribution(statement.speaker);
        statement.content = format!("{label}: {}", statement.quote);
        // A change a reading named for the same quotation is the memory of
        // those words: it takes the statement's lead, and the class that
        // holds longer when it only contests, so words both readings named
        // are delivered once, with their scope and the link they carry.
        // When another memory already delivers the words, the change stays
        // as it is and the statement adds nothing.
        if let Some(at) = memories.iter().position(|memory| {
            memory.stands_alone
                && memory.quote == statement.quote
                && (memory.replaces.is_some() || !memory.contests.is_empty())
        }) {
            let delivered = memories.iter().enumerate().any(|(other, memory)| {
                other != at
                    && delivers(memory, statement.lead.as_deref())
                    && super::holds_in_place(text, &memory.quote, &statement.quote)
            });
            let change = &mut memories[at];
            if !delivered {
                if change.lead.is_none() {
                    change.lead = statement.lead;
                }
                if change.replaces.is_none() {
                    change.lifetime = joined_class(change.lifetime, statement.lifetime);
                }
            }
            continue;
        }
        if memories.iter().any(|memory| {
            delivers(memory, statement.lead.as_deref())
                && super::holds_in_place(text, &memory.quote, &statement.quote)
        }) {
            continue;
        }
        if let Some(stored) = memories.iter_mut().find(|memory| {
            memory.category == statement.category
                && memory.quote == statement.quote
                && !unwritten(memory)
        }) {
            if stored.replaces.is_none()
                && stored.also_replaces.is_empty()
                && stored.contests.is_empty()
                && stored.duplicate_of.is_none()
            {
                let speaker = super::joined_speaker(stored.speaker, statement.speaker);
                let label = super::quotation_attribution(speaker);
                let mut judged = CapturedMemory {
                    content: format!("{label}: {}", statement.quote),
                    lifetime: joined_class(stored.lifetime, statement.lifetime),
                    speaker,
                    stands_alone: true,
                    lead: statement.lead,
                    ..stored.clone()
                };
                judged.duplicate_of = copy(&judged);
                if !settled(&judged.duplicate_of) {
                    *stored = judged;
                }
            }
            continue;
        }
        if memories.len() < MAX_CAPTURE_MEMORIES
            && !memories.iter().any(|memory| {
                memory.category == statement.category
                    && memory.content == statement.content
                    && !unwritten(memory)
            })
        {
            statement.duplicate_of = copy(&statement);
            if !settled(&statement.duplicate_of) {
                memories.push(statement);
            }
        }
    }
    memories
}

/// Restores the quoted text of each memory that passes [`user_attributed`],
/// of each statement kept for search as typed before a later one,
/// and of each change a reading named, which stores the words the reading
/// quoted and no line beside them.
/// Failure lines stay on the source's other memories.
/// Returns whether any memory still holds an appended line.
pub(super) fn keep_statement_text(
    job: &CaptureJob,
    prose: &super::Prose<'_>,
    quoted: &[CapturedMemory],
    memories: &mut [CapturedMemory],
) -> bool {
    let mut attached = false;
    let states_whole = super::states_whole_message(job);
    for (memory, quoted) in memories.iter_mut().zip(quoted) {
        if quoted.stands_alone
            || quoted.typed_before.is_some()
            || user_attributed(states_whole, prose, quoted)
        {
            memory.content.clone_from(&quoted.content);
        }
        attached |= memory.content != quoted.content;
    }
    attached
}

/// The class proposals of one quotation freeze under: the one that holds
/// longer, or none when either carries none.
pub(super) fn joined_class(kept: Option<Lifetime>, joined: Option<Lifetime>) -> Option<Lifetime> {
    kept.zip(joined).map(|(kept, joined)| kept.max(joined))
}

/// The memory of `rows` that a statement may name as the copy of its text
/// when the daemon makes that link by text alone: one served automatically
/// that holds `content` word for word ([`super::approved_copy`]) and is of
/// the statement's delivery class. `work` is that class for a whole user
/// statement eligible for approval: whether the statement is work in
/// progress. Such a statement names live work in progress when it is work
/// in progress itself, and a row that is none otherwise, so a rule and a
/// plan of the same words keep a row each and ending the plan retires the
/// plan alone. `None` is any other memory, which is stored labeled: it names
/// a row of either class.
pub(super) fn copy_of_class(
    rows: &[ExistingCaptureMemory],
    work: Option<bool>,
    content: &str,
    lead: Option<&str>,
) -> Option<String> {
    let same_class = rows
        .iter()
        .filter(|row| matches_delivery_class(work, row.current_work));
    super::approved_copy(same_class, content, lead)
}

pub(super) fn matches_delivery_class(work: Option<bool>, current_work: bool) -> bool {
    work.is_none_or(|work| current_work == work)
}

/// [`copy_of_class`] for a collapsed memory of a source, by the class the
/// memory carries. The `request` class a contest gives work in progress
/// ([`super::class_contesting_work`]) is decided after the batch is settled
/// and leaves a link made before it; the final look for copies at the stage of
/// two follows it and reads that class.
fn class_copy(
    rows: &[ExistingCaptureMemory],
    states_whole: bool,
    prose: &super::Prose<'_>,
    memory: &CapturedMemory,
) -> Option<String> {
    let work = user_attributed(states_whole, prose, memory)
        .then_some(memory.lifetime == Some(Lifetime::CurrentWork));
    copy_of_class(rows, work, &memory.content, memory.lead.as_deref())
}

/// [`copy_of_class`] for the statement the sentences of a run are joined
/// into, a whole statement of a user message held whole. `members` index
/// the run's proposals in `memories`; they freeze as one memory under
/// [`joined_class`], so the run names its copy by that class.
pub(super) fn run_copy(
    rows: &[ExistingCaptureMemory],
    memories: &[CapturedMemory],
    members: &[usize],
    content: &str,
) -> Option<String> {
    let class = members
        .iter()
        .map(|&member| memories[member].lifetime)
        .reduce(joined_class)
        .flatten();
    let work = class
        .is_none_or(Lifetime::is_eligible)
        .then_some(class == Some(Lifetime::CurrentWork));
    copy_of_class(rows, work, content, None)
}

mod failure_evidence;
pub(super) use failure_evidence::{completes_failure_line, is_output_failure_line, printable};
pub(super) mod pasted_text;

#[cfg(test)]
mod tests {
    use super::*;

    /// The daemon adds a repeat only of a statement of the user. A row that is
    /// served on `auto_inject`, that the route may change and whose text is the
    /// whole message, but that has no label of the user's, gives none.
    #[test]
    fn a_row_without_the_users_label_has_no_held_repeat() {
        let words = "Next, move the retry budget into the client config.";
        let repeats = |content: String| {
            let messages = vec![CaptureMessage {
                id: "m1".into(),
                role: CaptureRole::User,
                text: words.into(),
                own_id: true,
            }];
            let row: ExistingCaptureMemory = serde_json::from_value(serde_json::json!({
                "id": "mem_plan",
                "category": "PROJECT_RULES",
                "content": content,
                "can_replace": true,
                "source_revision": 1,
                "created_commit_seq": 1,
                "user_statement": true,
                "current_work": true,
            }))
            .unwrap();
            let plan = NativePlan {
                reference_ids: ReferenceIds::Canonical,
                jobs: Vec::new(),
                messages,
                existing: vec![row],
                withheld: None,
                model: None,
                kind: PlanKind::Extraction,
                last_attempt: Vec::new(),
                read: Vec::new(),
            };
            held_repeats(&plan, 0, [&[], &[]])
        };
        assert!(repeats(words.to_owned()).is_empty());
        let held = repeats(format!("{}: {words}", super::super::USER_STATED));
        let [held] = held.as_slice() else {
            panic!("the user's own statement has one, and not {}", held.len());
        };
        assert_eq!(
            (held.duplicate_of.as_deref(), held.lifetime),
            (Some("mem_plan"), Some(Lifetime::CurrentWork))
        );
    }
}
