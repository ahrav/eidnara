//! The provider that puts a client that is a program between the suite and another provider, [`ThroughProgram`].

use std::collections::{HashMap, HashSet};
use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{BufRead, BufReader, ErrorKind, Read, Write};
use std::os::unix::fs::MetadataExt as _;
use std::os::unix::{fs::DirBuilderExt as _, process::CommandExt as _};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use portable_contract::{
    Answer, BindAnswer, BindRequest, CLIENT_GRACE_MS, CONTRACT_VERSION_2, CaptureAnswer,
    DEADLINE_MS, EndAnswer, EndBody, EndOutcome, EndRequest, FindAnswer, FindRequest, LeasedWork,
    MAX_LINE_BYTES, ReachAnswer, ReachRequest, ReadAnswer, ReadRequest, Request, WriteAnswer,
    WriteRequest, decode_request,
};
use serde::Serialize;

use crate::build_provider::{running_ids, usable_root};
use crate::case::Quotation;
use crate::decoded::{StandIn, decoded};
use crate::provider::{
    FAR_END_FAILED, Opened, PROGRAM_FAILED, Provider, ProviderError, Sent, SentCapture, Statement,
    StoreState, Stored,
};
use crate::through_client::{Echoes, Seen, Variation, asked_pair, held, serve};

/// How long the program has to end once its input closes, and its output behind that.
const CLOSE_WAIT: Duration = Duration::from_secs(10);
/// How long a far end has to leave once its program is ended.
const END_WAIT: Duration = Duration::from_secs(10);
/// The most bytes of a program's answer line that is held against the lines that a far end wrote ahead. The longest of
/// those is under 16 KiB, and a program may write its text in escapes.
const MOST_OF_A_LINE_AHEAD: usize = 64 * 1024;
const POLL: Duration = Duration::from_millis(1);
/// How long a program whose output has ended has to leave, where the form asks whether it ended behind an `end`.
const LEAVE_WAIT: Duration = Duration::from_millis(500);
/// The relay the program starts as its gateway: it copies the answers' pipe to its output and its input to the
/// requests' pipe, and ends with status 0 when its input ends.
const RELAY: &str = "cat \"$1\" & exec cat > \"$2\"";
/// The guard of a program's process group, a member of it: at a line on its input it kills its own group, itself
/// with it, and at its input's end it leaves. While it lives the group's id names that group, the program reaped or
/// not.
const GUARD: &str = "read -r line && kill -9 0";
static MADE: AtomicU64 = AtomicU64::new(0);

fn error(text: impl Into<String>) -> ProviderError {
    ProviderError(text.into())
}

/// A failure of the client's program, which the suite's report gives as it stands.
fn by_program(text: impl std::fmt::Display) -> ProviderError {
    error(format!("{PROGRAM_FAILED}{text}"))
}

fn failed(what: &str, cause: std::io::Error) -> ProviderError {
    error(format!("{what}: {cause}"))
}

/// A directory of the form's own inside the caller's, which holds one relay's pair of named pipes and goes with
/// them. A relay that starts late finds no directory to open a pipe in, so it makes no file.
struct Pipes(PathBuf);

impl Pipes {
    fn requests(&self) -> PathBuf {
        self.0.join("requests")
    }

    fn answers(&self) -> PathBuf {
        self.0.join("answers")
    }
}

impl Drop for Pipes {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The far end of one program's relay: the thread that serves the named pipes, and the pipes.
struct FarEnd {
    thread: JoinHandle<()>,
    /// Takes one message once the far end has opened both pipes; `None` once that message came.
    opening: Option<Receiver<()>>,
    /// Declared last, so the pipes go once the drop has released the far end.
    pipes: Pipes,
}

impl Drop for FarEnd {
    fn drop(&mut self) {
        let until = Instant::now() + END_WAIT;
        // Opening each FIFO for both reading and writing unblocks a far end waiting in `open`. `released` keeps the
        // FIFOs open until the far end signals that both are open or the wait ends.
        let release = |path: &Path| OpenOptions::new().read(true).write(true).open(path).ok();
        if let Some(opening) = &self.opening
            && opening.try_recv().is_err()
        {
            let released = [self.pipes.answers(), self.pipes.requests()].map(|path| release(&path));
            let _ = opening.recv_timeout(until.saturating_duration_since(Instant::now()));
            drop(released);
        }
        while !self.thread.is_finished() && Instant::now() < until {
            thread::sleep(POLL);
        }
    }
}

/// One gateway's program and the far end behind its relay.
struct Running {
    child: Child,
    /// The [`GUARD`] of the program's group.
    guard: Child,
    /// Set behind an `end` that the program answered with another word than `ended`, until its gateway's next answer:
    /// the contract has a host end its gateway there, so the program may end too.
    may_end: bool,
    /// Set by a `close` that passes: the drop then leaves the group as the program left it.
    spared: bool,
    /// Each answer line the program wrote; the sender leaves at the end of its output.
    answers: Receiver<Vec<u8>>,
    seen: Arc<Seen>,
    /// Dropped behind the program's group, so the far end is released once no relay of it is left.
    far: FarEnd,
}

impl Running {
    /// The failure of an end that went wrong for `cause`: the one that the far end holds, the wrapped provider's or its
    /// own, since a program may end behind its gateway, and else the program's. `left` stands ahead of its text, but behind
    /// the opening of a failure of the far end's own or of the program's.
    fn failure(&self, left: &str, cause: String) -> ProviderError {
        match held(&self.seen.failure).take() {
            Some(ProviderError(failure)) => match failure.strip_prefix(FAR_END_FAILED) {
                Some(own) => error(format!("{FAR_END_FAILED}{left}{own}")),
                None => error(format!("{left}{failure}")),
            },
            None => by_program(format!("{left}{cause}")),
        }
    }

    /// Whether the program has ended, which it has [`LEAVE_WAIT`] for.
    fn has_left(&mut self) -> bool {
        let until = Instant::now() + LEAVE_WAIT;
        loop {
            match self.child.try_wait() {
                Ok(Some(_)) => return true,
                Ok(None) if Instant::now() < until => thread::sleep(POLL),
                Ok(None) | Err(_) => return false,
            }
        }
    }

    /// Waits at most `bound` for the far end to open both pipes.
    fn started(&mut self, bound: Duration) -> Result<(), ProviderError> {
        let Some(opening) = &self.far.opening else {
            return Ok(());
        };
        match opening.recv_timeout(bound) {
            Ok(()) => {
                self.far.opening = None;
                Ok(())
            }
            Err(RecvTimeoutError::Timeout) => Err(by_program(format!(
                "the client's program did not start its gateway command within {bound:?}"
            ))),
            Err(RecvTimeoutError::Disconnected) => {
                Err(error("the far end could not open the relay's named pipes"))
            }
        }
    }
}

impl Drop for Running {
    fn drop(&mut self) {
        self.seen.retired.store(true, Ordering::SeqCst);
        // The guard's input closes here, behind a line where the group is to go, and the guard is reaped.
        if let (Some(mut input), false) = (self.guard.stdin.take(), self.spared) {
            let _ = input.write_all(b"\n");
        }
        let _ = self.guard.wait();
        let _ = self.child.kill();
        // The wait closes the program's input ahead of the reap.
        let _ = self.child.wait();
    }
}

/// A provider that runs the cases of versions 1 and 2 of the contract through a client's program over the provider `P`:
/// each Bind, `reach`, `end`, `write`, `capture`, Find and Read of a case goes through the program.
///
/// `ThroughProgram` wraps any provider and starts a client's program, in any language, once for each gateway a
/// case names. The program speaks the contract on both sides, as the example `client_filter`, a client of version 1, does,
/// and starts as its gateway the command that follows its own arguments. The form writes each step's line to the program
/// as the suite built it and reads one answer line, which must decode and encode back to the same JSON value; a line of the
/// program's that reaches the form ahead of a step's line, or behind its last answer, fails that step, the close,
/// or, behind a case with no close of the gateway, the next `open` or [`ThroughProgram::into_inner`].
/// The gateway command it hands the program is a relay, one shell line of two `cat` processes over a pair of named
/// pipes made with `mkfifo` in a directory of the form's own inside its caller's, whose far end is the one of
/// [`ThroughClient`](crate::ThroughClient) over the wrapped provider, but carries version 2 too. A Bind, a `reach` and an
/// `end` wait the wrapped provider's [`Provider::bind_wait`], and each other request its deadline, the client grace and
/// 2 s. [`Provider::infer`] is no request of the contract and goes to the wrapped provider directly. A failure of the
/// wrapped provider that ended the far end fails the first step to end behind it, the running one among them, whatever the
/// program wrote or did; a close that finds nothing wrong discards one behind the last answer, also a failure of the far
/// end's own. Behind every step that fails, the gateway's program is ended, and its next step starts it anew. A `close`
/// ahead of that step closes no gateway of the wrapped provider, which its next `open` drops: a caller that drives the form
/// by hand and opens no further case closes it itself, behind [`ThroughProgram::into_inner`].
///
/// The contract has a host end its gateway behind an `end` that ended nothing, where the binding it was to end still
/// stands. A program that answered an `end` with another word than `ended`, and has ended, with whatever status, by the
/// time it is to answer the next line of its gateway, is started anew for that line, over the wrapped provider's gateway,
/// which stands; such an end fails no `close` and no end of its case. A failure of the far end stays the step's.
///
/// A failure names its party. A step whose answer line holds a member or an entry that its decoding does not keep
/// fails with a text that opens "the program failed: " and names the first such member or entry by its path, as
/// `capabilities[0].operations[2]`. Each other rule of these that the program breaks, at a step, a close, the next
/// `open` or [`ThroughProgram::into_inner`], fails with the same opening. A failure of the wrapped provider opens
/// "the provider failed: " in the suite's report, as it does with no program between, also where the program ended
/// behind it and where the provider has had a Bind, a `reach` or an `end` for nine tenths of its own
/// [`Provider::bind_wait`] or longer and no answer came. One that the program hands on later than that, or not at all,
/// fails as the program's. So does one that the wrapped provider answers outside a bound of the contract, since the
/// program's client discards that answer; the run at the interface names the fault. What the form itself cannot do, such
/// as a pipe it cannot make, is the provider's too. A Bind that the wrapped provider binds at an offered version past 2 is
/// neither's: it fails with a text that opens "the suite's far end failed: ". A provider that never returns from a call
/// holds the run, as it does with no program between.
///
/// The form's limits:
///
/// - It is for Unix hosts: the relay runs under `sh` with `cat`, the pipes are made with `mkfifo`, and a program
///   is ended with `kill`. A far end that waits in a pipe's open is released by an open of that pipe for reading
///   and writing at once, which Linux defines and POSIX leaves open. The caller's directory must pass the real-build
///   provider's rule of owner and mode, for the running user, whom the form reads from `/proc/self`.
/// - The program answers the lines the contract's decoding refuses itself, so those lines reach no provider; the
///   run at the interface holds a provider to them. A `result` of a `capture` that names an `outcome` is such a line in
///   this revision of the contract crate. Nothing checks the request id the program uses inside, and
///   nothing reads or counts the lines it writes to its gateway: a program that forwards a request the contract
///   refuses, or writes a line more than its step asks, passes here. [`ThroughClient`](crate::ThroughClient) lists
///   such lines of a client it holds.
/// - Like [`ThroughClient`](crate::ThroughClient), the program's client measures each request's deadline from
///   its hand-off to the relay, so the time of the wrapped provider's call counts. The call itself can run on behind
///   the deadline.
/// - A provider that first waits for its gateway's exit behind an answer that may have found the daemon lost, as
///   [`BuildProvider`](crate::BuildProvider) waits up to 6 s, can pass a case at the interface that differs here: where the
///   gateway takes longer to exit than the next Find, Read, `write` or `capture` has, a program's client answers its own
///   `unavailable` at the deadline and the grace, and a program with no client writes no line within the form's wait. Of
///   version 2's files
///   `coverage-of-each-source`, `end-of-a-binding` and `end-of-an-alias` send such a call, and `reach-refused-sets-nothing`
///   does where the gateway serves on behind its first refusal.
/// - Of version 2's files `end-denied`, `end-of-an-alias` and `end-of-a-binding` go on with a gateway behind an `end` that
///   is `denied`. They hold a provider to leaving the binding as it was. A program whose client ends its gateway there, as
///   the contract crate's does behind every answer to an `end` it sends but `ended`, passes them where it ends with its
///   gateway, since the form starts it anew. One that runs on with no gateway fails them at the first line that its own
///   `unavailable` answers, with no fault of its own.
/// - The program has [`ThroughProgram::START_WAIT`], or the wait of [`ThroughProgram::with_start_wait`], from its
///   gateway's first line for the relay to open both pipes. Past it the step fails with an error that names the
///   bound, and no thread and no named pipe of the far end stays. A program that exits before it starts its
///   gateway command costs that step the whole wait too. The line's write waits for space in the pipe: a line
///   longer than the pipe's capacity holds the write until the program reads enough of it.
/// - The program leads a process group. `ThroughProgram` kills the group on the next `open`, after a step fails, or
///   on the provider's drop, through a guard: one more process a program, an `sh` the form starts as a member of
///   the group while the program is unreaped, so the kill finds the group, and no other, also once the program has
///   exited and the form has reaped it. A program whose guard does not start is killed and its step fails. `close`
///   fails a program that has ended with its input open, closes the input and waits up to 10 s for the
///   program to exit with status 0 and its output to end; where it passes, the group is not killed, and what the
///   program left in it stays. The interface has no call at a case's end, so the next `open` and `into_inner` end
///   a program that its case left open by the same check and return its failure; the drop ends it unchecked.
/// - In a gateway's place, under a launcher of [`BuildProvider`](crate::BuildProvider), whose calls
///   [`Launch`](crate::Launch) lists, the report's build identity is the digest of the launcher that
///   [`BuildProvider::new`](crate::BuildProvider::new) took, its `program` is the build's own where
///   [`BuildProvider::name_program`](crate::BuildProvider::name_program) named it, and the client's program ends as a gateway ends: with 0 at the end
///   of its input and 1 behind a lost daemon. There the program is the provider's gateway, so its failures open
///   "the provider failed: ".
pub struct ThroughProgram<P> {
    /// Rust drops fields in declaration order, so every program and far end goes before `inner`.
    running: HashMap<String, Running>,
    inner: Arc<Mutex<P>>,
    /// The client's program and its own arguments; the gateway command follows them.
    program: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
    /// The gateways of the wrapped provider that a line reached through a program which has since ended behind an
    /// `end` that ended nothing.
    reached: HashSet<String>,
    /// A directory of the caller's, in which each relay's pipes stand in a directory of their own.
    scratch: PathBuf,
    start_wait: Duration,
    vary: Vec<Variation>,
}

impl<P: Provider + Send + 'static> ThroughProgram<P> {
    /// The default wait for the program to start its gateway command.
    pub const START_WAIT: Duration = Duration::from_secs(10);

    /// A provider over `inner` that starts `program`, its first element the program and the rest its own
    /// arguments, with `env` added to its environment, once for each gateway a case names, and makes the named
    /// pipes of each in a directory of its own inside `scratch`.
    pub fn new(
        inner: P,
        program: Vec<OsString>,
        env: Vec<(OsString, OsString)>,
        scratch: PathBuf,
    ) -> Self {
        Self {
            running: HashMap::new(),
            reached: HashSet::new(),
            inner: Arc::new(Mutex::new(inner)),
            program,
            env,
            scratch: std::path::absolute(&scratch).unwrap_or(scratch),
            start_wait: Self::START_WAIT,
            vary: Vec::new(),
        }
    }

    /// As [`ThroughClient::varied`](crate::ThroughClient::varied). The form's rule on the program's own answer line
    /// stands: a program that hands on a member, an entry or a word that a far end added fails its step, in a text that
    /// names the first such place, as [`ThroughProgram`] says. One that hands on a line of [`Variation::Unreadable`],
    /// [`Variation::OutOfBounds`] or [`Variation::Unfit`], in at most 64 KiB, fails it as [`Variation`] says, in a text
    /// that opens "the program failed: the client's program", unless the wrapped provider failed the step. A longer
    /// line fails it by the form's rule or in the suite's own words.
    #[must_use]
    pub fn varied(mut self, vary: &[Variation]) -> Self {
        self.vary = vary.to_vec();
        self
    }

    /// The same provider with `wait` in place of [`Self::START_WAIT`] for the program to start its gateway
    /// command.
    #[must_use]
    pub fn with_start_wait(mut self, wait: Duration) -> Self {
        self.start_wait = wait;
        self
    }

    /// Ends every program, one that its case left open as a `close` ends it, and returns the wrapped provider, or
    /// the first failure of such an end in the words of the suite's report, its party first.
    ///
    /// # Panics
    ///
    /// When a far end still holds the wrapped provider ten seconds after its program was ended, as a call of the
    /// wrapped provider that runs that long does.
    pub fn into_inner(mut self) -> Result<P, ProviderError> {
        let left = self.end_case();
        let Self { inner, .. } = self;
        let inner = Arc::try_unwrap(inner).unwrap_or_else(|_| panic!("a far end still serves"));
        left.map(|()| inner.into_inner().unwrap_or_else(PoisonError::into_inner))
            .map_err(|failure| ProviderError(crate::suite::failed(failure)))
    }

    /// Ends each program its case left open by the check of a `close`, kills its group, and returns the first
    /// failure, which names its gateway.
    fn end_case(&mut self) -> Result<(), ProviderError> {
        let mut left = Ok(());
        for (gateway, mut running) in self.running.drain() {
            let ended = ended(&mut running).map_err(|cause| {
                let left =
                    format!("the program of the gateway {gateway:?}, which its case left open: ");
                running.failure(&left, cause)
            });
            left = left.and(ended);
        }
        self.reached.clear();
        left
    }

    /// Starts the program for `gateway`: two named pipes, the far end that serves them from the wrapped
    /// provider, and the program, in a process group of its own, with the relay over those pipes as its gateway
    /// command.
    fn start(&self, gateway: &str) -> Result<Running, ProviderError> {
        let Some((program, arguments)) = self.program.split_first() else {
            return Err(error("no client's program is named"));
        };
        let ids = running_ids()?;
        let scratch = usable_root(&self.scratch, ids, "the caller's directory")?;
        let pipes = loop {
            let made = MADE.fetch_add(1, Ordering::Relaxed);
            let name = format!("through-program-{}-{made}", std::process::id());
            let dir = scratch.join(name);
            match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
                Ok(()) => break Pipes(dir),
                Err(cause) if cause.kind() == ErrorKind::AlreadyExists => {}
                Err(cause) => return Err(failed("a directory for the named pipes", cause)),
            }
        };
        // A read that follows no link: what stands at the name is the directory this call made.
        let made = std::fs::symlink_metadata(&pipes.0);
        if !made.is_ok_and(|made| made.is_dir() && made.uid() == ids.0) {
            return Err(error("the pipes' directory is not the running user's own"));
        }
        let made = Command::new("mkfifo")
            .args(["-m", "600"])
            .arg(pipes.requests())
            .arg(pipes.answers())
            .stdin(Stdio::null())
            .status();
        if !made.is_ok_and(|status| status.success()) {
            return Err(error("mkfifo made no pair of named pipes"));
        }
        let seen = Arc::new(Seen::default());
        let inner = Arc::clone(&self.inner);
        let (name, far, vary) = (gateway.to_owned(), Arc::clone(&seen), self.vary.clone());
        let (read_from, write_to) = (pipes.requests(), pipes.answers());
        let (opens, opening) = mpsc::channel();
        let far_end = move || {
            // Each open waits for the relay's side of its pipe: its writer of requests, then its reader of answers.
            let Ok(read) = File::open(&read_from) else {
                return;
            };
            let Ok(write) = OpenOptions::new().write(true).open(&write_to) else {
                return;
            };
            let _ = opens.send(());
            serve(&inner, &name, read, write, &far, &vary, CONTRACT_VERSION_2);
        };
        let spawned = thread::Builder::new().name("through-program".to_owned());
        let thread = (spawned.spawn(far_end)).map_err(|cause| failed("a thread", cause))?;
        let far = FarEnd {
            thread,
            opening: Some(opening),
            pipes,
        };
        let mut command = Command::new(program);
        command.args(arguments).args(["sh", "-c", RELAY, "sh"]);
        command.arg(far.pipes.answers()).arg(far.pipes.requests());
        command.envs(self.env.iter().map(|(name, value)| (name, value)));
        command.stdin(Stdio::piped()).stdout(Stdio::piped());
        command.process_group(0);
        let mut child = (command.spawn())
            .map_err(|cause| by_program(format!("the client's program: {cause}")))?;
        let mut guard = Command::new("sh");
        guard.args(["-c", GUARD]).stdin(Stdio::piped());
        guard.process_group(i32::try_from(child.id()).unwrap_or(0));
        let guard = guard.spawn().map_err(|cause| {
            let _ = child.kill().and_then(|()| child.wait());
            failed("the guard of the program's group", cause)
        })?;
        let output = child.stdout.take().expect("standard output is piped");
        let (sender, answers) = mpsc::sync_channel(1);
        let running = Running {
            child,
            guard,
            may_end: false,
            spared: false,
            answers,
            seen,
            far,
        };
        let bound = u64::try_from(MAX_LINE_BYTES).unwrap_or(u64::MAX);
        let reader = move || {
            let mut output = BufReader::new(output);
            loop {
                let mut line = Vec::new();
                let read = output.by_ref().take(bound).read_until(b'\n', &mut line);
                // A line that reaches the bound with no line feed is the last one read, and fails to decode.
                let whole = line.ends_with(b"\n");
                if !matches!(read, Ok(read) if read > 0) || sender.send(line).is_err() || !whole {
                    return;
                }
            }
        };
        let spawned = thread::Builder::new().name("through-program".to_owned());
        (spawned.spawn(reader)).map_err(|cause| failed("a thread", cause))?;
        Ok(running)
    }

    /// Writes `line` to the program of `gateway`, started at its first step, and waits at most `wait` for one
    /// answer line, which must decode and encode back to its own JSON value and be none that the client discards.
    /// `asked` is that of [`Seen::not_a_decoy`]. Behind a step that fails, the program of the gateway is ended.
    fn exchange<A: Answer + Serialize + Echoes + StandIn>(
        &mut self,
        gateway: &str,
        line: &[u8],
        wait: Duration,
        asked: Option<&str>,
    ) -> Result<A, ProviderError> {
        let read = (self.answer_line(gateway, line, wait)).and_then(|line| {
            // The derived read holds no bound, so it takes a value outside its own that the program hands on.
            let read = || {
                let answer = serde_json::from_slice::<A>(&line).and_then(|mut answer| {
                    *answer.id() = None;
                    serde_json::to_string(&answer)
                });
                answer.unwrap_or_else(|_| String::from_utf8_lossy(&line).into_owned())
            };
            // A line ahead holds a few KiB, so a longer line is none, and `decoded` alone reads it.
            if line.len() <= MOST_OF_A_LINE_AHEAD {
                let seen = &self.running[gateway].seen;
                (seen.not_a_decoy(read, asked, "the client's program")).map_err(by_program)?;
            }
            decoded(&line, "the program's").map_err(by_program)
        });
        // The far end's failure is the step's, whatever the program wrote or did behind it.
        let failure =
            (self.running.get(gateway)).and_then(|running| held(&running.seen.failure).take());
        let answer = failure.map_or(read, Err);
        if answer.is_err() {
            self.running.remove(gateway);
        }
        answer
    }

    /// The answer line of the program of `gateway` to `line`. A program that has yet to open its relay's pipes has
    /// the start wait for that, from the line's write.
    ///
    /// Behind an `end` that ended nothing the contract has a host end its gateway, where the binding it was to end still
    /// stands. So a program that has ended by the time it is to answer the next line of its gateway, with whatever
    /// status, is started anew, and the line is written once more: the wrapped provider's gateway stands.
    fn answer_line(
        &mut self,
        gateway: &str,
        line: &[u8],
        wait: Duration,
    ) -> Result<Vec<u8>, ProviderError> {
        let answer = self.line_once(gateway, line, wait);
        // A failure of the far end is the wrapped provider's or the form's own, and stays the step's.
        let ended_behind_an_end = |running: &mut Running| {
            running.may_end && held(&running.seen.failure).is_none() && running.has_left()
        };
        if answer.is_err() && (self.running.get_mut(gateway)).is_some_and(ended_behind_an_end) {
            self.retire(gateway);
            return self.line_once(gateway, line, wait);
        }
        if let Some(running) = self.running.get_mut(gateway) {
            running.may_end = false;
        }
        answer
    }

    /// Ends the program of `gateway` unchecked, and keeps whether a line of it reached the wrapped provider's gateway,
    /// which a later `close` then closes.
    fn retire(&mut self, gateway: &str) {
        if let Some(running) = self.running.remove(gateway) {
            let seen = Arc::clone(&running.seen);
            // The drop retires the far end and waits for it to leave, so `called` holds its last line.
            drop(running);
            if seen.called.load(Ordering::SeqCst) {
                self.reached.insert(gateway.to_owned());
            }
        }
    }

    fn line_once(
        &mut self,
        gateway: &str,
        line: &[u8],
        wait: Duration,
    ) -> Result<Vec<u8>, ProviderError> {
        if !self.running.contains_key(gateway) {
            let running = self.start(gateway)?;
            self.running.insert(gateway.to_owned(), running);
        }
        let start_wait = self.start_wait;
        let running = self.running.get_mut(gateway).expect("started");
        if running.answers.try_recv().is_ok() {
            return Err(by_program(
                "the client's program wrote a line no step asked for",
            ));
        }
        let written = (running.child.stdin.as_mut())
            .is_some_and(|input| input.write_all(line).and_then(|()| input.flush()).is_ok());
        if !written {
            return Err(by_program("the client's program took no line"));
        }
        running.started(start_wait)?;
        (running.answers.recv_timeout(wait)).map_err(|_| {
            // A client owes each request with a deadline its own `unavailable` there. The others have none, so there the
            // provider is late where it has had the program's whole line for nine tenths of the wait or more; the rest
            // is the program's.
            let without_deadline = match decode_request(line) {
                Ok(Request::Bind(_)) => Some("the Bind"),
                Ok(Request::Reach(_)) => Some("the `reach`"),
                Ok(Request::End(_)) => Some("the `end`"),
                Ok(
                    Request::Find(_) | Request::Read(_) | Request::Write(_) | Request::Capture(_),
                )
                | Err(_) => None,
            };
            let held_for = held(&running.seen.in_hand).map(|since| since.elapsed());
            match without_deadline {
                Some(request) if held_for.is_some_and(|held_for| late(held_for, wait)) => error(
                    format!("the wrapped provider did not answer {request} within {wait:?}"),
                ),
                _ => by_program("the client's program wrote no answer line"),
            }
        })
    }
}

/// Whether a provider that has had a Bind, a `reach` or an `end` for `held_for` of its `wait` is late: for nine tenths of
/// the wait or more.
fn late(held_for: Duration, wait: Duration) -> bool {
    held_for >= wait / 10 * 9
}

/// The program's client answers a request with a deadline itself at the deadline and the grace; the margin is the
/// program's own time to write that answer.
fn with_margin(deadline_ms: u32) -> Duration {
    let deadline = u64::from(deadline_ms.min(DEADLINE_MS.1));
    Duration::from_millis(deadline + u64::from(CLIENT_GRACE_MS) + 2_000)
}

/// Ends `running`'s program as a `close` asks: it has not ended with its input open, and once that closes it exits
/// with status 0 within [`CLOSE_WAIT`] and its output ends behind its last answer. A program that answered its last
/// line, an `end`, with another word than `ended` may have ended by itself, with whatever status.
fn ended(running: &mut Running) -> Result<(), String> {
    if let Ok(Some(status)) = running.child.try_wait() {
        if running.may_end {
            return Ok(());
        }
        let early = format!("the client's program ended on its own with {status}");
        return Err(early);
    }
    running.child.stdin = None;
    let until = Instant::now() + CLOSE_WAIT;
    let status = loop {
        match running.child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if running.answers.try_recv().is_ok() => {
                return Err("the client's program wrote a line no step asked for".to_owned());
            }
            Ok(None) if Instant::now() < until => thread::sleep(POLL),
            Ok(None) => {
                return Err(format!(
                    "the client's program did not end within {CLOSE_WAIT:?} of its input's close"
                ));
            }
            Err(cause) => return Err(format!("the client's program's status: {cause}")),
        }
    };
    match running
        .answers
        .recv_timeout(until.saturating_duration_since(Instant::now()))
    {
        Err(RecvTimeoutError::Disconnected) if status.success() || running.may_end => Ok(()),
        Err(RecvTimeoutError::Disconnected) => {
            Err(format!("the client's program ended with {status}"))
        }
        Ok(_) => Err("the client's program wrote a line no step asked for".to_owned()),
        Err(RecvTimeoutError::Timeout) => {
            Err("the client's program's output stayed open behind its exit".to_owned())
        }
    }
}

impl<P: Provider + Send + 'static> Provider for ThroughProgram<P> {
    fn build_identity(&self) -> String {
        held(&self.inner).build_identity()
    }

    fn program(&self) -> Option<String> {
        held(&self.inner).program()
    }

    fn answered_in_place(&self) -> usize {
        held(&self.inner).answered_in_place()
    }

    fn passed_over(&self) -> Vec<String> {
        held(&self.inner).passed_over()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.end_case()?;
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
        self.exchange(gateway, &request.line(), wait, None)
    }

    fn reach(
        &mut self,
        gateway: &str,
        request: &Sent<ReachRequest>,
    ) -> Result<ReachAnswer, ProviderError> {
        let wait = held(&self.inner).bind_wait();
        self.exchange(gateway, &request.line(), wait, None)
    }

    fn end(
        &mut self,
        gateway: &str,
        request: &Sent<EndRequest>,
    ) -> Result<EndAnswer, ProviderError> {
        let wait = held(&self.inner).bind_wait();
        let answer: EndAnswer = self.exchange(gateway, &request.line(), wait, None)?;
        let ended = EndBody::Answered {
            outcome: EndOutcome::Ended,
        };
        if let Some(running) = self.running.get_mut(gateway) {
            running.may_end = answer.body != ended;
        }
        Ok(answer)
    }

    fn write(
        &mut self,
        gateway: &str,
        request: &Sent<WriteRequest>,
    ) -> Result<WriteAnswer, ProviderError> {
        let wait = with_margin(request.request.deadline_ms);
        self.exchange(gateway, &request.line(), wait, None)
    }

    fn capture(
        &mut self,
        gateway: &str,
        request: &SentCapture,
    ) -> Result<CaptureAnswer, ProviderError> {
        let wait = with_margin(request.deadline_ms);
        self.exchange(gateway, &request.line(), wait, None)
    }

    /// Asks the wrapped provider directly: the question is the suite's own and no request of the contract.
    fn infer(&mut self, work: &LeasedWork, answer: &[Quotation]) -> Result<String, ProviderError> {
        held(&self.inner).infer(work, answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let wait = with_margin(request.request.deadline_ms);
        self.exchange(gateway, &request.line(), wait, None)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let wait = with_margin(request.request.deadline_ms);
        let asked = asked_pair(&request.request, &self.vary);
        self.exchange(gateway, &request.line(), wait, asked.as_deref())
    }

    /// Ends the program by the rule of a close on [`ThroughProgram`], then closes the wrapped provider's gateway where
    /// a line of the program's client reached it.
    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        let reached = self.reached.remove(gateway);
        let Some(mut running) = self.running.remove(gateway) else {
            return if reached {
                held(&self.inner).close(gateway)
            } else {
                Ok(())
            };
        };
        let ended = ended(&mut running).map_err(|cause| running.failure("", cause));
        running.spared = ended.is_ok();
        let seen = Arc::clone(&running.seen);
        // The drop retires the far end and waits for it to leave, so `called` holds its last line.
        drop(running);
        ended?;
        if reached || seen.called.load(Ordering::SeqCst) {
            held(&self.inner).close(gateway)
        } else {
            Ok(())
        }
    }

    fn bind_wait(&self) -> Duration {
        held(&self.inner).bind_wait()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_provider_is_late_from_nine_tenths_of_its_wait() {
        let wait = Duration::from_secs(120);
        let nine_tenths = Duration::from_secs(108);
        assert!(late(nine_tenths, wait));
        assert!(!late(nine_tenths - Duration::from_nanos(1), wait));
    }
}
