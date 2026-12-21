//! The release set through the contract crate's client in front of the scripted provider, beside the run at the
//! interface, and the adapter's routes on stub clients, each test failing on the wrong adapter it names.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use portable_conformance::{
    Answers, Case, CaseClient, CaseReport, CaseResult, Opened, Provider, ProviderError, Report,
    Requests, Route, Routes, ScriptedProvider, Sent, Statement, StoreState, Stored, ThroughClient,
    comparison, fixtures_dir, load_cases, run,
};
use portable_contract::{
    BindAnswer, BindReply, BindRequest, Client, FindAnswer, FindBody, FindRequest, ReadAnswer,
    ReadRequest, Reply,
};
use serde_json::{Value, json};

const HOST_REVISION: &str = "through-client";

/// The release set gives every case the result of the run at the interface, no step leaves its route, and the
/// counts by route are those worked by hand from the case files: 289 Bind, Find and Read steps (61, 146 and 82), of
/// which the 14 with a member the contract does not define are raw and the other 275 are sent, each as one line of
/// the client; no case holds a value out of its range, and no step is answered by the client's own `unavailable`.
/// The client counts its own calls, 275, and the provider behind it is called 289 times, once for each step: an
/// adapter that gave a raw step to the client as well, or a sent one to the provider beside its line, fails it.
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
    assert_eq!((of("bind"), of("find"), of("read")), (61, 146, 82));
    assert_eq!(
        (routes.sent, routes.refused, routes.raw, routes.unavailable),
        (275, 0, 14, 0)
    );
    assert_eq!(calls.load(Ordering::SeqCst), 275, "the client's calls");
    assert_eq!(inner.calls, 289, "the provider's Bind, Find and Read calls");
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

/// The scripted provider with a count of the Bind, Find and Read calls that reach it, a Find that fails where
/// `fails` is set, one that panics where `panics` is set, and one that waits, at most five seconds, for a message
/// on `held_until` where it is set.
struct Counted {
    inner: ScriptedProvider,
    calls: usize,
    fails: bool,
    panics: bool,
    held_until: Option<std::sync::mpsc::Receiver<()>>,
}

impl Provider for Counted {
    fn build_identity(&self) -> String {
        self.inner.build_identity()
    }

    fn open(&mut self, scan_bound: Option<u32>) -> Result<Opened, ProviderError> {
        self.inner.open(scan_bound)
    }

    fn seed(&mut self, statement: &Statement) -> Result<Option<Stored>, ProviderError> {
        self.inner.seed(statement)
    }

    fn set_store(&mut self, state: &StoreState) -> Result<(), ProviderError> {
        self.inner.set_store(state)
    }

    fn bind(
        &mut self,
        gateway: &str,
        request: &Sent<BindRequest>,
    ) -> Result<BindAnswer, ProviderError> {
        self.calls += 1;
        self.inner.bind(gateway, request)
    }

    fn find(
        &mut self,
        gateway: &str,
        request: &Sent<FindRequest>,
    ) -> Result<FindAnswer, ProviderError> {
        self.calls += 1;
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
        self.calls += 1;
        self.inner.read(gateway, request)
    }

    fn close(&mut self, gateway: &str) -> Result<(), ProviderError> {
        self.inner.close(gateway)
    }
}

fn counted() -> Counted {
    Counted {
        inner: ScriptedProvider::new(),
        calls: 0,
        fails: false,
        held_until: None,
        panics: false,
    }
}

/// A case of one workspace `a` with one memory `kept`, which a gateway `g` binds for Find and Read at its step 2,
/// with `steps` behind.
fn case(steps: Value) -> Case {
    let mut all = vec![
        json!({"workspace": {"name": "a"}}),
        json!({"put": {"memory": "kept", "workspace": "a", "category": "DECISION", "summary": "victor",
            "rationale": "a memory the requests aim at", "writer": "assistant", "lineage": "kept"}}),
        json!({"bind": {"gateway": "g", "workspace": "a", "principal": "p", "host_session": "s",
            "versions": [1], "sources": ["memory"], "operations": ["find", "read"], "expect": {"bound": {}}}}),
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

/// A Find and a Read with a value out of its range get the client's own refusal under the case's id, are recorded
/// `refused` and reach no wrapped provider. An adapter that passes such a step on to the provider, records it
/// `sent`, or answers the refusal itself without calling the client, fails the test.
#[test]
fn a_find_and_a_read_out_of_range_are_refused_by_the_client_itself_and_reach_no_provider() {
    let case = case(json!([
        {"find": {"gateway": "g", "query": "victor", "sources": ["memory"], "limit": 33, "deadline_ms": 1000,
            "expect": {"refused": "malformed_request"}}},
        {"read": {"gateway": "g", "source": "memory", "key": {"latest": "kept"}, "deadline_ms": 5001,
            "expect": {"refused": "malformed_request"}}},
    ]));
    let calls = Arc::new(AtomicUsize::new(0));
    let mut provider = ThroughClient::new(counted(), tally(Arc::clone(&calls)));
    let report = run(&mut provider, &[case], HOST_REVISION);
    let routes = provider.routes().clone();
    let inner = provider.into_inner();
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    let taken: Vec<Route> = routes.steps.iter().map(|step| step.route).collect();
    assert_eq!(taken, [Route::Sent, Route::Refused, Route::Refused]);
    assert_eq!((routes.sent, routes.refused, routes.raw), (1, 2, 0));
    assert_eq!(
        calls.load(Ordering::SeqCst),
        3,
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

/// What a stub client does in front of the contract crate's client.
#[derive(Clone)]
enum Act {
    /// Delivers each Find's answer under another request id than its line's.
    OtherId,
    /// Delivers each Find's answer under the request id it was given.
    Stamp,
    /// Returns this outcome of its own to each Bind and writes no line.
    Own(BindReply),
    /// Answers each Find itself and writes no line.
    Silent,
    /// Sends its first Find, and answers each later one with that Find's answer and no line.
    Replay,
    /// Writes each Find twice and delivers the second answer.
    Twice,
    /// Answers each Find and each Read with its own `unavailable` and writes no line.
    Unavailable,
}

struct Stub {
    client: Client,
    act: Act,
    first: Option<FindAnswer>,
}

impl CaseClient for Stub {
    fn bind(&mut self, request: BindRequest, wait: Duration) -> BindReply {
        match &self.act {
            Act::Own(reply) => reply.clone(),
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
            Act::Stamp => relabel(self.client.find(request), &given),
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
            Act::Twice => {
                let _ = self.client.find(request.clone());
                self.client.find(request)
            }
            Act::Unavailable => Reply::Unavailable,
            Act::Own(_) => self.client.find(request),
        }
    }

    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer> {
        match self.act {
            Act::Unavailable => Reply::Unavailable,
            _ => self.client.read(request),
        }
    }
}

fn through_stub(act: Act, steps: Value) -> (CaseResult, Routes) {
    let make = move |answers: Answers, requests: Requests| {
        let client = Client::new(answers, requests)?;
        let act = act.clone();
        Ok(Stub {
            client,
            act,
            first: None,
        })
    };
    let mut provider = ThroughClient::new(ScriptedProvider::new(), make);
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

/// A client that labels an answer with the request id it was given gets no pass from the suite's echo check. An
/// adapter that hands the client the case's own request id fails the test.
#[test]
fn an_answer_under_the_id_the_client_was_given_fails_the_case() {
    let (result, _) = through_stub(Act::Stamp, json!([find_victor()]));
    let reason = failed_at(&result, 3);
    assert!(reason.contains("request id is Some(\"\")"), "{reason}");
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
    let (_, routes) = through_stub(Act::Silent, json!([find_victor()]));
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

/// The client's own `unavailable` to a Find and a Read becomes the answer a provider gives under the case's id,
/// every source the Find asked `unavailable`, and is counted. An adapter that builds the answer under no id, with
/// no source, or counts nothing, fails the test.
#[test]
fn the_client_s_own_unavailable_becomes_a_provider_s_answer_and_is_counted() {
    let read = json!({"read": {"gateway": "g", "source": "memory", "key": {"latest": "kept"}, "deadline_ms": 1000,
        "expect": {"outcome": "unavailable"}}});
    let (result, routes) = through_stub(Act::Unavailable, json!([find_unavailable(), read]));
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
        build: "b".to_owned(),
        host_revision: HOST_REVISION.to_owned(),
        cases,
        not_served: Vec::new(),
        listed_but_not_served: Vec::new(),
        passed: true,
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

/// The contract crate's client beside a stub that writes each Find's line itself through the same writer, under a
/// request id of its own: where `abandons` is set, twice, answered at once with the stub's own `unavailable`, so the
/// client gives both lines up; else once, followed by a Find of the client's at a limit in range, whose answer
/// shows that the far end has read the stub's line, and then the client's own call. Its drop is sent on `dropped`.
struct Beside {
    client: Client,
    requests: Shared,
    abandons: bool,
    dropped: std::sync::mpsc::Sender<()>,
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
        for _ in 0..if self.abandons { 2 } else { 1 } {
            std::io::Write::write_all(&mut self.requests, &line).expect("the line is written");
        }
        if self.abandons {
            Reply::Unavailable
        } else {
            let _ = self.client.find(FindRequest {
                limit: 5,
                ..request.clone()
            });
            self.client.find(request)
        }
    }

    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer> {
        self.client.read(request)
    }
}

/// The function that makes a [`Beside`] over each gateway's pipes, and the receiver of their drops.
fn beside(
    abandons: bool,
) -> (
    impl Fn(Answers, Requests) -> std::io::Result<Beside>,
    std::sync::mpsc::Receiver<()>,
) {
    let (dropped, drops) = std::sync::mpsc::channel();
    let make = move |answers: Answers, requests: Requests| {
        let requests = Shared(Arc::new(std::sync::Mutex::new(requests)));
        let client = Client::new(answers, requests.clone())?;
        let dropped = dropped.clone();
        Ok(Beside {
            client,
            requests,
            abandons,
            dropped,
        })
    };
    (make, drops)
}

/// A line a client gave up on reaches no provider once the gateway is closed: the far end, held in the first of two
/// abandoned Finds until the client is dropped at the case's `close`, serves the second to nobody. An adapter that
/// lets a far end serve every line it reads until its input ends calls the provider with both Finds and fails the
/// test.
#[test]
fn a_line_the_client_gave_up_on_reaches_no_provider_behind_the_gateway_s_close() {
    let (make, drops) = beside(true);
    let held = Counted {
        held_until: Some(drops),
        ..counted()
    };
    let mut provider = ThroughClient::new(held, make);
    let steps = json!([find_unavailable(), {"close": {"gateway": "g"}}]);
    let report = run(&mut provider, &[case(steps)], HOST_REVISION);
    let inner = provider.into_inner();
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    assert!(
        inner.calls <= 2,
        "the Bind and at most the first Find: {}",
        inner.calls
    );
}

/// A client that writes a line the contract refuses for a refused step is listed as off its route, where the case
/// alone passes on the client's own refusal. An adapter that checks a refused step for its refusal alone fails the
/// test.
#[test]
fn a_client_that_writes_a_line_for_a_refused_step_is_listed_off_its_route() {
    let (make, _drops) = beside(false);
    let mut provider = ThroughClient::new(ScriptedProvider::new(), make);
    let find = json!({"find": {"gateway": "g", "query": "victor", "sources": ["memory"], "limit": 33,
        "deadline_ms": 1000, "expect": {"refused": "malformed_request"}}});
    let report = run(&mut provider, &[case(json!([find]))], HOST_REVISION);
    let routes = provider.routes().clone();
    drop(provider.into_inner());
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    assert_eq!(
        routes.left,
        ["step 2 of the run, a find of case 1: the client wrote a line the contract refuses"]
    );
}
