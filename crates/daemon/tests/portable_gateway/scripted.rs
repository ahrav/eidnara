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
    BindRequest, Candidate, FindAnswer, FindRequest, MAX_REVISION, REJECTED_APPROACH, ReadAnswer,
    ReadRequest,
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
    Read(Option<(i64, i64, String)>, Duration),
    Chain(Vec<String>, Duration),
    /// The read at the tip of the heads of the results.
    Heads(Vec<String>, Duration),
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
}

/// A call of `kind` on a connection that ends: it gets no answer, with time left.
fn lost(kind: Kind) -> Step {
    Step {
        kind,
        took: Duration::ZERO,
        body: None,
        lost: true,
    }
}

fn read(took_ms: u64, body: Option<Value>) -> Step {
    Step {
        kind: Kind::Read,
        took: Duration::from_millis(took_ms),
        body,
        lost: false,
    }
}

/// The read of the heads of `ids` as [`chains`] names them, `head-<id>`, which serves each head but those that lead
/// to no key and those of the ids named `dead` or `hidden`.
fn heads(took_ms: u64, ids: &[&str]) -> Step {
    let unserved = [
        "absent",
        "unresolved",
        "no-key",
        "long-key",
        "dead",
        "hidden",
    ];
    let rows = ids
        .iter()
        .filter(|id| !unserved.contains(id))
        .map(|id| memory(50, &format!("head-{id}"), "the head"))
        .collect();
    Step {
        kind: Kind::Heads,
        took: Duration::from_millis(took_ms),
        body: page(rows, false),
        lost: false,
    }
}

/// A read of heads that serves the heads of `ids` and is `truncated` as given.
fn heads_page(ids: &[&str], truncated: bool) -> Step {
    Step {
        body: page(
            heads(0, ids).body.unwrap()["rows"]
                .as_array()
                .unwrap()
                .clone(),
            truncated,
        ),
        ..heads(0, &[])
    }
}

/// A read of heads that fails.
fn heads_failed() -> Step {
    Step {
        body: None,
        ..heads(0, &[])
    }
}

/// The ids `kernel.chain` names as the heads of `ids`.
fn head_ids(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| format!("head-{id}")).collect()
}

fn chain(took_ms: u64, body: Option<Value>) -> Step {
    Step {
        kind: Kind::Chain,
        took: Duration::from_millis(took_ms),
        body,
        lost: false,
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
        if step.took >= limit {
            self.clock.pass(limit);
            return Err(CallFailed::Unanswered);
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
                let next = (
                    next.as_of,
                    next.created_commit_seq,
                    next.object_id.to_owned(),
                );
                self.answer(Call::Read(Some(next), limit), Kind::Read, limit)
            }
            Rows::Objects(ids) => {
                let ids = ids.iter().map(|id| (*id).to_owned()).collect();
                self.answer(Call::Heads(ids, limit), Kind::Heads, limit)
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

/// A chain answer that names each id's own first id `first-<id>`, its head `head-<id>` and its head's first id
/// `head-first-<id>`; the ids `absent` and `unresolved` answer those states, `no-key` and `long-key` a first id
/// of 0 and 513 bytes, and `dead` a head that is not live.
fn chains(ids: &[&str]) -> Option<Value> {
    let chains: Vec<Value> = ids
        .iter()
        .map(|id| match *id {
            "absent" => json!({"state": "absent"}),
            "unresolved" => json!({"state": "unresolved"}),
            id => json!({
                "state": "resolved",
                "first_id": match id {
                    "no-key" => String::new(),
                    "long-key" => "k".repeat(513),
                    id => format!("first-{id}"),
                },
                "head_id": format!("head-{id}"),
                "head_first_id": format!("head-first-{id}"),
                "head_revision": 1,
                "head_live": id != "dead",
            }),
        })
        .collect();
    Some(json!({"chains": chains, "state": {"kind": "available"}}))
}

fn result(id: &str) -> Value {
    json!({"source": "memory", "key": format!("first-{id}"), "revision": 1, "label": "inferred"})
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
    let mut unlabeled = row(
        60,
        "m-60",
        "memory",
        Some(("DECISION", "alpha beta")),
        highest,
    );
    unlabeled["labeled"] = json!(false);
    let over_range = i64::try_from(MAX_REVISION + 1).unwrap();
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
                    unlabeled,
                ],
                false,
            ),
        ),
        chain(100, chains(&["m-80", "m-72", "x-64", "m-60"])),
        heads(0, &["m-80", "m-72", "x-64", "m-60"]),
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
            Call::Chain(
                ["m-80", "m-72", "x-64", "m-60"].map(str::to_owned).to_vec(),
                limit_ms(800)
            ),
            Call::Heads(head_ids(&["m-80", "m-72", "x-64", "m-60"]), limit_ms(700)),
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
}

/// S4, FD3: the bound counts the rows read. A scan that has read the bound's rows and has more to read stops with
/// `scan_bound`, also where it holds `limit` rows that match every term, and one such row lies on the page it
/// did not read; a scan that reaches the bound on its last page, or has not reached it, is `complete`.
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
        let keyed: &[&str] = if limit == 2 {
            &["m-9", "m-8"]
        } else {
            &["m-9"]
        };
        fixture.script(vec![first(), chain(0, chains(keyed)), heads(0, keyed)]);
        let found = fixture
            .find(&find_request(&handle, "alpha beta", limit, 1000))
            .await;
        let results = keyed.iter().map(|id| result(id)).collect();
        assert_eq!(found, answer(results, partial("scan_bound")), "{limit}");
        assert_eq!(fixture.calls().len(), 4, "one page read at limit {limit}");
    }
    let (fixture, handle) = Fixture::bound(3).await;
    fixture.script(vec![
        first(),
        read(0, page(vec![memory(7, "m-7", "alpha beta")], false)),
        chain(0, chains(&["m-9", "m-7"])),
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
        chain(0, chains(&["m-9"])),
        heads(0, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![result("m-9")], complete()));
    // The bound counts every row read, kept or not.
    let (fixture, handle) = Fixture::bound(2).await;
    let not_kept = row(8, "e-8", "memory", None, 1);
    fixture.script(vec![
        read(0, page(vec![memory(9, "m-9", "alpha"), not_kept], true)),
        chain(0, chains(&["m-9"])),
        heads(0, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![result("m-9")], partial("scan_bound")));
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
        chain(400, chains(&["m-9"])),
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
        Some(json!({"state": {"kind": "unavailable"}})),
    ];
    for second in failing {
        fixture.script(vec![
            read(0, page(vec![memory(9, "m-9", "alpha")], true)),
            read(0, second.clone()),
            chain(0, chains(&["m-9"])),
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
        chain(0, chains(&["unresolved", "m-3", "absent"])),
        chain(0, chains(&["unresolved"])),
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
        chain(0, chains(&["busy"])),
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
    let unkeyable = vec![
        memory(4, "no-key", "alpha"),
        memory(3, "long-key", "alpha"),
        memory(2, "m-2", "alpha"),
    ];
    fixture.script(vec![
        read(0, page(unkeyable, false)),
        chain(0, chains(&["no-key", "long-key", "m-2"])),
        heads(0, &["no-key", "long-key", "m-2"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-2")], partial("read_interrupted"))
    );
    fixture.calls();

    let unavailable = Some(json!({"state": {"kind": "unavailable"}}));
    for lookup in [None, chains(&["m-3"]), unavailable] {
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
    for first in [
        None,
        Some(json!({"state": {"kind": "available"}})),
        Some(json!({"state": {"kind": "unavailable"}})),
        Some(json!({})),
    ] {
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
        chain(0, chains(&["m-9"])),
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
}

/// K3: no source of this build takes `candidates`, so a Find that carries them is refused with
/// `malformed_request` before its handle is weighed, and nothing reaches the daemon.
#[tokio::test]
async fn a_find_with_candidates_is_malformed() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    for handle in [handle, "unknown".to_owned()] {
        let request = FindRequest {
            candidates: Some(vec![Candidate {
                source: "memory".to_owned(),
                key: "k".to_owned(),
                revision: 1,
                fields: vec!["alpha".to_owned()],
            }]),
            ..find_request(&handle, "alpha", 2, 1000)
        };
        assert_eq!(
            fixture.find(&request).await,
            json!({"request_id": "f-1", "refusal": "malformed_request"})
        );
        assert_eq!(fixture.calls(), []);
    }
}

/// FD2's order: among rows of one commit with as many terms, the lower object id in byte order ranks first.
#[tokio::test]
async fn equal_rows_of_one_commit_rank_by_their_object_ids() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.script(vec![
        read(
            0,
            page(
                vec![memory(5, "m-b", "alpha"), memory(5, "m-a", "alpha")],
                false,
            ),
        ),
        chain(0, chains(&["m-a"])),
        heads(0, &["m-a"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 1, 1000)).await;
    assert_eq!(found, answer(vec![result("m-a")], complete()));
}

/// PC5: the budget is read before each row is matched, so a page whose matching outlasts the budget stops
/// within it with `deadline`. The clock here moves one millisecond at each reading, as matching takes time; a
/// scan that read the clock only between calls would answer this page `complete`.
#[tokio::test]
async fn a_page_whose_matching_outlasts_the_budget_stops_with_deadline() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let rows = (0..100)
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
            memory(4, "dead", "alpha"),
            memory(3, "m-3", "alpha"),
            memory(2, "hidden", "alpha"),
            memory(1, "m-1", "alpha"),
        ]
    };
    fixture.script(vec![
        read(0, page(rows(), false)),
        chain(0, chains(&["dead", "m-3", "hidden"])),
        heads(0, &["m-3", "hidden"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-3")], partial("read_interrupted"))
    );
    let calls = fixture.calls();
    let asked = head_ids(&["m-3", "hidden"]);
    assert_eq!(
        calls[2],
        Call::Heads(asked, limit_ms(1000)),
        "a dead head is not read"
    );

    fixture.script(vec![
        read(0, page(rows(), false)),
        chain(0, chains(&["m-3"])),
        heads_failed(),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 1, 1000)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
    fixture.calls();

    fixture.script(vec![
        read(0, page(rows(), false)),
        chain(100, chains(&["m-3"])),
        heads(500, &["m-3"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 1, 500)).await;
    assert_eq!(found, answer(vec![], partial("deadline")));
    fixture.calls();

    // The first cause met stays: a dead head before a read of the heads that outlasts the budget.
    fixture.script(vec![
        read(0, page(rows(), false)),
        chain(100, chains(&["dead", "m-3", "hidden"])),
        heads(500, &["m-3", "hidden"]),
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
        chain(0, chains(&ids)),
        heads_page(&["m-1"], true),
        heads_page(&["m-3"], true),
        heads_page(&["m-2"], false),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    let results: Vec<Value> = ids.iter().map(|id| result(id)).collect();
    assert_eq!(found, answer(results.clone(), complete()));
    let calls = fixture.calls();
    assert_eq!(calls[2], Call::Heads(head_ids(&ids), limit_ms(1000)));
    assert_eq!(
        calls[3],
        Call::Heads(head_ids(&["m-3", "m-2"]), limit_ms(1000))
    );
    assert_eq!(calls[4], Call::Heads(head_ids(&["m-2"]), limit_ms(1000)));
    // Small heads take one read.
    fixture.script(vec![
        read(0, page(rows(), false)),
        chain(0, chains(&ids)),
        heads(0, &ids),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(found, answer(results, complete()));
    assert_eq!(fixture.calls().len(), 3);

    fixture.script(vec![
        read(0, page(rows(), false)),
        chain(0, chains(&ids)),
        heads_page(&["m-3"], true),
        heads_failed(),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
    fixture.calls();

    fixture.script(vec![
        read(0, page(rows(), false)),
        chain(0, chains(&ids)),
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
            chain(0, chains(&["m-9", "m-8"])),
            lost(Kind::Heads),
        ],
        vec![
            first(),
            last(),
            chain(0, chains(&["m-9", "m-8"])),
            heads_page(&["m-9"], true),
            lost(Kind::Heads),
        ],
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
        chain(0, chains(&["m-9"])),
        heads(0, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-9")], partial("read_interrupted"))
    );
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

/// One `kernel.chain` entry in the state `state`, such as `absent`, `unresolved` or a word the gateway does not know.
fn chain_state(state: &str) -> Option<Value> {
    Some(json!({"chains": [{"state": state}], "state": {"kind": "available"}}))
}

/// The read of one head that serves `rows`.
fn head_rows(rows: Vec<Value>) -> Step {
    Step {
        body: page(rows, false),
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
/// answers the head's text and provenance from that read; another revision, and another key at the head's own
/// number, answer `changed` with the current pair. A key that leads nowhere answers `missing` from one lookup,
/// and so does a head the lookup reports as not live, which is never read; a served head that is no memory the
/// contract serves answers `missing` whatever revision the request holds, so it never names a revision.
#[tokio::test]
async fn a_read_compares_only_after_the_head_is_read() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let limit = limit_ms(1000);
    let lookup = |key: &str| Call::Chain(vec![key.to_owned()], limit);
    let read_head = Call::Heads(vec!["h-1".to_owned()], limit);
    let content = read_outcome(json!({
        "outcome": "content",
        "revision": 3,
        "content": {"category": "PATTERN", "summary": "the head's summary", "rationale": "the head's rationale"},
        "provenance": {"source_kind": "assistant", "lineage": "eidnara_memory", "label": "inferred", "scope": "workspace"},
    }));
    let cases = [
        ("current", 3, content),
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
    let heads_of = |id: &str| Call::Heads(vec![id.to_owned()], limit);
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
        head_rows(vec![head("other", 3)]),
        chain(0, chain_to("h-2", "k", true)),
        head_rows(vec![head("h-2", 4)]),
    ]);
    let read = fixture.read(&read_request(&handle, "k", 3, 1000)).await;
    assert_eq!(
        read,
        changed("k", 4),
        "a row of another id is no row of the head"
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
            Call::Heads(ids, _) => Call::Heads(ids, limit_ms(700)),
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
            Call::Heads(vec!["h-1".to_owned()], limit_ms(700)),
            lookup_of(400),
            Call::Heads(vec!["h-2".to_owned()], limit_ms(400)),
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
/// page or chain, a chain state the gateway does not know, and a budget that ends; each call takes what is left of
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
        vec![resolved(), lost(Kind::Heads)],
        vec![resolved(), heads_failed()],
        vec![
            resolved(),
            Step {
                body: not_available,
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
            Call::Heads(vec!["h-1".to_owned()], limit_ms(600)),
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

    let at = fixture.double.clock.now() - limit_ms(1000);
    let answer: ReadAnswer = fixture
        .gateway
        .read(&read_request(&handle, "k", 1, 1000), at)
        .await;
    assert_eq!(serde_json::to_value(&answer).unwrap(), unavailable);
    assert_eq!(fixture.calls(), [], "no call is sent with no time left");
}
