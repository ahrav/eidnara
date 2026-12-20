//! A gateway whose binding holds its last scan (`Gateway::with_held_scan`), against the fixture daemon: a Find
//! behind a held scan reads no page and answers what a scan answers; a commit in the store ends the held scan; a
//! held row expires at each Find's own instant; the second answer keeps the gap a scan of its state answers; a
//! binding's held rows answer no other binding; a scan past the byte bound is not held; and a scan that a failed
//! call or its deadline cut goes on behind its last row.
//!
//! An outside seat's prototype (h22, lens explore, word fields). Each expected list is worked by hand from the
//! reference ranking: more of the query's terms first, then the newer commit.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use portable_contract::{
    BindAnswer, BindBody, FindAnswer, FindRequest, REJECTED_APPROACH, Refusal,
};
use portable_gateway::{
    CallFailed, DEFAULT_HELD_BYTES, Daemon as Seam, Gateway, Received, Route, Rows, SeedMemory,
    SeedStatement, Unreachable, Wire, Written,
};
use serde_json::{Value, json};

use super::{ALPHA_ROOT, Daemon, bind_request, handle_of, insert_decision};

const BUDGET_MS: u32 = 5_000;

fn start() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now)
}

/// The fixture daemon's seam, recording each read: `tip` and `next` for a page of a scan, and `objects:` with
/// the count of ids for a read by id, which is `objects:0` for the read of the tip that names no row.
struct Recording {
    wire: Wire,
    reads: Arc<Mutex<Vec<String>>>,
    /// Set to fail the next later page of a scan, once, while the connection stands.
    fail_next: Arc<AtomicBool>,
    /// Set to answer the next later page of a scan, once, with the store's first page, which follows no row.
    repeat_next: Arc<AtomicBool>,
    /// Set to answer the next later page of a scan, once, with its first row under [`Recording::first_id`].
    duplicate_next: Arc<AtomicBool>,
    /// The id of the first row of the last first page the seam served.
    first_id: Arc<Mutex<Option<String>>>,
}

impl Seam for Recording {
    type Route = Route;

    async fn open(&self, root: &Path, session: &str) -> Result<Route, Unreachable> {
        self.wire.open(root, session).await
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let read = match rows {
            Rows::Tip => "tip".to_owned(),
            Rows::Next(_) => "next".to_owned(),
            Rows::Objects { ids, .. } => format!("objects:{}", ids.len()),
        };
        self.reads.lock().unwrap().push(read);
        if matches!(rows, Rows::Next(_)) && self.fail_next.swap(false, Ordering::SeqCst) {
            return Err(CallFailed::Answered);
        }
        if matches!(rows, Rows::Next(_)) && self.repeat_next.swap(false, Ordering::SeqCst) {
            return self.wire.read(route, Rows::Tip, limit).await;
        }
        let duplicate =
            matches!(rows, Rows::Next(_)) && self.duplicate_next.swap(false, Ordering::SeqCst);
        let body = self.wire.read(route, rows, limit).await?;
        if matches!(rows, Rows::Tip) {
            let page: Value = serde_json::from_slice(&body).unwrap();
            let first = page["rows"][0]["object"]["object_id"].as_str();
            *self.first_id.lock().unwrap() = first.map(str::to_owned);
        }
        if duplicate {
            let mut page: Value = serde_json::from_slice(&body).unwrap();
            let first = self.first_id.lock().unwrap().clone();
            page["rows"][0]["object"]["object_id"] = json!(first.expect("a first page was read"));
            return Ok(serde_json::to_vec(&page).unwrap());
        }
        Ok(body)
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.wire.chain(route, ids, limit).await
    }
}

/// A gateway bound to one workspace, beside the reads it sends and its clock.
struct Bound {
    gateway: Gateway<Recording>,
    handle: String,
    reads: Arc<Mutex<Vec<String>>>,
    /// The milliseconds the gateway's clock stands past [`start`], and the milliseconds each reading of the
    /// clock moves it by.
    elapsed_ms: Arc<AtomicU64>,
    step_ms: Arc<AtomicU64>,
    fail_next: Arc<AtomicBool>,
    repeat_next: Arc<AtomicBool>,
    duplicate_next: Arc<AtomicBool>,
}

impl Bound {
    /// A gateway bound to `workspace` whose binding holds a scan of at most `held_bytes` bytes, or nothing with
    /// `None`.
    async fn to(daemon: &Daemon, workspace: &str, held_bytes: Option<usize>) -> Self {
        Self::within(daemon, workspace, held_bytes, None).await
    }

    async fn within(
        daemon: &Daemon,
        workspace: &str,
        held_bytes: Option<usize>,
        scan_bound: Option<usize>,
    ) -> Self {
        let reads = Arc::new(Mutex::new(Vec::new()));
        let elapsed_ms = Arc::new(AtomicU64::new(0));
        let step_ms = Arc::new(AtomicU64::new(0));
        let fail_next = Arc::new(AtomicBool::new(false));
        let repeat_next = Arc::new(AtomicBool::new(false));
        let duplicate_next = Arc::new(AtomicBool::new(false));
        let seam = Recording {
            wire: Wire::at(&daemon.fixture.connection_file()),
            reads: Arc::clone(&reads),
            fail_next: Arc::clone(&fail_next),
            repeat_next: Arc::clone(&repeat_next),
            duplicate_next: Arc::clone(&duplicate_next),
            first_id: Arc::new(Mutex::new(None)),
        };
        let (elapsed, step) = (Arc::clone(&elapsed_ms), Arc::clone(&step_ms));
        let now = move || {
            let step = step.load(Ordering::SeqCst);
            let before = elapsed.fetch_add(step, Ordering::SeqCst);
            start() + Duration::from_millis(before + step)
        };
        let mut gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(now);
        if let Some(bytes) = held_bytes {
            gateway = gateway.with_held_scan(bytes);
        }
        if let Some(rows) = scan_bound {
            gateway = gateway.with_scan_bound(rows);
        }
        let bind = bind_request("b-1", &[1], workspace, "p-1");
        let handle = handle_of(&gateway.bind(&bind).await);
        Self {
            gateway,
            handle,
            reads,
            elapsed_ms,
            step_ms,
            fail_next,
            repeat_next,
            duplicate_next,
        }
    }

    /// The answer of a Find under `handle`, received at wall time `unix_ms` and at the clock's present instant,
    /// and the reads the Find sent.
    async fn find_under(
        &self,
        handle: &str,
        query: &str,
        limit: u32,
        unix_ms: u64,
    ) -> (Value, Vec<String>) {
        self.reads.lock().unwrap().clear();
        let received = Received {
            at: start() + Duration::from_millis(self.elapsed_ms.load(Ordering::SeqCst)),
            unix_ms,
        };
        let request = FindRequest {
            request_id: "f-1".to_owned(),
            handle: handle.to_owned(),
            query: query.to_owned(),
            sources: vec!["memory".to_owned()],
            limit,
            deadline_ms: BUDGET_MS,
            candidates: None,
        };
        let answer: FindAnswer = self.gateway.find(&request, received).await;
        let reads = self.reads.lock().unwrap().clone();
        (serde_json::to_value(&answer).unwrap(), reads)
    }

    async fn find_at(&self, query: &str, limit: u32, unix_ms: u64) -> (Value, Vec<String>) {
        self.find_under(&self.handle, query, limit, unix_ms).await
    }

    async fn find(&self, query: &str, limit: u32) -> (Value, Vec<String>) {
        self.find_at(query, limit, 0).await
    }
}

async fn seeded(daemon: &Daemon, workspace: &str, statement: &SeedStatement<'_>) -> Written {
    let request = bind_request("s", &[1], workspace, "p-1");
    daemon
        .admitted(&daemon.config(), &request, statement)
        .await
        .expect("seeded")
}

async fn put(daemon: &Daemon, workspace: &str, name: &str, category: &str, text: &str) -> Written {
    let statement = SeedStatement::Put {
        name,
        memory: SeedMemory::tool(category, text),
        writer: "agent:test",
    };
    seeded(daemon, workspace, &statement).await
}

fn result(memory: &Written, revision: u64) -> Value {
    json!({"source": "memory", "key": memory.object_id, "revision": revision, "label": "inferred"})
}

fn found(results: Vec<Value>, report: Value) -> Value {
    json!({"request_id": "f-1", "results": results, "sources": [report]})
}

fn complete() -> Value {
    json!({"source": "memory", "outcome": "complete", "freshness": "current"})
}

fn partial(gap: &str) -> Value {
    json!({"source": "memory", "outcome": "partial", "gap": gap, "freshness": "current"})
}

fn unavailable() -> Value {
    json!({"source": "memory", "outcome": "unavailable"})
}

fn reads(of: &[&str]) -> Vec<String> {
    of.iter().map(|read| (*read).to_owned()).collect()
}

/// The first Find of a binding that holds scans reads the store's page; each Find behind it, of another query and
/// another limit, sends the read of the tip and the read of its results' heads and no page, and answers what a
/// gateway that holds nothing answers, the report's `complete` and `current` among it. The held rows are every row
/// the scan ranked: a row the first query does not match, and one it matches below its limit, are found by the
/// later queries. A wrong cache that keeps the first answer's rows, or the rows the first query matched, answers
/// other lists here, and one that scans again sends a page.
#[tokio::test]
async fn a_find_behind_a_held_scan_reads_no_page_and_answers_as_a_scan_answers() {
    let daemon = Daemon::start().await;
    let first = put(&daemon, "ws-alpha", "m1", "DECISION", "alpha beta").await;
    let second = put(&daemon, "ws-alpha", "m2", "DECISION", "alpha").await;
    let third = put(&daemon, "ws-alpha", "m3", "DECISION", "beta gamma").await;
    let fourth = put(&daemon, "ws-alpha", "m4", "DECISION", "Alpha BETA gamma").await;
    let fifth = put(&daemon, "ws-alpha", "m5", "DECISION", "delta").await;
    let foreign = "alpha beta gamma delta";
    put(&daemon, "ws-beta", "foreign", "DECISION", foreign).await;
    let holding = Bound::to(&daemon, "ws-alpha", Some(DEFAULT_HELD_BYTES)).await;
    let scanning = Bound::to(&daemon, "ws-alpha", None).await;

    // Three terms in the fourth; two in the third and the first, the third the newer; one in the second.
    let three = found(
        vec![result(&fourth, 1), result(&third, 1), result(&first, 1)],
        complete(),
    );
    let (answer, sent) = holding.find("alpha beta gamma", 3).await;
    assert_eq!(answer, three);
    assert_eq!(sent, reads(&["tip", "objects:3"]), "the first Find scans");

    // `alpha` stands in the fourth, the second and the first; the limit keeps the two newest.
    let alpha = found(vec![result(&fourth, 1), result(&second, 1)], complete());
    let (answer, sent) = holding.find("alpha", 2).await;
    assert_eq!(answer, alpha);
    let no_page = reads(&["objects:0", "objects:2"]);
    assert_eq!(sent, no_page, "no page behind a held scan");

    let delta = found(vec![result(&fifth, 1)], complete());
    let (answer, sent) = holding.find("delta", 32).await;
    assert_eq!(answer, delta);
    assert_eq!(sent, reads(&["objects:0", "objects:1"]));

    let (answer, sent) = holding.find("epsilon", 32).await;
    assert_eq!(answer, found(vec![], complete()));
    assert_eq!(sent, reads(&["objects:0"]), "no match needs the tip alone");

    let (answer, sent) = holding.find("alpha beta gamma", 3).await;
    assert_eq!(answer, three);
    assert_eq!(sent, reads(&["objects:0", "objects:3"]));

    for (query, limit) in [
        ("alpha beta gamma", 3),
        ("alpha", 2),
        ("delta", 32),
        ("epsilon", 32),
    ] {
        let (scan, sent) = scanning.find(query, limit).await;
        assert_eq!(sent[0], "tip", "a gateway that holds nothing scans");
        assert_eq!(holding.find(query, limit).await.0, scan, "{query}");
    }
}

/// Rejects the memory `object_id` of the workspace `ws-alpha`, which hides it on every surface.
async fn reject(daemon: &Daemon, object_id: &str) {
    let reject = json!({"op": "disposition", "object_id": object_id, "event": "explicit_reject"});
    let name = format!("reject-{object_id}");
    let disposed = daemon
        .commit(Path::new(ALPHA_ROOT), &name, vec![reject])
        .await;
    assert_eq!(
        disposed["dispositions"][0]["disposition"], "rejected",
        "{disposed}"
    );
}

/// A memory written, retired, corrected or hidden between two Finds each lands as a commit, which moves the tip
/// the held scan is checked against (`Daemon::tip` reads it before and behind each write): the Find behind it
/// reads the tip, scans, and answers the store as it now stands. The commit of another workspace moves the tip as
/// well, so it costs the binding a scan and changes no answer. A wrong cache that answers its held rows unchecked
/// returns the retired and the hidden memory and misses the new and the corrected one.
#[tokio::test]
async fn a_commit_in_the_store_ends_the_held_scan() {
    let daemon = Daemon::start().await;
    let first = put(&daemon, "ws-alpha", "m1", "DECISION", "alpha beta").await;
    let second = put(&daemon, "ws-alpha", "m2", "DECISION", "beta gamma").await;
    let holding = Bound::to(&daemon, "ws-alpha", Some(DEFAULT_HELD_BYTES)).await;
    let scan = reads(&["objects:0", "tip", "objects:2"]);
    let held = reads(&["objects:0", "objects:2"]);

    let before = found(vec![result(&second, 1), result(&first, 1)], complete());
    let (answer, sent) = holding.find("beta", 2).await;
    assert_eq!(answer, before);
    assert_eq!(sent, reads(&["tip", "objects:2"]));
    let mut tip = daemon.tip().await;
    let mut moved = async |write: &str| {
        let now = daemon.tip().await;
        assert!(now > tip, "{write} moves the tip");
        tip = now;
    };

    let third = put(&daemon, "ws-alpha", "m3", "DECISION", "beta, the newest").await;
    moved("a new memory").await;
    let with_third = found(vec![result(&third, 1), result(&second, 1)], complete());
    let (answer, sent) = holding.find("beta", 2).await;
    assert_eq!(answer, with_third, "the new memory is found");
    assert_eq!(sent, scan);
    let (answer, sent) = holding.find("beta", 2).await;
    assert_eq!(answer, with_third);
    assert_eq!(sent, held, "the new scan is held");

    let retire = SeedStatement::Retire {
        memory: &third,
        writer: "agent:test",
    };
    seeded(&daemon, "ws-alpha", &retire).await;
    moved("a retirement").await;
    let (answer, sent) = holding.find("beta", 2).await;
    assert_eq!(answer, before, "the retired memory is gone");
    assert_eq!(sent, scan);

    // The corrected memory keeps its key, takes revision 2 and is now the newest row.
    let correct = SeedStatement::Correct {
        predecessor: &first,
        memory: SeedMemory::tool("DECISION", "alpha beta, corrected"),
        writer: "agent:test",
    };
    seeded(&daemon, "ws-alpha", &correct).await;
    moved("a correction").await;
    let corrected = found(vec![result(&first, 2), result(&second, 1)], complete());
    let (answer, sent) = holding.find("beta", 2).await;
    assert_eq!(answer, corrected);
    assert_eq!(sent, scan);

    reject(&daemon, &second.object_id).await;
    moved("a rejection").await;
    let hidden = found(vec![result(&first, 2)], complete());
    let (answer, sent) = holding.find("beta", 2).await;
    assert_eq!(answer, hidden, "the hidden memory is no result");
    assert_eq!(sent, reads(&["objects:0", "tip", "objects:1"]));

    put(&daemon, "ws-beta", "foreign", "DECISION", "beta").await;
    moved("another workspace's memory").await;
    let (answer, sent) = holding.find("beta", 2).await;
    assert_eq!(answer, hidden);
    assert_eq!(sent, reads(&["objects:0", "tip", "objects:1"]));
    let (answer, sent) = holding.find("beta", 2).await;
    assert_eq!(answer, hidden);
    assert_eq!(sent, reads(&["objects:0", "objects:1"]));
    let scanning = Bound::to(&daemon, "ws-alpha", None).await;
    assert_eq!(scanning.find("beta", 2).await.0, hidden);
}

/// A rejected approach whose `Expires at` line names `expires_ms`.
fn rejected_approach(expires_ms: u64) -> String {
    let required = "Trigger: deploy on friday\nRejected strategy: force push\nRejection reason: loses history\n";
    format!("{required}Expires at: {expires_ms}\n")
}

/// Expiry reads the Find's instant and not the store: with the tip unmoved, a held row expires at the instant of
/// the Find that ranks it, and a Find received before that instant still finds it. A wrong cache that judges
/// expiry when it reads the row answers the expiring memory at 1,000 ms. A lost daemon answers `unavailable`.
#[tokio::test]
async fn a_held_row_expires_at_each_finds_own_instant() {
    let mut daemon = Daemon::start().await;
    let lasting = rejected_approach(2_000);
    let lasting = put(&daemon, "ws-alpha", "lasting", REJECTED_APPROACH, &lasting).await;
    let expiring = rejected_approach(1_000);
    let expiring = put(
        &daemon,
        "ws-alpha",
        "expiring",
        REJECTED_APPROACH,
        &expiring,
    )
    .await;
    let holding = Bound::to(&daemon, "ws-alpha", Some(DEFAULT_HELD_BYTES)).await;
    let query = "deploy force push";
    let tip = daemon.tip().await;

    let (answer, sent) = holding.find_at(query, 1, 999).await;
    assert_eq!(answer, found(vec![result(&expiring, 1)], complete()));
    assert_eq!(sent, reads(&["tip", "objects:1"]));
    for unix_ms in [1_000, 1_999] {
        let (answer, sent) = holding.find_at(query, 1, unix_ms).await;
        assert_eq!(
            answer,
            found(vec![result(&lasting, 1)], complete()),
            "received at {unix_ms}"
        );
        assert_eq!(sent, reads(&["objects:0", "objects:1"]));
    }
    let (answer, sent) = holding.find_at(query, 1, 2_000).await;
    assert_eq!(answer, found(vec![], complete()));
    assert_eq!(sent, reads(&["objects:0"]));
    let (answer, sent) = holding.find_at(query, 1, 999).await;
    assert_eq!(answer, found(vec![result(&expiring, 1)], complete()));
    assert_eq!(sent, reads(&["objects:0", "objects:1"]));
    assert_eq!(
        daemon.tip().await,
        tip,
        "no Find and no expiry moves the tip"
    );

    daemon.fixture.kill();
    let (answer, _) = holding.find_at(query, 1, 999).await;
    assert_eq!(answer, found(vec![], unavailable()));
}

/// The second answer keeps the gap a scan of its state answers. A scan that met its scan bound is held with it,
/// and the Find behind it answers `partial` with `scan_bound`; a held row under an id the gateway does not name
/// is left out with `read_interrupted` again; and a Find behind a held scan whose budget ends while it ranks
/// answers `partial` with `deadline` and no result, and leaves the scan held. A wrong cache that answers its held
/// rows as a whole scan's reports `complete` in the first two.
#[tokio::test]
async fn the_second_answer_keeps_the_gap_of_a_scan() {
    let daemon = Daemon::start().await;
    let mut memories = Vec::new();
    for index in 0..3 {
        let name = format!("m{index}");
        memories.push(put(&daemon, "ws-alpha", &name, "DECISION", "alpha beta").await);
    }
    let bounded = Bound::within(&daemon, "ws-alpha", Some(DEFAULT_HELD_BYTES), Some(2)).await;
    let newest = found(
        vec![result(&memories[2], 1), result(&memories[1], 1)],
        partial("scan_bound"),
    );
    let (answer, sent) = bounded.find("alpha beta", 8).await;
    assert_eq!(answer, newest);
    assert_eq!(sent, reads(&["tip", "objects:2"]));
    let (answer, sent) = bounded.find("alpha", 8).await;
    assert_eq!(answer, newest);
    assert_eq!(sent, reads(&["objects:0", "objects:2"]));
    drop(bounded);

    // A key holds 512 bytes at most, so the gateway names no row of 513.
    let long = insert_decision(&"k".repeat(513), "alpha, under a long id", json!({}));
    daemon
        .commit(Path::new(ALPHA_ROOT), "long-id", vec![long])
        .await;
    let holding = Bound::to(&daemon, "ws-alpha", Some(DEFAULT_HELD_BYTES)).await;
    let interrupted = found(
        vec![
            result(&memories[2], 1),
            result(&memories[1], 1),
            result(&memories[0], 1),
        ],
        partial("read_interrupted"),
    );
    let (answer, sent) = holding.find("alpha", 8).await;
    assert_eq!(answer, interrupted);
    assert_eq!(sent, reads(&["tip", "objects:3"]));
    let (answer, sent) = holding.find("alpha", 8).await;
    assert_eq!(answer, interrupted);
    assert_eq!(sent, reads(&["objects:0", "objects:3"]));

    // Each reading of the clock moves it 2,000 ms: the tip's read is sent at 2,000 ms and answered at 4,000 ms,
    // inside the budget of 5,000 ms, and the first held row is ranked at 6,000 ms, past it.
    holding.step_ms.store(2_000, Ordering::SeqCst);
    let (answer, sent) = holding.find("alpha", 8).await;
    assert_eq!(answer, found(vec![], partial("deadline")));
    assert_eq!(sent, reads(&["objects:0"]));
    holding.step_ms.store(0, Ordering::SeqCst);
    let (answer, sent) = holding.find("alpha", 8).await;
    assert_eq!(answer, interrupted);
    assert_eq!(sent, reads(&["objects:0", "objects:3"]), "the scan is held");

    // The tip's read itself outlasts the budget: it is sent at 3,000 ms and answered at 6,000 ms, so no page was
    // read in the budget, and the scan stays held.
    holding.step_ms.store(3_000, Ordering::SeqCst);
    let (answer, sent) = holding.find("alpha", 8).await;
    assert_eq!(answer, found(vec![], unavailable()));
    assert_eq!(sent, reads(&["objects:0"]));
    holding.step_ms.store(0, Ordering::SeqCst);
    let (answer, sent) = holding.find("alpha", 8).await;
    assert_eq!(answer, interrupted);
    assert_eq!(sent, reads(&["objects:0", "objects:3"]));
}

/// The held rows are their binding's. Two gateways of one process, bound to two workspaces of one store, each
/// answer their own workspace's memory from their own held scan, though the tip one checks is the tip the other
/// scanned at; a Find under the other gateway's handle is denied and reads nothing; and a second Bind, which the
/// gateway refuses, leaves the first binding's scan held. A wrong cache that holds one scan for the process
/// answers the first workspace's memory to the second.
#[tokio::test]
async fn a_bindings_held_rows_answer_no_other_binding() {
    let daemon = Daemon::start().await;
    let in_alpha = put(&daemon, "ws-alpha", "a", "DECISION", "alpha shared words").await;
    let in_beta = put(&daemon, "ws-beta", "b", "DECISION", "beta shared words").await;
    let mut alpha = Bound::to(&daemon, "ws-alpha", Some(DEFAULT_HELD_BYTES)).await;
    let beta = Bound::to(&daemon, "ws-beta", Some(DEFAULT_HELD_BYTES)).await;
    let alpha_alone = found(vec![result(&in_alpha, 1)], complete());
    let beta_alone = found(vec![result(&in_beta, 1)], complete());
    let scan = reads(&["tip", "objects:1"]);
    let held = reads(&["objects:0", "objects:1"]);

    assert_eq!(
        alpha.find("shared", 8).await,
        (alpha_alone.clone(), scan.clone())
    );
    assert_eq!(beta.find("shared", 8).await, (beta_alone.clone(), scan));
    assert_eq!(
        alpha.find("shared words", 8).await,
        (alpha_alone.clone(), held.clone())
    );
    assert_eq!(
        beta.find("shared words", 8).await,
        (beta_alone, held.clone())
    );

    let denied = json!({"source": "memory", "outcome": "denied"});
    let (answer, sent) = alpha.find_under(&beta.handle, "shared", 8, 0).await;
    assert_eq!(answer, found(vec![], denied));
    assert_eq!(sent, reads(&[]), "a denied Find reads nothing");

    let second = bind_request("b-2", &[1], "ws-beta", "p-1");
    let refused: BindAnswer = alpha.gateway.bind(&second).await;
    assert!(matches!(
        refused.body,
        BindBody::Refused {
            refusal: Refusal::AlreadyBound,
            ..
        }
    ));
    assert_eq!(alpha.find("shared", 8).await, (alpha_alone, held));
}

/// The bound on a held scan counts each row's slot of 48 bytes (two ends of 8 bytes, an expiry of 16 and two
/// numbers of 8, on a 64-bit target), its lowered text, which is the summary, a line feed and the empty rationale,
/// and its id. A scan of exactly the bound is held, and a scan one byte past it is not: each Find behind it scans.
/// A wrong cache that holds whatever a scan read reads no page under the smaller bound.
#[tokio::test]
async fn a_scan_past_the_byte_bound_is_not_held() {
    let daemon = Daemon::start().await;
    let first = put(&daemon, "ws-alpha", "m1", "DECISION", "alpha beta").await;
    let second = put(&daemon, "ws-alpha", "m2", "DECISION", "gamma").await;
    let text = "alpha beta\n".len() + "gamma\n".len();
    let bytes = 2 * 48 + text + first.object_id.len() + second.object_id.len();
    let answer = found(vec![result(&first, 1)], complete());

    let within = Bound::to(&daemon, "ws-alpha", Some(bytes)).await;
    assert_eq!(within.find("alpha", 8).await.0, answer);
    let (again, sent) = within.find("alpha", 8).await;
    assert_eq!(again, answer);
    assert_eq!(sent, reads(&["objects:0", "objects:1"]));

    let past = Bound::to(&daemon, "ws-alpha", Some(bytes - 1)).await;
    for _ in 0..2 {
        let (scanned, sent) = past.find("alpha", 8).await;
        assert_eq!(scanned, answer);
        assert_eq!(sent, reads(&["tip", "objects:1"]), "nothing is held");
    }
}

/// The bytes of a large row's summary: 18 of them pass a page's 8 MiB, and each fits a commit.
const LARGE_TEXT_BYTES: usize = 480 * 1024;

/// Rows of one large text field in a store of more than one page.
const LARGE_ROWS: usize = 19;

/// A store of [`LARGE_ROWS`] memories that hold `omega`, more than one page of them: their results, newest first,
/// and the count of rows on the store's first page.
async fn two_pages(daemon: &Daemon) -> (Vec<Value>, usize) {
    let mut newest_first = Vec::new();
    for index in 0..LARGE_ROWS {
        let name = format!("large-{index}");
        let text = format!("omega {index:04} {}", "z".repeat(LARGE_TEXT_BYTES));
        let written = put(daemon, "ws-alpha", &name, "DECISION", &text).await;
        newest_first.insert(0, result(&written, 1));
    }
    let first_page = daemon.read(Path::new(ALPHA_ROOT), None).await;
    assert_eq!(first_page["truncated"], true, "the rows pass one page");
    let on_first_page = first_page["rows"].as_array().unwrap().len();
    assert!((1..LARGE_ROWS).contains(&on_first_page));
    (newest_first, on_first_page)
}

/// A scan that a later page's failed call cut is held with its rows and its place, and is no whole scan: the Find
/// behind it reads the tip and the page that failed, no page twice, and answers every memory; the Find behind
/// that one reads no page. A wrong cache that holds a cut scan as a whole one answers the first page's memories as
/// `complete`; one that starts again at the tip sends a first page; one that ranks its new rows alone answers the
/// second page's memories. A scan that ends at a page the gateway refuses, here the first page served again for
/// the second, holds nothing, and the Find behind it scans from the tip.
#[tokio::test]
async fn a_scan_that_a_failed_page_cut_goes_on_behind_its_last_row() {
    let daemon = Daemon::start().await;
    let (newest_first, on_first_page) = two_pages(&daemon).await;
    let heads = format!("objects:{on_first_page}");
    let interrupted = found(
        newest_first[..on_first_page].to_vec(),
        partial("read_interrupted"),
    );

    let holding = Bound::to(&daemon, "ws-alpha", Some(DEFAULT_HELD_BYTES)).await;
    holding.fail_next.store(true, Ordering::SeqCst);
    let (answer, sent) = holding.find("omega", 32).await;
    assert_eq!(answer, interrupted);
    assert_eq!(sent, reads(&["tip", "next", &heads]));

    let (answer, sent) = holding.find("omega", 32).await;
    assert_eq!(answer, found(newest_first.clone(), complete()));
    assert_eq!(sent[..2], reads(&["objects:0", "next"]), "the scan goes on");
    let pages = |sent: &[String]| {
        sent.iter()
            .filter(|read| !read.starts_with("objects"))
            .count()
    };
    assert_eq!(pages(&sent), 1, "no page is read twice: {sent:?}");
    let (answer, sent) = holding.find("omega", 32).await;
    assert_eq!(answer, found(newest_first.clone(), complete()));
    assert_eq!(sent[0], "objects:0");
    assert_eq!(pages(&sent), 0, "the whole scan is held: {sent:?}");
    drop(holding);

    let refusing = Bound::to(&daemon, "ws-alpha", Some(DEFAULT_HELD_BYTES)).await;
    refusing.repeat_next.store(true, Ordering::SeqCst);
    let (answer, sent) = refusing.find("omega", 32).await;
    assert_eq!(answer, interrupted);
    assert_eq!(sent, reads(&["tip", "next", &heads]));
    let (answer, sent) = refusing.find("omega", 32).await;
    assert_eq!(answer, found(newest_first, complete()));
    assert_eq!(sent[..2], reads(&["tip", "next"]), "nothing was held");
}

/// A scan that goes on keeps the ids its held rows took, so a later page that serves one of them again is refused
/// as it is inside one scan: the Find answers the held rows with `read_interrupted`, and the scan is held no
/// longer. A wrong cache that forgets the ids takes the page and ranks the id twice.
#[tokio::test]
async fn a_scan_that_goes_on_keeps_the_ids_it_took() {
    let daemon = Daemon::start().await;
    let (newest_first, on_first_page) = two_pages(&daemon).await;
    let heads = format!("objects:{on_first_page}");
    let interrupted = found(
        newest_first[..on_first_page].to_vec(),
        partial("read_interrupted"),
    );
    let holding = Bound::to(&daemon, "ws-alpha", Some(DEFAULT_HELD_BYTES)).await;
    holding.fail_next.store(true, Ordering::SeqCst);
    assert_eq!(holding.find("omega", 32).await.0, interrupted);

    holding.duplicate_next.store(true, Ordering::SeqCst);
    let (answer, sent) = holding.find("omega", 32).await;
    assert_eq!(answer, interrupted);
    assert_eq!(sent, reads(&["objects:0", "next", &heads]));
    let (answer, sent) = holding.find("omega", 32).await;
    assert_eq!(answer, found(newest_first, complete()));
    assert_eq!(sent[..2], reads(&["tip", "next"]), "nothing was held");
}

/// A scan that its deadline cut inside a page goes on at the row it stopped at. Each reading of the clock moves it
/// 500 ms, so a first Find's budget of 5,000 ms ends at its tenth reading, some rows into the first page: the Find
/// answers `partial` with `deadline` and no result, as a gateway that holds nothing answers it each time it is
/// sent. The holding gateway's next Find reads the tip and the rows behind the last one taken in, and answers every
/// memory. A wrong cache that counts the row the deadline stopped at as taken in answers one memory too few. The
/// rows a cut scan took in count against the scan bound when it goes on. A commit behind a cut scan ends it as it
/// ends a whole one: the next Find scans from the tip and finds the new memory, where a cache that goes on
/// unchecked misses it.
#[tokio::test]
async fn a_scan_its_deadline_cut_goes_on_at_the_row_it_stopped_at() {
    let daemon = Daemon::start().await;
    let (newest_first, _) = two_pages(&daemon).await;
    let cut = found(vec![], partial("deadline"));
    let pages = |sent: &[String]| {
        sent.iter()
            .filter(|read| !read.starts_with("objects"))
            .count()
    };

    let scanning = Bound::to(&daemon, "ws-alpha", None).await;
    scanning.step_ms.store(500, Ordering::SeqCst);
    for _ in 0..2 {
        assert_eq!(
            scanning.find("omega", 32).await,
            (cut.clone(), reads(&["tip"]))
        );
    }
    drop(scanning);

    let holding = Bound::to(&daemon, "ws-alpha", Some(DEFAULT_HELD_BYTES)).await;
    holding.step_ms.store(500, Ordering::SeqCst);
    assert_eq!(
        holding.find("omega", 32).await,
        (cut.clone(), reads(&["tip"]))
    );
    holding.step_ms.store(0, Ordering::SeqCst);
    let (answer, sent) = holding.find("omega", 32).await;
    assert_eq!(answer, found(newest_first.clone(), complete()));
    assert_eq!(sent[..2], reads(&["objects:0", "next"]), "the scan goes on");
    assert_eq!(pages(&sent), 1, "{sent:?}");
    drop(holding);

    // The rows a cut scan took in count against the scan bound of the scan that goes on: ten rows in all.
    let bounded = Bound::within(&daemon, "ws-alpha", Some(DEFAULT_HELD_BYTES), Some(10)).await;
    bounded.step_ms.store(500, Ordering::SeqCst);
    assert_eq!(
        bounded.find("omega", 32).await,
        (cut.clone(), reads(&["tip"]))
    );
    bounded.step_ms.store(0, Ordering::SeqCst);
    let (answer, sent) = bounded.find("omega", 32).await;
    let ten = found(newest_first[..10].to_vec(), partial("scan_bound"));
    assert_eq!(answer, ten);
    assert_eq!(sent, reads(&["objects:0", "next", "objects:10"]));
    drop(bounded);

    let moved = Bound::to(&daemon, "ws-alpha", Some(DEFAULT_HELD_BYTES)).await;
    moved.step_ms.store(500, Ordering::SeqCst);
    assert_eq!(moved.find("omega", 32).await, (cut, reads(&["tip"])));
    moved.step_ms.store(0, Ordering::SeqCst);
    let newest = put(
        &daemon,
        "ws-alpha",
        "newest",
        "DECISION",
        "omega, the newest",
    )
    .await;
    let mut with_newest = vec![result(&newest, 1)];
    with_newest.extend(newest_first);
    let (answer, sent) = moved.find("omega", 32).await;
    assert_eq!(answer, found(with_newest, complete()));
    assert_eq!(
        sent[..2],
        reads(&["objects:0", "tip"]),
        "the scan starts again"
    );
}
