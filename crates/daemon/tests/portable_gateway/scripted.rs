//! Find and Read against a scripted double of the gateway's seam to the daemon, with a clock of the test's own: the
//! gaps a fault or a slow call makes, `unavailable`, `denied` with no daemon call, and what the answer holds.
//!
//! The double implements the seam's three methods, a route's open, a read and a chain lookup, and nothing else;
//! Find and Read are generic over the seam, so they cannot reach the daemon by another method. Each call must be
//! the next one the test scripted, so a serving path that sends a call the script does not order, a second chain
//! lookup or a read after the scan should stop among them, fails its test. Pages and chains are written in the
//! daemon's wire shape, with members the gateway does not use, so the double exercises its decoding too.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use portable_contract::{
    BindRequest, Candidate, FindAnswer, FindRequest, MAX_LINEAGE_BYTES, MAX_REVISION,
    MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES, REJECTED_APPROACH, ReadAnswer, ReadRequest,
    Request,
};
use portable_gateway::{
    CallFailed, Daemon, Gateway, GatewayConfig, Received, Rows, Served, Unreachable, serve,
};
use serde_json::{Value, json};

use super::{bind_request, handle_of};

/// The wall time every Find of these tests is received at.
const NOW_MS: u64 = 1_000_000;

/// A clock that stands still until a call of the double moves it, or that moves by `tick_ns` at each reading,
/// as work that reads the clock between its steps takes time.
#[derive(Clone)]
struct Clock {
    start: Instant,
    elapsed_ns: Arc<AtomicU64>,
    tick_ns: Arc<AtomicU64>,
}

impl Clock {
    fn now(&self) -> Instant {
        let tick = self.tick_ns.load(Ordering::SeqCst);
        self.start + Duration::from_nanos(self.elapsed_ns.fetch_add(tick, Ordering::SeqCst))
    }

    fn pass(&self, time: Duration) {
        let ns = u64::try_from(time.as_nanos()).unwrap();
        self.elapsed_ns.fetch_add(ns, Ordering::SeqCst);
    }
}

/// A call the double received.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Call {
    Open,
    /// A page's snapshot and cursor, `None` for the first page, and the call's time limit.
    Read(Option<(u64, u64, String)>, Duration),
    Chain(Vec<String>, Duration),
    /// The read by id of the results' rows, at the tip or at a snapshot.
    Heads(Vec<String>, Option<u64>, Duration),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Read,
    Chain,
    Heads,
}

/// One scripted answer: the call it answers, the time it takes, and its body, or `None` for a call the daemon
/// answers with an error while the connection stands. A call that takes its whole limit or more gets no answer
/// when its limit ends, as the internal client's does, and so does every call of a step that `lost` holds.
struct Step {
    kind: Kind,
    took: Duration,
    body: Option<Value>,
    lost: bool,
    asks: Option<Vec<String>>,
}

/// A call of `kind` on a connection that ends: it gets no answer, with time left.
fn lost(kind: Kind) -> Step {
    Step {
        kind,
        took: Duration::ZERO,
        body: None,
        lost: true,
        asks: None,
    }
}

fn read(took_ms: u64, body: Option<Value>) -> Step {
    Step {
        kind: Kind::Read,
        took: Duration::from_millis(took_ms),
        body,
        lost: false,
        asks: None,
    }
}

const UNKEYED: [&str; 6] = [
    "absent",
    "unresolved",
    "no-key",
    "long-key",
    "dead",
    "moved",
];

fn heads(took_ms: u64, ids: &[&str]) -> Step {
    let asks: Vec<&str> = ids
        .iter()
        .copied()
        .filter(|id| !UNKEYED.contains(id))
        .collect();
    let rows = asks
        .iter()
        .filter(|id| **id != "hidden")
        .map(|id| memory(50, id, "the head"))
        .collect();
    Step {
        kind: Kind::Heads,
        took: Duration::from_millis(took_ms),
        body: page(rows, false),
        lost: false,
        asks: Some(head_ids(&asks)),
    }
}

/// A read of heads that serves the heads of `ids` and is `truncated` as given.
fn heads_page(ids: &[&str], truncated: bool) -> Step {
    let mut step = heads(0, ids);
    step.body.as_mut().unwrap()["truncated"] = json!(truncated);
    step.asks = None;
    step
}

/// `step` answered whole, but only once its time limit has passed.
fn late(step: Step) -> Step {
    Step {
        took: Duration::MAX,
        ..step
    }
}

/// A read of heads that fails.
fn heads_failed() -> Step {
    Step {
        body: None,
        ..heads_page(&[], false)
    }
}

/// The ids `kernel.chain` names as the heads of `ids`.
fn head_ids(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| (*id).to_owned()).collect()
}

fn chain(took_ms: u64, body: Option<Value>) -> Step {
    Step {
        kind: Kind::Chain,
        took: Duration::from_millis(took_ms),
        body,
        lost: false,
        asks: None,
    }
}

fn lookup(took_ms: u64, ids: &[&str]) -> Step {
    Step {
        asks: Some(head_ids(ids)),
        ..chain(took_ms, chains(ids))
    }
}

#[derive(Default)]
struct Script {
    steps: VecDeque<Step>,
    calls: Vec<Call>,
}

#[derive(Clone)]
struct Scripted {
    script: Arc<Mutex<Script>>,
    clock: Clock,
    reserve_on_open: Arc<Mutex<Option<std::path::PathBuf>>>,
}

impl Scripted {
    /// Takes the next step, which must answer a call of `kind`, and lets its time pass.
    fn answer(&self, call: Call, kind: Kind, limit: Duration) -> Result<Vec<u8>, CallFailed> {
        let mut script = self.script.lock().unwrap();
        script.calls.push(call.clone());
        let step = script
            .steps
            .pop_front()
            .unwrap_or_else(|| panic!("the script orders no call here: {call:?}"));
        assert_eq!(step.kind, kind, "the script orders another call: {call:?}");
        if let (Some(asks), Call::Chain(ids, _) | Call::Heads(ids, _, _)) = (&step.asks, &call) {
            assert_eq!(asks, ids, "the script answers other ids: {call:?}");
        }
        if step.took == Duration::MAX {
            self.clock.pass(limit);
            return Ok(serde_json::to_vec(&step.body.unwrap()).unwrap());
        }
        if step.took >= limit {
            self.clock.pass(limit);
            return Err(if step.lost {
                CallFailed::Unanswered
            } else {
                CallFailed::Answered
            });
        }
        self.clock.pass(step.took);
        if step.lost {
            return Err(CallFailed::Unanswered);
        }
        step.body
            .map(|body| serde_json::to_vec(&body).unwrap())
            .ok_or(CallFailed::Answered)
    }
}

impl Daemon for Scripted {
    type Route = ();

    async fn open(&self, _root: &Path, _session: &str) -> Result<(), Unreachable> {
        self.script.lock().unwrap().calls.push(Call::Open);
        if let Some(path) = self.reserve_on_open.lock().unwrap().as_ref() {
            std::fs::create_dir(path).unwrap();
        }
        Ok(())
    }

    async fn read(
        &self,
        _route: &(),
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        match rows {
            Rows::Tip => self.answer(Call::Read(None, limit), Kind::Read, limit),
            Rows::Next(next) => {
                let next = (next.as_of, next.created_commit_seq, next.object_id.clone());
                self.answer(Call::Read(Some(next), limit), Kind::Read, limit)
            }
            Rows::Objects { ids, as_of } => {
                let ids = ids.iter().map(|id| (*id).to_owned()).collect();
                self.answer(Call::Heads(ids, as_of, limit), Kind::Heads, limit)
            }
        }
    }

    async fn chain(
        &self,
        _route: &(),
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let ids = ids.iter().map(|id| (*id).to_owned()).collect();
        self.answer(Call::Chain(ids, limit), Kind::Chain, limit)
    }
}

/// A gateway on a scripted daemon, the double's handle and the clock both share, and the scratch directory the
/// configuration's paths lie in.
struct Fixture {
    gateway: Gateway<Scripted>,
    double: Scripted,
    _scratch: tempfile::TempDir,
}

impl Fixture {
    fn new() -> Self {
        let scratch = tempfile::tempdir().unwrap();
        let config = GatewayConfig::new(scratch.path().join("connection.json"))
            .with_home(None)
            .with_reserved_probe(scratch.path().join("no-reserved-path"));
        let clock = Clock {
            start: Instant::now(),
            elapsed_ns: Arc::default(),
            tick_ns: Arc::default(),
        };
        let double = Scripted {
            script: Arc::default(),
            clock: clock.clone(),
            reserve_on_open: Arc::default(),
        };
        let gateway = Gateway::with_daemon(config, double.clone()).with_clock(move || clock.now());
        Self {
            gateway,
            double,
            _scratch: scratch,
        }
    }

    /// Binds with `request` and answers the handle.
    async fn bind(&mut self, request: &BindRequest) -> String {
        handle_of(&self.gateway.bind(request).await)
    }

    /// Binds a workspace that allows Find and Read on the memory source.
    async fn bound(scan_bound: usize) -> (Self, String) {
        let mut fixture = Self::new();
        fixture.gateway = fixture.gateway.with_scan_bound(scan_bound);
        let handle = fixture
            .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
            .await;
        (fixture, handle)
    }

    fn script(&self, steps: Vec<Step>) {
        let mut script = self.double.script.lock().unwrap();
        assert!(script.steps.is_empty());
        script.steps.extend(steps);
    }

    /// The calls since the last look, with the script left empty.
    fn calls(&self) -> Vec<Call> {
        let mut script = self.double.script.lock().unwrap();
        assert!(script.steps.is_empty(), "every scripted call was made");
        std::mem::take(&mut script.calls)
    }

    async fn find(&self, request: &FindRequest) -> Value {
        self.find_at(request, self.double.clock.now()).await
    }

    /// A Find received at `at` on the gateway's clock.
    async fn find_at(&self, request: &FindRequest, at: Instant) -> Value {
        let received = Received {
            at,
            unix_ms: NOW_MS,
        };
        let answer: FindAnswer = self.gateway.find(request, received).await;
        let left = self.double.script.lock().unwrap().steps.len();
        assert_eq!(left, 0, "every scripted call was made");
        serde_json::to_value(&answer).unwrap()
    }
}

fn find_request(handle: &str, query: &str, limit: u32, deadline_ms: u32) -> FindRequest {
    FindRequest {
        request_id: "f-1".to_owned(),
        handle: handle.to_owned(),
        query: query.to_owned(),
        sources: vec!["memory".to_owned()],
        limit,
        deadline_ms,
        candidates: None,
    }
}

/// A memory row as `kernel.read` serves it on the explicit-search surface.
fn memory(seq: i64, id: &str, summary: &str) -> Value {
    row(seq, id, "memory", Some(("DECISION", summary)), 1)
}

fn row(seq: i64, id: &str, domain: &str, decision: Option<(&str, &str)>, revision: i64) -> Value {
    json!({
        "decision": decision.map(|(kind, summary)| json!({
            "decision_kind": kind,
            "payload": {"rationale": "", "summary": summary},
        })),
        "labeled": true,
        "object": {
            "created_commit_seq": seq,
            "domain_id": domain,
            "invalidated_commit_seq": null,
            "object_id": id,
            "object_kind": if decision.is_some() { "decision" } else { "evidence" },
            "sensitivity": "normal",
            "source_id": "eidnara_memory",
            "source_kind": "assistant",
            "source_revision": revision,
            "superseded_by": null,
        },
        "scope_id": "project:scope",
        "token": {"known_as_of": 90, "object_id": id},
        "visibility": "labeled",
    })
}

/// `row` with `rationale` as its decision's rationale.
fn with_rationale(mut row: Value, rationale: &str) -> Value {
    row["decision"]["payload"]["rationale"] = json!(rationale);
    row
}

fn unlabeled(mut row: Value) -> Value {
    row["labeled"] = json!(false);
    row["visibility"] = json!("visible");
    row
}

fn page(rows: Vec<Value>, truncated: bool) -> Option<Value> {
    Some(json!({
        "gated": false,
        "known_as_of": 90,
        "rows": rows,
        "state": {"kind": "available"},
        "tip": 95,
        "truncated": truncated,
    }))
}

fn edited<T>(rows: Vec<Value>, edit: impl FnOnce(&mut Value) -> T) -> Option<Value> {
    let mut body = page(rows, false);
    edit(body.as_mut().unwrap());
    body
}

fn chains(ids: &[&str]) -> Option<Value> {
    let chains: Vec<Value> = ids
        .iter()
        .map(|id| match *id {
            "absent" => json!({"state": "absent"}),
            "unresolved" => json!({"state": "unresolved"}),
            id => json!({
                "state": "resolved",
                "first_id": first_id(id),
                "head_id": if id == "moved" { "moved-head" } else { id },
                "head_first_id": format!("head-first-{id}"),
                "head_revision": 1,
                "head_live": id != "dead",
            }),
        })
        .collect();
    Some(json!({"chains": chains, "state": {"kind": "available"}}))
}

fn first_id(id: &str) -> String {
    match id {
        "no-key" => String::new(),
        "short-key" => "k".to_owned(),
        "max-key" => "k".repeat(512),
        "long-key" => "k".repeat(513),
        id => format!("first-{id}"),
    }
}

fn result(id: &str) -> Value {
    json!({"source": "memory", "key": first_id(id), "revision": 1, "label": "inferred"})
}

fn complete() -> Value {
    json!({"source": "memory", "outcome": "complete", "freshness": "current"})
}

fn partial(gap: &str) -> Value {
    json!({"source": "memory", "outcome": "partial", "gap": gap, "freshness": "current"})
}

fn outcome(word: &str) -> Value {
    json!({"source": "memory", "outcome": word})
}

fn answer(results: Vec<Value>, report: Value) -> Value {
    json!({"request_id": "f-1", "results": results, "sources": [report]})
}

fn limit_ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

/// A rejected approach whose `Expires at` line names `expires_ms`; its trigger holds `trigger`.
fn rejected(seq: i64, id: &str, trigger: &str, expires_ms: u64) -> Value {
    let summary = format!(
        "Trigger: {trigger}\nRejected strategy: force push\nRejection reason: loses history\nExpires at: {expires_ms}\n"
    );
    row(seq, id, "memory", Some((REJECTED_APPROACH, &summary)), 1)
}

/// K7, FD1, FD4: the first page reads the tip and each later page names the first page's snapshot and the last
/// row read; Find keeps the memory decisions, leaves out an expired rejected approach, a row of another domain,
/// a row that is no decision and a row whose revision passes 2^53-1, ranks the rest over each summary, a line
/// feed and its rationale, cuts at the limit and maps each result to its own first id through one chain lookup in
/// rank order, with the revision it was read at. Every call gets what is left of the one budget, and the answer
/// holds the results and one report alone, with no snapshot, score or count.
#[tokio::test]
async fn a_find_reads_pages_at_one_snapshot_and_keys_the_results_it_ranks() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    let highest = i64::try_from(MAX_REVISION).unwrap();
    let plain = unlabeled(row(
        60,
        "m-60",
        "memory",
        Some(("DECISION", "alpha beta")),
        highest,
    ));
    let over_range = i64::try_from(MAX_REVISION + 1).unwrap();
    let ranked = ["m-80", "m-72", "x-64", "m-60"];
    let mut served = heads(0, &ranked);
    served.body.as_mut().unwrap()["rows"][3] = unlabeled(row(
        50,
        "m-60",
        "memory",
        Some(("DECISION", "the head")),
        highest,
    ));
    fixture.script(vec![
        read(
            100,
            page(
                vec![
                    memory(80, "m-80", "Alpha BETA"),
                    row(79, "e-79", "memory", None, 1),
                    row(78, "o-78", "other", Some(("DECISION", "alpha beta")), 1),
                    row(
                        77,
                        "r-77",
                        "memory",
                        Some(("DECISION", "alpha beta")),
                        over_range,
                    ),
                    memory(76, "m-76", "gamma"),
                ],
                true,
            ),
        ),
        read(
            100,
            page(
                vec![
                    with_rationale(memory(72, "m-72", "alpha"), "beta"),
                    with_rationale(memory(71, "m-71", "beta, the alp"), "ha"),
                    memory(70, "m-70", "alpha"),
                    rejected(65, "x-65", "alpha beta", NOW_MS),
                    rejected(64, "x-64", "alpha beta", NOW_MS + 1),
                    plain,
                ],
                false,
            ),
        ),
        lookup(100, &ranked),
        served,
    ]);
    let found = fixture
        .find(&find_request(&handle, "alpha beta", 4, 1000))
        .await;
    let last = json!({"source": "memory", "key": "first-m-60", "revision": MAX_REVISION});
    let results = vec![result("m-80"), result("m-72"), result("x-64"), last];
    assert_eq!(found, answer(results, complete()));
    assert_eq!(
        fixture.calls(),
        [
            Call::Open,
            Call::Read(None, limit_ms(1000)),
            Call::Read(Some((90, 76, "m-76".to_owned())), limit_ms(900)),
            Call::Chain(head_ids(&ranked), limit_ms(800)),
            Call::Heads(head_ids(&ranked), None, limit_ms(700)),
        ]
    );
}

/// S5, FD3: a query with no ranking term answers no match with complete coverage and reads no row; a query whose
/// terms match no row reads every page and answers zero results with `complete`, with no chain lookup.
#[tokio::test]
async fn no_term_reads_no_row_and_no_match_is_complete() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    for query in ["", "a ! b", "  ...  "] {
        let found = fixture.find(&find_request(&handle, query, 5, 1000)).await;
        assert_eq!(found, answer(vec![], complete()), "{query:?}");
        assert_eq!(fixture.calls(), [], "{query:?}");
    }
    fixture.script(vec![
        read(0, page(vec![memory(5, "m-5", "gamma")], true)),
        read(0, page(vec![memory(4, "m-4", "delta")], false)),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 5, 1000)).await;
    assert_eq!(found, answer(vec![], complete()));
    assert_eq!(fixture.calls().len(), 2);
    fixture.script(vec![read(0, page(vec![], false))]);
    let found = fixture.find(&find_request(&handle, "alpha", 5, 1000)).await;
    assert_eq!(found, answer(vec![], complete()), "an empty workspace");
    assert_eq!(fixture.calls().len(), 1);
}

/// S4, FD3: the bound counts the rows of the binding's memory in serving order, and the first such row past it ends
/// the scan with
/// `scan_bound`, also where it holds `limit` rows that match every term and one such row lies past the bound, which
/// is not ranked; a scan whose rows of the memory all fall within the bound is `complete`.
#[tokio::test]
async fn a_scan_stopped_by_its_bound_is_partial_with_scan_bound() {
    let first = || {
        read(
            0,
            page(
                vec![memory(9, "m-9", "alpha beta"), memory(8, "m-8", "alpha")],
                true,
            ),
        )
    };
    for limit in [2, 1] {
        let (fixture, handle) = Fixture::bound(2).await;
        let keyed = &["m-9", "m-8"][..limit as usize];
        let rows = vec![
            memory(9, "m-9", "alpha beta"),
            memory(8, "m-8", "alpha"),
            memory(7, "m-7", "alpha beta"),
        ];
        fixture.script(vec![
            read(0, page(rows, false)),
            lookup(0, keyed),
            heads(0, keyed),
        ]);
        let found = fixture
            .find(&find_request(&handle, "alpha beta", limit, 1000))
            .await;
        let results = keyed.iter().map(|id| result(id)).collect();
        assert_eq!(found, answer(results, partial("scan_bound")), "{limit}");
        assert_eq!(fixture.calls().len(), 4, "one page read at limit {limit}");
    }
    let (fixture, handle) = Fixture::bound(2).await;
    let keyed = ["m-9", "m-8"];
    let others = page(vec![row(7, "e-7", "memory", None, 1)], false);
    fixture.script(vec![
        first(),
        read(0, others),
        lookup(0, &keyed),
        heads(0, &keyed),
    ]);
    let found = fixture
        .find(&find_request(&handle, "alpha beta", 2, 1000))
        .await;
    assert_eq!(
        found,
        answer(keyed.map(result).to_vec(), complete()),
        "met at a page's end"
    );
    let (fixture, handle) = Fixture::bound(3).await;
    fixture.script(vec![
        first(),
        read(0, page(vec![memory(7, "m-7", "alpha beta")], false)),
        lookup(0, &["m-9", "m-7"]),
        heads(0, &["m-9", "m-7"]),
    ]);
    let found = fixture
        .find(&find_request(&handle, "alpha beta", 2, 1000))
        .await;
    assert_eq!(
        found,
        answer(vec![result("m-9"), result("m-7")], complete())
    );
    let (fixture, handle) = Fixture::bound(1).await;
    fixture.script(vec![
        read(0, page(vec![memory(9, "m-9", "alpha")], false)),
        lookup(0, &["m-9"]),
        heads(0, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![result("m-9")], complete()));
    let (fixture, handle) = Fixture::bound(1).await;
    let over_range = i64::try_from(MAX_REVISION + 1).unwrap();
    let first = vec![
        memory(9, "m-9", "alpha"),
        row(8, "e-8", "memory", None, 1),
        row(7, "o-7", "other", Some(("DECISION", "alpha")), 1),
        row(6, "r-6", "memory", Some(("DECISION", "alpha")), over_range),
    ];
    fixture.script(vec![
        read(0, page(first, true)),
        read(0, page(vec![memory(5, "m-5", "alpha")], false)),
        lookup(0, &["m-9"]),
        heads(0, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![result("m-9")], partial("scan_bound")));
    // The scan bound counts rows across pages. Each subsequent `Call::Read` uses the previous page's last row as
    // its cursor. A later match can displace a lower-ranked result.
    let pages = || {
        [
            read(
                0,
                page(
                    vec![memory(9, "m-9", "alpha"), memory(8, "m-8", "alpha")],
                    true,
                ),
            ),
            read(
                0,
                page(
                    vec![memory(7, "m-7", "alpha beta"), memory(6, "m-6", "alpha")],
                    true,
                ),
            ),
        ]
    };
    let (fixture, handle) = Fixture::bound(3).await;
    let [first, second] = pages();
    fixture.script(vec![
        first,
        second,
        lookup(0, &["m-7", "m-9"]),
        heads(0, &["m-7", "m-9"]),
    ]);
    let found = fixture
        .find(&find_request(&handle, "alpha beta gamma", 2, 1000))
        .await;
    let results = vec![result("m-7"), result("m-9")];
    assert_eq!(found, answer(results, partial("scan_bound")));
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    let [first, second] = pages();
    let third = read(0, page(vec![memory(5, "m-5", "gamma alpha beta")], false));
    let keyed = ["m-5", "m-7"];
    fixture.script(vec![
        first,
        second,
        third,
        lookup(0, &keyed),
        heads(0, &keyed),
    ]);
    let found = fixture
        .find(&find_request(&handle, "alpha beta gamma", 2, 1000))
        .await;
    assert_eq!(
        found,
        answer(vec![result("m-5"), result("m-7")], complete())
    );
    let calls = fixture.calls();
    assert_eq!(
        calls[2],
        Call::Read(Some((90, 8, "m-8".to_owned())), limit_ms(1000))
    );
    assert_eq!(
        calls[3],
        Call::Read(Some((90, 6, "m-6".to_owned())), limit_ms(1000))
    );
}

/// PC5, FD3: one budget runs from the receive instant. A later page that outlasts what is left, and a chain
/// lookup that does, answer `partial` with `deadline` and no result, since no key could be read; nothing is sent
/// once the budget has ended, and work stops there with this one answer. A first page that outlasts the budget
/// answers `unavailable`.
#[tokio::test]
async fn a_budget_that_ends_after_a_page_is_partial_with_deadline() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    fixture.script(vec![
        read(300, page(vec![memory(9, "m-9", "alpha")], true)),
        read(300, page(vec![memory(8, "m-8", "alpha beta")], false)),
    ]);
    let found = fixture
        .find(&find_request(&handle, "alpha beta", 2, 500))
        .await;
    assert_eq!(found, answer(vec![], partial("deadline")));
    let calls = fixture.calls();
    assert_eq!(calls.len(), 2, "no chain lookup is sent at the deadline");
    assert_eq!(
        calls[1],
        Call::Read(Some((90, 9, "m-9".to_owned())), limit_ms(200))
    );

    fixture.script(vec![
        read(100, page(vec![memory(9, "m-9", "alpha")], false)),
        lookup(400, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 500)).await;
    assert_eq!(found, answer(vec![], partial("deadline")));
    assert_eq!(fixture.calls().len(), 2);

    fixture.script(vec![read(500, page(vec![memory(9, "m-9", "alpha")], true))]);
    let at = fixture.double.clock.now();
    fixture.double.clock.pass(limit_ms(200));
    let found = fixture
        .find_at(&find_request(&handle, "alpha", 2, 500), at)
        .await;
    assert_eq!(found, answer(vec![], outcome("unavailable")));
    assert_eq!(fixture.calls(), [Call::Read(None, limit_ms(300))]);
    // If adding the request budget to the receive instant overflows, `find_at` returns `unavailable` before
    // issuing a read.
    let mut far = fixture.double.clock.now();
    let mut step = Duration::from_secs(u64::MAX / 4);
    while step >= Duration::from_secs(1) {
        match far.checked_add(step) {
            Some(later) => far = later,
            None => step /= 2,
        }
    }
    let found = fixture
        .find_at(&find_request(&handle, "alpha", 2, 5000), far)
        .await;
    assert_eq!(found, answer(vec![], outcome("unavailable")));
    assert_eq!(fixture.calls(), []);
}

/// FD3: a later page that fails, and a page that comes back truncated with no row, answer `partial` with
/// `read_interrupted` over the rows read before; the empty page is not asked for again.
#[tokio::test]
async fn a_later_page_that_fails_is_partial_with_read_interrupted() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let failing = [
        None,
        page(vec![], true),
        Some(json!({"state": {"kind": "unavailable", "reason": "store_busy"}})),
        edited(vec![memory(8, "m-8", "alpha")], |body| {
            body["state"]["kind"] = json!("unavailable")
        }),
        edited(vec![memory(8, "m-8", "alpha")], |body| {
            body["known_as_of"] = json!(91)
        }),
        page(vec![memory(9, "m-9", "alpha")], false),
        page(vec![memory(10, "m-10", "alpha")], false),
        edited(vec![memory(8, "m-8", "alpha")], |body| {
            body["rows"][0].as_object_mut().unwrap().remove("decision")
        }),
    ];
    for second in failing {
        fixture.script(vec![
            read(0, page(vec![memory(9, "m-9", "alpha")], true)),
            read(0, second.clone()),
            lookup(0, &["m-9"]),
            heads(0, &["m-9"]),
        ]);
        let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
        assert_eq!(
            found,
            answer(vec![result("m-9")], partial("read_interrupted")),
            "{second:?}"
        );
        assert_eq!(fixture.calls().len(), 4, "{second:?}");
    }
    // A first page truncated with no row was read: it is partial, and nothing is asked again.
    fixture.script(vec![read(0, page(vec![], true))]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
    assert_eq!(fixture.calls().len(), 1);
}

/// K10, FD3: the ids a chain lookup answers `unresolved` are asked again in one request of their own, since the
/// lookup's row total counts the ids beside them; a row still `unresolved` then, or `absent`, is left out, and its
/// place is not filled from below the limit; coverage is `partial` with `read_interrupted`. A first lookup that
/// fails, or answers another count of entries, leaves out every row, and a second one that fails leaves out the
/// rows it asked for. A scan's own gap is the first cause met and stays.
#[tokio::test]
async fn an_unresolved_lookup_is_partial_with_read_interrupted() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let rows = || {
        vec![
            memory(4, "unresolved", "alpha"),
            memory(3, "m-3", "alpha"),
            memory(2, "absent", "alpha"),
            memory(1, "m-1", "alpha"),
        ]
    };
    fixture.script(vec![
        read(0, page(rows(), false)),
        lookup(0, &["unresolved", "m-3", "absent"]),
        lookup(0, &["unresolved"]),
        heads(0, &["unresolved", "m-3", "absent"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-3")], partial("read_interrupted"))
    );
    let calls = fixture.calls();
    assert_eq!(
        calls[2],
        Call::Chain(vec!["unresolved".to_owned()], limit_ms(1000)),
        "asked again alone"
    );

    // An id the row total left unresolved resolves when asked again: nothing is left out.
    let busy = || vec![memory(4, "busy", "alpha"), memory(3, "m-3", "alpha")];
    fixture.script(vec![
        read(0, page(busy(), false)),
        chain(0, chains(&["unresolved", "m-3"])),
        lookup(0, &["busy"]),
        heads(0, &["busy", "m-3"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("busy"), result("m-3")], complete())
    );
    fixture.calls();

    // A second lookup the daemon fails leaves out the rows it asked for alone.
    fixture.script(vec![
        read(0, page(busy(), false)),
        chain(0, chains(&["unresolved", "m-3"])),
        chain(0, None),
        heads(0, &["m-3"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-3")], partial("read_interrupted"))
    );
    fixture.calls();

    // For an unrecognized chain state, `find` sends one chain lookup, omits the affected id, and reports partial
    // coverage with `read_interrupted`.
    let mut pending = chains(&["unresolved", "m-3"]);
    pending.as_mut().unwrap()["chains"][0] = json!({"state": "pending"});
    fixture.script(vec![
        read(0, page(busy(), false)),
        chain(0, pending),
        heads(0, &["m-3"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-3")], partial("read_interrupted"))
    );
    assert_eq!(fixture.calls().len(), 3);

    // A first id outside a key's 1 to 512 bytes is no key of the contract.
    let unkeyable = ["no-key", "short-key", "long-key", "max-key", "m-2"];
    let rows_of = |ids: &[&str]| {
        (0..ids.len())
            .map(|at| memory(9 - at as i64, ids[at], "alpha"))
            .collect()
    };
    fixture.script(vec![
        read(0, page(rows_of(&unkeyable), false)),
        lookup(0, &unkeyable),
        heads(0, &unkeyable),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 5, 1000)).await;
    let results = ["short-key", "max-key", "m-2"].map(result).to_vec();
    assert_eq!(found, answer(results, partial("read_interrupted")));
    fixture.calls();

    let unavailable = Some(json!({"state": {"kind": "unavailable", "reason": "store_busy"}}));
    let mut refused = chains(&["unresolved", "m-3"]);
    refused.as_mut().unwrap()["state"]["kind"] = json!("unavailable");
    for lookup in [None, chains(&["m-3"]), unavailable, refused] {
        fixture.script(vec![read(0, page(rows(), false)), chain(0, lookup.clone())]);
        let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
        assert_eq!(
            found,
            answer(vec![], partial("read_interrupted")),
            "{lookup:?}"
        );
        fixture.calls();
    }

    let (fixture, handle) = Fixture::bound(1).await;
    fixture.script(vec![read(0, page(rows(), true)), chain(0, None)]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], partial("scan_bound")));
}

/// PC4, PC5, FD3: a first page that fails, as when the daemon is lost, that the daemon does not serve, or whose
/// answer holds no page, and a
/// budget that ends before the first page, answer `unavailable` and never an empty `complete`; nothing more is
/// sent.
#[tokio::test]
async fn a_failed_first_page_is_unavailable() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let one = || vec![memory(9, "m-9", "alpha")];
    let mut failing: Vec<Option<Value>> = ["state", "known_as_of", "rows", "truncated"]
        .into_iter()
        .map(|member| edited(one(), |body| body.as_object_mut().unwrap().remove(member)))
        .collect();
    let object = |member: &'static str, value: Value| {
        edited(one(), move |body| body["rows"][0]["object"][member] = value)
    };
    failing.extend([
        edited(one(), |body| body["state"]["kind"] = json!("unavailable")),
        edited(one(), |body| {
            body["rows"][0].as_object_mut().unwrap().remove("decision")
        }),
        edited(one(), |body| body["rows"][0]["decision"] = Value::Null),
        object("object_kind", json!("evidence")),
        object("created_commit_seq", json!(-1)),
        object("created_commit_seq", json!(91)),
        edited(vec![row(9, "e-9", "memory", None, 1)], |body| {
            body["rows"][0].as_object_mut().unwrap().remove("decision")
        }),
        edited(one(), |body| body["known_as_of"] = json!(-1)),
        edited(one(), |body| body["known_as_of"] = json!(u64::MAX)),
        page(
            vec![memory(5, "m-b", "alpha"), memory(5, "m-a", "alpha")],
            false,
        ),
        page(
            vec![memory(4, "m-4", "alpha"), memory(5, "m-5", "alpha")],
            false,
        ),
    ]);
    for first in [
        None,
        Some(json!({"state": {"kind": "available"}})),
        Some(json!({"state": {"kind": "unavailable", "reason": "store_busy"}})),
        Some(json!({})),
    ]
    .into_iter()
    .chain(failing)
    {
        fixture.script(vec![read(0, first.clone())]);
        let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
        assert_eq!(found, answer(vec![], outcome("unavailable")), "{first:?}");
        assert_eq!(fixture.calls().len(), 1);
    }
    let at = fixture.double.clock.now();
    fixture.double.clock.pass(limit_ms(1000));
    let found = fixture
        .find_at(&find_request(&handle, "alpha", 2, 1000), at)
        .await;
    assert_eq!(found, answer(vec![], outcome("unavailable")));
    assert_eq!(fixture.calls(), [], "no call is sent with no time left");
}

/// PC4: an unknown handle, a Find before Bind and a binding that does not allow Find on the memory source answer
/// `denied` for every requested source with no daemon call; a source the binding or the build does not serve is
/// `denied` beside a memory source that is searched, in the request's order.
#[tokio::test]
async fn denied_finds_send_nothing_to_the_daemon() {
    let unbound = Fixture::new();
    let mut request = find_request(&"a".repeat(64), "alpha", 2, 1000);
    request.sources = vec!["memory".to_owned(), "other".to_owned()];
    let denied = json!({
        "request_id": "f-1",
        "results": [],
        "sources": [
            {"source": "memory", "outcome": "denied"},
            {"source": "other", "outcome": "denied"},
        ],
    });
    assert_eq!(unbound.find(&request).await, denied);
    assert_eq!(unbound.calls(), []);

    let narrower = [
        (vec!["memory"], vec!["read"]),
        (vec!["other"], vec!["find", "read"]),
    ];
    for (sources, operations) in narrower {
        let mut fixture = Fixture::new();
        let handle = fixture
            .bind(&BindRequest {
                sources: sources.iter().map(|word| word.to_string()).collect(),
                operations: operations.iter().map(|word| word.to_string()).collect(),
                ..bind_request("b-1", &[1], "ws-alpha", "p-1")
            })
            .await;
        assert_eq!(fixture.calls(), [Call::Open]);
        let request = FindRequest {
            handle,
            ..request.clone()
        };
        assert_eq!(
            fixture.find(&request).await,
            denied,
            "{sources:?} {operations:?}"
        );
        assert_eq!(fixture.calls(), [], "{sources:?} {operations:?}");
    }

    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    assert_eq!(fixture.find(&request).await, denied, "an unknown handle");
    assert_eq!(fixture.calls(), []);
    fixture.script(vec![
        read(0, page(vec![memory(9, "m-9", "alpha")], false)),
        lookup(0, &["m-9"]),
        heads(0, &["m-9"]),
    ]);
    let request = FindRequest {
        handle,
        sources: vec!["other".to_owned(), "memory".to_owned()],
        ..request
    };
    assert_eq!(
        fixture.find(&request).await,
        json!({
            "request_id": "f-1",
            "results": [result("m-9")],
            "sources": [{"source": "other", "outcome": "denied"}, complete()],
        })
    );
    fixture.calls();
    let request = FindRequest {
        sources: vec!["other".to_owned()],
        ..request
    };
    assert_eq!(
        fixture.find(&request).await,
        json!({"request_id": "f-1", "results": [], "sources": [{"source": "other", "outcome": "denied"}]})
    );
    assert_eq!(
        fixture.calls(),
        [],
        "a serving binding asked for another source alone"
    );
}

/// K3: no source of this build takes `candidates`, so a Find that carries them is refused with
/// `malformed_request` before its handle is weighed, and nothing reaches the daemon.
#[tokio::test]
async fn a_find_with_candidates_is_malformed() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    for handle in [handle, "unknown".to_owned()] {
        let candidate = Candidate {
            source: "memory".to_owned(),
            key: "k".to_owned(),
            revision: 1,
            fields: vec!["alpha".to_owned()],
        };
        for candidates in [vec![], vec![candidate]] {
            let request = FindRequest {
                candidates: Some(candidates),
                ..find_request(&handle, "alpha", 2, 1000)
            };
            assert_eq!(
                fixture.find(&request).await,
                json!({"request_id": "f-1", "refusal": "malformed_request"})
            );
            assert_eq!(fixture.calls(), []);
        }
    }
}

/// PC5: the budget is read before each row is matched, so a page whose matching outlasts the budget stops
/// within it with `deadline`. The clock here moves one millisecond at each reading, as matching takes time; a
/// scan that read the clock only between calls would answer this page `complete`.
#[tokio::test]
async fn a_page_whose_matching_outlasts_the_budget_stops_with_deadline() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let rows = (1..=90)
        .rev()
        .map(|seq| memory(seq, &format!("m-{seq}"), "alpha"))
        .collect();
    fixture.script(vec![read(0, page(rows, false))]);
    fixture
        .double
        .clock
        .tick_ns
        .store(1_000_000, Ordering::SeqCst);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 50)).await;
    assert_eq!(found, answer(vec![], partial("deadline")));
    assert_eq!(
        fixture.calls().len(),
        1,
        "no chain lookup past the deadline"
    );
    // If the budget expires during the final row's match check, `find` returns `partial("deadline")` even on the
    // final page.
    fixture.script(vec![read(0, page(vec![memory(1, "m-1", "gamma")], false))]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 3)).await;
    assert_eq!(found, answer(vec![], partial("deadline")));
    assert_eq!(fixture.calls().len(), 1);
}

/// FD1, I2: a result whose head is not live, or whose head the read at the tip does not serve, is left out with
/// `read_interrupted`, and no memory below the cut takes its place; a read of the heads that fails leaves out
/// every result, and no time left for it answers `deadline`.
#[tokio::test]
async fn a_result_whose_head_is_no_longer_served_is_left_out() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let rows = || {
        vec![
            memory(5, "dead", "alpha"),
            memory(4, "moved", "alpha"),
            memory(3, "m-3", "alpha"),
            memory(2, "hidden", "alpha"),
            memory(1, "m-1", "alpha"),
        ]
    };
    let live = || rows().split_off(2);
    fixture.script(vec![
        read(0, page(rows(), false)),
        lookup(0, &["dead", "moved", "m-3", "hidden"]),
        heads(0, &["m-3", "hidden"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 4, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-3")], partial("read_interrupted"))
    );
    let calls = fixture.calls();
    let asked = head_ids(&["m-3", "hidden"]);
    assert_eq!(
        calls[2],
        Call::Heads(asked, None, limit_ms(1000)),
        "a dead head, and a head that is another object, are not read"
    );
    let moved = vec![memory(4, "moved", "alpha"), memory(3, "m-3", "alpha")];
    fixture.script(vec![
        read(0, page(moved, false)),
        lookup(0, &["moved", "m-3"]),
        heads(0, &["m-3"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-3")], partial("read_interrupted")),
        "moved"
    );
    fixture.calls();

    fixture.script(vec![
        read(0, page(live(), false)),
        lookup(0, &["m-3"]),
        heads_failed(),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 1, 1000)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
    fixture.calls();

    fixture.script(vec![
        read(0, page(live(), false)),
        lookup(100, &["m-3"]),
        heads(500, &["m-3"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 1, 500)).await;
    assert_eq!(found, answer(vec![], partial("deadline")));
    fixture.calls();

    // The first cause met stays: a dead head before a read of the heads that outlasts the budget.
    fixture.script(vec![
        read(0, page(rows(), false)),
        lookup(100, &["dead", "moved", "m-3"]),
        heads(500, &["m-3"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 500)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
    assert_eq!(fixture.calls().len(), 3);
}

/// A read of the heads whose answer passes the daemon's byte budget comes back truncated: the heads it left out
/// are read again, by id and in whatever order the answers serve them, as long as the answers need, and only heads
/// no read serves are left out; a truncated answer that serves no new head ends the reads, and a read that fails
/// leaves out every result.
#[tokio::test]
async fn heads_past_one_answer_are_read_again() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let rows = || {
        vec![
            memory(3, "m-3", "alpha"),
            memory(2, "m-2", "alpha"),
            memory(1, "m-1", "alpha"),
        ]
    };
    let ids = ["m-3", "m-2", "m-1"];
    fixture.script(vec![
        read(0, page(rows(), false)),
        lookup(0, &ids),
        heads_page(&["m-1"], true),
        heads_page(&["m-3"], true),
        heads_page(&["m-2"], false),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    let results: Vec<Value> = ids.iter().map(|id| result(id)).collect();
    assert_eq!(found, answer(results.clone(), complete()));
    let calls = fixture.calls();
    assert_eq!(calls[2], Call::Heads(head_ids(&ids), None, limit_ms(1000)));
    assert_eq!(
        calls[3],
        Call::Heads(head_ids(&["m-3", "m-2"]), Some(90), limit_ms(1000))
    );
    assert_eq!(
        calls[4],
        Call::Heads(head_ids(&["m-2"]), Some(90), limit_ms(1000))
    );
    // Small heads take one read.
    fixture.script(vec![
        read(0, page(rows(), false)),
        lookup(0, &ids),
        heads(0, &ids),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(found, answer(results, complete()));
    assert_eq!(fixture.calls().len(), 3);

    fixture.script(vec![
        read(0, page(rows(), false)),
        lookup(0, &ids),
        heads_page(&["m-3"], true),
        heads_failed(),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
    fixture.calls();
    let mut elsewhere = heads_page(&["m-2", "m-1"], false);
    elsewhere.body.as_mut().unwrap()["known_as_of"] = json!(91);
    fixture.script(vec![
        read(0, page(rows(), false)),
        lookup(0, &ids),
        heads_page(&["m-3"], true),
        elsewhere,
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(
        found,
        answer(vec![], partial("read_interrupted")),
        "another snapshot"
    );
    fixture.calls();
    let mut past = heads_page(&["m-3"], true);
    past.body.as_mut().unwrap()["rows"][0]["object"]["source_revision"] = json!(2);
    let rest = heads_page(&["m-2", "m-1"], false);
    fixture.script(vec![
        read(0, page(rows(), false)),
        lookup(0, &ids),
        past,
        rest,
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    let results = vec![result("m-2"), result("m-1")];
    assert_eq!(
        found,
        answer(results, partial("read_interrupted")),
        "a head read and left out"
    );
    fixture.calls();
    let mut past = heads_page(&["m-3"], true);
    past.body.as_mut().unwrap()["rows"][0]["object"]["source_revision"] = json!(2);
    let mut late = heads_page(&["m-2", "m-1"], false);
    late.took = limit_ms(1000);
    fixture.script(vec![
        read(0, page(rows(), false)),
        lookup(0, &ids),
        past,
        late,
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(
        found,
        answer(vec![], partial("read_interrupted")),
        "the first cause stays"
    );
    fixture.calls();

    fixture.script(vec![
        read(0, page(rows(), false)),
        lookup(0, &ids),
        heads_page(&["m-3"], true),
        heads_page(&[], true),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-3")], partial("read_interrupted"))
    );
    assert_eq!(
        fixture.calls().len(),
        4,
        "a read that serves no head is the last"
    );
}

/// PC4, FD3: a daemon lost at any call of a Find answers that Find `unavailable`, on a later page as on the first,
/// and in the chain lookup or a read of the heads: no result of the pages read before is kept. A call the daemon
/// fails while the connection stands is `read_interrupted` instead, and one that outlasts the budget `deadline`.
#[tokio::test]
async fn a_daemon_lost_at_any_call_is_unavailable() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let unavailable = answer(vec![], outcome("unavailable"));
    let first = || read(0, page(vec![memory(9, "m-9", "alpha")], true));
    let last = || read(0, page(vec![memory(8, "m-8", "alpha")], false));
    let refused = || Some(json!({"state": {"kind": "invalid", "reason": "project_mismatch"}}));
    let scripts = [
        vec![lost(Kind::Read)],
        vec![first(), lost(Kind::Read)],
        vec![first(), last(), lost(Kind::Chain)],
        vec![
            first(),
            last(),
            chain(0, chains(&["unresolved", "m-8"])),
            lost(Kind::Chain),
        ],
        vec![
            first(),
            last(),
            lookup(0, &["m-9", "m-8"]),
            lost(Kind::Heads),
        ],
        vec![
            first(),
            last(),
            lookup(0, &["m-9", "m-8"]),
            heads_page(&["m-9"], true),
            lost(Kind::Heads),
        ],
        vec![first(), read(0, refused())],
        vec![first(), last(), chain(0, refused())],
    ];
    for script in scripts {
        let calls = script.len();
        fixture.script(script);
        let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
        assert_eq!(found, unavailable, "lost at call {calls}");
        assert_eq!(
            fixture.calls().len(),
            calls,
            "nothing is sent after the loss"
        );
    }

    // If the daemon connection drops as the budget expires on the second read, Find discards the first page and
    // returns `unavailable`.
    fixture.script(vec![
        first(),
        Step {
            took: Duration::from_secs(5),
            ..lost(Kind::Read)
        },
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, unavailable);
    assert_eq!(fixture.calls().len(), 2, "nothing is sent after the loss");

    // With the connection standing, a later page the daemon fails is `read_interrupted`.
    fixture.script(vec![
        first(),
        read(0, None),
        lookup(0, &["m-9"]),
        heads(0, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-9")], partial("read_interrupted"))
    );
}

/// When a Find or Read call detects a closed daemon connection, including at budget expiry, `serve` answers that
/// call before returning `Served::Lost`.
#[tokio::test]
async fn serve_ends_behind_the_answer_of_a_call_that_found_the_daemon_lost() {
    let mut find = find_request("h", "alpha", 2, 1000);
    find.sources = vec!["other".to_owned(), "memory".to_owned()];
    let found = Request::Find(find);
    let read_line = Request::Read(read_request("h", "m-1", 1, 1000));
    let mut unknown = read_request("not-the-handle", "m-1", 1, 1000);
    unknown.request_id = "r-next".to_owned();
    let unknown = Request::Read(unknown);
    let refused_root = || Some(json!({"state": {"kind": "invalid", "reason": "project_mismatch"}}));
    let late = || Step {
        took: Duration::from_secs(5),
        ..lost(Kind::Read)
    };
    let first = || read(0, page(vec![memory(9, "m-9", "alpha")], true));
    let cases = [
        (&found, vec![lost(Kind::Read)], Served::Lost),
        (&read_line, vec![lost(Kind::Chain)], Served::Lost),
        (&found, vec![late()], Served::Lost),
        (&found, vec![first(), late()], Served::Lost),
        (&found, vec![read(0, refused_root())], Served::Ended),
        (&read_line, vec![chain(0, refused_root())], Served::Ended),
        (&found, vec![read(0, None)], Served::Ended),
        (&found, vec![read(5000, None)], Served::Ended),
        (&read_line, vec![chain(0, None)], Served::Ended),
    ];
    for (request, script, ended) in cases {
        let (mut fixture, handle) = Fixture::bound(usize::MAX).await;
        fixture.calls();
        let calls = script.len();
        fixture.script(script);
        let line = |request: &Request| {
            let mut value = serde_json::to_value(request).unwrap();
            for body in value.as_object_mut().unwrap().values_mut() {
                if body["handle"] == "h" {
                    body["handle"] = json!(handle);
                }
            }
            format!("{value}\n")
        };
        let input = line(request) + &line(&unknown);
        let mut rest = input.as_bytes();
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let served = serve(&mut fixture.gateway, &mut rest, &mut output, &mut log)
            .await
            .unwrap();
        assert_eq!(served, ended, "{input}");
        let lost = ended == Served::Lost;
        let unread = if lost { line(&unknown) } else { String::new() };
        assert_eq!(rest, unread.as_bytes(), "a line after the loss was read");

        let (request_id, unavailable) = match request {
            Request::Find(_) => (
                "f-1",
                json!({"request_id": "f-1", "results": [], "sources": [
                    {"source": "other", "outcome": "denied"},
                    {"source": "memory", "outcome": "unavailable"},
                ]}),
            ),
            _ => (
                "r-1",
                json!({"request_id": "r-1", "outcome": "unavailable"}),
            ),
        };
        let mut expected = vec![unavailable];
        let mut words = vec![("answered", Some(request_id), Some("unavailable"))];
        if lost {
            words.push(("daemon_lost", None, None));
        } else {
            expected.push(json!({"request_id": "r-next", "outcome": "denied"}));
            words.push(("answered", Some("r-next"), Some("denied")));
            words.push(("input_ended", None, None));
        }
        let output = String::from_utf8(output).unwrap();
        assert!(output.ends_with('\n'), "{output}");
        let answers: Vec<Value> = output
            .split_terminator('\n')
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(answers, expected, "{input}");
        let notes: Vec<Value> = String::from_utf8(log)
            .unwrap()
            .split_terminator('\n')
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let logged: Vec<(&str, Option<&str>, Option<&str>)> = notes
            .iter()
            .map(|note| {
                let word = |member: &str| note[member].as_str();
                (word("event").unwrap(), word("request_id"), word("outcome"))
            })
            .collect();
        assert_eq!(logged, words, "{input}");

        let sent = fixture.calls();
        assert_eq!(sent.len(), calls, "{input}");
        let (Call::Read(_, limit) | Call::Chain(_, limit) | Call::Heads(_, _, limit)) = &sent[0]
        else {
            panic!("the first call opens no route");
        };
        assert_eq!(*limit, limit_ms(1000), "{input}");

        if lost {
            let again = line(&unknown);
            let (mut rest, mut output, mut log) = (again.as_bytes(), Vec::new(), Vec::new());
            let served = serve(&mut fixture.gateway, &mut rest, &mut output, &mut log)
                .await
                .unwrap();
            assert_eq!(served, Served::Lost);
            assert_eq!(rest, again.as_bytes(), "a lost gateway read a line");
            assert!(output.is_empty());
            assert_eq!(log, b"{\"event\":\"daemon_lost\"}\n");
        }
    }
}

/// One `kernel.chain` entry for a key that leads to the head `head_id`, whose own chain's first id is `key`.
fn chain_to(head_id: &str, key: &str, live: bool) -> Option<Value> {
    Some(json!({
        "chains": [{
            "state": "resolved",
            "first_id": "asked",
            "head_id": head_id,
            "head_first_id": key,
            "head_revision": 7,
            "head_live": live,
        }],
        "state": {"kind": "available"},
    }))
}

/// [`chain_to`] a live head whose stored revision is `revision`.
fn chain_at(head_id: &str, key: &str, revision: i64) -> Option<Value> {
    let mut body = chain_to(head_id, key, true);
    body.as_mut().unwrap()["chains"][0]["head_revision"] = json!(revision);
    body
}

/// One `kernel.chain` entry in the state `state`, such as `absent`, `unresolved` or a word the gateway does not know.
fn chain_state(state: &str) -> Option<Value> {
    Some(json!({"chains": [{"state": state}], "state": {"kind": "available"}}))
}

/// The read of one head that serves `rows` on a complete page.
fn head_rows(rows: Vec<Value>) -> Step {
    head_page(rows, false)
}

/// The read of one head that serves `rows` on a page that is `truncated` as given.
fn head_page(rows: Vec<Value>, truncated: bool) -> Step {
    Step {
        body: page(rows, truncated),
        asks: None,
        ..heads(0, &[])
    }
}

/// The memory `id` at `revision` as the explicit-search surface serves it.
fn head(id: &str, revision: i64) -> Value {
    let row = row(
        40,
        id,
        "memory",
        Some(("PATTERN", "the head's summary")),
        revision,
    );
    with_rationale(row, "the head's rationale")
}

fn read_request(handle: &str, key: &str, revision: u64, deadline_ms: u32) -> ReadRequest {
    ReadRequest {
        request_id: "r-1".to_owned(),
        handle: handle.to_owned(),
        source: "memory".to_owned(),
        key: key.to_owned(),
        revision,
        deadline_ms,
    }
}

fn read_outcome(outcome: Value) -> Value {
    let mut answer = json!({"request_id": "r-1"});
    answer
        .as_object_mut()
        .unwrap()
        .extend(outcome.as_object().unwrap().clone());
    answer
}

fn word(outcome: &str) -> Value {
    read_outcome(json!({"outcome": outcome}))
}

fn changed(key: &str, revision: u64) -> Value {
    read_outcome(json!({"outcome": "changed", "key": key, "revision": revision}))
}

impl Fixture {
    async fn read(&self, request: &ReadRequest) -> Value {
        let answer: ReadAnswer = self.gateway.read(request, self.double.clock.now()).await;
        serde_json::to_value(&answer).unwrap()
    }
}

/// PC4: an unknown handle, a Read before Bind, a binding that does not allow Read, a source outside the binding
/// and a source the build does not serve answer `denied` with no daemon call.
#[tokio::test]
async fn denied_reads_send_nothing_to_the_daemon() {
    let unbound = Fixture::new();
    let request = read_request(&"a".repeat(64), "k", 1, 1000);
    assert_eq!(unbound.read(&request).await, word("denied"));
    assert_eq!(unbound.calls(), []);

    let narrower = [
        (vec!["memory"], vec!["find"]),
        (vec!["other"], vec!["find", "read"]),
    ];
    for (sources, operations) in narrower {
        let mut fixture = Fixture::new();
        let handle = fixture
            .bind(&BindRequest {
                sources: sources.iter().map(|word| word.to_string()).collect(),
                operations: operations.iter().map(|word| word.to_string()).collect(),
                ..bind_request("b-1", &[1], "ws-alpha", "p-1")
            })
            .await;
        assert_eq!(fixture.calls(), [Call::Open]);
        for source in ["memory", "other"] {
            let request = ReadRequest {
                source: source.to_owned(),
                ..read_request(&handle, "k", 1, 1000)
            };
            assert_eq!(fixture.read(&request).await, word("denied"));
        }
        assert_eq!(fixture.calls(), [], "{sources:?} {operations:?}");
    }

    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    assert_eq!(
        fixture.read(&request).await,
        word("denied"),
        "an unknown handle"
    );
    let elsewhere = ReadRequest {
        source: "other".to_owned(),
        ..read_request(&handle, "k", 1, 1000)
    };
    assert_eq!(fixture.read(&elsewhere).await, word("denied"));
    assert_eq!(fixture.calls(), []);
}

/// K8, IS2: the head is read before keys or revisions are compared. The current key at the head's revision
/// answers the head's text and provenance from that read, also from a truncated page that holds the head's row;
/// another revision, and another key at the head's own number, answer `changed` with the current pair. A key that
/// leads nowhere answers `missing` from one lookup, and so does a head the lookup reports as not live or at a
/// revision outside the contract's range, which is never read; a served head that is no memory the
/// contract serves answers `missing` whatever revision the request holds, so it never names a revision.
#[tokio::test]
async fn a_read_compares_only_after_the_head_is_read() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let limit = limit_ms(1000);
    let lookup = |key: &str| Call::Chain(vec![key.to_owned()], limit);
    let read_head = Call::Heads(vec!["h-1".to_owned()], None, limit);
    let content = read_outcome(json!({
        "outcome": "content",
        "revision": 3,
        "content": {"category": "PATTERN", "summary": "the head's summary", "rationale": "the head's rationale"},
        "provenance": {"source_kind": "assistant", "lineage": "eidnara_memory", "label": "inferred", "scope": "workspace"},
    }));
    let cases = [
        ("current", 3, content.clone()),
        ("current", 2, changed("current", 3)),
        ("alias", 3, changed("current", 3)),
        ("alias", 4, changed("current", 3)),
    ];
    for (key, revision, expected) in cases {
        fixture.script(vec![
            chain(0, chain_to("h-1", "current", true)),
            head_rows(vec![head("h-1", 3)]),
        ]);
        let answer = fixture
            .read(&read_request(&handle, key, revision, 1000))
            .await;
        assert_eq!(answer, expected, "{key} at {revision}");
        assert_eq!(fixture.calls(), [lookup(key), read_head.clone()]);
    }
    fixture.script(vec![
        chain(0, chain_to("h-1", "current", true)),
        head_page(vec![head("h-1", 3)], true),
    ]);
    let read = fixture
        .read(&read_request(&handle, "current", 3, 1000))
        .await;
    assert_eq!(
        read, content,
        "a truncated page that holds the head's row answers from the row"
    );
    assert_eq!(fixture.calls(), [lookup("current"), read_head.clone()]);

    fixture.script(vec![chain(0, chain_state("absent"))]);
    let missing = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(missing, word("missing"));
    assert_eq!(fixture.calls(), [lookup("k")]);
    fixture.script(vec![chain(0, chain_to("h-1", "current", false))]);
    let read = fixture
        .read(&read_request(&handle, "current", 3, 1000))
        .await;
    assert_eq!(read, missing, "a head that is not live");
    assert_eq!(fixture.calls(), [lookup("current")], "it is not read");
    fixture.script(vec![chain(0, chain_to("h-1", &"k".repeat(513), true))]);
    let read = fixture.read(&read_request(&handle, "k", 3, 1000)).await;
    assert_eq!(read, missing, "a current key past the contract's bound");
    fixture.script(vec![chain(0, chain_to("h-1", "", true))]);
    let read = fixture.read(&read_request(&handle, "k", 3, 1000)).await;
    assert_eq!(read, missing, "an empty current key");
    assert_eq!(
        fixture.calls(),
        [lookup("k"), lookup("k")],
        "neither is read"
    );
    // A head whose stored revision lies outside the contract's range is answered from the lookup alone: the script
    // orders no read, so a Read that reads the head first, and could then answer `unavailable` for a page that
    // omits it, fails here.
    for revision in [MAX_REVISION as i64 + 1, i64::MAX, -1] {
        for requested in [3, MAX_REVISION] {
            fixture.script(vec![chain(0, chain_at("h-1", "current", revision))]);
            let request = read_request(&handle, "current", requested, 1000);
            let read = fixture.read(&request).await;
            assert_eq!(read, missing, "a head at revision {revision}");
            assert_eq!(fixture.calls(), [lookup("current")], "it is not read");
        }
    }
    let highest = MAX_REVISION as i64;
    fixture.script(vec![
        chain(0, chain_at("h-1", "current", highest)),
        head_rows(vec![head("h-1", highest)]),
    ]);
    let request = read_request(&handle, "current", MAX_REVISION, 1000);
    let read = fixture.read(&request).await;
    assert_eq!(read["outcome"], "content", "{read}");
    assert_eq!(
        read["revision"],
        json!(MAX_REVISION),
        "the highest revision"
    );
    fixture.calls();
    let longest = "k".repeat(512);
    fixture.script(vec![
        chain(0, chain_to("h-1", &longest, true)),
        head_rows(vec![head("h-1", 3)]),
    ]);
    let read = fixture
        .read(&read_request(&handle, &longest, 3, 1000))
        .await;
    assert_eq!(
        read["outcome"], "content",
        "a current key at the contract's bound"
    );
    fixture.calls();

    let big = "t".repeat(512 * 1024 + 1);
    let unserved = [
        row(
            40,
            "h-1",
            "memory",
            Some(("PATTERN", "s")),
            MAX_REVISION as i64 + 1,
        ),
        row(40, "h-1", "other", Some(("PATTERN", "s")), 3),
        row(40, "h-1", "memory", None, 3),
        row(40, "h-1", "memory", Some(("PATTERN", big.as_str())), 3),
        with_rationale(row(40, "h-1", "memory", Some(("PATTERN", "s")), 3), &big),
        row(40, "h-1", "memory", Some((big.as_str(), "s")), 3),
        {
            let mut row = head("h-1", 3);
            row["object"]["source_kind"] = json!("k".repeat(4097));
            row
        },
        {
            let mut row = head("h-1", 3);
            row["object"]["source_id"] = json!("l".repeat(4097));
            row
        },
    ];
    for (index, row) in unserved.into_iter().enumerate() {
        for (key, revision) in [("current", 3), ("current", 4), ("alias", 3)] {
            fixture.script(vec![
                chain(0, chain_to("h-1", "current", true)),
                head_rows(vec![row.clone()]),
            ]);
            let read = fixture
                .read(&read_request(&handle, key, revision, 1000))
                .await;
            assert_eq!(read, missing, "unserved row {index}, {key} at {revision}");
        }
    }
    fixture.calls();
    let mut at_bound = head("h-1", 3);
    at_bound["object"]["source_kind"] = json!("k".repeat(4096));
    at_bound["object"]["source_id"] = json!("l".repeat(4096));
    at_bound["labeled"] = json!(false);
    at_bound["decision"]["payload"]["summary"] = json!("t".repeat(512 * 1024));
    fixture.script(vec![
        chain(0, chain_to("h-1", "current", true)),
        head_rows(vec![at_bound]),
    ]);
    let read = fixture
        .read(&read_request(&handle, "current", 3, 1000))
        .await;
    assert_eq!(read["outcome"], "content", "{read}");
    assert_eq!(read["provenance"]["source_kind"], "k".repeat(4096));
    assert_eq!(read["provenance"]["lineage"], "l".repeat(4096));
    assert_eq!(read["content"]["summary"], "t".repeat(512 * 1024));
    assert_eq!(
        read["provenance"].get("label"),
        None,
        "an unlabeled row has none"
    );
}

/// K8: where the head's read returns no row the key is looked up once more. The same head answers `missing`; a
/// head that moved is read and answered from the new state. Where the moved head's read returns no row either, a
/// third lookup decides by the same rule: the moved head again, or no live head, answers `missing`, and a head that
/// moved once more to another live head answers `unavailable`; nothing is read after it.
#[tokio::test]
async fn a_head_with_no_row_is_looked_up_again_until_one_state_answers() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let limit = limit_ms(1000);
    let lookup = Call::Chain(vec!["k".to_owned()], limit);
    let heads_of = |id: &str| Call::Heads(vec![id.to_owned()], None, limit);
    fixture.script(vec![
        chain(0, chain_to("h-1", "k", true)),
        head_rows(vec![]),
        chain(0, chain_to("h-1", "k", true)),
    ]);
    let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(read, word("missing"));
    assert_eq!(
        fixture.calls(),
        [lookup.clone(), heads_of("h-1"), lookup.clone()]
    );

    fixture.script(vec![
        chain(0, chain_to("h-1", "k", true)),
        head_rows(vec![]),
        chain(0, chain_to("h-2", "k", true)),
        head_rows(vec![head("h-2", 4)]),
    ]);
    let read = fixture.read(&read_request(&handle, "k", 3, 1000)).await;
    assert_eq!(
        read,
        changed("k", 4),
        "a head corrected since the lookup is answered from the new state"
    );
    assert_eq!(
        fixture.calls(),
        [
            lookup.clone(),
            heads_of("h-1"),
            lookup.clone(),
            heads_of("h-2")
        ]
    );
    for revision in [3, 4] {
        fixture.script(vec![
            chain(0, chain_to("h-1", "k", true)),
            head_rows(vec![]),
            chain(0, chain_to("h-2", "k-2", true)),
            head_rows(vec![head("h-2", 4)]),
        ]);
        let read = fixture
            .read(&read_request(&handle, "k", revision, 1000))
            .await;
        assert_eq!(
            read,
            changed("k-2", 4),
            "a head merged away under the second lookup's key, at {revision}"
        );
        fixture.calls();
    }

    let moved_twice = |third: Option<Value>| {
        vec![
            chain(0, chain_to("h-1", "k", true)),
            Step {
                took: limit_ms(300),
                ..head_rows(vec![])
            },
            chain(0, chain_to("h-2", "k", true)),
            head_rows(vec![]),
            chain(0, third),
        ]
    };
    let thirds = [
        (
            chain_to("h-2", "k", true),
            "missing",
            "the moved head is hidden",
        ),
        (chain_state("absent"), "missing", "the moved head is gone"),
        (
            chain_to("h-3", "k", false),
            "missing",
            "the record moved twice and is retired",
        ),
        (
            chain_to("h-3", "k", true),
            "unavailable",
            "the record moved twice",
        ),
    ];
    for (third, outcome, case) in thirds {
        fixture.script(moved_twice(third));
        let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
        assert_eq!(read, word(outcome), "{case}");
        let after_first_read = |call| match call {
            Call::Chain(ids, _) => Call::Chain(ids, limit_ms(700)),
            Call::Heads(ids, as_of, _) => Call::Heads(ids, as_of, limit_ms(700)),
            call => call,
        };
        assert_eq!(
            fixture.calls(),
            [
                lookup.clone(),
                heads_of("h-1"),
                after_first_read(lookup.clone()),
                after_first_read(heads_of("h-2")),
                after_first_read(lookup.clone()),
            ],
            "{case}: one budget, and no read after the third lookup"
        );
    }
    fixture.script(vec![
        chain(0, chain_to("h-1", "k", true)),
        head_rows(vec![]),
        chain(0, chain_state("absent")),
    ]);
    let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(read, word("missing"), "the key leads to no record now");
    fixture.calls();
    fixture.script(vec![
        chain(0, chain_to("h-1", "k", true)),
        head_rows(vec![]),
        chain(0, chain_to("h-2", "k", false)),
    ]);
    let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(read, word("missing"), "a head retired since the lookup");
    assert_eq!(
        fixture.calls(),
        [lookup.clone(), heads_of("h-1"), lookup.clone()]
    );

    // PC5: the second lookup and the second read spend the one budget the first calls left.
    let lookup_of = |ms| Call::Chain(vec!["k".to_owned()], limit_ms(ms));
    let retried = |second_lookup_ms| {
        vec![
            chain(300, chain_to("h-1", "k", true)),
            Step {
                took: limit_ms(300),
                ..head_rows(vec![])
            },
            chain(second_lookup_ms, chain_to("h-2", "k", true)),
            head_rows(vec![head("h-2", 1)]),
        ]
    };
    fixture.script(retried(0));
    let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(read["outcome"], "content", "{read}");
    assert_eq!(
        fixture.calls(),
        [
            lookup_of(1000),
            Call::Heads(vec!["h-1".to_owned()], None, limit_ms(700)),
            lookup_of(400),
            Call::Heads(vec!["h-2".to_owned()], None, limit_ms(400)),
        ]
    );
    let mut script = retried(400);
    script.pop();
    fixture.script(script);
    let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(
        read,
        word("unavailable"),
        "a second lookup that outlasts the budget"
    );
    fixture.calls();
}

/// PC4, PC5: Read answers `unavailable` for a lookup that passes its bounds, a daemon lost at any of its calls
/// (the lookups, the head's read and the moved head's read), a call the daemon fails, an answer that holds no
/// page or chain, a head's page that is truncated and holds no row or that a read of one id cannot give (a row of
/// another id alone or beside the head's, two rows of the head, a truncated page of other ids), a chain state the
/// gateway does not know, and a budget that ends; each call takes what is left of
/// the budget as its limit, and no call is sent with no time left.
#[tokio::test]
async fn a_read_that_cannot_answer_is_unavailable() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let unavailable = word("unavailable");
    let resolved = || chain(0, chain_to("h-1", "k", true));
    let not_available = Some(json!({"state": {"kind": "unavailable", "reason": "store"}}));
    let scripts = [
        vec![chain(0, chain_state("unresolved"))],
        vec![chain(0, chain_state("pending"))],
        vec![lost(Kind::Chain)],
        vec![chain(0, None)],
        vec![chain(0, not_available.clone())],
        vec![chain(0, chains(&["a", "b"]))],
        vec![resolved(), heads_page(&[], true)],
        vec![resolved(), head_rows(vec![head("other", 1)])],
        vec![
            resolved(),
            head_rows(vec![head("h-1", 1), head("other", 1)]),
        ],
        vec![
            resolved(),
            head_rows(vec![head("other", 1), head("h-1", 1)]),
        ],
        vec![resolved(), head_rows(vec![head("h-1", 1), head("h-1", 1)])],
        vec![
            resolved(),
            head_page(vec![head("other-1", 1), head("other-2", 1)], true),
        ],
        vec![
            resolved(),
            head_rows(vec![]),
            chain(0, chain_to("h-2", "k", true)),
            head_rows(vec![head("h-1", 1)]),
        ],
        vec![
            resolved(),
            head_rows(vec![]),
            chain(0, chain_to("h-2", "k", true)),
            heads_page(&[], true),
        ],
        vec![resolved(), lost(Kind::Heads)],
        vec![resolved(), heads_failed()],
        vec![
            resolved(),
            Step {
                body: not_available,
                asks: None,
                ..heads(0, &[])
            },
        ],
        vec![resolved(), head_rows(vec![]), lost(Kind::Chain)],
        vec![
            resolved(),
            head_rows(vec![]),
            chain(0, chain_to("h-2", "k", true)),
            lost(Kind::Heads),
        ],
        vec![
            resolved(),
            head_rows(vec![]),
            chain(0, chain_to("h-2", "k", true)),
            head_rows(vec![]),
            lost(Kind::Chain),
        ],
        vec![
            resolved(),
            head_rows(vec![]),
            chain(0, chain_state("unresolved")),
        ],
    ];
    for (index, script) in scripts.into_iter().enumerate() {
        let calls = script.len();
        fixture.script(script);
        let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
        assert_eq!(read, unavailable, "script {index}");
        assert_eq!(fixture.calls().len(), calls, "script {index}");
    }

    fixture.script(vec![
        chain(400, chain_to("h-1", "k", true)),
        head_rows(vec![head("h-1", 1)]),
    ]);
    let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(read["outcome"], "content");
    assert_eq!(
        fixture.calls(),
        [
            Call::Chain(vec!["k".to_owned()], limit_ms(1000)),
            Call::Heads(vec!["h-1".to_owned()], None, limit_ms(600)),
        ],
        "the read gets what the lookup left"
    );
    fixture.script(vec![chain(1000, chain_to("h-1", "k", true))]);
    let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(read, unavailable, "a lookup that outlasts the budget");
    fixture.calls();
    fixture.script(vec![
        chain(400, chain_to("h-1", "k", true)),
        Step {
            took: limit_ms(600),
            ..head_rows(vec![head("h-1", 1)])
        },
    ]);
    let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(read, unavailable, "a read that outlasts the budget");
    fixture.calls();

    // The clock moves 1 ms at each reading, and Read reads it at its receipt, before each call and behind each
    // answer. A head's answer that arrives inside its limit and leaves the clock at the deadline answers
    // `unavailable`; one millisecond sooner it answers content. The calls' limits show that each answer arrived
    // in time, so the outcome is the final check's and not a failed call's.
    fixture
        .double
        .clock
        .tick_ns
        .store(1_000_000, Ordering::SeqCst);
    for (head_ms, outcome) in [(595, "unavailable"), (594, "content")] {
        fixture.script(vec![
            chain(400, chain_to("h-1", "k", true)),
            Step {
                took: limit_ms(head_ms),
                ..head_rows(vec![head("h-1", 1)])
            },
        ]);
        let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
        assert_eq!(
            read["outcome"], outcome,
            "a head's answer after {head_ms} ms"
        );
        assert_eq!(
            fixture.calls(),
            [
                Call::Chain(vec!["k".to_owned()], limit_ms(999)),
                Call::Heads(vec!["h-1".to_owned()], None, limit_ms(597)),
            ],
            "the head's answer arrived inside its limit"
        );
    }
    // The same holds for an answer the lookup alone decides: `missing` is no answer at the deadline.
    for (lookup_ms, outcome) in [(997, "unavailable"), (996, "missing")] {
        fixture.script(vec![chain(lookup_ms, chain_state("absent"))]);
        let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
        assert_eq!(
            read,
            word(outcome),
            "a lookup's answer after {lookup_ms} ms"
        );
        assert_eq!(
            fixture.calls(),
            [Call::Chain(vec!["k".to_owned()], limit_ms(999))],
            "the lookup's answer arrived inside its limit"
        );
    }
    fixture.double.clock.tick_ns.store(0, Ordering::SeqCst);

    let at = fixture.double.clock.now() - limit_ms(1000);
    let answer: ReadAnswer = fixture
        .gateway
        .read(&read_request(&handle, "k", 1, 1000), at)
        .await;
    assert_eq!(serde_json::to_value(&answer).unwrap(), unavailable);
    assert_eq!(fixture.calls(), [], "no call is sent with no time left");
}

/// The tip read determines the result's mark even when the scanned row carries a different mark.
#[tokio::test]
async fn a_result_carries_the_mark_served_at_the_tip() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let ids = ["m-2", "m-1"];
    let mut served = heads(0, &ids);
    served.body.as_mut().unwrap()["rows"][0] = unlabeled(memory(50, "m-2", "the head"));
    let scanned = vec![
        memory(2, "m-2", "alpha"),
        unlabeled(memory(1, "m-1", "alpha")),
    ];
    fixture.script(vec![read(0, page(scanned, false)), lookup(0, &ids), served]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    let plain = json!({"source": "memory", "key": "first-m-2", "revision": 1});
    assert_eq!(found, answer(vec![plain, result("m-1")], complete()));
}

/// Only scanned rows within the byte bounds for source kind, lineage and text fields count toward the result
/// limit, and a head row past a bound leaves its result out with `read_interrupted`.
#[tokio::test]
async fn rows_past_the_contract_bounds_are_no_result() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let object = |seq, id, member: &str, bytes: usize| {
        let mut row = memory(seq, id, "alpha");
        row["object"][member] = json!("x".repeat(bytes));
        row
    };
    let long = format!("alpha {}", "x".repeat(MAX_TEXT_FIELD_BYTES));
    let long_rationale = with_rationale(memory(6, "m-6", "alpha"), &long);
    let mut long_category = memory(6, "m-6a", "alpha");
    long_category["decision"]["decision_kind"] = json!(long);
    let mut within = object(5, "m-5", "source_id", MAX_LINEAGE_BYTES);
    within["object"]["source_kind"] = json!("x".repeat(MAX_SOURCE_KIND_BYTES));
    let rows = vec![
        object(9, "m-9", "source_id", MAX_LINEAGE_BYTES + 1),
        object(8, "m-8", "source_kind", MAX_SOURCE_KIND_BYTES + 1),
        memory(7, "m-7", &long),
        long_rationale,
        long_category,
        within,
    ];
    fixture.script(vec![
        read(0, page(rows.clone(), false)),
        lookup(0, &["m-5"]),
        heads(0, &["m-5"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 1, 1000)).await;
    assert_eq!(found, answer(vec![result("m-5")], complete()));

    let other_revision = row(50, "m-5", "memory", Some(("DECISION", "alpha")), 2);
    for head in [
        object(50, "m-5", "source_id", MAX_LINEAGE_BYTES + 1),
        other_revision,
    ] {
        let mut past = heads(0, &["m-5"]);
        past.body.as_mut().unwrap()["rows"][0] = head;
        fixture.script(vec![
            read(0, page(rows.clone(), false)),
            lookup(0, &["m-5"]),
            past,
        ]);
        let found = fixture.find(&find_request(&handle, "alpha", 1, 1000)).await;
        assert_eq!(found, answer(vec![], partial("read_interrupted")));
    }
}

/// If the reserved path appears while the gateway opens an unmapped route, the gateway returns
/// `reserved_path_present` and stays unbound.
#[tokio::test]
async fn a_reserved_path_that_appears_during_the_open_refuses_the_bind() {
    let mut fixture = Fixture::new();
    let probe = fixture._scratch.path().join("no-reserved-path");
    *fixture.double.reserve_on_open.lock().unwrap() = Some(probe.clone());
    let request = bind_request("b-1", &[1], "ws-alpha", "p-1");
    let refused = serde_json::to_value(fixture.gateway.bind(&request).await).unwrap();
    let expected = json!({"request_id": "b-1", "refusal": "reserved_path_present"});
    assert_eq!(refused, expected);
    *fixture.double.reserve_on_open.lock().unwrap() = None;
    std::fs::remove_dir(&probe).unwrap();
    fixture.bind(&request).await;
    assert_eq!(fixture.calls(), [Call::Open, Call::Open]);
}

/// A daemon answer that breaks the scan's rules is no answer: an object id read twice in one scan fails its page
/// (C30); a read of the heads that serves an id twice or one it was not asked for, or that stands at a state older
/// than the scan's, fails (C52, C51); a body that arrives after the budget ended counts as none, so a late first page
/// is `unavailable` (C38); and a second chain lookup that outlasts the budget answers `deadline` (C44).
#[tokio::test]
async fn answers_that_break_the_scans_rules_are_no_answers() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let first = || read(0, page(vec![memory(9, "m-9", "alpha")], true));
    fixture.script(vec![
        first(),
        read(0, page(vec![memory(5, "m-9", "alpha")], false)),
        lookup(0, &["m-9"]),
        heads(0, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-9")], partial("read_interrupted")),
        "an id read twice"
    );
    fixture.calls();

    let one = || read(0, page(vec![memory(9, "m-9", "alpha")], false));
    let twice = edited(vec![memory(50, "m-9", "h"), memory(50, "m-9", "h")], |_| ());
    let stranger = edited(vec![memory(50, "m-9", "h"), memory(50, "m-8", "h")], |_| ());
    let older = edited(vec![memory(50, "m-9", "h")], |body| {
        body["known_as_of"] = json!(80)
    });
    for (why, heads_body) in [("twice", twice), ("not asked", stranger), ("older", older)] {
        let mut heads_step = heads(0, &["m-9"]);
        heads_step.body = heads_body;
        fixture.script(vec![one(), lookup(0, &["m-9"]), heads_step]);
        let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
        assert_eq!(
            found,
            answer(vec![], partial("read_interrupted")),
            "a head {why}"
        );
        fixture.calls();
    }

    fixture.script(vec![late(one())]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(
        found,
        answer(vec![], outcome("unavailable")),
        "a late first page"
    );
    fixture.calls();

    let busy = vec![memory(9, "busy", "alpha")];
    let mut retry = lookup(0, &["busy"]);
    retry.took = Duration::from_millis(5_000);
    fixture.script(vec![
        read(0, page(busy, false)),
        chain(0, chains(&["unresolved"])),
        retry,
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(
        found,
        answer(vec![], partial("deadline")),
        "a retry past the budget"
    );
}
