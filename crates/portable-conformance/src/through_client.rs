//! A provider that puts a client between the suite and another provider.
//!
//! The suite's one seam is [`Provider`], which stands on the provider's side of the line. [`ThroughClient`] gives
//! a client a place at it: it wraps any provider, and each sent or refused step goes through a client of the type
//! `C`, made for each gateway a case names over a pair of pipes whose far end a thread serves from the wrapped
//! provider. The case files then judge what the client delivered. Each Bind, Find and Read takes one of three
//! routes:
//!
//! - **sent**: the step's line decodes as a contract request and holds only members the contract defines. The
//!   client writes exactly one line for the step. Sent steps include the cases' probes of a provider's refusals,
//!   such as a Find with `candidates` on a source that no Bind listed; the client sends each such probe under a
//!   request id of its own, and the case judges the provider's refusal.
//! - **refused**: a typed value of the request is out of its range, or the line holds `MAX_LINE_BYTES` bytes or
//!   more ahead of its line feed under every request id a client may choose. The client answers `malformed_request`
//!   itself and writes no line.
//! - **raw**: the line holds a member the contract leaves undefined, its request id falls outside
//!   `REQUEST_ID_BYTES`, or it holds `MAX_LINE_BYTES` bytes or more under its own request id alone. A client builds
//!   each line from a typed request under a request id of its own, so the adapter hands the step's line unchanged
//!   to the wrapped provider.
//!
//! The adapter hands the client each request with an empty request id, and the client sets its own. The writer the
//! adapter hands the client counts each line the client writes and keeps the request id of the last line, `None`
//! for a line that fails to decode. The adapter restores the case's request id on an answer that carries the id of
//! the line the client wrote for that step. On the client's own refusal that carries an id within
//! `REQUEST_ID_BYTES`, the adapter sets the id the case's line yields at the interface, `None` for a line of
//! `MAX_LINE_BYTES` bytes or more. The adapter leaves every other id as the client gave it, and the suite's echo
//! check fails the step; a refusal under no id for such a line, where the echo check expects none, fails its step
//! with an error that says so. An unpaired answer under the case's own id fails the step with a pairing error that
//! names that id. The echo check verifies that the client paired the answer with the request it wrote.
//!
//! The client's own `unavailable` to a Find or a Read becomes the answer a provider gives, with every source the
//! Find asked reported `unavailable`; a Bind the client returns no answer for fails its step with an error that
//! names the client's outcome. A failure of the wrapped provider, a panic included, ends the far end. A failure
//! that ends the far end ahead of the client's own outcome fails that step. A later failure fails the gateway's next
//! sent or refused step; a `close` or the case's end discards the late failure and keeps the client's earlier
//! `unavailable` counted. The client's wait starts when the client hands the line to its writer. The wrapped
//! provider's wait starts when the provider sends the line, behind the far end, so the provider's own timeout
//! follows the client's `unavailable`, and an answer that a run at the interface accepts can reach the client past
//! its wait. Either a client fault or a provider answer that misses the client's deadline can produce the client's
//! own `unavailable`.
//!
//! A far end forwards lines to the wrapped provider during its client's lifetime only. The adapter retires the far
//! end on the client's drop, at a `close`, at the next `open`, when the run's routes are taken, on the adapter's own
//! drop, and when the function that makes the client fails, so a line a client gave up on reaches only the case
//! that wrote it. [`Routes`] records each step's route, counts the steps by route, and lists each step where the
//! client's lines differ from the lines its route requires, and each line the client writes outside a step, a line
//! it left with no line feed among them, which a gateway serves when its input ends, and each byte it adds to such
//! a line. The adapter looks for a line outside a step at the gateway's next step and, behind the client's drop,
//! at its `close`, at the next `open` and when the run's routes are taken. Bytes the client writes in a step and
//! leaves with no line feed are a line of that step, whether they begin a line or add to one left unended: a second
//! line behind the one line of a sent step, and a line for a refused step. When the client returns only its own
//! outcome for a step, [`Routes`] omits that step from the list, also where the client began the step's one line
//! and did not end it. The list assumes that the write of a sent step's line is not still blocked when the request's
//! wait ends: a line that the client's writer hands on behind the client's own outcome for its step is counted
//! where it lands, in the gateway's next step or outside any step. The adapter closes a gateway on the wrapped
//! provider only where a call of the provider reached that gateway.
//!
//! With a client between, the check a provider over a process makes on each answer line no longer stands between
//! the suite and what it judges, and a step out of range holds the client to its rule and says nothing of the
//! provider. A run through a client is so a second run beside the run at the interface, not a replacement of it:
//! [`comparison`] names the cases whose results differ, and a client is asked for both runs, on the scripted
//! provider and on a real build.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Read, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use portable_contract::{
    BindAnswer, BindReply, BindRequest, Client, Coverage, FindAnswer, FindBody, FindRequest,
    MAX_LINE_BYTES, Malformed, REQUEST_ID_BYTES, ReadAnswer, ReadBody, ReadOutcome, ReadRequest,
    Reply, Request, SourceReport, decode_request,
};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::provider::{Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored};
use crate::suite::{CaseReport, Report};
use crate::varied::varied;

/// The reader a client under the suite reads its answer lines from.
pub type Answers = Box<dyn BufRead + Send>;

/// The writer a client under the suite writes its request lines to.
pub type Requests = Box<dyn Write + Send>;

/// A client the suite can stand behind: it speaks to one gateway over a reader of answer lines and a writer of
/// request lines, which [`ThroughClient::new`] gives the function that makes it. Each call gives the gateway's
/// answer or the client's own outcome.
pub trait CaseClient {
    /// Sends a Bind and waits at most `wait` for its answer.
    fn bind(&mut self, request: BindRequest, wait: Duration) -> BindReply;

    /// Sends a Find.
    fn find(&mut self, request: FindRequest) -> Reply<FindAnswer>;

    /// Sends a Read.
    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer>;
}

impl CaseClient for Client {
    fn bind(&mut self, request: BindRequest, wait: Duration) -> BindReply {
        Self::bind(self, request, wait)
    }

    fn find(&mut self, request: FindRequest) -> Reply<FindAnswer> {
        Self::find(self, request)
    }

    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer> {
        Self::read(self, request)
    }
}

/// How the adapter handles the request line of a Bind, Find or Read step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// The client writes exactly one line for the step.
    Sent,
    /// The client returns `malformed_request` locally; the expected line count is zero.
    Refused,
    /// The adapter hands the step's line to the wrapped provider.
    Raw,
}

/// One Bind, Find or Read step and the route it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Routed {
    /// The case's place among the provider's opens, from 1; a case the suite refuses before its open takes none.
    pub case: u64,
    /// `bind`, `find` or `read`.
    pub operation: &'static str,
    pub route: Route,
}

/// The steps of a run by route, and each step where the client left its route.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Routes {
    /// Steps of the route `sent`.
    pub sent: u64,
    /// Steps of the route `refused`.
    pub refused: u64,
    /// Steps of the route `raw`, which went to the wrapped provider as they stand.
    pub raw: u64,
    /// Find and Read steps that reached the client and that the client answered with its own `unavailable`.
    pub unavailable: u64,
    /// Steps where the client's lines differ from the lines its route requires, in run order.
    pub left: Vec<String>,
    /// Every Bind, Find and Read step of the run, in its order.
    pub steps: Vec<Routed>,
}

impl Routes {
    /// Decides the route of a step of the case `case`, whose line is `line`, whose undefined members are `extra`
    /// and whose request id is `id`, and records it.
    fn routed(
        &mut self,
        case: u64,
        operation: &'static str,
        line: &[u8],
        extra: &Map<String, Value>,
        id: &str,
    ) -> Option<Via> {
        let via = if extra.is_empty() {
            match decode_request(line) {
                Ok(_) => Some(Via::Sent),
                Err(Malformed {
                    request_id: Some(echo),
                }) => Some(Via::Refused(Some(echo))),
                Err(_) if refused_under_any_id(line, id) => Some(Via::Refused(None)),
                Err(_) => None,
            }
        } else {
            None
        };
        let route = match via {
            Some(Via::Sent) => Route::Sent,
            Some(Via::Refused(_)) => Route::Refused,
            None => Route::Raw,
        };
        match route {
            Route::Sent => self.sent += 1,
            Route::Refused => self.refused += 1,
            Route::Raw => self.raw += 1,
        }
        self.steps.push(Routed {
            case,
            operation,
            route,
        });
        via
    }

    /// Checks the step just recorded, of `route`, for which the client wrote `lines` lines and, where `began`, bytes
    /// with no line feed behind them: the first of a further line, or more of a line it had left unended. `own`
    /// says that the client delivered its own outcome and no answer, which it may do with no line or with one it
    /// began and did not end.
    fn check(&mut self, via: &Via, lines: u64, began: bool, own: bool) {
        let left = match (via, lines) {
            (Via::Sent, 0) if own => return,
            (Via::Sent, 1) | (Via::Refused(_), 0) if !began => return,
            (Via::Sent, 0) => "the client wrote no line for a request the contract accepts",
            (Via::Sent, _) => "the client wrote more than one line for one request",
            (Via::Refused(_), _) => "the client wrote a line for a request the contract refuses",
        };
        self.list(left);
    }

    fn list(&mut self, left: &str) {
        let step = self.steps.len();
        let Routed {
            case, operation, ..
        } = self.steps[step - 1];
        (self.left).push(format!(
            "step {step} of the run, a {operation} of case {case}: {left}"
        ));
    }
}

/// `Refused` carries the request id from the step's line when available.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Via {
    Sent,
    Refused(Option<String>),
}

fn refused_under_any_id(line: &[u8], id: &str) -> bool {
    let member = |id: &str| serde_json::to_string(id).map(|id| format!("\"request_id\":{id}"));
    let (Ok(from), Ok(to)) = (member(id), member("x")) else {
        return false;
    };
    let line = String::from_utf8_lossy(line);
    line.contains(&from) && decode_request(line.replacen(&from, &to, 1).as_bytes()).is_err()
}

/// What the far end of a client's pipes has seen.
#[derive(Default)]
pub(crate) struct Seen {
    /// How many lines the client wrote; the request id of the last line, `None` where that line fails to decode; and
    /// how many bytes the client wrote behind its last line feed, a line it began and did not end.
    pub(crate) written: Mutex<(u64, Option<String>, usize)>,
    /// Why the far end stopped serving, where the wrapped provider failed a call or panicked in it.
    pub(crate) failure: Mutex<Option<ProviderError>>,
    /// `called` records whether the far end has handed a line to the wrapped provider.
    pub(crate) called: AtomicBool,
    /// Set when the far end's client is dropped; from then on the far end gives no line to the provider.
    pub(crate) retired: AtomicBool,
}

impl Seen {
    /// How many lines the client wrote, and how many bytes stand behind the last of them.
    fn lines(&self) -> (u64, usize) {
        let written = held(&self.written);
        (written.0, written.2)
    }
}

/// Takes `mutex` whether or not a thread panicked while it held it.
pub(crate) fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The answer of a Find's or a Read's reply, or the client's own `unavailable`.
fn delivered<A>(reply: Reply<A>) -> Result<A, &'static str> {
    match reply {
        Reply::Answer(answer) => Ok(answer),
        Reply::Unavailable => Err("unavailable"),
    }
}

fn plain<T>(request: T) -> Sent<T> {
    Sent {
        request,
        extra: Map::new(),
    }
}

fn encoded<T: Serialize>(answer: Result<T, ProviderError>) -> Result<Vec<u8>, ProviderError> {
    let mut line = serde_json::to_vec(&answer?).map_err(|_| {
        ProviderError("the answer holds a word the contract never sends".to_owned())
    })?;
    line.push(b'\n');
    Ok(line)
}

/// The far end of one client's pipes: reads each line the client wrote, gives its request to the wrapped provider
/// on `gateway` and writes the answer's line. A line the contract refuses is answered as a provider answers it.
/// Where the provider fails a call or panics in it, the far end keeps the failure in `seen` and leaves, so the
/// client sees its gateway end. Once `seen` is retired, a line the far end reads reaches no provider: the check
/// stands behind the provider's lock, which a `close` or an `open` behind the retirement takes. Where `vary`, each
/// answer line goes out as [`varied`] gives it.
pub(crate) fn serve<P: Provider>(
    inner: &Mutex<P>,
    gateway: &str,
    requests: impl std::io::Read,
    mut answers: impl Write,
    seen: &Seen,
    vary: bool,
) {
    let bound = u64::try_from(MAX_LINE_BYTES).unwrap_or(u64::MAX);
    let mut requests = BufReader::new(requests);
    loop {
        let mut line = Vec::new();
        let read = requests.by_ref().take(bound).read_until(b'\n', &mut line);
        if !matches!(read, Ok(read) if read > 0) {
            return;
        }
        if line.len() == MAX_LINE_BYTES
            && !line.ends_with(b"\n")
            && requests.skip_until(b'\n').is_err()
        {
            return;
        }
        let answer = match decode_request(&line) {
            Ok(request) => {
                let mut provider = held(inner);
                if seen.retired.load(Ordering::SeqCst) {
                    return;
                }
                seen.called.store(true, Ordering::SeqCst);
                let call = catch_unwind(AssertUnwindSafe(|| match request {
                    Request::Bind(request) => encoded(provider.bind(gateway, &plain(request))),
                    Request::Find(request) => encoded(provider.find(gateway, &plain(request))),
                    Request::Read(request) => encoded(provider.read(gateway, &plain(request))),
                }));
                call.unwrap_or_else(|_| Err(ProviderError("the provider panicked".to_owned())))
            }
            Err(malformed) => {
                let mut refusal = Map::new();
                if let Some(id) = malformed.request_id {
                    refusal.insert("request_id".to_owned(), id.into());
                }
                refusal.insert("refusal".to_owned(), "malformed_request".into());
                encoded(Ok(refusal))
            }
        };
        let answer = answer.map(|line| if vary { varied(&line) } else { line });
        match answer {
            Ok(line) if answers.write_all(&line).is_ok() => {}
            Ok(_) => return,
            Err(failure) => {
                *held(&seen.failure) = Some(failure);
                return;
            }
        }
    }
}

/// An answer's request id.
trait Echoes {
    fn id(&mut self) -> &mut Option<String>;
}

impl Echoes for BindAnswer {
    fn id(&mut self) -> &mut Option<String> {
        &mut self.request_id
    }
}

impl Echoes for FindAnswer {
    fn id(&mut self) -> &mut Option<String> {
        &mut self.request_id
    }
}

impl Echoes for ReadAnswer {
    fn id(&mut self) -> &mut Option<String> {
        &mut self.request_id
    }
}

/// For a sent step, `restore` sets the answer's request id to the case's `id` when the answer echoes `written`.
fn restore(
    answer: &mut impl Echoes,
    via: &Via,
    written: Option<&str>,
    id: &str,
) -> Result<(), ProviderError> {
    let answered = answer.id();
    let (fewest, most) = REQUEST_ID_BYTES;
    let valid = (answered.as_ref()).is_some_and(|got| (fewest..=most).contains(&got.len()));
    *answered = match via {
        Via::Sent if answered.is_some() && answered.as_deref() == written => Some(id.to_owned()),
        Via::Refused(echo) if valid => echo.clone(),
        Via::Refused(None) if answered.is_none() => {
            let none = "through the client: the client's own refusal carries no request id";
            return Err(ProviderError(none.to_owned()));
        }
        _ if answered.as_deref() == Some(id) => {
            return Err(ProviderError(format!(
                "through the client: the answer carries the case's request id {id:?} and not {written:?}, \
                 the id of the client's line"
            )));
        }
        _ => return Ok(()),
    };
    Ok(())
}

struct Peer<C> {
    /// Rust drops fields in declaration order, so `seen` drops before `client`.
    seen: Retired,
    client: C,
    /// What [`Seen::lines`] gave at the end of the client's last step.
    accounted: (u64, usize),
}

struct Retired(Arc<Seen>);

impl Drop for Retired {
    fn drop(&mut self) {
        self.0.retired.store(true, Ordering::SeqCst);
    }
}

struct Counting {
    pipe: std::io::PipeWriter,
    seen: Arc<Seen>,
    line: Vec<u8>,
}

impl Write for Counting {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        for part in bytes.split_inclusive(|byte| *byte == b'\n') {
            let room = (MAX_LINE_BYTES + 1).saturating_sub(self.line.len());
            self.line.extend_from_slice(&part[..part.len().min(room)]);
            if part.ends_with(b"\n") {
                let id = decode_request(&self.line).ok();
                let id = id.map(|request| request.request_id().to_owned());
                let mut written = held(&self.seen.written);
                *written = (written.0 + 1, id, 0);
                self.line.clear();
            } else {
                held(&self.seen.written).2 += part.len();
            }
        }
        self.pipe.write_all(bytes)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.pipe.flush()
    }
}

struct Ends<C> {
    peers: HashMap<String, Peer<C>>,
    threads: Vec<JoinHandle<()>>,
}

impl<C> Ends<C> {
    fn end(&mut self) -> bool {
        self.peers.clear();
        let until = Instant::now() + Duration::from_secs(10);
        loop {
            if self.threads.iter().all(JoinHandle::is_finished) {
                return true;
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            thread::sleep(left.min(Duration::from_millis(1)));
        }
    }
}

impl<C> Drop for Ends<C> {
    fn drop(&mut self) {
        self.end();
    }
}

/// A provider that sends each step through a client of the type `C` to the provider `P`, by the routes of the
/// module's documentation.
pub struct ThroughClient<P, C = Client> {
    /// Rust drops fields in declaration order, so `ends` drops before `inner`.
    ends: Ends<C>,
    inner: Arc<Mutex<P>>,
    raw: HashSet<String>,
    routes: Routes,
    opens: u64,
    vary: bool,
    make: Box<dyn Fn(Answers, Requests) -> std::io::Result<C>>,
}

impl<P: Provider + Send + 'static, C: CaseClient> ThroughClient<P, C> {
    /// A provider over `inner` with a client of its own for each gateway a case names, which `make` makes over the
    /// reader of its answer lines and the writer of its request lines.
    pub fn new(inner: P, make: impl Fn(Answers, Requests) -> std::io::Result<C> + 'static) -> Self {
        Self {
            ends: Ends {
                peers: HashMap::new(),
                threads: Vec::new(),
            },
            inner: Arc::new(Mutex::new(inner)),
            raw: HashSet::new(),
            routes: Routes::default(),
            opens: 0,
            vary: false,
            make: Box::new(make),
        }
    }

    /// The same provider with a far end that sends each answer line as a later build of version 1 may send it,
    /// behind lines a client discards. A client that keeps the contract's rules gives every case the result of a
    /// run with the lines as they stand.
    #[must_use]
    pub fn varied(mut self) -> Self {
        self.vary = true;
        self
    }

    /// The steps of the run by route, for a run that has ended: it first retires every client still open, as the
    /// next `open` does, so a line that a client of the run's last case wrote behind its last step is listed.
    pub fn routes(&mut self) -> &Routes {
        self.retire_open();
        &self.routes
    }

    /// Ends every client and returns the wrapped provider once every far end has left.
    ///
    /// # Panics
    ///
    /// When a far end still serves ten seconds after its client was dropped: a client that keeps the writer of
    /// its requests past its own drop holds it, and so does a call of the wrapped provider that runs that long.
    pub fn into_inner(mut self) -> P {
        if !self.ends.end() {
            self.ends.threads.clear();
            panic!("a far end still serves");
        }
        let Self { ends, inner, .. } = self;
        drop(ends);
        let inner =
            Arc::try_unwrap(inner).unwrap_or_else(|_| unreachable!("every far end has left"));
        inner.into_inner().unwrap_or_else(PoisonError::into_inner)
    }

    /// The client of `gateway`, started with its far end at the gateway's first step through a client.
    fn peer(&mut self, gateway: &str) -> Result<&mut Peer<C>, ProviderError> {
        if !self.ends.peers.contains_key(gateway) {
            let failed =
                |cause: std::io::Error| ProviderError(format!("a client's start: {cause}"));
            let (requests, written) = std::io::pipe().map_err(failed)?;
            let (answers, answered) = std::io::pipe().map_err(failed)?;
            let seen = Retired(Arc::new(Seen::default()));
            let (inner, name, far, vary) = (
                Arc::clone(&self.inner),
                gateway.to_owned(),
                Arc::clone(&seen.0),
                self.vary,
            );
            let end = thread::Builder::new()
                .name("through-client".to_owned())
                .spawn(move || serve(&inner, &name, requests, answered, &far, vary))
                .map_err(failed)?;
            self.ends.threads.retain(|end| !end.is_finished());
            self.ends.threads.push(end);
            let written = Counting {
                pipe: written,
                seen: Arc::clone(&seen.0),
                line: Vec::new(),
            };
            let client = (self.make)(Box::new(BufReader::new(answers)), Box::new(written));
            let client = client.map_err(failed)?;
            let peer = Peer {
                seen,
                client,
                accounted: (0, 0),
            };
            self.ends.peers.insert(gateway.to_owned(), peer);
        }
        Ok(self.ends.peers.get_mut(gateway).expect("started"))
    }

    /// Drops the client of `gateway` and then looks at its lines, so a line it writes in its own drop is listed.
    fn retire(&mut self, gateway: &str) -> Option<Arc<Seen>> {
        let peer = self.ends.peers.remove(gateway)?;
        let (seen, accounted) = (Arc::clone(&peer.seen.0), peer.accounted);
        drop(peer);
        if seen.lines() != accounted {
            let case = self.opens;
            (self.routes.left).push(format!(
                "the client of gateway {gateway} in case {case}: a line written outside any step"
            ));
        }
        Some(seen)
    }

    fn retire_open(&mut self) {
        let gateways: Vec<String> = self.ends.peers.keys().cloned().collect();
        for gateway in gateways {
            self.retire(&gateway);
        }
    }

    /// Runs `call` on the client of `gateway` for the step just routed, of `route` and the case's request id `id`,
    /// and checks the lines the client wrote for it. An answer the client delivered gets the case's id back where
    /// the client paired it; the inner `Err` names the client's own outcome where it delivered no answer. A failure
    /// of the wrapped provider that ended the far end by then is the step's failure.
    fn step<A: Echoes>(
        &mut self,
        gateway: &str,
        via: Via,
        id: &str,
        call: impl FnOnce(&mut C) -> Result<A, &'static str>,
    ) -> Result<Result<A, &'static str>, ProviderError> {
        let peer = self.peer(gateway)?;
        let ahead = peer.seen.0.lines();
        let outside = ahead != peer.accounted;
        let delivered = call(&mut peer.client);
        let (after, last, unended) = held(&peer.seen.0.written).clone();
        peer.accounted = (after, unended);
        let failure = held(&peer.seen.0.failure).take();
        let wrote = after - ahead.0;
        let began = unended > if wrote > 0 { 0 } else { ahead.1 };
        let written = last.filter(|_| wrote > 0);
        if outside {
            self.routes
                .list("the client wrote a line outside any step, ahead of this one");
        }
        self.routes.check(&via, wrote, began, delivered.is_err());
        if let Some(failure) = failure {
            return Err(failure);
        }
        match delivered {
            Ok(mut answer) => {
                restore(&mut answer, &via, written.as_deref(), id)?;
                Ok(Ok(answer))
            }
            Err(outcome) => Ok(Err(outcome)),
        }
    }
}

impl<P: Provider + Send + 'static, C: CaseClient> Provider for ThroughClient<P, C> {
    fn build_identity(&self) -> String {
        held(&self.inner).build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.retire_open();
        self.raw.clear();
        self.opens += 1;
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
        let id = &request.request.request_id;
        let line = request.line();
        let via = (self.routes).routed(self.opens, "bind", &line, &request.extra, id);
        let Some(via) = via else {
            self.raw.insert(gateway.to_owned());
            return held(&self.inner).bind(gateway, request);
        };
        let (mut typed, wait) = (request.request.clone(), held(&self.inner).bind_wait());
        typed.request_id.clear();
        let call = |client: &mut C| match client.bind(typed, wait) {
            BindReply::Answer(answer) => Ok(answer),
            BindReply::UnofferedVersion => Err("an unoffered version"),
            BindReply::NoAnswer => Err("no answer"),
            BindReply::Unavailable => Err("the gateway had ended"),
        };
        self.step(gateway, via, id, call)?.map_err(|outcome| {
            ProviderError(format!(
                "Bind through the client: the client's own outcome, {outcome}"
            ))
        })
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let id = &request.request.request_id;
        let line = request.line();
        let via = (self.routes).routed(self.opens, "find", &line, &request.extra, id);
        let Some(via) = via else {
            self.raw.insert(gateway.to_owned());
            return held(&self.inner).find(gateway, request);
        };
        let mut typed = request.request.clone();
        typed.request_id.clear();
        let call = |client: &mut C| delivered(client.find(typed));
        Ok(self.step(gateway, via, id, call)?.unwrap_or_else(|_| {
            self.routes.unavailable += 1;
            let unavailable = |source: &String| SourceReport {
                source: source.clone(),
                coverage: Coverage::Unavailable,
            };
            FindAnswer {
                request_id: Some(id.clone()),
                body: FindBody::Found {
                    results: Vec::new(),
                    sources: request.request.sources.iter().map(unavailable).collect(),
                },
            }
        }))
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        let id = &request.request.request_id;
        let line = request.line();
        let via = (self.routes).routed(self.opens, "read", &line, &request.extra, id);
        let Some(via) = via else {
            self.raw.insert(gateway.to_owned());
            return held(&self.inner).read(gateway, request);
        };
        let mut typed = request.request.clone();
        typed.request_id.clear();
        let call = |client: &mut C| delivered(client.read(typed));
        Ok(self.step(gateway, via, id, call)?.unwrap_or_else(|_| {
            self.routes.unavailable += 1;
            ReadAnswer {
                request_id: Some(id.clone()),
                body: ReadBody::Answered(ReadOutcome::Unavailable),
            }
        }))
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        let seen = self.retire(gateway);
        let mut inner = held(&self.inner);
        let reached =
            self.raw.remove(gateway) | seen.is_some_and(|seen| seen.called.load(Ordering::SeqCst));
        if reached {
            inner.close(gateway)
        } else {
            Ok(())
        }
    }

    fn bind_wait(&self) -> Duration {
        held(&self.inner).bind_wait()
    }
}

/// The names of the cases whose results differ between `direct`, a run at the provider interface, and `through`,
/// a run of the same cases through a client.
pub fn comparison(direct: &Report, through: &Report) -> Vec<String> {
    fn at(report: &Report, place: usize) -> Option<(&CaseReport, usize)> {
        let case = report.cases.get(place)?;
        let listed = report.listed_but_not_served.iter();
        Some((case, listed.filter(|entry| entry.case == case.name).count()))
    }
    let mut differ: Vec<String> = Vec::new();
    for place in 0..direct.cases.len().max(through.cases.len()) {
        let (one, other) = (at(direct, place), at(through, place));
        if one != other {
            for (case, _) in one.into_iter().chain(other) {
                if !differ.contains(&case.name) {
                    differ.push(case.name.clone());
                }
            }
        }
    }
    differ
}
