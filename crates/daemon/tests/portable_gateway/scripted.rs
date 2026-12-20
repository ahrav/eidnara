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
    BindRequest, Candidate, FindAnswer, FindRequest, MAX_REVISION, REJECTED_APPROACH,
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
