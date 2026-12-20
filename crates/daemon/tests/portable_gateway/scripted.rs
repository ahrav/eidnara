//! Find against a scripted double of the gateway's seam to the daemon, with a clock of the test's own: the gaps a
//! fault or a slow call makes, `unavailable`, `denied` with no daemon call, and what the answer holds.
//!
//! The double implements the seam's three methods, a route's open, a read and a chain lookup, and nothing else;
//! Find is generic over the seam, so it cannot reach the daemon by another method. Each call must be the next one
//! the test scripted, so a serving path that sends a call the script does not order, a second chain lookup or a
//! read after the scan should stop among them, fails its test. Pages and chains are written in the daemon's wire
//! shape, with members Find does not use, so the double exercises the gateway's decoding too.

use std::collections::{HashMap, VecDeque};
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
/// as work that reads the clock between its steps takes time; `after_next_ns` passes once, right after the next
/// reading.
#[derive(Clone)]
struct Clock {
    start: Instant,
    elapsed_ns: Arc<AtomicU64>,
    tick_ns: Arc<AtomicU64>,
    after_next_ns: Arc<AtomicU64>,
}

impl Clock {
    fn now(&self) -> Instant {
        let passes =
            self.tick_ns.load(Ordering::SeqCst) + self.after_next_ns.swap(0, Ordering::SeqCst);
        self.start + Duration::from_nanos(self.elapsed_ns.fetch_add(passes, Ordering::SeqCst))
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

/// When a scripted answer reaches the gateway, against the call's time limit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum When {
    /// After the step's `took`, where that is within the limit.
    InTime,
    /// Whole, but only once the limit has passed.
    Late,
    /// At once, and the whole limit passes right after the gateway's next clock reading, as its work on an answer
    /// it read in time takes time.
    JustInTime,
}

/// One scripted answer: the call it answers, the time it takes, and its body, or `None` for a call the daemon
/// answers with an error while the connection stands. A call that takes its whole limit or more gets no answer
/// when its limit ends, as the internal client's does, and a call of a step that `lost` holds gets none because its
/// connection ended, after the step's time or at the limit. `asks` holds the ids the call must name.
struct Step {
    kind: Kind,
    took: Duration,
    body: Option<Value>,
    lost: bool,
    asks: Option<Vec<String>>,
    when: When,
}

impl Step {
    /// The same step, answering a call for `ids` alone.
    fn asking(mut self, ids: &[&str]) -> Self {
        self.asks = Some(head_ids(ids));
        self
    }
}

/// A call of `kind` on a connection that ends: it gets no answer, with time left.
fn lost(kind: Kind) -> Step {
    Step {
        kind,
        took: Duration::ZERO,
        body: None,
        lost: true,
        asks: None,
        when: When::InTime,
    }
}

fn read(took_ms: u64, body: Option<Value>) -> Step {
    Step {
        kind: Kind::Read,
        took: Duration::from_millis(took_ms),
        body,
        lost: false,
        asks: None,
        when: When::InTime,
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

/// The creating commit of a scripted head row that stands for the one the scan served for the row's id: the double
/// puts that commit in its place, as the daemon serves an object with one creating commit at every state.
const SCANNED: i64 = -1;

fn heads(took_ms: u64, ids: &[&str]) -> Step {
    let asks: Vec<&str> = ids
        .iter()
        .copied()
        .filter(|id| !UNKEYED.contains(id))
        .collect();
    let rows = asks
        .iter()
        .filter(|id| **id != "hidden")
        .map(|id| memory(SCANNED, id, "the head"))
        .collect();
    Step {
        kind: Kind::Heads,
        took: Duration::from_millis(took_ms),
        body: page(rows, false),
        lost: false,
        asks: Some(head_ids(&asks)),
        when: When::InTime,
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
        when: When::Late,
        ..step
    }
}

/// `step` answered at once, with the budget ending right after the gateway's next clock reading.
fn just_in_time(step: Step) -> Step {
    Step {
        when: When::JustInTime,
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
        when: When::InTime,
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
    /// The creating commit a scan's pages first served each object id with, since the scan's first page.
    scanned: HashMap<String, Value>,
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
        let mut step = script
            .steps
            .pop_front()
            .unwrap_or_else(|| panic!("the script orders no call here: {call:?}"));
        assert_eq!(step.kind, kind, "the script orders another call: {call:?}");
        if let (Some(asks), Call::Chain(ids, _) | Call::Heads(ids, _, _)) = (&step.asks, &call) {
            assert_eq!(asks, ids, "the script answers other ids: {call:?}");
        }
        if call == Call::Read(None, limit) {
            script.scanned.clear();
        }
        let rows = step
            .body
            .as_mut()
            .and_then(|body| body.get_mut("rows"))
            .and_then(Value::as_array_mut);
        for row in rows.into_iter().flatten() {
            let Some(id) = row["object"]["object_id"].as_str().map(str::to_owned) else {
                continue;
            };
            let seq = &mut row["object"]["created_commit_seq"];
            if kind == Kind::Read {
                script.scanned.entry(id).or_insert_with(|| seq.clone());
            } else if *seq == json!(SCANNED) {
                *seq = script.scanned.get(&id).cloned().unwrap_or(json!(SCANNED));
            }
        }
        match step.when {
            When::Late => {
                self.clock.pass(limit + Duration::from_nanos(1));
                return Ok(serde_json::to_vec(&step.body.unwrap()).unwrap());
            }
            When::JustInTime => {
                let rest = u64::try_from(limit.as_nanos()).unwrap();
                self.clock.after_next_ns.store(rest, Ordering::SeqCst);
            }
            When::InTime => {}
        }
        self.clock.pass(step.took.min(limit));
        if step.lost {
            return Err(CallFailed::Unanswered);
        }
        if step.took >= limit {
            return Err(CallFailed::Answered);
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
            after_next_ns: Arc::default(),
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
        id if id.starts_with("self") => id.to_owned(),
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
/// row read, also where the next row is of that row's commit; Find keeps the memory decisions, leaves out an
/// expired rejected approach, whose expiry its summary alone names, a row of another domain,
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
        SCANNED,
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
                    memory(76, "n-76", "gamma"),
                    with_rationale(memory(72, "m-72", "alpha"), "beta"),
                    with_rationale(memory(71, "m-71", "beta, the alp"), "ha"),
                    memory(70, "m-70", "alpha"),
                    with_rationale(
                        rejected(65, "x-65", "alpha beta", NOW_MS),
                        "a line with no label",
                    ),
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
    // PC5: the no-term answer is decided when the terms are read, `complete` while one nanosecond of the budget
    // is left and `unavailable` once it is spent, with no call either way.
    let at = fixture.double.clock.now();
    fixture
        .double
        .clock
        .pass(limit_ms(1000) - Duration::from_nanos(1));
    for (passes_ns, report) in [(0, complete()), (1, outcome("unavailable"))] {
        fixture.double.clock.pass(Duration::from_nanos(passes_ns));
        for query in ["", "  ...  "] {
            let request = find_request(&handle, query, 5, 1000);
            let found = fixture.find_at(&request, at).await;
            assert_eq!(found, answer(vec![], report.clone()), "{query:?}");
            assert_eq!(fixture.calls(), [], "{query:?}");
        }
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

/// S4: a gateway that is given no scan bound has the default one. It ranks 131,072 rows of the binding's memory,
/// which fill sixteen pages of the daemon's read here, and the next row ends its scan with `scan_bound`.
#[tokio::test]
async fn a_gateway_given_no_bound_scans_131072_rows() {
    let mut fixture = Fixture::new();
    let handle = fixture
        .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
        .await;
    let pages = (0..17_i64).map(|at| {
        let newest = 131_073 - at * 8_192;
        let seqs = ((newest - 8_191).max(1)..=newest).rev();
        let rows = seqs.map(|seq| memory(seq, &format!("m-{seq}"), "gamma"));
        let body = edited(rows.collect(), |body| {
            body["known_as_of"] = json!(200_000);
            body["truncated"] = json!(at < 16);
        });
        read(0, body)
    });
    fixture.script(pages.collect());
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], partial("scan_bound")));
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
    // A row of the binding's memory spends the bound whether or not it matches the query or has expired, and so
    // does one whose own object id is past a key's length; the bound it meets is the first cause, ahead of its own.
    for spent in [
        memory(9, "m-9", "gamma"),
        rejected(9, "x-9", "alpha", NOW_MS),
        memory(9, &"i".repeat(513), "alpha"),
    ] {
        let (fixture, handle) = Fixture::bound(1).await;
        let rows = vec![spent, memory(8, "m-8", "alpha")];
        fixture.script(vec![read(0, page(rows, false))]);
        let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
        assert_eq!(found, answer(vec![], partial("scan_bound")));
    }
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

    // A connection that ends as the budget ends is answered by the deadline's rule, not as a lost daemon.
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    let ending = Step {
        took: limit_ms(1000),
        ..lost(Kind::Read)
    };
    let first = read(0, page(vec![memory(9, "m-9", "alpha")], true));
    fixture.script(vec![first, ending]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], partial("deadline")));

    // The bound counts the binding's memory alone: a store of rows that are not memory is read until the budget
    // ends, and the bound does not stop that scan.
    let (fixture, handle) = Fixture::bound(1).await;
    let others = |seq: i64| {
        let other = row(
            seq,
            &format!("o-{seq}"),
            "other",
            Some(("DECISION", "alpha")),
            1,
        );
        read(400, page(vec![other], true))
    };
    fixture.script(vec![others(9), others(8), others(7)]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], partial("deadline")));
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
        // An id twice in one page, and a page that repeats an id beside a row that would rank first.
        page(
            vec![memory(8, "m-8", "alpha"), memory(7, "m-8", "alpha")],
            false,
        ),
        page(
            vec![memory(8, "m-8", "alpha alpha"), memory(7, "m-9", "alpha")],
            false,
        ),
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

/// K10, FD3: a lookup's row total counts the ids asked beside an id, so the ids it answers `unresolved` behind its
/// first id are asked again in a request of their own, and again while one of them stands behind another; the first
/// id of a request had the whole total, so its `unresolved` is final and is not asked again. A row still
/// `unresolved`, or `absent`, is left out, and its place is not filled from below the limit; coverage is `partial`
/// with `read_interrupted`. A first lookup that fails, or answers another count of entries, leaves out every row,
/// and a later one that fails leaves out the rows it asked for. A further lookup is sent only while twice the
/// longest lookup's time is left. The first cause met stays: a scan's own gap, and a row the first lookup left out
/// ahead of a later lookup that outlasts the budget.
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
        heads(0, &["unresolved", "m-3", "absent"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-3")], partial("read_interrupted"))
    );
    assert_eq!(fixture.calls().len(), 3, "a first id is not asked again");

    // Ids the row total left unresolved behind another id resolve when asked again, a request at a time, as the
    // daemon answers: unresolved from the id that passed the total to the request's end.
    let stacked = ["m-4", "a-3", "b-2", "c-1"];
    let stack = || {
        let seqs = (1..=4_i64).rev();
        let rows = stacked.iter().zip(seqs);
        rows.map(|(id, seq)| memory(seq, id, "alpha")).collect()
    };
    let total_spent = || {
        let entries = ["m-4", "unresolved", "unresolved", "unresolved"];
        chain(0, chains(&entries)).asking(&stacked)
    };
    fixture.script(vec![
        read(0, page(stack(), false)),
        total_spent(),
        chain(0, chains(&["a-3", "unresolved", "unresolved"])).asking(&stacked[1..]),
        chain(0, chains(&["b-2", "c-1"])).asking(&stacked[2..]),
        heads(0, &stacked),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 4, 1000)).await;
    assert_eq!(found, answer(stacked.map(result).to_vec(), complete()));
    fixture.calls();

    // An id unresolved as the first id of a later request is final too, and the id behind it is asked alone.
    fixture.script(vec![
        read(0, page(stack(), false)),
        total_spent(),
        chain(0, chains(&["unresolved", "unresolved", "c-1"])).asking(&stacked[1..]),
        chain(0, chains(&["unresolved"])).asking(&stacked[2..3]),
        heads(0, &["m-4", "c-1"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 4, 1000)).await;
    let results = vec![result("m-4"), result("c-1")];
    assert_eq!(found, answer(results, partial("read_interrupted")));
    fixture.calls();

    // A second lookup the daemon fails leaves out the rows it asked for alone.
    let busy = || vec![memory(4, "m-4", "alpha"), memory(3, "busy", "alpha")];
    let first = || chain(0, chains(&["m-4", "unresolved"])).asking(&["m-4", "busy"]);
    let only_first = answer(vec![result("m-4")], partial("read_interrupted"));
    fixture.script(vec![
        read(0, page(busy(), false)),
        first(),
        chain(0, None).asking(&["busy"]),
        heads(0, &["m-4"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, only_first);
    fixture.calls();

    // A first lookup of 400 ms leaves 600 ms, less than twice its time: no second lookup is sent, and the row the
    // first resolved is answered. One of 300 ms leaves 700 ms, and the second is sent.
    let slow = |took_ms| Step {
        took: limit_ms(took_ms),
        ..first()
    };
    fixture.script(vec![
        read(0, page(busy(), false)),
        slow(400),
        heads(0, &["m-4"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, only_first);
    fixture.calls();
    fixture.script(vec![
        read(0, page(busy(), false)),
        slow(300),
        lookup(0, &["busy"]),
        heads(0, &["m-4", "busy"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    let both = vec![result("m-4"), result("busy")];
    assert_eq!(found, answer(both, complete()));
    fixture.calls();
    // The reserve is the longest lookup's time: after one of 300 ms, a second of 101 ms leaves 599 ms, and no third
    // lookup is sent. A first lookup read just in time leaves no time for a second: the budget's end is the cause.
    let trio = ["m-4", "busy", "b-2"];
    let mut three = busy();
    three.push(memory(2, "b-2", "alpha"));
    let second = chain(0, chains(&["busy", "unresolved"])).asking(&trio[1..]);
    let first_of_three = chain(0, chains(&["m-4", "unresolved", "unresolved"])).asking(&trio);
    fixture.script(vec![
        read(0, page(three, false)),
        Step {
            took: limit_ms(300),
            ..first_of_three
        },
        Step {
            took: limit_ms(101),
            ..second
        },
        heads(0, &["m-4", "busy"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    let both = vec![result("m-4"), result("busy")];
    assert_eq!(found, answer(both, partial("read_interrupted")));
    fixture.calls();
    fixture.script(vec![read(0, page(busy(), false)), just_in_time(first())]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], partial("deadline")));
    fixture.calls();

    // A second lookup that outlasts the budget answers `deadline` and no result; where the first lookup had
    // already left a row out, that first cause stays.
    let outlasting = || Step {
        took: limit_ms(5_000),
        ..lookup(0, &["busy"])
    };
    fixture.script(vec![read(0, page(busy(), false)), first(), outlasting()]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], partial("deadline")));
    fixture.calls();
    let mut with_absent = busy();
    with_absent.insert(0, memory(5, "absent", "alpha"));
    let asked = ["absent", "m-4", "busy"];
    fixture.script(vec![
        read(0, page(with_absent, false)),
        chain(0, chains(&["absent", "m-4", "unresolved"])).asking(&asked),
        outlasting(),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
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

    // A first lookup that gives no entries, fewer or more entries than ids, or a state that is not available
    // leaves out every row, also where the entries it holds are right for the rows they stand beside.
    let pair = || vec![memory(3, "m-3", "alpha"), memory(1, "m-1", "alpha")];
    let unavailable = Some(json!({"state": {"kind": "unavailable", "reason": "store_busy"}}));
    let mut refused = chains(&["m-3", "m-1"]);
    refused.as_mut().unwrap()["state"]["kind"] = json!("unavailable");
    let longer = chains(&["m-3", "m-1", "m-1"]);
    for lookup in [None, chains(&["m-3"]), longer, unavailable, refused] {
        let failed = chain(0, lookup.clone()).asking(&["m-3", "m-1"]);
        fixture.script(vec![read(0, page(pair(), false)), failed]);
        let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
        assert_eq!(
            found,
            answer(vec![], partial("read_interrupted")),
            "{lookup:?}"
        );
        fixture.calls();
    }

    let (fixture, handle) = Fixture::bound(1).await;
    let failed = chain(0, None).asking(&["unresolved"]);
    fixture.script(vec![read(0, page(rows(), true)), failed]);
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
    // A page of more rows than the read route serves in one is no page; a page of exactly that many is one.
    let sized = |count: i64| {
        let rows = (0..count).rev();
        let rows = rows.map(|seq| row(seq, &format!("e-{seq}"), "memory", None, 1));
        read(
            0,
            edited(rows.collect(), |body| body["known_as_of"] = json!(count)),
        )
    };
    fixture.script(vec![sized(8_193)]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], outcome("unavailable")));
    fixture.script(vec![sized(8_192)]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], complete()));
    fixture.calls();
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
        heads_failed().asking(&["m-3"]),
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
/// are read again, by id and in whatever order the answers serve them, as long as the answers need, at the state
/// the first answer of the heads stands at, which may be past the scan's; only heads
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
    // The tip stands at 93, past the scan's snapshot of 90: later reads are pinned to the first heads answer.
    let tip = |mut step: Step| {
        step.body.as_mut().unwrap()["known_as_of"] = json!(93);
        step
    };
    fixture.script(vec![
        read(0, page(rows(), false)),
        lookup(0, &ids),
        tip(heads_page(&["m-1"], true).asking(&ids)),
        tip(heads_page(&["m-3"], true).asking(&["m-3", "m-2"])),
        tip(heads_page(&["m-2"], false).asking(&["m-2"])),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    let results: Vec<Value> = ids.iter().map(|id| result(id)).collect();
    assert_eq!(found, answer(results.clone(), complete()));
    let calls = fixture.calls();
    assert_eq!(calls[2], Call::Heads(head_ids(&ids), None, limit_ms(1000)));
    assert_eq!(
        calls[3],
        Call::Heads(head_ids(&["m-3", "m-2"]), Some(93), limit_ms(1000))
    );
    assert_eq!(
        calls[4],
        Call::Heads(head_ids(&["m-2"]), Some(93), limit_ms(1000))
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
        heads_page(&["m-3"], true).asking(&ids),
        heads_failed().asking(&["m-2", "m-1"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
    fixture.calls();
    let mut elsewhere = heads_page(&["m-2", "m-1"], false).asking(&["m-2", "m-1"]);
    elsewhere.body.as_mut().unwrap()["known_as_of"] = json!(91);
    fixture.script(vec![
        read(0, page(rows(), false)),
        lookup(0, &ids),
        heads_page(&["m-3"], true).asking(&ids),
        elsewhere,
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(
        found,
        answer(vec![], partial("read_interrupted")),
        "another snapshot"
    );
    fixture.calls();
    let mut past = heads_page(&["m-3"], true).asking(&ids);
    past.body.as_mut().unwrap()["rows"][0]["object"]["source_revision"] = json!(2);
    let rest = heads_page(&["m-2", "m-1"], false).asking(&["m-2", "m-1"]);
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
    let mut past = heads_page(&["m-3"], true).asking(&ids);
    past.body.as_mut().unwrap()["rows"][0]["object"]["source_revision"] = json!(2);
    let mut late = heads_page(&["m-2", "m-1"], false).asking(&["m-2", "m-1"]);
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
        heads_page(&["m-3"], true).asking(&ids),
        heads_page(&[], true).asking(&["m-2", "m-1"]),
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
    // A page that holds an id twice, once as a row the contract leaves out and once as a row it serves.
    let mut left_out = memory(9, "m-9", "alpha");
    left_out["visibility"] = json!("hidden");
    fixture.script(vec![read(
        0,
        page(vec![left_out, memory(8, "m-9", "alpha")], false),
    )]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], outcome("unavailable")), "an id twice");
    fixture.calls();

    let first = || read(0, page(vec![memory(9, "m-9", "alpha")], true));
    let last = || read(0, page(vec![memory(8, "m-8", "alpha")], false));
    let refused = || Some(json!({"state": {"kind": "invalid", "reason": "project_mismatch"}}));
    let both = ["m-9", "m-8"];
    let scripts = [
        vec![lost(Kind::Read)],
        vec![first(), lost(Kind::Read)],
        vec![first(), last(), lost(Kind::Chain).asking(&both)],
        vec![
            first(),
            last(),
            chain(0, chains(&["m-9", "unresolved"])).asking(&both),
            lost(Kind::Chain).asking(&["m-8"]),
        ],
        vec![
            first(),
            last(),
            lookup(0, &both),
            lost(Kind::Heads).asking(&both),
        ],
        vec![
            first(),
            last(),
            lookup(0, &both),
            heads_page(&["m-9"], true).asking(&both),
            lost(Kind::Heads).asking(&["m-8"]),
        ],
        vec![first(), read(0, refused())],
        vec![first(), last(), chain(0, refused()).asking(&both)],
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

/// The tip read determines the result's mark even when the scanned row carries a different mark, where the head's mark
/// and its `labeled` flag agree.
#[tokio::test]
async fn a_result_carries_the_mark_served_at_the_tip() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let ids = ["m-2", "m-1"];
    let mut served = heads(0, &ids);
    served.body.as_mut().unwrap()["rows"][0] = unlabeled(memory(SCANNED, "m-2", "the head"));
    let scanned = vec![
        memory(2, "m-2", "alpha"),
        unlabeled(memory(1, "m-1", "alpha")),
    ];
    fixture.script(vec![read(0, page(scanned, false)), lookup(0, &ids), served]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    let plain = json!({"source": "memory", "key": "first-m-2", "revision": 1});
    assert_eq!(found, answer(vec![plain, result("m-1")], complete()));
    fixture.calls();

    // A mark `labeled` with the flag unset is no row of the contract: the scanned row does not rank, and the head
    // leaves its result out.
    let contradicted = |seq, id, summary| {
        let mut row = memory(seq, id, summary);
        row["labeled"] = json!(false);
        row
    };
    let mut served = heads(0, &["m-2"]);
    served.body.as_mut().unwrap()["rows"][0] = contradicted(SCANNED, "m-2", "the head");
    let scanned = vec![contradicted(3, "m-3", "alpha"), memory(2, "m-2", "alpha")];
    fixture.script(vec![
        read(0, page(scanned, false)),
        lookup(0, &["m-2"]),
        served,
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
}

/// Only scanned rows the contract serves count toward the result limit: a row within the byte bounds for its source
/// kind, lineage and text fields, each a count of bytes that a row at the bound meets and a row one byte past it does
/// not, that the surface marks `visible` or `labeled` and whose class is `normal` or `sensitive`, so a mark or a class
/// the gateway does not know leaves the row out. A row whose own object id is one byte past a key's length may be the
/// head of a record whose key is within it: it ranks, and among the best `limit` it is left out with
/// `read_interrupted`, named in no lookup and no read, its place not filled from below; below the limit it changes
/// nothing. A head row that is not a row the contract serves, or is not the row the scan ranked, leaves its result out
/// with `read_interrupted`.
#[tokio::test]
async fn rows_past_the_contract_bounds_are_no_result() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let object = |seq, id: &str, member: &str, bytes: usize| {
        let mut row = memory(seq, id, "alpha");
        row["object"][member] = json!("x".repeat(bytes));
        row
    };
    // A text of two-byte characters behind `prefix`: at the bound in bytes, and about half of it in characters.
    let text = |prefix: &str| format!("{prefix}{}", "é".repeat((MAX_TEXT_FIELD_BYTES - 6) / 2));
    let (at_bound, past_bound) = (text("alpha "), text("alpha  "));
    assert_eq!(at_bound.len(), MAX_TEXT_FIELD_BYTES);
    let long_rationale = with_rationale(memory(6, "m-6", "alpha"), &past_bound);
    let mut long_category = memory(6, "m-6a", "alpha");
    long_category["decision"]["decision_kind"] = json!(past_bound);
    let mut within = object(5, "m-5", "source_id", MAX_LINEAGE_BYTES);
    within["object"]["source_kind"] = json!("x".repeat(MAX_SOURCE_KIND_BYTES));
    let mut hidden = memory(3, "m-3", "alpha");
    hidden["visibility"] = json!("hidden");
    let mut secret = memory(2, "m-2", "alpha");
    secret["object"]["sensitivity"] = json!("secret");
    let mut unknown_mark = memory(3, "m-3b", "alpha");
    unknown_mark["visibility"] = json!("shown");
    let mut unknown_class = memory(2, "m-2b", "alpha");
    unknown_class["object"]["sensitivity"] = json!("internal");
    let longest_id = format!("self{}", "i".repeat(508));
    let past_id = format!("{longest_id}i");
    let mut hidden_past_id = memory(2, &"n".repeat(513), "alpha");
    hidden_past_id["visibility"] = json!("hidden");
    let rows = vec![
        object(9, "m-9", "source_id", MAX_LINEAGE_BYTES + 1),
        object(8, "m-8", "source_kind", MAX_SOURCE_KIND_BYTES + 1),
        memory(7, "m-7", &past_bound),
        long_rationale,
        long_category,
        within,
        with_rationale(memory(4, "m-4", &at_bound), &at_bound),
        hidden,
        unknown_mark,
        secret,
        unknown_class,
        hidden_past_id,
        memory(1, &longest_id, "alpha"),
        memory(0, &past_id, "alpha"),
    ];
    let kept = ["m-5", "m-4", longest_id.as_str()];
    for (limit, report) in [(3, complete()), (4, partial("read_interrupted"))] {
        fixture.script(vec![
            read(0, page(rows.clone(), false)),
            lookup(0, &kept),
            heads(0, &kept),
        ]);
        let found = fixture
            .find(&find_request(&handle, "alpha", limit, 1000))
            .await;
        assert_eq!(found, answer(kept.map(result).to_vec(), report), "{limit}");
    }
    fixture.calls();
    let first = memory(9, &past_id, "alpha");
    fixture.script(vec![read(0, page(vec![first.clone()], false))]);
    let found = fixture.find(&find_request(&handle, "alpha", 1, 1000)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
    assert_eq!(fixture.calls().len(), 1, "the row is named in no call");
    let behind = [memory(8, "m-8", "alpha"), memory(7, "m-7", "alpha")];
    fixture.script(vec![
        read(0, page([vec![first], behind.to_vec()].concat(), false)),
        lookup(0, &["m-8"]),
        heads(0, &["m-8"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    let second = vec![result("m-8")];
    assert_eq!(found, answer(second, partial("read_interrupted")));

    let mut hidden_head = memory(SCANNED, "m-5", "alpha");
    hidden_head["visibility"] = json!("hidden");
    let mut secret_head = memory(SCANNED, "m-5", "alpha");
    secret_head["object"]["sensitivity"] = json!("secret");
    for head in [
        object(SCANNED, "m-5", "source_id", MAX_LINEAGE_BYTES + 1),
        row(SCANNED, "m-5", "memory", Some(("DECISION", "alpha")), 2),
        hidden_head,
        secret_head,
        // A row of another creating commit is not the row the scan ranked.
        memory(4, "m-5", "alpha"),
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

/// A read of the heads that serves an id twice or one it was not asked for, also among as many rows as ids, or that
/// stands at a state older than the scan's, is no answer, and a scan's page that holds an id twice is none either. PC5:
/// a body that arrives after the budget ended is none either, on every call, so a late first page is `unavailable` and
/// a late later body answers `deadline` with no result; and so does a budget that ends while the gateway works on an
/// answer it read in time.
#[tokio::test]
async fn answers_that_break_the_scans_rules_are_no_answers() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let both = ["m-9", "m-8"];
    let pair = || {
        let rows = vec![memory(9, "m-9", "alpha"), memory(8, "m-8", "alpha")];
        read(0, page(rows, false))
    };
    let twice = page(vec![memory(SCANNED, "m-9", "h"); 2], false);
    let stranger = vec![memory(SCANNED, "m-9", "h"), memory(7, "m-7", "h")];
    let asked = vec![memory(SCANNED, "m-9", "h"), memory(SCANNED, "m-8", "h")];
    let older = edited(asked, |body| body["known_as_of"] = json!(80));
    let broken = [
        ("twice", twice),
        ("not asked", page(stranger, false)),
        ("older", older),
    ];
    for (why, heads_body) in broken {
        let mut heads_step = heads(0, &both);
        heads_step.body = heads_body;
        fixture.script(vec![pair(), lookup(0, &both), heads_step]);
        let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
        assert_eq!(
            found,
            answer(vec![], partial("read_interrupted")),
            "a head {why}"
        );
        fixture.calls();
    }

    // A page that holds an id twice, once as a row the contract leaves out and once as a row it serves.
    let mut left_out = memory(9, "m-9", "alpha");
    left_out["visibility"] = json!("hidden");
    fixture.script(vec![read(
        0,
        page(vec![left_out, memory(8, "m-9", "alpha")], false),
    )]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], outcome("unavailable")), "an id twice");
    fixture.calls();

    let first = || read(0, page(vec![memory(9, "m-9", "alpha")], true));
    let last = || read(0, page(vec![memory(8, "m-8", "alpha")], false));
    let one = || read(0, page(vec![memory(9, "m-9", "alpha")], false));
    fixture.script(vec![late(one())]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(
        found,
        answer(vec![], outcome("unavailable")),
        "a late first page"
    );
    fixture.calls();
    let key = || lookup(0, &["m-9"]);
    let head = || heads(0, &["m-9"]);
    let ended = [
        vec![first(), late(last())],
        vec![one(), late(key())],
        vec![one(), key(), late(head())],
        vec![just_in_time(one())],
        vec![one(), just_in_time(key())],
        vec![one(), key(), just_in_time(head())],
    ];
    for (at, script) in ended.into_iter().enumerate() {
        fixture.script(script);
        let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
        assert_eq!(
            found,
            answer(vec![], partial("deadline")),
            "the budget ended in script {at}"
        );
        fixture.calls();
    }
}

/// PC4: every code the internal client retires or closes a connection with, and every code a call on an ended
/// route or connection gets, reads as a connection that ended, for which a Find answers `unavailable`; a call's own
/// failure reads as a standing connection. The retirement codes are read from the client's source, so one that the
/// gateway's list lacks fails here.
#[test]
fn every_code_the_client_ends_a_connection_with_reads_as_ended() {
    let source = include_str!("../../../host-runtime/src/client.rs");
    let production = source.split("\nmod tests {").next().unwrap();
    let mut codes = Vec::new();
    for call in ["retire(\"", "settle_all(\""] {
        let literals = production.split(call).skip(1);
        codes.extend(literals.map(|rest| rest.split('"').next().unwrap()));
    }
    assert!(codes.contains(&"eof") && codes.contains(&"owner_close"));
    // The codes a call gets on a route or a connection that ended before it was made, the client's and the host's,
    // and a daemon handler's for a call it ends on its route's cancellation.
    codes.extend([
        "connection_retired",
        "generation_retired",
        "client_closed",
        "route_not_live",
        "route_gone",
        "host.unknown_channel",
        "host.cancelled",
        "host.request_cancelled",
    ]);
    for code in codes {
        assert_eq!(CallFailed::of_code(code), CallFailed::Unanswered, "{code}");
    }
    let standing = [
        "deadline_expired",
        "host.server_busy",
        "writer_queue_full",
        "handler_failed",
    ];
    for code in standing {
        assert_eq!(CallFailed::of_code(code), CallFailed::Answered, "{code}");
    }
}
