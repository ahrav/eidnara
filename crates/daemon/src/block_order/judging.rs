use std::collections::{BTreeMap, HashSet, VecDeque};
use std::ops::ControlFlow;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use host_runtime::model_execution::backend;
use host_runtime::model_execution::protocol::ErrorScope;
use tokio_util::sync::CancellationToken;

use super::{Mark, Room, Statement};
use crate::history_summarizer::HistorySummarizerProducerDriver;
use crate::history_summarizer_producer::{
    ErrorClass, HistorySummarizerProducerError, HistorySummarizerSendOutcome, StatedAddresses,
};
use crate::kernel_routes::{self, KernelOpenCoordinator, ProjectBinding};
use crate::memory_capture::UserConsent;
use crate::memory_capture::switch::CaptureWord;
use crate::model_usage::{self, AttachedCall, Call, ModelUsage, PendingCall, ProjectKind};
use crate::{HandlerCore, HistorySummarizerProducerFactory, RouteBindings, TaskAdmission};

/// Judging runs under way at once in the daemon. A run's calls share the
/// host's model execution with the summarizer firings a session waits on,
/// so the daemon waits on two judging calls at most. A run keeps its slot
/// until it returns: through the purge its call asks for, which ends inside
/// the producer's request budget, and through the recording of that call's
/// reply. A purge that does not count as a deletion ([`Run::ask`]) lets the
/// run record the reply and start no further batch. A freed slot says the
/// daemon waits on that run no longer: the host may still hold an execution
/// whose deletion was not confirmed, or whose send the host admits after it
/// answered the deletion. One of the two slots may
/// be a given project's ([`Judging::admit`]): two runs of one project would
/// ask about the same rows.
const MAX_RUNS: usize = 2;
/// Batches one run asks about, one call each. A call is one request to the
/// host's model execution. When the answer to that request is lost, the
/// producer may send it once more, after a reconnect to the same host; the
/// host answers a resend with the first run while it holds the session and
/// may admit a second run once it does not. The host's adapter may send a
/// run to the provider again after a refusal. A drained queue therefore
/// starts at most four batches of 40 rows, and a project with more unjudged
/// rows in the window [`super::unjudged`] reads (its first sessions after
/// the daemon gains the judging) is worked through over the following
/// drains, newest rows first.
const MAX_BATCHES: usize = 4;
/// Parts a run takes from the queue of a batch the provider refused
/// ([`Run::isolate`]), a part with no row left among them: two for each
/// halving of a full batch down to one row, so a batch that holds one
/// statement the provider refuses is worked through to that statement.
const MAX_SPLIT_CALLS: usize = 12;
const _: () = {
    // The bit length of the batch size less one: the halvings that take a
    // full batch down to one row.
    let halvings = (usize::BITS - (super::MAX_ROWS_PER_CALL - 1).leading_zeros()) as usize;
    assert!(MAX_SPLIT_CALLS >= 2 * halvings);
};
/// Output tokens one call requests. A reply is 40 lines of a number and a
/// word, under 400 tokens; the rest is room for a model that reasons before
/// it answers, since a reply that reaches the bound is discarded whole.
const MAX_OUTPUT_TOKENS: u32 = 4096;
/// How long a run waits for one call at the most, from its connect to its
/// reply: the time [`MAX_OUTPUT_TOKENS`] take at 50 tokens a second, 82
/// seconds, rounded up. A smaller [`Run::limit`] ends the wait earlier. No
/// session waits on the call.
const CALL_WAIT: Duration = Duration::from_secs(90);
/// Mark ids the asked set holds: the row bound of the facts one project
/// read returns ([`crate::kernel_routes::read::MAX_READ_ROWS`]), from which
/// the rows a run asks about come.
const MAX_ASKED: usize = crate::kernel_routes::read::MAX_READ_ROWS;
const SESSION_PREFIX: &str = "eidnara-block_order:";

/// The bytes one run reserves: a capture worker's. A run makes the read of
/// the project's stored memories that a capture worker makes for its
/// extraction, and holds less beside it: 40 statements of at most 600
/// characters under ids of 36 bytes, the prompt built from them, and the
/// reply. Ahead of its first call it prints the lasting rows of such a read
/// once, as a pass does for its block, and lets go of them ([`super::crowds`]). The reservation counts what the worker's counts: the payload
/// bytes the read's byte bounds admit, and four mebibytes of buffers. The
/// registry and decision fields of the rows the read returns, the registry
/// states of the mark ids a lookup finds held, and the project's
/// serving-order list are outside it, as they are for the worker and for
/// every bounded read of the domain.
const RUN_WORKING_BYTES: u64 = crate::memory_capture::WORKER_RETAINED_BYTES;

/// The bytes the judging declares: an entry of the asked set or the running
/// set is a 36-byte mark id or a 64-byte project digest in a `String` in a
/// hash set, counted as 128 bytes, and each of the [`MAX_RUNS`] runs
/// reserves [`RUN_WORKING_BYTES`].
pub(crate) const RETAINED_BYTES_BOUND: u64 =
    (MAX_ASKED as u64 + MAX_RUNS as u64) * 128 + MAX_RUNS as u64 * RUN_WORKING_BYTES;

#[derive(Default)]
pub(crate) struct Judging {
    state: Mutex<State>,
}

/// The daemon tracks active judging runs by project ID. A batch's call skips memory IDs the asked set holds; the calls of [`Run::isolate`] ask again about the rows of a refused batch.
#[derive(Default)]
struct State {
    asked: HashSet<String>,
    running: HashSet<String>,
    /// The classes of the runs that failed, in the order they ended.
    #[cfg(test)]
    failed: Vec<&'static str>,
}

struct Slot {
    judging: Arc<Judging>,
    project: String,
}

impl Drop for Slot {
    fn drop(&mut self) {
        self.judging.state().running.remove(&self.project);
    }
}

impl Judging {
    fn state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().expect("block order judging mutex")
    }

    fn admit(self: &Arc<Self>, project: &str) -> Option<Slot> {
        let mut state = self.state();
        if state.running.len() >= MAX_RUNS || !state.running.insert(project.to_owned()) {
            return None;
        }
        Some(Slot {
            judging: Arc::clone(self),
            project: project.to_owned(),
        })
    }

    pub(crate) fn asked(&self, mark: &str) -> bool {
        self.state().asked.contains(mark)
    }

    /// Whether a judging run holds a slot.
    #[cfg(any(test, feature = "test-support", feature = "direct-host-fixture"))]
    pub(crate) fn running(&self) -> bool {
        !self.state().running.is_empty()
    }

    /// How many runs hold a slot.
    #[cfg(test)]
    pub(crate) fn slots(&self) -> usize {
        self.state().running.len()
    }

    /// Reports a failure by its class: one line through the host's bounded
    /// diagnostics queue, which drops a line that finds the queue full.
    fn report(&self, class: &'static str) {
        #[cfg(test)]
        self.state().failed.push(class);
        host_runtime::stderr_line(format!("daemon: block order judging ended: {class}"));
    }

    /// The classes of the runs that failed, in the order they ended.
    #[cfg(test)]
    pub(crate) fn failed(&self) -> Vec<&'static str> {
        self.state().failed.clone()
    }

    /// Notes a batch's rows as asked about before its call starts, so a row
    /// is in one batch whether that call answers, fails, or times out, for
    /// as long as the set holds it, and after that only in the parts of that
    /// batch when its model run was refused ([`Run::isolate`]). The set
    /// holds [`MAX_ASKED`] mark ids and empties
    /// when a batch would pass that bound; a row asked about before then
    /// that holds no mark can be asked about again, when a later call's
    /// read still reaches it and selects it. Rows whose marks were recorded
    /// count toward the bound.
    fn note_asked(&self, marks: Vec<String>) {
        let mut state = self.state();
        if state.asked.len() + marks.len() > MAX_ASKED {
            state.asked.clear();
        }
        state.asked.extend(marks);
    }

    /// Takes the rows of a call that sent nothing out of the asked set, so a
    /// later run asks about them.
    fn forget_asked(&self, marks: &[String]) {
        let mut state = self.state();
        for mark in marks {
            state.asked.remove(mark);
        }
    }
}

#[derive(Clone)]
pub(crate) struct Starter {
    judging: Arc<Judging>,
    factory: Arc<dyn HistorySummarizerProducerFactory>,
    model_usage: Arc<ModelUsage>,
    admission: TaskAdmission,
    bindings: Arc<Mutex<RouteBindings>>,
}

pub(crate) struct Run {
    pub(crate) kernel: Arc<KernelOpenCoordinator>,
    pub(crate) commit_wait: Duration,
    pub(crate) cancel: CancellationToken,
    pub(crate) project: ProjectBinding,
    pub(crate) project_root: PathBuf,
    pub(crate) harness: String,
    pub(crate) credential_fingerprints: BTreeMap<String, String>,
    pub(crate) provider_addresses: StatedAddresses,
    pub(crate) model: String,
    /// The room of the block of the session whose drain starts the run, and then those of the project's open sessions.
    pub(crate) rooms: Vec<Room>,
    /// Whether capture is on by the user's own file at the moment, and which models that file names.
    pub(crate) consent: UserConsent<CaptureWord>,
    /// What the harness gives a whole request to the model's provider, as the `memory.capture.next` brought it that starts the run; a call's wait is no longer.
    pub(crate) limit: Option<Duration>,
}

impl HandlerCore {
    pub(crate) fn block_order_starter(&self) -> Starter {
        Starter {
            judging: Arc::clone(&self.block_order),
            factory: Arc::clone(&self.producer_factory),
            model_usage: Arc::clone(&self.model_usage),
            admission: self.admission(),
            bindings: Arc::clone(&self.bindings),
        }
    }
}

impl Starter {
    /// Runs the project's memory judging in the background.
    pub(crate) fn start(&self, mut run: Run) {
        let Some(slot) = self.judging.admit(run.project.digest()) else {
            return;
        };
        run.rooms.extend(self.open_rooms(&run.project));
        let factory = Arc::clone(&self.factory);
        let usage = Arc::clone(&self.model_usage);
        let bindings = Arc::clone(&self.bindings);
        let _ = self.admission.spawn(async move {
            let failed = run.judge(&slot, factory.as_ref(), &usage, &bindings).await;
            let judging = Arc::clone(&slot.judging);
            drop(slot);
            if let Some(class) = failed {
                judging.report(class);
            }
        });
    }

    /// The rooms of the blocks of the project's open sessions. A session with memory off has no block.
    fn open_rooms(&self, project: &ProjectBinding) -> Vec<Room> {
        let bindings = self.bindings.lock().expect("bindings mutex");
        let open = bindings.participating().map(|(_, binding)| binding);
        open.filter(|binding| binding.memory_on())
            .filter(|binding| binding.kernel_project.digest() == project.digest())
            .map(super::room)
            .collect()
    }
}

/// How a call ended that did not fail.
enum Asked {
    Reply(Answer),
    /// The read after the connect found no row to ask about.
    NoRows,
    /// The read of the project's memories after the connect failed.
    ReadFailed,
    /// This function saw the daemon's token cancelled while the call waited
    /// for its connection, its start, or its reply.
    Cancelled,
    /// The user's file did not permit the request or its repeat, so no more
    /// went out, or capture was off by it once the reply was in, so nothing of
    /// that is kept.
    NotPermitted,
}

/// A call that left no reply to record.
struct Failed {
    class: &'static str,
    /// The call's rows, when the provider refused the request
    /// ([`may_refuse`]) and the call's session was deleted.
    refused: Option<Vec<Statement>>,
}

impl Failed {
    fn class(class: &'static str) -> Self {
        Self {
            class,
            refused: None,
        }
    }
}

/// Why a model call left no reply.
enum CallFailure {
    Class(&'static str),
    OutputCapped,
    /// The provider refused the request ([`may_refuse`]). The run reports
    /// it as `model_failed`.
    Refused,
    /// No model has seen the request: Pi does not have the model that the call
    /// named, the host refused the send for its provider's credential, for
    /// where the session's harness calls it or for the harness, or the call's
    /// wait ended before the send was let go. Holds the class that the
    /// run reports.
    Unsent(&'static str),
    /// [`Asked::NotPermitted`]. Where `may_be_asked`, a first send had gone out
    /// whose end nobody knows, and its repeat was not permitted.
    NotPermitted {
        may_be_asked: bool,
    },
}

/// Whether a failed model run says the provider ended or rejected this
/// request for what it holds. The run's failure is the model's and the
/// host classes it as a context overflow, or as permanent with the text of
/// a Pi run whose provider completed the response under a stop such as a
/// content filter, of an OpenCode run that the provider's content filter
/// ended, or of one whose provider answered with a status that rejects the
/// request as sent. The same request meets the
/// same end again, and a provider's content filter ends a run this way for
/// one statement among the 40 a prompt holds. Every other failed run, among
/// them a transient failure, a credential's, one the host gave no class,
/// and one the host raised while it prepared or supervised the harness,
/// tells the daemon nothing about the request's content, so the run asks
/// about its rows in that one call.
fn may_refuse(error: &HistorySummarizerProducerError) -> bool {
    let HistorySummarizerProducerError::RunFailed { detail, .. } = error else {
        return false;
    };
    let Some(found) = error.classification() else {
        return false;
    };
    if found.scope == ErrorScope::CredentialSource {
        return false;
    }
    match found.class {
        ErrorClass::ContextOverflow => true,
        ErrorClass::Permanent => {
            backend::is_provider_stop(detail) || backend::is_provider_reported_failure(detail)
        }
        ErrorClass::Transient | ErrorClass::AuthRequired => false,
    }
}

/// One call's rows and what the model said about them.
struct Answer {
    statements: Vec<Statement>,
    reply: String,
    usage: Option<Call>,
    /// Whether the purge of the call's execution session counted as a
    /// deletion ([`Run::ask`]). A run whose purge did not starts no further
    /// batch.
    session_deleted: bool,
}

/// Runs `work`, which can block, on this thread. A runtime of several workers gives the other tasks another thread for
/// that time; one with a single thread has none to give.
pub(crate) fn off_the_workers<T>(work: impl FnOnce() -> T) -> T {
    match tokio::runtime::Handle::current().runtime_flavor() {
        tokio::runtime::RuntimeFlavor::CurrentThread => work(),
        _ => tokio::task::block_in_place(work),
    }
}

impl Run {
    /// Judges the project's unjudged rows, a batch per call, and returns the
    /// class of the failure that ended the run. A run returns no class when
    /// it ends because no row is left to ask about or the read of the rows
    /// failed, because its batches are spent, because the purge of its
    /// call's session did not count as a deletion (which the call reported
    /// while the daemon's token stood), because the project's lasting rows
    /// fit its blocks ([`super::crowds`]), because [`Run::ask`] saw the
    /// daemon's token cancelled while a call waited, or because the user's
    /// file permits no request or no mark any more. A run whose batch was
    /// refused ends with the class [`Run::isolate`] returns.
    /// It begins no batch while no route of its project is open: the rows that it has not asked about wait for a later run.
    async fn judge(
        &self,
        slot: &Slot,
        factory: &dyn HistorySummarizerProducerFactory,
        usage: &ModelUsage,
        bindings: &Mutex<RouteBindings>,
    ) -> Option<&'static str> {
        for batch in 0..MAX_BATCHES {
            if self.cancel.is_cancelled() || !self.has_open_route(bindings) {
                return None;
            }
            // This read tells whether the run has work. The rows a prompt
            // shows are read again once the call's connection stands.
            if self
                .unjudged(&slot.judging, None)
                .await
                .is_none_or(|rows| rows.is_empty())
            {
                return None;
            }
            if (batch == 0 && !self.crowds_a_block().await) || !self.has_open_route(bindings) {
                return None;
            }
            let asked = self.ask(&slot.judging, factory, usage, bindings, batch, None);
            let answer = match asked.await {
                Ok(Asked::Reply(answer)) => answer,
                Ok(Asked::NoRows | Asked::ReadFailed | Asked::Cancelled | Asked::NotPermitted) => {
                    return None;
                }
                Err(Failed {
                    class,
                    refused: Some(rows),
                }) => {
                    return self
                        .isolate(&slot.judging, factory, usage, bindings, rows, class)
                        .await;
                }
                Err(failed) => return Some(failed.class),
            };
            if let ControlFlow::Break(ended) = self.keep(answer).await {
                return ended;
            }
        }
        None
    }

    /// Records the marks one reply names. `Continue` lets the run make its
    /// next call. `Break` holds the class that ends the run, or none for a
    /// recorded reply whose session's purge did not count as a deletion.
    async fn keep(&self, answer: Answer) -> ControlFlow<Option<&'static str>> {
        let marks: Vec<(String, Mark)> = super::parse(&answer.reply, answer.statements.len())
            .into_iter()
            .map(|(number, mark)| (answer.statements[number - 1].memory.clone(), mark))
            .collect();
        if marks.is_empty() {
            if let Some(usage) = answer.usage {
                usage.refuse();
            }
            return ControlFlow::Break(Some("reply_unreadable"));
        }
        if !self.record(marks).await {
            return ControlFlow::Break(Some("marks_not_recorded"));
        }
        if answer.session_deleted {
            ControlFlow::Continue(())
        } else {
            ControlFlow::Break(None)
        }
    }

    /// Asks again about the rows of a batch whose model run was refused,
    /// half of them a call, and halves each part that is refused in turn.
    /// Each part's call reads its rows after its connection stands, so a
    /// part holds the rows of the refused batch that still serve and hold no
    /// mark, and a part with no such row makes no model call. The marks of
    /// a part whose reply names a mark are written in a commit of that
    /// reply's own, so a statement the provider refuses leaves the rows
    /// asked about beside it their marks. A row refused alone stays
    /// unjudged and in the asked set. The run takes [`MAX_SPLIT_CALLS`]
    /// parts from the queue at most, a part with no row left among them,
    /// and ends after them; rows of parts it did not reach stay in the
    /// asked set.
    ///
    /// Returns the class the run ends with: `batch_class`, the class of the
    /// refused batch, when the parts are worked through, the bound is
    /// reached, a part's session was not deleted, or a part's read of the
    /// project's memories failed; the class of a part's failure other than
    /// a refusal, among them a reply that names no mark and a commit that
    /// fails, at which the calls end; and none when the daemon's token was
    /// cancelled or the user's file permitted no request or no mark any more.
    /// The rows that were not asked about leave the asked set then, those of
    /// the parts and what a read left out of the last one, so a later run asks
    /// about them.
    /// It is none too where no route of the project is open ahead of a part's call: the rows of that part and of those behind it leave the asked set.
    async fn isolate(
        &self,
        judging: &Arc<Judging>,
        factory: &dyn HistorySummarizerProducerFactory,
        usage: &ModelUsage,
        bindings: &Mutex<RouteBindings>,
        rows: Vec<Statement>,
        batch_class: &'static str,
    ) -> Option<&'static str> {
        let mut parts = VecDeque::new();
        let halve = |parts: &mut VecDeque<Vec<Statement>>, mut rows: Vec<Statement>| {
            if rows.len() > 1 {
                let tail = rows.split_off(rows.len() / 2);
                parts.extend([rows, tail]);
            }
        };
        halve(&mut parts, rows);
        for call in 0..MAX_SPLIT_CALLS {
            let Some(part) = parts.pop_front() else {
                break;
            };
            if self.cancel.is_cancelled() {
                return None;
            }
            if !self.has_open_route(bindings) {
                let unasked = parts.iter().chain([&part]);
                unasked.for_each(|part| judging.forget_asked(&self.mark_ids(part)));
                return None;
            }
            let only: HashSet<String> = self.mark_ids(&part).into_iter().collect();
            let batch = MAX_BATCHES + call;
            let asked = self.ask(judging, factory, usage, bindings, batch, Some(&only));
            match asked.await {
                Ok(Asked::Reply(answer)) => {
                    if let ControlFlow::Break(ended) = self.keep(answer).await {
                        return ended.or(Some(batch_class));
                    }
                }
                Ok(Asked::NoRows) => {}
                Ok(Asked::ReadFailed) => return Some(batch_class),
                Ok(Asked::Cancelled) => return None,
                Ok(Asked::NotPermitted) => {
                    for part in &parts {
                        judging.forget_asked(&self.mark_ids(part));
                    }
                    return None;
                }
                Err(Failed {
                    refused: Some(rows),
                    ..
                }) => halve(&mut parts, rows),
                Err(failed) => return Some(failed.class),
            }
        }
        Some(batch_class)
    }

    /// Whether a route of the run's project is open that takes part in background work, one with memory off among them: its user is there, and the marks serve the project's later sessions. With none, nobody is there for what a further call would sort.
    fn has_open_route(&self, bindings: &Mutex<RouteBindings>) -> bool {
        let bindings = bindings.lock().expect("bindings mutex");
        let mut open = bindings.participating();
        open.any(|(_, bound)| bound.kernel_project.digest() == self.project.digest())
    }

    /// Whether capture is on by the user's file, which this waits for.
    async fn is_still_on(&self) -> bool {
        let consent = self.consent.clone();
        let is_on = kernel_routes::blocking(move || consent.enabled()).await;
        is_on.unwrap_or(false)
    }

    /// [`super::crowds`] for the run's rooms; no while the Kernel is unavailable or where the read fails.
    async fn crowds_a_block(&self) -> bool {
        let kernel = Arc::clone(&self.kernel);
        let (project, rooms) = (self.project.clone(), self.rooms.clone());
        let crowds = kernel_routes::blocking(move || {
            let store = kernel.kernel_store().ok()?;
            super::crowds(&store, &project, &rooms).ok()
        });
        crowds.await.ok().flatten().unwrap_or(false)
    }

    fn mark_ids(&self, statements: &[Statement]) -> Vec<String> {
        statements
            .iter()
            .map(|statement| super::mark_id(&self.project, &statement.memory))
            .collect()
    }

    /// The rows a call may ask about now, or `None` when the Kernel is
    /// unavailable or the read of the project's memories fails. With
    /// `only`, the rows are those of the project's unjudged rows whose mark
    /// ids `only` holds, which is how a call of [`Run::isolate`] reads the
    /// part of a refused batch it asks about.
    async fn unjudged(
        &self,
        judging: &Arc<Judging>,
        only: Option<&HashSet<String>>,
    ) -> Option<Vec<Statement>> {
        let kernel = Arc::clone(&self.kernel);
        let project = self.project.clone();
        let judging = Arc::clone(judging);
        let only = only.cloned();
        kernel_routes::blocking(move || {
            let store = kernel.kernel_store().ok()?;
            let skip = |mark: &str| match &only {
                Some(only) => !only.contains(mark),
                None => judging.asked(mark),
            };
            super::unjudged(&store, &project, skip).ok()
        })
        .await
        .ok()
        .flatten()
    }

    /// Makes one model call in an execution session of its own and asks the
    /// host to delete the session. [`Asked::NoRows`], [`Asked::ReadFailed`],
    /// and [`Asked::Cancelled`] are calls that leave no reply to record and
    /// carry no class, and the caller decides how the run ends: the read
    /// after the connect found no row or failed, or this function saw the
    /// daemon's token cancelled while the call waited for its connection,
    /// its start, or its reply. From the read on a batch's rows
    /// are noted as asked, whether or not the request left the daemon, and
    /// forgotten when Pi does not have the model or the host refused the send
    /// for its provider's credential or address, since the user can put each right,
    /// when the call's wait ended before the send was let go, and when no route
    /// of the project is open any more or the user's file does not permit the
    /// request, which are asked just before it goes out, or says once the reply is in
    /// that capture is off. Where it does not permit the repeat of a request
    /// that can have arrived, that request's rows stay noted. An error holds the class of the call's
    /// failure, and the call's rows when [`Run::isolate`] can ask about them
    /// again. With `only`, the
    /// call asks about the rows of a refused batch that `only` names, which
    /// the asked set already holds.
    ///
    /// The rows the prompt shows are read after the producer's connection
    /// stands, so the wait for a connection lies before the read and a row
    /// withdrawn during that wait is in no prompt. The session's route
    /// opens and the request is sent after the read, so a row withdrawn
    /// after the read can still be in the prompt. The wait for the
    /// connection, the start, and the reply ends [`CALL_WAIT`] after the
    /// call began, or [`Run::limit`] after it where that is smaller; the
    /// read between them runs to its end, as every read of
    /// the project's memories does.
    ///
    /// The deletion runs under the producer's request budget, and the run
    /// keeps its slot through it. The session counts as deleted when the
    /// producer's purge returned inside that budget with no failure, or
    /// with the close of the connection as its only failure. Any other
    /// outcome while the daemon's token stands is reported as
    /// `session_not_deleted`, whatever the call's own outcome, and ends the
    /// run.
    ///
    /// When this function sees the daemon's token cancelled while the call
    /// waits for its connection, its start, or its reply, the call ends at
    /// once and asks for no deletion. When the producer returns an error
    /// first, as it can at a cancellation or at a shutdown of the host that
    /// settles the call's routes, the call ends as a failed call: the purge
    /// is attempted and the class returned. The host's model execution ends
    /// its runs and their sessions in its own drain.
    async fn ask(
        &self,
        judging: &Arc<Judging>,
        factory: &dyn HistorySummarizerProducerFactory,
        usage: &ModelUsage,
        bindings: &Mutex<RouteBindings>,
        batch: usize,
        only: Option<&HashSet<String>>,
    ) -> Result<Asked, Failed> {
        // A call's session id is derived from eight random bytes drawn
        // here. When the system's random source fails to fill them, the run
        // ends before the call connects or notes a row as asked.
        let Some(session) = session_id(&self.project, batch) else {
            return Err(Failed::class("session_id_unavailable"));
        };
        let wait = self.limit.map_or(CALL_WAIT, |limit| limit.min(CALL_WAIT));
        let deadline = tokio::time::Instant::now() + wait;
        let remaining = || deadline.saturating_duration_since(tokio::time::Instant::now());
        let connect = factory.connect(
            &self.project_root,
            &self.harness,
            &self.credential_fingerprints,
            &self.provider_addresses,
        );
        let mut producer = tokio::select! {
            biased;
            () = self.cancel.cancelled() => return Ok(Asked::Cancelled),
            connected = tokio::time::timeout(remaining(), connect) => match connected {
                Ok(Ok(producer)) => producer,
                Ok(Err(_)) => return Err(Failed::class("connect_failed")),
                Err(_) => return Err(Failed::class("timed_out")),
            },
        };
        let Some(statements) = self.unjudged(judging, only).await else {
            return Ok(Asked::ReadFailed);
        };
        if statements.is_empty() {
            return Ok(Asked::NoRows);
        }
        let marks = self.mark_ids(&statements);
        if only.is_none() {
            judging.note_asked(marks.clone());
        }
        let prompt = super::prompt(&statements);
        let pending = usage.prepare_project(self.project.digest(), ProjectKind::Sorting);
        let mut attached = None;
        let call = self.call(
            producer.as_mut(),
            (&session, &prompt),
            remaining,
            || self.has_open_route(bindings),
            pending,
            &mut attached,
        );
        let reply = tokio::select! {
            biased;
            () = self.cancel.cancelled() => return Ok(Asked::Cancelled),
            reply = call => reply,
        };
        // A call that was held back ahead of its send has no session at the host.
        let (ended, was_sent) = match &reply {
            Err(CallFailure::NotPermitted {
                may_be_asked: false,
            }) => (producer.close().await, false),
            _ => (producer.purge_session(&session).await, true),
        };
        let session_deleted = !was_sent
            || matches!(
                ended,
                Ok(()) | Err(HistorySummarizerProducerError::CleanupFailed { primary: None, .. })
            );
        let usage = attached.as_mut().and_then(AttachedCall::settle);
        if !session_deleted && !self.cancel.is_cancelled() {
            judging.report("session_not_deleted");
        }
        let is_kept = reply.is_err() || self.is_still_on().await;
        let reply = if is_kept {
            reply
        } else {
            Err(CallFailure::NotPermitted {
                may_be_asked: false,
            })
        };
        match reply {
            Ok(reply) => Ok(Asked::Reply(Answer {
                statements,
                reply,
                usage,
                session_deleted,
            })),
            Err(CallFailure::OutputCapped) => {
                if let Some(usage) = usage {
                    usage.refuse();
                }
                Err(Failed::class("output_capped"))
            }
            Err(CallFailure::Class(class)) => Err(Failed::class(class)),
            Err(CallFailure::Unsent(class)) => {
                judging.forget_asked(&marks);
                Err(Failed::class(class))
            }
            Err(CallFailure::NotPermitted { may_be_asked }) => {
                // A part's rows that the read left out were noted with its batch and are asked about by nobody.
                let noted = only.map_or_else(|| marks.clone(), |only| Vec::from_iter(only.clone()));
                let is_left = |mark: &String| !(may_be_asked && marks.contains(mark));
                let left: Vec<_> = noted.into_iter().filter(is_left).collect();
                judging.forget_asked(&left);
                Ok(Asked::NotPermitted)
            }
            Err(CallFailure::Refused) => Err(Failed {
                class: "model_failed",
                refused: session_deleted.then_some(statements),
            }),
        }
    }

    /// Starts the call in `session` and waits for its reply, each for what
    /// `remaining` leaves of the call's wait. The user's file is asked ahead
    /// of each send, and of the one that the producer repeats where it does
    /// not know whether the first arrived. So is `is_wanted`, whether a route of
    /// the project is open still: the connect and the read of the rows lie
    /// behind the run's own look, and nobody is there for the call once the
    /// last one has closed. With nothing left of the wait
    /// behind that look none goes out, and the call ends as `timed_out`.
    async fn call(
        &self,
        producer: &mut (dyn HistorySummarizerProducerDriver + Send),
        (session, prompt): (&str, &str),
        remaining: impl Fn() -> Duration + Sync,
        is_wanted: impl Fn() -> bool + Sync,
        pending: Option<PendingCall>,
        attached: &mut Option<AttachedCall>,
    ) -> Result<String, CallFailure> {
        let in_time = || !remaining().is_zero();
        let held_back = AtomicBool::new(false);
        // A send that was let go can have arrived, however the start ends.
        let let_go = AtomicBool::new(false);
        let may_send = || {
            let word = off_the_workers(|| self.consent.word());
            let is_permitted =
                is_wanted() && (word.models()).is_some_and(|named| named.permits(&self.model));
            held_back.store(!is_permitted, Ordering::Relaxed);
            // The look can use up what was left of the wait, and no timeout ends this call of the gate.
            let goes = is_permitted && in_time();
            let_go.fetch_or(goes, Ordering::Relaxed);
            goes
        };
        let out_of_time = || {
            if let_go.load(Ordering::Relaxed) {
                CallFailure::Class("timed_out")
            } else {
                CallFailure::Unsent("timed_out")
            }
        };
        let started = tokio::time::timeout(
            remaining(),
            producer.start_with_generation_gated(
                session,
                super::SYSTEM_PROMPT,
                prompt,
                &self.model,
                MAX_OUTPUT_TOKENS,
                &may_send,
            ),
        )
        .await;
        let handle = match started {
            Ok(Ok(handle)) => handle,
            Ok(Err(HistorySummarizerProducerError::TimedOut)) | Err(_) => {
                return Err(out_of_time());
            }
            Ok(Err(error)) if error.is_host_terminal() && error.is_unsent() => {
                return Err(CallFailure::Unsent("model_failed"));
            }
            // The producer asks once more ahead of a repeat, and gives the end of the first send where that is refused.
            Ok(Err(error)) if held_back.load(Ordering::Relaxed) => {
                let sent = error.send_outcome() != Some(HistorySummarizerSendOutcome::NotSent);
                return Err(CallFailure::NotPermitted { may_be_asked: sent });
            }
            Ok(Err(_)) if !in_time() => return Err(out_of_time()),
            Ok(Err(_)) => return Err(CallFailure::Class("model_failed")),
        };
        *attached = model_usage::attach(pending, || producer.claim_usage_receipt(&handle.run_id));
        match producer
            .await_output_with_timeout(&handle.run_id, remaining())
            .await
        {
            Ok(output) if output.length_capped => Err(CallFailure::OutputCapped),
            Ok(output) => Ok(output.text),
            Err(HistorySummarizerProducerError::TimedOut) => Err(CallFailure::Class("timed_out")),
            Err(error) if may_refuse(&error) => Err(CallFailure::Refused),
            Err(HistorySummarizerProducerError::RunFailed { detail, .. })
                if detail.starts_with(backend::PI_NO_MODEL_MESSAGE) =>
            {
                Err(CallFailure::Unsent("model_failed"))
            }
            Err(_) => Err(CallFailure::Class("model_failed")),
        }
    }

    /// Writes the marks of one reply. The wait for the Kernel's writer
    /// ends `commit_wait` after the write began.
    async fn record(&self, marks: Vec<(String, Mark)>) -> bool {
        let kernel = Arc::clone(&self.kernel);
        let project = self.project.clone();
        let model = self.model.clone();
        let wait = self.commit_wait;
        kernel_routes::blocking(move || {
            let deadline = Instant::now() + wait;
            kernel.kernel_store().is_ok_and(|store| {
                super::record(&store, &project, &marks, &model, deadline).is_ok()
            })
        })
        .await
        .unwrap_or(false)
    }
}

/// The id of one call's execution session: the judging's prefix and 64
/// bits of a digest over the project, the batch, and eight random bytes
/// drawn for the call, which makes a repeat of an earlier call's id
/// unlikely. `None` when the system's random source fails to fill the
/// bytes.
fn session_id(project: &ProjectBinding, batch: usize) -> Option<String> {
    let mut nonce = [0_u8; 8];
    getrandom::getrandom(&mut nonce).ok()?;
    let nonce: String = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
    let digest = super::digest(&[project.digest(), &nonce, &batch.to_string()]);
    Some(format!("{SESSION_PREFIX}{}", &digest[..16]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_project_holds_one_slot_and_the_daemon_two() {
        let judging = Arc::new(Judging::default());
        let first = judging.admit("project-a").expect("the first run");
        assert!(judging.admit("project-a").is_none(), "one run per project");
        let second = judging.admit("project-b").expect("the second run");
        assert!(judging.admit("project-c").is_none(), "two runs at once");
        drop(first);
        let third = judging.admit("project-c").expect("a freed slot is taken");
        assert!(judging.admit("project-a").is_none(), "two runs at once");
        assert!(judging.running(), "a held slot reads as a live run");
        drop((second, third));
        assert!(judging.state().running.is_empty());
        assert!(!judging.running());
        assert!(judging.admit("project-a").is_some());
    }

    #[test]
    fn the_asked_set_empties_when_a_batch_would_pass_its_bound() {
        let judging = Judging::default();
        let ids = |range: std::ops::Range<usize>| -> Vec<String> {
            range.map(|index| format!("bom_{index}")).collect()
        };
        judging.note_asked(ids(0..MAX_ASKED));
        assert!(judging.asked("bom_0") && judging.asked(&format!("bom_{}", MAX_ASKED - 1)));
        judging.note_asked(ids(MAX_ASKED..MAX_ASKED + 40));
        assert!(!judging.asked("bom_0"));
        assert!(judging.asked(&format!("bom_{MAX_ASKED}")));
        assert_eq!(judging.state().asked.len(), 40);
    }

    /// A run's reservation covers the payload bytes of its read and the
    /// texts of its call. The read's response holds one read byte cap of
    /// lasting rows and one work byte cap, and its page in flight one cap
    /// more. The call's texts are 40 statements of 600 characters of up to
    /// four bytes under 36-byte ids, the prompt built from them, and the
    /// reply, counted at a nominal 16 bytes for each requested token.
    #[test]
    fn a_runs_reservation_covers_its_reads_payloads_and_its_calls_texts() {
        let cap = crate::kernel_routes::read::MAX_READ_ROW_BYTES as u64;
        let work_cap = cap / crate::canonical_memory::WORK_READ_DIVISOR as u64;
        let walk = cap + work_cap + cap;
        let statements =
            (super::super::MAX_ROWS_PER_CALL * (super::super::MAX_STATEMENT_CHARS * 4 + 36)) as u64;
        let call = 2 * statements + u64::from(MAX_OUTPUT_TOKENS) * 16;
        assert!(
            RUN_WORKING_BYTES >= walk + call,
            "a run reserves {RUN_WORKING_BYTES} bytes and holds {walk} of the walk and {call} of the call"
        );
        assert_eq!(
            RETAINED_BYTES_BOUND,
            (8192 + 2) * 128 + 2 * RUN_WORKING_BYTES,
            "the asked set and the running set at their bounds, and two runs"
        );
    }

    #[test]
    fn each_call_runs_in_a_session_of_its_own_under_the_modules_prefix() {
        let project = ProjectBinding::new(std::path::Path::new("/workspace/project"));
        let first = session_id(&project, 0).expect("the system gives random bytes");
        let second = session_id(&project, 0).expect("the system gives random bytes");
        assert!(
            first.starts_with("eidnara-block_order:") && first.len() == 36,
            "{first}"
        );
        assert_ne!(first, second);
    }
}
