//! A provider that puts a client between the suite and another provider.
//!
//! The suite's one seam is [`Provider`], which stands on the provider's side of the line. [`ThroughClient`] gives
//! a client a place at it: it wraps any provider, and each Bind, Find and Read goes through a client of the type
//! `C`, made for each gateway a case names over a pair of pipes whose far end a thread serves from the wrapped
//! provider. The case files then judge what the client delivered. Each step takes one of three routes:
//!
//! - **sent**: the step's line decodes as a request of the contract and holds no member it does not define, so a
//!   client that keeps the client rules can send it. The client writes exactly one line for it.
//! - **refused**: a typed value of the request is out of its range. The client answers `malformed_request` itself
//!   and writes no line.
//! - **raw**: the line holds a member the contract does not define, or its one fault is the request id. No client
//!   that keeps the client rules can write such a line, since it holds typed requests and chooses its own request
//!   ids, so the step goes to the wrapped provider as it stands.
//!
//! The client chooses its own request ids. The far end keeps the id of the last line the client wrote, and an
//! answer gets the case's request id back only where it carries the id of the line the client wrote for that
//! step, or, for the client's own refusal, where it carries an id at all. The suite's echo check then reads "the
//! client paired this answer with the request it wrote". The client's own `unavailable` to a Find or a Read
//! becomes the answer a provider gives; a Bind the client returns no answer for fails its step with an error that
//! names the client's outcome. [`Routes`] records each step's route, counts the steps by route and lists each step
//! where the client did not do what its route asks.
//!
//! With a client between, the check a provider over a process makes on each answer line no longer stands between
//! the suite and what it judges, and a step out of range holds the client to its rule and says nothing of the
//! provider. A run through a client is so a second run beside the run at the interface, not a replacement of it:
//! [`comparison`] names the cases whose results differ, and a client is asked for both runs, on the scripted
//! provider and on a real build.

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use portable_contract::{
    BindAnswer, BindReply, BindRequest, Client, Coverage, FindAnswer, FindBody, FindRequest,
    ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Reply, Request, SourceReport, decode_request,
};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::provider::{Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored};
use crate::suite::Report;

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

/// The route of one step; the module's documentation states the three.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Sent,
    Refused,
    Raw,
}

/// One Bind, Find or Read step and the route it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Routed {
    /// The case's place among the provider's opens, from 1.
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
    /// Sent Find and Read steps the client answered with its own `unavailable`.
    pub unavailable: u64,
    /// Each step where the client did not do what its route asks, in the run's order.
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
    ) -> Route {
        let route = if extra.is_empty() {
            match decode_request(line) {
                Ok(_) => Route::Sent,
                // The line yields its request id, so the fault lies in a typed value, which a client holds.
                Err(malformed) if malformed.request_id.as_deref() == Some(id) => Route::Refused,
                // The request id is at fault, and a client writes ids of its own.
                Err(_) => Route::Raw,
            }
        } else {
            Route::Raw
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
        route
    }

    /// Checks the step just recorded, of `route`, for which the client wrote `lines` lines; `own` says that the
    /// client delivered its own outcome and no answer, which it may do with no line once its gateway has ended.
    fn check(&mut self, route: Route, lines: u64, own: bool) {
        let left = match (route, lines) {
            (Route::Sent, 1) | (Route::Refused, 0) => return,
            (Route::Sent, 0) if own => return,
            (Route::Sent, 0) => "the client wrote no line for a request the contract accepts",
            (Route::Refused, _) => "the client wrote a line the contract refuses",
            _ => "the client wrote more than one line for one request",
        };
        let step = self.steps.len();
        let Routed {
            case, operation, ..
        } = self.steps[step - 1];
        (self.left).push(format!(
            "step {step} of the run, a {operation} of case {case}: {left}"
        ));
    }
}

/// What the far end of a client's pipes has seen.
#[derive(Default)]
pub(crate) struct Seen {
    /// How many lines the client wrote.
    pub(crate) lines: AtomicU64,
    /// The request id of the last line the client wrote that decoded.
    pub(crate) last_id: Mutex<Option<String>>,
    /// Why the far end stopped serving, where the wrapped provider failed a call.
    pub(crate) failure: Mutex<Option<ProviderError>>,
}

/// Takes `mutex` whether or not a thread panicked while it held it.
pub(crate) fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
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
/// Where the provider fails a call, the far end keeps the failure in `seen` and leaves, so the client sees its
/// gateway end.
pub(crate) fn serve<P: Provider>(
    inner: &Mutex<P>,
    gateway: &str,
    requests: impl std::io::Read,
    mut answers: impl Write,
    seen: &Seen,
) {
    let mut requests = BufReader::new(requests);
    loop {
        let mut line = Vec::new();
        if !matches!(requests.read_until(b'\n', &mut line), Ok(read) if read > 0) {
            return;
        }
        seen.lines.fetch_add(1, Ordering::SeqCst);
        let answer = match decode_request(&line) {
            Ok(request) => {
                *held(&seen.last_id) = Some(request.request_id().to_owned());
                let mut provider = held(inner);
                match request {
                    Request::Bind(request) => encoded(provider.bind(gateway, &plain(request))),
                    Request::Find(request) => encoded(provider.find(gateway, &plain(request))),
                    Request::Read(request) => encoded(provider.read(gateway, &plain(request))),
                }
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

/// Gives an answer the client delivered for a step of `route` the case's request id `id` back where the client
/// paired it: for a sent step, where the answer holds `written`, the id of the line the client wrote for the step;
/// for the client's own refusal, where the answer holds an id at all. Any other id stays, and the suite fails it.
fn restore(answer: &mut impl Echoes, route: Route, written: Option<&str>, id: &str) {
    let answered = answer.id();
    let paired = match route {
        Route::Sent => answered.is_some() && answered.as_deref() == written,
        Route::Refused | Route::Raw => answered.is_some(),
    };
    if paired {
        *answered = Some(id.to_owned());
    }
}

struct Peer<C> {
    client: C,
    seen: Arc<Seen>,
}

/// A provider that sends each step through a client of the type `C` to the provider `P`, by the routes of the
/// module's documentation.
pub struct ThroughClient<P, C = Client> {
    inner: Arc<Mutex<P>>,
    peers: HashMap<String, Peer<C>>,
    /// The threads of the far ends that may still serve.
    ends: Vec<JoinHandle<()>>,
    routes: Routes,
    opens: u64,
    make: Box<dyn Fn(Answers, Requests) -> std::io::Result<C>>,
}

impl<P: Provider + Send + 'static, C: CaseClient> ThroughClient<P, C> {
    /// A provider over `inner` with a client of its own for each gateway a case names, which `make` makes over the
    /// reader of its answer lines and the writer of its request lines.
    pub fn new(inner: P, make: impl Fn(Answers, Requests) -> std::io::Result<C> + 'static) -> Self {
        Self {
            inner: Arc::new(Mutex::new(inner)),
            peers: HashMap::new(),
            ends: Vec::new(),
            routes: Routes::default(),
            opens: 0,
            make: Box::new(make),
        }
    }

    /// The steps so far by route.
    pub fn routes(&self) -> &Routes {
        &self.routes
    }

    /// Ends every client and returns the wrapped provider once every far end has left.
    ///
    /// # Panics
    ///
    /// When a far end still serves ten seconds after its client was dropped: a client that keeps the writer of
    /// its requests past its own drop holds it.
    pub fn into_inner(mut self) -> P {
        self.peers.clear();
        for _ in 0..10_000 {
            if self.ends.iter().all(JoinHandle::is_finished) {
                break;
            }
            thread::sleep(Duration::from_millis(1));
        }
        assert!(
            self.ends.iter().all(JoinHandle::is_finished),
            "a far end still serves"
        );
        let Self { inner, ends, .. } = self;
        ends.into_iter().for_each(|end| drop(end.join()));
        let inner =
            Arc::try_unwrap(inner).unwrap_or_else(|_| unreachable!("every far end has left"));
        inner.into_inner().unwrap_or_else(PoisonError::into_inner)
    }

    /// The client of `gateway`, started with its far end at the gateway's first step through a client.
    fn peer(&mut self, gateway: &str) -> Result<&mut Peer<C>, ProviderError> {
        if !self.peers.contains_key(gateway) {
            let failed =
                |cause: std::io::Error| ProviderError(format!("a client's pipes: {cause}"));
            let (requests, written) = std::io::pipe().map_err(failed)?;
            let (answers, answered) = std::io::pipe().map_err(failed)?;
            let seen = Arc::new(Seen::default());
            let (inner, name, far) = (
                Arc::clone(&self.inner),
                gateway.to_owned(),
                Arc::clone(&seen),
            );
            let end = thread::Builder::new()
                .name("through-client".to_owned())
                .spawn(move || serve(&inner, &name, requests, answered, &far))
                .map_err(failed)?;
            self.ends.retain(|end| !end.is_finished());
            self.ends.push(end);
            let client = (self.make)(Box::new(BufReader::new(answers)), Box::new(written));
            let client = client.map_err(failed)?;
            self.peers.insert(gateway.to_owned(), Peer { client, seen });
        }
        Ok(self.peers.get_mut(gateway).expect("started"))
    }

    /// Runs `call` on the client of `gateway` for the step just routed, of `route` and the case's request id `id`,
    /// and checks the lines the client wrote for it. An answer the client delivered gets the case's id back where
    /// the client paired it; the inner `Err` names the client's own outcome where it delivered no answer. A failure
    /// of the wrapped provider behind the client's line is the step's failure.
    fn step<A: Echoes>(
        &mut self,
        gateway: &str,
        route: Route,
        id: &str,
        call: impl FnOnce(&mut C) -> Result<A, &'static str>,
    ) -> Result<Result<A, &'static str>, ProviderError> {
        let peer = self.peer(gateway)?;
        let before = peer.seen.lines.load(Ordering::SeqCst);
        let delivered = call(&mut peer.client);
        let wrote = peer.seen.lines.load(Ordering::SeqCst) - before;
        let failure = held(&peer.seen.failure).take();
        let written = (wrote > 0)
            .then(|| held(&peer.seen.last_id).clone())
            .flatten();
        self.routes.check(route, wrote, delivered.is_err());
        if let Some(failure) = failure {
            self.peers.remove(gateway);
            return Err(failure);
        }
        Ok(delivered.map(|mut answer| {
            restore(&mut answer, route, written.as_deref(), id);
            answer
        }))
    }
}

impl<P: Provider + Send + 'static, C: CaseClient> Provider for ThroughClient<P, C> {
    fn build_identity(&self) -> String {
        held(&self.inner).build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.peers.clear();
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
        let route = (self.routes).routed(self.opens, "bind", &line, &request.extra, id);
        if route == Route::Raw {
            return held(&self.inner).bind(gateway, request);
        }
        let (typed, wait) = (request.request.clone(), held(&self.inner).bind_wait());
        let call = |client: &mut C| match client.bind(typed, wait) {
            BindReply::Answer(answer) => Ok(answer),
            BindReply::UnofferedVersion => Err("an unoffered version"),
            BindReply::NoAnswer => Err("no answer"),
            BindReply::Unavailable => Err("the gateway had ended"),
        };
        self.step(gateway, route, id, call)?.map_err(|outcome| {
            // A client with no answer to its Bind has ended that gateway, and the next Bind starts a new one.
            self.peers.remove(gateway);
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
        let route = (self.routes).routed(self.opens, "find", &line, &request.extra, id);
        if route == Route::Raw {
            return held(&self.inner).find(gateway, request);
        }
        let typed = request.request.clone();
        let call = |client: &mut C| match client.find(typed) {
            Reply::Answer(answer) => Ok(answer),
            Reply::Unavailable => Err("unavailable"),
        };
        Ok(self.step(gateway, route, id, call)?.unwrap_or_else(|_| {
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
        let route = (self.routes).routed(self.opens, "read", &line, &request.extra, id);
        if route == Route::Raw {
            return held(&self.inner).read(gateway, request);
        }
        let typed = request.request.clone();
        let call = |client: &mut C| match client.read(typed) {
            Reply::Answer(answer) => Ok(answer),
            Reply::Unavailable => Err("unavailable"),
        };
        Ok(self.step(gateway, route, id, call)?.unwrap_or_else(|_| {
            self.routes.unavailable += 1;
            ReadAnswer {
                request_id: Some(id.clone()),
                body: ReadBody::Answered(ReadOutcome::Unavailable),
            }
        }))
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.peers.remove(gateway);
        held(&self.inner).close(gateway)
    }

    fn bind_wait(&self) -> Duration {
        held(&self.inner).bind_wait()
    }
}

/// The names of the cases whose results differ between `direct`, a run at the provider interface, and `through`,
/// a run of the same cases through a client, in the cases' order.
pub fn comparison(direct: &Report, through: &Report) -> Vec<String> {
    (direct.cases.iter().zip(&through.cases))
        .filter(|(one, other)| one.result != other.result)
        .map(|(one, _)| one.name.clone())
        .collect()
}
