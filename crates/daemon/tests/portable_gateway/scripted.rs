//! Find and Read against a scripted double of the gateway's seam to the daemon, with a clock of the test's own: the
//! gaps a fault or a slow call makes, `unavailable`, `denied` with no daemon call, and what the answer holds.
//!
//! The double implements the seam's methods that a binding of version 1 calls, a route's open, a read and a chain lookup;
//! Find and Read are generic over the seam, so they cannot reach the daemon by another method. Each call must be
//! the next one the test scripted, but for the whole page behind a ranked one that failed, which [`Script::failed`]
//! answers; so a serving
//! path that sends a call the script does not order, a second chain
//! lookup or a read after the scan should stop among them, fails its test. Pages and chains are written in the
//! daemon's wire shape, with members the gateway does not use, so the double exercises its decoding too.

use std::collections::{HashMap, VecDeque};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    BindRequest, Candidate, FindAnswer, FindRequest, MAX_LINEAGE_BYTES, MAX_REVISION,
    MAX_SOURCE_KIND_BYTES, MAX_TEXT_FIELD_BYTES, Operation, REJECTED_APPROACH, ReadAnswer,
    ReadRequest, Request,
};
use portable_gateway::{
    ANOTHER_BUILD, Arrival, CallFailed, Daemon, Gateway, GatewayConfig, Matching, Received, Rows,
    Served, ToolLaunch, Unreachable, serve, serve_arrivals, serve_tools,
};
use serde_json::{Value, json};

use super::memory_off::off;
use super::{ALPHA_SCOPE, after_last, bind_request, handle_of, served_under};
use crate::support::gateway_process::answer_in;

#[path = "host_records_scripted.rs"]
mod host_records_scripted;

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
    /// A page's snapshot and cursor, `None` for the first page, what it asks for, and the call's time limit.
    Read(Option<Cursor>, Ask, Duration),
    Chain(Vec<String>, Duration),
    /// The read by id of the results' rows, at the tip or at a snapshot.
    Heads(Vec<String>, Option<u64>, Duration),
}

/// What a page of a scan asks for: the domain, the query and the most rows.
type Ask = (String, String, usize);

/// A later page's snapshot and the position it is asked behind.
type Cursor = (u64, u64, String);

/// The ask of a page of a Find's scan for `query`, of at most `max_rows` rows.
fn asks(query: &str, max_rows: usize) -> Ask {
    ("memory".to_owned(), query.to_owned(), max_rows)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Read,
    /// A page of a scan asked without `top`.
    Whole,
    Chain,
    Heads,
    /// The question whether memory is on. A script that orders none is of a memory that is on: the double then says so, in
    /// no time and with no call recorded.
    Look,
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
    /// At once, with `invalid_params` in the answer's place.
    Refused,
}

/// One scripted answer: the call it answers, the time it takes, and its body, or `None` for a call the daemon
/// answers with an error while the connection stands. A call that takes its whole limit or more gets no answer
/// when its limit ends, as the internal client's does, and a call of a step that `lost` holds gets none because its
/// route or its connection ended, as `lost` says, after the step's time or at the limit. `asks` holds the ids the call
/// must name.
#[derive(Clone)]
struct Step {
    kind: Kind,
    took: Duration,
    body: Option<Value>,
    lost: Option<CallFailed>,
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
        lost: Some(CallFailed::Unanswered),
        asks: None,
        when: When::InTime,
    }
}

/// A call of `kind` on a route that ends while nothing tells of its connection's end.
fn route_ended(kind: Kind) -> Step {
    Step {
        lost: Some(CallFailed::RouteEnded),
        ..lost(kind)
    }
}

fn read(took_ms: u64, body: Option<Value>) -> Step {
    Step {
        kind: Kind::Read,
        took: Duration::from_millis(took_ms),
        body,
        lost: None,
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
        lost: None,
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
        lost: None,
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
    /// The best rows and the room each page of a scan was asked with, `None` for a page asked whole.
    best: Vec<Option<(usize, u64)>>,
    /// Where a page asked for its best rows was asked behind, and what it asked for, once its call failed inside its time
    /// limit. The ask for that page whole fails too, in no time and with no call recorded, unless the next step is a
    /// [`Kind::Whole`] one: so a script states a page's fault once. No other ask for a whole page is taken without its
    /// step, one behind a ranked call that took its whole limit among them.
    failed: Option<(Option<Cursor>, Ask)>,
    /// How often the gateway asked with no step for it whether memory is on.
    looks: usize,
}

#[derive(Clone)]
pub(super) struct Scripted {
    script: Arc<Mutex<Script>>,
    clock: Clock,
    reserve_on_open: Arc<Mutex<Option<std::path::PathBuf>>>,
    /// Whether an open never answers.
    pends_on_open: Arc<AtomicBool>,
}

impl Scripted {
    /// Takes the next step, which must answer a call of `kind`, and lets its time pass.
    fn answer(&self, call: Call, kind: Kind, limit: Duration) -> Result<Vec<u8>, CallFailed> {
        let mut script = self.script.lock().unwrap();
        script.calls.push(call.clone());
        script.failed = None;
        let mut step = script
            .steps
            .pop_front()
            .unwrap_or_else(|| panic!("the script orders no call here: {call:?}"));
        assert_eq!(step.kind, kind, "the script orders another call: {call:?}");
        if let (Some(asks), Call::Chain(ids, _) | Call::Heads(ids, _, _)) = (&step.asks, &call) {
            assert_eq!(asks, ids, "the script answers other ids: {call:?}");
        }
        if matches!(call, Call::Read(None, ..)) {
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
            if matches!(kind, Kind::Read | Kind::Whole) {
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
            When::Refused => return Err(CallFailed::InvalidParams),
            When::InTime => {}
        }
        self.clock.pass(step.took.min(limit));
        if let Some(lost) = step.lost {
            return Err(lost);
        }
        if step.took >= limit {
            return Err(CallFailed::Answered);
        }
        let Some(body) = step.body else {
            script.failed = match call {
                Call::Read(next, ask, _) if kind == Kind::Read => Some((next, ask)),
                _ => None,
            };
            return Err(CallFailed::Answered);
        };
        Ok(serde_json::to_vec(&body).unwrap())
    }
}

impl Daemon for Scripted {
    type Route = ();

    async fn open(&self, _root: &Path, _session: &str, _: Option<&str>) -> Result<(), Unreachable> {
        self.script.lock().unwrap().calls.push(Call::Open);
        if let Some(path) = self.reserve_on_open.lock().unwrap().as_ref() {
            std::fs::create_dir(path).unwrap();
        }
        if self.pends_on_open.load(Ordering::SeqCst) {
            std::future::pending::<()>().await;
        }
        Ok(())
    }

    async fn read(
        &self,
        _route: &(),
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let page = |next, asked: Option<Matching<'_>>| {
            let asked = asked.expect("a page of a scan asks for matching rows");
            let domain = asked.decisions_of.to_owned();
            let ask = (domain, asked.matching.to_owned(), asked.max_rows);
            let mut script = self.script.lock().unwrap();
            script
                .best
                .push(asked.best.map(|best| (best.top, best.room)));
            let scripted = (script.steps.front()).is_some_and(|step| step.kind == Kind::Whole);
            if asked.best.is_none() && !scripted {
                let failed = script.failed.take();
                assert_eq!(failed, Some((next, ask)), "no such ranked page failed here");
                return Err(CallFailed::Answered);
            }
            drop(script);
            let kind = if asked.best.is_some() {
                Kind::Read
            } else {
                Kind::Whole
            };
            self.answer(Call::Read(next, ask, limit), kind, limit)
        };
        match rows {
            Rows::Tip(asked) => page(None, asked),
            Rows::Next(next, asked) => {
                let next = (next.as_of, next.created_commit_seq, next.object_id.clone());
                page(Some(next), asked)
            }
            Rows::Objects { ids, as_of } => {
                let is_look = ids.is_empty() && as_of == Some(1);
                let mut script = self.script.lock().unwrap();
                let next = script.steps.front().map(|step| step.kind);
                if is_look && next != Some(Kind::Look) {
                    script.looks += 1;
                    return Ok(memory_is_on().to_string().into());
                }
                drop(script);
                let kind = if is_look { Kind::Look } else { Kind::Heads };
                let ids = ids.iter().map(|id| (*id).to_owned()).collect();
                self.answer(Call::Heads(ids, as_of, limit), kind, limit)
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
pub(super) struct Fixture {
    pub(super) gateway: Gateway<Scripted>,
    double: Scripted,
    _scratch: tempfile::TempDir,
}

impl Fixture {
    pub(super) fn new() -> Self {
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
            pends_on_open: Arc::default(),
        };
        let gateway = Gateway::with_daemon(config, double.clone()).with_clock(move || clock.now());
        Self {
            gateway,
            double,
            _scratch: scratch,
        }
    }

    /// Binds with `request` and answers the handle.
    pub(super) async fn bind(&mut self, request: &BindRequest) -> String {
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

    /// The best rows and the room each page was asked with since the last look.
    fn best(&self) -> Vec<Option<(usize, u64)>> {
        std::mem::take(&mut self.double.script.lock().unwrap().best)
    }

    /// Where each page asked for since the last look at the calls was asked behind.
    fn cursors(&self) -> Vec<Option<Cursor>> {
        let pages = self.calls().into_iter().filter_map(|call| match call {
            Call::Read(cursor, ..) => Some(cursor),
            _ => None,
        });
        pages.collect()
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

pub(super) fn find_request(handle: &str, query: &str, limit: u32, deadline_ms: u32) -> FindRequest {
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

/// A memory row as `kernel.read` serves it on the explicit-search surface, under the scope that every principal of
/// `ws-alpha` reads, as a version 2 binding needs it named.
pub(super) fn memory(seq: i64, id: &str, summary: &str) -> Value {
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
        "scope_id": ALPHA_SCOPE,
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

/// A page of `rows`; a truncated one that holds a row answers its last row's position as `next`.
pub(super) fn page(rows: Vec<Value>, truncated: bool) -> Option<Value> {
    let mut body = json!({
        "gated": false,
        "known_as_of": 90,
        "rows": rows,
        "state": {"kind": "available"},
        "tip": 95,
        "truncated": truncated,
    });
    if truncated && !rows.is_empty() {
        body["next"] = after_last(&rows);
    }
    Some(body)
}

/// A truncated page of `rows` that answers the position of the commit `seq` and the object `id` as `next`.
fn page_to(rows: Vec<Value>, seq: i64, id: &str) -> Option<Value> {
    let mut body = page(rows, true);
    body.as_mut().unwrap()["next"] = json!({"created_commit_seq": seq, "object_id": id});
    body
}

fn edited<T>(rows: Vec<Value>, edit: impl FnOnce(&mut Value) -> T) -> Option<Value> {
    let mut body = page(rows, false);
    edit(body.as_mut().unwrap());
    body
}

/// The answer of `kernel.chain` for `ids`: a resolved entry's live head has the caution `inferred`, as a memory
/// the memory tool writes has, below verified; a head that is not live has none, as the route answers it.
fn chains(ids: &[&str]) -> Option<Value> {
    let chains: Vec<Value> = ids
        .iter()
        .map(|id| match *id {
            "absent" => json!({"state": "absent"}),
            "unresolved" => json!({"state": "unresolved"}),
            id => resolved_entry(
                &first_id(id),
                if id == "moved" { "moved-head" } else { id },
                &format!("head-first-{id}"),
                1,
                id != "dead",
            ),
        })
        .collect();
    Some(json!({"chains": chains, "state": {"kind": "available"}}))
}

pub(super) fn resolved_entry(
    first_id: &str,
    head_id: &str,
    head_first_id: &str,
    revision: i64,
    live: bool,
) -> Value {
    let mut entry = json!({
        "state": "resolved",
        "first_id": first_id,
        "head_id": head_id,
        "head_first_id": head_first_id,
        "head_revision": revision,
        // One correction where the head is not its own first id, and none where it is.
        "head_hops": u64::from(head_id != head_first_id),
        "head_live": live,
    });
    if live {
        entry["caution"] = json!("inferred");
    }
    entry
}

/// `step`, a lookup, with the caution of its entry at `position` set to `caution`, or taken out where it is `None`.
fn with_caution(mut step: Step, position: usize, caution: Option<&str>) -> Step {
    let entry = step.body.as_mut().unwrap()["chains"][position]
        .as_object_mut()
        .unwrap();
    match caution {
        Some(word) => entry.insert("caution".to_owned(), json!(word)),
        None => entry.remove("caution"),
    };
    step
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
        with_caution(lookup(100, &ranked), 3, None),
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
            Call::Read(None, asks("alpha beta", 512), limit_ms(1000)),
            Call::Read(
                Some((90, 76, "m-76".to_owned())),
                asks("alpha beta", 1_024),
                limit_ms(900)
            ),
            Call::Chain(head_ids(&ranked), limit_ms(800)),
            Call::Heads(head_ids(&ranked), None, limit_ms(700)),
        ]
    );
}

/// A Find counts and asks with the terms of its query that are no stop word, where another term stands. The newest of
/// three memories holds `the` alone, and inside `then` too; of `the notes` it is no result, and the two that hold
/// `notes` are, the newer first, where a count of both terms leads with the oldest, which holds both, and answers all
/// three. Both pages are asked with `notes` alone, also where the query writes its stop words in capitals among other
/// marks. A query of stop words alone keeps them: `the` answers the two memories that hold it, and `is the` leads with
/// the older of them, whose `list` holds `is` too. A query whose terms less its stop words pass the query's byte bound
/// once lowered is counted and asked as it stands, by one byte too and also where it holds no stop word, and one whose
/// terms, each once, take just the bound is not: `Ⱥ`, of two bytes, lowers to a letter of three. At limit 1 the first
/// page settles the scan with a row that holds `notes` and no `the`, and no second page is asked.
///
/// Every word of the contract's list is left out around `notes`, ahead of it and behind it, so a rule that passes
/// over one of them asks for it.
/// A term is compared whole: `theory`, `main` and `store` hold a listed word at their start, at their end and
/// inside, `here` ends one and `int` starts one, and each is asked. Where the kept terms find no row, the
/// Find answers none and asks no page with the words it left out: no record decides whether a listed word counts.
#[tokio::test]
async fn a_find_counts_and_asks_with_no_stop_word_beside_another_term() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let long = format!("the {}", "Ⱥ".repeat(2_046));
    assert_eq!(long.len(), 4_096);
    let edge = format!("the notes Notes {}x", "Ⱥ".repeat(1_363));
    let edge_kept = format!("notes {}x", "ⱥ".repeat(1_363));
    assert_eq!(edge_kept.len(), 4_096);
    let past = format!("the kiwi {}xxx", "Ⱥ".repeat(1_363));
    assert_eq!(past["the ".len()..].to_lowercase().len(), 4_097);
    let unlisted = format!("notes {}", "Ⱥ".repeat(2_045));
    assert_eq!(unlisted.len(), 4_096);
    // The 32 words of the contract's sentence, written out here as the document lists them, around `notes`.
    let listed = "an and are as at be but by for if in into is it no not notes of on or such that the their then \
                  there these they this to was will with";
    let whole = "theory main store here int notes";
    for (query, kept, asked) in [
        ("the notes", ["m-8", "m-7"], "notes"),
        ("Is THE, and then: Notes?", ["m-8", "m-7"], "notes"),
        (listed, ["m-8", "m-7"], "notes"),
        (whole, ["m-8", "m-7"], whole),
        ("the", ["m-9", "m-7"], "the"),
        ("is the", ["m-7", "m-9"], "is the"),
        ("Build NOTES, notes", ["m-8", "m-7"], "build notes"),
        (edge.as_str(), ["m-8", "m-7"], edge_kept.as_str()),
        (past.as_str(), ["m-7", "m-9"], past.as_str()),
        (unlisted.as_str(), ["m-8", "m-7"], unlisted.as_str()),
        (long.as_str(), ["m-9", "m-7"], long.as_str()),
    ] {
        let first = vec![memory(9, "m-9", "then the tree")];
        let second = vec![
            memory(8, "m-8", "build notes"),
            memory(7, "m-7", "the kiwi release notes list"),
        ];
        fixture.script(vec![
            read(0, page(first, true)),
            read(0, page(second, false)),
            lookup(0, &kept),
            heads(0, &kept),
        ]);
        let found = fixture.find(&find_request(&handle, query, 10, 1000)).await;
        assert_eq!(
            found,
            answer(kept.map(result).to_vec(), complete()),
            "{} bytes of query",
            query.len()
        );
        let behind = Some((90, 9, "m-9".to_owned()));
        assert_eq!(
            fixture.calls()[..2],
            [
                Call::Read(None, asks(asked, 512), limit_ms(1000)),
                Call::Read(behind, asks(asked, 1_024), limit_ms(1000)),
            ],
            "{} bytes of query",
            query.len()
        );
    }
    let first = vec![
        memory(9, "m-9", "build notes"),
        memory(8, "m-8", "release notes"),
    ];
    fixture.script(vec![
        read(0, page(first, true)),
        lookup(0, &["m-9"]),
        heads(0, &["m-9"]),
    ]);
    let found = fixture
        .find(&find_request(&handle, "the notes", 1, 1000))
        .await;
    assert_eq!(found, answer(vec![result("m-9")], complete()));

    fixture.calls();
    fixture.script(vec![read(0, page(vec![], false))]);
    let found = fixture
        .find(&find_request(&handle, "the zebra", 10, 1000))
        .await;
    assert_eq!(found, answer(vec![], complete()));
    assert_eq!(
        fixture.calls(),
        [Call::Read(None, asks("zebra", 512), limit_ms(1000))]
    );
}

/// `body`, a page, with `count` as its member `member`, `ranked` or `ranked_at_most`.
fn counting(mut body: Option<Value>, member: &str, count: u64) -> Option<Value> {
    body.as_mut().unwrap()[member] = json!(count);
    body
}

/// The answer to a page asked whole.
fn whole(body: Option<Value>) -> Step {
    Step {
        kind: Kind::Whole,
        ..read(0, body)
    }
}

/// G1, G2: what a scan asks its pages, by the count each answered. Under a bound of 10 every page is asked for its best
/// two rows, and is told the room the bound leaves: 10, then 6 behind an upper bound of 4, then 3 behind a count of 3; a
/// page with no count is counted by its rows. An upper bound of 8 and a count of 5 pass the bound without saying that
/// the rows do, so the scan starts again ahead of its snapshot's first row, with no room, and the counts 4 and 5 leave
/// the last page's row inside it. So do an upper bound of 8, a count of 2 and a row on a page with no count. A first
/// page that counts 11 is asked again whole ahead of its snapshot's first row, and a count on the whole page changes
/// nothing. So is one that holds an expired approach for one of its best two and counts three; the whole page stands in
/// its place, though it ends sooner: the scan reads on from its last row, and the two rows it holds are counted, once. A
/// page that
/// holds one row, the expired approach, left no row out, so it is counted by its row, though it answers four, and leaves
/// room for a count of 8 and one row more. It is not asked again. A later page
/// is asked again whole behind the position it was asked behind, also where the scan holds its limit of rows already,
/// since a row that page left out can outrank them. And an upper bound marks the count on a later page as on a first one:
/// behind a count of 3, an upper bound of 4 and a count of 4 the scan starts again, and does not ask that page whole.
#[tokio::test]
async fn a_scan_asks_each_page_for_its_best_rows_by_the_room_its_counts_leave() {
    let best = || vec![memory(80, "m-80", "alpha"), memory(79, "m-79", "alpha")];
    let first = |member, count| read(0, counting(page_to(best(), 70, ""), member, count));
    let second_as = |member, count| {
        let rows = vec![memory(69, "m-69", "alpha"), memory(68, "m-68", "alpha")];
        read(0, counting(page_to(rows, 60, ""), member, count))
    };
    let second = |count| second_as("ranked", count);
    let oldest = || {
        let rows = vec![memory(59, "m-59", "alpha"), memory(58, "m-58", "alpha")];
        read(0, counting(page(rows, false), "ranked", 4))
    };
    let older = |last: &[i64]| {
        let mut rows = vec![rejected(69, "x-69", "alpha beta", NOW_MS)];
        rows.extend(
            last.iter()
                .map(|seq| memory(*seq, &format!("m-{seq}"), "alpha")),
        );
        page(rows, false)
    };
    let last = || read(0, page(vec![memory(50, "m-50", "alpha")], false));
    let lapsed = || rejected(85, "x-85", "alpha beta", NOW_MS);
    let two = || vec![lapsed(), memory(80, "m-80", "alpha")];
    let behind = |seq, id: &str| Some((90, seq, id.to_owned()));
    let ahead = || behind(91, "");
    let at_most = "ranked_at_most";
    let cases = [
        (
            vec![first(at_most, 4), second(3), last()],
            vec![
                (Some(10), None),
                (Some(6), behind(70, "")),
                (Some(3), behind(60, "")),
            ],
        ),
        (
            vec![
                first(at_most, 8),
                second(5),
                first("ranked", 4),
                second(5),
                last(),
            ],
            vec![
                (Some(10), None),
                (Some(2), behind(70, "")),
                (Some(0), ahead()),
                (Some(0), behind(70, "")),
                (Some(0), behind(60, "")),
            ],
        ),
        (
            vec![
                first(at_most, 8),
                second(2),
                last(),
                first("ranked", 4),
                second(2),
                last(),
            ],
            vec![
                (Some(10), None),
                (Some(2), behind(70, "")),
                (Some(0), behind(60, "")),
                (Some(0), ahead()),
                (Some(0), behind(70, "")),
                (Some(0), behind(60, "")),
            ],
        ),
        (
            vec![
                first("ranked", 11),
                whole(counting(page(best(), false), "ranked", 11)),
            ],
            vec![(Some(10), None), (None, ahead())],
        ),
        (
            vec![
                read(0, counting(page_to(two(), 70, ""), "ranked", 3)),
                whole(page(two(), true)),
                read(0, page(vec![memory(79, "m-79", "alpha")], false)),
            ],
            vec![
                (Some(10), None),
                (None, ahead()),
                (Some(8), behind(80, "m-80")),
            ],
        ),
        (
            vec![
                read(0, counting(page_to(vec![lapsed()], 84, ""), at_most, 4)),
                first("ranked", 8),
                last(),
            ],
            vec![
                (Some(10), None),
                (Some(9), behind(84, "")),
                (Some(1), behind(70, "")),
            ],
        ),
        (
            vec![
                read(0, page_to(vec![], 86, "")),
                read(0, counting(page(two(), false), "ranked", 3)),
                whole(page([two(), vec![best().remove(1)]].concat(), false)),
            ],
            vec![
                (Some(10), None),
                (Some(10), behind(86, "")),
                (None, behind(86, "")),
            ],
        ),
        (
            vec![
                first("ranked", 2),
                read(0, counting(older(&[68]), "ranked", 3)),
                whole(older(&[68, 67])),
            ],
            vec![
                (Some(10), None),
                (Some(8), behind(70, "")),
                (None, behind(70, "")),
            ],
        ),
        (
            vec![
                first("ranked", 3),
                second_as(at_most, 4),
                oldest(),
                first("ranked", 3),
                second(3),
                oldest(),
            ],
            vec![
                (Some(10), None),
                (Some(7), behind(70, "")),
                (Some(3), behind(60, "")),
                (Some(0), ahead()),
                (Some(0), behind(70, "")),
                (Some(0), behind(60, "")),
            ],
        ),
    ];
    for (at, (mut script, asked)) in cases.into_iter().enumerate() {
        let (fixture, handle) = Fixture::bound(10).await;
        fixture.calls();
        script.extend([lookup(0, &["m-80", "m-79"]), heads(0, &["m-80", "m-79"])]);
        fixture.script(script);
        let request = find_request(&handle, "alpha beta", 2, 1000);
        let found = fixture.find(&request).await;
        let results = vec![result("m-80"), result("m-79")];
        assert_eq!(found, answer(results, complete()), "case {at}");
        let cursors = fixture.cursors();
        let best = fixture.best();
        assert_eq!(best.len(), cursors.len(), "case {at}");
        assert!(best.iter().flatten().all(|(top, _)| *top == 2), "case {at}");
        let rooms = (best.into_iter()).map(|best| best.map(|(_, room)| room));
        let read: Vec<_> = rooms.zip(cursors).collect();
        assert_eq!(read, asked, "case {at}");
    }
    // The wire takes no larger room than 2^53 - 1.
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.script(vec![read(0, page(vec![], false))]);
    fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(fixture.best(), [Some((2, 9_007_199_254_740_991))]);
}

/// G1: a ranked page whose call fails, as one the daemon answers `encode_failed` does, is asked for again whole, once, at
/// the position it was asked behind, a first page at the tip, and the whole page answers in its place, whatever count it
/// carries, since it was asked for none. Where that call
/// fails too, a first page is `unavailable` and a later one `read_interrupted`, as for a scan of whole pages. So is a
/// page answered with a state that is not available, one whose count does not agree with its rows, its limit of four, the
/// room of 10 it was told or where it ends, and one with rows out of order, an id twice, or a count
/// and a row that no scan counts, one whose two marks disagree, with no second call. A first
/// page that was read, counts past the bound and fails when
/// asked again whole is `unavailable` too, but `partial` with `deadline` where the budget ended that call. A later page
/// that was read, counts past the bound and fails when asked again whole is `read_interrupted` over the rows read before
/// it, and not `complete`. A page asked again whole is held to the state of its ranked one: one that answers a newer
/// state is no page, a first one as a later one.
#[tokio::test]
async fn a_ranked_page_whose_call_fails_is_asked_again_whole_once() {
    let rows = || vec![memory(60, "m-60", "alpha"), memory(59, "m-59", "alpha")];
    let first = || read(0, page(vec![memory(80, "m-80", "alpha")], true));
    let failed = || read(0, None);
    let good = || whole(page(rows(), false));
    let all = ["m-80", "m-60", "m-59"];
    let unavailable = || outcome("unavailable");
    let interrupted = || partial("read_interrupted");
    let state = json!({"state": {"kind": "unavailable", "reason": "store_unavailable"}});
    let counted = |member, count| counting(page(rows(), false), member, count);
    let four = || [60, 59, 58, 57].map(|seq| memory(seq, &format!("m-{seq}"), "alpha"));
    let past_bound = || read(0, counting(page_to(four().to_vec(), 50, ""), "ranked", 11));
    let newer = |rows| edited(rows, |body| body["known_as_of"] = json!(91));
    let mut cases = vec![
        (vec![failed(), good()], &all[1..], complete()),
        (vec![first(), failed(), good()], &all[..], complete()),
        (
            vec![failed(), whole(counted("ranked", 3))],
            &all[1..],
            complete(),
        ),
        (
            vec![first(), failed(), whole(counted("ranked_at_most", 11))],
            &all[..],
            complete(),
        ),
        (vec![failed(), whole(None)], &[], unavailable()),
        (
            vec![first(), failed(), whole(None)],
            &all[..1],
            interrupted(),
        ),
        (
            vec![first(), past_bound(), whole(None)],
            &all[..1],
            interrupted(),
        ),
        (
            vec![first(), past_bound(), whole(newer(four().to_vec()))],
            &all[..1],
            interrupted(),
        ),
    ];
    let edited_rows = |edit: fn(&mut Vec<Value>), member, count| {
        let mut rows = rows();
        edit(&mut rows);
        counting(page(rows, false), member, count)
    };
    let past_top: fn(&mut Vec<Value>) =
        |rows| rows.extend([58, 57, 56].map(|seq| memory(seq, &format!("m-{seq}"), "alpha")));
    let both = counting(counted("ranked", 2), "ranked_at_most", 2);
    let mut at_zero = page(vec![], false);
    at_zero.as_mut().unwrap()["known_as_of"] = json!(0);
    let refused = [
        Some(state),
        counted("ranked", 1),
        counted("ranked", 3),
        counted("ranked_at_most", 1),
        counted("ranked_at_most", 11),
        both,
        edited_rows(past_top, "ranked", 5),
        edited_rows(past_top, "ranked_at_most", 5),
        edited_rows(|rows| rows.reverse(), "ranked", 2),
        edited_rows(|rows| rows.push(memory(58, "m-59", "alpha")), "ranked", 3),
        edited_rows(|rows| rows[1]["labeled"] = json!(false), "ranked", 2),
        edited_rows(
            |rows| rows[1]["labeled"] = json!(false),
            "ranked_at_most",
            2,
        ),
        counting(page(rows(), true), "ranked", 2),
        // A page at 0 of no row that counted one is no page of a store with no commit.
        counting(at_zero, "ranked", 1),
    ];
    for page in refused {
        cases.push((vec![read(0, page.clone())], &[], unavailable()));
        cases.push((vec![first(), read(0, page)], &all[..1], interrupted()));
    }
    for (at, (mut script, ids, report)) in cases.into_iter().enumerate() {
        let (fixture, handle) = Fixture::bound(10).await;
        fixture.calls();
        let asks: Vec<bool> = script.iter().map(|step| step.kind == Kind::Read).collect();
        if !ids.is_empty() {
            script.extend([lookup(0, ids), heads(0, ids)]);
        }
        fixture.script(script);
        let request = find_request(&handle, "alpha beta", 4, 1000);
        let results = ids.iter().map(|id| result(id)).collect();
        assert_eq!(
            fixture.find(&request).await,
            answer(results, report),
            "case {at}"
        );
        let ranked = fixture.best().into_iter().map(|best| best.is_some());
        assert_eq!(ranked.collect::<Vec<_>>(), asks, "case {at}");
        let cursors = fixture.cursors();
        for (at, _) in asks.iter().enumerate().filter(|(_, ranked)| !**ranked) {
            assert_eq!(cursors[at], cursors[at - 1]);
        }
    }

    let (fixture, handle) = Fixture::bound(10).await;
    let request = find_request(&handle, "alpha", 2, 500);
    for (again, report) in [
        (whole(None), unavailable()),
        (whole(newer(rows())), unavailable()),
        (late(whole(page(rows(), false))), partial("deadline")),
    ] {
        let ranked = read(300, counting(page(rows(), false), "ranked", 11));
        fixture.script(vec![ranked, again]);
        assert_eq!(fixture.find(&request).await, answer(vec![], report));
    }

    // A page asked again whole behind a call that failed has what that call left of the budget.
    fixture.calls();
    let ids = &all[1..];
    fixture.script(vec![read(300, None), good(), lookup(0, ids), heads(0, ids)]);
    let results = ids.iter().map(|id| result(id)).collect();
    assert_eq!(fixture.find(&request).await, answer(results, complete()));
    let asked = |ms| Call::Read(None, asks("alpha", 512), limit_ms(ms));
    assert_eq!(fixture.calls()[..2], [asked(500), asked(200)]);
}

/// G1: when a scan that holds an upper bound for its count starts again, and what it keeps. Under a bound of 10 the first
/// page answers 9 for its count. Behind it a page with no count reaches the bound at its second row, and the two rows of
/// both terms inside the bound are of newer commits than that row, so they are settled and the scan is `complete` with no
/// page more. A page that counts 5 leaves the stop to the exact count, so the scan starts again ahead of its snapshot's
/// first row. Where its first page then fails for both asks, the scan answers the rows of its first pass with
/// `read_interrupted`, as where that page answers an upper bound, which one told no room may not, and where it outlasts
/// the budget no row, with `deadline`. A connection
/// lost there leaves none, `unavailable`. Where a later page of the second pass fails for both asks, or a page of it says
/// that rows follow with no position to read on from, the best rows of both passes answer: a row only the first pass
/// holds, one of both, once, and one only the second holds. So they do where a page of the second pass still counts past
/// the bound and fails when asked again whole. And two rows of one commit are two rows: where the second pass is served a
/// page whole behind a failed call, which ends at the first of them, and the page behind it fails, the other, which the
/// first pass alone holds, is kept beside it. A page
/// that reaches the bound and says rows follow with no position to
/// read on from ends a scan with an exact count alone: this one starts again and holds the row the upper bound left out.
/// A page that answers 4 for its count and holds one row, less than its limit, is counted by that row, so behind a page
/// that counts 9 the next row ends the scan with `scan_bound` and it does not start again.
#[tokio::test]
async fn a_scan_starts_again_only_where_its_rows_do_not_settle_it_and_keeps_them_for_a_failure() {
    let both = |seq, id| memory(seq, id, "alpha beta");
    let counted = |rows, seq, member, count| {
        let page = page_to(rows, seq, "");
        read(0, counting(page, member, count))
    };
    let newest = |text| vec![memory(80, "m-80", text), memory(79, "m-79", "alpha")];
    let first = || counted(newest("alpha beta"), 70, "ranked_at_most", 9);
    let two = || vec![both(69, "m-69"), both(68, "m-68")];
    let past = || counted(two(), 60, "ranked", 5);
    let one = || vec![both(69, "m-69"), memory(68, "m-68", "alpha")];
    let endless = || {
        let rows = vec![memory(69, "m-69", "alpha"), both(68, "m-68")];
        let mut body = page(rows, false).unwrap();
        body["truncated"] = json!(true);
        read(0, Some(body))
    };
    let nowhere = edited(newest("alpha"), |body| {
        (body["ranked"], body["truncated"]) = (json!(3), json!(true));
    });
    let nowhere = read(0, nowhere);
    let no_room = read(0, counting(page(vec![], false), "ranked_at_most", 0));
    let behind = |seq| Some((90, seq, String::new()));
    let interrupted = || partial("read_interrupted");
    let (p70, p60) = (behind(70), behind(60));
    let twins = || vec![both(69, "m-69x"), memory(69, "m-69y", "alpha")];
    let twin = Some((90, 69, "m-69x".to_owned()));
    let cases = [
        (
            vec![first(), read(0, page(two(), false))],
            vec!["m-80", "m-69"],
            complete(),
            vec![],
        ),
        (
            vec![first(), past(), read(0, None), whole(None)],
            vec!["m-80", "m-79"],
            interrupted(),
            vec![behind(91); 2],
        ),
        (
            vec![first(), past(), lost(Kind::Read)],
            vec![],
            outcome("unavailable"),
            vec![behind(91)],
        ),
        (
            vec![first(), past(), no_room],
            vec!["m-80", "m-79"],
            interrupted(),
            vec![behind(91)],
        ),
        (
            vec![first(), past(), late(read(0, page(two(), false)))],
            vec![],
            partial("deadline"),
            vec![behind(91)],
        ),
        (
            vec![
                counted(newest("alpha"), 70, "ranked_at_most", 4),
                counted(one(), 60, "ranked_at_most", 4),
                counted(vec![both(59, "m-59"), both(58, "m-58")], 50, "ranked", 5),
                counted(newest("alpha"), 70, "ranked", 3),
                read(0, None),
                whole(None),
            ],
            vec!["m-69", "m-80"],
            interrupted(),
            vec![p60.clone(), behind(91), p70.clone(), p70.clone()],
        ),
        (
            vec![
                counted(newest("alpha"), 70, "ranked_at_most", 4),
                counted(one(), 60, "ranked_at_most", 4),
                counted(vec![both(59, "m-59"), both(58, "m-58")], 50, "ranked", 5),
                nowhere,
            ],
            vec!["m-69", "m-80"],
            interrupted(),
            vec![p60.clone(), behind(91)],
        ),
        (
            vec![
                counted(newest("alpha beta"), 70, "ranked_at_most", 4),
                counted(one(), 60, "ranked", 8),
                counted(newest("alpha beta"), 70, "ranked", 3),
                read(0, None),
            ],
            vec!["m-80", "m-79"],
            interrupted(),
            vec![behind(91), p70.clone()],
        ),
        (
            vec![
                counted(newest("alpha"), 70, "ranked_at_most", 4),
                counted(one(), 60, "ranked", 8),
                counted(newest("alpha"), 70, "ranked", 4),
                counted(one(), 60, "ranked", 5),
                read(0, None),
            ],
            vec!["m-69", "m-80"],
            interrupted(),
            vec![behind(91), p70.clone(), p60.clone()],
        ),
        (
            vec![
                counted(newest("alpha beta"), 70, "ranked_at_most", 4),
                counted(one(), 60, "ranked", 8),
                counted(newest("alpha beta"), 70, "ranked", 3),
                counted(one(), 60, "ranked", 8),
                whole(None),
            ],
            vec!["m-80", "m-79"],
            interrupted(),
            vec![behind(91), p70.clone(), p70.clone()],
        ),
        (
            vec![
                read(0, page_to(vec![], 70, "")),
                counted(twins(), 60, "ranked_at_most", 4),
                counted(vec![both(59, "m-59"), both(58, "m-58")], 50, "ranked", 7),
                read(0, page_to(vec![], 70, "")),
                read(0, None),
                whole(page(vec![both(69, "m-69x")], true)),
                read(0, None),
                whole(None),
            ],
            vec!["m-69x", "m-69y"],
            interrupted(),
            vec![
                p60.clone(),
                behind(91),
                p70.clone(),
                p70.clone(),
                twin.clone(),
                twin,
            ],
        ),
        (
            vec![
                first(),
                endless(),
                counted(newest("alpha beta"), 70, "ranked", 3),
                endless(),
            ],
            vec!["m-80", "m-68"],
            interrupted(),
            vec![behind(91), p70],
        ),
        (
            vec![
                counted(vec![memory(80, "m-80", "alpha")], 70, "ranked_at_most", 4),
                counted(one(), 60, "ranked", 9),
                read(0, page(vec![memory(59, "m-59", "alpha")], false)),
            ],
            vec!["m-69", "m-80"],
            partial("scan_bound"),
            vec![p60],
        ),
    ];
    for (at, (mut script, ids, report, later)) in cases.into_iter().enumerate() {
        let (fixture, handle) = Fixture::bound(10).await;
        fixture.calls();
        if !ids.is_empty() {
            script.extend([lookup(0, &ids), heads(0, &ids)]);
        }
        fixture.script(script);
        let request = find_request(&handle, "alpha beta", 2, 1000);
        let results = ids.iter().map(|id| result(id)).collect();
        assert_eq!(
            fixture.find(&request).await,
            answer(results, report),
            "case {at}"
        );
        let mut cursors = vec![None, behind(70)];
        cursors.extend(later);
        assert_eq!(fixture.cursors(), cursors, "case {at}");
    }
}

/// G1: two records whose object ids are longer than a key and begin alike are two records where the second pass fails.
/// The first pass holds `m-68` and such a record, of two terms each, and the second `m-80` and the other, of one term
/// each. The two of the first pass are the best of the four; the one the gateway does not name is left out, with no
/// memory from below the cut in its place.
#[tokio::test]
async fn long_ids_that_begin_alike_are_two_records_of_a_failed_second_pass() {
    let long = |end| format!("{}{end}", "i".repeat(600));
    let counted = |rows, seq, member, count| {
        let page = page_to(rows, seq, "");
        read(0, counting(page, member, count))
    };
    let newest = || vec![memory(80, "m-80", "alpha"), memory(79, &long("a"), "alpha")];
    let older = vec![
        memory(69, &long("b"), "alpha beta"),
        memory(68, "m-68", "alpha beta"),
    ];
    let past = vec![memory(59, "m-59", "alpha"), memory(58, "m-58", "alpha")];
    let (fixture, handle) = Fixture::bound(10).await;
    fixture.script(vec![
        counted(newest(), 70, "ranked_at_most", 4),
        counted(older, 60, "ranked_at_most", 4),
        counted(past, 50, "ranked", 5),
        counted(newest(), 70, "ranked", 4),
        read(0, None),
        lookup(0, &["m-68"]),
        heads(0, &["m-68"]),
    ]);
    let request = find_request(&handle, "alpha beta gamma", 2, 1000);
    let expected = answer(vec![result("m-68")], partial("read_interrupted"));
    assert_eq!(fixture.find(&request).await, expected);
}

/// What the daemon answers to the question whether memory is on, where it is.
pub(super) fn memory_is_on() -> Value {
    edited(vec![], |body| body["known_as_of"] = json!(1)).expect("a page")
}

/// What the daemon answers to a read of no object at state 1 where the store stands at `known_as_of`, 1 where memory is on
/// and 0 where it is off, or a state alone with its `reason`.
fn look(answer: Result<u64, &str>) -> Step {
    let body = match answer {
        Ok(known_as_of) => edited(vec![], |body| {
            body["known_as_of"] = json!(known_as_of);
            body["tip"] = json!(known_as_of);
        }),
        Err(reason) => Some(json!({"state": {"kind": "unavailable", "reason": reason}})),
    };
    Step {
        kind: Kind::Look,
        ..read(0, body)
    }
}

/// A query with no term reads no record and is `complete`, and the report says beside it that the binding reached no memory
/// where the daemon says so, and not where the store gives no state or the question fails twice: the memory can be on. Behind a
/// daemon that is gone a version 1 binding answers `complete` and serves on, as the published case file of an outage has it,
/// and a version 2 binding answers `unavailable` and is lost. A project's root that the daemon refuses is `unavailable` on
/// either, and the gateway serves on. Rejects a build that answers such a query without a question, as the release of 29
/// December does, one that takes a failed question for a memory that is off, and one that takes a refused root for a daemon
/// that is gone.
#[tokio::test]
async fn a_query_with_no_term_is_answered_by_what_the_daemon_says_of_the_memory() {
    let failed = Step {
        body: None,
        ..look(Ok(1))
    };
    let refused = Step {
        body: Some(json!({"state": {"kind": "invalid", "reason": "project_mismatch"}})),
        ..look(Ok(1))
    };
    for (told, of_version_1, of_version_2) in [
        (vec![look(Ok(1))], complete(), complete()),
        (vec![look(Err("snapshot_diverged"))], complete(), complete()),
        (vec![look(Ok(0))], off("memory"), off("memory")),
        (vec![look(Err("store_starting"))], complete(), complete()),
        (vec![look(Err("store_unavailable"))], complete(), complete()),
        (
            vec![failed.clone(), look(Ok(0))],
            off("memory"),
            off("memory"),
        ),
        (vec![failed.clone(), failed], complete(), complete()),
        (vec![look(Ok(2)), look(Ok(2))], complete(), complete()),
        (
            vec![refused],
            outcome("unavailable"),
            outcome("unavailable"),
        ),
        (vec![lost(Kind::Look)], complete(), outcome("unavailable")),
    ] {
        let is_lost = told[0].lost.is_some();
        for (version, report) in [(1, of_version_1), (2, of_version_2)] {
            let (fixture, handle) = if version == 1 {
                Fixture::bound(usize::MAX).await
            } else {
                bound_at_version_2(usize::MAX).await
            };
            fixture.calls();
            fixture.script(told.clone());
            let found = fixture.find(&find_request(&handle, "?", 5, 1000)).await;
            assert_eq!(found, answer(vec![], report), "version {version}");
            let asked = vec![Call::Heads(vec![], Some(1), limit_ms(1000)); told.len()];
            assert_eq!(fixture.calls(), asked, "version {version}");
            assert_eq!(fixture.gateway.lost(), is_lost && version == 2);
        }
    }
}

/// A gateway that read no state above 0 yet asks whether memory is on ahead of its first page, and reads none where the
/// answer decides the source: a store with no commit is a search with no match, and a memory that is off says so. A question
/// that fails is asked once more. One that fails twice, and a store that gives no state, leave the source `unavailable`, and so
/// does a deadline that ends the wait for the answer or passes behind it. Once the daemon said that memory is on, a page at 0 is of a memory that was archived
/// since, and the gateway asks no more. Behind a page that failed it tells nothing, since the daemon can have searched for
/// that one. Rejects a build that takes a page at 0 for a search with no match, as the release of 29 December does, and one
/// that says of a memory that may be on that the binding reached none.
#[tokio::test]
async fn a_first_page_at_0_is_no_search_unless_the_store_has_no_commit() {
    let at_0 = |tip: u64| {
        edited(vec![], |body| {
            body["known_as_of"] = json!(0);
            body["tip"] = json!(tip);
        })
    };
    let page_at_0 = || at_0(0);
    // No daemon answers so: a memory that is off has no tip.
    let contradicted = || at_0(7);
    let failed = Step {
        body: None,
        ..look(Ok(1))
    };
    let late = Step {
        took: limit_ms(1000),
        ..look(Ok(0))
    };
    let just = |step: Step| Step {
        when: When::JustInTime,
        ..step
    };
    for (told, report) in [
        (vec![look(Ok(0))], off("memory")),
        (vec![look(Err("store_unavailable"))], outcome("unavailable")),
        (
            vec![
                Step {
                    body: contradicted(),
                    ..look(Ok(0))
                };
                2
            ],
            outcome("unavailable"),
        ),
        (vec![failed.clone(), look(Ok(0))], off("memory")),
        (vec![failed.clone(), failed], outcome("unavailable")),
        (vec![late], outcome("unavailable")),
        (vec![just(look(Ok(0)))], outcome("unavailable")),
        (vec![lost(Kind::Look)], outcome("unavailable")),
    ] {
        let (fixture, handle) = Fixture::bound(usize::MAX).await;
        fixture.calls();
        let is_lost = told[0].lost.is_some();
        let asked = vec![Call::Heads(vec![], Some(1), limit_ms(1000)); told.len()];
        fixture.script(told);
        let request = find_request(&handle, "alpha", 5, 1000);
        assert_eq!(fixture.find(&request).await, answer(vec![], report));
        assert_eq!(fixture.calls(), asked);
        assert_eq!(fixture.gateway.lost(), is_lost);
    }
    // A store with no commit, which the daemon tells ahead of the page.
    for (is_late, report) in [(false, complete()), (true, partial("deadline"))] {
        let (fixture, handle) = Fixture::bound(usize::MAX).await;
        let page = read(0, page_at_0());
        let page = if is_late { just(page) } else { page };
        fixture.script(vec![look(Err("snapshot_diverged")), page]);
        let found = fixture.find(&find_request(&handle, "alpha", 5, 1000)).await;
        assert_eq!(found, answer(vec![], report));
    }
    // A query with no term tells of a commit as well, so the next Find asks no more.
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    for (query, step) in [("?", look(Ok(1))), ("alpha", read(0, page(vec![], false)))] {
        fixture.script(vec![step]);
        let found = fixture.find(&find_request(&handle, query, 5, 1000)).await;
        assert_eq!(found, answer(vec![], complete()), "{query}");
    }
    assert_eq!(fixture.double.script.lock().unwrap().looks, 0);
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    let request = find_request(&handle, "alpha", 5, 1000);
    let fails = || Step {
        body: None,
        ..read(0, page_at_0())
    };
    let whole = |body| Step {
        kind: Kind::Whole,
        ..read(0, body)
    };
    for (steps, report) in [
        (vec![look(Ok(1)), read(0, page_at_0())], off("memory")),
        (vec![read(0, page(vec![], false))], complete()),
        (vec![read(0, page_at_0())], off("memory")),
        (vec![read(0, contradicted())], outcome("unavailable")),
        (vec![just(read(0, page_at_0()))], partial("deadline")),
        (vec![fails(), whole(page_at_0())], outcome("unavailable")),
        (vec![fails(), whole(page(vec![], false))], complete()),
    ] {
        fixture.calls();
        let calls = steps.len();
        fixture.script(steps);
        assert_eq!(fixture.find(&request).await, answer(vec![], report));
        assert_eq!(fixture.calls().len(), calls);
    }
    assert_eq!(fixture.double.script.lock().unwrap().looks, 0);
}

/// S5, FD3: a query with no ranking term answers no match with complete coverage and reads no row; a query whose
/// terms match no row reads every page and answers zero results with `complete`, with no chain lookup.
#[tokio::test]
async fn no_term_reads_no_row_and_no_match_is_complete() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let asked = |limit| Call::Heads(vec![], Some(1), limit);
    for query in ["", "a ! b", "  ...  "] {
        fixture.script(vec![look(Ok(1))]);
        let found = fixture.find(&find_request(&handle, query, 5, 1000)).await;
        assert_eq!(found, answer(vec![], complete()), "{query:?}");
        assert_eq!(fixture.calls(), [asked(limit_ms(1000))], "{query:?}");
    }
    // PC5: the no-term answer is `complete` while one nanosecond of the budget is left behind the daemon's word on the
    // memory, and `unavailable` once the budget is spent, with no call then.
    let at = fixture.double.clock.now();
    fixture
        .double
        .clock
        .pass(limit_ms(1000) - Duration::from_nanos(1));
    let last = asked(Duration::from_nanos(1));
    for (passes_ns, report, calls) in [
        (0, complete(), &[last][..]),
        (1, outcome("unavailable"), &[]),
    ] {
        fixture.double.clock.pass(Duration::from_nanos(passes_ns));
        for query in ["", "  ...  "] {
            fixture.script(calls.iter().map(|_| look(Ok(1))).collect());
            let request = find_request(&handle, query, 5, 1000);
            let found = fixture.find_at(&request, at).await;
            assert_eq!(found, answer(vec![], report.clone()), "{query:?}");
            assert_eq!(fixture.calls(), calls, "{query:?}");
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

/// S4: a gateway that is given no scan bound has the default one. It ranks 131,072 rows of the binding's memory that
/// hold a term, which fill sixteen pages of the daemon's read here, and the next row ends its scan with `scan_bound`.
/// Each page asks for the memory rows that hold a term of the query: 512 at most on the first page and twice as many
/// on each page behind it, up to 8,192.
#[tokio::test]
async fn a_gateway_given_no_bound_scans_131072_rows() {
    let mut fixture = Fixture::new();
    let handle = fixture
        .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
        .await;
    let pages = (0..17_i64).map(|at| {
        let newest = 131_073 - at * 8_192;
        let seqs = ((newest - 8_191).max(1)..=newest).rev();
        let rows = seqs.map(|seq| memory(seq, &format!("m-{seq}"), "alpha"));
        let mut body = page(rows.collect(), at < 16);
        body.as_mut().unwrap()["known_as_of"] = json!(200_000);
        read(0, body)
    });
    let kept = ["m-131073", "m-131072"];
    let mut newest = heads(0, &kept);
    newest.body.as_mut().unwrap()["known_as_of"] = json!(200_000);
    fixture.script(pages.chain([lookup(0, &kept), newest]).collect());
    let found = fixture
        .find(&find_request(&handle, "alpha beta", 2, 1000))
        .await;
    assert_eq!(
        found,
        answer(kept.map(result).to_vec(), partial("scan_bound"))
    );
    let asked: Vec<Ask> = (fixture.calls().into_iter())
        .filter_map(|call| match call {
            Call::Read(_, ask, _) => Some(ask),
            _ => None,
        })
        .collect();
    let mut expected = [512, 1_024, 2_048, 4_096].to_vec();
    expected.resize(17, 8_192);
    let expected: Vec<Ask> = (expected.into_iter())
        .map(|max_rows| asks("alpha beta", max_rows))
        .collect();
    assert_eq!(asked, expected);
}

/// S4, FD3: the bound counts the rows of the binding's memory in serving order, and the first such row past it ends
/// the scan with `scan_bound` where the scan cannot vouch for its rows: where they are fewer than `limit` rows that
/// each hold every term, and where the row past the bound is of the commit of such a row. By the stop rule that the
/// follow of #1344 gives the scan, where it holds `limit` rows that each hold every term and the row past the bound
/// is of an older commit, no unranked row can change them, and the answer is `complete`. A scan whose rows of the
/// memory all fall within the bound is `complete`.
#[tokio::test]
async fn a_scan_stopped_by_its_bound_is_partial_unless_its_rows_are_settled() {
    let first = || {
        read(
            0,
            page(
                vec![memory(9, "m-9", "alpha beta"), memory(8, "m-8", "alpha")],
                true,
            ),
        )
    };
    let older = || memory(7, "m-7", "alpha beta");
    for (limit, second, past, coverage) in [
        (2, "alpha", older(), partial("scan_bound")),
        (1, "alpha", older(), complete()),
        (
            2,
            "alpha beta",
            memory(8, "m-8b", "alpha beta"),
            partial("scan_bound"),
        ),
    ] {
        let (fixture, handle) = Fixture::bound(2).await;
        let keyed = &["m-9", "m-8"][..limit as usize];
        let rows = vec![
            memory(9, "m-9", "alpha beta"),
            memory(8, "m-8", second),
            past,
            memory(1, "m-1", "gamma"),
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
        assert_eq!(found, answer(results, coverage), "{limit} {second}");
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
        Call::Read(
            Some((90, 8, "m-8".to_owned())),
            asks("alpha beta gamma", 1_024),
            limit_ms(1000)
        )
    );
    assert_eq!(
        calls[3],
        Call::Read(
            Some((90, 6, "m-6".to_owned())),
            asks("alpha beta gamma", 2_048),
            limit_ms(1000)
        )
    );
}

/// The scan bound bounds the rows counted and no page: a bound of two rows falls at the first page's end, over three
/// visible memories, at limit 1. The two the bound admits each hold one of the query's two terms, so the position the
/// page answers settles nothing, and the page holds no row the bound leaves uncounted: the gateway asks the next page
/// behind the first page's last row, meets the third memory there and answers `partial` with `scan_bound`, beside
/// the better of the two rows it ranked. The third memory holds both terms, so a scan that ranked it would answer it.
/// A scan that stopped once it had read as many rows as its bound would ask one page, and the script's second page
/// would stay unasked.
#[tokio::test]
async fn a_scan_bound_that_falls_at_a_pages_end_reads_on_for_the_first_row_past_it() {
    let (fixture, handle) = Fixture::bound(2).await;
    fixture.calls();
    let first = vec![memory(9, "m-9", "alpha"), memory(8, "m-8", "alpha")];
    fixture.script(vec![
        read(0, page(first, true)),
        read(0, page(vec![memory(7, "m-7", "alpha beta")], false)),
        lookup(0, &["m-9"]),
        heads(0, &["m-9"]),
    ]);
    let found = fixture
        .find(&find_request(&handle, "alpha beta", 1, 1000))
        .await;
    assert_eq!(found, answer(vec![result("m-9")], partial("scan_bound")));
    let calls = fixture.calls();
    let pages = [(None, 512), (Some((90, 8, "m-8".to_owned())), 1_024)]
        .map(|(from, max_rows)| Call::Read(from, asks("alpha beta", max_rows), limit_ms(1000)));
    assert_eq!(calls[..2], pages);
    assert_eq!(calls.len(), 4, "two pages read");
}

/// FD1, FD3, with the stop rule that the follow of #1344 gives the scan: a scan reads no further page once the rows
/// it holds are settled, `limit` rows that each hold every term, with the page's last row of an older commit than
/// each of them. The answer is then `complete`, also where
/// the next page lies past the scan bound. The script orders each page a scan must read, so a scan that stops where
/// the rule does not hold fails its case: with fewer rows that hold every term than the limit, though `limit` rows
/// hold some term; with the page ended inside a held row's commit; with an expired row, or a row whose revision is
/// past the contract's range, among the rows that hold every term.
#[tokio::test]
async fn a_scan_whose_rows_are_settled_reads_no_further_page() {
    let both = |seq: i64| memory(seq, &format!("m-{seq}"), "alpha beta");
    let other = |seq: i64| memory(seq, &format!("m-{seq}"), "gamma");
    for scan_bound in [usize::MAX, 3] {
        let (fixture, handle) = Fixture::bound(scan_bound).await;
        let keyed = ["m-9", "m-8"];
        fixture.script(vec![
            read(0, page(vec![both(9), both(8), other(7)], true)),
            lookup(0, &keyed),
            heads(0, &keyed),
        ]);
        let found = fixture
            .find(&find_request(&handle, "alpha beta", 2, 1000))
            .await;
        let settled = answer(keyed.map(result).to_vec(), complete());
        assert_eq!(found, settled, "scan bound {scan_bound}");
        assert_eq!(fixture.calls().len(), 4, "one page read");
    }

    let over_range = i64::try_from(MAX_REVISION + 1).unwrap();
    let some_term = memory(8, "m-8", "alpha");
    let in_the_commit = memory(9, "m-9b", "gamma");
    let expired = rejected(9, "x-9", "alpha beta", NOW_MS);
    let past_range = row(
        9,
        "o-9",
        "memory",
        Some(("DECISION", "alpha beta")),
        over_range,
    );
    let unsettled: [(&str, u32, Vec<Value>, &[&str]); 4] = [
        (
            "a row of some term",
            2,
            vec![both(9), some_term, other(7)],
            &["m-9", "m-6"],
        ),
        ("the held commit", 1, vec![both(9), in_the_commit], &["m-9"]),
        ("an expired row", 1, vec![expired, other(8)], &["m-6"]),
        (
            "a revision past the range",
            1,
            vec![past_range, other(8)],
            &["m-6"],
        ),
    ];
    for (case, limit, first, keyed) in unsettled {
        let (fixture, handle) = Fixture::bound(usize::MAX).await;
        fixture.script(vec![
            read(0, page(first, true)),
            read(0, page(vec![both(6)], false)),
            lookup(0, keyed),
            heads(0, keyed),
        ]);
        let found = fixture
            .find(&find_request(&handle, "alpha beta", limit, 1000))
            .await;
        let results = keyed.iter().map(|id| result(id)).collect();
        assert_eq!(found, answer(results, complete()), "{case}");
        assert_eq!(fixture.calls().len(), 5, "two pages read: {case}");
    }

    // A query of 41 terms, which the scan counts in one pass over a row: a newer row that holds 40 of them does not
    // settle a scan at limit 1, and the older row that holds all 41 does, behind the second page.
    let terms: Vec<String> = (0..41).map(|number| format!("t{number:02}")).collect();
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.script(vec![
        read(
            0,
            page(
                vec![memory(9, "m-9", &terms[..40].join(" ")), other(8)],
                true,
            ),
        ),
        read(
            0,
            page(vec![memory(7, "m-7", &terms.join(" ")), other(6)], true),
        ),
        lookup(0, &["m-7"]),
        heads(0, &["m-7"]),
    ]);
    let found = fixture
        .find(&find_request(&handle, &terms.join(" "), 1, 1000))
        .await;
    assert_eq!(found, answer(vec![result("m-7")], complete()));
    assert_eq!(fixture.calls().len(), 5, "two pages read and no third");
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
        Call::Read(
            Some((90, 9, "m-9".to_owned())),
            asks("alpha beta", 1_024),
            limit_ms(200)
        )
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
    assert_eq!(
        fixture.calls(),
        [Call::Read(None, asks("alpha", 512), limit_ms(300))]
    );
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

    // A connection that ends as the budget ends is a lost daemon all the same, since only an ended connection gives
    // a call no answer: it answers `unavailable`, not by the deadline's rule.
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    let ending = Step {
        took: limit_ms(1000),
        ..lost(Kind::Read)
    };
    let first = read(0, page(vec![memory(9, "m-9", "alpha")], true));
    fixture.script(vec![first, ending]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], outcome("unavailable")));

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

/// F2: the scan sends the position a truncated page answers as the next page's, whatever rows the page holds: a
/// commit with no object, behind a page with a row and behind pages with none, the first page among them. A row of
/// that commit is still to come. The stop rule compares the rows held with that position's commit, so a page that
/// ends its answer in the held row's commit and answers an older one settles the scan, and so does a page with no row
/// that answers an older commit behind a page that ended in the held row's commit.
#[tokio::test]
async fn a_scan_reads_on_from_the_position_a_page_answers() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let one = |seq: i64, text: &str| vec![memory(seq, &format!("m-{seq}"), text)];
    let keyed = ["m-9", "m-7", "m-2"];
    fixture.script(vec![
        read(0, page_to(vec![], 40, "")),
        read(0, page_to(one(9, "alpha"), 7, "")),
        read(0, page_to(one(7, "alpha"), 7, "m-7")),
        read(0, page_to(vec![], 3, "")),
        read(0, page(one(2, "alpha"), false)),
        lookup(0, &keyed),
        heads(0, &keyed),
    ]);
    let request = find_request(&handle, "alpha beta", 3, 1000);
    let found = fixture.find(&request).await;
    assert_eq!(found, answer(keyed.map(result).to_vec(), complete()));
    let from = |seq: u64, id: &str| Some((90, seq, id.to_owned()));
    let pages = [
        (None, 512),
        (from(40, ""), 1_024),
        (from(7, ""), 2_048),
        (from(7, "m-7"), 4_096),
        (from(3, ""), 8_192),
    ]
    .map(|(from, max_rows)| Call::Read(from, asks("alpha beta", max_rows), limit_ms(1000)));
    assert_eq!(fixture.calls()[..5], pages);

    fixture.script(vec![
        read(0, page_to(one(9, "alpha"), 8, "")),
        lookup(0, &["m-9"]),
        heads(0, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 1, 1000)).await;
    assert_eq!(found, answer(vec![result("m-9")], complete()));
    assert_eq!(fixture.calls().len(), 3, "one page read");

    fixture.script(vec![
        read(0, page(one(9, "alpha"), true)),
        read(0, page_to(vec![], 5, "")),
        lookup(0, &["m-9"]),
        heads(0, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 1, 1000)).await;
    assert_eq!(found, answer(vec![result("m-9")], complete()));
    assert_eq!(fixture.calls().len(), 4, "two pages read and no third");
}

/// F2, PC5: a page with no row that answers a position is a page read, so a deadline that ends the next page's call
/// answers `partial` with `deadline`, and not `unavailable`.
#[tokio::test]
async fn a_deadline_behind_a_page_with_no_row_is_partial_with_deadline() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    fixture.script(vec![
        read(300, page_to(vec![], 40, "")),
        read(300, page(vec![memory(9, "m-9", "alpha")], false)),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 500)).await;
    assert_eq!(found, answer(vec![], partial("deadline")));
    assert_eq!(fixture.calls().len(), 2);
}

/// FD3: a later page that fails, and a page that comes back truncated with no row and no position, answer `partial` with
/// `read_interrupted` over the rows read before. A page whose call fails is asked for again whole, and one that was
/// answered is not.
#[tokio::test]
async fn a_later_page_that_fails_is_partial_with_read_interrupted() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let failing = [
        None,
        page(vec![], true),
        // A position that does not lie behind the one the page was asked from: that one itself, and one ahead of it.
        page_to(vec![], 9, "m-9"),
        page_to(vec![], 9, ""),
        page_to(vec![], 10, "m-9z"),
        // A position that lies behind it and is neither the page's last row's nor a commit older than that row's: a
        // place behind the last row, a place on a page with no row, and the last row's own commit. The first two could
        // pass over a row that holds the term, and the last would read the row again.
        page_to(vec![memory(8, "m-8", "gamma")], 5, "m-5"),
        page_to(vec![], 5, "m-5"),
        page_to(vec![memory(8, "m-8", "gamma")], 8, ""),
        // A page that says no row follows and answers a position to read on from.
        edited(vec![memory(8, "m-8", "gamma")], |body| {
            body["next"] = json!({"created_commit_seq": 8, "object_id": "m-8"})
        }),
        Some(json!({"state": {"kind": "unavailable", "reason": "store_busy"}})),
        // An `invalid` state for another reason than the root's refusal is a failed page, answered `partial` with
        // `read_interrupted`.
        Some(json!({"state": {"kind": "invalid", "reason": "not_found"}})),
        // The root's refusal is the `invalid` kind with its reason; that reason under another kind is a failed page
        // too.
        Some(json!({"state": {"kind": "unavailable", "reason": "project_mismatch"}})),
        edited(vec![memory(8, "m-8", "alpha")], |body| {
            body["state"]["kind"] = json!("unavailable")
        }),
        edited(vec![memory(8, "m-8", "alpha")], |body| {
            body["known_as_of"] = json!(91)
        }),
        page(vec![memory(9, "m-9", "alpha")], false),
        page(vec![memory(10, "m-10", "alpha")], false),
        // An id twice in one page, and a page that repeats an id beside a row that would rank second.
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
    // At limit 1 the scan holds its limit, so a page that would settle it is refused ahead of that rule.
    for (second, limit) in failing.iter().flat_map(|second| [(second, 1), (second, 2)]) {
        fixture.best();
        fixture.script(vec![
            read(0, page(vec![memory(9, "m-9", "alpha")], true)),
            read(0, second.clone()),
            lookup(0, &["m-9"]),
            heads(0, &["m-9"]),
        ]);
        let request = find_request(&handle, "alpha", limit, 1000);
        let found = fixture.find(&request).await;
        let interrupted = answer(vec![result("m-9")], partial("read_interrupted"));
        assert_eq!(found, interrupted, "limit {limit}: {second:?}");
        assert_eq!(fixture.calls().len(), 4, "limit {limit}: {second:?}");
        let again = fixture.best().contains(&None);
        assert_eq!(again, second.is_none(), "limit {limit}: {second:?}");
    }
    // A page with no row that answers the commit it was asked from does not move the scan on, and a first page
    // answers no commit past its snapshot, 90.
    let bare = |seq| read(0, page_to(vec![], seq, ""));
    for (pages, calls) in [(vec![bare(40), bare(40)], 2), (vec![bare(91)], 1)] {
        fixture.script(pages);
        let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
        assert_eq!(found, answer(vec![], partial("read_interrupted")));
        assert_eq!(fixture.calls().len(), calls);
    }
    // A first page truncated with no row and no position was read: it is partial, and nothing is asked again.
    fixture.script(vec![read(0, page(vec![], true))]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
    assert_eq!(fixture.calls().len(), 1);
    // A truncated page that holds rows and answers no position leaves the scan nothing to read on from either: the
    // rows counted are ranked, and the report is `partial` with `read_interrupted`, whatever its last row's commit
    // is, and also where the scan bound leaves a row of the page uncounted.
    for (scan_bound, limit) in [(usize::MAX, 1), (1, 1), (1, 2)] {
        let (fixture, handle) = Fixture::bound(scan_bound).await;
        let rows = vec![memory(9, "m-9", "alpha"), memory(8, "m-8", "alpha")];
        let mut unplaced = page(rows, true);
        unplaced.as_mut().unwrap()["next"] = Value::Null;
        fixture.script(vec![
            read(0, unplaced),
            lookup(0, &["m-9"]),
            heads(0, &["m-9"]),
        ]);
        let request = find_request(&handle, "alpha", limit, 1000);
        let found = fixture.find(&request).await;
        let interrupted = answer(vec![result("m-9")], partial("read_interrupted"));
        assert_eq!(found, interrupted, "bound {scan_bound}, limit {limit}");
        assert_eq!(fixture.calls().len(), 4);
    }
    // At limit 1 the first page holds the limit, but its last row is of the result's own commit, so the scan reads
    // on; a second page truncated with no row ends the scan with `read_interrupted`, which a scan that settles
    // `complete` with no row to compare fails.
    fixture.script(vec![
        read(
            0,
            page(
                vec![memory(9, "m-9", "alpha"), memory(9, "m-9b", "beta")],
                true,
            ),
        ),
        read(0, page(vec![], true)),
        lookup(0, &["m-9"]),
        heads(0, &["m-9"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 1, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-9")], partial("read_interrupted"))
    );
    assert_eq!(fixture.calls().len(), 4);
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
    // first resolved is answered. One of 300 ms leaves 700 ms, and the second is sent; the retried id takes the
    // second lookup's word.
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
    // The reserve's edge: at a budget of 900 ms the same first lookup leaves 600 ms, exactly twice its time, and the
    // second lookup is still sent. The scripted clock moves by each call's time alone, so the edge is exact.
    for budget_ms in [1000, 900] {
        fixture.script(vec![
            read(0, page(busy(), false)),
            slow(300),
            with_caution(lookup(0, &["busy"]), 0, Some("outdated")),
            heads(0, &["m-4", "busy"]),
        ]);
        let request = find_request(&handle, "alpha", 2, budget_ms);
        let found = fixture.find(&request).await;
        let mut retried = result("busy");
        retried["label"] = json!("outdated");
        let both = answer(vec![result("m-4"), retried], complete());
        assert_eq!(found, both, "{budget_ms} ms");
        fixture.calls();
    }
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

    // For an unrecognized chain state, `find` sends one chain lookup, omits the affected id, and reports partial
    // coverage with `read_interrupted`. The state stands second, behind the lookup's first id, where only an
    // `unresolved` state is asked again; this one is answered from the first lookup.
    let mut pending = first();
    pending.body.as_mut().unwrap()["chains"][1] = json!({"state": "pending"});
    fixture.script(vec![
        read(0, page(busy(), false)),
        pending,
        heads(0, &["m-4"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, only_first);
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

    // Equal ranks take the order of the object ids, which the keys here run against: `max-key` stands first.
    for (limit, kept) in [(2, &["max-key", "short-key"][..]), (1, &["max-key"])] {
        let rows = ["max-key", "short-key"].map(|id| memory(9, id, "alpha"));
        let page = page(rows.to_vec(), false);
        fixture.script(vec![read(0, page), lookup(0, kept), heads(0, kept)]);
        let found = fixture
            .find(&find_request(&handle, "alpha", limit, 1000))
            .await;
        assert_eq!(
            found,
            answer(kept.iter().map(|id| result(id)).collect(), complete())
        );
        fixture.calls();
    }

    // A first lookup that gives no entries, fewer or more entries than ids, a state that is not available, or an
    // entry whose count its own ids or the walk's bound contradict,
    // leaves out every row, also where the entries it holds are right for the rows they stand beside.
    let pair = || vec![memory(3, "m-3", "alpha"), memory(1, "m-1", "alpha")];
    let unavailable = Some(json!({"state": {"kind": "unavailable", "reason": "store_busy"}}));
    let mut refused = chains(&["m-3", "m-1"]);
    refused.as_mut().unwrap()["state"]["kind"] = json!("unavailable");
    let longer = chains(&["m-3", "m-1", "m-1"]);
    // A correction counted behind a head that is its own first id, none behind one that is not, and more than a
    // walk takes.
    let counted = |first: &str, hops: u64| {
        let mut lookup = chains(&["m-3", "m-1"]);
        let entry = &mut lookup.as_mut().unwrap()["chains"][1];
        entry["head_first_id"] = json!(first);
        entry["head_hops"] = json!(hops);
        lookup
    };
    let miscounted =
        [("m-1", 1), ("m-0", 0), ("m-0", 65_537)].map(|(first, hops)| counted(first, hops));
    let failing = [None, chains(&["m-3"]), longer, unavailable, refused];
    for lookup in failing.into_iter().chain(miscounted) {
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

/// Binds a workspace at version 2 that allows Find on its memory and on the host's records, with the calls of the Bind
/// taken. The gateway's scan bound is `scan_bound`.
async fn bound_at_version_2(scan_bound: usize) -> (Fixture, String) {
    let mut fixture = Fixture::new();
    fixture.gateway = fixture.gateway.with_scan_bound(scan_bound);
    let request = BindRequest {
        sources: ["memory", "host_records"].map(str::to_owned).to_vec(),
        ..bind_request("b-1", &[2], "ws-alpha", "p-1")
    };
    let handle = fixture.bind(&request).await;
    assert_eq!(fixture.calls(), [Call::Open]);
    (fixture, handle)
}

/// The result of the memory `id` on a binding of version 2.
fn stated(id: &str) -> Value {
    let mut result = result(id);
    result["provenance"] = json!({"scope": "workspace"});
    result
}

/// A Find for `alpha beta` within one second, which also carries `ahead` candidates that hold both terms, so each stands
/// ahead of every memory that holds `alpha` alone.
fn behind_candidates(handle: &str, limit: u32, ahead: usize) -> FindRequest {
    let keys: Vec<String> = (0..ahead).map(|at| format!("c-{at}")).collect();
    let carried: Vec<_> = keys.iter().map(|key| (&**key, "alpha beta")).collect();
    let sources = ["memory", "host_records"];
    host_records_scripted::carrying(handle, &sources, "alpha beta", limit, &carried)
}

/// The answer to [`behind_candidates`] that holds `ahead` candidates and behind them the memories `ids`.
fn answer_behind(ahead: usize, ids: &[&str], report: Value) -> Value {
    use host_records_scripted::{answers, hosted, of_host};
    let hosts = (0..ahead).map(|at| hosted(&format!("c-{at}")));
    let results = hosts.chain(ids.iter().map(|id| stated(id))).collect();
    answers(results, &[report, of_host(complete())])
}

/// Under version 2 two memories that one commit wrote as corrections and that hold equally many terms come in the order of
/// their keys, which run against their object ids here, in the answer and at the cut. The one lookup names the rows of
/// the cut and behind them the row equal to the last of them, and the read of the heads names the returned rows alone. At
/// limit 2 behind a candidate the Find's own cut parts the two, though the source's own row 2 does not. With the second
/// memory of an older commit no two are equal at the cut, and the calls name the row of the cut alone. Behind two
/// candidates at limit 3 the lookup names the two equal rows and not the worse row that the scan holds behind them. A scan
/// that holds an equal row behind its limit still stops where its rows are settled: it reads no page behind the first.
///
/// A gateway that orders equal rows by object id fails each pass but the last, one that sorts the kept rows by key behind
/// the cut fails at limit 1, and one that decides a tie at the source's own row `limit` alone fails behind the candidate.
/// One that carries each row it holds behind the cut on the lookup fails behind the two candidates, and one that holds
/// behind row `limit` each row of as many terms, or each of as new a commit, reads on behind a page whose rows are settled.
#[tokio::test]
async fn two_corrections_of_one_commit_come_in_the_order_of_their_keys() {
    let (fixture, handle) = bound_at_version_2(usize::MAX).await;
    let both = ["max-key", "short-key"];
    for (limit, ahead, second_at, looked_up, returned) in [
        (2, 0, 9, &both[..], &["short-key", "max-key"][..]),
        (1, 0, 9, &both, &["short-key"]),
        (2, 1, 9, &both, &["short-key"]),
        (1, 0, 8, &["max-key"], &["max-key"]),
    ] {
        let rows = vec![
            memory(9, "max-key", "alpha"),
            memory(second_at, "short-key", "alpha"),
        ];
        fixture.script(vec![
            read(0, page(rows, false)),
            lookup(0, looked_up),
            heads(0, returned),
        ]);
        let request = behind_candidates(&handle, limit, ahead);
        let found = fixture.find(&request).await;
        let expected = answer_behind(ahead, returned, complete());
        assert_eq!(found, expected, "limit {limit}, {ahead} ahead");
        fixture.calls();
    }
    // A worse row of the source that the scan holds behind the Find's cut is not named by the lookup: one of an older
    // commit, and one of the equal rows' commit that holds fewer terms.
    for (query, tied, worse) in [
        ("alpha beta", "alpha", memory(8, "m-8", "alpha")),
        ("alpha beta gamma", "alpha beta", memory(9, "t-9", "alpha")),
    ] {
        let mut rows = both.map(|id| memory(9, id, tied)).to_vec();
        rows.push(worse);
        fixture.script(vec![
            read(0, page(rows, false)),
            lookup(0, &both),
            heads(0, &["short-key"]),
        ]);
        let (sources, ahead) = (["memory", "host_records"], [("c-0", query), ("c-1", query)]);
        let request = host_records_scripted::carrying(&handle, &sources, query, 3, &ahead);
        let found = fixture.find(&request).await;
        assert_eq!(found, answer_behind(2, &["short-key"], complete()));
    }

    // The equal row that a scan holds behind its limit does not keep it reading behind a page whose rows are settled.
    let rows = both.map(|id| memory(9, id, "alpha")).to_vec();
    fixture.script(vec![
        read(0, page_to(rows, 8, "")),
        lookup(0, &both),
        heads(0, &["short-key"]),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 1, 1000)).await;
    assert_eq!(found, answer(vec![stated("short-key")], complete()));

    // Nor does a worse row behind row `limit`, which it does not hold, keep it reading: one of fewer terms and an older
    // commit, one of fewer terms alone, and one of an older commit that holds each term, at whose position the page ends.
    let beside = |row| vec![memory(9, "max-key", "alpha beta"), row];
    for first in [
        page_to(beside(memory(8, "m-8", "alpha")), 7, ""),
        page_to(beside(memory(9, "n-9", "alpha")), 8, ""),
        page(beside(memory(8, "m-8", "alpha beta")), true),
    ] {
        fixture.script(vec![
            read(0, first),
            lookup(0, &["max-key"]),
            heads(0, &["max-key"]),
        ]);
        let request = find_request(&handle, "alpha beta", 1, 1000);
        let found = fixture.find(&request).await;
        assert_eq!(found, answer(vec![stated("max-key")], complete()));
    }

    // Each result keeps its own row's revision, label, scope and author when the keys turn the rows.
    let own = format!("{ALPHA_SCOPE}:principal:1");
    let told = |seq, id: &str, revision: i64, author: &str, scope: &str| {
        let mut row = row(seq, id, "memory", Some(("DECISION", "alpha")), revision);
        row["decision"]["payload"]["author"] = json!(author);
        row["scope_id"] = json!(scope);
        row
    };
    let two = |seq| {
        vec![
            told(seq, "max-key", 2, "writer-a", &own),
            told(seq, "short-key", 7, "writer-b", ALPHA_SCOPE),
        ]
    };
    let short = json!({"source": "memory", "key": "k", "revision": 7, "label": "outdated",
        "provenance": {"scope": "workspace", "author": "writer-b"}});
    let long = json!({"source": "memory", "key": "k".repeat(512), "revision": 2, "label": "disputed",
        "provenance": {"scope": "principal", "author": "writer-a"}});
    for (limit, results) in [(2, vec![short.clone(), long]), (1, vec![short])] {
        let looked_up = with_caution(lookup(0, &both), 0, Some("disputed"));
        fixture.script(vec![
            read(0, page(two(9), false)),
            with_caution(looked_up, 1, Some("outdated")),
            head_rows(two(SCANNED).split_off(2 - limit)),
        ]);
        let request = find_request(&handle, "alpha", limit as u32, 1000);
        assert_eq!(fixture.find(&request).await, answer(results, complete()));
    }

    // A scan that a failed page ends holds the equal rows too, those of its first pass among them where it started again.
    let least = answer(vec![stated("short-key")], partial("read_interrupted"));
    let request = find_request(&handle, "alpha beta", 1, 1000);
    let rows = || both.map(|id| memory(9, id, "alpha")).to_vec();
    let keyed = || [lookup(0, &both), heads(0, &["short-key"])];
    let mut script = vec![read(0, page_to(rows(), 8, "")), read(0, None)];
    script.extend(keyed());
    fixture.script(script);
    assert_eq!(fixture.find(&request).await, least);
    // The first page's count is an upper bound, and the last row of the second passes the scan bound by it.
    let (fixture, handle) = bound_at_version_2(5).await;
    let newer = vec![memory(9, "m-9", "alpha"), memory(8, "m-8", "alpha")];
    let mut older = both.map(|id| memory(7, id, "alpha beta")).to_vec();
    older.push(memory(6, "m-6", "alpha"));
    let mut script = vec![
        read(0, counting(page_to(newer, 7, ""), "ranked_at_most", 3)),
        read(0, page(older, false)),
        read(0, None),
    ];
    script.extend(keyed());
    fixture.script(script);
    let request = find_request(&handle, "alpha beta gamma", 1, 1000);
    assert_eq!(fixture.find(&request).await, least);
}

/// Under version 2 a page is asked for one row more than the limit, which tells whether row `limit` has an equal that the
/// page leaves out. One whose last two rows are equal is asked again whole, and the row of the lesser key, which it left
/// out, is returned; so is one of whose rows one is no result, since a row that it left out can then be equal to row
/// `limit`. One whose last two rows differ, or that left none out, is not asked again, nor is one whose equal rows
/// stand behind `limit` rows of that page and those before it: no row that it left out can then reach the cut. A gateway
/// that looks up the equal rows it holds and leaves the daemon's cut as it stands answers another key, with `complete`.
#[tokio::test]
async fn a_tie_at_a_ranked_pages_edge_is_asked_again_whole() {
    let (fixture, handle) = bound_at_version_2(usize::MAX).await;
    let request = find_request(&handle, "alpha beta", 1, 1000);
    let at = |seq, id| memory(seq, id, "alpha");
    let expired = || rejected(10, "x-10", "alpha", NOW_MS);
    let lapsed = || rejected(9, "p-9", "alpha", NOW_MS);
    let trio = ["max-key", "self-b", "short-key"];
    let pair = ["max-key", "short-key"];
    for (ranked, best, again, looked_up, returned) in [
        (
            3,
            vec![at(9, "max-key"), at(9, "self-b")],
            Some(trio.map(|id| at(9, id)).to_vec()),
            &trio[..],
            "short-key",
        ),
        (
            3,
            vec![expired(), at(9, "max-key")],
            Some(vec![expired(), at(9, "max-key"), at(9, "short-key")]),
            &pair,
            "short-key",
        ),
        (
            3,
            vec![at(9, "max-key"), lapsed()],
            Some(vec![at(9, "max-key"), lapsed(), at(9, "short-key")]),
            &pair,
            "short-key",
        ),
        (
            3,
            vec![at(9, "max-key"), at(8, "self-b")],
            None,
            &["max-key"],
            "max-key",
        ),
        (
            2,
            pair.map(|id| at(9, id)).to_vec(),
            None,
            &pair,
            "short-key",
        ),
    ] {
        let mut asked = vec![Some((2, 9_007_199_254_740_991))];
        asked.extend(again.iter().map(|_| None));
        let mut script = vec![read(0, counting(page(best, false), "ranked", ranked))];
        script.extend(again.map(|rows| whole(page(rows, false))));
        script.extend([lookup(0, looked_up), heads(0, &[returned])]);
        fixture.script(script);
        let found = fixture.find(&request).await;
        assert_eq!(found, answer(vec![stated(returned)], complete()));
        assert_eq!(fixture.best(), asked, "{looked_up:?}");
        fixture.calls();
    }
    // A second page that leaves out the last of its equal rows, whose key is the least.
    let both = |seq, id| memory(seq, id, "alpha beta");
    for (case, limit, first, second, again, looked_up, returned) in [
        (
            "behind",
            1,
            vec![at(10, "m-10")],
            vec![at(9, "self-b"), at(9, "self-c")],
            false,
            &["m-10"][..],
            &["m-10"][..],
        ),
        (
            "equal",
            1,
            vec![at(9, "max-key")],
            vec![at(9, "self-b"), at(9, "self-c")],
            true,
            &["max-key", "self-b", "self-c", "short-key"],
            &["short-key"],
        ),
        (
            "ahead",
            1,
            vec![at(10, "m-10")],
            vec![both(9, "self-b"), both(9, "self-c")],
            true,
            &["self-b", "self-c", "short-key"],
            &["short-key"],
        ),
        (
            "one row held",
            2,
            vec![at(10, "m-10")],
            vec![at(9, "self-b"), at(9, "self-c"), at(9, "self-d")],
            true,
            &["m-10", "self-b", "self-c", "self-d", "short-key"],
            &["m-10", "short-key"],
        ),
        (
            "one held ahead, one behind",
            2,
            vec![both(11, "m-11"), at(10, "m-10")],
            vec![both(9, "self-b"), both(9, "self-c"), both(9, "self-d")],
            true,
            &["m-11", "self-b", "self-c", "self-d", "short-key"],
            &["m-11", "short-key"],
        ),
        (
            "two held ahead, one of the page",
            2,
            vec![both(11, "m-11"), at(10, "m-10")],
            vec![both(9, "n-9"), at(8, "self-b"), at(8, "self-c")],
            false,
            &["m-11", "n-9"],
            &["m-11", "n-9"],
        ),
        (
            "one held ahead, one of the page",
            2,
            vec![both(11, "m-11"), at(10, "m-10")],
            vec![both(9, "n-9"), both(8, "self-b"), both(8, "self-c")],
            false,
            &["m-11", "n-9"],
            &["m-11", "n-9"],
        ),
    ] {
        let count = second.len() as u64 + 1;
        let mut every = second.clone();
        let mut left_out = second[second.len() - 1].clone();
        left_out["object"]["object_id"] = json!("short-key");
        every.push(left_out);
        let mut script = vec![
            read(0, page(first, true)),
            read(0, counting(page(second, false), "ranked", count)),
        ];
        script.extend(again.then(|| whole(page(every, false))));
        script.extend([lookup(0, looked_up), heads(0, returned)]);
        fixture.script(script);
        let request = find_request(&handle, "alpha beta", limit, 1000);
        let found = fixture.find(&request).await;
        let results = returned.iter().map(|id| stated(id)).collect();
        assert_eq!(found, answer(results, complete()), "{case}");
        fixture.calls();
    }
}

/// The ask for a page again whole that a tie makes can fail. On the first page it leaves the source `unavailable`, or
/// `partial` with `deadline` where the budget ends in it, and no row of the ranked page is a result. On a later one the
/// answer is `partial` with `read_interrupted`: a held row that the unused page showed an equal of is no result and is not
/// looked up, where the page can have left out more of them or the cut parts them, whatever left the page unused. The group
/// keeps its places from the rows that rank below it, while a row that ranks ahead of it stands, and so does one that the
/// page showed no equal of. Once either pass of the scan has read past the group's commit the keys decide again.
///
/// A gateway that forgets the page it did not use returns the held one of the equal rows, whose place no key decided, and
/// so does one that keeps such a page only where it has a tie at its own edge, behind a page past the scan bound, or only
/// where the scan starts again and not where an exact count has the page asked again whole. One
/// that holds the unused pages or the open groups with a pass of the scan loses them where the scan starts again.
#[tokio::test]
async fn a_tie_whose_whole_page_fails_gives_none_of_its_rows() {
    let one = |seq, id: &str| memory(seq, id, "alpha");
    let two = |seq, id: &str| memory(seq, id, "alpha beta");
    let cut = |rows: Vec<Value>| {
        let count = rows.len() as u64 + 1;
        read(0, counting(page(rows, false), "ranked", count))
    };
    let tied = || vec![one(9, "self-b"), one(9, "self-c")];
    let every = || page([tied(), vec![one(9, "short-key")]].concat(), false);
    for (again, report) in [
        (whole(None), outcome("unavailable")),
        (late(whole(every())), partial("deadline")),
    ] {
        let (fixture, handle) = bound_at_version_2(usize::MAX).await;
        fixture.script(vec![cut(tied()), again]);
        let request = find_request(&handle, "alpha beta", 1, 1000);
        assert_eq!(fixture.find(&request).await, answer(vec![], report));
    }
    let trio = |row: &dyn Fn(i64, &str) -> Value| {
        ["self-b", "self-c", "self-d"].map(|id| row(9, id)).to_vec()
    };
    let lapsed = || rejected(9, "p-9", "alpha", NOW_MS);
    for (case, limit, first, second, returned) in [
        ("equal", 1, vec![one(9, "max-key")], tied(), &[][..]),
        (
            "a page with a row that is no result",
            1,
            vec![one(9, "max-key")],
            vec![lapsed(), one(9, "self-b")],
            &[],
        ),
        (
            "an equal ahead of the page's tie, within the cut",
            3,
            vec![two(9, "m-9")],
            [vec![two(9, "n-9")], trio(&one)].concat(),
            &["m-9"],
        ),
        (
            "an equal ahead of the page's tie, at the cut",
            2,
            vec![two(9, "l-9"), two(9, "m-9")],
            vec![two(9, "n-9"), lapsed(), one(9, "self-b")],
            &[],
        ),
        (
            "a row ahead",
            2,
            vec![one(10, "m-10"), one(9, "max-key")],
            trio(&one),
            &["m-10"],
        ),
        (
            "a row below",
            2,
            vec![one(10, "m-10"), two(9, "max-key")],
            trio(&two),
            &[],
        ),
        (
            "no equal held",
            1,
            vec![one(10, "m-10")],
            trio(&two)[..2].to_vec(),
            &["m-10"],
        ),
    ] {
        let (fixture, handle) = bound_at_version_2(usize::MAX).await;
        let mut script = vec![read(0, page(first, true)), cut(second), whole(None)];
        if !returned.is_empty() {
            script.extend([lookup(0, returned), heads(0, returned)]);
        }
        fixture.script(script);
        let request = find_request(&handle, "alpha beta", limit, 1000);
        let results = returned.iter().map(|id| stated(id)).collect();
        let expected = answer(results, partial("read_interrupted"));
        assert_eq!(fixture.find(&request).await, expected, "{case}");
    }
    // On version 1 no key orders the two, and the held one stands.
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.script(vec![
        read(0, page(vec![one(9, "max-key")], true)),
        cut(vec![lapsed(), one(9, "self-b")]),
        whole(None),
        lookup(0, &["max-key"]),
        heads(0, &["max-key"]),
    ]);
    let request = find_request(&handle, "alpha beta", 2, 1000);
    let stands = answer(vec![result("max-key")], partial("read_interrupted"));
    assert_eq!(fixture.find(&request).await, stands);
    // The whole page came and the scan has read past the group's commit, so the keys decide, though a later page fails.
    let (fixture, handle) = bound_at_version_2(usize::MAX).await;
    let mut all = tied();
    all.push(one(9, "short-key"));
    fixture.script(vec![
        read(0, page(vec![one(9, "max-key")], true)),
        cut(tied()),
        whole(page_to(all, 8, "")),
        read(0, None),
        lookup(0, &["max-key", "self-b", "self-c", "short-key"]),
        heads(0, &["short-key"]),
    ]);
    let request = find_request(&handle, "alpha beta", 1, 1000);
    let decided = answer(vec![stated("short-key")], partial("read_interrupted"));
    assert_eq!(fixture.find(&request).await, decided);
    // One that ends inside the commit leaves the page's last group open, and not the one ahead of it, whose rows both
    // pages showed.
    let shown = || vec![two(9, "a-9"), two(9, "b-9"), lapsed(), one(9, "self-b")];
    let ahead = ["a-9", "b-9"];
    fixture.script(vec![
        cut(shown()),
        whole(page(shown(), true)),
        read(0, None),
        lookup(0, &ahead),
        heads(0, &ahead),
    ]);
    let request = find_request(&handle, "alpha beta", 3, 1000);
    let ahead = answer(ahead.map(stated).to_vec(), partial("read_interrupted"));
    assert_eq!(fixture.find(&request).await, ahead);
    // As many equal rows held as one lookup takes are as open.
    let held = (0..64).map(|at| one(9, &format!("a-{at:02}"))).collect();
    fixture.script(vec![read(0, page(held, true)), cut(tied()), whole(None)]);
    let request = find_request(&handle, "alpha beta", 1, 1000);
    let nothing = answer(vec![], partial("read_interrupted"));
    assert_eq!(fixture.find(&request).await, nothing);
    // A page past the bound by a count that is no exact one, behind which the scan starts again and fails, at once or at the
    // whole ask for a page that has a tie of its own.
    let (fixture, handle) = bound_at_version_2(5).await;
    let newer = || vec![one(9, "m-9"), one(8, "m-8")];
    let first_pass = || {
        vec![
            read(0, counting(page_to(newer(), 7, ""), "ranked_at_most", 3)),
            read(0, page(vec![two(7, "max-key")], true)),
            cut(vec![two(7, "self-b"), two(7, "self-c")]),
        ]
    };
    let own_tie = || vec![cut(vec![one(9, "m-9"), one(9, "n-9")]), whole(None)];
    let request = find_request(&handle, "alpha beta gamma", 1, 1000);
    for second_pass in [vec![read(0, None)], own_tie()] {
        let mut script = first_pass();
        script.extend(second_pass);
        fixture.script(script);
        assert_eq!(fixture.find(&request).await, nothing);
    }
    // So with no row left of the bound at that page, whose rows are then all past it, and with a page of no count there.
    let (fixture, handle) = bound_at_version_2(4).await;
    let request = find_request(&handle, "alpha beta gamma", 1, 1000);
    for past in [
        first_pass().pop(),
        Some(read(0, page(vec![two(7, "self-b")], false))),
    ] {
        let mut script = first_pass();
        script.pop();
        script.extend(past);
        script.push(read(0, None));
        fixture.script(script);
        assert_eq!(fixture.find(&request).await, nothing);
    }
    // A page past the bound that has no tie at its own edge is as unused: by an exact count it is asked again whole, which
    // fails here, and by one that is no exact one the scan starts again and fails. Where it showed an equal of the held row,
    // that row is no result; where it showed none, the held row stands.
    let held = &["max-key"][..];
    for (case, is_exact, shown, returned) in [
        ("an exact count, an equal", true, "alpha beta", &[][..]),
        ("an exact count, no equal", true, "alpha", held),
        ("no exact count, an equal", false, "alpha beta", &[]),
        ("no exact count, no equal", false, "alpha", held),
    ] {
        let (fixture, handle) = bound_at_version_2(if is_exact { 3 } else { 6 }).await;
        let mut script = first_pass();
        script.pop();
        if is_exact {
            // Without the first page, whose count is an upper bound.
            script.remove(0);
        }
        script.push(cut(vec![one(7, "n-7"), memory(7, "self-b", shown)]));
        script.push(if is_exact { whole(None) } else { read(0, None) });
        if !returned.is_empty() {
            script.extend([lookup(0, returned), heads(0, returned)]);
        }
        fixture.script(script);
        let request = find_request(&handle, "alpha beta gamma", 1, 1000);
        let results = returned.iter().map(|id| stated(id)).collect();
        let expected = answer(results, partial("read_interrupted"));
        assert_eq!(fixture.find(&request).await, expected, "{case}");
    }
    // A group that the first pass left open stays open where the scan starts again inside its commit: the first pass had
    // asked the group's page again whole and holds its three rows, and the page past the bound shows two rows that rank
    // ahead of them, so the row that it left out can be one more equal.
    let (fixture, handle) = bound_at_version_2(8).await;
    let every = ["self-b", "self-c", "short-key"].map(|id| two(7, id));
    let better = ["t-7", "u-7"].map(|id| memory(7, id, "alpha beta gamma"));
    fixture.script(vec![
        read(0, counting(page_to(newer(), 7, ""), "ranked_at_most", 3)),
        cut(every[..2].to_vec()),
        whole(page(every.to_vec(), true)),
        cut(better.to_vec()),
        read(0, None),
    ]);
    let request = find_request(&handle, "alpha beta gamma", 1, 1000);
    assert_eq!(fixture.find(&request).await, nothing);
    // Nor does a row that ranks below them take a place.
    let (fixture, handle) = bound_at_version_2(6).await;
    let three = |id| memory(7, id, "alpha beta gamma");
    let newer = vec![one(10, "m-10"), one(9, "m-9"), one(8, "m-8")];
    fixture.script(vec![
        read(0, counting(page_to(newer, 7, ""), "ranked_at_most", 4)),
        read(0, page(vec![three("max-key"), two(7, "n-7")], true)),
        read(0, page(vec![three("self-b")], false)),
        read(0, None),
    ]);
    let request = find_request(&handle, "alpha beta gamma", 2, 1000);
    assert_eq!(fixture.find(&request).await, nothing);
    // On version 1 the rows of the first pass stand.
    let (fixture, handle) = Fixture::bound(4).await;
    let mut script = first_pass();
    script.pop();
    script.extend([
        read(0, page(vec![two(7, "self-b")], false)),
        read(0, None),
        lookup(0, &["max-key", "m-9"]),
        heads(0, &["max-key", "m-9"]),
    ]);
    fixture.script(script);
    let request = find_request(&handle, "alpha beta gamma", 2, 1000);
    let stand = ["max-key", "m-9"].map(result).to_vec();
    let stand = answer(stand, partial("read_interrupted"));
    assert_eq!(fixture.find(&request).await, stand);
    // A tie that the first pass settled stays settled where the second fails ahead of it.
    let (fixture, handle) = bound_at_version_2(6).await;
    let request = find_request(&handle, "alpha beta gamma", 1, 1000);
    let settled = || vec![two(9, "self-b"), two(9, "self-c")];
    let mut every = settled();
    every.push(two(9, "short-key"));
    fixture.script(vec![
        read(0, counting(page_to(settled(), 8, ""), "ranked_at_most", 3)),
        whole(page_to(every, 8, "")),
        read(
            0,
            counting(
                page_to(vec![one(8, "m-8"), one(7, "m-7")], 6, ""),
                "ranked_at_most",
                3,
            ),
        ),
        read(0, page(vec![one(6, "m-6"), one(5, "m-5")], true)),
        read(0, None),
        lookup(0, &["self-b", "self-c", "short-key"]),
        heads(0, &["short-key"]),
    ]);
    assert_eq!(fixture.find(&request).await, decided);
}

/// A memory whose stored author or applicability no answer can carry has a key, so it takes part in a tie. Where its key
/// puts it behind the cut it changes nothing, and where within, its place stays empty with `read_interrupted`: the lookup
/// names both rows either way, and the read of the heads the other one alone. A gateway that takes such a row for one
/// without a key gives no result in the first case.
#[tokio::test]
async fn a_tie_row_with_a_name_out_of_bounds_loses_by_its_key() {
    let both = ["max-key", "short-key"];
    let (fixture, handle) = bound_at_version_2(usize::MAX).await;
    for (member, name) in [("author", String::new()), ("applies_to", "n".repeat(257))] {
        for (at, returned, report) in [
            (0, &["short-key"][..], complete()),
            (1, &[], partial("read_interrupted")),
        ] {
            let mut rows = both.map(|id| memory(9, id, "alpha")).to_vec();
            rows[at]["decision"]["payload"][member] = json!(name);
            let mut script = vec![read(0, page(rows, false)), lookup(0, &both)];
            script.extend((!returned.is_empty()).then(|| heads(0, returned)));
            fixture.script(script);
            let request = find_request(&handle, "alpha", 1, 1000);
            let results = returned.iter().map(|id| stated(id)).collect();
            let found = fixture.find(&request).await;
            assert_eq!(found, answer(results, report), "{member} of {}", both[at]);
        }
    }
}

/// Under version 2 a tie at the cut is decided while the source's rows of the cut and the rows equal to the last of them
/// are no more than the ids of one lookup. One row more, and none of the equal rows is a result: the answer holds the rows
/// ahead of them alone, `partial` with `read_interrupted`, or with the scan's own gap where it met one, and the lookup
/// names none of them. The equal rows are counted over the pages of a scan. They move nothing where they lie behind the
/// cut: candidates ahead of them take every place, or a later page has the rows that do.
///
/// A gateway that cuts too many equal rows by object id answers `complete` here, one that returns the rows it holds of
/// them answers results beside `partial`, and one that lets a tie past its source's own cut set the gap answers `partial`
/// for rows behind the Find's.
#[tokio::test]
async fn a_tie_past_the_bound_is_partial() {
    let alpha = |seq, id: &str| memory(seq, id, "alpha");
    // As many equal rows as `ids` counts, the last of them with the least key.
    let tied = |ids: usize| {
        let mut rows: Vec<Value> = (1..ids)
            .map(|at| alpha(9, &format!("self-{at:02}")))
            .collect();
        rows.push(alpha(9, "short-key"));
        rows
    };
    let ahead_of = |rows: Vec<Value>| [vec![alpha(10, "m-10")], rows].concat();
    let within = ahead_of(tied(63));
    let ids: Vec<String> = (within.iter())
        .map(|row| row["object"]["object_id"].as_str().unwrap().to_owned())
        .collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    assert_eq!(ids.len(), daemon::kernel_routes::chain::MAX_CHAIN_IDS);
    let mut long = ahead_of(tied(70));
    let rest = long.split_off(40);
    let both = |id| memory(8, id, "alpha beta");
    let interrupted = || partial("read_interrupted");
    let (first, none) = (&["m-10"][..], &[][..]);
    let newer = &["m-8", "n-8"][..];
    let any = usize::MAX;
    for (case, bound, limit, ahead, pages, looked_up, returned, report) in [
        (
            "at the bound",
            any,
            2,
            0,
            vec![within],
            &ids[..],
            &["m-10", "short-key"][..],
            complete(),
        ),
        (
            "past it",
            any,
            2,
            0,
            vec![ahead_of(tied(64))],
            first,
            first,
            interrupted(),
        ),
        (
            "over two pages",
            any,
            2,
            0,
            vec![long, rest],
            first,
            first,
            interrupted(),
        ),
        (
            "from the first row",
            any,
            1,
            0,
            vec![tied(65)],
            none,
            none,
            interrupted(),
        ),
        (
            "by the Find's cut",
            any,
            3,
            1,
            vec![ahead_of(tied(64))],
            first,
            first,
            interrupted(),
        ),
        (
            "with an earlier gap",
            65,
            1,
            0,
            vec![tied(66)],
            none,
            none,
            partial("scan_bound"),
        ),
        (
            "just behind the cut",
            any,
            2,
            1,
            vec![ahead_of(tied(64))],
            first,
            first,
            complete(),
        ),
        (
            "behind candidates",
            any,
            2,
            2,
            vec![tied(65)],
            none,
            none,
            complete(),
        ),
        (
            "behind a later page",
            any,
            2,
            0,
            vec![tied(65), newer.iter().map(|id| both(id)).collect()],
            newer,
            newer,
            complete(),
        ),
    ] {
        let (fixture, handle) = bound_at_version_2(bound).await;
        let last = pages.len() - 1;
        let pages = pages.into_iter().enumerate();
        let mut script: Vec<Step> = pages
            .map(|(at, rows)| read(0, page(rows, at < last)))
            .collect();
        if !looked_up.is_empty() {
            script.extend([lookup(0, looked_up), heads(0, returned)]);
        }
        fixture.script(script);
        let request = behind_candidates(&handle, limit, ahead);
        let found = fixture.find(&request).await;
        assert_eq!(found, answer_behind(ahead, returned, report), "{case}");
    }
}

/// Under version 2 a tie at the cut is decided by the keys of all its rows. Where the first lookup gives one of them no
/// key, on either side of the cut, or the gateway does not name one, or the last row of the cut and the first behind it
/// have one key, none of them is a result: the answer is `partial` with `read_interrupted` and holds the row ahead of
/// them alone, here one of the same commit that holds more terms. A row behind the cut is asked for once: a further
/// lookup names the rows of the cut alone that the first left `unresolved`, and their keys then decide beside the others.
///
/// A row whose key puts it behind the cut changes nothing by what became of it since the scan, a correction among that,
/// nor do two there with one key. One that its key puts within the cut and that is no live head, or that no read serves,
/// leaves its place empty. Equal rows that all stand within the cut come in the order of their keys without the one that
/// is left out, and one left out ahead of a tie takes nothing from it.
///
/// A gateway that returns the rows of a tie that have a key, that decides by the keys it has, or that gives the last
/// place of the cut alone to the least key fails here, and so does one that takes a corrected row for one without a key.
#[tokio::test]
async fn a_tie_row_without_a_key_is_partial() {
    let unnamed = &"z".repeat(513)[..];
    let (gap, full) = (|| partial("read_interrupted"), complete);
    let ahead = &["a-9"][..];
    let of = |tied: &[&'static str]| [ahead, tied].concat();
    let trio = of(&["max-key", "self-b", "short-key"]);
    let pair = of(&["max-key", "short-key"]);
    let absent = of(&["absent", "max-key", "short-key"]);
    let behind = of(&["max-key", "short-key", "unresolved"]);
    let moved = of(&["max-key", "moved", "short-key"]);
    let four = of(&["max-key", "self-b", "short-key", "x-1"]);
    let [busy, spent, retried] = [
        ["busy", "short-key"],
        ["unresolved"; 2],
        ["unresolved", "short-key"],
    ]
    .map(|ids| of(&ids));
    // The first lookup's answer for `ids` with `members` in the place of its own in the entries at `positions`.
    let altered = |ids: &[&str], positions: &[usize], members: Value| {
        let mut step = lookup(0, ids);
        for at in positions {
            let entry = &mut step.body.as_mut().unwrap()["chains"][*at];
            entry
                .as_object_mut()
                .unwrap()
                .extend(members.as_object().unwrap().clone());
        }
        step
    };
    let same = || json!({"first_id": "self-same"});
    let answered = |ids: &[&str], words: &[&str]| chain(0, chains(words)).asking(ids);
    let at_9 = |ids: &[&'static str]| ids.iter().map(|id| (9, *id)).collect::<Vec<_>>();
    for (case, limit, rows, lookups, returned, report) in [
        (
            "none in the cut",
            2,
            at_9(&absent),
            vec![lookup(0, &absent)],
            ahead,
            gap(),
        ),
        (
            "none behind the cut",
            2,
            at_9(&behind),
            vec![lookup(0, &behind)],
            ahead,
            gap(),
        ),
        (
            "none, two in the cut",
            3,
            at_9(&absent),
            vec![lookup(0, &absent)],
            ahead,
            gap(),
        ),
        (
            "two in the cut",
            3,
            at_9(&four),
            vec![lookup(0, &four)],
            &["a-9", "x-1", "short-key"],
            full(),
        ),
        (
            "all in the cut",
            4,
            at_9(&absent),
            vec![lookup(0, &absent)],
            &["a-9", "short-key", "max-key"],
            gap(),
        ),
        (
            "asked again, none behind",
            2,
            at_9(&busy),
            vec![answered(&busy, &spent), lookup(0, &["busy"])],
            ahead,
            gap(),
        ),
        (
            "asked again",
            2,
            at_9(&pair),
            vec![answered(&pair, &retried), lookup(0, &["max-key"])],
            &["a-9", "short-key"],
            full(),
        ),
        (
            "one key at the cut",
            3,
            at_9(&trio),
            vec![altered(&trio, &[2, 3], same())],
            ahead,
            gap(),
        ),
        (
            "one key behind it",
            2,
            at_9(&trio),
            vec![altered(&trio, &[2, 3], same())],
            &["a-9", "max-key"],
            full(),
        ),
        (
            "corrected within",
            2,
            at_9(&moved),
            vec![lookup(0, &moved)],
            ahead,
            gap(),
        ),
        (
            "corrected behind",
            2,
            at_9(&pair),
            vec![altered(
                &pair,
                &[1],
                json!({"head_id": "new", "head_hops": 1}),
            )],
            &["a-9", "short-key"],
            full(),
        ),
        (
            "ended behind",
            2,
            at_9(&pair),
            vec![altered(&pair, &[1], json!({"head_live": false}))],
            &["a-9", "short-key"],
            full(),
        ),
        (
            "unserved",
            2,
            at_9(&of(&["hidden", "max-key"])),
            vec![lookup(0, &of(&["hidden", "max-key"]))],
            &["a-9", "hidden"],
            gap(),
        ),
        (
            "unnamed",
            2,
            vec![(9, "a-9"), (9, "max-key"), (9, unnamed)],
            vec![lookup(0, ahead)],
            ahead,
            gap(),
        ),
        (
            "unnamed in the cut",
            2,
            vec![(9, "max-key"), (9, unnamed), (8, "m-8")],
            vec![lookup(0, &["max-key"])],
            &["max-key"],
            gap(),
        ),
        (
            "unnamed ahead",
            2,
            vec![(10, unnamed), (9, "max-key"), (9, "unresolved")],
            vec![lookup(0, &["max-key", "unresolved"])],
            &[],
            gap(),
        ),
        (
            "none ahead",
            2,
            vec![(10, "absent"), (9, "max-key"), (9, "short-key")],
            vec![lookup(0, &absent[1..])],
            &["short-key"],
            gap(),
        ),
    ] {
        let (fixture, handle) = bound_at_version_2(usize::MAX).await;
        let text = |id| if id == "a-9" { "alpha beta" } else { "alpha" };
        let rows = rows.into_iter().map(|(seq, id)| memory(seq, id, text(id)));
        let mut script = vec![read(0, page(rows.collect(), false))];
        script.extend(lookups);
        script.extend((!returned.is_empty()).then(|| heads(0, returned)));
        fixture.script(script);
        let request = find_request(&handle, "alpha beta", limit, 1000);
        let found = fixture.find(&request).await;
        let served = returned.iter().filter(|id| **id != "hidden");
        let results = served.map(|id| stated(id)).collect();
        assert_eq!(found, answer(results, report), "{case}");
    }
}

/// PC4, PC5, FD3: a first page that fails, as when the daemon is lost, that the daemon does not serve, or whose
/// answer holds no page, and a
/// budget that ends before the first page, answer `unavailable` and never an empty `complete`; nothing is sent behind
/// a failed page but the ask for it whole.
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
        edited(one(), |body| {
            body["rows"][0].as_object_mut().unwrap().remove("scope_id")
        }),
        edited(one(), |body| body["rows"][0]["scope_id"] = Value::Null),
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

/// K3: `memory` takes no `candidates`, so a Find of it that carries them is refused with `malformed_request` before its
/// handle is weighed, and nothing reaches the daemon.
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
/// scan that read the clock only between calls would answer this page `complete`. The budget is read ahead of the
/// query's terms too, which the page's time limit shows, and a query with no term answers on that reading and on
/// its own. The budget is read again behind the keys, and for the gap of a kept row whose id the gateway does not
/// name.
#[tokio::test]
async fn a_page_whose_matching_outlasts_the_budget_stops_with_deadline() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    // Behind this Find the gateway knows that memory is on and that the store has a commit, and asks no more.
    fixture.script(vec![read(0, page(vec![], false))]);
    fixture.find(&find_request(&handle, "alpha", 2, 50)).await;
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
        fixture.calls(),
        [Call::Read(None, asks("alpha", 512), limit_ms(48))],
        "no chain lookup past the deadline"
    );
    // If the budget expires during the final row's match check, `find` returns `partial("deadline")` even on the
    // final page. The clock is read four times ahead of that check: at the receipt, before the query's terms are
    // read, before the page is asked for and once its answer is in.
    fixture.script(vec![read(0, page(vec![memory(1, "m-1", "gamma")], false))]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 4)).await;
    assert_eq!(found, answer(vec![], partial("deadline")));
    assert_eq!(
        fixture.calls(),
        [Call::Read(None, asks("alpha", 512), limit_ms(2))]
    );
    // The check behind the scan is the reading after that one, the sixth. At 5 ms the row is matched in time, matches
    // no term, and the check behind the scan finds the budget spent: `partial` with `deadline`; at 6 ms the answer is
    // `complete` with no result.
    for (deadline_ms, report) in [(5, partial("deadline")), (6, complete())] {
        fixture.script(vec![read(0, page(vec![memory(1, "m-1", "gamma")], false))]);
        let found = fixture
            .find(&find_request(&handle, "alpha", 2, deadline_ms))
            .await;
        assert_eq!(found, answer(vec![], report), "{deadline_ms} ms");
        assert_eq!(fixture.calls().len(), 1, "{deadline_ms} ms");
    }
    // A matching row whose id is longer than a key is dropped ahead of the lookup, and the gap for it comes from
    // the budget, read behind the row's match: `deadline` where it is spent, else `read_interrupted`. The gap is
    // the eighth reading and the check behind the keys the ninth, so at 9 ms time is left at both.
    // With an 8 ms budget, the gap check has 1 ms remaining; the check after `keys` has 0 ms remaining.
    // Where a named row stands below the unnamed one, each row's check is one more reading ahead of the gap's, the
    // ninth: at 8 ms the budget is spent there and the gap is `deadline`, as for the row alone; at 9 ms 1 ms is
    // left there, and the named row's lookup, which the spent budget then keeps unsent, does not replace that first
    // cause.
    let unnamed = "u".repeat(513);
    let alone = vec![memory(1, &unnamed, "alpha")];
    let above_a_named_row = vec![memory(2, &unnamed, "alpha"), memory(1, "m-1", "alpha")];
    for (rows, deadline_ms, gap) in [
        (&alone, 7, "deadline"),
        (&alone, 8, "read_interrupted"),
        (&alone, 9, "read_interrupted"),
        (&above_a_named_row, 8, "deadline"),
        (&above_a_named_row, 9, "read_interrupted"),
    ] {
        fixture.script(vec![read(0, page(rows.clone(), false))]);
        let found = fixture
            .find(&find_request(&handle, "alpha", 2, deadline_ms))
            .await;
        let case = format!("{} rows, {deadline_ms} ms", rows.len());
        assert_eq!(found, answer(vec![], partial(gap)), "{case}");
        assert_eq!(
            fixture.calls().len(),
            1,
            "{case}: no row is named in a call"
        );
    }
    // A query with no term reads the clock at the receipt, at the check ahead of the terms, ahead of the question on the
    // memory, behind its answer and at the last check. At 2 ms no time is left for the question, and at 4 ms none at the
    // last check, so the source is `unavailable`, which a branch that answers `complete` on a spent budget fails; at 5 ms
    // it is `complete`.
    for (deadline_ms, report) in [
        (2, outcome("unavailable")),
        (4, outcome("unavailable")),
        (5, complete()),
    ] {
        let asked = usize::from(deadline_ms > 2);
        fixture.script((0..asked).map(|_| look(Ok(1))).collect());
        let found = fixture
            .find(&find_request(&handle, "", 2, deadline_ms))
            .await;
        assert_eq!(found, answer(vec![], report), "deadline {deadline_ms} ms");
        assert_eq!(fixture.calls().len(), asked, "deadline {deadline_ms} ms");
    }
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
    let mut worded = with_caution(lookup(0, &ids), 0, Some("disputed"));
    worded = with_caution(worded, 1, Some("outdated"));
    // The tip stands at 93, past the scan's snapshot of 90: later reads are pinned to the first heads answer.
    let tip = |mut step: Step| {
        step.body.as_mut().unwrap()["known_as_of"] = json!(93);
        step
    };
    fixture.script(vec![
        read(0, page(rows(), false)),
        worded,
        tip(heads_page(&["m-1"], true).asking(&ids)),
        tip(heads_page(&["m-3"], true).asking(&["m-3", "m-2"])),
        tip(heads_page(&["m-2"], false).asking(&["m-2"])),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 3, 1000)).await;
    let results: Vec<Value> = ids.iter().map(|id| result(id)).collect();
    let mut labeled = results.clone();
    labeled[0]["label"] = json!("disputed");
    labeled[1]["label"] = json!("outdated");
    assert_eq!(found, answer(labeled, complete()));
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

/// PC4, FD3: a daemon lost at any call of a Find answers that Find `unavailable`, whatever time is left, on a later
/// page as on the first, and in the chain lookup or a read of the heads: no result of the pages read before is
/// kept. A call the daemon fails while the connection stands is `read_interrupted` instead, and one that outlasts
/// the budget `deadline`.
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

    // A connection that drops as the budget expires on the second read is a loss too: `unavailable`, where the
    // budget's end behind a page with the connection standing is `partial` with `deadline`.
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
    fixture.script(vec![first(), read(5000, None)]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], partial("deadline")), "a late failure");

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

/// When a Find or Read call detects a closed daemon connection, including at budget expiry, or the end of the Bind's own
/// route, `serve` answers that
/// call `unavailable` before returning `Served::Lost`. The log's duration is the time the request's calls took on the gateway's
/// clock, in microseconds: the clock stands still but for the scripted calls, so a call that outlasts its limit of
/// one second, or that ends as it does, makes it 1,000,000.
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
    let (at_once_us, limit_us) = (0, 1_000_000);
    let cases = [
        (&found, vec![lost(Kind::Read)], Served::Lost, at_once_us),
        (
            &read_line,
            vec![lost(Kind::Chain)],
            Served::Lost,
            at_once_us,
        ),
        (&found, vec![late()], Served::Lost, limit_us),
        (
            &found,
            vec![route_ended(Kind::Read)],
            Served::Lost,
            at_once_us,
        ),
        (
            &read_line,
            vec![route_ended(Kind::Chain)],
            Served::Lost,
            at_once_us,
        ),
        (&found, vec![first(), late()], Served::Lost, limit_us),
        (
            &found,
            vec![read(0, refused_root())],
            Served::Ended,
            at_once_us,
        ),
        (
            &read_line,
            vec![chain(0, refused_root())],
            Served::Ended,
            at_once_us,
        ),
        (&found, vec![read(0, None)], Served::Ended, at_once_us),
        (&found, vec![read(5000, None)], Served::Ended, limit_us),
        (&read_line, vec![chain(0, None)], Served::Ended, at_once_us),
        (&read_line, vec![chain(250, None)], Served::Ended, 250_000),
    ];
    for (request, script, ended, took_us) in cases {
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
        assert_eq!(notes[0]["duration_us"], json!(took_us), "{input}");
        if !lost {
            // The line behind makes no call, so its duration starts at its own receipt.
            assert_eq!(notes[1]["duration_us"], json!(0), "{input}");
        }

        let sent = fixture.calls();
        assert_eq!(sent.len(), calls, "{input}");
        let (Call::Read(_, _, limit) | Call::Chain(_, limit) | Call::Heads(_, _, limit)) = &sent[0]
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

/// A reader that runs `before` ahead of its first read, as a host whose next line follows an event.
struct Before<F, R>(Option<F>, R);

impl<F: FnOnce(), R: std::io::Read> std::io::Read for Before<F, R> {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        if let Some(before) = self.0.take() {
            before();
        }
        self.1.read(buffer)
    }
}

/// The wall time as `serve` reads it, in milliseconds.
pub(super) fn wall_ms() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    u64::try_from(now.as_millis()).unwrap()
}

/// A line's duration starts at its receipt: the scripted clock passes five seconds while `serve` waits for the
/// second of two Read lines, and that line's `duration_us` is the 250 ms of its own lookup, as the first line's is
/// the 100 ms of its own. A `serve` that started the duration ahead of its wait for the line would log 5,250,000.
#[tokio::test]
async fn serve_times_each_line_from_its_receipt() {
    let (mut fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    fixture.script(vec![chain(100, None), chain(250, None)]);
    let line = |request_id: &str| {
        let mut read = read_request(&handle, "m-1", 1, 1000);
        read.request_id = request_id.to_owned();
        serde_json::to_string(&Request::Read(read)).unwrap() + "\n"
    };
    let (first, second) = (line("r-1"), line("r-2"));
    let clock = fixture.double.clock.clone();
    let waited = Before(
        Some(move || clock.pass(Duration::from_secs(5))),
        second.as_bytes(),
    );
    let input = std::io::BufReader::new(std::io::Read::chain(first.as_bytes(), waited));
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve(&mut fixture.gateway, input, &mut output, &mut log)
        .await
        .unwrap();
    assert_eq!(served, Served::Ended);
    let durations: Vec<Value> = String::from_utf8(log)
        .unwrap()
        .split_terminator('\n')
        .map(|line| serde_json::from_str::<Value>(line).unwrap()["duration_us"].clone())
        .collect();
    assert_eq!(durations, [json!(100_000), json!(250_000), Value::Null]);
    assert_eq!(fixture.calls().len(), 2);
}

/// S3: a request's receive instant is the moment `serve` read its line, as wall time too, which decides what has
/// expired. Of two equal Find lines, the first finds a rejected approach that expires in an hour. The second line's
/// page holds one that expires behind the first line's receipt and ahead of the second's, since the reader scripts
/// it just before it hands the second line over: that line finds nothing and sends its page's read alone. A `serve`
/// that judged the second line at the wall time of its start, or of the first line, would find the row and send a
/// chain lookup the script does not hold.
#[tokio::test]
async fn serve_judges_expiry_at_the_wall_time_each_line_was_read() {
    let (mut fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let scan = |expires_ms| {
        read(
            0,
            page(vec![rejected(9, "x-9", "alpha", expires_ms)], false),
        )
    };
    fixture.script(vec![
        scan(wall_ms() + 3_600_000),
        lookup(0, &["x-9"]),
        heads(0, &["x-9"]),
    ]);
    let find = Request::Find(find_request(&handle, "alpha", 2, 1000));
    let line = serde_json::to_string(&find).unwrap() + "\n";
    let double = fixture.double.clone();
    let expiring = move || {
        let expires_ms = wall_ms() + 1;
        std::thread::sleep(Duration::from_millis(2));
        let mut script = double.script.lock().unwrap();
        script.steps.push_back(scan(expires_ms));
    };
    let later = Before(Some(expiring), line.as_bytes());
    let input = std::io::BufReader::new(std::io::Read::chain(line.as_bytes(), later));
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve(&mut fixture.gateway, input, &mut output, &mut log)
        .await
        .unwrap();
    assert_eq!(served, Served::Ended);
    let answers: Vec<Value> = String::from_utf8(output)
        .unwrap()
        .split_terminator('\n')
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert_eq!(
        answers,
        [
            answer(vec![result("x-9")], complete()),
            answer(vec![], complete()),
        ]
    );
    assert_eq!(fixture.calls().len(), 4);
}

/// A binding of version 1 whose Bind lists an alias and `reach` maps nothing: its `reach` is `denied` under the line's
/// request id with no call, and the binding serves on: a Find of the alias and `memory` reports the alias
/// `denied`, as before any `reach`, and searches `memory` alone. A gateway that took the line or
/// ended at it fails here.
#[tokio::test]
async fn a_version_1_binding_denies_a_reach_and_serves_on() {
    let mut fixture = Fixture::new();
    let bind = BindRequest {
        sources: vec!["memory".to_owned(), "team".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned(), "reach".to_owned()],
        ..bind_request("b-1", &[1], "ws-alpha", "p-1")
    };
    let bound = serde_json::to_value(fixture.gateway.bind(&bind).await).unwrap();
    assert_eq!(bound["version"], json!(1));
    let handle = bound["handle"].as_str().unwrap();
    fixture.calls();
    fixture.script(vec![read(0, page(vec![], false))]);
    let reach = json!({"reach": {"request_id": "h-1", "handle": handle,
        "sources": [{"source": "team", "workspace": "ws-9"}]}});
    let mut find = find_request(handle, "alpha", 2, 1000);
    find.sources = vec!["team".to_owned(), "memory".to_owned()];
    let input = format!("{reach}\n{}\n", json!({"find": find}));
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve(
        &mut fixture.gateway,
        input.as_bytes(),
        &mut output,
        &mut log,
    );
    assert_eq!(served.await.unwrap(), Served::Ended);
    assert_eq!(
        json_lines(output),
        [
            json!({"request_id": "h-1", "outcome": "denied"}),
            json!({"request_id": "f-1", "results": [],
                "sources": [{"source": "team", "outcome": "denied"}, complete()]}),
        ]
    );
    assert_eq!(json_lines(log)[0]["outcome"], "denied");
    assert_eq!(fixture.calls().len(), 1, "the Find's page alone");
}

/// A read by id that the daemon does not take is a request for a page as a scan's is. So is the whole page that a
/// scan asks for behind a ranked one whose call failed for another reason: the daemon refused the ask without `top`.
#[tokio::test]
async fn a_read_or_a_whole_page_the_daemon_does_not_take_names_another_build() {
    let refused = |step: Step| Step {
        when: When::Refused,
        ..step
    };
    let by_id: fn(&str) -> Request = |handle| Request::Read(read_request(handle, "m-1", 1, 1000));
    let scan: fn(&str) -> Request =
        |handle| Request::Find(find_request(handle, "alpha beta", 4, 1000));
    let cases = [
        (
            usize::MAX,
            by_id,
            vec![lookup(0, &["m-1"]), refused(heads_failed())],
            "/outcome",
        ),
        (
            10,
            scan,
            vec![read(0, None), refused(whole(None))],
            "/sources/0/outcome",
        ),
    ];
    for (scan_bound, request, script, outcome) in cases {
        let (mut fixture, handle) = Fixture::bound(scan_bound).await;
        fixture.script(script);
        let arrivals = [arrival(request(&handle), fixture.double.clock.now())];
        let (mut answers, mut log) = (Vec::new(), Vec::new());
        let ended = serve_arrivals(&mut fixture.gateway, arrivals, &mut answers, &mut log).await;
        assert_eq!(ended.unwrap(), Served::Ended);
        let answer = &json_lines(answers)[0];
        assert_eq!(
            answer.pointer(outcome),
            Some(&json!("unavailable")),
            "{answer}"
        );
        let events: Vec<Value> = (json_lines(log).iter())
            .map(|line| line["event"].clone())
            .collect();
        assert_eq!(
            events,
            ["answered", "another_build", "input_ended"],
            "{answer}"
        );
        fixture.calls();
    }
}

/// A line of `request` as a client writes it, which arrived at `at` on the gateway's clock.
fn arrival(request: Request, at: Instant) -> std::io::Result<Arrival> {
    Ok(Arrival {
        line: Some(serde_json::to_vec(&request).unwrap()),
        at,
    })
}

/// The lines of `bytes` as JSON values.
pub(super) fn json_lines(bytes: Vec<u8>) -> Vec<Value> {
    String::from_utf8(bytes)
        .unwrap()
        .split_terminator('\n')
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// The time limit of each call.
fn limits(calls: &[Call]) -> Vec<Duration> {
    calls
        .iter()
        .map(|call| match call {
            Call::Read(_, _, limit) | Call::Chain(_, limit) | Call::Heads(_, _, limit) => *limit,
            Call::Open => panic!("a Find opened a route"),
        })
        .collect()
}

/// G2, the lookup rule as it stands: two Finds of one second arrive together, and the first holds the gateway
/// 400 ms. The second has its whole deadline from its take-up: its first lookup takes 300 ms and leaves one of its
/// two rows unresolved, 700 ms are left, at least twice 300 ms, so the row is asked again and the Find answers
/// `complete` with both rows, its calls limited to 1 s, 1 s, 700 ms and 700 ms. A budget shortened by the wait would
/// leave 300 ms behind the first lookup, send no second one and answer `partial` with `read_interrupted`.
#[tokio::test]
async fn a_find_behind_another_has_its_whole_deadline_for_the_lookup_rule() {
    let (mut fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let rows = vec![memory(4, "m-4", "alpha"), memory(3, "busy", "alpha")];
    fixture.script(vec![
        read(400, page(vec![], false)),
        read(0, page(rows, false)),
        Step {
            took: limit_ms(300),
            ..chain(0, chains(&["m-4", "unresolved"])).asking(&["m-4", "busy"])
        },
        with_caution(lookup(0, &["busy"]), 0, Some("outdated")),
        heads(0, &["m-4", "busy"]),
    ]);
    let mut holding = find_request(&handle, "alpha", 2, 1000);
    holding.request_id = "f-0".to_owned();
    let at = fixture.double.clock.now();
    let arrivals = [
        arrival(Request::Find(holding), at),
        arrival(Request::Find(find_request(&handle, "alpha", 2, 1000)), at),
    ];
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve_arrivals(&mut fixture.gateway, arrivals, &mut output, &mut log)
        .await
        .unwrap();
    assert_eq!(served, Served::Ended);
    let mut retried = result("busy");
    retried["label"] = json!("outdated");
    let mut held = answer(vec![], complete());
    held["request_id"] = json!("f-0");
    assert_eq!(
        json_lines(output),
        [held, answer(vec![result("m-4"), retried], complete())]
    );
    let sent = limits(&fixture.calls());
    assert_eq!(sent[1..], [1000, 1000, 700, 700].map(limit_ms));
}

/// G1, G2 and the log, every value worked by hand from the script's clock, which moves by each call's time alone.
/// Ten lines arrive together and the eighth, `f-past`, a nanosecond before them; the first, a Find of 2 s, holds the
/// gateway 1,251 ms, so each line behind it up to the Find of 2 s waited 1,251 ms, the eighth a nanosecond more. A
/// Find and a Read of 1 s waited longer than their deadline and the grace of 250 ms: each answers `unavailable` with
/// no call.
/// A Find and a Read of 1 s of an unknown handle answer `denied`, as their check gives, with no call, and a second
/// Bind answers `already_bound`. A Find and a Read of 1,001 ms waited exactly their deadline and the grace and are
/// worked, each call limited to its whole 1,001 ms; the same Find arrived a nanosecond earlier is shed. A Find of 2 s
/// is worked with its whole 2 s from its take-up, and a Read of 2 s behind it, which waited 1,261 ms, too. Each
/// `answered` line holds its wait and a `duration_us` from its take-up: 1,251 ms for the first, 0 for a line that
/// made no call or a call that took no time, and 10 ms for the Find of 2 s.
///
/// A gateway that sheds nothing sends the shed lines' calls, which the script does not hold; one that sheds at
/// the deadline with no grace sheds the Find and the Read of 1,001 ms; one that sheds ahead of the checks answers an
/// unknown handle `unavailable`; one that judges the edge in whole milliseconds works the Find a nanosecond past it;
/// and one that counts a budget from the arrival answers the lines of 1,001 ms `unavailable` and limits the Find and
/// the Read of 2 s to 749 ms.
#[tokio::test]
async fn a_find_or_read_that_waited_past_its_deadline_and_the_grace_is_shed_with_no_call() {
    let (mut fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    fixture.script(vec![
        read(1251, page(vec![], false)),
        read(0, page(vec![], false)),
        chain(0, chain_state("absent")),
        read(10, page(vec![], false)),
        chain(0, chain_state("absent")),
    ]);
    let find = |request_id: &str, handle: &str, deadline_ms| {
        let mut find = find_request(handle, "alpha", 2, deadline_ms);
        find.request_id = request_id.to_owned();
        Request::Find(find)
    };
    let mut shed_read = read_request(&handle, "m-1", 1, 1000);
    shed_read.request_id = "r-shed".to_owned();
    let mut unknown_read = read_request("h-unknown", "m-1", 1, 1000);
    unknown_read.request_id = "r-unknown".to_owned();
    let mut whole_read = read_request(&handle, "m-1", 1, 2000);
    whole_read.request_id = "r-whole".to_owned();
    let mut edge_read = read_request(&handle, "m-1", 1, 1001);
    edge_read.request_id = "r-edge".to_owned();
    let at = fixture.double.clock.now();
    let arrivals = [
        arrival(find("f-hold", &handle, 2000), at),
        arrival(find("f-shed", &handle, 1000), at),
        arrival(Request::Read(shed_read), at),
        arrival(find("f-unknown", "h-unknown", 1000), at),
        arrival(Request::Read(unknown_read), at),
        arrival(
            Request::Bind(bind_request("b-2", &[1], "ws-alpha", "p-1")),
            at,
        ),
        arrival(find("f-edge", &handle, 1001), at),
        arrival(find("f-past", &handle, 1001), at - Duration::from_nanos(1)),
        arrival(Request::Read(edge_read), at),
        arrival(find("f-whole", &handle, 2000), at),
        arrival(Request::Read(whole_read), at),
    ];
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve_arrivals(&mut fixture.gateway, arrivals, &mut output, &mut log)
        .await
        .unwrap();
    assert_eq!(served, Served::Ended);
    let found = |request_id: &str, report: Value| json!({"request_id": request_id, "results": [], "sources": [report]});
    assert_eq!(
        json_lines(output),
        [
            found("f-hold", complete()),
            found("f-shed", outcome("unavailable")),
            json!({"request_id": "r-shed", "outcome": "unavailable"}),
            found("f-unknown", outcome("denied")),
            json!({"request_id": "r-unknown", "outcome": "denied"}),
            json!({"request_id": "b-2", "refusal": "already_bound"}),
            found("f-edge", complete()),
            found("f-past", outcome("unavailable")),
            json!({"request_id": "r-edge", "outcome": "missing"}),
            found("f-whole", complete()),
            json!({"request_id": "r-whole", "outcome": "missing"}),
        ]
    );
    assert_eq!(
        limits(&fixture.calls()),
        [2000, 1001, 1001, 2000, 2000].map(limit_ms)
    );
    let answered = |request_id: &str, outcome: &str, duration_us: u64, wait_us: u64| {
        json!({"event": "answered", "request_id": request_id, "outcome": outcome,
            "duration_us": duration_us, "wait_us": wait_us})
    };
    assert_eq!(
        json_lines(log),
        [
            answered("f-hold", "complete", 1_251_000, 0),
            answered("f-shed", "unavailable", 0, 1_251_000),
            answered("r-shed", "unavailable", 0, 1_251_000),
            answered("f-unknown", "denied", 0, 1_251_000),
            answered("r-unknown", "denied", 0, 1_251_000),
            answered("b-2", "already_bound", 0, 1_251_000),
            answered("f-edge", "complete", 0, 1_251_000),
            answered("f-past", "unavailable", 0, 1_251_000),
            answered("r-edge", "missing", 0, 1_251_000),
            answered("f-whole", "complete", 10_000, 1_251_000),
            answered("r-whole", "missing", 0, 1_261_000),
            json!({"event": "input_ended"}),
        ]
    );
}

/// G2: a line read ahead of its turn is judged for expiry at the wall time of its take-up. Of two equal Find lines
/// that arrived together, the first finds a rejected approach that expires in an hour. The second line's page holds
/// one that expires ahead of the second line's take-up, since the arrivals script it just before they hand that line
/// over: that line finds nothing and sends its page's read alone. A gateway that judged the second line at the wall
/// time of the first line's take-up would find the row and send a chain lookup the script does not hold.
#[tokio::test]
async fn serve_arrivals_judges_expiry_at_the_wall_time_of_each_take_up() {
    let (mut fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let scan = |took_ms, expires_ms| {
        read(
            took_ms,
            page(vec![rejected(9, "x-9", "alpha", expires_ms)], false),
        )
    };
    fixture.script(vec![
        scan(400, wall_ms() + 3_600_000),
        lookup(0, &["x-9"]),
        heads(0, &["x-9"]),
    ]);
    let find = || Request::Find(find_request(&handle, "alpha", 2, 1000));
    let at = fixture.double.clock.now();
    let double = fixture.double.clone();
    let second = find();
    let expiring = move || {
        let expires_ms = wall_ms() + 1;
        std::thread::sleep(Duration::from_millis(2));
        double
            .script
            .lock()
            .unwrap()
            .steps
            .push_back(scan(0, expires_ms));
        arrival(second, at)
    };
    let arrivals = std::iter::once(arrival(find(), at)).chain(std::iter::once_with(expiring));
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve_arrivals(&mut fixture.gateway, arrivals, &mut output, &mut log)
        .await
        .unwrap();
    assert_eq!(served, Served::Ended);
    assert_eq!(
        json_lines(output),
        [
            answer(vec![result("x-9")], complete()),
            answer(vec![], complete()),
        ]
    );
    assert_eq!(fixture.calls().len(), 4);
    let waits: Vec<Value> = json_lines(log)
        .iter()
        .map(|note| note["wait_us"].clone())
        .collect();
    assert_eq!(waits, [json!(0), json!(400_000), Value::Null]);
}

/// The gateway preserves validation and source-access outcomes for shed requests; only the held request reaches the
/// daemon.
#[tokio::test]
async fn a_shed_line_that_fails_a_check_answers_as_the_check_gives() {
    let (mut fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    fixture.script(vec![read(1251, page(vec![], false))]);
    let find = |request_id: &str| FindRequest {
        request_id: request_id.to_owned(),
        ..find_request(&handle, "alpha", 2, 1000)
    };
    let mut holding = find("f-hold");
    holding.deadline_ms = 2000;
    // First among the members, whatever order the JSON library writes an object's in.
    let named = json!(Request::Find(find("f-named"))).to_string();
    let named = named.replacen(r#"{"find":{"#, r#"{"find":{"project":"opencode","#, 1);
    let candidates = FindRequest {
        candidates: Some(vec![]),
        ..find("f-candidates")
    };
    let two = FindRequest {
        sources: vec!["other".to_owned(), "memory".to_owned()],
        ..find("f-two")
    };
    let blank = FindRequest {
        query: String::new(),
        ..find("f-blank")
    };
    let other = ReadRequest {
        request_id: "r-other".to_owned(),
        source: "other".to_owned(),
        ..read_request(&handle, "m-1", 1, 1000)
    };
    let at = fixture.double.clock.now();
    let arrivals = [
        arrival(Request::Find(holding), at),
        Ok(Arrival {
            line: Some(named.into_bytes()),
            at,
        }),
        arrival(Request::Find(candidates), at),
        arrival(Request::Find(two), at),
        arrival(Request::Find(blank), at),
        arrival(Request::Read(other), at),
    ];
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve_arrivals(&mut fixture.gateway, arrivals, &mut output, &mut log)
        .await
        .unwrap();
    assert_eq!(served, Served::Ended);
    let refused =
        |request_id: &str| json!({"request_id": request_id, "refusal": "malformed_request"});
    assert_eq!(
        json_lines(output),
        [
            json!({"request_id": "f-hold", "results": [], "sources": [complete()]}),
            refused("f-named"),
            refused("f-candidates"),
            json!({"request_id": "f-two", "results": [], "sources": [
                {"source": "other", "outcome": "denied"},
                {"source": "memory", "outcome": "unavailable"},
            ]}),
            json!({"request_id": "f-blank", "results": [], "sources": [outcome("unavailable")]}),
            json!({"request_id": "r-other", "outcome": "denied"}),
        ]
    );
    assert_eq!(limits(&fixture.calls()), [limit_ms(2000)]);
    let answered = |request_id: &str, outcome: &str, wait_us: u64| {
        json!({"event": "answered", "request_id": request_id, "outcome": outcome,
            "duration_us": 0, "wait_us": wait_us})
    };
    let mut held = answered("f-hold", "complete", 0);
    held["duration_us"] = json!(1_251_000);
    let faulted = |request_id: &str, fault: Value| {
        let mut note = answered(request_id, "malformed_request", 1_251_000);
        note["fault"] = fault;
        note
    };
    assert_eq!(
        json_lines(log),
        [
            held,
            faulted("f-named", json!({"what": "unknown_member", "place": 1})),
            faulted(
                "f-candidates",
                json!({"what": "not_served", "member": "candidates"})
            ),
            answered("f-two", "unavailable", 1_251_000),
            answered("f-blank", "unavailable", 1_251_000),
            answered("r-other", "denied", 1_251_000),
            json!({"event": "input_ended"}),
        ]
    );
}

#[tokio::test]
async fn serve_arrivals_takes_no_arrival_once_the_daemon_is_lost() {
    let (mut fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    fixture.script(vec![lost(Kind::Read)]);
    let mut behind = find_request(&handle, "alpha", 2, 1000);
    behind.request_id = "f-2".to_owned();
    let at = fixture.double.clock.now();
    let mut arrivals = [
        arrival(Request::Find(find_request(&handle, "alpha", 2, 1000)), at),
        arrival(Request::Find(behind), at),
    ]
    .into_iter();
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve_arrivals(
        &mut fixture.gateway,
        arrivals.by_ref(),
        &mut output,
        &mut log,
    )
    .await
    .unwrap();
    assert_eq!(served, Served::Lost);
    assert_eq!(json_lines(output), [answer(vec![], outcome("unavailable"))]);
    assert_eq!(fixture.calls().len(), 1);
    let events: Vec<Value> = json_lines(log)
        .iter()
        .map(|note| note["event"].clone())
        .collect();
    assert_eq!(events, [json!("answered"), json!("daemon_lost")]);
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve_arrivals(
        &mut fixture.gateway,
        arrivals.by_ref(),
        &mut output,
        &mut log,
    )
    .await
    .unwrap();
    assert_eq!(served, Served::Lost);
    assert!(output.is_empty());
    assert_eq!(json_lines(log), [json!({"event": "daemon_lost"})]);
    assert_eq!(arrivals.count(), 1, "a lost gateway took an arrival");
}

/// One `kernel.chain` entry for a key that leads to the head `head_id` at the stored `revision`, whose own chain's
/// first id is `key`; a live head's caution is `inferred`, and a head that is not live has none, as the route
/// answers it.
fn chain_to(head_id: &str, key: &str, revision: i64, live: bool) -> Option<Value> {
    Some(json!({
        "chains": [resolved_entry("asked", head_id, key, revision, live)],
        "state": {"kind": "available"},
    }))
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

pub(super) fn read_request(
    handle: &str,
    key: &str,
    revision: u64,
    deadline_ms: u32,
) -> ReadRequest {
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

/// KR1: the head's own object id is no key, so its length is not held to a key's bounds. A head whose id passes 512
/// bytes, which only a store an earlier build wrote holds, is read under the key that leads to it: the key at the
/// head's revision answers its content, and at an older revision answers `changed`.
#[tokio::test]
async fn a_head_id_past_a_keys_bound_is_read_under_its_key() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let long = "s".repeat(513);
    let limit = limit_ms(1000);
    let content = read_outcome(json!({
        "outcome": "content",
        "revision": 2,
        "content": {"category": "PATTERN", "summary": "the head's summary", "rationale": "the head's rationale"},
        "provenance": {"source_kind": "assistant", "lineage": "eidnara_memory", "label": "inferred", "scope": "workspace"},
    }));
    for (revision, expected) in [(2, content), (1, changed("short", 2))] {
        fixture.script(vec![
            chain(0, chain_to(&long, "short", 2, true)),
            head_rows(vec![head(&long, 2)]),
        ]);
        let answer = fixture
            .read(&read_request(&handle, "short", revision, 1000))
            .await;
        assert_eq!(answer, expected, "at {revision}");
        assert_eq!(
            fixture.calls(),
            [
                Call::Chain(vec!["short".to_owned()], limit),
                Call::Heads(vec![long.clone()], None, limit),
            ],
            "at {revision}"
        );
    }
}

/// K8, IS2: the head is read before keys or revisions are compared. The current key at the head's revision
/// answers the head's text and provenance from that read, also from a truncated page that holds the head's row;
/// another revision, and another key at the head's own number, answer `changed` with the current pair. A key that
/// leads nowhere answers `missing` from one lookup, and so does a head the lookup reports as not live or at a
/// revision outside the contract's range, which is never read, while a head at 0 or at the highest revision is
/// read; a served head that is no memory the contract serves, among them one whose mark contradicts its `labeled`
/// flag or whose mark or class is a word the gateway does not know, answers `missing` whatever revision the
/// request holds, so it never names a revision.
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
            chain(0, chain_to("h-1", "current", 3, true)),
            head_rows(vec![head("h-1", 3)]),
        ]);
        let answer = fixture
            .read(&read_request(&handle, key, revision, 1000))
            .await;
        assert_eq!(answer, expected, "{key} at {revision}");
        assert_eq!(fixture.calls(), [lookup(key), read_head.clone()]);
    }
    fixture.script(vec![
        chain(0, chain_to("h-1", "current", 3, true)),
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
    fixture.script(vec![chain(0, chain_to("h-1", "current", 3, false))]);
    let read = fixture
        .read(&read_request(&handle, "current", 3, 1000))
        .await;
    assert_eq!(read, missing, "a head that is not live");
    assert_eq!(fixture.calls(), [lookup("current")], "it is not read");
    fixture.script(vec![chain(0, chain_to("h-1", &"k".repeat(513), 3, true))]);
    let read = fixture.read(&read_request(&handle, "k", 3, 1000)).await;
    assert_eq!(read, missing, "a current key past the contract's bound");
    fixture.script(vec![chain(0, chain_to("h-1", "", 3, true))]);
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
            fixture.script(vec![chain(0, chain_to("h-1", "current", revision, true))]);
            let request = read_request(&handle, "current", requested, 1000);
            let read = fixture.read(&request).await;
            assert_eq!(read, missing, "a head at revision {revision}");
            assert_eq!(fixture.calls(), [lookup("current")], "it is not read");
        }
    }
    let highest = MAX_REVISION as i64;
    fixture.script(vec![
        chain(0, chain_to("h-1", "current", highest, true)),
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
    // A stored revision 0 is the lowest of the contract's range: it is read, and answers content at 0 and
    // `changed` naming 0 for another revision.
    for (requested, expected) in [(0, "content"), (1, "changed")] {
        fixture.script(vec![
            chain(0, chain_to("h-1", "current", 0, true)),
            head_rows(vec![head("h-1", 0)]),
        ]);
        let read = fixture
            .read(&read_request(&handle, "current", requested, 1000))
            .await;
        assert_eq!(read["outcome"], expected, "{read}");
        assert_eq!(
            read["revision"], 0,
            "the lowest revision, read at {requested}"
        );
    }
    fixture.calls();
    let longest = "k".repeat(512);
    fixture.script(vec![
        chain(0, chain_to("h-1", &longest, 3, true)),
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
                chain(0, chain_to("h-1", "current", 3, true)),
                head_rows(vec![row.clone()]),
            ]);
            let read = fixture
                .read(&read_request(&handle, key, revision, 1000))
                .await;
            assert_eq!(read, missing, "unserved row {index}, {key} at {revision}");
        }
    }
    fixture.calls();
    // A head whose mark contradicts its `labeled` flag, and one whose mark or class is a word the gateway does not
    // know, is no row the contract serves. A rule that only leaves out `hidden` and `secret` serves each of them.
    let incoherent = [("labeled", false), ("visible", true)];
    let unknown = [("shown", "normal"), ("visible", "internal")];
    let mut marked: Vec<(String, Value)> = Vec::new();
    for (mark, flag) in incoherent {
        let mut row = head("h-1", 3);
        row["visibility"] = json!(mark);
        row["labeled"] = json!(flag);
        marked.push((format!("the mark {mark} with the flag {flag}"), row));
    }
    for (mark, class) in unknown {
        let mut row = head("h-1", 3);
        row["visibility"] = json!(mark);
        row["labeled"] = json!(false);
        row["object"]["sensitivity"] = json!(class);
        marked.push((format!("the mark {mark} and the class {class}"), row));
    }
    for (case, row) in marked {
        for (key, revision) in [("current", 3), ("alias", 3)] {
            fixture.script(vec![
                chain(0, chain_to("h-1", "current", 3, true)),
                head_rows(vec![row.clone()]),
            ]);
            let read = fixture
                .read(&read_request(&handle, key, revision, 1000))
                .await;
            assert_eq!(read, missing, "{case}, {key} at {revision}");
        }
    }
    fixture.calls();
    let mut at_bound = head("h-1", 3);
    at_bound["object"]["source_kind"] = json!("k".repeat(4096));
    at_bound["object"]["source_id"] = json!("l".repeat(4096));
    at_bound["labeled"] = json!(false);
    at_bound["visibility"] = json!("visible");
    at_bound["decision"]["payload"]["summary"] = json!("t".repeat(512 * 1024));
    fixture.script(vec![
        with_caution(chain(0, chain_to("h-1", "current", 3, true)), 0, None),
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
        "a head the lookup gives no caution has none"
    );
    assert_eq!(fixture.calls(), [lookup("current"), read_head]);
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
        chain(0, chain_to("h-1", "k", 1, true)),
        head_rows(vec![]),
        chain(0, chain_to("h-1", "k", 1, true)),
    ]);
    let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(read, word("missing"));
    assert_eq!(
        fixture.calls(),
        [lookup.clone(), heads_of("h-1"), lookup.clone()]
    );

    fixture.script(vec![
        chain(0, chain_to("h-1", "k", 1, true)),
        head_rows(vec![]),
        chain(0, chain_to("h-2", "k", 4, true)),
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
            chain(0, chain_to("h-1", "k", 1, true)),
            head_rows(vec![]),
            chain(0, chain_to("h-2", "k-2", 4, true)),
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
            chain(0, chain_to("h-1", "k", 1, true)),
            Step {
                took: limit_ms(300),
                ..head_rows(vec![])
            },
            chain(0, chain_to("h-2", "k", 1, true)),
            head_rows(vec![]),
            chain(0, third),
        ]
    };
    let thirds = [
        (
            chain_to("h-2", "k", 1, true),
            "missing",
            "the moved head is hidden",
        ),
        (chain_state("absent"), "missing", "the moved head is gone"),
        (
            chain_to("h-3", "k", 1, false),
            "missing",
            "the record moved twice and is retired",
        ),
        // The third lookup holds the head it names to the first's checks: a live head with no key or no revision of
        // the contract is `missing`, which a third lookup that asks for a live head alone answers `unavailable`.
        (
            chain_to("h-3", &"k".repeat(513), 1, true),
            "missing",
            "the record moved twice, to a head whose key is past a key's bytes",
        ),
        (
            chain_to("h-3", "k", -1, true),
            "missing",
            "the record moved twice, to a head at no revision of the contract",
        ),
        (
            chain_to("h-3", "k", 1, true),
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
        chain(0, chain_to("h-1", "k", 1, true)),
        head_rows(vec![]),
        chain(0, chain_state("absent")),
    ]);
    let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(read, word("missing"), "the key leads to no record now");
    fixture.calls();
    fixture.script(vec![
        chain(0, chain_to("h-1", "k", 1, true)),
        head_rows(vec![]),
        chain(0, chain_to("h-2", "k", 1, false)),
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
            chain(300, chain_to("h-1", "k", 1, true)),
            Step {
                took: limit_ms(300),
                ..head_rows(vec![])
            },
            with_caution(
                chain(second_lookup_ms, chain_to("h-2", "k", 1, true)),
                0,
                Some("disputed"),
            ),
            head_rows(vec![head("h-2", 1)]),
        ]
    };
    fixture.script(retried(0));
    let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(read["outcome"], "content", "{read}");
    assert_eq!(
        read["provenance"]["label"], "disputed",
        "the moved head takes the caution of the lookup that resolved it"
    );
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
/// another id alone or beside the head's, two rows of the head, a truncated page of other ids or of one other id
/// alone, at the first head's read and at the moved head's, a row at another revision than the lookup before it
/// named), a chain state the gateway does not know, and a budget that ends; no call follows the ones each script
/// orders. Each call takes what is left of the budget as its limit, and no call is sent with no time left.
#[tokio::test]
async fn a_read_that_cannot_answer_is_unavailable() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let unavailable = word("unavailable");
    let resolved = || chain(0, chain_to("h-1", "k", 1, true));
    let not_available = Some(json!({"state": {"kind": "unavailable", "reason": "store"}}));
    let mut at_0 = head("h-1", 1);
    at_0["object"]["created_commit_seq"] = json!(0);
    let at_0 = edited(vec![at_0], |body| body["known_as_of"] = json!(0));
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
            Step {
                body: at_0,
                ..head_rows(vec![])
            },
        ],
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
        vec![resolved(), head_page(vec![head("other", 1)], true)],
        vec![
            resolved(),
            head_rows(vec![]),
            chain(0, chain_to("h-2", "k", 1, true)),
            head_rows(vec![head("h-1", 1)]),
        ],
        vec![
            resolved(),
            head_rows(vec![]),
            chain(0, chain_to("h-2", "k", 1, true)),
            heads_page(&[], true),
        ],
        vec![
            resolved(),
            head_rows(vec![]),
            chain(0, chain_to("h-2", "k", 1, true)),
            head_page(vec![head("other", 1)], true),
        ],
        // One id has one stored revision, so a head's row at another revision than its lookup named is no
        // evidence, at the first head's read and at the moved head's, which is held to its own lookup's revision.
        vec![resolved(), head_rows(vec![head("h-1", 2)])],
        vec![
            resolved(),
            head_rows(vec![head("h-1", MAX_REVISION as i64 + 1)]),
        ],
        vec![
            resolved(),
            head_rows(vec![]),
            chain(0, chain_to("h-2", "k", 4, true)),
            head_rows(vec![head("h-2", 1)]),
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
            chain(0, chain_to("h-2", "k", 1, true)),
            lost(Kind::Heads),
        ],
        vec![
            resolved(),
            head_rows(vec![]),
            chain(0, chain_to("h-2", "k", 1, true)),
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
        chain(400, chain_to("h-1", "k", 1, true)),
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
    fixture.script(vec![chain(1000, chain_to("h-1", "k", 1, true))]);
    let read = fixture.read(&read_request(&handle, "k", 1, 1000)).await;
    assert_eq!(read, unavailable, "a lookup that outlasts the budget");
    fixture.calls();
    fixture.script(vec![
        chain(400, chain_to("h-1", "k", 1, true)),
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
    // `unavailable`; one millisecond sooner it answers content, or `changed` for another revision. The calls'
    // limits show that each answer arrived in time, so the outcome is the final check's and not a failed call's.
    fixture
        .double
        .clock
        .tick_ns
        .store(1_000_000, Ordering::SeqCst);
    let answers = [
        (595, 1, "unavailable"),
        (594, 1, "content"),
        (595, 2, "unavailable"),
        (594, 2, "changed"),
    ];
    for (head_ms, requested, outcome) in answers {
        fixture.script(vec![
            chain(400, chain_to("h-1", "k", 1, true)),
            Step {
                took: limit_ms(head_ms),
                ..head_rows(vec![head("h-1", 1)])
            },
        ]);
        let request = read_request(&handle, "k", requested, 1000);
        let read = fixture.read(&request).await;
        assert_eq!(
            read["outcome"], outcome,
            "a head's answer after {head_ms} ms, read at {requested}"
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

/// But for a record of what holds no longer, the label is the word the chain lookup gave the head, whatever mark the scanned row carries: a
/// row scanned with the labeled mark whose lookup gives no caution, and whose head the tip serves with no labeled mark,
/// has no label,
/// and a head served with no labeled mark is labeled `disputed` or `outdated` as its lookup says. A caution word the
/// gateway does not know decodes as `disputed`, as the contract crate decodes an unknown label. Read labels its
/// content the same way. A head the tip serves with the labeled mark, where the lookup gave no caution, was read in
/// two states and no word for its label was read: Find leaves it out with `read_interrupted`, and Read answers
/// `unavailable`, whatever key of the head or revision the request names, also for a head that moved behind the first
/// lookup, and sends no further call; a head with that mark that the contract does not serve is `missing`. A
/// row whose mark `labeled` comes with its flag unset is no row of the contract: scanned, it does not rank, and as a
/// head it leaves its result out.
#[tokio::test]
async fn a_result_carries_the_caution_its_lookup_gave() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let ids = ["m-4", "m-3", "m-2", "m-1"];
    let mut served = heads(0, &ids);
    served.body.as_mut().unwrap()["rows"][0] = unlabeled(memory(SCANNED, "m-4", "the head"));
    served.body.as_mut().unwrap()["rows"][1] = unlabeled(memory(SCANNED, "m-3", "the head"));
    served.body.as_mut().unwrap()["rows"][2] = unlabeled(memory(SCANNED, "m-2", "the head"));
    let scanned = vec![
        memory(4, "m-4", "alpha"),
        unlabeled(memory(3, "m-3", "alpha")),
        memory(2, "m-2", "alpha"),
        unlabeled(memory(1, "m-1", "alpha")),
    ];
    let mut worded = with_caution(lookup(0, &ids), 0, None);
    worded = with_caution(worded, 1, Some("disputed"));
    worded = with_caution(worded, 2, Some("outdated"));
    worded = with_caution(worded, 3, Some("superseded"));
    fixture.script(vec![read(0, page(scanned, false)), worded, served]);
    let found = fixture.find(&find_request(&handle, "alpha", 4, 1000)).await;
    let labeled = |id: &str, label: &str| json!({"source": "memory", "key": first_id(id), "revision": 1, "label": label});
    let plain = json!({"source": "memory", "key": "first-m-4", "revision": 1});
    let results = vec![
        plain,
        labeled("m-3", "disputed"),
        labeled("m-2", "outdated"),
        labeled("m-1", "disputed"),
    ];
    assert_eq!(found, answer(results, complete()));

    let ids = ["m-2", "m-1"];
    let scanned = vec![memory(2, "m-2", "alpha"), memory(1, "m-1", "alpha")];
    fixture.script(vec![
        read(0, page(scanned, false)),
        with_caution(lookup(0, &ids), 0, None),
        heads(0, &ids),
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(
        found,
        answer(vec![result("m-1")], partial("read_interrupted"))
    );

    for (caution, label) in [(None, None), (Some("outdated"), Some("outdated"))] {
        fixture.script(vec![
            with_caution(chain(0, chain_to("h-1", "k", 7, true)), 0, caution),
            head_rows(vec![unlabeled(head("h-1", 7))]),
        ]);
        let read = fixture.read(&read_request(&handle, "k", 7, 1000)).await;
        assert_eq!(read["outcome"], "content", "{read}");
        assert_eq!(
            read["provenance"].get("label").and_then(Value::as_str),
            label,
            "{caution:?}"
        );
    }
    for (key, revision) in [("k", 7), ("k", 6), ("alias", 7), ("alias", 6)] {
        fixture.script(vec![
            with_caution(chain(0, chain_to("h-1", "k", 7, true)), 0, None),
            head_rows(vec![head("h-1", 7)]),
        ]);
        let read = fixture
            .read(&read_request(&handle, key, revision, 1000))
            .await;
        assert_eq!(read, word("unavailable"), "{key} at {revision}");
    }
    // A head that moved behind the first lookup is held to the same check under the lookup that resolved it.
    fixture.script(vec![
        chain(0, chain_to("h-1", "k", 7, true)),
        head_rows(vec![]),
        with_caution(chain(0, chain_to("h-2", "k", 7, true)), 0, None),
        head_rows(vec![head("h-2", 7)]),
    ]);
    let moved = fixture.read(&read_request(&handle, "k", 7, 1000)).await;
    assert_eq!(moved, word("unavailable"), "a moved head");
    // A head with the labeled mark that the contract does not serve, its source kind past its bound, is `missing`.
    let mut unserved = head("h-1", 7);
    unserved["object"]["source_kind"] = json!("x".repeat(MAX_SOURCE_KIND_BYTES + 1));
    fixture.script(vec![
        with_caution(chain(0, chain_to("h-1", "k", 7, true)), 0, None),
        head_rows(vec![unserved]),
    ]);
    let not_served = fixture.read(&read_request(&handle, "k", 7, 1000)).await;
    assert_eq!(
        not_served,
        word("missing"),
        "a labeled row the contract does not serve"
    );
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

/// Ended work and a changed statement are labeled `outdated` by their head's own row, found and read, with no call
/// beyond the lookup and the read of the head. The record of ended work is that of the plugins' standing tests of
/// their scan, member for member (`route-search.test.ts`, the object 2), and the next is the same with JSON escapes
/// in its strings. A change is `replaced` or `moot`, and names the later memory or none, as the scan's tests have
/// both. A record that holds both marks is labeled too, and where one of them is no whole mark it goes by the other.
/// Every other row keeps the word of its lookup: a record with no whole mark, `ended_by` on what is no `current_work`
/// or an unknown `effect` among them, a record of another source, a rationale that is no JSON, a head whose caution
/// is another word and a head served with no labeled mark. It rejects a gateway that labels every inferred head
/// `outdated`, one that goes by `ended_by` alone or by the word `current_work` anywhere in the record, one that reads
/// no string that holds a JSON escape, one that takes a list for a mark's object, one that asks a change for a memory
/// or for a `lifetime`, one that lets a broken mark hide the other, and one that fails on a rationale it cannot read.
#[tokio::test]
async fn what_holds_no_longer_is_labeled_outdated_by_its_heads_own_record() {
    let (fixture, handle) = Fixture::bound(usize::MAX).await;
    fixture.calls();
    let end = json!({"memory": format!("mem_{:032}", 1), "session": "s2"});
    let ended = json!({"source": "memory_capture", "lifetime": "current_work", "ended_by": end});
    let with = |member: &str, value: Value| {
        let mut record = ended.clone();
        record[member] = value;
        record.to_string()
    };
    let without = |member: &str| {
        let mut record = ended.clone();
        record.as_object_mut().unwrap().remove(member);
        record.to_string()
    };
    let whole = ended.to_string();
    let escaped = whole
        .replace("current_work", r"current\u005fwork")
        .replace("s2", r#"s\"2"#);
    let mut request = ended.clone();
    request["lifetime"] = json!("request");
    request["quote"] = json!("Print the retry budget of this current_work run.");
    let change = |effect: &str| json!({"effect": effect, "session": "s2", "message": "n6"});
    let changed = |by: Value| json!({"source": "memory_capture", "changed_by": by}).to_string();
    let (moot, mut replaced) = (change("moot"), change("replaced"));
    replaced["memory"] = json!("mem_1");
    let both = with("changed_by", moot.clone());
    let mut broken_end = ended.clone();
    broken_end["ended_by"] = json!({"memory": "mem_1"});
    broken_end["changed_by"] = change("replaced");
    let inferred = Some("inferred");
    let kept = [
        changed(change("settled")),
        changed(json!({"session": "s2", "message": "n6"})),
        changed(json!({"effect": "moot", "message": "n6"})),
        changed(json!({"effect": "moot", "session": "s2"})),
        changed(json!({"effect": "moot", "session": "s2", "message": 6})),
        changed(json!(["moot", "s2", "n6"])),
        json!({"source": "agent", "changed_by": moot}).to_string(),
        without("ended_by"),
        without("lifetime"),
        without("source"),
        request.to_string(),
        with("lifetime", json!("current_work_later")),
        with("lifetime", json!({"current_work": true})),
        with("source", json!("agent")),
        with("ended_by", json!({"memory": "mem_1"})),
        with("ended_by", json!({"session": "s2"})),
        with("ended_by", json!({"memory": 1, "session": "s2"})),
        with("ended_by", json!({"memory": "mem_1", "session": 2})),
        with("ended_by", json!(["mem_1", "s2"])),
        with("ended_by", json!("mem_1")),
        with("ended_by", Value::Null),
        "current_work, ended_by a remark".to_owned(),
        format!("{whole} and a note behind it"),
    ];
    let mut rows = vec![
        (whole.clone(), inferred, true, Some("outdated")),
        (escaped, inferred, true, Some("outdated")),
        (changed(moot.clone()), inferred, true, Some("outdated")),
        (changed(replaced), inferred, true, Some("outdated")),
        (both, inferred, true, Some("outdated")),
        (broken_end.to_string(), inferred, true, Some("outdated")),
        (
            with("changed_by", change("settled")),
            inferred,
            true,
            Some("outdated"),
        ),
        (
            changed(moot.clone()),
            Some("disputed"),
            true,
            Some("disputed"),
        ),
        (changed(moot), inferred, false, inferred),
        (whole.clone(), Some("disputed"), true, Some("disputed")),
        (whole.clone(), inferred, false, inferred),
        (whole, None, false, None),
    ];
    rows.extend(kept.map(|rationale| (rationale, inferred, true, inferred)));
    for (rationale, caution, labeled, label) in rows {
        let marked = |row: Value| if labeled { row } else { unlabeled(row) };
        let mut served = heads(0, &["m-1"]);
        let row = marked(memory(SCANNED, "m-1", "the head"));
        served.body.as_mut().unwrap()["rows"][0] = with_rationale(row, &rationale);
        fixture.script(vec![
            read(0, page(vec![memory(1, "m-1", "alpha")], false)),
            with_caution(lookup(0, &["m-1"]), 0, caution),
            served,
        ]);
        let found = fixture.find(&find_request(&handle, "alpha", 1, 1000)).await;
        let mut expected = json!({"source": "memory", "key": "first-m-1", "revision": 1});
        if let Some(label) = label {
            expected["label"] = json!(label);
        }
        assert_eq!(found, answer(vec![expected], complete()), "{rationale}");
        assert_eq!(fixture.calls().len(), 3, "{rationale}");

        fixture.script(vec![
            with_caution(chain(0, chain_to("h-1", "k", 7, true)), 0, caution),
            head_rows(vec![with_rationale(marked(head("h-1", 7)), &rationale)]),
        ]);
        let read = fixture.read(&read_request(&handle, "k", 7, 1000)).await;
        assert_eq!(read["outcome"], "content", "{read}");
        let provenance = read["provenance"].as_object().expect("a provenance");
        let label = label.map(|label| json!(label));
        assert_eq!(provenance.get("label"), label.as_ref(), "{rationale}");
        assert_eq!(fixture.calls().len(), 2, "{rationale}");
    }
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
    fixture.script(vec![read(0, page(vec![first], false))]);
    let found = fixture.find(&find_request(&handle, "alpha", 1, 1000)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
    assert_eq!(fixture.calls().len(), 1, "the row is named in no call");
    let behind = [memory(8, "m-8", "alpha"), memory(7, "m-7", "alpha")];
    // An id longer than a key, and an empty id, which is shorter: the row is left out ahead of the lookup, and the
    // lookup and the read of the heads name the row below it alone.
    for id in [past_id.as_str(), ""] {
        let above = memory(9, id, "alpha");
        fixture.script(vec![
            read(0, page([vec![above], behind.to_vec()].concat(), false)),
            lookup(0, &["m-8"]),
            heads(0, &["m-8"]),
        ]);
        let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
        let second = vec![result("m-8")];
        assert_eq!(found, answer(second, partial("read_interrupted")), "{id}");
        assert_eq!(
            fixture.calls().len(),
            3,
            "the id {id:?} is named in no call"
        );
    }
    // When the lookup exceeds the budget, `find` retains the omitted row's `read_interrupted` reason in the empty
    // partial result.
    fixture.script(vec![
        read(
            0,
            page(
                [vec![memory(9, &past_id, "alpha")], behind.to_vec()].concat(),
                false,
            ),
        ),
        Step {
            took: limit_ms(5_000),
            ..lookup(0, &["m-8"])
        },
    ]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(found, answer(vec![], partial("read_interrupted")));
    assert_eq!(fixture.calls().len(), 2, "no read of the heads");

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
/// a body that arrives after the budget ended is none either, on every call and whatever it holds, a refusal of the
/// root among them, so a late first page is `unavailable` and a late later body answers `deadline` with no result;
/// and so does a budget that ends while the gateway works on an answer it read in time.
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
    let refusing = || Some(json!({"state": {"kind": "invalid", "reason": "project_mismatch"}}));
    let ended = [
        vec![first(), late(last())],
        vec![one(), late(key())],
        vec![one(), key(), late(head())],
        // A late body that refuses the root is no answer either: the budget's end is weighed first.
        vec![first(), late(read(0, refusing()))],
        vec![
            one(),
            late(Step {
                body: refusing(),
                ..key()
            }),
        ],
        vec![
            one(),
            key(),
            late(Step {
                body: refusing(),
                ..head()
            }),
        ],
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
    // A budget that ends behind the keys leaves no result also where an earlier cause set the gap, a later page that
    // failed here, and that cause stays the gap.
    fixture.script(vec![first(), read(0, None), key(), just_in_time(head())]);
    let found = fixture.find(&find_request(&handle, "alpha", 2, 1000)).await;
    assert_eq!(
        found,
        answer(vec![], partial("read_interrupted")),
        "the budget ended behind an earlier cause"
    );
    fixture.calls();
}

/// PC4: every code the internal client retires or closes a connection with, and every code a call on an ended
/// connection gets, reads as a connection that ended, and the codes of a call whose route alone ended as a route that
/// did; a Find on the Bind's own route answers `unavailable` for each. A call's own
/// failure, and each refusal of one call by the client, `writer_queue_full` among them, reads as a standing
/// connection. The retirement codes are read from the client's source, so one that the gateway's list lacks fails
/// here.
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
    // The three codes the client refuses one call with are its source's words too, and the two it gives a call on a route
    // that ended.
    for code in [
        "route_not_live",
        "route_gone",
        "writer_queue_full",
        "pending_capacity",
        "queued_byte_capacity",
    ] {
        assert!(production.contains(&format!("\"{code}\"")), "{code}");
    }
    // The codes a call gets on a connection that ended before it was made.
    codes.extend(["connection_retired", "generation_retired", "client_closed"]);
    for code in codes {
        assert_eq!(CallFailed::of_code(code), CallFailed::Unanswered, "{code}");
    }
    // The codes a call gets on a route that ended, the client's and the host's, and a daemon handler's for a call it
    // ends on its route's cancellation.
    let route_ended = [
        "route_not_live",
        "route_gone",
        "host.unknown_channel",
        "host.cancelled",
        "host.request_cancelled",
    ];
    for code in route_ended {
        assert_eq!(CallFailed::of_code(code), CallFailed::RouteEnded, "{code}");
    }
    let standing = [
        "deadline_expired",
        "host.encode_failed",
        "host.server_busy",
        "writer_queue_full",
        "pending_capacity",
        "queued_byte_capacity",
        "handler_failed",
    ];
    for code in standing {
        assert_eq!(CallFailed::of_code(code), CallFailed::Answered, "{code}");
    }
}

/// A tool call that arrived at `at`.
fn tool_call(id: u64, tool: &str, arguments: Value, at: Instant) -> std::io::Result<Arrival> {
    let params = json!({"name": tool, "arguments": arguments});
    let call = json!({"jsonrpc": "2.0", "id": id, "method": "tools/call", "params": params});
    let line = Some(call.to_string().into_bytes());
    Ok(Arrival { line, at })
}

fn find_call(id: u64, at: Instant) -> std::io::Result<Arrival> {
    let arguments = json!({"query": "alpha", "sources": ["memory"], "limit": 2});
    tool_call(id, "memory_find", arguments, at)
}

/// [`tool_replies_to`] a launch of version 1.
async fn tool_replies(
    fixture: &mut Fixture,
    arrivals: impl IntoIterator<Item = std::io::Result<Arrival>>,
) -> (Option<Served>, Vec<Value>, Vec<Value>) {
    let bind = bind_request("b-1", &[1], "ws-alpha", "p-1");
    tool_replies_to(fixture, bind, arrivals).await
}

/// Serves `arrivals` on `fixture` in the tool mode, launched with `bind`, each call under a deadline of one second: how the
/// serving ended, the replies, and the log.
async fn tool_replies_to(
    fixture: &mut Fixture,
    bind: BindRequest,
    arrivals: impl IntoIterator<Item = std::io::Result<Arrival>>,
) -> (Option<Served>, Vec<Value>, Vec<Value>) {
    let bind = serde_json::to_value(Request::Bind(bind)).unwrap()["bind"].to_string();
    let launch = ToolLaunch::new(bind, 1000).unwrap();
    let (mut output, mut log) = (Vec::new(), Vec::new());
    let served = serve_tools(
        &mut fixture.gateway,
        &launch,
        arrivals,
        &mut output,
        &mut log,
    )
    .await;
    (served.unwrap(), json_lines(output), json_lines(log))
}

/// [`tool_replies`], with each reply as its id and its contract answer.
async fn tool_session(
    fixture: &mut Fixture,
    arrivals: impl IntoIterator<Item = std::io::Result<Arrival>>,
) -> (Option<Served>, Vec<(Value, Value)>, Vec<Value>) {
    let (served, replies, log) = tool_replies(fixture, arrivals).await;
    let answers = replies.into_iter().map(|mut reply| {
        let answer = answer_in(&reply["result"]);
        (reply["id"].take(), answer)
    });
    (served, answers.collect(), log)
}

/// The launch's line of the log: the Bind's `answered` line, that a workspace alone maps to no project, and what the
/// answer says of the build.
fn launched() -> Value {
    json!({"event": "answered", "request_id": "b-1", "outcome": "bound", "duration_us": 0, "wait_us": 0,
        "mapped": false, "version": 1, "capabilities": served_under(1)})
}

fn called(call: u64, outcome: &str, duration_us: u64, wait_us: u64) -> Value {
    json!({"event": "answered", "request_id": format!("call-{call}"), "outcome": outcome,
        "duration_us": duration_us, "wait_us": wait_us})
}

/// A tool call is shed as a plain line is: one that waited exactly its deadline and the client's grace of 250 ms is
/// worked on its whole deadline, and one that waited a nanosecond longer answers `unavailable` with no call of the
/// daemon. A refused call of either tool makes none, whether the contract's decoder refuses it or the mode itself. The
/// log is held whole. A mode that probed the daemon ahead of its checks, or that worked a shed call and dropped what it
/// found, makes a call that no step orders.
#[tokio::test]
async fn a_tool_call_reaches_the_daemon_only_within_its_wait_and_its_bounds() {
    let mut fixture = Fixture::new();
    fixture.script(vec![read(0, page(vec![], false))]);
    let now = fixture.double.clock.now();
    let waited = now - Duration::from_millis(1250);
    let find = json!({"query": "alpha", "sources": ["memory"], "limit": 2});
    let read = json!({"source": "memory", "key": "m-1", "revision": 1});
    let call = |id: u64, tool: &str, member: &str, value: Value| {
        let mut arguments = if tool == "memory_find" { &find } else { &read }.clone();
        arguments[member] = value;
        tool_call(id, tool, arguments, now)
    };
    let arrivals = [
        find_call(1, waited),
        find_call(2, waited - Duration::from_nanos(1)),
        call(3, "memory_find", "project", json!("p")),
        call(4, "memory_find", "limit", json!(33)),
        call(5, "memory_find", "candidates", json!([])),
        call(6, "memory_read", "project", json!("p")),
        call(7, "memory_read", "revision", json!(-1)),
    ];
    let (served, answers, log) = tool_session(&mut fixture, arrivals).await;
    assert_eq!(served, Some(Served::Ended));
    let calls = fixture.calls();
    assert_eq!(calls[0], Call::Open);
    assert_eq!(limits(&calls[1..]), [limit_ms(1000)]);
    let found = |call: u64, report: Value| {
        let id = format!("call-{call}");
        (
            json!(call),
            json!({"request_id": id, "results": [], "sources": [report]}),
        )
    };
    let refused = |call: u64| {
        let id = format!("call-{call}");
        (
            json!(call),
            json!({"request_id": id, "refusal": "malformed_request"}),
        )
    };
    assert_eq!(
        answers[..2],
        [found(1, complete()), found(2, outcome("unavailable"))]
    );
    assert_eq!(answers[2..], [3, 4, 5, 6, 7].map(refused));
    let faulted = |call: u64, fault: Value| {
        let mut note = called(call, "malformed_request", 0, 0);
        note["fault"] = fault;
        note
    };
    assert_eq!(
        log,
        [
            launched(),
            called(1, "complete", 0, 1_250_000),
            called(2, "unavailable", 0, 1_250_000),
            // Behind the mode's own three members, ahead of the caller's: `limit` in a Find, `key` in a Read.
            faulted(3, json!({"what": "unknown_member", "place": 5})),
            faulted(4, json!({"what": "out_of_range", "member": "limit"})),
            faulted(5, json!({"what": "not_served", "member": "candidates"})),
            faulted(6, json!({"what": "unknown_member", "place": 5})),
            faulted(7, json!({"what": "out_of_range", "member": "revision"})),
            json!({"event": "input_ended"}),
        ]
    );
}

/// Tool calls are worked one at a time: of two Finds that arrive together the first takes 300 ms, and the second,
/// which waited just that long, then has its whole deadline. A mode that worked the two together would give the second
/// a wait of 0.
#[tokio::test]
async fn two_tool_calls_that_arrive_together_are_worked_one_behind_the_other() {
    let mut fixture = Fixture::new();
    fixture.script(vec![
        read(300, page(vec![], false)),
        read(0, page(vec![], false)),
    ]);
    let now = fixture.double.clock.now();
    let arrivals = [find_call(7, now), find_call(3, now)];
    let (served, answers, log) = tool_session(&mut fixture, arrivals).await;
    assert_eq!(served, Some(Served::Ended));
    assert_eq!(
        limits(&fixture.calls()[1..]),
        [limit_ms(1000), limit_ms(1000)]
    );
    assert_eq!((&answers[0].0, &answers[1].0), (&json!(7), &json!(3)));
    assert_eq!(
        log,
        [
            launched(),
            called(1, "complete", 300_000, 0),
            called(2, "complete", 0, 300_000),
            json!({"event": "input_ended"}),
        ]
    );
}

/// A daemon lost while a tool call is worked, behind a page that held a result: the call gets one reply under its own
/// id, `unavailable` with no result, the serving ends as lost, and the call behind it is not taken.
#[tokio::test]
async fn a_daemon_lost_while_a_tool_call_is_worked_is_answered_once() {
    let mut fixture = Fixture::new();
    let held = row(9, "m-1", "memory", Some(("DECISION", "alpha")), 1);
    fixture.script(vec![read(0, page(vec![held], false)), lost(Kind::Chain)]);
    let now = fixture.double.clock.now();
    let mut arrivals = [find_call(7, now), find_call(8, now)].into_iter();
    let (served, answers, log) = tool_session(&mut fixture, arrivals.by_ref()).await;
    assert_eq!(served, Some(Served::Lost));
    assert_eq!(fixture.calls().len(), 3);
    let unavailable =
        json!({"request_id": "call-1", "results": [], "sources": [outcome("unavailable")]});
    assert_eq!(answers, [(json!(7), unavailable)]);
    assert_eq!(
        log,
        [
            launched(),
            called(1, "unavailable", 0, 0),
            json!({"event": "daemon_lost"}),
        ]
    );
    assert_eq!(arrivals.count(), 1, "a lost server took a call");
}

/// The listing, a `memory_write` that the mode or the contract's decoder refuses, and a call of it under a launch without
/// the word make no call of the daemon behind the Bind's open. A mode that asked the daemon which tools to list, or that
/// probed it ahead of its checks, makes a call that no step orders.
#[tokio::test]
async fn a_listing_and_a_refused_write_call_make_no_call_of_the_daemon() {
    for writes in [true, false] {
        let mut fixture = Fixture::new();
        let now = fixture.double.clock.now();
        let list = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}).to_string();
        let no_form = json!({"source": "memory", "write_id": "a-lamp"});
        let mut refer = no_form.clone();
        refer["refer"] = json!({"key": "k-1", "revision": 1, "order": 1, "fields": []});
        let arrivals = [
            Ok(Arrival {
                line: Some(list.into_bytes()),
                at: now,
            }),
            tool_call(2, "memory_write", refer, now),
            tool_call(3, "memory_write", no_form, now),
        ];
        let mut bind = bind_request("b-1", &[2], "ws-alpha", "p-1");
        bind.operations = vec!["find".to_owned(), "read".to_owned()];
        bind.operations.extend(writes.then(|| "write".to_owned()));
        let (served, replies, log) = tool_replies_to(&mut fixture, bind, arrivals).await;
        assert_eq!(served, Some(Served::Ended));
        assert_eq!(fixture.calls(), [Call::Open]);
        let listed = replies[0]["result"]["tools"].as_array().map(Vec::len);
        assert_eq!(listed, Some(if writes { 3 } else { 2 }));
        let refused = |call: u64, fault: Value| {
            let mut note = called(call, "malformed_request", 0, 0);
            note["fault"] = fault;
            note
        };
        let logged = if writes {
            for reply in &replies[1..] {
                let answer = answer_in(&reply["result"]);
                assert_eq!(answer["refusal"], "malformed_request", "{reply}");
            }
            vec![
                refused(1, json!({"what": "not_served", "member": "refer"})),
                refused(2, json!({"what": "not_one_form"})),
            ]
        } else {
            for reply in &replies[1..] {
                assert_eq!(reply["error"]["message"], "Unknown tool", "{reply}");
            }
            vec![]
        };
        assert_eq!(log[1..log.len() - 1], logged);
    }
}

/// A Read's content whose two texts each stand at the contract's bound is whole in both copies of a tool result:
/// `structuredContent` and the JSON of the first text block are one, and but for `next_steps` the answer, with the texts as
/// the daemon's row holds them. The summary is of characters that JSON escapes, of more than one byte and
/// outside the basic plane, and the rationale of the character JSON writes longest, so the answer's line passes three
/// million characters. A result whose text block is cut short of that, or holds another character for one outside ASCII,
/// differs.
#[tokio::test]
async fn a_tool_result_holds_content_at_the_text_bound_whole_in_both_copies() {
    // The first unit is of 16 bytes, so a text of whole units stands exactly at the bound.
    let units = ["é\"\\\n\u{1}\u{2028}𝄞 <>", "\u{1}"];
    let [summary, rationale] = units.map(|unit| {
        let text = unit.repeat(MAX_TEXT_FIELD_BYTES / unit.len());
        assert_eq!(text.len(), MAX_TEXT_FIELD_BYTES);
        text
    });
    let mut held = with_rationale(head("h-1", 3), &rationale);
    held["decision"]["payload"]["summary"] = json!(summary);
    let mut fixture = Fixture::new();
    fixture.script(vec![
        chain(0, chain_to("h-1", "current", 3, true)),
        head_rows(vec![held]),
    ]);
    let arguments = json!({"source": "memory", "key": "current", "revision": 3});
    let read = tool_call(1, "memory_read", arguments, fixture.double.clock.now());
    let (served, replies, _) = tool_replies(&mut fixture, [read]).await;
    assert_eq!(served, Some(Served::Ended));
    let answer = json!({
        "request_id": "call-1",
        "outcome": "content",
        "revision": 3,
        "content": {"category": "PATTERN", "summary": summary, "rationale": rationale},
        "provenance": {"source_kind": "assistant", "lineage": "eidnara_memory", "label": "inferred", "scope": "workspace"},
    });
    assert_eq!(replies.len(), 1);
    // A copy that differs is not printed: each holds more than a megabyte.
    let result = &replies[0]["result"];
    assert!(answer_in(result) == answer, "the first block differs");
    let block = result["content"][0]["text"].as_str().expect("a text");
    let block: Value = serde_json::from_str(block).expect("the first block is JSON");
    assert!(
        result["structuredContent"] == block,
        "the structured copy differs"
    );
}

/// A Find of `host_records` alone that came too late for its deadline reads `unavailable` and makes no call, and is told, as
/// one in time is, that no call carries a record of the source and that a further call searches none, and nothing of a
/// denied one. Rejects a mode that says so beside `complete` alone.
#[tokio::test]
async fn a_late_call_for_the_hosts_records_is_told_that_no_call_sends_one() {
    let mut fixture = Fixture::new();
    let bind = BindRequest {
        sources: vec!["host_records".to_owned()],
        ..bind_request("b-1", &[2], "ws-alpha", "p-1")
    };
    let now = fixture.double.clock.now();
    let arguments = json!({"query": "alpha", "sources": ["host_records"], "limit": 2});
    let call = |id, at| tool_call(id, "memory_find", arguments.clone(), at);
    let arrivals = [call(1, now), call(2, now - Duration::from_secs(9))];
    let (_, replies, _) = tool_replies_to(&mut fixture, bind, arrivals).await;
    assert_eq!(fixture.calls(), [Call::Open]);
    assert_eq!(replies.len(), 2);
    for (reply, report) in replies.iter().zip([complete(), outcome("unavailable")]) {
        let result = &reply["result"];
        let report = host_records_scripted::of_host(report);
        assert_eq!(result["structuredContent"]["sources"], json!([report]));
        let said = result["content"][1]["text"].as_str().expect("a text");
        assert!(said.starts_with("`host_records` names"), "{said}");
        assert!(
            said.ends_with("a further call searches none either."),
            "{said}"
        );
    }
}

/// What the tool mode leaves out of its launch's sources it leaves out of no later Bind's: behind a launch refused for its
/// version, one whose text is no Bind and one that its caller dropped while the route opened, a plain Bind of the same
/// gateway serves `host_references` and ranks a candidate of `host_records`. A tool server that does not clear the limit
/// fails behind the text, and a Bind that does not take it fails behind the dropped launch.
#[tokio::test]
async fn a_plain_bind_behind_a_refused_tool_launch_serves_the_references() {
    let text = |version| {
        let bind = Request::Bind(bind_request("b-0", &[version], "ws-alpha", "p-1"));
        serde_json::to_value(bind).unwrap()["bind"].to_string()
    };
    for (text, is_dropped) in [(text(3), false), ("{}".to_owned(), false), (text(1), true)] {
        let mut fixture = Fixture::new();
        let pends = Arc::clone(&fixture.double.pends_on_open);
        pends.store(is_dropped, Ordering::SeqCst);
        let launch = ToolLaunch::new(text.as_str(), 1000).unwrap();
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let launched = serve_tools(
            &mut fixture.gateway,
            &launch,
            std::iter::empty(),
            &mut output,
            &mut log,
        );
        // The launch is polled once and then dropped where it still waits.
        let ended = tokio::select! {
            biased;
            ended = launched => Some(ended.unwrap()),
            () = std::future::ready(()) => None,
        };
        assert_eq!(ended, (!is_dropped).then_some(None), "{text}");
        pends.store(false, Ordering::SeqCst);
        let plain = BindRequest {
            sources: ["memory", "host_records", "host_references"]
                .map(str::to_owned)
                .to_vec(),
            ..bind_request("b-1", &[2], "ws-alpha", "p-1")
        };
        let bound = serde_json::to_value(fixture.gateway.bind(&plain).await).unwrap();
        assert_eq!(bound["capabilities"], served_under(2), "{text}");
        let handle = bound["handle"].as_str().expect("a handle");
        let binding = fixture.gateway.binding(handle).expect("the binding");
        for source in ["memory", "host_references"] {
            assert!(binding.allows(source, Operation::Find), "{text}: {source}");
        }
        let asked = [("a", "alpha")];
        let request =
            host_records_scripted::carrying(handle, &["host_records"], "alpha", 5, &asked);
        let report = host_records_scripted::of_host(complete());
        let ranked = vec![host_records_scripted::hosted("a")];
        let expected = host_records_scripted::answers(ranked, &[report]);
        assert_eq!(fixture.find(&request).await, expected, "{text}");
    }
}

/// The tool mode's log names the daemon's other build as a plain gateway's does: once, behind the first call whose
/// request for a page the daemon does not take. A mode that left the event to `serve` would never name it.
#[tokio::test]
async fn a_tool_call_the_daemon_does_not_take_names_another_build_once() {
    let mut fixture = Fixture::new();
    let refused = || Step {
        when: When::Refused,
        ..heads_failed()
    };
    fixture.script(vec![
        lookup(0, &["m-1"]),
        refused(),
        lookup(0, &["m-1"]),
        refused(),
    ]);
    let now = fixture.double.clock.now();
    let call = |id: u64| {
        let arguments = json!({"source": "memory", "key": "m-1", "revision": 1});
        tool_call(id, "memory_read", arguments, now)
    };
    let (served, answers, log) = tool_session(&mut fixture, [call(1), call(2)]).await;
    assert_eq!(served, Some(Served::Ended));
    for (_, answer) in &answers {
        assert_eq!(answer["outcome"], "unavailable", "{answer}");
    }
    assert_eq!(
        log,
        [
            launched(),
            called(1, "unavailable", 0, 0),
            json!({"event": "another_build", "message": ANOTHER_BUILD}),
            called(2, "unavailable", 0, 0),
            json!({"event": "input_ended"}),
        ]
    );
    fixture.calls();
}
