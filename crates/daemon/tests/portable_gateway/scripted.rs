//! Find against a scripted double of the gateway's seam to the daemon, with a clock of the test's own: the gaps a
//! fault or a slow call makes, `unavailable`, `denied` with no daemon call, and what the answer holds.
//!
//! The double implements the seam's three methods, a route's open, a read and a chain lookup, and nothing else;
//! Find is generic over the seam, so it cannot reach the daemon by another method. Each call must be the next one
//! the test scripted, so a serving path that sends a call the script does not order, a second chain lookup or a
//! read after the scan should stop among them, fails its test. Pages and chains are written in the daemon's wire
//! shape, with members Find does not use, so the double exercises the gateway's decoding too.

use std::collections::VecDeque;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use portable_contract::{
    BindRequest, Candidate, FindAnswer, FindRequest, MAX_LINEAGE_BYTES, MAX_REVISION,
    MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES, REJECTED_APPROACH,
};
use portable_gateway::{CallFailed, Daemon, Gateway, GatewayConfig, Received, Rows, Unreachable};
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
        if step.took >= limit {
            self.clock.pass(limit);
            return Err(CallFailed::Answered);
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
/// rank order, with the revision it was read at. The first page and the answer's calls get what is left of the
/// one budget, and a later page what is left of the scan's time: the first page took 100 ms, so the answer's
/// calls, which no Find has measured, are held a quarter of that, 25 ms, and the second page has 875 ms. The
/// answer holds the results and one report alone, with no snapshot, score or count.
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
            Call::Read(Some((90, 76, "m-76".to_owned())), limit_ms(875)),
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

/// S4, FD3: the bound counts the rows of the binding's memory in serving order, and the first such row past it ends the scan with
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

/// PC5, FD3: one budget runs from the receive instant. A scan that the deadline ends answers `partial` with
/// `deadline` over the rows it read; a chain lookup that outlasts the budget answers `partial` with `deadline`
/// and no result, since no key could be read; nothing is sent once the budget has ended, and work stops there
/// with this one answer. A first page that outlasts the budget answers `unavailable`.
///
/// In the first Find the first page takes 300 ms of 500. No Find has measured the answer's calls, so they are
/// held a quarter of what the page took, 75 ms, and the scan's time ends at 425 ms. A later page needs the
/// longest page so far and a quarter over it, 375 ms, and the 125 ms the scan has left hold no such page: the
/// second page is not sent, and the chain lookup has the 200 ms of the budget. A gateway that sends a page while
/// the budget has time left asks for the second page here, and one that drops what a scan read at its deadline
/// answers no result.
#[tokio::test]
async fn a_budget_that_ends_after_a_page_is_partial_with_deadline() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    fixture.script(vec![
        read(300, page(vec![memory(9, "m-9", "alpha")], true)),
        lookup(50, &["m-9"]),
        heads(50, &["m-9"]),
    ]);
    let found = fixture
        .find(&find_request(&handle, "alpha beta", 2, 500))
        .await;
    assert_eq!(found, answer(vec![result("m-9")], partial("deadline")));
    assert_eq!(
        fixture.calls(),
        [
            Call::Read(None, limit_ms(500)),
            Call::Chain(head_ids(&["m-9"]), limit_ms(200)),
            Call::Heads(head_ids(&["m-9"]), None, limit_ms(150)),
        ]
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

/// PC5: a scan ends while the budget still holds the answer's calls, as this gateway's Finds measured them. The
/// gateway keeps their time as TCP keeps its retransmission timer: a first measurement sets the time and half of
/// it as the deviation, each later one moves the deviation a quarter of the way to its distance from the time,
/// and the calls are held the time and four deviations, a quarter of the time and 4 ms at least. A later page is
/// sent only where the scan's time left holds the longest page of the Find so far and a quarter over it.
///
/// The first Find measures: its two answer calls take 8 ms together, so the answer's calls are held
/// 8 + 4 x 4 = 24 ms from then on.
///
/// The second Find has 200 ms, so its scan's time ends at 176 ms. Its first two pages take 40 ms each, and a
/// page then needs 50 ms: the second page is sent with the 136 ms the scan has left and the third with 96 ms.
/// The third takes 48 ms, so a page needs 60 ms, and the 48 ms the scan has left hold none: the fourth is not
/// sent, though it holds `m-6`, which a whole read would rank second. The answer is the checked top of the three
/// pages read, `partial` with `deadline`, made with the 72 ms the budget has left.
///
/// The third Find's second page takes longer than the 140 ms the scan has left: its limit cuts it there, and the
/// Find answers the first page's row with `deadline` inside the 20 ms it held back, the answer's calls being
/// held 8 + 4 x 3 = 20 ms after two equal measurements.
///
/// The fourth Find has 50 ms, and its one page takes 40. The answer's calls, held 8 + 4 x 2.25 = 17 ms after
/// three equal measurements, are held half of the 10 ms the page left at most: the page's row is matched, and the
/// answer is made with the other half.
///
/// A gateway that sends each page with what is left of the budget gives the pages 160 ms and 120 ms; one that
/// asks no quarter over the longest page sends the fourth; one that holds back an eighth of the budget gives the
/// pages 135 ms and 95 ms; and one that holds the 17 ms back in the fourth Find matches no row there.
#[tokio::test]
async fn a_scan_ends_while_the_budget_holds_the_answers_calls_as_measured() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    fixture.script(vec![
        read(40, page(vec![memory(9, "m-9", "alpha")], false)),
        lookup(4, &["m-9"]),
        heads(4, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![result("m-9")], complete()));
    fixture.calls();

    fixture.script(vec![
        read(40, page(vec![memory(9, "m-9", "alpha")], true)),
        read(40, page(vec![memory(8, "m-8", "alpha beta")], true)),
        read(48, page(vec![memory(7, "m-7", "alpha")], true)),
        lookup(4, &["m-8", "m-9"]),
        heads(4, &["m-8", "m-9"]),
    ]);
    let found = fixture
        .find(&find_request(&handle, "alpha beta", 2, 200))
        .await;
    assert_eq!(
        found,
        answer(vec![result("m-8"), result("m-9")], partial("deadline"))
    );
    assert_eq!(
        fixture.calls(),
        [
            Call::Read(None, limit_ms(200)),
            Call::Read(Some((90, 9, "m-9".to_owned())), limit_ms(136)),
            Call::Read(Some((90, 8, "m-8".to_owned())), limit_ms(96)),
            Call::Chain(head_ids(&["m-8", "m-9"]), limit_ms(72)),
            Call::Heads(head_ids(&["m-8", "m-9"]), None, limit_ms(68)),
        ]
    );

    fixture.script(vec![
        read(40, page(vec![memory(9, "m-9", "alpha")], true)),
        read(150, page(vec![memory(8, "m-8", "alpha beta")], false)),
        lookup(4, &["m-9"]),
        heads(4, &["m-9"]),
    ]);
    let found = fixture
        .find(&find_request(&handle, "alpha beta", 2, 200))
        .await;
    assert_eq!(found, answer(vec![result("m-9")], partial("deadline")));
    assert_eq!(
        fixture.calls(),
        [
            Call::Read(None, limit_ms(200)),
            Call::Read(Some((90, 9, "m-9".to_owned())), limit_ms(140)),
            Call::Chain(head_ids(&["m-9"]), limit_ms(20)),
            Call::Heads(head_ids(&["m-9"]), None, limit_ms(16)),
        ]
    );

    fixture.script(vec![
        read(40, page(vec![memory(9, "m-9", "alpha")], false)),
        lookup(4, &["m-9"]),
        heads(4, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 50)).await;
    assert_eq!(found, answer(vec![result("m-9")], complete()));
    assert_eq!(
        fixture.calls(),
        [
            Call::Read(None, limit_ms(50)),
            Call::Chain(head_ids(&["m-9"]), limit_ms(10)),
            Call::Heads(head_ids(&["m-9"]), None, limit_ms(6)),
        ]
    );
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

/// PC5: the scan's time is read before each row is matched, so a page whose matching outlasts it stops there
/// with `deadline`, and the rows matched before are answered. The clock here moves one millisecond at each
/// reading, as matching takes time.
///
/// The first Find has 1,000 ms, matches the page whole and measures its answer's calls: three readings pass
/// between the asking and the answer, so the calls are held 3 + 4 x 1.5 = 9 ms from then on. The second Find has
/// 60 ms for the same page, so its scan's time ends at 51 ms: the page is asked for at the second reading, with
/// 58 ms, the 47th row is the first read at 51 ms, and the 46 rows matched before it hold the page's top. The
/// asking reads the clock at 52 and 53 ms, so the chain lookup has 6 ms and the read of the heads 5 ms.
///
/// A scan that drops what it matched when its time ends inside a page answers no result here.
#[tokio::test]
async fn matching_that_the_scans_time_ends_answers_the_rows_it_matched() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let rows: Vec<Value> = (1..=90)
        .rev()
        .map(|seq| memory(seq, &format!("m-{seq}"), "alpha"))
        .collect();
    let top = ["m-90", "m-89"];
    fixture
        .double
        .clock
        .tick_ns
        .store(1_000_000, Ordering::SeqCst);
    for (deadline_ms, report) in [(1000, complete()), (60, partial("deadline"))] {
        fixture.script(vec![
            read(0, page(rows.clone(), false)),
            lookup(0, &top),
            heads(0, &top),
        ]);
        let found = fixture
            .find(&find_request(&handle, "alpha", 2, deadline_ms))
            .await;
        assert_eq!(found, answer(vec![result("m-90"), result("m-89")], report));
    }
    let calls = fixture.calls();
    assert_eq!(
        calls[3..],
        [
            Call::Read(None, limit_ms(58)),
            Call::Chain(head_ids(&top), limit_ms(6)),
            Call::Heads(head_ids(&top), None, limit_ms(5)),
        ]
    );
}

/// PC5: an answer that is not made before the budget ends holds no result. The clock here moves one millisecond
/// at each reading, as matching takes time, and no Find has measured the answer's calls, so they are held a
/// quarter of what the page took, half a millisecond; the asking alone reads the clock more often than that. A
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
    let mut successor = heads(0, &["m-3"]);
    let served = successor.body.as_mut().unwrap()["rows"]
        .as_array_mut()
        .unwrap();
    served.push(memory(50, "moved-head", "beta"));
    fixture.script(vec![
        read(0, page(moved, false)),
        lookup(0, &["moved", "m-3"]),
        successor,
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
