//! The release set through the contract crate's client in front of the scripted provider, beside the run at the
//! interface, and the adapter's routes on stub clients, each test failing on the wrong adapter it names.

use std::collections::{HashMap, HashSet};
use std::io::{BufRead, BufReader, Write};
#[cfg(target_os = "linux")]
use std::process::{Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender};
use std::thread;
use std::time::Duration;

#[cfg(target_os = "linux")]
use portable_conformance::ThroughProgram;
use portable_conformance::{
    Answers, Case, CaseClient, CaseReport, CaseResult, Lacked, NO_BINDING, NotServed, Opened,
    Provider, ProviderError, Report, Requests, Route, Routes, ScriptedProvider, Sent, Statement,
    Step, StoreState, Stored, ThroughClient, Variation, comparison, fixtures_dir, load_cases, run,
};
use portable_contract::{
    Answer, BindAnswer, BindBody, BindReply, BindRequest, Client, FindAnswer, FindBody,
    FindRequest, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, Reply, Request,
    decode_answer, decode_request,
};
use serde_json::value::RawValue;
use serde_json::{Value, json};

const HOST_REVISION: &str = "through-client";

/// The release set gives every case the result of the run at the interface, no step leaves its route, and the
/// counts by route are those worked by hand from the case files: 496 Bind, Find and Read steps (109, 236 and 151), of
/// which the four files of the host's own records hold 27 (`host-records-withheld.json` 2, 8 and 1,
/// `host-records-beside-memory.json` 1, 4 and 0, `host-records-beside-hidden.json` 1, 5 and 0,
/// `host-records-behind-a-restart.json` 2, 3 and 0), `retired-behind-a-restart.json` 15 (3, 4 and 8), the six files of
/// the shared cases 63 (15, 20 and 28), the two files of a return from an outage 18 (`return-behind-a-loss.json` 3, 4 and
/// 2, `restart-under-a-binding.json` 3, 3 and 3) and the others 373 (79, 185 and 109). The 14 steps with a member the contract does
/// not define are raw, the 6 of `out-of-range.json` with
/// a limit or a deadline out of its range are refused by the client itself, and the other 476 are sent, each as one line
/// of the client; no step is answered by the client's own `unavailable`. The client counts its own calls, 482, the sent
/// and the refused steps, and the provider behind it is called 490 times, once for each sent and each raw step: an
/// adapter that gave a raw step to the client as well, or a sent one to the provider beside its line, fails it. The
/// provider behind it also takes the eight restarts of the store that the files state, one in each of the eight files that
/// hold one: an adapter that took that step itself would pass each of the six whose answers do not show that a store
/// stopped.
#[test]
fn the_release_set_gives_the_same_results_through_the_contract_s_client_on_the_scripted_provider() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let direct = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    assert!(direct.passed, "the run at the interface passes");
    let calls = Arc::new(AtomicUsize::new(0));
    let mut provider = ThroughClient::new(counted(), tally(Arc::clone(&calls)));
    let through = run(&mut provider, &cases, HOST_REVISION);
    assert!(through.passed, "the run through the client passes");
    let routes = provider.routes().clone();
    let inner = provider.into_inner();
    assert_eq!(
        comparison(&direct, &through),
        Vec::<String>::new(),
        "cases whose results differ"
    );
    assert_eq!(
        routes.left,
        Vec::<String>::new(),
        "steps where the client left its route"
    );
    let of = |operation: &str| {
        (routes.steps.iter())
            .filter(|step| step.operation == operation)
            .count()
    };
    assert_eq!((of("bind"), of("find"), of("read")), (109, 236, 151));
    assert_eq!(
        (routes.sent, routes.refused, routes.raw, routes.unavailable),
        (476, 6, 14, 0)
    );
    assert_eq!(calls.load(Ordering::SeqCst), 482, "the client's calls");
    assert_eq!(inner.calls, 490, "the provider's Bind, Find and Read calls");
    assert_eq!(inner.restarts, 8, "the restarts the provider took");
}

/// The contract crate's client with a count of its Bind, Find and Read calls.
struct Tally {
    client: Client,
    calls: Arc<AtomicUsize>,
}

impl CaseClient for Tally {
    fn bind(&mut self, request: BindRequest, wait: Duration) -> BindReply {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.client.bind(request, wait)
    }

    fn find(&mut self, request: FindRequest) -> Reply<FindAnswer> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.client.find(request)
    }

    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.client.read(request)
    }
}

/// The function that makes a [`Tally`] over each gateway's pipes, all counting into `calls`.
fn tally(calls: Arc<AtomicUsize>) -> impl Fn(Answers, Requests) -> std::io::Result<Tally> {
    move |answers, requests| {
        let client = Client::new(answers, requests)?;
        let calls = Arc::clone(&calls);
        Ok(Tally { client, calls })
    }
}

type Peer = Option<Box<dyn Provider>>;

/// `calls` counts `bind`, `find`, and `read` attempts, including those that return an error or panic, and `restarts`
/// the restarts of the store.
struct Counted {
    inner: ScriptedProvider,
    calls: usize,
    restarts: usize,
    fails: bool,
    panics: bool,
    held_until: Option<Receiver<()>>,
    entered: Option<Sender<()>>,
    opened: Option<Sender<()>>,
    reached: HashSet<String>,
    wait: Option<Duration>,
    /// The version each bound answer names, in place of the scripted provider's.
    version: Option<u32>,
    /// What [`Provider::advises`] answers, where no client stands in front.
    advises: Option<fn(Variation) -> Peer>,
    _dropped: OnDrop,
}

struct OnDrop(Option<Sender<thread::ThreadId>>);

impl Drop for OnDrop {
    fn drop(&mut self) {
        if let Some(sender) = &self.0 {
            let _ = sender.send(thread::current().id());
        }
    }
}

impl Counted {
    fn called(&mut self, gateway: &str) {
        self.calls += 1;
        self.reached.insert(gateway.to_owned());
    }
}

impl Provider for Counted {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        if let Some(opened) = &self.opened {
            let _ = opened.send(());
        }
        self.reached.clear();
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.inner.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.restarts += usize::from(*state == StoreState::Restarted);
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.called(gateway);
        let mut answer = self.inner.bind(gateway, request)?;
        if let (BindBody::Bound { version, .. }, Some(other)) = (&mut answer.body, self.version) {
            *version = other;
        }
        Ok(answer)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        self.called(gateway);
        if let Some(entered) = &self.entered {
            let _ = entered.send(());
        }
        if let Some(release) = &self.held_until {
            let _ = release.recv_timeout(Duration::from_secs(5));
        }
        if self.fails {
            return Err(ProviderError("planted".to_owned()));
        }
        assert!(!self.panics, "a planted panic");
        self.inner.find(gateway, request)
    }

    fn read(
        &mut self,
        gateway: &str,
        request: &Sent<ReadRequest>,
    ) -> Result<ReadAnswer, ProviderError> {
        self.called(gateway);
        self.inner.read(gateway, request)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        if !self.reached.remove(gateway) {
            return Err(ProviderError(format!(
                "a close of {gateway}, which no call reached"
            )));
        }
        self.inner.close(gateway)
    }

    fn bind_wait(&self) -> Duration {
        self.wait.unwrap_or_else(|| self.inner.bind_wait())
    }

    fn advises(&self, rule: Variation) -> Peer {
        self.advises.and_then(|advises| advises(rule))
    }
}

fn counted() -> Counted {
    Counted {
        inner: ScriptedProvider::new(),
        calls: 0,
        restarts: 0,
        fails: false,
        held_until: None,
        panics: false,
        entered: None,
        opened: None,
        reached: HashSet::new(),
        wait: None,
        version: None,
        advises: None,
        _dropped: OnDrop(None),
    }
}

/// A case of one workspace `a` with one memory `kept`, which a gateway `g` binds for Find and Read at its step 2,
/// with `steps` behind.
fn case(steps: Value) -> Case {
    case_at(&[1], steps)
}

/// [`case`], whose Bind offers `versions`.
fn case_at(versions: &[u32], steps: Value) -> Case {
    let mut all = vec![
        json!({"workspace": {"name": "a"}}),
        json!({"put": {"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "victor",
            "rationale": "a memory the requests aim at", "writer": "assistant", "lineage": "kept"}}),
        json!({"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
            "versions": versions, "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}}),
    ];
    all.extend(steps.as_array().expect("steps").iter().cloned());
    serde_json::from_value(json!({"name": "inline", "steps": all})).expect("a case")
}

fn find_victor() -> Value {
    json!({"find": {"gateway": "g", "query": "victor", "sources": ["memory"], "limit": 5, "deadline_ms": 1000,
        "expect": {"count": 1, "includes": ["kept"]}}})
}

fn find_unavailable() -> Value {
    json!({"find": {"gateway": "g", "query": "victor", "sources": ["memory"], "limit": 5, "deadline_ms": 1000,
        "expect": {"count": 0, "sources": [{"source": "memory", "outcome": "unavailable"}]}}})
}

/// A Find with a limit above its range, which the client refuses itself.
fn find_refused() -> Value {
    json!({"find": {"gateway": "g", "query": "victor", "sources": ["memory"], "limit": 33, "deadline_ms": 1000,
        "expect": {"refused": "malformed_request"}}})
}

/// A Find and a Read with a value out of its range get the client's own refusal under the case's id, are recorded
/// `refused` and reach no wrapped provider. An adapter that passes such a step on to the provider, records it
/// `sent`, or answers the refusal itself without calling the client, fails the test.
#[test]
fn a_find_and_a_read_out_of_range_are_refused_by_the_client_itself_and_reach_no_provider() {
    let long = "x".repeat(portable_contract::MAX_LINE_BYTES);
    let case = case(json!([
        {"find": {"gateway": "g", "query": "victor", "sources": ["memory"], "limit": 33, "deadline_ms": 1000,
            "expect": {"refused": "malformed_request"}}},
        {"read": {"gateway": "g", "source": "memory", "key": {"latest": "kept"}, "deadline_ms": 5001,
            "expect": {"refused": "malformed_request"}}},
        {"find": {"gateway": "g", "query": long, "sources": ["memory"], "limit": 5, "deadline_ms": 1000,
            "expect": {"refused": "malformed_request"}}},
        {"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s", "versions": [0],
            "sources": ["memory"], "operations": ["find"], "expect": {"refused": "malformed_request"}}},
        {"close": {"gateway": "h"}},
    ]));
    assert!(run(&mut counted(), std::slice::from_ref(&case), HOST_REVISION).passed);
    let calls = Arc::new(AtomicUsize::new(0));
    let mut provider = ThroughClient::new(counted(), tally(Arc::clone(&calls)));
    let report = run(&mut provider, &[case], HOST_REVISION);
    let routes = provider.routes().clone();
    let inner = provider.into_inner();
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    let taken: Vec<Route> = routes.steps.iter().map(|step| step.route).collect();
    assert_eq!(
        taken,
        [
            Route::Sent,
            Route::Refused,
            Route::Refused,
            Route::Refused,
            Route::Refused
        ]
    );
    assert_eq!((routes.sent, routes.refused, routes.raw), (1, 4, 0));
    assert_eq!(
        calls.load(Ordering::SeqCst),
        5,
        "each step reaches the client"
    );
    assert_eq!(
        inner.calls, 1,
        "the Bind alone reaches the wrapped provider"
    );
    assert_eq!(routes.left, Vec::<String>::new());
}

/// A failure of the wrapped provider behind the client's line, an error or a panic, fails the step with the
/// provider's error, where the client sees its gateway end and would answer `unavailable` itself, which the step
/// expects. An adapter that takes the client's outcome and drops the failure, or lets the panic end the far end
/// unreported, fails the test.
#[test]
fn a_failure_of_the_provider_behind_the_client_s_line_fails_the_step() {
    for (failing, said) in [
        (
            Counted {
                fails: true,
                ..counted()
            },
            "the provider failed: planted",
        ),
        (
            Counted {
                panics: true,
                ..counted()
            },
            "the provider failed: the provider panicked",
        ),
    ] {
        let mut provider = ThroughClient::new(failing, Client::new);
        let report = run(
            &mut provider,
            &[case(json!([find_unavailable()]))],
            HOST_REVISION,
        );
        let routes = provider.routes().clone();
        drop(provider.into_inner());
        let reason = failed_at(&report.cases[0].result, 3);
        assert!(reason.contains(said), "{reason}");
        assert_eq!(routes.unavailable, 0);
    }
}

/// A wrapped provider that binds an offered version 2 fails the Bind's step in the far end's own name, since the far end
/// would refuse the binding's `reach`. One that binds a version outside the offer leaves it to the client, which takes no
/// such binding. Rejects a suite that calls the first failure the provider's.
#[test]
fn a_provider_that_binds_version_2_fails_the_bind_through_a_client() {
    for (version, said) in [
        (
            2,
            "the suite's far end failed: it carries the contract up to version 1, and the provider bound version 2",
        ),
        (
            9,
            "the provider failed: Bind through the client: the client's own outcome, an unoffered version",
        ),
    ] {
        let binding = Counted {
            version: Some(version),
            ..counted()
        };
        let mut provider = ThroughClient::new(binding, Client::new);
        let offering = serde_json::from_value(json!({"name": "inline", "steps": [
            {"workspace": {"name": "a"}},
            {"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
                "versions": [1, 2], "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}},
        ]}));
        let report = run(&mut provider, &[offering.expect("a case")], HOST_REVISION);
        drop(provider.into_inner());
        assert_eq!(failed_at(&report.cases[0].result, 1), said);
    }
}

#[test]
fn a_provider_failure_behind_the_client_s_own_unavailable_fails_the_gateway_s_next_step() {
    let (release, held_until) = std::sync::mpsc::channel();
    let failing = Counted {
        fails: true,
        held_until: Some(held_until),
        ..counted()
    };
    let mut provider = ThroughClient::new(failing, stub(Act::Releases(release)));
    let late = json!({"find": {"gateway": "g", "query": "victor", "sources": ["memory"], "limit": 5,
        "deadline_ms": 1, "expect": {"count": 0, "sources": [{"source": "memory", "outcome": "unavailable"}]}}});
    let steps = json!([late, find_unavailable()]);
    let report = run(&mut provider, &[case(steps)], HOST_REVISION);
    let routes = provider.routes().clone();
    drop(provider.into_inner());
    let reason = failed_at(&report.cases[0].result, 4);
    assert!(reason.contains("the provider failed: planted"), "{reason}");
    assert_eq!(routes.unavailable, 1);
}

/// What a stub client does in front of the contract crate's client.
#[derive(Clone)]
enum Act {
    /// Delivers each Find's answer under another request id than its line's.
    OtherId,
    /// Delivers each answer of this operation under the request id it was given.
    Stamp(&'static str),
    /// Delivers each Find's answer under the case's request id `conformance-2`.
    CaseId,
    /// Signals the receiver before calling `self.client.find` at each Find that follows an earlier Find.
    Releases(Sender<()>),
    /// Returns this outcome of its own to each Bind and writes no line.
    Own(BindReply),
    /// Answers each Find itself and writes no line.
    Silent,
    /// Sends its first Find, and answers each later one with that Find's answer and no line.
    Replay,
    /// Sends each Find, and answers each later one with the first Find's answer.
    ReplayWriting,
    /// Writes each Find twice and delivers the second answer.
    Twice,
    /// Answers each Find and each Read with its own `unavailable` and writes no line.
    Unavailable,
    /// Tells the receiver the wait each Bind was given.
    Waits(Sender<Duration>),
    /// Answers each Find with a refusal of its own under an id of this many bytes, or under none, and writes no line.
    Refuses(Option<usize>),
}

struct Stub {
    client: Client,
    act: Act,
    first: Option<FindAnswer>,
}

impl CaseClient for Stub {
    fn bind(&mut self, request: BindRequest, wait: Duration) -> BindReply {
        let given = Some(request.request_id.clone());
        match &self.act {
            Act::Own(reply) => reply.clone(),
            Act::Stamp("bind") => match self.client.bind(request, wait) {
                BindReply::Answer(answer) => BindReply::Answer(BindAnswer {
                    request_id: given,
                    ..answer
                }),
                own => own,
            },
            Act::Waits(waits) => {
                let _ = waits.send(wait);
                self.client.bind(request, wait)
            }
            _ => self.client.bind(request, wait),
        }
    }

    fn find(&mut self, request: FindRequest) -> Reply<FindAnswer> {
        let given = request.request_id.clone();
        let relabel = |reply, id: &str| match reply {
            Reply::Answer(answer) => Reply::Answer(FindAnswer {
                request_id: Some(id.to_owned()),
                ..answer
            }),
            Reply::Unavailable => Reply::Unavailable,
        };
        match self.act {
            Act::OtherId => relabel(self.client.find(request), "another"),
            Act::Stamp("find") => relabel(self.client.find(request), &given),
            Act::CaseId => relabel(self.client.find(request), "conformance-2"),
            Act::Releases(ref release) => {
                if self.first.is_some() {
                    let _ = release.send(());
                }
                self.first = Some(FindAnswer {
                    request_id: None,
                    body: FindBody::Found {
                        results: Vec::new(),
                        sources: Vec::new(),
                    },
                });
                self.client.find(request)
            }
            Act::Silent => Reply::Answer(FindAnswer {
                request_id: None,
                body: FindBody::Found {
                    results: Vec::new(),
                    sources: Vec::new(),
                },
            }),
            Act::Replay => match &self.first {
                Some(first) => Reply::Answer(first.clone()),
                None => {
                    let reply = self.client.find(request);
                    if let Reply::Answer(answer) = &reply {
                        self.first = Some(answer.clone());
                    }
                    reply
                }
            },
            Act::ReplayWriting => {
                let reply = self.client.find(request);
                match (&self.first, &reply) {
                    (Some(first), _) => Reply::Answer(first.clone()),
                    (None, Reply::Answer(answer)) => {
                        self.first = Some(answer.clone());
                        reply
                    }
                    (None, Reply::Unavailable) => reply,
                }
            }
            Act::Twice => {
                let _ = self.client.find(request.clone());
                self.client.find(request)
            }
            Act::Unavailable => Reply::Unavailable,
            Act::Refuses(bytes) => Reply::Answer(FindAnswer {
                request_id: bytes.map(|bytes| "i".repeat(bytes)),
                body: FindBody::Refused {
                    refusal: Refusal::MalformedRequest,
                },
            }),
            Act::Own(_) | Act::Stamp(_) | Act::Waits(_) => self.client.find(request),
        }
    }

    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer> {
        let given = Some(request.request_id.clone());
        match self.act {
            Act::Unavailable => Reply::Unavailable,
            Act::Stamp("read") => match self.client.read(request) {
                Reply::Answer(answer) => Reply::Answer(ReadAnswer {
                    request_id: given,
                    ..answer
                }),
                Reply::Unavailable => Reply::Unavailable,
            },
            _ => self.client.read(request),
        }
    }
}

/// The function that makes a [`Stub`] with `act` over each gateway's pipes.
fn stub(act: Act) -> impl Fn(Answers, Requests) -> std::io::Result<Stub> {
    move |answers, requests| {
        let client = Client::new(answers, requests)?;
        let act = act.clone();
        Ok(Stub {
            client,
            act,
            first: None,
        })
    }
}

fn through_stub(act: Act, steps: Value) -> (CaseResult, Routes) {
    let mut provider = ThroughClient::new(ScriptedProvider::new(), stub(act));
    let report = run(&mut provider, &[case(steps)], HOST_REVISION);
    let routes = provider.routes().clone();
    drop(provider.into_inner());
    (report.cases[0].result.clone(), routes)
}

/// The reason a case failed at `step`.
fn failed_at(result: &CaseResult, step: usize) -> &str {
    match result {
        CaseResult::Fail {
            step: Some(at),
            reason,
        } if *at == step => reason,
        other => panic!("{other:?} is a failure at step {step}"),
    }
}

/// An answer the client delivers under another id than its line's keeps it, so the suite fails the case at the
/// step. An adapter that gives every answer the case's id fails the test.
#[test]
fn an_answer_under_another_id_than_its_line_s_keeps_it_and_fails_the_case() {
    let (result, routes) = through_stub(Act::OtherId, json!([find_victor()]));
    let reason = failed_at(&result, 3);
    assert!(
        reason.contains("request id is Some(\"another\")"),
        "{reason}"
    );
    assert_eq!(routes.left, Vec::<String>::new());
}

/// A client that labels an answer with the request id it was given gets no pass from the suite's echo check, for
/// a Bind, a Find and a Read. An adapter that hands the client the case's own request id with one of them fails
/// the test.
#[test]
fn an_answer_under_the_id_the_client_was_given_fails_the_case() {
    let read = json!({"read": {"gateway": "g", "source": "memory", "key": {"latest": "kept"}, "deadline_ms": 1000,
        "expect": {"outcome": "content", "memory": "kept"}}});
    for (operation, steps, step) in [
        ("bind", json!([]), 2),
        ("find", json!([find_victor()]), 3),
        ("read", json!([read]), 3),
    ] {
        let (result, _) = through_stub(Act::Stamp(operation), steps);
        let reason = failed_at(&result, step);
        assert!(
            reason.contains("request id is Some(\"\")"),
            "{operation}: {reason}"
        );
    }
    let (result, _) = through_stub(Act::Stamp("find"), json!([find_refused()]));
    let reason = failed_at(&result, 3);
    assert!(reason.contains("request id is Some(\"\")"), "{reason}");
}

/// The client's own refusal gets the case's id under an id of each length the contract allows, 1 byte and 128
/// among them, and keeps an id of 129 bytes, which fails the case. An adapter whose bound on the id is one short
/// at either end fails the test.
#[test]
fn a_refusal_of_the_client_s_own_gets_the_case_s_id_under_an_id_within_the_contract_s_bounds() {
    for bytes in [1, 128] {
        let (result, _) = through_stub(Act::Refuses(Some(bytes)), json!([find_refused()]));
        assert_eq!(result, CaseResult::Pass, "an id of {bytes} bytes");
    }
    let (result, _) = through_stub(Act::Refuses(Some(129)), json!([find_refused()]));
    let reason = failed_at(&result, 3);
    assert!(reason.contains("the answer's request id is"), "{reason}");
}

/// The client's own refusal under no request id fails its step also where the case's line yields none at the
/// interface, a line of `MAX_LINE_BYTES` bytes or more, with an error that says so. An adapter that leaves such a
/// refusal as the client gave it passes the suite's echo check, which expects no id there, and fails the test.
#[test]
fn a_refusal_of_the_client_s_own_under_no_id_fails_a_step_whose_line_yields_none() {
    let long = "x".repeat(portable_contract::MAX_LINE_BYTES);
    let find = json!({"find": {"gateway": "g", "query": long, "sources": ["memory"], "limit": 5,
        "deadline_ms": 1000, "expect": {"refused": "malformed_request"}}});
    let (result, _) = through_stub(Act::Refuses(None), json!([find]));
    let reason = failed_at(&result, 3);
    assert!(reason.contains("carries no request id"), "{reason}");
}

#[test]
fn an_unpaired_answer_under_the_case_s_own_id_fails_the_step() {
    let (result, routes) = through_stub(Act::CaseId, json!([find_victor()]));
    let reason = failed_at(&result, 3);
    assert!(reason.contains("the case's request id"), "{reason}");
    assert_eq!(routes.left, Vec::<String>::new());
}

/// Each of Bind's three outcomes of the client's own fails the step with an error that names it. An adapter that
/// answers for the client fails the test.
#[test]
fn each_of_bind_s_outcomes_of_the_client_s_own_fails_the_step_and_names_it() {
    for (reply, word) in [
        (BindReply::UnofferedVersion, "an unoffered version"),
        (BindReply::NoAnswer, "no answer"),
        (BindReply::Unavailable, "the gateway had ended"),
    ] {
        let (result, routes) = through_stub(Act::Own(reply), json!([]));
        let reason = failed_at(&result, 2);
        assert!(
            reason.contains(&format!("the client's own outcome, {word}")),
            "{reason}"
        );
        assert_eq!(
            routes.left,
            Vec::<String>::new(),
            "an outcome of the client's own needs no line"
        );
    }
}

/// A client that writes no line for a sent step is listed as off its route. An adapter that counts the step `sent`
/// and lists nothing fails the test.
#[test]
fn a_client_that_writes_no_line_for_a_sent_step_is_listed_off_its_route() {
    let (result, routes) = through_stub(Act::Silent, json!([find_victor()]));
    let reason = failed_at(&result, 3);
    assert!(reason.contains("request id is None"), "{reason}");
    assert_eq!(
        routes.left,
        [
            "step 2 of the run, a find of case 1: the client wrote no line for a request the contract accepts"
        ]
    );
}

/// An answer the client delivers with no line for its step gets no case id back, also where it carries the id of
/// the line the client wrote for an earlier step. An adapter that gives it the case's id for the last line written
/// fails the test.
#[test]
fn an_earlier_answer_delivered_with_no_line_fails_the_case() {
    let (result, routes) = through_stub(Act::Replay, json!([find_victor(), find_victor()]));
    let reason = failed_at(&result, 4);
    assert!(reason.contains("the answer's request id is"), "{reason}");
    assert_eq!(routes.left.len(), 1, "{:?}", routes.left);
    let steps = json!([find_victor(), find_victor()]);
    let (result, routes) = through_stub(Act::ReplayWriting, steps);
    let reason = failed_at(&result, 4);
    assert!(reason.contains("the answer's request id is"), "{reason}");
    assert_eq!(routes.left, Vec::<String>::new());
}

/// A client that writes two lines for one step is listed as off its route, where the case alone passes. An adapter
/// that checks no more than that a line was written fails the test.
#[test]
fn a_client_that_writes_two_lines_for_a_step_is_listed_off_its_route() {
    let (result, routes) = through_stub(Act::Twice, json!([find_victor()]));
    assert_eq!(result, CaseResult::Pass);
    assert_eq!(
        routes.left,
        [
            "step 2 of the run, a find of case 1: the client wrote more than one line for one request"
        ]
    );
}

/// The contract crate's client, which leaves the first byte of a further line on its writer behind each Find and,
/// where `parting`, writes a line on it in its own drop.
struct Trails {
    client: Client,
    requests: Shared,
    parting: bool,
}

impl Drop for Trails {
    fn drop(&mut self) {
        if self.parting {
            let _ = std::io::Write::write_all(&mut self.requests, b"{}\n");
        }
    }
}

/// The function that makes a [`Trails`] over each gateway's pipes.
fn trails(parting: bool) -> impl Fn(Answers, Requests) -> std::io::Result<Trails> {
    move |answers, requests| {
        let requests = Shared(Arc::new(std::sync::Mutex::new(requests)));
        let client = Client::new(answers, requests.clone())?;
        Ok(Trails {
            client,
            requests,
            parting,
        })
    }
}

/// A line a client writes in its own drop is listed at the retirement that drops it, here its gateway's close. An
/// adapter that looks at a client's lines ahead of the client's drop fails the test.
#[test]
fn a_line_the_client_writes_in_its_own_drop_is_listed() {
    let mut provider = ThroughClient::new(counted(), trails(true));
    let steps = json!([{"close": {"gateway": "g"}}]);
    let report = run(&mut provider, &[case(steps)], HOST_REVISION);
    let routes = provider.routes().clone();
    drop(provider.into_inner());
    assert!(report.passed, "{report:?}");
    assert_eq!(
        routes.left,
        ["the client of gateway g in case 1: a line written outside any step"]
    );
}

impl CaseClient for Trails {
    fn bind(&mut self, request: BindRequest, wait: Duration) -> BindReply {
        self.client.bind(request, wait)
    }

    fn find(&mut self, request: FindRequest) -> Reply<FindAnswer> {
        let reply = self.client.find(request);
        std::io::Write::write_all(&mut self.requests, b"{").expect("the byte is written");
        reply
    }

    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer> {
        self.client.read(request)
    }
}

/// A line the client begins in a step and leaves with no line feed is a line of that step, which a gateway serves
/// when its input ends: behind the one line of a sent step it is a second line, and in a refused step it is a line
/// for a request the contract refuses. A case of one such step alone passes, and the step is listed once, with
/// nothing more at the client's retirement. Where a second sent step follows the first, its one line ends the line
/// left unended, and the line it leaves in turn lists it too. Where a step the client refuses itself follows it, the
/// byte that step adds to the line left unended lists that step too. An adapter that counts a step's lines at their
/// line feeds alone lists no step, one that looks for a line left unended only where none stood at the step's start
/// misses the second sent step, and one that records whether a line stands unended and not how many bytes it holds
/// misses the refused step behind a sent one; each fails the test.
#[test]
fn a_line_the_client_begins_in_a_step_and_leaves_unended_is_a_line_of_that_step() {
    let second = "the client wrote more than one line for one request";
    let refused = "the client wrote a line for a request the contract refuses";
    for (finds, listed) in [
        (json!([find_victor()]), vec![second]),
        (json!([find_refused()]), vec![refused]),
        (json!([find_victor(), find_victor()]), vec![second, second]),
        (
            json!([find_victor(), find_refused()]),
            vec![second, refused],
        ),
    ] {
        let mut provider = ThroughClient::new(counted(), trails(false));
        let report = run(&mut provider, &[case(finds)], HOST_REVISION);
        let routes = provider.routes().clone();
        drop(provider.into_inner());
        if listed.len() == 1 {
            assert_eq!(report.cases[0].result, CaseResult::Pass, "{listed:?}");
        }
        let listed: Vec<String> = (2..)
            .zip(listed)
            .map(|(step, left)| format!("step {step} of the run, a find of case 1: {left}"))
            .collect();
        assert_eq!(routes.left, listed);
    }
}

/// Bytes a client adds outside any step, with no line feed, to a line it had left unended are listed like a line
/// written there: at the gateway's next step, and at its close. The case's first Find leaves one byte unended and
/// is listed for it, and the function that makes the client of the case's second gateway adds one byte on the
/// writer of the first. An adapter that records whether a line stands unended, and not how many bytes it holds,
/// lists the first Find alone and fails the test.
#[test]
fn bytes_added_outside_any_step_to_a_line_left_unended_are_listed() {
    let of = |step: usize, left: &str| format!("step {step} of the run, a find of case 1: {left}");
    let refused = "the client wrote a line for a request the contract refuses";
    let ahead = "the client wrote a line outside any step, ahead of this one";
    let at_close = "the client of gateway g in case 1: a line written outside any step".to_owned();
    for (rest, listed) in [
        (find_refused(), vec![of(4, ahead), of(4, refused)]),
        (json!({"close": {"gateway": "g"}}), vec![at_close]),
    ] {
        let first = std::sync::Mutex::new(None::<Shared>);
        let make = move |answers, requests: Requests| {
            let made = trails(false)(answers, requests)?;
            let mut first = first.lock().expect("the first");
            match first.take() {
                Some(mut first) => std::io::Write::write_all(&mut first, b"{")?,
                None => *first = Some(made.requests.clone()),
            }
            Ok(made)
        };
        let mut provider = ThroughClient::new(counted(), make);
        let bind = json!({"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s",
            "versions": [1], "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}});
        let steps = json!([find_victor(), bind, rest]);
        let report = run(&mut provider, &[case(steps)], HOST_REVISION);
        let routes = provider.routes().clone();
        drop(provider.into_inner());
        assert!(report.passed, "{report:?}");
        let second = "the client wrote more than one line for one request";
        assert_eq!(routes.left, [vec![of(2, second)], listed].concat());
    }
}

/// A byte a client adds to a line it had left unended over the line bound is listed like any other. The function
/// that makes the client of the case's second gateway writes the bound and one byte on the writer of the first,
/// outside any step and with no line feed, and the Find the first client then refuses itself adds one byte more.
/// An adapter that records the length of the line it keeps, which ends at the bound and one byte, and not the
/// length of each part, lists the write outside any step alone and fails the test.
#[test]
fn a_byte_added_to_a_line_left_unended_over_the_line_bound_is_listed() {
    let first = std::sync::Mutex::new(None::<Shared>);
    let make = move |answers, requests: Requests| {
        let made = trails(false)(answers, requests)?;
        let mut first = first.lock().expect("the first");
        let over = vec![b'x'; portable_contract::MAX_LINE_BYTES + 1];
        match first.take() {
            Some(mut first) => std::io::Write::write_all(&mut first, &over)?,
            None => *first = Some(made.requests.clone()),
        }
        Ok(made)
    };
    let mut provider = ThroughClient::new(counted(), make);
    let bind = json!({"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s",
        "versions": [1], "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}});
    let steps = json!([bind, find_refused()]);
    let report = run(&mut provider, &[case(steps)], HOST_REVISION);
    let routes = provider.routes().clone();
    drop(provider.into_inner());
    assert!(report.passed, "{report:?}");
    let of = |left: &str| format!("step 3 of the run, a find of case 1: {left}");
    let ahead = "the client wrote a line outside any step, ahead of this one";
    let refused = "the client wrote a line for a request the contract refuses";
    assert_eq!(routes.left, [of(ahead), of(refused)]);
}

/// The client's own `unavailable` to a Find and a Read becomes the answer a provider gives under the case's id,
/// every source the Find asked `unavailable`, and is counted. An adapter that builds the answer under no id, with
/// no source, or counts nothing, fails the test.
#[test]
fn the_client_s_own_unavailable_becomes_a_provider_s_answer_and_is_counted() {
    let read = json!({"read": {"gateway": "g", "source": "memory", "key": {"latest": "kept"}, "deadline_ms": 1000,
        "expect": {"outcome": "unavailable"}}});
    let bind = json!({"bind": {"gateway": "d", "workspace": "a", "principal": "p", "host_session": "s",
        "versions": [1], "sources": ["memory", "derived"], "operations": ["find"], "expect": {"bound": {}}}});
    let find = json!({"find": {"gateway": "d", "query": "victor", "sources": ["memory", "derived"], "limit": 5,
        "deadline_ms": 1000, "expect": {"count": 0, "sources": [{"source": "memory", "outcome": "unavailable"},
        {"source": "derived", "outcome": "unavailable"}]}}});
    let (result, routes) = through_stub(Act::Unavailable, json!([bind, find, read]));
    assert_eq!(result, CaseResult::Pass);
    assert_eq!(routes.unavailable, 2);
    assert_eq!(routes.left, Vec::<String>::new());
}

fn report(cases: &[(&str, CaseResult)]) -> Report {
    let cases = (cases.iter())
        .map(|(name, result)| CaseReport {
            name: (*name).to_owned(),
            result: result.clone(),
        })
        .collect();
    Report {
        contract_version: 1,
        bound_versions: [1].into(),
        build: "b".to_owned(),
        host_revision: HOST_REVISION.to_owned(),
        cases,
        not_served: Vec::new(),
        listed_but_not_served: Vec::new(),
        passed: true,
        passed_over: Vec::new(),
        program: None,
        case_set: None,
        advice: Vec::new(),
        answered_in_place: 0,
    }
}

/// The comparison names each case whose result differs, and each case that stands at another place or in one
/// report alone, so two runs of different cases never compare equal. A comparison that pairs the cases by place
/// and stops at the shorter report fails the test.
#[test]
fn the_comparison_names_a_differing_case_and_each_case_out_of_place() {
    let fail = CaseResult::Fail {
        step: Some(1),
        reason: "r".to_owned(),
    };
    let both = report(&[("a", CaseResult::Pass), ("b", CaseResult::Pass)]);
    assert_eq!(comparison(&both, &both), Vec::<String>::new());
    let failed = report(&[("a", CaseResult::Pass), ("b", fail)]);
    assert_eq!(comparison(&both, &failed), ["b"]);
    assert_eq!(
        comparison(&both, &report(&[("a", CaseResult::Pass)])),
        ["b"]
    );
    let swapped = report(&[("b", CaseResult::Pass), ("a", CaseResult::Pass)]);
    assert_eq!(comparison(&both, &swapped), ["a", "b"]);
    let mut listed = both.clone();
    let capability = serde_json::from_value(json!({"source": "derived", "operation": "find"}));
    let capability = Lacked::Capability(capability.expect("a capability"));
    let case = "b".to_owned();
    listed
        .listed_but_not_served
        .push(NotServed { case, capability });
    assert_eq!(comparison(&both, &listed), ["b"]);
    assert_eq!(comparison(&listed, &both), ["b"]);
}

/// One writer of request lines that a client and the stub beside it share.
#[derive(Clone)]
struct Shared(Arc<std::sync::Mutex<Requests>>);

impl std::io::Write for Shared {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().expect("the writer").write(bytes)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.0.lock().expect("the writer").flush()
    }
}

/// `Beside` injects Find lines into the contract client's request stream using request ID `beside`. When
/// `request.limit <= 32`, `Beside` writes `copies` lines, waits for a message on `entered`, and returns
/// `Reply::Unavailable`; otherwise `Beside` writes one line and delegates the original request to
/// `self.client.find`. Dropping `Beside` signals the held provider through `dropped`.
struct Beside {
    client: Client,
    requests: Shared,
    copies: usize,
    entered: Arc<std::sync::Mutex<Receiver<()>>>,
    dropped: Sender<()>,
}

impl Drop for Beside {
    fn drop(&mut self) {
        let _ = self.dropped.send(());
    }
}

impl CaseClient for Beside {
    fn bind(&mut self, request: BindRequest, wait: Duration) -> BindReply {
        self.client.bind(request, wait)
    }

    fn find(&mut self, request: FindRequest) -> Reply<FindAnswer> {
        let request_id = "beside".to_owned();
        let line = portable_contract::Request::Find(FindRequest {
            request_id,
            ..request.clone()
        });
        let mut line = serde_json::to_vec(&line).expect("a request encodes");
        line.push(b'\n');
        let refused = request.limit > 32;
        for _ in 0..if refused { 1 } else { self.copies } {
            std::io::Write::write_all(&mut self.requests, &line).expect("the line is written");
        }
        if refused {
            return self.client.find(request);
        }
        let entered = self.entered.lock().expect("the receiver");
        entered
            .recv_timeout(Duration::from_secs(5))
            .expect("the provider enters the first Find");
        Reply::Unavailable
    }

    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer> {
        self.client.read(request)
    }
}

fn beside(
    copies: usize,
) -> (
    Counted,
    impl Fn(Answers, Requests) -> std::io::Result<Beside>,
) {
    let (dropped, drops) = std::sync::mpsc::channel();
    let (enters, entered) = std::sync::mpsc::channel();
    let entered = Arc::new(std::sync::Mutex::new(entered));
    let make = move |answers: Answers, requests: Requests| {
        let requests = Shared(Arc::new(std::sync::Mutex::new(requests)));
        let client = Client::new(answers, requests.clone())?;
        Ok(Beside {
            client,
            requests,
            copies,
            entered: Arc::clone(&entered),
            dropped: dropped.clone(),
        })
    };
    let held = Counted {
        held_until: Some(drops),
        entered: Some(enters),
        ..counted()
    };
    (held, make)
}

/// A line a client gave up on reaches no provider once the gateway is closed: the far end, held in the first of two
/// abandoned Finds until the client is dropped at the case's `close`, serves the second to nobody. An adapter that
/// lets a far end serve every line it reads until its input ends calls the provider with both Finds and fails the
/// test.
#[test]
fn a_line_the_client_gave_up_on_reaches_no_provider_behind_the_gateway_s_close() {
    let (held, make) = beside(2);
    let mut provider = ThroughClient::new(held, make);
    let steps = json!([find_unavailable(), {"close": {"gateway": "g"}}]);
    let report = run(&mut provider, &[case(steps)], HOST_REVISION);
    let inner = provider.into_inner();
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    assert_eq!(inner.calls, 2, "the Bind and the first Find");
}

/// A client that writes a line the contract refuses for a refused step is listed as off its route, where the case
/// alone passes on the client's own refusal. An adapter that checks a refused step for its refusal alone fails the
/// test.
#[test]
fn a_client_that_writes_a_line_for_a_refused_step_is_listed_off_its_route() {
    let (held, make) = beside(1);
    let mut provider = ThroughClient::new(held, make);
    let report = run(
        &mut provider,
        &[case(json!([find_unavailable(), find_refused()]))],
        HOST_REVISION,
    );
    let routes = provider.routes().clone();
    let inner = provider.into_inner();
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    assert_eq!(
        routes.left,
        [
            "step 3 of the run, a find of case 1: the client wrote a line for a request the contract refuses"
        ]
    );
    assert_eq!(inner.calls, 2, "the Bind and the first Find");
}

fn line_of(request: portable_contract::Request) -> Vec<u8> {
    let mut line = serde_json::to_vec(&request).expect("a request encodes");
    line.push(b'\n');
    line
}

/// What a [`Wire`] writes for a Find.
#[derive(Clone, Copy)]
enum Writes {
    Find,
    /// A line over the bound, and the Find behind it.
    LongThenFind,
    /// The request of this word under the Find's request id, and no Find.
    Instead(&'static str),
    /// A line whose one member is this word, around the members of the Find behind it, and that Find.
    WordThenFind(&'static str),
}

struct Wire {
    answers: Answers,
    requests: Requests,
    writes: Writes,
    answers_read: Arc<std::sync::Mutex<Vec<Value>>>,
}

impl Wire {
    fn exchange<T: portable_contract::Answer>(
        &mut self,
        request: portable_contract::Request,
        lines: usize,
    ) -> T {
        self.requests
            .write_all(&line_of(request))
            .expect("the line is written");
        let mut last = Vec::new();
        for _ in 0..lines {
            last.clear();
            self.answers
                .read_until(b'\n', &mut last)
                .expect("an answer line");
            let value = serde_json::from_slice(&last).expect("an answer line is JSON");
            self.answers_read.lock().expect("the answers").push(value);
        }
        portable_contract::decode_answer(&last).expect("the last answer decodes")
    }
}

impl CaseClient for Wire {
    fn bind(&mut self, request: BindRequest, _: Duration) -> BindReply {
        let request_id = "w".to_owned();
        let bind = BindRequest {
            request_id,
            ..request
        };
        BindReply::Answer(self.exchange(portable_contract::Request::Bind(bind), 1))
    }

    fn find(&mut self, request: FindRequest) -> Reply<FindAnswer> {
        let ahead = match self.writes {
            Writes::LongThenFind => Some("x".repeat(portable_contract::MAX_LINE_BYTES + 1)),
            Writes::WordThenFind(word) => {
                let request_id = word.to_owned();
                let named = FindRequest {
                    request_id,
                    ..request.clone()
                };
                Some(json!({ word: named }).to_string())
            }
            Writes::Find | Writes::Instead(_) => None,
        };
        if let Some(line) = &ahead {
            let written = writeln!(self.requests, "{line}");
            written.expect("the line ahead is written");
        }
        let request_id = "w".to_owned();
        if let Writes::Instead(word) = self.writes {
            let mut members = match word {
                "reach" => json!({"sources": [{"source": "team", "workspace": "w"}]}),
                "end" => json!({}),
                "write" => json!({"source": "memory", "write_id": "a-lamp", "deadline_ms": 9,
                    "retire": {"key": "k", "revision": 0}}),
                _ => json!({"deadline_ms": 9,
                    "offer": {"parts": [{"id": "a-kite", "by": "user", "text": "a paper kite"}]}}),
            };
            members["request_id"] = json!(request_id);
            members["handle"] = json!(request.handle);
            let other = serde_json::from_value(json!({ word: members })).expect("a request");
            return Reply::Answer(self.exchange(other, 1));
        }
        let find = FindRequest {
            request_id,
            ..request
        };
        let lines = if ahead.is_some() { 2 } else { 1 };
        Reply::Answer(self.exchange(portable_contract::Request::Find(find), lines))
    }

    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer> {
        let request_id = "w".to_owned();
        let read = ReadRequest {
            request_id,
            ..request
        };
        Reply::Answer(self.exchange(portable_contract::Request::Read(read), 1))
    }
}

fn through_wire(writes: Writes, steps: Value) -> (CaseResult, Routes, usize, Vec<Value>) {
    wired(counted(), writes, case(steps))
}

fn wired(counted: Counted, writes: Writes, case: Case) -> (CaseResult, Routes, usize, Vec<Value>) {
    let answers_read = Arc::new(std::sync::Mutex::new(Vec::new()));
    let read = Arc::clone(&answers_read);
    let make = move |answers, requests| {
        let answers_read = Arc::clone(&read);
        Ok(Wire {
            answers,
            requests,
            writes,
            answers_read,
        })
    };
    let mut provider = ThroughClient::new(counted, make);
    let report = run(&mut provider, &[case], HOST_REVISION);
    let routes = provider.routes().clone();
    let calls = provider.into_inner().calls;
    let answers_read = answers_read.lock().expect("the answers").clone();
    (report.cases[0].result.clone(), routes, calls, answers_read)
}

/// A client that writes a `reach`, an `end`, a `write` or a `capture` in place of a Find with candidates gets the refusal
/// that such a Find gets, under the id it wrote, and fails the step: the provider has seen no Find. The same step passes
/// where the client writes the Find, which reaches the provider. An adapter that paired the id of one of the four with
/// the step would pass both.
#[test]
fn another_request_in_place_of_a_find_with_candidates_fails_the_step() {
    let find = json!([{"find": {"gateway": "g", "query": "victor", "sources": ["memory"], "limit": 5,
        "deadline_ms": 1000, "candidates": [], "expect": {"refused": "malformed_request"}}}]);
    let refused = json!({"request_id": "w", "refusal": "malformed_request"});
    let (result, routes, calls, answers_read) = through_wire(Writes::Find, find.clone());
    assert_eq!((result, calls), (CaseResult::Pass, 2));
    assert_eq!((&answers_read[1], routes.left), (&refused, Vec::new()));
    for word in ["reach", "end", "write", "capture"] {
        let (result, _, calls, answers_read) = through_wire(Writes::Instead(word), find.clone());
        assert_eq!(answers_read[1], refused, "{word}");
        let reason = failed_at(&result, 3);
        assert!(reason.contains("request id"), "{word}: {reason}");
        assert_eq!(calls, 1, "the Bind alone behind a {word}");
    }
}

#[test]
fn the_far_end_answers_a_refused_line_as_a_provider_does() {
    let (result, routes, calls, answers_read) = through_wire(Writes::Find, json!([find_refused()]));
    assert_eq!(result, CaseResult::Pass);
    assert_eq!(
        answers_read[1],
        json!({"request_id": "w", "refusal": "malformed_request"})
    );
    assert_eq!(
        routes.left,
        [
            "step 2 of the run, a find of case 1: the client wrote a line for a request the contract refuses"
        ]
    );
    assert_eq!(calls, 1, "the Bind alone reaches the wrapped provider");
}

#[test]
fn the_far_end_refuses_a_line_over_the_bound_and_serves_the_next() {
    let (result, routes, calls, answers_read) =
        through_wire(Writes::LongThenFind, json!([find_victor()]));
    assert_eq!(result, CaseResult::Pass);
    assert_eq!(answers_read[1], json!({"refusal": "malformed_request"}));
    assert_eq!(answers_read.len(), 3);
    assert_eq!(
        routes.left,
        [
            "step 2 of the run, a find of case 1: the client wrote more than one line for one request"
        ]
    );
    assert_eq!(calls, 2, "the Bind and the Find");
}

/// The line stands behind a Bind that listed all five words, on a provider that lists the four: the far end refuses it
/// under its own id, no call reaches the provider for it, and the Find behind it finds what it finds without it.
#[test]
fn a_line_named_for_a_word_that_has_no_request_is_refused_and_reaches_no_provider() {
    let words = ["capture", "select", "summarize", "edit", "infer"];
    for &word in &words[1..] {
        let mut case = case(json!([find_victor()]));
        let Step::Bind(bind) = &mut case.steps[2] else {
            panic!("the case binds at its step 2");
        };
        bind.operations.extend(words.map(str::to_owned));
        let provider = Counted {
            inner: ScriptedProvider::optional_operations(),
            ..counted()
        };
        let (result, _, calls, answers_read) = wired(provider, Writes::WordThenFind(word), case);
        assert_eq!(result, CaseResult::Pass, "{word}");
        let listed = &answers_read[0]["capabilities"][0]["operations"];
        assert_eq!(
            *listed,
            json!(["find", "read", "capture", "select", "summarize", "edit"])
        );
        let refused = json!({"request_id": word, "refusal": "malformed_request"});
        assert_eq!(answers_read[1], refused);
        assert_eq!(calls, 2, "{word}: the Bind and the Find");
    }
}

fn bind_request(request_id: &str) -> BindRequest {
    BindRequest {
        request_id: request_id.to_owned(),
        versions: vec![1],
        workspace: "a".to_owned(),
        principal: "p".to_owned(),
        host_session: "s".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned()],
        directory: None,
        existing_project: false,
    }
}

fn bind_line(request_id: &str) -> Vec<u8> {
    line_of(portable_contract::Request::Bind(bind_request(request_id)))
}

#[test]
fn a_client_whose_making_fails_leaves_no_line_to_a_later_case() {
    let (opened, opens) = std::sync::mpsc::channel();
    let opens = std::sync::Mutex::new(Some(opens));
    let make = move |answers, mut requests: Requests| {
        let Some(opens) = opens.lock().expect("the opens").take() else {
            return Client::new(answers, requests);
        };
        thread::spawn(move || {
            for _ in 0..2 {
                opens.recv().expect("an open");
            }
            let _ = requests.write_all(&bind_line("stale"));
        });
        Err(std::io::Error::other("planted"))
    };
    let held = Counted {
        opened: Some(opened),
        ..counted()
    };
    let mut provider = ThroughClient::new(held, make);
    let report = run(
        &mut provider,
        &[case(json!([])), case(json!([]))],
        HOST_REVISION,
    );
    let inner = provider.into_inner();
    let reason = failed_at(&report.cases[0].result, 2);
    assert!(reason.contains("planted"), "{reason}");
    assert_eq!(report.cases[1].result, CaseResult::Pass);
    assert_eq!(inner.calls, 1, "the second case's Bind alone");
}

#[test]
fn a_line_written_outside_any_step_is_listed() {
    let make = |answers, mut requests: Requests| {
        requests.write_all(&bind_line("early"))?;
        Client::new(answers, requests)
    };
    let mut provider = ThroughClient::new(counted(), make);
    let _ = run(&mut provider, &[case(json!([]))], HOST_REVISION);
    let routes = provider.routes().clone();
    drop(provider.into_inner());
    assert_eq!(
        routes.left,
        [
            "step 1 of the run, a bind of case 1: the client wrote a line outside any step, ahead of this one"
        ]
    );
}

/// A line a client writes behind a step is listed when its gateway is closed, and so is a line it leaves with no
/// line feed, a short one, which a gateway serves when its input ends, and one over the bound: the function that
/// makes the client of the case's second gateway writes on the writer of the first, which handed the first
/// gateway's Bind on in two parts. Where a step of the first gateway follows, here one the client refuses itself
/// with no line, that step lists the unended line; where no close follows, the next case's open does, and where the
/// case is the run's last, the taking of the run's routes does. An adapter that looks for a line outside a step
/// only ahead of the next step or only at a close, one that looks at no client the run's last case left open, one
/// that counts a line at its line feed alone, one that keeps a line for unended once its line feed came, and one
/// that looks ahead of a step at the count of lines alone, each fails the test.
#[test]
fn a_line_written_behind_a_step_is_listed_at_the_gateway_s_next_step_or_close() {
    let at_close = "the client of gateway g in case 1: a line written outside any step";
    let ahead = "step 3 of the run, a find of case 1: the client wrote a line outside any step, ahead of this one";
    let close = json!({"close": {"gateway": "g"}});
    let mut unended = bind_line("late");
    unended.pop();
    let over = vec![b'x'; portable_contract::MAX_LINE_BYTES + 1];
    for (late, rest, later, listed) in [
        (bind_line("late"), vec![close.clone()], 1, at_close),
        (unended.clone(), vec![close.clone()], 1, at_close),
        (over, vec![close.clone()], 1, at_close),
        (unended.clone(), vec![find_refused(), close], 1, ahead),
        (unended.clone(), Vec::new(), 1, at_close),
        (unended, Vec::new(), 0, at_close),
    ] {
        let bytes = late.len();
        let first = std::sync::Mutex::new((0, None::<Shared>));
        let make = move |answers, requests: Requests| {
            let whole = usize::MAX;
            let requests: Requests = Box::new(Halves { requests, whole });
            let requests = Shared(Arc::new(std::sync::Mutex::new(requests)));
            let mut first = first.lock().expect("the first");
            first.0 += 1;
            match (first.0, first.1.take()) {
                (1, _) => first.1 = Some(requests.clone()),
                (_, Some(mut earlier)) => std::io::Write::write_all(&mut earlier, &late)?,
                _ => {}
            }
            Client::new(answers, requests)
        };
        let mut provider = ThroughClient::new(counted(), make);
        let bind = json!({"bind": {"gateway": "h", "workspace": "a", "principal": "p", "host_session": "s",
            "versions": [1], "sources": ["memory"], "operations": ["find"], "expect": {"bound": {}}}});
        let mut steps = vec![bind];
        steps.extend(rest);
        let cases = [case(Value::Array(steps)), case(json!([]))];
        let report = run(&mut provider, &cases[..=later], HOST_REVISION);
        let routes = provider.routes().clone();
        drop(provider.into_inner());
        assert!(report.passed, "{bytes} bytes: {report:?}");
        assert_eq!(
            routes.left,
            [listed],
            "a late write of {bytes} bytes with {later} cases behind"
        );
    }
}

/// A writer that hands each buffer on in two parts; behind its first `whole` buffers it hands on the first part
/// alone and fails.
struct Halves {
    requests: Requests,
    whole: usize,
}

impl std::io::Write for Halves {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        let (head, tail) = bytes.split_at(bytes.len() / 2);
        self.requests.write_all(head)?;
        self.whole = (self.whole.checked_sub(1)).ok_or_else(|| std::io::Error::other("planted"))?;
        self.requests.write_all(tail)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.requests.flush()
    }
}

/// A line the client hands to its writer in two parts is one line, and its step stays on its route up to the
/// gateway's close. A line whose second part the writer never took was begun inside its step, so the client's own
/// `unavailable` for that step stands and nothing is listed at the close. An adapter that counts the client's
/// writes for lines, and one that lists at the close every line left unended, each fails the test.
#[test]
fn a_line_the_client_writes_in_two_parts_is_one_line() {
    for (whole, find, unavailable) in [(usize::MAX, find_victor(), 0), (1, find_unavailable(), 1)] {
        let make = move |answers, requests| Client::new(answers, Halves { requests, whole });
        let mut provider = ThroughClient::new(counted(), make);
        let steps = json!([find, {"close": {"gateway": "g"}}]);
        let report = run(&mut provider, &[case(steps)], HOST_REVISION);
        let routes = provider.routes().clone();
        drop(provider.into_inner());
        assert_eq!(report.cases[0].result, CaseResult::Pass, "{whole}");
        assert_eq!(
            (routes.sent, routes.unavailable, routes.left),
            (2, unavailable, Vec::new()),
            "{whole} lines handed on whole"
        );
    }
}

/// The client is given the wrapped provider's wait for a Bind's answer, and the adapter reports that wait as its
/// own; a provider that states none has the 120 s of the ticket. An adapter that gives every client the default,
/// or reports it, fails the test.
#[test]
fn a_bind_waits_as_long_as_the_wrapped_provider_says() {
    assert_eq!(counted().bind_wait(), Duration::from_secs(120));
    let wait = Duration::from_secs(240);
    let (waits, waited) = std::sync::mpsc::channel();
    let slow = Counted {
        wait: Some(wait),
        ..counted()
    };
    let mut provider = ThroughClient::new(slow, stub(Act::Waits(waits)));
    assert_eq!(provider.bind_wait(), wait);
    assert!(run(&mut provider, &[case(json!([]))], HOST_REVISION).passed);
    drop(provider.into_inner());
    assert_eq!(waited.try_iter().collect::<Vec<_>>(), [wait]);
}

#[test]
fn dropping_the_adapter_drops_the_provider_on_the_dropping_thread() {
    let (sender, dropped) = std::sync::mpsc::channel();
    let held = Counted {
        _dropped: OnDrop(Some(sender)),
        ..counted()
    };
    let mut provider = ThroughClient::new(held, Client::new);
    assert!(
        run(
            &mut provider,
            &[case(json!([find_victor()]))],
            HOST_REVISION
        )
        .passed
    );
    drop(provider);
    assert_eq!(dropped.try_recv(), Ok(thread::current().id()));
}

#[test]
fn a_step_whose_request_id_alone_is_at_fault_goes_raw_and_reaches_no_client() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut provider = ThroughClient::new(counted(), tally(Arc::clone(&calls)));
    provider.open(None).expect("a store");
    for (request_id, limit) in [
        (String::new(), 5),
        ("i".repeat(129), 5),
        (String::new(), 33),
    ] {
        let answer = provider.find("g", &find_under(request_id, limit));
        let answer = answer.expect("the provider answers");
        assert_eq!(answer.request_id, None);
        assert!(matches!(answer.body, FindBody::Refused { .. }));
    }
    let routes = provider.routes().clone();
    let inner = provider.into_inner();
    assert_eq!((routes.sent, routes.refused, routes.raw), (0, 1, 2));
    assert_eq!(calls.load(Ordering::SeqCst), 1, "the client's calls");
    assert_eq!(inner.calls, 2, "the provider's calls");
}

/// A Find under `request_id` with `limit`, on no binding, as a step's request.
fn find_under(request_id: String, limit: u32) -> Sent<FindRequest> {
    let request = FindRequest {
        request_id,
        handle: NO_BINDING.to_owned(),
        query: "victor".to_owned(),
        sources: vec!["memory".to_owned()],
        limit,
        deadline_ms: 1000,
        candidates: None,
    };
    let extra = serde_json::Map::new();
    Sent { request, extra }
}

/// A close reaches the wrapped provider for a gateway that a raw Bind, Find or Read of the case reached, and stays
/// with the adapter for a gateway that only a raw step of the case before reached. An adapter that forgets a
/// gateway one of its raw steps reached, or keeps one from case to case, fails the test: the provider refuses a
/// close of a gateway no call reached, and holds each gateway a call reached until its close.
#[test]
fn a_close_reaches_the_provider_for_a_gateway_a_raw_step_of_its_case_reached() {
    let mut provider = ThroughClient::new(counted(), Client::new);
    let raw = find_under(String::new(), 5);
    provider.open(None).expect("a store");
    provider.find("k", &raw).expect("the provider answers");
    provider.open(None).expect("a store");
    let close = provider.close("k");
    close.expect("no call of this case reached the gateway");
    let extra = serde_json::Map::new();
    let request = bind_request("");
    let bind = provider.bind("b", &Sent { request, extra });
    bind.expect("the provider answers");
    provider.find("g", &raw).expect("the provider answers");
    let request = ReadRequest {
        request_id: String::new(),
        handle: NO_BINDING.to_owned(),
        source: "memory".to_owned(),
        key: "k".to_owned(),
        revision: 1,
        deadline_ms: 1000,
    };
    let extra = serde_json::Map::new();
    let read = provider.read("r", &Sent { request, extra });
    read.expect("the provider answers");
    for gateway in ["b", "g", "r"] {
        let close = provider.close(gateway);
        close.expect("a raw step reached the gateway");
    }
    assert_eq!(provider.routes().raw, 4, "each step went raw");
    let inner = provider.into_inner();
    assert_eq!(inner.reached, HashSet::new(), "gateways left open");
}

#[test]
fn the_next_open_retires_a_client_that_its_case_left_open() {
    let (held, make) = beside(2);
    let mut provider = ThroughClient::new(held, make);
    let cases = [case(json!([find_unavailable()])), case(json!([]))];
    let report = run(&mut provider, &cases, HOST_REVISION);
    let inner = provider.into_inner();
    assert!(report.passed, "{report:?}");
    assert_eq!(inner.calls, 3, "each case's Bind and the first Find");
}

/// The release set gives every case the result of the run at the interface behind far ends that send each answer
/// line under every variation, and the client leaves no route and answers no step itself: one that discards a
/// varied line where its case expects `unavailable` fails that count alone. A failure names each variation that
/// fails alone, beside the order of the keys, which such a run holds too. A Bind waits 5 s in place of 120 s, which a
/// client that discards every varied line spends once a case in each of the row's eleven runs.
#[test]
fn the_release_set_gives_the_same_results_behind_far_ends_that_vary_their_answer_lines() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let direct = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    assert!(direct.passed, "the run at the interface passes");
    let wait = Some(Duration::from_secs(5));
    let failed = |vary: &[Variation]| {
        let mut provider =
            ThroughClient::new(Counted { wait, ..counted() }, Client::new).varied(vary);
        let report = run(&mut provider, &cases, HOST_REVISION);
        let mut failed = comparison(&direct, &report);
        failed.extend(report.advice);
        failed.extend(provider.routes().left.clone());
        let own = provider.routes().unavailable;
        failed.extend((own > 0).then(|| format!("{own} steps the client answered itself")));
        failed
    };
    let varied = failed(Variation::ALL);
    let alone: Vec<_> = (Variation::ALL.iter().filter(|_| !varied.is_empty()))
        .map(|one| (one, failed(&[*one])))
        .filter(|(_, failed)| !failed.is_empty())
        .collect();
    let said = format!("fails under one variation alone: {alone:#?}; under all: {varied:#?}");
    assert!(varied.is_empty(), "{said}");
}

/// One wrong reading of the open answers or of the client rules, which a client written in another language from
/// the lines of release 1 alone could hold, in front of the contract crate's client.
#[derive(Debug, Clone, Copy)]
enum Planted {
    RefusesAMemberItDoesNotKnow,
    ComparesAnEscapedNameByItsBytes,
    TakesARefusalWithNoIdAsItsAnswer,
    EndsAtALineThatIsNoObject,
    TakesTheLastOfAMemberHeldTwice,
    ReadsALoneSurrogateAsText,
    ReadsAFractionOfZeroAsAnInteger,
    /// It ends at the number among a list's entries, which release 1 has a client drop.
    EndsAtANumberInAList,
    /// It ends at that number too, and at more results than the limit.
    EndsAtANumberInAListAndPastALimit,
    /// It ends at a line that no answer's decoding takes, which release 1 has a client discard.
    EndsAtAnUndecodableLine,
    /// It reads `memory` among the capabilities as another source.
    MisreadsACapability,
    /// It reads `1.0` as an integer, and ends at a handle of no byte.
    ReadsAFractionAndEndsAtAnEmptyHandle,
    /// It reads `1.0` as an integer, and ends at more results than the limit.
    ReadsAFractionAndEndsPastALimit,
}

impl Planted {
    /// `line` as this client's reader hands it to the contract crate's client, empty where the client ends at it.
    /// The first ends at a member that no answer of release 1 holds, as a reader with a closed schema. The second
    /// reads a string by the bytes between its quotes, so a name with an escape is another name. The third takes the
    /// refusal `unpaired` keeps, the last with no request id, as its pending request's: it goes on under each later id.
    /// The last three read a line as JavaScript's `JSON.parse` does, each in one of its readings alone.
    fn takes(self, line: &[u8], unpaired: &mut String) -> Vec<u8> {
        const DEFINED: &str = "request_id refusal versions version handle capabilities scope results sources \
            outcome revision key content provenance";
        let text = String::from_utf8_lossy(line);
        let object = serde_json::from_str::<HashMap<String, &RawValue>>(&text);
        let known = |name: &String| DEFINED.split(' ').any(|known| known == name);
        match (
            self,
            object.map(|members| (members.get("request_id").copied(), members)),
        ) {
            (Self::RefusesAMemberItDoesNotKnow, Ok((_, members))) if !members.keys().all(known) => {
                Vec::new()
            }
            (Self::ComparesAnEscapedNameByItsBytes, _) => {
                text.replace("\\u00", "\\\\u00").into_bytes()
            }
            (Self::TakesARefusalWithNoIdAsItsAnswer, Ok((Some(id), _))) => {
                let paired = unpaired.replacen('{', &format!("{{\"request_id\":{id},"), 1);
                (paired + &text).into_bytes()
            }
            (Self::TakesARefusalWithNoIdAsItsAnswer, Ok((None, members)))
                if members.contains_key("refusal") =>
            {
                *unpaired = text.into_owned();
                line.to_vec()
            }
            (Self::EndsAtALineThatIsNoObject, Err(_)) => Vec::new(),
            (Self::EndsAtANumberInAList, _) if text.contains(",7,") => Vec::new(),
            (Self::EndsAtANumberInAListAndPastALimit, _)
                if text.contains(",7,") || text.contains("one more than the limit") =>
            {
                Vec::new()
            }
            (Self::MisreadsACapability, _) if text.contains("\"capabilities\"") => {
                text.replace("\"memory\"", "\"memories\"").into_bytes()
            }
            (Self::EndsAtAnUndecodableLine, _)
                if decode_answer::<BindAnswer>(line).is_none()
                    && decode_answer::<FindAnswer>(line).is_none()
                    && decode_answer::<ReadAnswer>(line).is_none() =>
            {
                Vec::new()
            }
            (Self::TakesTheLastOfAMemberHeldTwice, _) => serde_json::from_str::<Value>(&text)
                .map_or_else(|_| line.to_vec(), |value| format!("{value}\n").into_bytes()),
            (Self::ReadsALoneSurrogateAsText, _) => text.replace("\\ud800", "\\ufffd").into_bytes(),
            (Self::ReadsAFractionAndEndsAtAnEmptyHandle, _) if text.contains(r#""handle":"""#) => {
                Vec::new()
            }
            (Self::ReadsAFractionAndEndsPastALimit, _)
                if text.contains("one more than the limit") =>
            {
                Vec::new()
            }
            (
                Self::ReadsAFractionOfZeroAsAnInteger
                | Self::ReadsAFractionAndEndsAtAnEmptyHandle
                | Self::ReadsAFractionAndEndsPastALimit,
                _,
            ) => text.replace(":1.0", ":1").into_bytes(),
            _ => line.to_vec(),
        }
    }
}

/// The report of `cases` through the client `planted` behind far ends that send each line under `vary`, with a Bind
/// wait of `wait` in place of the provider's where one is given.
fn planted_run(
    planted: Planted,
    vary: &[Variation],
    wait: Option<Duration>,
    cases: &[Case],
) -> Report {
    let make = move |answers: Answers, requests| {
        let (read, mut write) = std::io::pipe()?;
        thread::spawn(move || {
            let mut unpaired = String::new();
            for line in answers.split(b'\n').map_while(Result::ok) {
                let taken = planted.takes(&[line, b"\n".to_vec()].concat(), &mut unpaired);
                if taken.is_empty() || write.write_all(&taken).is_err() {
                    return;
                }
            }
        });
        Client::new(BufReader::new(read), requests)
    };
    let mut provider = ThroughClient::new(Counted { wait, ..counted() }, make).varied(vary);
    run(&mut provider, cases, HOST_REVISION)
}

/// The release set catches no planted client with the lines as a build of release 1 sends them, and each in every
/// case behind far ends that send every variation, which no late Bind makes. A varied run has a Bind wait of
/// 100 ms in place of the provider's 120 s: a client that discards each varied line waits it out at every Bind.
#[test]
fn the_release_set_catches_each_planted_reading_behind_the_varied_far_ends_alone() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let direct = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    assert!(direct.passed, "the run at the interface passes");
    for planted in [
        Planted::RefusesAMemberItDoesNotKnow,
        Planted::ComparesAnEscapedNameByItsBytes,
        Planted::TakesARefusalWithNoIdAsItsAnswer,
        Planted::EndsAtALineThatIsNoObject,
        Planted::TakesTheLastOfAMemberHeldTwice,
        Planted::ReadsALoneSurrogateAsText,
        Planted::ReadsAFractionOfZeroAsAnInteger,
    ] {
        let differ = |vary: &[Variation]| {
            let wait = (!vary.is_empty()).then_some(Duration::from_millis(100));
            comparison(&direct, &planted_run(planted, vary, wait, &cases)).len()
        };
        let (as_sent, varied) = (differ(&[]), differ(Variation::ALL));
        println!("{planted:?}: {as_sent} cases differ as sent, {varied} varied");
        assert_eq!(as_sent, 0, "{planted:?}: cases that differ as sent");
        assert_eq!(varied, cases.len(), "{planted:?}: cases that differ varied");
    }
}

/// `line` as release 1's crate reads it. The contract crate discards a value outside its bound and a capability of no
/// source name, and release 1's crate takes both, so a line that the contract crate discards is taken where it would
/// take the line with each value within its bound, and the answer is read by its type alone, which holds no bound.
fn read_by_release_1<T: Answer>(line: &[u8]) -> Option<T> {
    let text = String::from_utf8_lossy(line).replace("9007199254740992", "1");
    let within = |(at, part): (usize, &str)| match at % 2 {
        1 if part.is_empty() => "-".to_owned(),
        1 => part.chars().take(100).collect(),
        _ => part.to_owned(),
    };
    let parts: Vec<String> = text.split('"').enumerate().map(within).collect();
    let decoded = decode_answer(line).or_else(|| decode_answer(parts.join("\"").as_bytes()))?;
    // The type's own read takes no unknown member that holds what a JSON library refuses.
    let text = String::from_utf8_lossy(line).replace(r#""\ud800",1e400"#, "0");
    Some(serde_json::from_str(&text).unwrap_or(decoded))
}

/// A client that reads as release 1's crate does ([`read_by_release_1`]) and holds no answer to its request, as that
/// crate's client holds none: it takes the first line that it reads under its request's id. It refuses a request that the
/// contract refuses itself and writes no line for it.
struct OfRelease1 {
    answers: Answers,
    requests: Requests,
    sent: u64,
    /// What each request id begins with.
    id: &'static str,
    /// Whether it discards `content` at another revision than its Read asked: the half of the rule on a Read's
    /// answer that a client may keep without the half on `changed`.
    holds_content: bool,
    /// Whether it panics where it takes a line that the contract's decoder refuses.
    asserts: bool,
    /// Where it is, such a line makes the client panic at its end.
    at_its_end: Option<AtItsEnd>,
}

/// Panics in its drop once it holds `true`.
struct AtItsEnd(bool);

impl Drop for AtItsEnd {
    fn drop(&mut self) {
        assert!(!self.0 || thread::panicking(), "a value outside its bound");
    }
}

fn of_release_1(answers: Answers, requests: Requests) -> std::io::Result<OfRelease1> {
    Ok(OfRelease1 {
        answers,
        requests,
        sent: 0,
        id: "u",
        holds_content: false,
        asserts: false,
        at_its_end: None,
    })
}

impl OfRelease1 {
    fn next_id(&mut self) -> String {
        self.sent += 1;
        format!("{} {}", self.id, self.sent)
    }

    fn exchange<T: Answer>(&mut self, request: Request, id_of: fn(&T) -> &Option<String>) -> T {
        let id = Some(request.request_id().to_owned());
        let asked = match &request {
            Request::Read(read) if self.holds_content => Some(read.revision),
            _ => None,
        };
        let mut line = line_of(request);
        if decode_request(&line).is_err() {
            let refusal = json!({"request_id": id, "refusal": "malformed_request"});
            return serde_json::from_value(refusal).expect("a refusal");
        }
        (self.requests.write_all(&line)).expect("the line is written");
        loop {
            line.clear();
            let read = self.answers.read_until(b'\n', &mut line);
            assert!(read.is_ok_and(|read| read > 0), "an answer line");
            let elsewhere = asked.is_some_and(|asked| {
                let answer: Value = serde_json::from_slice(&line).unwrap_or_default();
                answer["outcome"] == "content" && answer["revision"] != asked
            });
            let answer = read_by_release_1(&line).filter(|answer| *id_of(answer) == id);
            if let Some(answer) = answer.filter(|_| !elsewhere) {
                let refused = decode_answer::<T>(&line).is_none();
                assert!(!(self.asserts && refused), "a value outside its bound");
                if let Some(end) = &mut self.at_its_end {
                    end.0 |= refused;
                }
                return answer;
            }
        }
    }
}

impl CaseClient for OfRelease1 {
    fn bind(&mut self, request: BindRequest, _: Duration) -> BindReply {
        let request_id = self.next_id();
        let bind = BindRequest {
            request_id,
            ..request
        };
        BindReply::Answer(self.exchange(Request::Bind(bind), |answer| &answer.request_id))
    }

    fn find(&mut self, request: FindRequest) -> Reply<FindAnswer> {
        let request_id = self.next_id();
        let find = FindRequest {
            request_id,
            ..request
        };
        Reply::Answer(self.exchange(Request::Find(find), |answer| &answer.request_id))
    }

    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer> {
        let request_id = self.next_id();
        let read = ReadRequest {
            request_id,
            ..request
        };
        Reply::Answer(self.exchange(Request::Read(read), |answer| &answer.request_id))
    }
}

/// A client that hands on a line that the far end wrote ahead of the true answer passes the release set as release 1
/// sends its lines, and fails every case of it under that variation alone, beside `Advised` where version 1 has no such
/// line, in a sentence that names the client and the member at fault: one of its Bind or its Find, or of its Find or its Read where a Bind has no such line. That
/// the planted readers pass as sent, the test above holds. Rejects an adapter that writes no such line, one that
/// leaves the failure to the suite's own words, and one that does not hold a client's `changed` against the pair that
/// its own Read asked: the last row's client discards `content` at another revision and hands on that `changed`.
#[test]
fn a_client_that_hands_on_a_line_written_ahead_fails_with_the_member_and_the_client_named() {
    use Variation::{Advised, Entries, OutOfBounds, Unfit, Unreadable};
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let unchecked = |vary: &[Variation], holds_content: bool| {
        let make = move |answers, requests| {
            Ok(OfRelease1 {
                holds_content,
                ..of_release_1(answers, requests)?
            })
        };
        let mut provider = ThroughClient::new(counted(), make).varied(vary);
        run(&mut provider, &cases, HOST_REVISION)
    };
    assert!(unchecked(&[], false).passed, "as sent");
    assert!(
        !unchecked(&[Entries, Advised], false).passed,
        "an entry with an ill-formed source"
    );
    let wait = Some(Duration::from_secs(5));
    let planted = |planted| planted_run(planted, &[Unreadable], wait, &cases);
    for (report, faults) in [
        (
            planted(Planted::TakesTheLastOfAMemberHeldTwice),
            ["handle, held twice", "results[0].key, held twice"],
        ),
        (
            planted(Planted::ReadsALoneSurrogateAsText),
            [
                "handle, with the escape of a lone surrogate",
                "results[0].key, with the escape of a lone surrogate",
            ],
        ),
        (
            planted(Planted::ReadsAFractionOfZeroAsAnInteger),
            [
                "version, written with a fraction",
                "results[0].revision, written `1.0`",
            ],
        ),
        (
            unchecked(&[OutOfBounds, Advised], false),
            ["handle, of no byte", "results[0].key, of no byte"],
        ),
        (
            unchecked(&[Unfit, Advised], false),
            [
                "results, one more than the limit",
                "revision, of `content` at another than the one asked",
            ],
        ),
        (
            unchecked(&[Unfit, Advised], true),
            [
                "results, one more than the limit",
                "key and revision, of `changed` to the pair that was asked",
            ],
        ),
    ] {
        let said = faults.map(|fault| {
            format!(
                "the provider failed: through the client: the client delivered an answer that the contract has it discard, for its {fault}"
            )
        });
        let mut named = [0; 2];
        for case in &report.cases {
            let CaseResult::Fail { reason, .. } = &case.result else {
                panic!("{} is no failure", case.name);
            };
            let at = said.iter().position(|said| said == reason);
            named[at.unwrap_or_else(|| panic!("{reason}"))] += 1;
        }
        assert!(!named.contains(&0), "{faults:?}: {named:?}");
    }
}

/// A client of release 1 passes every case of version 1 under each variation alone and under all at once, since release 1
/// fixed what version 1 asks, and the report's advice names the two later rules that it does not keep, each where its
/// variation is asked. Rejects a far end that holds it to a rule which came behind release 1: one that adds to a
/// Bind's lists a capability of no source name, and one that writes ahead of an answer a line with a value outside its
/// bound or one that does not fit its request. Rejects a run that asks for the advice in the cases' verdict or not at all.
#[test]
fn a_client_of_release_1_passes_every_case_of_version_1_under_every_variation() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let alone = Variation::ALL.iter().map(std::slice::from_ref);
    for vary in alone.chain([Variation::ALL]) {
        let mut provider = ThroughClient::new(counted(), of_release_1).varied(vary);
        let report = run(&mut provider, &cases, HOST_REVISION);
        let failed = |case: &&CaseReport| case.result != CaseResult::Pass;
        let failed: Vec<_> = report.cases.iter().filter(failed).collect();
        assert!(report.passed && failed.is_empty(), "{vary:?}: {failed:#?}");
        let advice = [
            (
                Variation::OutOfBounds,
                "OutOfBounds: results[0].key, of no byte",
            ),
            (Variation::Unfit, "Unfit: results, one more than the limit"),
        ];
        let asked = advice.into_iter().filter(|(rule, _)| vary.contains(rule));
        let asked: Vec<_> = asked.map(|(_, said)| said).collect();
        assert_eq!(report.advice, asked, "{vary:?}");
        assert_eq!(provider.routes().left, [""; 0], "{vary:?}");
    }
}

/// A client of version 1 that panics at a value outside its bound, where it takes it or in its own drop, passes version
/// 1's case, and the advice says that it panicked. Rejects a run that the advice ends with no report.
#[test]
fn a_client_that_panics_at_the_advice_keeps_its_report() {
    for asserts in [true, false] {
        let client = move |answers, requests| {
            Ok(OfRelease1 {
                asserts,
                at_its_end: (!asserts).then_some(AtItsEnd(false)),
                ..of_release_1(answers, requests)?
            })
        };
        let mut provider = ThroughClient::new(counted(), client).varied(Variation::ALL);
        let cases = [case(json!([find_victor()]))];
        let report = run(&mut provider, &cases, HOST_REVISION);
        let said = "OutOfBounds: the client panicked";
        assert!(report.passed, "{report:?}");
        assert_eq!(report.advice[0], said, "asserts: {asserts}");
        assert_eq!(report.advice[1], "Unfit: results, one more than the limit");
    }
}

/// What the advice says of a client that fails by no line it hands on. A failure is the rule's where the client passes the
/// case without the rule, or fails that by a line it hands on, which the rule's case does not hold. It is not settled where
/// the client fails that case otherwise, where that is not served, and where the provider asks it no such case. Rejects an
/// advice that takes each failure for the rule's, one that settles none of a client that reads JSON leniently, one that
/// asks the case without the rule for more or less than release 1's rules beside it, and one that leaves the failure's
/// words out.
#[test]
fn the_advice_settles_a_failure_by_the_case_without_the_rule() {
    let vary = [Variation::OutOfBounds, Variation::Unfit];
    let ended = "the provider failed: Bind through the client: the client's own outcome, no answer";
    let denied = "a source is reported denied exactly where the binding does not allow Find on it";
    let cases = [case(json!([find_victor()]))];
    for (planted, passed, advice) in [
        (
            Planted::EndsAtANumberInAList,
            true,
            vec![format!("OutOfBounds: not settled, {ended}")],
        ),
        (
            Planted::EndsAtANumberInAListAndPastALimit,
            true,
            vec![
                format!("OutOfBounds: not settled, {ended}"),
                format!("Unfit: {denied}"),
            ],
        ),
        (
            Planted::EndsAtAnUndecodableLine,
            true,
            vec![format!("OutOfBounds: not settled, {denied}")],
        ),
        (
            Planted::MisreadsACapability,
            false,
            vec![
                "OutOfBounds: not settled, the case was not served".to_owned(),
                "Unfit: not settled, the case was not served".to_owned(),
            ],
        ),
        (
            Planted::ReadsAFractionAndEndsAtAnEmptyHandle,
            true,
            vec![format!("OutOfBounds: {ended}")],
        ),
        (
            Planted::ReadsAFractionAndEndsPastALimit,
            true,
            vec![format!("Unfit: {denied}")],
        ),
    ] {
        let report = planted_run(planted, &vary, None, &cases);
        assert_eq!(
            (report.passed, report.advice),
            (passed, advice),
            "{planted:?}"
        );
    }

    let advises = |rule| {
        let none = |_, _| Err::<Client, _>(std::io::Error::other("no client"));
        let peer = ThroughClient::new(ScriptedProvider::new(), none);
        (rule == Variation::OutOfBounds).then(|| Box::new(peer) as Box<dyn Provider>)
    };
    let mut provider = Counted {
        advises: Some(advises),
        ..counted()
    };
    let report = run(&mut provider, &cases, HOST_REVISION);
    let said = "OutOfBounds: not settled, the provider failed: a client's start: no client";
    assert!(report.passed, "{report:?}");
    assert_eq!(report.advice, [said]);
}

/// No test of its own: the body of the program that the test below starts, a client between its standard input and the
/// gateway whose command stands behind `--`. It writes its answers to the file 3, since the test harness has the
/// standard output. With `OF_RELEASE_1` set the client is release 1's, and else the contract crate's.
#[cfg(target_os = "linux")]
#[test]
fn a_client_as_a_program() {
    let words: Vec<_> = (std::env::args_os().skip_while(|word| word != "--").skip(1)).collect();
    let [program, arguments @ ..] = &words[..] else {
        return;
    };
    let mut gateway = Command::new(program);
    gateway.args(arguments);
    gateway.stdin(Stdio::piped()).stdout(Stdio::piped());
    let mut gateway = gateway.spawn().expect("the gateway starts");
    let answers = Box::new(BufReader::new(gateway.stdout.take().expect("its output")));
    let requests = Box::new(gateway.stdin.take().expect("its input"));
    let mut client: Box<dyn CaseClient> = match std::env::var_os("OF_RELEASE_1") {
        Some(_) => Box::new(of_release_1(answers, requests).expect("the client starts")),
        None => Box::new(Client::new(answers, requests).expect("the client starts")),
    };
    let output = std::fs::File::options().write(true).open("/dev/fd/3");
    let mut output = output.expect("the output");
    for line in std::io::stdin().lines() {
        let line = line.expect("a line") + "\n";
        let request = decode_request(line.as_bytes()).expect("a request");
        let request_id = Some(request.request_id().to_owned());
        let answer = match request {
            Request::Bind(bind) => match client.bind(bind, Duration::from_secs(10)) {
                BindReply::Answer(it) => serde_json::to_value(BindAnswer { request_id, ..it }),
                outcome => panic!("{outcome:?}"),
            },
            Request::Find(find) => match client.find(find) {
                Reply::Answer(it) => serde_json::to_value(FindAnswer { request_id, ..it }),
                Reply::Unavailable => panic!("no answer to a Find"),
            },
            Request::Read(read) => match client.read(read) {
                Reply::Answer(it) => serde_json::to_value(ReadAnswer { request_id, ..it }),
                Reply::Unavailable => panic!("no answer to a Read"),
            },
            request => panic!("{request:?}"),
        };
        writeln!(output, "{}", answer.expect("JSON")).expect("the answer is written");
    }
    drop(client);
    assert!(gateway.wait().expect("the gateway ends").success());
}

/// The version that a gateway bound decides which rules its client is asked. Bound at version 1, also where the Bind
/// offers both, a client of release 1 passes under every variation, with both rules in the report's advice; bound at
/// version 2 it passes as sent and fails each of the two rules that came behind release 1, in a sentence that names it.
/// The contract crate's client passes each row with no advice. Rejects a far end that asks the two rules of no version,
/// of version 1 too, or by the versions that the Bind offers, and a run that advises a client which bound version 2.
#[cfg(target_os = "linux")]
#[test]
fn a_client_of_release_1_fails_the_two_later_rules_under_version_2_alone() {
    use Variation::{Entries, OutOfBounds, Unfit};
    const PROGRAM: &str = r#"exec "$0" --exact a_client_as_a_program -- "$@" 3>&1 > /dev/null"#;
    let (one, both): (fn() -> ScriptedProvider, fn() -> _) =
        (ScriptedProvider::new, ScriptedProvider::both_versions);
    let mut private = std::fs::DirBuilder::new();
    std::os::unix::fs::DirBuilderExt::mode(&mut private, 0o700);
    let name = format!("through-client-{}", std::process::id());
    let free = |at: u32| std::env::temp_dir().join(format!("{name}-{at}"));
    let dir = (0..1000).map(free).find(|dir| private.create(dir).is_ok());
    let dir = dir.expect("a scratch directory");
    for (provider, versions, vary, fault) in [
        (one, &[1, 2][..], Variation::ALL, None),
        (both, &[1], Variation::ALL, None),
        (both, &[2], &[], None),
        (both, &[2], &[Entries], Some("first at `capabilities[2]`")),
        (both, &[1, 2], &[OutOfBounds], Some("handle, of no byte")),
        (both, &[2], &[Unfit], Some("one more than the limit")),
    ] {
        for of_release_1 in [true, false] {
            let this = std::env::current_exe().expect("this test").into();
            let program = vec!["sh".into(), "-c".into(), PROGRAM.into(), this];
            let env = of_release_1.then(|| ("OF_RELEASE_1".into(), "1".into()));
            let env = env.into_iter().collect();
            let through = ThroughProgram::new(provider(), program, env, dir.clone());
            let cases = [case_at(versions, json!([find_victor()]))];
            let report = run(&mut through.varied(vary), &cases, HOST_REVISION);
            let result = &report.cases[0].result;
            let held = match (fault.filter(|_| of_release_1), result) {
                (None, result) => *result == CaseResult::Pass,
                (Some(fault), CaseResult::Fail { reason, .. }) => {
                    reason.starts_with("the program failed: the ") && reason.ends_with(fault)
                }
                _ => false,
            };
            assert!(held, "{versions:?} {vary:?} {of_release_1}: {result:?}");
            let advised = of_release_1 && vary == Variation::ALL;
            let advice = &report.advice;
            assert_eq!(advice.len(), 2 * usize::from(advised), "{advice:?}");
        }
    }
    std::fs::remove_dir(&dir).expect("the scratch directory is empty and goes");
}

/// The contract crate's client behind a wrong reading of the rule on held content: it keeps the `content` of a Read
/// while its latest Find names that source, key and revision, and answers a later Read of the pair from what it
/// keeps. It sends that Read all the same, so the answer pairs with a line of its own.
struct AnswersFromHeld {
    client: Client,
    /// The source, key and revision of each result of the latest Find, with what the client keeps for it.
    named: HashMap<(String, String, u64), Option<ReadBody>>,
}

impl CaseClient for AnswersFromHeld {
    fn bind(&mut self, request: BindRequest, wait: Duration) -> BindReply {
        self.named.clear();
        self.client.bind(request, wait)
    }

    fn find(&mut self, request: FindRequest) -> Reply<FindAnswer> {
        let reply = self.client.find(request);
        let mut earlier = std::mem::take(&mut self.named);
        if let Reply::Answer(FindAnswer {
            body: FindBody::Found { results, .. },
            ..
        }) = &reply
        {
            for result in results {
                let pair = (result.source.clone(), result.key.clone(), result.revision);
                let kept = earlier.remove(&pair).flatten();
                self.named.insert(pair, kept);
            }
        }
        reply
    }

    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer> {
        let pair = (
            request.source.clone(),
            request.key.clone(),
            request.revision,
        );
        let mut reply = self.client.read(request);
        if let (Some(kept), Reply::Answer(answer)) = (self.named.get_mut(&pair), &mut reply) {
            match kept {
                Some(body) => answer.body = body.clone(),
                None if matches!(answer.body, ReadBody::Answered(ReadOutcome::Content { .. })) => {
                    *kept = Some(answer.body.clone());
                }
                None => {}
            }
        }
        reply
    }
}

/// A Read of a pair that a Find named and an earlier Read answered answers `changed` behind a correction through the
/// contract crate's client. A client that answers that Read from content it holds fails the case at the Read.
#[test]
fn a_client_that_answers_a_read_from_what_it_holds_fails_the_case_behind_a_correction() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/held");
    let cases = load_cases(&dir).expect("the case loads");
    let mut provider = ThroughClient::new(ScriptedProvider::new(), Client::new);
    let report = run(&mut provider, &cases, HOST_REVISION);
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    let answers_from_held = |answers: Answers, requests: Requests| {
        Ok(AnswersFromHeld {
            client: Client::new(answers, requests)?,
            named: HashMap::new(),
        })
    };
    let mut provider = ThroughClient::new(ScriptedProvider::new(), answers_from_held);
    let report = run(&mut provider, &cases, HOST_REVISION);
    let reason = failed_at(&report.cases[0].result, 7);
    assert_eq!(reason, "the content's revision is not the memory's latest");
}

/// The true answers hold the text that lines ahead of them name their faults by, in a principal, a summary and a
/// rationale and, for the second client, in the request ids of its own, and the Find asks a source by the name that
/// stands for one not asked. Rejects a form that takes such an answer for a line ahead, and one that writes a line
/// which fits this Find. A planted reader that hands on a line
/// whose text the true answer holds too fails in the suite's own words.
#[test]
fn an_answer_that_holds_the_text_of_a_line_ahead_passes_through_the_contract_s_client() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/cases/ahead");
    let cases = load_cases(&dir).expect("the case loads");
    let mut provider = ThroughClient::new(ScriptedProvider::new(), Client::new);
    provider = provider.varied(&[Variation::ALL, &[Variation::Advised]].concat());
    let report = run(&mut provider, &cases, HOST_REVISION);
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    let vary = [Variation::Unreadable];
    let named = |answers, requests| {
        Ok(OfRelease1 {
            id: "varied key, held twice",
            ..of_release_1(answers, requests)?
        })
    };
    let mut provider = ThroughClient::new(ScriptedProvider::new(), named).varied(&vary);
    let report = run(&mut provider, &cases, HOST_REVISION);
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    let planted = Planted::TakesTheLastOfAMemberHeldTwice;
    let report = planted_run(planted, &vary, Some(Duration::from_secs(5)), &cases);
    let reason = failed_at(&report.cases[0].result, 2);
    assert_eq!(reason, "the binding's scope is not the one Bind named");
}
