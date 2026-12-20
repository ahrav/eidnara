//! Find with a scan the gateway holds between requests, against the fixture daemon: a prototype of the outside
//! seat h17 (lens explore, word fields).
//!
//! Today a Find that meets its scan bound or its deadline has nowhere to go: a resent Find reads the same rows
//! from the tip and stops at the same place, so a memory behind that place is in no answer. `find_resumable`
//! holds the scan, as a database holds a cursor between fetches and a kernel a file's offset behind a descriptor,
//! and the next Find goes on behind the last row ranked, at the first Find's snapshot.
//!
//! Each test states today's answers beside the resumed ones. The expected lists are worked by hand from the
//! ranking's rule (more terms first, then the newer row); the last answer of a resumed scan is also held to the
//! answer of one Find with no scan bound.

use std::path::Path;
use std::sync::Arc;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use host_runtime::TargetKind;
use portable_contract::{FindAnswer, FindRequest, REJECTED_APPROACH, Refusal};
use portable_gateway::{
    CallFailed, Daemon as Seam, Gateway, GatewayConfig, Received, Route, Rows, SeedMemory,
    SeedStatement, Unreachable, Wire, Written, seed,
};
use serde_json::{Value, json};

use super::support::direct_host::{Launch, wait_for_store};
use super::{Daemon, bind_request, handle_of, refusal_of};

const WORKSPACE: &str = "ws-alpha";

fn start() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now)
}

/// A gateway whose clock stands still, so no Find's budget ends.
fn frozen(daemon: &Daemon) -> Gateway {
    daemon.gateway().with_clock(start)
}

async fn bound(gateway: &mut Gateway) -> String {
    handle_of(
        &gateway
            .bind(&bind_request("b-1", &[1], WORKSPACE, "p-1"))
            .await,
    )
}

async fn stated(config: &GatewayConfig, statement: &SeedStatement<'_>) -> Written {
    seed(
        config,
        &bind_request("s", &[1], WORKSPACE, "p-1"),
        statement,
    )
    .await
    .expect("seeded")
}

async fn put(config: &GatewayConfig, name: &str, text: &str) -> Written {
    let statement = SeedStatement::Put {
        name,
        memory: SeedMemory::tool("DECISION", text),
        writer: "agent:test",
    };
    stated(config, &statement).await
}

fn request(handle: &str, query: &str, limit: u32) -> FindRequest {
    FindRequest {
        request_id: "f-1".to_owned(),
        handle: handle.to_owned(),
        query: query.to_owned(),
        sources: vec!["memory".to_owned()],
        limit,
        deadline_ms: 5_000,
        candidates: None,
    }
}

fn value(answer: &FindAnswer) -> Value {
    serde_json::to_value(answer).unwrap()
}

/// Today's Find, received at the frozen clock's instant.
async fn find(gateway: &Gateway, request: &FindRequest) -> Value {
    let received = Received {
        at: start(),
        ..Received::now()
    };
    value(&gateway.find(request, received).await)
}

/// One resumable Find, received at `at`.
async fn resumed(
    gateway: &Gateway,
    request: &FindRequest,
    resume: Option<&str>,
    at: Instant,
) -> (Value, Option<String>) {
    let received = Received {
        at,
        ..Received::now()
    };
    let (answer, token) = gateway.find_resumable(request, received, resume).await;
    (value(&answer), token)
}

/// The answers of a scan from its first Find to the one that returns no token, each Find passing the token of the
/// one before and received at `now()`; it stops after `most` Finds.
async fn scan(
    gateway: &Gateway,
    request: &FindRequest,
    most: usize,
    now: impl Fn() -> Instant,
) -> Vec<(Value, Option<String>)> {
    let mut answers: Vec<(Value, Option<String>)> = Vec::new();
    while answers.len() < most {
        let token = answers.last().and_then(|(_, token)| token.clone());
        let answer = resumed(gateway, request, token.as_deref(), now()).await;
        let done = answer.1.is_none();
        answers.push(answer);
        if done {
            break;
        }
    }
    answers
}

fn result(memory: &Written) -> Value {
    json!({"source": "memory", "key": memory.object_id, "revision": memory.revision, "label": "inferred"})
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

/// The daemon killed and started again on its state root, as a crash and a restart leave it.
async fn restarted(daemon: Daemon) -> Daemon {
    let Daemon {
        mut fixture,
        client,
        scratch,
        _state: state,
    } = daemon;
    fixture.kill();
    drop(client);
    let fixture = Launch::at(state.path().to_path_buf())
        .config_home(&scratch.path().join("config-home"))
        .start();
    let client = fixture.client().await;
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, "readiness")
        .await;
    wait_for_store(&client, route, "readiness").await;
    Daemon {
        fixture,
        client,
        scratch,
        _state: state,
    }
}

/// Twelve memories, the oldest alone holding the query's term, behind a scan bound of five. Today's Find answers
/// the bound and no result however often it is sent. The resumed Finds read five, five and two rows, and the
/// third answers the memory with `complete`, as one Find with no bound does.
///
/// Rejects: a resumed Find that starts again at the tip (it never returns the memory); a scan held without its
/// place (the second Find answers the first's rows again and the third still meets the bound).
#[tokio::test]
async fn resumed_finds_reach_a_memory_past_the_scan_bound_that_no_resent_find_returns() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let needle = put(&config, "m-00", "the needle is in the oldest memory").await;
    for index in 1..12 {
        put(&config, &format!("m-{index:02}"), "hay and no more").await;
    }

    let mut gateway = frozen(&daemon).with_scan_bound(5);
    let handle = bound(&mut gateway).await;
    let request = request(&handle, "needle", 8);
    for _ in 0..4 {
        assert_eq!(
            find(&gateway, &request).await,
            found(vec![], partial("scan_bound")),
            "today's Find, resent, meets the same bound"
        );
    }

    let tip = daemon.tip().await;
    let answers = scan(&gateway, &request, 8, start).await;
    assert_eq!(daemon.tip().await, tip, "a resumed Find writes nothing");
    let (answers, tokens): (Vec<Value>, Vec<Option<String>>) = answers.into_iter().unzip();
    assert_eq!(
        answers,
        [
            found(vec![], partial("scan_bound")),
            found(vec![], partial("scan_bound")),
            found(vec![result(&needle)], complete()),
        ]
    );
    let token = tokens[0].as_deref().expect("a held scan has a token");
    assert_eq!(token.len(), 64, "256 random bits, as a handle");
    assert_eq!(
        tokens,
        [Some(token.to_owned()), Some(token.to_owned()), None]
    );
    gateway.close().await;

    let mut unbounded = frozen(&daemon);
    let handle = bound(&mut unbounded).await;
    let whole = find(&unbounded, &request_of(&handle, &request)).await;
    assert_eq!(whole, answers[2], "one Find with no bound in its way");
    unbounded.close().await;
}

/// `request` under another gateway's handle.
fn request_of(handle: &str, request: &FindRequest) -> FindRequest {
    FindRequest {
        handle: handle.to_owned(),
        ..request.clone()
    }
}

/// Nine memories behind a scan bound of three, with the row of three terms the oldest: each resumed answer is the
/// top three of every row read so far, and the last is the top three of the whole state.
///
/// Rejects: a resumed Find that ranks its own rows alone (the last answer is then m0, m1, m2); one that keeps the
/// first answer's rows and appends (m7, m8, m6 stay ahead of m0).
#[tokio::test]
async fn each_resumed_answer_ranks_every_row_the_scan_has_read() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let texts = [
        "alpha beta gamma",
        "alpha beta",
        "alpha",
        "none of the terms",
        "alpha beta",
        "alpha",
        "gamma",
        "beta alpha",
        "alpha",
    ];
    let mut m = Vec::new();
    for (index, text) in texts.iter().enumerate() {
        m.push(put(&config, &format!("m-{index}"), text).await);
    }

    let mut gateway = frozen(&daemon).with_scan_bound(3);
    let handle = bound(&mut gateway).await;
    let request = request(&handle, "alpha beta gamma", 3);
    let top = |rows: [usize; 3]| rows.iter().map(|&row| result(&m[row])).collect::<Vec<_>>();
    let answers: Vec<Value> = scan(&gateway, &request, 8, start)
        .await
        .into_iter()
        .map(|(answer, _)| answer)
        .collect();
    assert_eq!(
        answers,
        [
            // m8, m7, m6 read: two terms, then the newer of the rows of one term.
            found(top([7, 8, 6]), partial("scan_bound")),
            // m5, m4, m3 read as well: m4 has two terms.
            found(top([7, 4, 8]), partial("scan_bound")),
            // m2, m1, m0 read as well: m0 has three terms, and m1 is the oldest of the rows of two.
            found(top([0, 7, 4]), complete()),
        ]
    );
    gateway.close().await;

    let mut unbounded = frozen(&daemon);
    let handle = bound(&mut unbounded).await;
    let whole = find(&unbounded, &request_of(&handle, &request)).await;
    assert_eq!(whole, answers[2]);
    unbounded.close().await;
}

/// A scan reads one state: a memory written after the first Find is in no answer of the scan, and a memory of that
/// state that is retired before the scan reaches it is ranked at the snapshot and left out when the answer is
/// made, with `read_interrupted`, as the contract's rule of one state gives for one Find.
///
/// Rejects: later pages read at the tip (the retired row is then not read, and the last answer is `complete`); a
/// resumed Find that starts again (the new memory is then a result).
#[tokio::test]
async fn a_resumed_scan_reads_the_state_of_its_first_find() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let mut m = Vec::new();
    for index in 0..6 {
        m.push(put(&config, &format!("m-{index}"), "alpha").await);
    }

    let mut gateway = frozen(&daemon).with_scan_bound(3);
    let handle = bound(&mut gateway).await;
    let request = request(&handle, "alpha", 8);
    let (first, token) = resumed(&gateway, &request, None, start()).await;
    let newest = |rows: &[usize]| rows.iter().map(|&row| result(&m[row])).collect::<Vec<_>>();
    assert_eq!(first, found(newest(&[5, 4, 3]), partial("scan_bound")));

    let later = put(&config, "m-later", "alpha").await;
    let retire = SeedStatement::Retire {
        memory: &m[0],
        writer: "agent:test",
    };
    stated(&config, &retire).await;

    let (second, done) = resumed(&gateway, &request, token.as_deref(), start()).await;
    assert_eq!(
        second,
        found(newest(&[5, 4, 3, 2, 1]), partial("read_interrupted"))
    );
    assert_eq!(done, None, "the scan read its last page");
    gateway.close().await;

    let mut unbounded = frozen(&daemon);
    let handle = bound(&mut unbounded).await;
    let mut now = vec![result(&later)];
    now.extend(newest(&[5, 4, 3, 2, 1]));
    assert_eq!(
        find(&unbounded, &request_of(&handle, &request)).await,
        found(now, complete()),
        "a new Find reads the new state"
    );
    unbounded.close().await;
}

/// A gateway holds one scan, and a token names it alone: a Find of another query or limit ends the held scan though
/// it passes the token, a token that names no held scan starts a new one, and a denied Find leaves the held scan.
///
/// Rejects: a denied Find that ends the held scan; a scan that goes on for another query, for another limit, or
/// under any token.
#[tokio::test]
async fn a_token_names_one_scan_and_a_denied_find_leaves_it() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let mut m = Vec::new();
    for index in 0..4 {
        m.push(put(&config, &format!("m-{index}"), "alpha beta").await);
    }
    let mut gateway = frozen(&daemon).with_scan_bound(2);
    let handle = bound(&mut gateway).await;
    let alpha = request(&handle, "alpha", 8);
    let beta = request(&handle, "beta", 8);
    let newest = |rows: &[usize]| rows.iter().map(|&row| result(&m[row])).collect::<Vec<_>>();
    let first_two = found(newest(&[3, 2]), partial("scan_bound"));
    let all_four = found(newest(&[3, 2, 1, 0]), complete());

    let (answer, token) = resumed(&gateway, &alpha, None, start()).await;
    assert_eq!(answer, first_two);
    let token = token.expect("a held scan");

    // A Find of an unknown handle is denied and takes nothing from the gateway.
    let unknown = request("0".repeat(64).as_str(), "alpha", 8);
    let (denied, none) = resumed(&gateway, &unknown, Some(&token), start()).await;
    assert_eq!(denied["sources"][0]["outcome"], "denied");
    assert_eq!(none, None);
    let (answer, done) = resumed(&gateway, &alpha, Some(&token), start()).await;
    assert_eq!(
        (answer, done),
        (all_four.clone(), None),
        "the held scan went on"
    );

    // Another query under the first scan's token is a new scan, with a token of its own.
    let (_, token) = resumed(&gateway, &alpha, None, start()).await;
    let token = token.expect("a held scan");
    let (answer, other) = resumed(&gateway, &beta, Some(&token), start()).await;
    assert_eq!(answer, first_two, "the first rows of the new query's scan");
    let other = other.expect("the new scan is held");
    assert_ne!(other, token);

    // The first scan ended with that Find: its token starts a new scan of its query.
    let (answer, again) = resumed(&gateway, &alpha, Some(&token), start()).await;
    assert_eq!(answer, first_two);
    let again = again.expect("the new scan is held");
    assert!(again != token && again != other);

    // Another limit under a held scan's token is a new scan as well.
    let fewer = request(&handle, "alpha", 2);
    let (answer, limited) = resumed(&gateway, &fewer, Some(&again), start()).await;
    assert_eq!(answer, first_two);
    assert!(limited.is_some_and(|limited| limited != again));

    // So is the held scan's own query and limit under a token that is not the scan's, and under none.
    let (_, held) = resumed(&gateway, &alpha, None, start()).await;
    let held = held.expect("a held scan");
    let not_held = "0".repeat(64);
    let (answer, other) = resumed(&gateway, &alpha, Some(&not_held), start()).await;
    assert_eq!(
        answer, first_two,
        "the first rows again, not the scan's next"
    );
    assert!(other.is_some_and(|other| other != held));
    let (answer, _) = resumed(&gateway, &alpha, None, start()).await;
    assert_eq!(answer, first_two);
    gateway.close().await;
}

/// Sixteen matching memories and a clock that moves half a second at each reading, under a deadline of five
/// seconds: ten readings. Today's Find reads two pages' worth of clock, ranks seven rows and meets its deadline at
/// the eighth, every time it is sent. The resumed Finds each rank the rows their budget allows and go on, and the
/// last one answers all sixteen with `complete`.
///
/// Rejects: a resumed Find that drops the rows ranked before its deadline (the scan never ends); one that holds no
/// scan once its last page is read (the answer's own calls then never fit a budget that the scan spent).
#[tokio::test]
async fn resumed_finds_end_a_scan_that_outlasts_every_deadline() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let mut m = Vec::new();
    for index in 0..16 {
        m.push(put(&config, &format!("m-{index:02}"), "alpha").await);
    }
    let ticks = Arc::new(AtomicU64::new(0));
    let base = start();
    let reading = {
        let ticks = Arc::clone(&ticks);
        move || {
            base + Duration::from_millis(500)
                * u32::try_from(ticks.fetch_add(1, Ordering::SeqCst)).unwrap()
        }
    };
    let mut gateway = daemon.gateway().with_clock(reading.clone());
    let handle = bound(&mut gateway).await;
    let request = request(&handle, "alpha", 32);

    for _ in 0..4 {
        let received = Received {
            at: reading(),
            ..Received::now()
        };
        assert_eq!(
            value(&gateway.find(&request, received).await),
            found(vec![], partial("deadline")),
            "today's Find, resent, meets the same deadline"
        );
    }

    let answers = scan(&gateway, &request, 12, &reading).await;
    let (last, held) = answers.split_last().expect("an answer");
    for (answer, token) in held {
        assert_eq!(answer, &found(vec![], partial("deadline")));
        assert!(token.is_some());
    }
    assert!(held.len() >= 2, "the scan took more than one deadline");
    let newest_first: Vec<Value> = m.iter().rev().map(result).collect();
    assert_eq!(last, &(found(newest_first, complete()), None));
    gateway.close().await;
}

/// What a Bind, a close and a restart of the daemon do to a held scan. A second Bind is refused and leaves the
/// scan, as it leaves the binding. A close ends the scan with its gateway: the token names nothing on a new
/// gateway, where a Find that passes it starts a new scan. A Find that finds the daemon lost answers
/// `unavailable`, and the gateway holds the scan no longer; on the daemon started again, a new gateway reads the
/// store's rows from the tip, and the old token starts a new scan there as well.
///
/// Rejects: a scan kept past a lost daemon (the Find behind the restart then returns a token); a token that a
/// second gateway honours.
#[tokio::test]
async fn a_second_bind_leaves_a_held_scan_and_a_close_or_a_lost_daemon_ends_it() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let mut m = Vec::new();
    for index in 0..6 {
        m.push(put(&config, &format!("m-{index}"), "alpha").await);
    }
    let newest = |rows: &[usize]| rows.iter().map(|&row| result(&m[row])).collect::<Vec<_>>();
    let first_two = found(newest(&[5, 4]), partial("scan_bound"));
    let first_four = found(newest(&[5, 4, 3, 2]), partial("scan_bound"));
    let all_six = found(newest(&[5, 4, 3, 2, 1, 0]), complete());

    let mut gateway = frozen(&daemon).with_scan_bound(2);
    let handle = bound(&mut gateway).await;
    let alpha = request(&handle, "alpha", 8);
    let (answer, token) = resumed(&gateway, &alpha, None, start()).await;
    assert_eq!(answer, first_two);
    let token = token.expect("a held scan");
    let second = gateway
        .bind(&bind_request("b-2", &[1], "ws-beta", "p-1"))
        .await;
    assert_eq!(refusal_of(&second), Refusal::AlreadyBound);
    let (answer, same) = resumed(&gateway, &alpha, Some(&token), start()).await;
    assert_eq!(
        (answer, same.as_deref()),
        (first_four.clone(), Some(token.as_str())),
        "the scan went on behind a refused Bind"
    );
    gateway.close().await;

    let mut gateway = frozen(&daemon).with_scan_bound(2);
    let handle = bound(&mut gateway).await;
    let alpha = request(&handle, "alpha", 8);
    let (answer, held) = resumed(&gateway, &alpha, Some(&token), start()).await;
    assert_eq!(
        answer, first_two,
        "a closed gateway's token starts a new scan"
    );
    let held = held.expect("the new gateway's scan");
    assert_ne!(held, token);

    let daemon = restarted(daemon).await;
    for _ in 0..2 {
        let (answer, none) = resumed(&gateway, &alpha, Some(&held), start()).await;
        assert_eq!(answer, found(vec![], unavailable()), "the daemon is lost");
        assert_eq!(none, None, "no scan is held behind a lost daemon");
    }
    gateway.close().await;

    let mut gateway = frozen(&daemon).with_scan_bound(2);
    let handle = bound(&mut gateway).await;
    let alpha = request(&handle, "alpha", 8);
    let (answer, next) = resumed(&gateway, &alpha, Some(&held), start()).await;
    assert_eq!(answer, first_two, "a new scan of the store started again");
    let next = next.expect("the scan is held");
    assert!(next != held && next != token);
    let (answer, same) = resumed(&gateway, &alpha, Some(&next), start()).await;
    assert_eq!((answer, same.as_deref()), (first_four, Some(next.as_str())));
    let (answer, done) = resumed(&gateway, &alpha, Some(&next), start()).await;
    assert_eq!((answer, done), (all_six, None));
    gateway.close().await;
}

/// A scan judges expiry at the instant of its first Find, as one Find judges it at the instant it was received: a
/// rejected approach that expires between the first Find and the one that reads it is a result of the scan, and
/// is none of a new scan begun after it expired.
///
/// Rejects: a resumed Find that judges expiry at its own instant (the scan's last answer then holds no result).
#[tokio::test]
async fn a_resumed_scan_judges_expiry_at_the_instant_of_its_first_find() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let text = "Trigger: deploy on friday\nRejected strategy: force push\nRejection reason: loses history\nExpires at: 1500\n";
    let rejected = SeedStatement::Put {
        name: "rejected",
        memory: SeedMemory::tool(REJECTED_APPROACH, text),
        writer: "agent:test",
    };
    let rejected = stated(&config, &rejected).await;
    for index in 0..2 {
        put(&config, &format!("m-{index}"), "hay and no more").await;
    }
    let mut gateway = frozen(&daemon).with_scan_bound(2);
    let handle = bound(&mut gateway).await;
    let request = request(&handle, "deploy force push", 8);
    let at = |unix_ms| Received {
        at: start(),
        unix_ms,
    };

    let (answer, token) = gateway.find_resumable(&request, at(1_000), None).await;
    assert_eq!(value(&answer), found(vec![], partial("scan_bound")));
    let token = token.expect("a held scan");
    let (answer, done) = gateway
        .find_resumable(&request, at(2_000), Some(&token))
        .await;
    assert_eq!(
        (value(&answer), done),
        (found(vec![result(&rejected)], complete()), None),
        "judged at the scan's first instant, 1,000"
    );

    let (answer, token) = gateway.find_resumable(&request, at(2_000), None).await;
    assert_eq!(value(&answer), found(vec![], partial("scan_bound")));
    let (answer, done) = gateway
        .find_resumable(&request, at(2_000), token.as_deref())
        .await;
    assert_eq!(
        (value(&answer), done),
        (found(vec![], complete()), None),
        "a scan begun at 2,000 finds it expired"
    );
    gateway.close().await;
}

/// The fixture daemon behind a clock the test moves: each page of a scan takes `page_ms` of it, and nothing else
/// takes any. It counts the pages a scan asks for.
struct Paged {
    wire: Wire,
    page_ms: u64,
    elapsed_ms: Arc<AtomicU64>,
    pages: Arc<AtomicUsize>,
}

impl Seam for Paged {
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
        let scans = matches!(rows, Rows::Tip | Rows::Next(_));
        let body = self.wire.read(route, rows, limit).await;
        if scans {
            self.pages.fetch_add(1, Ordering::SeqCst);
            self.elapsed_ms.fetch_add(self.page_ms, Ordering::SeqCst);
        }
        body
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

/// A store of two pages, the query's term in the oldest row, a page that takes 400 ms and a deadline of 700 ms.
/// Today's Find sends the second page into the 300 ms left, drops it at the deadline and answers no result, every
/// time. A Find of a held scan sends no page that its time left cannot hold: it ends 300 ms before its deadline
/// with one page asked, and the next Find asks the second page and answers the memory.
///
/// Rejects: a later page sent whatever the time left (the first Find then asks two pages and ends behind its
/// deadline).
#[tokio::test]
async fn a_find_of_a_held_scan_sends_no_page_that_its_time_left_cannot_hold() {
    /// A row's bytes: 18 such rows pass a page's 8 MiB of decision payload, and each fits a commit.
    const LARGE: usize = 480 * 1024;
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let needle = put(&config, "m-00", &format!("needle {}", "z".repeat(LARGE))).await;
    for index in 1..19 {
        let text = format!("{index:04} {}", "z".repeat(LARGE));
        put(&config, &format!("m-{index:02}"), &text).await;
    }

    let elapsed_ms = Arc::new(AtomicU64::new(0));
    let pages = Arc::new(AtomicUsize::new(0));
    let seam = Paged {
        wire: Wire::at(&daemon.fixture.connection_file()),
        page_ms: 400,
        elapsed_ms: Arc::clone(&elapsed_ms),
        pages: Arc::clone(&pages),
    };
    let base = start();
    let now = {
        let elapsed_ms = Arc::clone(&elapsed_ms);
        move || base + Duration::from_millis(elapsed_ms.load(Ordering::SeqCst))
    };
    let mut gateway = Gateway::with_daemon(config, seam).with_clock(now.clone());
    let handle = handle_of(
        &gateway
            .bind(&bind_request("b-1", &[1], WORKSPACE, "p-1"))
            .await,
    );
    let request = FindRequest {
        deadline_ms: 700,
        ..request(&handle, "needle", 8)
    };
    let received = || Received {
        at: now(),
        ..Received::now()
    };
    let spent = |since: u64| elapsed_ms.load(Ordering::SeqCst) - since;

    for _ in 0..2 {
        let (since, asked) = (spent(0), pages.load(Ordering::SeqCst));
        let answer = gateway.find(&request, received()).await;
        assert_eq!(value(&answer), found(vec![], partial("deadline")));
        assert_eq!(
            pages.load(Ordering::SeqCst) - asked,
            2,
            "today's Find asks both"
        );
        assert_eq!(spent(since), 800, "and ends behind its deadline");
    }

    let (since, asked) = (spent(0), pages.load(Ordering::SeqCst));
    let (answer, token) = gateway.find_resumable(&request, received(), None).await;
    assert_eq!(value(&answer), found(vec![], partial("deadline")));
    assert_eq!(pages.load(Ordering::SeqCst) - asked, 1, "one page asked");
    assert_eq!(
        spent(since),
        400,
        "the Find ends 300 ms before its deadline"
    );
    let token = token.expect("a held scan");

    let (answer, done) = gateway
        .find_resumable(&request, received(), Some(&token))
        .await;
    assert_eq!(
        (value(&answer), done),
        (found(vec![result(&needle)], complete()), None)
    );
    assert_eq!(
        pages.load(Ordering::SeqCst) - asked,
        2,
        "each page asked once"
    );
}

/// The snapshot every page of [`InMemory`] is read at.
const AS_OF: u64 = 90;

/// A store held in memory behind the seam: rows in the daemon's wire shape and serving order, served
/// `page_rows` to a page, each object the head of its own chain under the key `key-<id>`. It counts the rows it
/// serves to scans.
#[derive(Clone)]
struct InMemory {
    rows: Arc<Vec<Value>>,
    page_rows: usize,
    scanned: Arc<AtomicUsize>,
}

impl InMemory {
    fn place(row: &Value) -> (u64, &str) {
        let object = &row["object"];
        (
            object["created_commit_seq"].as_u64().unwrap(),
            object["object_id"].as_str().unwrap(),
        )
    }

    fn page(rows: Vec<Value>, truncated: bool) -> Vec<u8> {
        let page = json!({
            "gated": false,
            "known_as_of": AS_OF,
            "rows": rows,
            "state": {"kind": "available"},
            "tip": AS_OF,
            "truncated": truncated,
        });
        serde_json::to_vec(&page).unwrap()
    }

    /// The page of a scan that begins at `from`.
    fn scan(&self, from: usize) -> Vec<u8> {
        let to = self.rows.len().min(from + self.page_rows);
        self.scanned.fetch_add(to - from, Ordering::SeqCst);
        Self::page(self.rows[from..to].to_vec(), to < self.rows.len())
    }
}

impl Seam for InMemory {
    type Route = ();

    async fn open(&self, _root: &Path, _session: &str) -> Result<(), Unreachable> {
        Ok(())
    }

    async fn read(
        &self,
        _route: &(),
        rows: Rows<'_>,
        _limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        Ok(match rows {
            Rows::Tip => self.scan(0),
            Rows::Next(next) => {
                assert_eq!(
                    next.as_of, AS_OF,
                    "a later page reads the first page's snapshot"
                );
                let behind = |row: &Value| {
                    let (seq, id) = Self::place(row);
                    seq < next.created_commit_seq
                        || (seq == next.created_commit_seq && id > next.object_id.as_str())
                };
                let from = self.rows.iter().position(behind);
                self.scan(from.unwrap_or(self.rows.len()))
            }
            Rows::Objects { ids, .. } => {
                let asked = |row: &&Value| ids.contains(&Self::place(row).1);
                Self::page(self.rows.iter().filter(asked).cloned().collect(), false)
            }
        })
    }

    async fn chain(
        &self,
        _route: &(),
        ids: &[&str],
        _limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let chains: Vec<Value> = ids
            .iter()
            .map(|id| {
                json!({
                    "state": "resolved",
                    "first_id": format!("key-{id}"),
                    "head_id": id,
                    "head_first_id": format!("key-{id}"),
                    "head_revision": 1,
                    "head_live": true,
                })
            })
            .collect();
        let answer = json!({"chains": chains, "state": {"kind": "available"}});
        Ok(serde_json::to_vec(&answer).unwrap())
    }
}

/// A generator of the test's own: SplitMix64, so a failing case is named by its number alone.
struct Generated(u64);

impl Generated {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A number from `low` to `high`, both among them.
    fn within(&mut self, low: usize, high: usize) -> usize {
        low + usize::try_from(self.next() % u64::try_from(high - low + 1).unwrap()).unwrap()
    }
}

/// One generated memory, as the model below ranks it.
struct Modelled {
    id: String,
    seq: u64,
    terms: usize,
}

/// On 400 generated stores, each with its own page size, scan bound and limit: the resumed Finds are as many as
/// the store's memories over the bound, rounded up; the answer of each is the top, by a ranking written here, of
/// the memories the scan has read by then, `partial` with `scan_bound` until the last and `complete` there; the
/// last equals today's Find with no bound; and the scans were served no more rows than the store holds and one
/// page for each Find beside them.
///
/// The stores hold rows of one commit and of several, memories of no term, and rows that are no memory, which a
/// bound does not count. Rejects, beside the defects of the tests above: a scan that counts every row toward the
/// bound; a scan that goes on a page too far or a row too early.
#[tokio::test]
async fn resumed_finds_answer_the_top_of_the_rows_read_so_far_on_generated_stores() {
    let scratch = tempfile::tempdir().unwrap();
    let config = || {
        GatewayConfig::new(scratch.path().join("connection.json"))
            .with_home(None)
            .with_reserved_probe(scratch.path().join("no-reserved-path"))
    };
    let words = ["alpha", "beta", "gamma"];
    let (mut stores_past_a_bound, mut stores_of_other_rows) = (0, 0);
    for case in 0..400u64 {
        let mut generated = Generated(case);
        let count = generated.within(0, 40);
        let mut seq = 80u64;
        let mut rows = Vec::new();
        let mut memories: Vec<Modelled> = Vec::new();
        for index in 0..count {
            seq -= u64::try_from(generated.within(0, 1)).unwrap();
            let id = format!("m{index:03}");
            let held: Vec<&str> = words
                .iter()
                .copied()
                .filter(|_| generated.within(0, 2) == 0)
                .collect();
            let text = format!("row {}", held.join(" "));
            let memory = generated.within(0, 6) != 0;
            rows.push(json!({
                "decision": {"decision_kind": "DECISION", "payload": {"rationale": "", "summary": text}},
                "labeled": true,
                "object": {
                    "created_commit_seq": seq,
                    "domain_id": if memory { "memory" } else { "other" },
                    "invalidated_commit_seq": null,
                    "object_id": id,
                    "object_kind": "decision",
                    "sensitivity": "normal",
                    "source_id": "eidnara_memory",
                    "source_kind": "assistant",
                    "source_revision": 1,
                    "superseded_by": null,
                },
                "scope_id": "project:scope",
                "token": {"known_as_of": AS_OF, "object_id": id},
                "visibility": "labeled",
            }));
            if memory {
                memories.push(Modelled {
                    id,
                    seq,
                    terms: held.len(),
                });
            }
        }
        let bound = generated.within(1, memories.len() + 1);
        let limit = generated.within(1, 4);
        let store = InMemory {
            rows: Arc::new(rows),
            page_rows: generated.within(1, 7),
            scanned: Arc::new(AtomicUsize::new(0)),
        };
        // The model: the memories read so far that hold a term, more terms first, then the newer commit, then the
        // lower id, cut at the limit.
        let top = |read: usize| {
            let mut ranked: Vec<&Modelled> =
                memories[..read].iter().filter(|m| m.terms > 0).collect();
            ranked.sort_by(|a, b| (b.terms, b.seq, &a.id).cmp(&(a.terms, a.seq, &b.id)));
            ranked
                .into_iter()
                .take(limit)
                .map(|m| json!({"source": "memory", "key": format!("key-{}", m.id), "revision": 1, "label": "inferred"}))
                .collect::<Vec<_>>()
        };

        let mut gateway = Gateway::with_daemon(config(), store.clone())
            .with_clock(start)
            .with_scan_bound(bound);
        let handle = handle_of(
            &gateway
                .bind(&bind_request("b-1", &[1], WORKSPACE, "p-1"))
                .await,
        );
        let request = request(&handle, "alpha beta gamma", u32::try_from(limit).unwrap());
        let received = Received {
            at: start(),
            ..Received::now()
        };
        let mut answers = Vec::new();
        let mut token: Option<String> = None;
        loop {
            let (answer, next) = gateway
                .find_resumable(&request, received, token.as_deref())
                .await;
            answers.push(value(&answer));
            token = next;
            if token.is_none() {
                break;
            }
            assert!(answers.len() <= count, "case {case}: the scan does not end");
        }
        let finds = memories.len().div_ceil(bound).max(1);
        assert_eq!(answers.len(), finds, "case {case}");
        for (index, answer) in answers.iter().enumerate() {
            let read = memories.len().min((index + 1) * bound);
            let report = if index + 1 == finds {
                complete()
            } else {
                partial("scan_bound")
            };
            assert_eq!(
                answer,
                &found(top(read), report),
                "case {case}, Find {index}"
            );
        }
        let served = store.scanned.load(Ordering::SeqCst);
        assert!(
            served <= count + finds * store.page_rows,
            "case {case}: {served} rows served of {count}"
        );

        let mut unbounded = Gateway::with_daemon(config(), store.clone()).with_clock(start);
        let handle = handle_of(
            &unbounded
                .bind(&bind_request("b-1", &[1], WORKSPACE, "p-1"))
                .await,
        );
        let whole = value(
            &unbounded
                .find(&request_of(&handle, &request), received)
                .await,
        );
        assert_eq!(&whole, answers.last().unwrap(), "case {case}");
        stores_past_a_bound += usize::from(finds > 1);
        stores_of_other_rows += usize::from(memories.len() < count);
    }
    // The states the property needs occur: scans of more than one Find, and rows the bound does not count.
    assert!(stores_past_a_bound >= 100, "{stores_past_a_bound}");
    assert!(stores_of_other_rows >= 100, "{stores_of_other_rows}");
}
