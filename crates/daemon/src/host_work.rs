//! Model work that a bound host runs in the daemon's place.
//!
//! A Context route whose `route.open` lists the consumer capability [`OFFER`] says that its host runs model calls
//! itself, under its own accounting. While such a route of a project and harness stands, a model run that the daemon
//! would start for that project and harness is put on the [`Desk`] in place of a ModelExecution run: the host takes it
//! with [`NEXT`], which hands out the system text, the prompt, the model and the time the answer may take, and answers
//! it with [`SUBMIT`], by an output or by an error word. [`STATUS`] says whether a lease is still wanted, which is how
//! a host learns that the daemon gave a run up. The daemon starts no model call of its own for that binding.
//!
//! The desk is process-local, as the leases of memory capture are: a daemon that starts again holds no work, and the
//! caller of the run makes it anew.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use host_runtime::RouteHandle;
use serde_json::{Value, json};
use tokio::sync::oneshot;

use crate::dispatch::PreparedOutcome;
use crate::history_summarizer::HistorySummarizerProducerDriver;
use crate::history_summarizer_producer::{
    HistorySummarizerProducerError, ProducerOutput, RunHandle, RunState,
};
use crate::{HandlerCore, HistorySummarizerProducerFactory, invalid_params_error, respond};

/// The consumer capability by which a route offers to run model work.
pub(crate) const OFFER: &str = "model_work";
pub(crate) const NEXT: &str = "model.work.next";
pub(crate) const SUBMIT: &str = "model.work.submit";
pub(crate) const STATUS: &str = "model.work.status";

/// How long a host has for one answer, from the moment the daemon asks for the run: the bound of an extraction that
/// memory capture hands out.
const MAX_DURATION: Duration = Duration::from_secs(90);
/// The output tokens of a run whose caller names none.
const DEFAULT_MAX_OUTPUT_TOKENS: u32 = 8192;
/// The error words a host may answer with. `refused` is the host's no to the run itself.
const ERRORS: [&str; 5] = [
    "refused",
    "cancelled",
    "provider_unavailable",
    "model_failed",
    "output_limit",
];

type Answer = Result<ProducerOutput, &'static str>;

struct Item {
    project_root: PathBuf,
    harness: String,
    system: String,
    prompt: String,
    model: String,
    max_output_tokens: u32,
    deadline: Instant,
    /// The item's place among those of its desk, oldest first.
    order: u64,
    /// Whether a host has taken the item.
    is_out: bool,
    /// The run's waiter, until an answer is taken or the run is given up.
    answer: Option<oneshot::Sender<Answer>>,
}

#[derive(Default)]
struct Held {
    /// The routes that offer, with the project root and the harness each was opened with.
    offers: HashMap<RouteHandle, (PathBuf, String)>,
    /// The runs that wait for a host or for its answer, by lease. A run that was given up stays, without its waiter,
    /// until its driver closes, so that [`STATUS`] can say `cancelled`.
    items: HashMap<String, Item>,
    issued: u64,
}

/// The work that waits for hosts, and the routes that offered to take it.
#[derive(Default)]
pub(crate) struct Desk(Mutex<Held>);

impl Desk {
    fn held(&self) -> std::sync::MutexGuard<'_, Held> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Notes that `route`, opened with `project_root` and `harness`, offers to run model work.
    pub(crate) fn offer(&self, route: RouteHandle, project_root: &Path, harness: &str) {
        let offer = (project_root.to_path_buf(), harness.to_owned());
        self.held().offers.insert(route, offer);
    }

    pub(crate) fn withdraw(&self, route: RouteHandle) {
        self.held().offers.remove(&route);
    }

    fn is_offered(&self, project_root: &Path, harness: &str) -> bool {
        let held = self.held();
        let mut offers = held.offers.values();
        offers.any(|(root, word)| root == project_root && word == harness)
    }

    fn post(&self, mut item: Item) -> (String, oneshot::Receiver<Answer>) {
        let (answer, waiter) = oneshot::channel();
        item.answer = Some(answer);
        let mut held = self.held();
        held.issued += 1;
        item.order = held.issued;
        let mut nonce = [0u8; 12];
        getrandom::getrandom(&mut nonce).expect("OS entropy for a lease");
        let nonce: String = nonce.iter().map(|byte| format!("{byte:02x}")).collect();
        let lease = format!("{nonce}{:08x}", held.issued);
        held.items.insert(lease.clone(), item);
        (lease, waiter)
    }

    /// Gives a run up: its waiter goes, and its lease answers `cancelled` until the driver closes.
    fn give_up(&self, lease: &str) {
        if let Some(item) = self.held().items.get_mut(lease) {
            item.answer = None;
        }
    }

    fn forget(&self, lease: &str) {
        self.held().items.remove(lease);
    }

    fn state(&self, lease: &str) -> &'static str {
        match self.held().items.get(lease) {
            None => "gone",
            Some(item) if item.answer.is_none() => "cancelled",
            Some(item) if Instant::now() >= item.deadline => "late",
            Some(item) if item.is_out => "out",
            Some(_) => "waiting",
        }
    }
}

/// Hands the runs of a project and harness with an offering route to the desk, and every other run to `inner`.
pub(crate) struct Factory {
    pub(crate) inner: Arc<dyn HistorySummarizerProducerFactory>,
    pub(crate) desk: Arc<Desk>,
}

#[async_trait::async_trait]
impl HistorySummarizerProducerFactory for Factory {
    async fn connect(
        &self,
        project_root: &Path,
        harness: &str,
        credential_fingerprints: &std::collections::BTreeMap<String, String>,
    ) -> Result<Box<dyn HistorySummarizerProducerDriver + Send>, HistorySummarizerProducerError>
    {
        if !self.desk.is_offered(project_root, harness) {
            return (self.inner)
                .connect(project_root, harness, credential_fingerprints)
                .await;
        }
        Ok(Box::new(Driver {
            desk: Arc::clone(&self.desk),
            project_root: project_root.to_path_buf(),
            harness: harness.to_owned(),
            runs: HashMap::new(),
        }))
    }
}

/// A run of this driver: its waiter until the answer is read, and the answer behind that.
enum Run {
    Waiting(oneshot::Receiver<Answer>, Instant),
    Answered(ProducerOutput),
}

/// One caller's runs on the desk. A run's id is its lease.
struct Driver {
    desk: Arc<Desk>,
    project_root: PathBuf,
    harness: String,
    runs: HashMap<String, Run>,
}

impl Driver {
    /// Waits for the answer of `run_id` until the run's own deadline, or until `limit` where that comes first. A wait
    /// that `limit` ends leaves the run with the host; one that the deadline ends gives the run up.
    async fn answer(
        &mut self,
        run_id: &str,
        limit: Option<Duration>,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        let (waiter, deadline) = match self.runs.get_mut(run_id) {
            None => {
                return Err(HistorySummarizerProducerError::Protocol(
                    "no such run".to_owned(),
                ));
            }
            Some(Run::Answered(output)) => return Ok(output.clone()),
            Some(Run::Waiting(waiter, deadline)) => (waiter, *deadline),
        };
        let until = limit.map_or(deadline, |limit| deadline.min(Instant::now() + limit));
        let answer = tokio::select! {
            answer = waiter => answer,
            () = tokio::time::sleep_until(until.into()) => {
                if until >= deadline {
                    self.desk.give_up(run_id);
                }
                return Err(HistorySummarizerProducerError::TimedOut);
            }
        };
        self.desk.forget(run_id);
        match answer {
            Ok(Ok(output)) => {
                self.runs
                    .insert(run_id.to_owned(), Run::Answered(output.clone()));
                Ok(output)
            }
            Ok(Err(word)) => {
                self.runs.remove(run_id);
                Err(HistorySummarizerProducerError::RunFailed {
                    run_id: run_id.to_owned(),
                    detail: format!("the host answered {word}"),
                    classification: None,
                    class_field_present: false,
                })
            }
            Err(_) => {
                self.runs.remove(run_id);
                Err(HistorySummarizerProducerError::aborted(
                    "the run was given up",
                ))
            }
        }
    }
}

#[async_trait::async_trait]
impl HistorySummarizerProducerDriver for Driver {
    async fn bind_session(
        &mut self,
        _session_id: &str,
    ) -> Result<(), HistorySummarizerProducerError> {
        Ok(())
    }

    async fn start(
        &mut self,
        session_id: &str,
        system: &str,
        prompt: &str,
        model: &str,
    ) -> Result<RunHandle, HistorySummarizerProducerError> {
        self.start_with_generation(session_id, system, prompt, model, DEFAULT_MAX_OUTPUT_TOKENS)
            .await
    }

    async fn start_with_generation(
        &mut self,
        _session_id: &str,
        system: &str,
        prompt: &str,
        model: &str,
        max_output_tokens: u32,
    ) -> Result<RunHandle, HistorySummarizerProducerError> {
        let deadline = Instant::now() + MAX_DURATION;
        let (lease, waiter) = self.desk.post(Item {
            project_root: self.project_root.clone(),
            harness: self.harness.clone(),
            system: system.to_owned(),
            prompt: prompt.to_owned(),
            model: model.to_owned(),
            max_output_tokens,
            deadline,
            order: 0,
            is_out: false,
            answer: None,
        });
        self.runs
            .insert(lease.clone(), Run::Waiting(waiter, deadline));
        Ok(RunHandle { run_id: lease })
    }

    async fn await_output(
        &mut self,
        run_id: &str,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        self.answer(run_id, None).await
    }

    async fn await_output_with_timeout(
        &mut self,
        run_id: &str,
        timeout: Duration,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        self.answer(run_id, Some(timeout)).await
    }

    async fn redrain_output_with_timeout(
        &mut self,
        run_id: &str,
        timeout: Duration,
    ) -> Result<ProducerOutput, HistorySummarizerProducerError> {
        self.answer(run_id, Some(timeout)).await
    }

    async fn status(&mut self, run_id: &str) -> Result<RunState, HistorySummarizerProducerError> {
        Ok(match self.runs.get(run_id) {
            None => RunState::Missing { detail: None },
            Some(Run::Answered(_)) => RunState::Terminal,
            Some(Run::Waiting(..)) => match self.desk.state(run_id) {
                "waiting" | "out" => RunState::Active,
                _ => RunState::Terminal,
            },
        })
    }

    async fn cancel(&mut self, run_id: &str) -> Result<(), HistorySummarizerProducerError> {
        self.desk.give_up(run_id);
        Ok(())
    }

    async fn close(&mut self) -> Result<(), HistorySummarizerProducerError> {
        for (lease, _) in self.runs.drain() {
            self.desk.forget(&lease);
        }
        Ok(())
    }
}

impl Drop for Driver {
    fn drop(&mut self) {
        // A driver that is dropped with a run out leaves no item that a host could still answer.
        for lease in self.runs.keys() {
            self.desk.forget(lease);
        }
    }
}

impl Desk {
    /// The oldest run of `project_root` and `harness` that no host has taken, handed to `route`.
    fn next(&self, route: RouteHandle, project_root: &Path, harness: &str) -> Value {
        let mut held = self.held();
        if !held.offers.contains_key(&route) {
            return json!({"state": "not_offered"});
        }
        let now = Instant::now();
        let waiting = held.items.iter_mut().filter(|(_, item)| {
            !item.is_out
                && item.answer.is_some()
                && now < item.deadline
                && item.project_root == project_root
                && item.harness == harness
        });
        let Some((lease, item)) = waiting.min_by_key(|(_, item)| item.order) else {
            return json!({"state": "idle"});
        };
        item.is_out = true;
        json!({
            "state": "work",
            "lease": lease,
            "model": item.model,
            "system": item.system,
            "prompt": item.prompt,
            "max_output_tokens": item.max_output_tokens,
            "max_duration_ms": item.deadline.saturating_duration_since(now).as_millis() as u64,
        })
    }

    /// Takes a host's answer to `lease`: `taken` where the run still waits for it, and `stale` for a lease that was
    /// answered, given up, never handed out, past its time, or of another project or harness.
    fn submit(
        &self,
        project_root: &Path,
        harness: &str,
        lease: &str,
        answer: Answer,
    ) -> &'static str {
        let mut held = self.held();
        let wanted = held.items.get(lease).is_some_and(|item| {
            item.is_out
                && item.answer.is_some()
                && Instant::now() < item.deadline
                && item.project_root == project_root
                && item.harness == harness
        });
        if !wanted {
            return "stale";
        }
        let waiter = held.items.remove(lease).and_then(|item| item.answer);
        match waiter.map(|waiter| waiter.send(answer)) {
            Some(Ok(())) => "taken",
            _ => "stale",
        }
    }
}

impl HandlerCore {
    pub(crate) fn handle_model_work_next(
        &self,
        channel: RouteHandle,
        request: &Value,
    ) -> PreparedOutcome {
        match self.closed_binding(channel, request, NEXT, &[], "model work") {
            Ok((_, binding)) => respond(self.host_work.next(
                channel,
                &binding.project_root,
                &binding.harness,
            )),
            Err(error) => error,
        }
    }

    pub(crate) fn handle_model_work_status(
        &self,
        channel: RouteHandle,
        request: &Value,
    ) -> PreparedOutcome {
        if let Err(error) = self.closed_binding(channel, request, STATUS, &["lease"], "model work")
        {
            return error;
        }
        match request.get("lease").and_then(Value::as_str) {
            Some(lease) => respond(json!({"state": self.host_work.state(lease)})),
            None => invalid_params_error("model.work.status requires a lease"),
        }
    }

    pub(crate) fn handle_model_work_submit(
        &self,
        channel: RouteHandle,
        request: &Value,
    ) -> PreparedOutcome {
        let fields = ["lease", "output", "model", "error"];
        let binding = match self.closed_binding(channel, request, SUBMIT, &fields, "model work") {
            Ok((_, binding)) => binding,
            Err(error) => return error,
        };
        let text = |field: &str| request.get(field).and_then(Value::as_str);
        let Some(lease) = text("lease") else {
            return invalid_params_error("model.work.submit requires a lease");
        };
        let answer: Answer = match (text("output"), text("error")) {
            (Some(output), None) if output.len() <= 131_072 => Ok(ProducerOutput {
                text: output.to_owned(),
                length_capped: false,
                model: text("model").map(str::to_owned),
            }),
            (None, Some(error)) => match ERRORS.iter().find(|word| **word == error) {
                Some(word) => Err(*word),
                None => return invalid_params_error("model.work.submit error is no error word"),
            },
            _ => {
                return invalid_params_error(
                    "model.work.submit takes an output of at most 131072 bytes or an error",
                );
            }
        };
        let state = (self.host_work).submit(&binding.project_root, &binding.harness, lease, answer);
        respond(json!({"state": state}))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROOT: &str = "/workspace/project";
    const WORD: &str = "thirdhost";

    fn route(channel: u16) -> RouteHandle {
        RouteHandle { channel, epoch: 1 }
    }

    fn driver(desk: &Arc<Desk>) -> Driver {
        Driver {
            desk: Arc::clone(desk),
            project_root: PathBuf::from(ROOT),
            harness: WORD.to_owned(),
            runs: HashMap::new(),
        }
    }

    fn output(text: &str) -> Answer {
        Ok(ProducerOutput {
            text: text.to_owned(),
            length_capped: false,
            model: None,
        })
    }

    /// The lease of the work that the desk hands to `route`.
    fn taken(desk: &Desk, channel: u16) -> String {
        let work = desk.next(route(channel), Path::new(ROOT), WORD);
        assert_eq!(work["state"], "work", "{work}");
        work["lease"].as_str().expect("a lease").to_owned()
    }

    /// A run is handed to a route that offered, once, with what its caller gave; the first answer is the run's
    /// output and a second one is stale. A desk that handed the run to a route that never offered, or that took
    /// the second answer, would fail here.
    #[tokio::test(start_paused = true)]
    async fn a_run_goes_to_the_host_that_offered_and_takes_one_answer() {
        let desk = Arc::new(Desk::default());
        desk.offer(route(1), Path::new(ROOT), WORD);
        let mut driver = driver(&desk);
        let run = driver
            .start("s", "system text", "prompt text", "p/m")
            .await
            .unwrap();

        let stranger = desk.next(route(2), Path::new(ROOT), WORD);
        assert_eq!(stranger, json!({"state": "not_offered"}));
        let work = desk.next(route(1), Path::new(ROOT), WORD);
        assert_eq!(
            (&work["system"], &work["prompt"], &work["model"],),
            (&json!("system text"), &json!("prompt text"), &json!("p/m")),
        );
        // What is left of the run's 90 seconds when it is handed out, in whole milliseconds.
        let left = work["max_duration_ms"].as_u64().expect("the time left");
        assert!((89_000..=90_000).contains(&left), "{left}");
        assert_eq!(
            desk.next(route(1), Path::new(ROOT), WORD),
            json!({"state": "idle"})
        );

        let lease = work["lease"].as_str().unwrap();
        assert_eq!(
            desk.submit(Path::new("/another"), WORD, lease, output("x")),
            "stale"
        );
        assert_eq!(
            desk.submit(Path::new(ROOT), WORD, lease, output("the answer")),
            "taken"
        );
        assert_eq!(
            desk.submit(Path::new(ROOT), WORD, lease, output("again")),
            "stale"
        );
        assert_eq!(
            driver.await_output(&run.run_id).await.unwrap().text,
            "the answer"
        );
    }

    /// A refusal ends the run as a failure, an answer behind the run's time is stale and the run times out, and a
    /// run that its caller gave up says `cancelled` and takes no answer.
    #[tokio::test(start_paused = true)]
    async fn a_refused_a_late_and_a_given_up_run_store_no_answer() {
        let desk = Arc::new(Desk::default());
        desk.offer(route(1), Path::new(ROOT), WORD);
        let mut driver = driver(&desk);

        let refused = driver.start("s", "", "one", "p/m").await.unwrap();
        let lease = taken(&desk, 1);
        assert_eq!(
            desk.submit(Path::new(ROOT), WORD, &lease, Err("refused")),
            "taken"
        );
        let failure = driver.await_output(&refused.run_id).await.unwrap_err();
        assert!(
            failure.to_string().contains("the host answered refused"),
            "{failure}"
        );

        let late = driver.start("s", "", "two", "p/m").await.unwrap();
        let lease = taken(&desk, 1);
        let waited = driver.await_output(&late.run_id).await;
        assert!(
            matches!(waited, Err(HistorySummarizerProducerError::TimedOut)),
            "{waited:?}"
        );
        assert_eq!(desk.state(&lease), "cancelled");
        assert_eq!(
            desk.submit(Path::new(ROOT), WORD, &lease, output("too late")),
            "stale"
        );

        let given_up = driver.start("s", "", "three", "p/m").await.unwrap();
        let lease = taken(&desk, 1);
        driver.cancel(&given_up.run_id).await.unwrap();
        assert_eq!(desk.state(&lease), "cancelled");
        assert_eq!(
            desk.submit(Path::new(ROOT), WORD, &lease, output("unwanted")),
            "stale"
        );
        driver.close().await.unwrap();
        assert_eq!(desk.state(&lease), "gone");
    }
}
