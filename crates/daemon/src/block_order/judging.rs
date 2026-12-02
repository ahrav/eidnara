use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio_util::sync::CancellationToken;

use super::{Mark, Statement};
use crate::history_summarizer::HistorySummarizerProducerDriver;
use crate::history_summarizer_producer::HistorySummarizerProducerError;
use crate::kernel_routes::{self, KernelOpenCoordinator, ProjectBinding};
use crate::{HandlerCore, HistorySummarizerProducerFactory, TaskAdmission};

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
/// Output tokens one call requests. A reply is 40 lines of a number and a
/// word, under 400 tokens; the rest is room for a model that reasons before
/// it answers, since a reply that reaches the bound is discarded whole.
const MAX_OUTPUT_TOKENS: u32 = 4096;
/// How long a run waits for one call, from its connect to its reply: the
/// time [`MAX_OUTPUT_TOKENS`] take at 50 tokens a second, 82 seconds,
/// rounded up. No session waits on the call.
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
/// reply. The reservation counts what the worker's counts: the payload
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

/// The daemon tracks active judging runs by project ID and skips memory IDs it has already sent for judging while the asked set holds them.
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

    fn asked(&self, mark: &str) -> bool {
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

    /// Notes rows as asked about before their call starts, so a row costs
    /// one call whether the call answers, fails, or times out, for as long
    /// as the set holds it. The set holds [`MAX_ASKED`] mark ids and empties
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
}

#[derive(Clone)]
pub(crate) struct Starter {
    judging: Arc<Judging>,
    factory: Arc<dyn HistorySummarizerProducerFactory>,
    admission: TaskAdmission,
}

pub(crate) struct Run {
    pub(crate) kernel: Arc<KernelOpenCoordinator>,
    pub(crate) commit_wait: Duration,
    pub(crate) cancel: CancellationToken,
    pub(crate) project: ProjectBinding,
    pub(crate) project_root: PathBuf,
    pub(crate) harness: String,
    pub(crate) credential_fingerprints: BTreeMap<String, String>,
    pub(crate) model: String,
}

impl HandlerCore {
    pub(crate) fn block_order_starter(&self) -> Starter {
        Starter {
            judging: Arc::clone(&self.block_order),
            factory: Arc::clone(&self.producer_factory),
            admission: self.admission(),
        }
    }
}

impl Starter {
    /// Runs the project's memory judging in the background.
    pub(crate) fn start(&self, run: Run) {
        let Some(slot) = self.judging.admit(run.project.digest()) else {
            return;
        };
        let factory = Arc::clone(&self.factory);
        let _ = self.admission.spawn(async move {
            let failed = run.judge(&slot, factory.as_ref()).await;
            let judging = Arc::clone(&slot.judging);
            drop(slot);
            if let Some(class) = failed {
                judging.report(class);
            }
        });
    }
}

/// One call's rows and what the model said about them.
struct Answer {
    statements: Vec<Statement>,
    reply: String,
    /// Whether the purge of the call's execution session counted as a
    /// deletion ([`Run::ask`]). A run whose purge did not starts no further
    /// batch.
    session_deleted: bool,
}

impl Run {
    /// Judges the project's unjudged rows, a batch per call, and returns the
    /// class of the failure that ended the run. A run returns no class when
    /// it ends because no row is left to ask about or the read of the rows
    /// failed, because its batches are spent, because the purge of its
    /// call's session did not count as a deletion (which the call reported
    /// while the daemon's token stood), or because [`Run::ask`] saw the
    /// daemon's token cancelled while a call waited.
    async fn judge(
        &self,
        slot: &Slot,
        factory: &dyn HistorySummarizerProducerFactory,
    ) -> Option<&'static str> {
        for batch in 0..MAX_BATCHES {
            if self.cancel.is_cancelled() {
                return None;
            }
            // This read tells whether the run has work. The rows a prompt
            // shows are read again once the call's connection stands.
            if self.unjudged(&slot.judging).await.is_empty() {
                return None;
            }
            let answer = match self.ask(&slot.judging, factory, batch).await {
                Ok(Some(answer)) => answer,
                Ok(None) => return None,
                Err(class) => return Some(class),
            };
            let marks: Vec<(String, Mark)> = super::parse(&answer.reply, answer.statements.len())
                .into_iter()
                .map(|(number, mark)| (answer.statements[number - 1].memory.clone(), mark))
                .collect();
            if marks.is_empty() {
                return Some("reply_unreadable");
            }
            if !self.record(marks).await {
                return Some("marks_not_recorded");
            }
            if !answer.session_deleted {
                return None;
            }
        }
        None
    }

    /// The rows a call may ask about now, or none when the Kernel is
    /// unavailable or the read of the project's memories fails: the run
    /// then ends as it does with no row left, and the next drain reads
    /// again.
    async fn unjudged(&self, judging: &Arc<Judging>) -> Vec<Statement> {
        let kernel = Arc::clone(&self.kernel);
        let project = self.project.clone();
        let judging = Arc::clone(judging);
        kernel_routes::blocking(move || {
            let store = kernel.kernel_store().ok()?;
            super::unjudged(&store, &project, |mark| judging.asked(mark)).ok()
        })
        .await
        .ok()
        .flatten()
        .unwrap_or_default()
    }

    /// Makes one model call in an execution session of its own and asks the
    /// host to delete the session. `None` is a call that leaves no reply to
    /// record and no class to report: the read after the connect found no
    /// row, or this function saw the daemon's token cancelled while the
    /// call waited for its connection, its start, or its reply. From the
    /// read on the rows are noted as asked, whether or not the request left
    /// the daemon. An error is the class of the call's failure.
    ///
    /// The rows the prompt shows are read after the producer's connection
    /// stands, so the wait for a connection lies before the read and a row
    /// withdrawn during that wait is in no prompt. The session's route
    /// opens and the request is sent after the read, so a row withdrawn
    /// after the read can still be in the prompt. The wait for the
    /// connection, the start, and the reply ends [`CALL_WAIT`] after the
    /// call began; the read between them runs to its end, as every read of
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
        batch: usize,
    ) -> Result<Option<Answer>, &'static str> {
        // A call's session id is derived from eight random bytes drawn
        // here. When the system's random source fails to fill them, the run
        // ends before the call connects or notes a row as asked.
        let Some(session) = session_id(&self.project, batch) else {
            return Err("session_id_unavailable");
        };
        let deadline = tokio::time::Instant::now() + CALL_WAIT;
        let remaining = || deadline.saturating_duration_since(tokio::time::Instant::now());
        let connect = factory.connect(
            &self.project_root,
            &self.harness,
            &self.credential_fingerprints,
        );
        let mut producer = tokio::select! {
            biased;
            () = self.cancel.cancelled() => return Ok(None),
            connected = tokio::time::timeout(remaining(), connect) => match connected {
                Ok(Ok(producer)) => producer,
                Ok(Err(_)) => return Err("connect_failed"),
                Err(_) => return Err("timed_out"),
            },
        };
        let statements = self.unjudged(judging).await;
        if statements.is_empty() {
            return Ok(None);
        }
        judging.note_asked(
            statements
                .iter()
                .map(|statement| super::mark_id(&self.project, &statement.memory))
                .collect(),
        );
        let prompt = super::prompt(&statements);
        let call = self.call(producer.as_mut(), &session, &prompt, remaining);
        let reply = tokio::select! {
            biased;
            () = self.cancel.cancelled() => return Ok(None),
            reply = call => reply,
        };
        let session_deleted = matches!(
            producer.purge_session(&session).await,
            Ok(()) | Err(HistorySummarizerProducerError::CleanupFailed { primary: None, .. })
        );
        if !session_deleted && !self.cancel.is_cancelled() {
            judging.report("session_not_deleted");
        }
        Ok(Some(Answer {
            statements,
            reply: reply?,
            session_deleted,
        }))
    }

    /// Starts the call in `session` and waits for its reply, each for what
    /// `remaining` leaves of the call's wait.
    async fn call(
        &self,
        producer: &mut (dyn HistorySummarizerProducerDriver + Send),
        session: &str,
        prompt: &str,
        remaining: impl Fn() -> Duration,
    ) -> Result<String, &'static str> {
        let started = tokio::time::timeout(
            remaining(),
            producer.start_with_generation(
                session,
                super::SYSTEM_PROMPT,
                prompt,
                &self.model,
                MAX_OUTPUT_TOKENS,
                crate::classify::CLASSIFY_TEMPERATURE,
            ),
        )
        .await;
        let handle = match started {
            Ok(Ok(handle)) => handle,
            Ok(Err(HistorySummarizerProducerError::TimedOut)) | Err(_) => {
                return Err("timed_out");
            }
            Ok(Err(_)) => return Err("model_failed"),
        };
        match producer
            .await_output_with_timeout(&handle.run_id, remaining())
            .await
        {
            Ok(output) if output.length_capped => Err("output_capped"),
            Ok(output) => Ok(output.text),
            Err(HistorySummarizerProducerError::TimedOut) => Err("timed_out"),
            Err(_) => Err("model_failed"),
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
