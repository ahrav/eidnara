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

/// Runs under way at once in the daemon. A run's calls share the host's
/// model execution with the summarizer firings a session waits on, so the
/// background judging waits on two calls of it at most. A run keeps its
/// slot until the producer has answered the deletion of its call's
/// execution session; when that deletion fails, the run ends and its slot
/// is freed while the host may still hold the execution. One of the two
/// slots may be a given project's ([`Judging::admit`]): two runs of one
/// project would ask about the same rows.
const MAX_RUNS: usize = 2;
/// Batches one run asks about, one call each. A call is one request to the
/// host's model execution; the producer sends it once more when its answer
/// is lost, and the host's adapter may send a run to the provider again
/// after a refusal, inside the same [`CALL_WAIT`]. A drained queue
/// therefore starts at most four batches of 40 rows, and a project with
/// more unjudged rows (its first sessions after the daemon gains the
/// judging) is worked through over the following drains, newest rows first.
const MAX_BATCHES: usize = 4;
/// Output tokens one call requests. A reply is 40 lines of a number and a
/// word, under 400 tokens; the rest is room for a model that reasons before
/// it answers, since a reply that reaches the bound is discarded whole.
const MAX_OUTPUT_TOKENS: u32 = 4096;
/// How long a run waits for one call, from its connect to its reply: the
/// time [`MAX_OUTPUT_TOKENS`] take at 50 tokens a second, 82 seconds,
/// rounded up. No session waits on the call. The deletion of the call's
/// execution session follows under the producer's own request budget.
const CALL_WAIT: Duration = Duration::from_secs(90);
/// Mark ids the asked set holds: the most rows one project read returns
/// ([`crate::kernel_routes::read::MAX_READ_ROWS`]).
const MAX_ASKED: usize = crate::kernel_routes::read::MAX_READ_ROWS;
const SESSION_PREFIX: &str = "eidnara-block_order:";

/// The bytes one run reserves: a capture worker's. A run makes the read of
/// the project's stored memories that a capture worker makes for its
/// extraction, and holds less beside it: 40 statements of at most 600
/// characters under ids of 36 bytes, the prompt built from them, and the
/// reply. The reservation counts the read's payload bytes and buffers as
/// the worker's does, and the project's serving-order list is outside it,
/// as it is for every bounded read of the domain.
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
    /// that holds no mark is asked about again. Rows whose marks were
    /// recorded count toward the bound, so the set empties once per
    /// [`MAX_ASKED`] rows asked about, which is when a row whose call failed
    /// gets its next call.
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

/// Why a call returned no answer.
enum Ended {
    /// The daemon's token was cancelled while the call waited.
    Cancelled,
    /// The call failed with this class before it asked about a row.
    Failed(&'static str),
}

/// One call's rows and what the model said about them.
struct Answer {
    statements: Vec<Statement>,
    /// The reply, or the class of the call's failure.
    reply: Result<String, &'static str>,
    /// Whether the call's execution session was deleted.
    session_deleted: bool,
}

impl Run {
    /// Judges the project's unjudged rows, a batch per call, and returns the
    /// class of the failure that ended the run. A run that ends because no
    /// row is left to ask about, because its batches are spent, because its
    /// call's session stayed undeleted (which the call reported), or
    /// because the daemon's token was cancelled returns no class.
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
            match self.unjudged(&slot.judging).await {
                Ok(rows) if rows.is_empty() => return None,
                Ok(_) => {}
                Err(class) => return Some(class),
            }
            let answer = match self.ask(&slot.judging, factory, batch).await {
                Ok(Some(answer)) => answer,
                Ok(None) | Err(Ended::Cancelled) => return None,
                Err(Ended::Failed(class)) => return Some(class),
            };
            let reply = match answer.reply {
                Ok(reply) => reply,
                Err(class) => return Some(class),
            };
            let marks: Vec<(String, Mark)> = super::parse(&reply, answer.statements.len())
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

    async fn unjudged(&self, judging: &Arc<Judging>) -> Result<Vec<Statement>, &'static str> {
        let kernel = Arc::clone(&self.kernel);
        let project = self.project.clone();
        let judging = Arc::clone(judging);
        kernel_routes::blocking(move || {
            let Ok(store) = kernel.kernel_store() else {
                return Ok(Vec::new());
            };
            super::unjudged(&store, &project, |mark| judging.asked(mark))
                .map_err(|_| "rows_unreadable")
        })
        .await
        .unwrap_or(Err("rows_unreadable"))
    }

    /// Makes one model call in an execution session of its own and deletes
    /// the session. The rows the prompt shows are read after the producer's
    /// connection stands, so the wait for a connection lies before the read
    /// and a row withdrawn during that wait is in no prompt; `None` when
    /// that read finds no row. The session's route opens and the request is
    /// sent after the read, so a row withdrawn after the read can still be
    /// in the prompt. The wait for the connection, the start, and the reply
    /// ends [`CALL_WAIT`] after the call began; the read between them runs
    /// to its end, as every read of the project's memories does.
    ///
    /// The deletion runs under the producer's request budget, and the run
    /// keeps its slot through it. A session the host acknowledged as
    /// deleted counts as deleted when only the close of the connection
    /// failed afterwards. A deletion that failed while the daemon's token
    /// stands is reported as `session_not_deleted`, whatever the call's own
    /// outcome, and ends the run.
    ///
    /// When the daemon's token is cancelled while the call waits, the call
    /// ends at once and sends no deletion. In a shutdown of the whole host
    /// the host settles the call's routes first: the call then ends as a
    /// failed call, and the host's model execution ends its runs and their
    /// sessions in its own drain.
    async fn ask(
        &self,
        judging: &Arc<Judging>,
        factory: &dyn HistorySummarizerProducerFactory,
        batch: usize,
    ) -> Result<Option<Answer>, Ended> {
        let deadline = tokio::time::Instant::now() + CALL_WAIT;
        let remaining = || deadline.saturating_duration_since(tokio::time::Instant::now());
        let connect = factory.connect(
            &self.project_root,
            &self.harness,
            &self.credential_fingerprints,
        );
        let mut producer = tokio::select! {
            biased;
            () = self.cancel.cancelled() => return Err(Ended::Cancelled),
            connected = tokio::time::timeout(remaining(), connect) => match connected {
                Ok(Ok(producer)) => producer,
                Ok(Err(_)) => return Err(Ended::Failed("connect_failed")),
                Err(_) => return Err(Ended::Failed("timed_out")),
            },
        };
        let statements = match self.unjudged(judging).await {
            Ok(statements) if statements.is_empty() => return Ok(None),
            Ok(statements) => statements,
            Err(class) => return Err(Ended::Failed(class)),
        };
        judging.note_asked(
            statements
                .iter()
                .map(|statement| super::mark_id(&self.project, &statement.memory))
                .collect(),
        );
        let session = session_id(&self.project, batch);
        let prompt = super::prompt(&statements);
        let call = self.call(producer.as_mut(), &session, &prompt, remaining);
        let reply = tokio::select! {
            biased;
            () = self.cancel.cancelled() => return Err(Ended::Cancelled),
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
            reply,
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

fn session_id(project: &ProjectBinding, batch: usize) -> String {
    let mut nonce = [0_u8; 8];
    let _ = getrandom::getrandom(&mut nonce);
    let nonce: String = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
    let digest = super::digest(&[project.digest(), &nonce, &batch.to_string()]);
    format!("{SESSION_PREFIX}{}", &digest[..16])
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

    /// A run reserves a capture worker's bytes: it makes that worker's read
    /// of the project's memories, and what it holds across its call (40
    /// statements of 600 characters of up to four bytes under 36-byte ids,
    /// the prompt built from them, and a reply of the requested tokens at
    /// 16 bytes each) fits the four mebibytes the worker reserves beside
    /// its read.
    #[test]
    fn a_run_reserves_a_capture_workers_bytes_and_its_call_fits_beside_the_read() {
        let statements =
            (super::super::MAX_ROWS_PER_CALL * (super::super::MAX_STATEMENT_CHARS * 4 + 36)) as u64;
        let call = 2 * statements + u64::from(MAX_OUTPUT_TOKENS) * 16;
        assert!(call <= 4 * 1024 * 1024, "{call}");
        assert_eq!(
            RUN_WORKING_BYTES,
            crate::memory_capture::WORKER_RETAINED_BYTES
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
        let (first, second) = (session_id(&project, 0), session_id(&project, 0));
        assert!(
            first.starts_with("eidnara-block_order:") && first.len() == 36,
            "{first}"
        );
        assert_ne!(first, second);
    }
}
