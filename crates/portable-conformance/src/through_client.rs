//! Prototype of an outside seat: a provider that puts a client between the suite and another provider.
//!
//! The suite's one seam is [`Provider`], which stands on the provider's side of the line. [`ThroughClient`] gives
//! a client a place at it: it wraps any provider, and each Bind, Find and Read a rule-keeping client can send
//! goes through a client of the type `C`, over a pair of pipes whose far end a thread serves from the wrapped
//! provider. The case files then judge what the client delivered. Three routes:
//!
//! - **sent**: the line decodes as a request of the contract and holds no extra member. The client must write it.
//! - **refused**: a typed value is out of its range. The client must answer `malformed_request` itself and write
//!   nothing.
//! - **raw**: the line holds a member the contract does not define, or its only fault is the request id. No
//!   client that keeps the client rules can write such a line, since it chooses its own request ids and holds
//!   typed requests alone, so the step goes to the wrapped provider as it stands.
//!
//! The client chooses its own request ids. The far end records the id of each line it reads, and an answer the
//! client delivers under that id gets the case's id back, so the suite's echo check reads "the client paired
//! this answer with the request it wrote". [`Routes`] counts the steps by route and lists each step where the
//! client did not do what its route asks.

use std::collections::{BTreeMap, HashMap};
use std::io::{BufRead, BufReader, Write};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::Duration;

use portable_contract::{
    BindAnswer, BindReply, BindRequest, Client, Coverage, FindAnswer, FindBody, FindRequest,
    ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Reply, Request, SourceReport, decode_request,
};
use serde::Serialize;
use serde_json::Map;

use crate::provider::{Opened, Provider, ProviderError, Sent, Statement, StoreState, Stored};
use crate::suite::{CaseResult, Report};

/// How long a Bind waits for its answer: past the real-build provider's own start and resend bounds.
const BIND_WAIT: Duration = Duration::from_secs(120);

/// The reader a client under the suite reads its answer lines from.
pub type Answers = Box<dyn BufRead + Send>;

/// The writer a client under the suite writes its request lines to.
pub type Requests = Box<dyn Write + Send>;

/// A client the suite can stand behind: it speaks to one gateway over a line reader and a line writer, which
/// [`ThroughClient::new`] gives the function that makes it.
pub trait CaseClient {
    /// Sends a Bind; `Err` names the client's own outcome where it delivers no answer.
    fn bind(&mut self, request: BindRequest, wait: Duration) -> Result<BindAnswer, &'static str>;

    /// Sends a Find; `None` is the client's own `unavailable`.
    fn find(&mut self, request: FindRequest) -> Option<FindAnswer>;

    /// Sends a Read; `None` is the client's own `unavailable`.
    fn read(&mut self, request: ReadRequest) -> Option<ReadAnswer>;
}

impl CaseClient for Client {
    fn bind(&mut self, request: BindRequest, wait: Duration) -> Result<BindAnswer, &'static str> {
        match Self::bind(self, request, wait) {
            BindReply::Answer(answer) => Ok(answer),
            BindReply::UnofferedVersion => Err("the client's own outcome: an unoffered version"),
            BindReply::NoAnswer => Err("the client's own outcome: no answer"),
            BindReply::Unavailable => Err("the client's own outcome: the gateway had ended"),
        }
    }

    fn find(&mut self, request: FindRequest) -> Option<FindAnswer> {
        match Self::find(self, request) {
            Reply::Answer(answer) => Some(answer),
            Reply::Unavailable => None,
        }
    }

    fn read(&mut self, request: ReadRequest) -> Option<ReadAnswer> {
        match Self::read(self, request) {
            Reply::Answer(answer) => Some(answer),
            Reply::Unavailable => None,
        }
    }
}

/// The steps of a run by route, and each step where the client left its route.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Routes {
    /// Steps the client wrote as a line.
    pub sent: u64,
    /// Steps the client refused itself with `malformed_request` and never wrote.
    pub refused: u64,
    /// Steps no rule-keeping client can write, which went to the wrapped provider as they stand.
    pub raw: u64,
    /// Find and Read steps the client answered with its own `unavailable`.
    pub unavailable: u64,
    /// Each step where the client did not do what its route asks, in the run's order.
    pub left: Vec<String>,
    /// Every Bind, Find and Read step of the run, in its order.
    pub steps: Vec<Routed>,
}

/// One Bind, Find or Read step and the route it took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Routed {
    /// The case's place among the provider's opens, from 1.
    pub case: u64,
    /// `bind`, `find` or `read`.
    pub operation: &'static str,
    /// `sent`, `refused` or `raw`.
    pub route: &'static str,
    /// For a raw step, what keeps a client from writing its line: the members the contract does not define, or
    /// the request id. For a refused step, empty. For a sent step, `candidates` where the request holds them.
    pub why: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Route {
    Sent,
    Refused,
    Raw,
}

/// The route of a step whose line is `line` and whose request holds the request id `id`.
fn route(line: &[u8], extra: &Map<String, serde_json::Value>, id: &str) -> Route {
    if !extra.is_empty() {
        return Route::Raw;
    }
    match decode_request(line) {
        Ok(_) => Route::Sent,
        // The line yields its request id, so the fault lies in a typed value, which a client holds and refuses.
        Err(malformed) if malformed.request_id.as_deref() == Some(id) => Route::Refused,
        // The request id is at fault, and a client writes ids of its own.
        Err(_) => Route::Raw,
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

pub(crate) fn held<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

struct Peer<C> {
    client: C,
    seen: Arc<Seen>,
}

/// A provider that sends each step a client can send through a client of the type `C` to the provider `P`.
pub struct ThroughClient<P, C = Client> {
    inner: Arc<Mutex<P>>,
    peers: HashMap<String, Peer<C>>,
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
            routes: Routes::default(),
            opens: 0,
            make: Box::new(make),
        }
    }

    /// The steps so far by route.
    pub fn routes(&self) -> &Routes {
        &self.routes
    }

    /// Ends every client and returns the wrapped provider.
    ///
    /// # Panics
    ///
    /// When a far end still holds the provider, which it does only while a call of a client is pending.
    pub fn into_inner(mut self) -> P {
        self.peers.clear();
        let mut inner = Arc::clone(&self.inner);
        drop(self);
        // A far end leaves once its client's writer closes, which the drop above started.
        for _ in 0..2_000 {
            match Arc::try_unwrap(inner) {
                Ok(provider) => {
                    return provider
                        .into_inner()
                        .unwrap_or_else(PoisonError::into_inner);
                }
                Err(shared) => inner = shared,
            }
            thread::sleep(Duration::from_millis(1));
        }
        panic!("a far end still holds the provider");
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
            thread::Builder::new()
                .name("through-client".to_owned())
                .spawn(move || serve(&inner, &name, requests, answered, &far))
                .map_err(failed)?;
            let client = (self.make)(Box::new(BufReader::new(answers)), Box::new(written));
            let client = client.map_err(failed)?;
            self.peers.insert(gateway.to_owned(), Peer { client, seen });
        }
        Ok(self.peers.get_mut(gateway).expect("started"))
    }
}

impl Routes {
    /// Decides the route of a step of the case `case` and records it.
    pub(crate) fn routed(
        &mut self,
        case: u64,
        operation: &'static str,
        line: &[u8],
        extra: &Map<String, serde_json::Value>,
        id: &str,
        candidates: bool,
    ) -> Route {
        let route = route(line, extra, id);
        let (word, why) = match route {
            Route::Sent if candidates => ("sent", "candidates".to_owned()),
            Route::Sent => ("sent", String::new()),
            Route::Refused => ("refused", String::new()),
            Route::Raw if extra.is_empty() => ("raw", "the request id".to_owned()),
            Route::Raw => {
                let names: Vec<&str> = extra.keys().map(String::as_str).collect();
                ("raw", format!("undefined members: {}", names.join(", ")))
            }
        };
        if route == Route::Raw {
            self.raw += 1;
        }
        self.steps.push(Routed {
            case,
            operation,
            route: word,
            why,
        });
        route
    }

    /// Records that the client left its route at the step just recorded.
    fn leave(&mut self, what: &str) {
        let step = self.steps.len();
        self.left.push(format!("step {step} of the run: {what}"));
    }

    /// Counts the step just recorded, of `route`, whose client wrote `lines` lines for it; `own` says that the
    /// client answered the step itself with no answer of the gateway, which it may do with no line written once
    /// its gateway has ended.
    pub(crate) fn count(&mut self, route: Route, lines: u64, own: bool) {
        match (route, lines) {
            (Route::Sent, 1) => self.sent += 1,
            (Route::Sent, 0) if own => self.sent += 1,
            (Route::Refused, 0) => self.refused += 1,
            (Route::Sent, 0) => {
                self.sent += 1;
                self.leave("the client wrote no line for a request the contract accepts");
            }
            (Route::Refused, _) => {
                self.refused += 1;
                self.leave("the client wrote a line the contract refuses");
            }
            _ => {
                self.sent += 1;
                self.leave("the client wrote more than one line for one request");
            }
        }
    }
}

fn plain<T>(request: T) -> Sent<T> {
    Sent {
        request,
        extra: Map::new(),
    }
}

fn encoded<T: Serialize>(answer: Result<T, ProviderError>) -> Result<Vec<u8>, ProviderError> {
    serde_json::to_vec(&answer?)
        .map_err(|_| ProviderError("the answer holds a word the contract never sends".to_owned()))
}

/// The far end of one client's pipes: reads each line the client wrote, gives its request to the wrapped provider
/// on `gateway` and writes the answer's line. A line the contract refuses is answered as a provider answers it.
/// Where the provider fails a call, the far end keeps the failure and leaves, so the client sees its gateway end.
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
            Ok(mut bytes) => {
                bytes.push(b'\n');
                if answers.write_all(&bytes).is_err() {
                    return;
                }
            }
            Err(failure) => {
                *held(&seen.failure) = Some(failure);
                return;
            }
        }
    }
}

/// Gives an answer that a client delivered the case's request id `id` back where the client paired it: for a line
/// it wrote, where the answer holds `written_id`, the id of that line; for its own refusal, where the answer holds
/// an id at all.
pub(crate) fn restore(answer: &mut impl Echoes, route: Route, written_id: Option<&str>, id: &str) {
    let answered = answer.id();
    let paired = match route {
        Route::Sent => answered.is_some() && answered.as_deref() == written_id,
        Route::Refused | Route::Raw => answered.is_some(),
    };
    if paired {
        *answered = Some(id.to_owned());
    }
}

/// An answer's request id.
pub(crate) trait Echoes {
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

impl<P: Provider + Send + 'static, C: CaseClient> ThroughClient<P, C> {
    /// Runs `call` on the client of `gateway` for a step of `route` under the case's request id `id`. An answer
    /// the client delivered gets the case's id back where the client paired it: for a line it wrote, where the
    /// answer holds the id of that line; for its own refusal, where the answer holds an id at all. The inner
    /// `Err` names the client's own outcome where it delivered no answer; a failure of the wrapped provider
    /// behind the client's line is the step's failure.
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
        let written_id = held(&peer.seen.last_id).clone();
        self.routes.count(route, wrote, delivered.is_err());
        if let Some(failure) = failure {
            self.peers.remove(gateway);
            return Err(failure);
        }
        Ok(delivered.map(|mut answer| {
            restore(&mut answer, route, written_id.as_deref(), id);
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
        let route = (self.routes).routed(
            self.opens,
            "bind",
            &request.line(),
            &request.extra,
            id,
            false,
        );
        if route == Route::Raw {
            return held(&self.inner).bind(gateway, request);
        }
        let typed = request.request.clone();
        let delivered = self.step(gateway, route, id, |client| client.bind(typed, BIND_WAIT))?;
        delivered.map_err(|outcome| {
            // A client that got no answer to its Bind ends that gateway, and the next Bind starts a new one.
            self.peers.remove(gateway);
            ProviderError(format!("Bind through the client: {outcome}"))
        })
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        let id = &request.request.request_id;
        let candidates = request.request.candidates.is_some();
        let route = (self.routes).routed(
            self.opens,
            "find",
            &request.line(),
            &request.extra,
            id,
            candidates,
        );
        if route == Route::Raw {
            return held(&self.inner).find(gateway, request);
        }
        let typed = request.request.clone();
        let call = |client: &mut C| client.find(typed).ok_or("the client's own unavailable");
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
        let route = (self.routes).routed(
            self.opens,
            "read",
            &request.line(),
            &request.extra,
            id,
            false,
        );
        if route == Route::Raw {
            return held(&self.inner).read(gateway, request);
        }
        let typed = request.request.clone();
        let call = |client: &mut C| client.read(typed).ok_or("the client's own unavailable");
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
}

/// The two reports of one set of cases, `direct` at the provider interface and `through` a client, as lines of
/// text: each case with its two results and its steps by route, the totals, the reasons of the raw steps, and
/// the steps where the client left its route. The second value names the cases whose results differ.
pub fn comparison(direct: &Report, through: &Report, routes: &Routes) -> (String, Vec<String>) {
    use std::fmt::Write as _;
    let word = |result: &CaseResult| match result {
        CaseResult::Pass => "pass".to_owned(),
        CaseResult::Fail { step, reason } => format!("FAIL at step {step:?}: {reason}"),
        CaseResult::NotServed { capability } => {
            let (source, operation) = (&capability.source, capability.operation);
            format!("not served ({source}/{operation:?})")
        }
    };
    let mut by_case: BTreeMap<u64, [u64; 3]> = BTreeMap::new();
    for step in &routes.steps {
        let counts = by_case.entry(step.case).or_default();
        match step.route {
            "sent" => counts[0] += 1,
            "refused" => counts[1] += 1,
            _ => counts[2] += 1,
        }
    }
    let mut text = String::from("direct | through the client | sent | refused | raw | case\n");
    let mut differ = Vec::new();
    let mut opened = 0;
    for (one, other) in direct.cases.iter().zip(&through.cases) {
        // A case that fails before its store opens takes no place among the provider's opens.
        let unopened = matches!(&other.result, CaseResult::Fail { step: None, .. });
        opened += u64::from(!unopened);
        let [sent, refused, raw] = (by_case.get(&opened).copied())
            .filter(|_| !unopened)
            .unwrap_or_default();
        let (one_word, other_word) = (word(&one.result), word(&other.result));
        let name = &one.name;
        let _ = writeln!(
            text,
            "{one_word} | {other_word} | {sent} | {refused} | {raw} | {name}"
        );
        if one.result != other.result {
            differ.push(one.name.clone());
        }
    }
    let _ = writeln!(
        text,
        "steps: {} sent by the client, {} refused by the client itself, {} raw, and of those sent {} answered by the client's own unavailable",
        routes.sent, routes.refused, routes.raw, routes.unavailable
    );
    let mut reasons: BTreeMap<(&str, &str, &str), u64> = BTreeMap::new();
    for step in routes.steps.iter().filter(|step| !step.why.is_empty()) {
        *reasons
            .entry((step.route, step.operation, &step.why))
            .or_default() += 1;
    }
    for ((route, operation, why), count) in reasons {
        let _ = writeln!(text, "{count} {route} {operation}: {why}");
    }
    for left in &routes.left {
        let _ = writeln!(text, "left its route: {left}");
    }
    (text, differ)
}
