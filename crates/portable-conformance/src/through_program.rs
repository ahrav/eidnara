//! Prototype of an outside seat: a provider that puts a client that is a program between the suite and another
//! provider, so a client in any language can be asked for the run on the scripted provider too.
//!
//! The program speaks the contract on both sides, as the example `client_filter` does: it reads request lines on
//! its standard input, writes answer lines on its standard output, and starts the gateway command that follows
//! its own arguments. [`ThroughProgram`] stands on both sides of it. In front, it writes each step's line to the
//! program as the suite built it and reads one answer line. Behind, the gateway command it hands the program is
//! a relay of two `cat` processes over a pair of named pipes, whose far end is the same thread that serves
//! [`ThroughClient`](crate::ThroughClient): it decodes the client's own line and calls the wrapped provider.
//!
//! The program gets every line, also one with a member the contract does not define, and answers such a line as
//! its client's rules have it. The answer line must decode and must encode back to the same JSON value, as the
//! provider interface asks of a provider over a process.

use std::collections::HashMap;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use portable_contract::{
    Answer, BindAnswer, BindRequest, CLIENT_GRACE_MS, FindAnswer, FindRequest, ReadAnswer,
    ReadRequest, decode_answer,
};
use serde::Serialize;
use serde_json::Value;

use crate::provider::{Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored};
use crate::through_client::{Seen, held, serve};

/// How long a Bind waits for the program's answer.
const BIND_WAIT: Duration = Duration::from_secs(120);
/// How long the program has to end once its input closes.
const CLOSE_WAIT: Duration = Duration::from_secs(10);
/// The relay the program starts as its gateway: it copies the answers' pipe to its output and its input to the
/// requests' pipe, and ends with status 0 when its input ends.
const RELAY: &str = "cat \"$1\" & exec cat > \"$2\"";

fn error(text: impl Into<String>) -> ProviderError {
    ProviderError(text.into())
}

struct Running {
    child: Child,
    input: Option<ChildStdin>,
    /// Each answer line the program wrote; the sender leaves at the end of its output.
    answers: Receiver<Vec<u8>>,
    seen: Arc<Seen>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.input = None;
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// A provider that sends every Bind, Find and Read through a client program to the provider `P`.
pub struct ThroughProgram<P> {
    inner: Arc<Mutex<P>>,
    /// The client's program and its own arguments; the gateway command follows them.
    program: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
    /// A directory of the caller's for the named pipes.
    scratch: PathBuf,
    running: HashMap<String, Running>,
    made: u64,
}

impl<P: Provider + Send + 'static> ThroughProgram<P> {
    /// A provider over `inner` that starts `program`, with `env` added to its environment, once for each gateway
    /// a case names, and makes its named pipes in `scratch`.
    pub fn new(
        inner: P,
        program: Vec<OsString>,
        env: Vec<(OsString, OsString)>,
        scratch: PathBuf,
    ) -> Self {
        Self {
            inner: Arc::new(Mutex::new(inner)),
            program,
            env,
            scratch,
            running: HashMap::new(),
            made: 0,
        }
    }

    /// Starts the program for `gateway`: two named pipes, the far end that serves them from the wrapped
    /// provider, and the program with the relay over those pipes as its gateway command.
    fn start(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.made += 1;
        let failed = |what: &str, cause: std::io::Error| error(format!("{what}: {cause}"));
        let requests = self.scratch.join(format!("requests-{}", self.made));
        let answers = self.scratch.join(format!("answers-{}", self.made));
        let mut mkfifo = Command::new("mkfifo");
        mkfifo.args(["-m", "600"]).arg(&requests).arg(&answers);
        let made = mkfifo.stdin(Stdio::null()).status();
        if !made.map_err(|cause| failed("mkfifo", cause))?.success() {
            return Err(error("mkfifo made no named pipes"));
        }
        let seen = Arc::new(Seen::default());
        let (inner, name, far) = (
            Arc::clone(&self.inner),
            gateway.to_owned(),
            Arc::clone(&seen),
        );
        let (read_from, write_to) = (requests.clone(), answers.clone());
        let far_end = move || {
            // Each open waits for the relay's end of its pipe: the relay's writer of requests, then its reader of
            // answers.
            let Ok(requests) = std::fs::File::open(&read_from) else {
                return;
            };
            let Ok(answers) = std::fs::OpenOptions::new().write(true).open(&write_to) else {
                return;
            };
            serve(&inner, &name, requests, answers, &far);
        };
        let spawned = thread::Builder::new().name("through-program".to_owned());
        (spawned.spawn(far_end)).map_err(|cause| failed("a thread", cause))?;
        let mut command = Command::new(&self.program[0]);
        command.args(&self.program[1..]);
        command
            .args(["sh", "-c", RELAY, "sh"])
            .arg(&answers)
            .arg(&requests);
        command.envs(self.env.iter().map(|(name, value)| (name, value)));
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        let mut child = (command.spawn()).map_err(|cause| failed("the client's program", cause))?;
        let input = child.stdin.take();
        let output = child.stdout.take().expect("standard output is piped");
        let (sender, lines) = mpsc::channel();
        let reader = move || {
            let mut output = BufReader::new(output);
            loop {
                let mut line = Vec::new();
                if !matches!(output.read_until(b'\n', &mut line), Ok(read) if read > 0)
                    || sender.send(line).is_err()
                {
                    return;
                }
            }
        };
        let spawned = thread::Builder::new().name("through-program".to_owned());
        (spawned.spawn(reader)).map_err(|cause| failed("a thread", cause))?;
        let running = Running {
            child,
            input,
            answers: lines,
            seen,
        };
        self.running.insert(gateway.to_owned(), running);
        Ok(())
    }

    /// Writes `line` to the program of `gateway`, started at its first step, and waits at most `wait` for one
    /// answer line, which must decode and encode back to its own JSON value.
    fn exchange<A: Answer + Serialize>(
        &mut self,
        gateway: &str,
        line: &[u8],
        wait: Duration,
    ) -> Result<A, ProviderError> {
        if !self.running.contains_key(gateway) {
            self.start(gateway)?;
        }
        let running = self.running.get_mut(gateway).expect("started");
        let written = (running.input.as_mut())
            .is_some_and(|input| input.write_all(line).and_then(|()| input.flush()).is_ok());
        let answered = (written.then(|| running.answers.recv_timeout(wait).ok())).flatten();
        let failure = held(&running.seen.failure).take();
        let Some(answered) = answered else {
            self.running.remove(gateway);
            return Err(
                failure.unwrap_or_else(|| error("the client's program wrote no answer line"))
            );
        };
        let answer: A = decode_answer(&answered)
            .ok_or_else(|| error("the program's answer does not decode"))?;
        let kept = serde_json::to_value(&answer).is_ok_and(|value| {
            serde_json::from_slice::<Value>(&answered).is_ok_and(|read| read == value)
        });
        kept.then_some(answer)
            .ok_or_else(|| error("the program's answer holds what its decoding does not keep"))
    }
}

/// The program's client answers a Find or a Read itself at the deadline and the grace; the margin is the
/// program's own time to write that answer.
fn with_margin(deadline_ms: u32) -> Duration {
    Duration::from_millis(u64::from(deadline_ms) + u64::from(CLIENT_GRACE_MS) + 2_000)
}

impl<P: Provider + Send + 'static> Provider for ThroughProgram<P> {
    fn build_identity(&self) -> String {
        held(&self.inner).build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.running.clear();
        held(&self.inner).open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        held(&self.inner).seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        held(&self.inner).set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.exchange(gateway, &request.line(), BIND_WAIT)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let wait = with_margin(request.request.deadline_ms);
        self.exchange(gateway, &request.line(), wait)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let wait = with_margin(request.request.deadline_ms);
        self.exchange(gateway, &request.line(), wait)
    }

    /// Closes the program's input and waits for its exit with status 0, then closes the wrapped provider's gateway.
    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        if let Some(mut running) = self.running.remove(gateway) {
            running.input = None;
            let until = Instant::now() + CLOSE_WAIT;
            let status = loop {
                match running.child.try_wait() {
                    Ok(Some(status)) => break Some(status),
                    Ok(None) if Instant::now() < until => thread::sleep(Duration::from_millis(2)),
                    _ => break None,
                }
            };
            if !status.is_some_and(|status| status.success()) {
                return Err(error(format!("the client's program ended with {status:?}")));
            }
        }
        held(&self.inner).close(gateway)
    }
}
