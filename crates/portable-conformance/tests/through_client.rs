//! The release set through the contract crate's client in front of the scripted provider, beside the run at the
//! interface, and the adapter's routes on stub clients, each test failing on the wrong adapter it names.

use std::time::Duration;

use portable_conformance::{
    Answers, Case, CaseClient, CaseResult, Opened, Provider, ProviderError, Requests, Route,
    ScriptedProvider, Sent, Statement, StoreState, Stored, ThroughClient, comparison, fixtures_dir,
    load_cases, run,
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
#[test]
fn the_release_set_gives_the_same_results_through_the_contract_s_client_on_the_scripted_provider() {
    let cases = load_cases(&fixtures_dir()).expect("the case files load");
    let direct = run(&mut ScriptedProvider::new(), &cases, HOST_REVISION);
    assert!(direct.passed, "the run at the interface passes");
    let mut provider: ThroughClient<ScriptedProvider> =
        ThroughClient::new(ScriptedProvider::new(), Client::new);
    let through = run(&mut provider, &cases, HOST_REVISION);
    let routes = provider.routes().clone();
    drop(provider.into_inner());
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
}

/// The scripted provider with a count of the Bind, Find and Read calls that reach it.
struct Counted {
    inner: ScriptedProvider,
    calls: usize,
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

/// A Find and a Read with a value out of its range get the client's own refusal under the case's id, are recorded
/// `refused` and reach no wrapped provider. An adapter that passes such a step on to the provider, or records it
/// `sent`, fails the test.
#[test]
fn a_find_and_a_read_out_of_range_are_refused_by_the_client_itself_and_reach_no_provider() {
    let case = case(json!([
        {"find": {"gateway": "g", "query": "victor", "sources": ["memory"], "limit": 33, "deadline_ms": 1000,
            "expect": {"refused": "malformed_request"}}},
        {"read": {"gateway": "g", "source": "memory", "key": {"latest": "kept"}, "deadline_ms": 5001,
            "expect": {"refused": "malformed_request"}}},
    ]));
    let mut provider = ThroughClient::new(counted(), Client::new);
    let report = run(&mut provider, &[case], HOST_REVISION);
    let routes = provider.routes().clone();
    let inner = provider.into_inner();
    assert_eq!(report.cases[0].result, CaseResult::Pass);
    let taken: Vec<Route> = routes.steps.iter().map(|step| step.route).collect();
    assert_eq!(taken, [Route::Sent, Route::Refused, Route::Refused]);
    assert_eq!((routes.sent, routes.refused, routes.raw), (1, 2, 0));
    assert_eq!(
        inner.calls, 1,
        "the Bind alone reaches the wrapped provider"
    );
    assert_eq!(routes.left, Vec::<String>::new());
}

/// What a stub client does in front of the contract crate's client.
#[derive(Clone)]
enum Act {
    /// Delivers each Find's answer under another request id than its line's.
    OtherId,
    /// Returns this outcome of its own to each Bind and writes no line.
    Own(BindReply),
    /// Answers each Find itself and writes no line.
    Silent,
}

struct Stub {
    client: Client,
    act: Act,
}

impl CaseClient for Stub {
    fn bind(&mut self, request: BindRequest, wait: Duration) -> BindReply {
        match &self.act {
            Act::Own(reply) => reply.clone(),
            _ => self.client.bind(request, wait),
        }
    }

    fn find(&mut self, request: FindRequest) -> Reply<FindAnswer> {
        match self.act {
            Act::OtherId => match self.client.find(request) {
                Reply::Answer(answer) => Reply::Answer(FindAnswer {
                    request_id: Some("another".to_owned()),
                    ..answer
                }),
                Reply::Unavailable => Reply::Unavailable,
            },
            Act::Silent => Reply::Answer(FindAnswer {
                request_id: None,
                body: FindBody::Found {
                    results: Vec::new(),
                    sources: Vec::new(),
                },
            }),
            Act::Own(_) => self.client.find(request),
        }
    }

    fn read(&mut self, request: ReadRequest) -> Reply<ReadAnswer> {
        self.client.read(request)
    }
}

fn through_stub(act: Act, steps: Value) -> (CaseResult, Vec<String>) {
    let make = move |answers: Answers, requests: Requests| {
        let client = Client::new(answers, requests)?;
        let act = act.clone();
        Ok(Stub { client, act })
    };
    let mut provider = ThroughClient::new(ScriptedProvider::new(), make);
    let report = run(&mut provider, &[case(steps)], HOST_REVISION);
    let left = provider.routes().left.clone();
    drop(provider.into_inner());
    (report.cases[0].result.clone(), left)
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

/// An answer the client delivers under another id than its line's keeps that id, so the suite fails the case at
/// the step. An adapter that gives every answer the case's id fails the test.
#[test]
fn an_answer_under_another_id_than_its_line_s_keeps_it_and_fails_the_case() {
    let (result, left) = through_stub(Act::OtherId, json!([find_victor()]));
    let reason = failed_at(&result, 3);
    assert!(
        reason.contains("request id is Some(\"another\")"),
        "{reason}"
    );
    assert_eq!(left, Vec::<String>::new());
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
        let (result, left) = through_stub(Act::Own(reply), json!([]));
        let reason = failed_at(&result, 2);
        assert!(
            reason.contains(&format!("the client's own outcome, {word}")),
            "{reason}"
        );
        assert_eq!(
            left,
            Vec::<String>::new(),
            "an outcome of the client's own needs no line"
        );
    }
}

/// A client that writes no line for a sent step is listed as off its route. An adapter that counts the step `sent`
/// and lists nothing fails the test.
#[test]
fn a_client_that_writes_no_line_for_a_sent_step_is_listed_off_its_route() {
    let (_, left) = through_stub(Act::Silent, json!([find_victor()]));
    assert_eq!(
        left,
        [
            "step 2 of the run, a find of case 1: the client wrote no line for a request the contract accepts"
        ]
    );
}
