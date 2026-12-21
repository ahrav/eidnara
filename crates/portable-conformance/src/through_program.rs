//! A provider that puts a client that is a program between the suite and another provider.
//!
//! [`ThroughProgram`] wraps any provider and starts a client's program, in any language, once for each gateway a
//! case names. The program speaks the contract on both sides, as this crate's example `client_filter` does: it
//! reads request lines on its standard input, writes answer lines on its standard output, and starts as its gateway
//! the command that follows its own arguments. In front, the form writes each step's line to the program as the
//! suite built it, one line for each step, and reads one answer line, which must decode and encode back to the same
//! JSON value, as the provider interface asks of a provider over a process. Behind, the gateway command it hands
//! the program is a relay, one shell line of two `cat` processes over a pair of named pipes that the form makes
//! with `mkfifo` in a directory of its caller's. Their far end is the one of
//! [`ThroughClient`](crate::ThroughClient): it decodes each line the program's client wrote and gives its request
//! to the wrapped provider, so every answer the program passes on is the wrapped provider's.
//!
//! A Bind waits the wrapped provider's [`Provider::bind_wait`] for the program's answer, and a Find or a Read its
//! deadline, the contract's client grace and 2 s, the program's own time to write its answer. A failure of the
//! wrapped provider that ended the far end fails the step whose answer comes behind it, whatever line the program
//! wrote, and the program of that gateway is ended.
//!
//! The form's limits:
//!
//! - It is for Unix hosts alone: the relay runs under `sh` with `cat`, and the named pipes are made with `mkfifo`.
//! - The program answers the lines the contract's decoding refuses itself, a line with a member the contract does
//!   not define or a typed value out of its range, so those lines reach no provider; the run at the interface is
//!   the one that holds a provider to them.
//! - Nothing checks the request id the program uses on its gateway command: the far end answers each line under
//!   the id it holds.
//! - The program has [`ThroughProgram::START_WAIT`], or the wait [`ThroughProgram::with_start_wait`] sets, from
//!   the line of its gateway's first step for the relay to open both pipes. Past it the step fails with an error
//!   that names the bound, the program is ended, and no thread and no named pipe of the far end stays behind: the
//!   form opens the far side of each pipe itself, which ends the far end's waits.
//! - The named pipes go at the gateway's close, at the next `open`, behind a step that fails, and at the
//!   provider's drop; nothing of a run stays in the caller's directory.
//!
//! Where the program stands in a gateway's place instead, under a launcher of [`BuildProvider`](crate::BuildProvider)
//! that runs the gateway behind it, the report's build identity is the launcher's digest, and the program ends as
//! a gateway ends: with status 0 at the end of its input, and 1 behind a lost daemon.
//!
//! A run through a program, as one through a client, is a second run beside the run at the interface:
//! [`comparison`](crate::comparison) names the cases whose results differ.

use std::collections::HashMap;
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use portable_contract::{
    Answer, BindAnswer, BindRequest, CLIENT_GRACE_MS, FindAnswer, FindRequest, ReadAnswer,
    ReadRequest, decode_answer,
};
use serde::Serialize;
use serde_json::Value;

use crate::provider::{Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored};
use crate::through_client::{Seen, held, serve};

/// How long the program has to end once its input closes.
const CLOSE_WAIT: Duration = Duration::from_secs(10);
/// How long a far end has to leave once its program is ended.
const END_WAIT: Duration = Duration::from_secs(10);
/// The relay the program starts as its gateway: it copies the answers' pipe to its output and its input to the
/// requests' pipe, and ends with status 0 when its input ends.
const RELAY: &str = "cat \"$1\" & exec cat > \"$2\"";

fn error(text: impl Into<String>) -> ProviderError {
    ProviderError(text.into())
}

fn failed(what: &str, cause: std::io::Error) -> ProviderError {
    error(format!("{what}: {cause}"))
}

/// The far end of one program's relay: the thread that serves the named pipes, and the pipes' files.
struct FarEnd {
    thread: JoinHandle<()>,
    /// Takes one message once the far end has opened both pipes.
    opened: Receiver<()>,
    open: bool,
    requests: PathBuf,
    answers: PathBuf,
}

impl Drop for FarEnd {
    fn drop(&mut self) {
        // A far end that still waits in a pipe's open is released by the form's own open of both sides of each pipe,
        // which never waits; the form's side of the requests' pipe then closes, and the far end reads its end.
        let release = |path: &Path| OpenOptions::new().read(true).write(true).open(path).ok();
        let waiting = !self.open && self.opened.try_recv().is_err();
        let held_open = waiting.then(|| {
            let answers = release(&self.answers);
            let requests = release(&self.requests);
            let _ = self.opened.recv_timeout(END_WAIT);
            drop(requests);
            answers
        });
        let until = Instant::now() + END_WAIT;
        while !self.thread.is_finished() && Instant::now() < until {
            thread::sleep(Duration::from_millis(1));
        }
        drop(held_open);
        let _ = std::fs::remove_file(&self.requests);
        let _ = std::fs::remove_file(&self.answers);
    }
}

/// One gateway's program and the far end behind its relay.
struct Running {
    child: Child,
    input: Option<ChildStdin>,
    /// Each answer line the program wrote; the sender leaves at the end of its output.
    answers: Receiver<Vec<u8>>,
    seen: Arc<Seen>,
    /// Dropped behind the program, so the far end is released once no relay can still reach it.
    far: FarEnd,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.seen.retired.store(true, Ordering::SeqCst);
        self.input = None;
        if !matches!(self.child.try_wait(), Ok(Some(_))) {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

/// A provider that sends every Bind, Find and Read through a client's program to the provider `P`, by the rules of
/// the module's documentation.
pub struct ThroughProgram<P> {
    /// Rust drops fields in declaration order, so every program and far end goes before `inner`.
    running: HashMap<String, Running>,
    inner: Arc<Mutex<P>>,
    /// The client's program and its own arguments; the gateway command follows them.
    program: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
    /// A directory of the caller's for the named pipes.
    scratch: PathBuf,
    start_wait: Duration,
    made: u64,
}

impl<P: Provider + Send + 'static> ThroughProgram<P> {
    /// The default wait for the program to start its gateway command.
    pub const START_WAIT: Duration = Duration::from_secs(10);

    /// A provider over `inner` that starts `program`, its first element the program and the rest its own
    /// arguments, with `env` added to its environment, once for each gateway a case names, and makes its named
    /// pipes in `scratch`.
    pub fn new(
        inner: P,
        program: Vec<OsString>,
        env: Vec<(OsString, OsString)>,
        scratch: PathBuf,
    ) -> Self {
        Self {
            running: HashMap::new(),
            inner: Arc::new(Mutex::new(inner)),
            program,
            env,
            scratch,
            start_wait: Self::START_WAIT,
            made: 0,
        }
    }

    /// The same provider with `wait` in place of [`Self::START_WAIT`] for the program to start its gateway
    /// command.
    #[must_use]
    pub fn with_start_wait(mut self, wait: Duration) -> Self {
        self.start_wait = wait;
        self
    }

    /// Ends every program and returns the wrapped provider.
    ///
    /// # Panics
    ///
    /// When a far end still serves ten seconds after its program was ended, as a call of the wrapped provider
    /// that runs that long holds it.
    pub fn into_inner(self) -> P {
        let Self { running, inner, .. } = self;
        drop(running);
        let inner = Arc::try_unwrap(inner).unwrap_or_else(|_| panic!("a far end still serves"));
        inner.into_inner().unwrap_or_else(PoisonError::into_inner)
    }

    /// Starts the program for `gateway`: two named pipes, the far end that serves them from the wrapped
    /// provider, and the program with the relay over those pipes as its gateway command.
    fn start(&mut self, gateway: &str) -> Result<Running, ProviderError> {
        if self.program.is_empty() {
            return Err(error("no client's program is named"));
        }
        self.made += 1;
        let requests = self.scratch.join(format!("requests-{}", self.made));
        let answers = self.scratch.join(format!("answers-{}", self.made));
        let made = Command::new("mkfifo")
            .args(["-m", "600"])
            .arg(&requests)
            .arg(&answers)
            .stdin(Stdio::null())
            .status();
        if !made.is_ok_and(|status| status.success()) {
            let _ = std::fs::remove_file(&requests);
            let _ = std::fs::remove_file(&answers);
            return Err(error("mkfifo made no pair of named pipes"));
        }
        let seen = Arc::new(Seen::default());
        let (inner, name, far) = (
            Arc::clone(&self.inner),
            gateway.to_owned(),
            Arc::clone(&seen),
        );
        let (read_from, write_to) = (requests.clone(), answers.clone());
        let (opens, opened) = mpsc::channel();
        let far_end = move || {
            // Each open waits for the relay's side of its pipe: its writer of requests, then its reader of answers.
            let Ok(read) = File::open(&read_from) else {
                return;
            };
            let Ok(write) = OpenOptions::new().write(true).open(&write_to) else {
                return;
            };
            let _ = opens.send(());
            serve(&inner, &name, read, write, &far);
        };
        let spawned = thread::Builder::new()
            .name("through-program".to_owned())
            .spawn(far_end);
        let thread = match spawned {
            Ok(thread) => thread,
            Err(cause) => {
                let _ = std::fs::remove_file(&requests);
                let _ = std::fs::remove_file(&answers);
                return Err(failed("a thread", cause));
            }
        };
        let far = FarEnd {
            thread,
            opened,
            open: false,
            requests,
            answers,
        };
        let (program, arguments) = self.program.split_first().expect("a program is named");
        let mut command = Command::new(program);
        command.args(arguments).args(["sh", "-c", RELAY, "sh"]);
        command.arg(&far.answers).arg(&far.requests);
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
        let running = Running {
            child,
            input,
            answers: lines,
            seen,
            far,
        };
        let spawned = thread::Builder::new()
            .name("through-program".to_owned())
            .spawn(reader);
        spawned.map_err(|cause| failed("a thread", cause))?;
        Ok(running)
    }

    /// Writes `line` to the program of `gateway`, started at its first step, and waits at most `wait` for one
    /// answer line, which must decode and encode back to its own JSON value. A program that has yet to open its
    /// relay's pipes has the start wait for that, from the line's write.
    fn exchange<A: Answer + Serialize>(
        &mut self,
        gateway: &str,
        line: &[u8],
        wait: Duration,
    ) -> Result<A, ProviderError> {
        if !self.running.contains_key(gateway) {
            let running = self.start(gateway)?;
            self.running.insert(gateway.to_owned(), running);
        }
        let start_wait = self.start_wait;
        let running = self.running.get_mut(gateway).expect("started");
        let written = (running.input.as_mut())
            .is_some_and(|input| input.write_all(line).and_then(|()| input.flush()).is_ok());
        if !running.far.open {
            match running.far.opened.recv_timeout(start_wait) {
                Ok(()) => running.far.open = true,
                Err(waited) => {
                    self.running.remove(gateway);
                    return Err(error(match waited {
                        RecvTimeoutError::Timeout => format!(
                            "the client's program did not start its gateway command within {start_wait:?}"
                        ),
                        RecvTimeoutError::Disconnected => {
                            "the far end could not open the relay's named pipes".to_owned()
                        }
                    }));
                }
            }
        }
        let answered = (written.then(|| running.answers.recv_timeout(wait).ok())).flatten();
        // The far end's failure is the step's, whatever line the program wrote behind it.
        let failure = held(&running.seen.failure).take();
        if let Some(failure) = failure {
            self.running.remove(gateway);
            return Err(failure);
        }
        let Some(answered) = answered else {
            self.running.remove(gateway);
            return Err(error("the client's program wrote no answer line"));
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
        let wait = held(&self.inner).bind_wait();
        self.exchange(gateway, &request.line(), wait)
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

    /// Closes the program's input and waits for its exit with status 0, then closes the wrapped provider's gateway
    /// where a line of the program's client reached it.
    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        let Some(mut running) = self.running.remove(gateway) else {
            return Ok(());
        };
        running.input = None;
        let until = Instant::now() + CLOSE_WAIT;
        let status = loop {
            match running.child.try_wait() {
                Ok(Some(status)) => break Some(status),
                Ok(None) if Instant::now() < until => thread::sleep(Duration::from_millis(1)),
                _ => break None,
            }
        };
        let reached = running.seen.called.load(Ordering::SeqCst);
        drop(running);
        if !status.is_some_and(|status| status.success()) {
            return Err(error(format!("the client's program ended with {status:?}")));
        }
        if reached {
            held(&self.inner).close(gateway)
        } else {
            Ok(())
        }
    }

    fn bind_wait(&self) -> Duration {
        held(&self.inner).bind_wait()
    }
}
