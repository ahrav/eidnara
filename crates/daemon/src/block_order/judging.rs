use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use tokio_util::sync::CancellationToken;

use super::Mark;
use crate::canonical_memory::CanonicalMemory;
use crate::history_summarizer_producer::HistorySummarizerProducerError;
use crate::kernel_routes::{self, KernelOpenCoordinator, ProjectBinding};
use crate::{HandlerCore, HistorySummarizerProducerFactory, TaskAdmission};

/// Runs under way at once in the daemon. A run's calls share the host's
/// model execution with the summarizer firings a session waits on, so the
/// background judging holds two calls of it at most. One of them may be a
/// given project's ([`Judging::admit`]): two runs of one project would ask
/// about the same rows.
const MAX_RUNS: usize = 2;
/// Calls one run makes. A drained queue therefore starts at most four model
/// calls about 160 rows, and a project with more unjudged rows (its first
/// sessions after the daemon gains the judging) is worked through over the
/// following drains, newest rows first.
const MAX_BATCHES: usize = 4;
/// Output tokens of one call. A reply is 40 lines of a number and a word,
/// under 400 tokens; the rest is room for a model that reasons before it
/// answers, since a reply that reaches the bound is discarded whole.
const MAX_OUTPUT_TOKENS: u32 = 4096;
/// How long one call may take from its connect to its reply: the time
/// [`MAX_OUTPUT_TOKENS`] take at 50 tokens a second, 82 seconds, rounded up.
/// No session waits on the call.
const CALL_WAIT: Duration = Duration::from_secs(90);
/// How long the deletion of a call's execution session may take. The
/// deletion follows a call that may have spent [`CALL_WAIT`], and at
/// shutdown it runs inside the daemon's drain.
const PURGE_WAIT: Duration = Duration::from_secs(2);
/// How often a write of marks looks at the capture publication gate while
/// it waits for it.
const GATE_POLL: Duration = Duration::from_millis(5);
/// Mark ids the asked set holds: the most rows one project read returns
/// ([`crate::kernel_routes::read::MAX_READ_ROWS`]).
const MAX_ASKED: usize = crate::kernel_routes::read::MAX_READ_ROWS;
const SESSION_PREFIX: &str = "eidnara-block_order:";

/// The bytes the asked set and the running set retain at their bounds: an
/// entry is a 36-byte mark id or a 64-byte project digest in a `String` in
/// a hash set, counted as 128 bytes.
pub(crate) const RETAINED_BYTES_BOUND: u64 = (MAX_ASKED as u64 + MAX_RUNS as u64) * 128;

#[derive(Default)]
pub(crate) struct Judging {
    state: Mutex<State>,
}

/// The daemon tracks active judging runs by project ID and skips memory IDs it has already sent for judging during the process lifetime.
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

    /// The classes of the runs that failed, in the order they ended.
    #[cfg(test)]
    pub(crate) fn failed(&self) -> Vec<&'static str> {
        self.state().failed.clone()
    }

    /// Notes rows as asked about before their call starts, so a row costs
    /// one call per process whether the call answers, fails, or times out.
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
    pub(crate) gate: Arc<Mutex<()>>,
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
            #[cfg(test)]
            slot.judging.state().failed.extend(failed);
            // The run's slots are free before its failure is reported, so a
            // standard error that blocks holds up no other run.
            drop(slot);
            if let Some(class) = failed {
                report(class).await;
            }
        });
    }
}

impl Run {
    /// Judges the project's unjudged rows, a batch per call, and returns the
    /// class of the failure that ended the run. A run that ends because no
    /// row is left to ask about, because its batches are spent, or because
    /// the daemon is shutting down returns no class.
    async fn judge(
        &self,
        slot: &Slot,
        factory: &dyn HistorySummarizerProducerFactory,
    ) -> Option<&'static str> {
        for batch in 0..MAX_BATCHES {
            if self.cancel.is_cancelled() {
                return None;
            }
            let rows = match self.unjudged(&slot.judging).await {
                Ok(rows) if rows.is_empty() => return None,
                Ok(rows) => rows,
                Err(class) => return Some(class),
            };
            slot.judging.note_asked(
                rows.iter()
                    .map(|row| super::mark_id(&self.project, &row.object_id))
                    .collect(),
            );
            let reply = match self.ask(factory, &rows, batch).await {
                Ok(reply) => reply,
                Err("cancelled") => return None,
                Err(class) => return Some(class),
            };
            let marks: Vec<(String, Mark)> = super::parse(&reply, rows.len())
                .into_iter()
                .map(|(number, mark)| (rows[number - 1].object_id.clone(), mark))
                .collect();
            if marks.is_empty() {
                return Some("reply_unreadable");
            }
            if !self.record(marks).await {
                return Some("marks_not_recorded");
            }
        }
        None
    }

    async fn unjudged(&self, judging: &Arc<Judging>) -> Result<Vec<CanonicalMemory>, &'static str> {
        let kernel = Arc::clone(&self.kernel);
        let project = self.project.clone();
        let judging = Arc::clone(judging);
        kernel_routes::blocking(move || {
            let Ok(store) = kernel.kernel_store() else {
                return Ok(Vec::new());
            };
            let asked = |memory: &str| judging.asked(&super::mark_id(&project, memory));
            super::unjudged(&store, &project, asked).map_err(|_| "rows_unreadable")
        })
        .await
        .unwrap_or(Err("rows_unreadable"))
    }

    /// `ask` makes one model call in a dedicated execution session, then deletes the session.
    async fn ask(
        &self,
        factory: &dyn HistorySummarizerProducerFactory,
        rows: &[CanonicalMemory],
        batch: usize,
    ) -> Result<String, &'static str> {
        let deadline = tokio::time::Instant::now() + CALL_WAIT;
        let remaining = || deadline.saturating_duration_since(tokio::time::Instant::now());
        let connect = factory.connect(
            &self.project_root,
            &self.harness,
            &self.credential_fingerprints,
        );
        let mut producer = tokio::select! {
            biased;
            () = self.cancel.cancelled() => return Err("cancelled"),
            connected = tokio::time::timeout(remaining(), connect) => match connected {
                Ok(Ok(producer)) => producer,
                Ok(Err(_)) => return Err("connect_failed"),
                Err(_) => return Err("timed_out"),
            },
        };
        let session = session_id(&self.project, batch);
        let prompt = super::prompt(rows);
        let call = async {
            let started = tokio::time::timeout(
                remaining(),
                producer.start_with_generation(
                    &session,
                    super::SYSTEM_PROMPT,
                    &prompt,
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
        };
        let reply = tokio::select! {
            biased;
            () = self.cancel.cancelled() => Err("cancelled"),
            reply = call => reply,
        };
        let _ = tokio::time::timeout(PURGE_WAIT, producer.purge_session(&session)).await;
        reply
    }

    async fn record(&self, marks: Vec<(String, Mark)>) -> bool {
        let kernel = Arc::clone(&self.kernel);
        let gate = Arc::clone(&self.gate);
        let project = self.project.clone();
        let model = self.model.clone();
        let wait = self.commit_wait;
        kernel_routes::blocking(move || {
            record_marks(&kernel, &gate, &project, &marks, &model, wait)
        })
        .await
        .unwrap_or(false)
    }
}

/// Writes the class of a failed run to standard error. The write runs on
/// the blocking pool, where a standard error that blocks holds no async
/// worker, and a write that fails loses the line.
async fn report(class: &'static str) {
    let _ = tokio::task::spawn_blocking(move || {
        use std::io::Write;
        let _ = writeln!(
            std::io::stderr().lock(),
            "daemon: block order judging ended: {class}"
        );
    })
    .await;
}

fn session_id(project: &ProjectBinding, batch: usize) -> String {
    let mut nonce = [0_u8; 8];
    let _ = getrandom::getrandom(&mut nonce);
    let nonce: String = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
    let digest = super::digest(&[project.digest(), &nonce, &batch.to_string()]);
    format!("{SESSION_PREFIX}{}", &digest[..16])
}

fn record_marks(
    kernel: &KernelOpenCoordinator,
    gate: &Mutex<()>,
    project: &ProjectBinding,
    marks: &[(String, Mark)],
    model: &str,
    wait: Duration,
) -> bool {
    let deadline = Instant::now() + wait;
    let _gate = loop {
        match gate.try_lock() {
            Ok(gate) => break gate,
            Err(std::sync::TryLockError::Poisoned(_)) => panic!("capture publication mutex"),
            Err(std::sync::TryLockError::WouldBlock) if Instant::now() >= deadline => {
                return false;
            }
            Err(std::sync::TryLockError::WouldBlock) => std::thread::sleep(GATE_POLL),
        }
    };
    let Ok(store) = kernel.kernel_store() else {
        return false;
    };
    super::record(&store, project, marks, model, deadline).is_ok()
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
