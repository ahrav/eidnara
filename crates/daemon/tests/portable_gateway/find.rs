//! Find against the fixture daemon: what the binding sees and nothing else (IS1), one snapshot while the store
//! moves (FD1), expiry before the cut (FD4), the scan bound over real pages, and a lost daemon (PC4). The rows
//! are the daemon's own, so these cases also decode the read route's rows as the daemon serves them.
//!
//! Find reports no match with complete coverage when no live row matches the query. With 1 ms remaining, Find
//! sends the page request with a 1 ms limit.
//!
//! A page of `kernel.read` holds at most 8 MiB of decision payload, and one commit at most about 1 MiB, so a
//! store of more than a page is built from rows of one large text field each, in commits of their own.

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use portable_contract::{FindAnswer, FindRequest, MAX_REVISION, REJECTED_APPROACH};
use portable_gateway::{
    CallFailed, Daemon as Seam, Gateway, GatewayConfig, Received, Route, Rows, SeedMemory,
    SeedStatement, Unreachable, Wire, Written, seed,
};
use serde_json::{Value, json};

use super::{ALPHA_ROOT, BETA_ROOT, Daemon, bind_request, handle_of, insert_decision};

/// The bytes of a large row's summary: 18 of them pass a page's 8 MiB, and each fits a commit.
const LARGE_TEXT_BYTES: usize = 480 * 1024;

/// Rows of one large text field in a store of more than one page.
const LARGE_ROWS: usize = 19;

const BUDGET_MS: u32 = 5_000;

fn start() -> Instant {
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now)
}

/// The fixture's own work spends none of the budget of a Find received at [`start`].
fn frozen(daemon: &Daemon) -> Gateway {
    daemon.gateway().with_clock(start)
}

async fn bound<D: Seam>(gateway: &mut Gateway<D>, request_id: &str, workspace: &str) -> String {
    handle_of(
        &gateway
            .bind(&bind_request(request_id, &[1], workspace, "p-1"))
            .await,
    )
}

/// The text of a large row; it holds no term of the queries below.
fn large_text(index: usize) -> String {
    format!("{index:04} {}", "z".repeat(LARGE_TEXT_BYTES))
}

fn put<'a>(name: &'a str, text: &'a str) -> SeedStatement<'a> {
    SeedStatement::Put {
        name,
        memory: SeedMemory::tool("DECISION", text),
        writer: "agent:test",
    }
}

/// Seeds `statement` in the unmapped workspace `workspace`.
async fn seeded(config: &GatewayConfig, workspace: &str, statement: &SeedStatement<'_>) -> Written {
    seed(
        config,
        &bind_request("s", &[1], workspace, "p-1"),
        statement,
    )
    .await
    .expect("seeded")
}

/// Each large row gets its own commit to keep the payload within the commit limit.
async fn large_rows(
    config: &GatewayConfig,
    workspace: &str,
    prefix: &str,
    count: usize,
) -> Vec<Written> {
    let mut written = Vec::with_capacity(count);
    for index in 0..count {
        let name = format!("{workspace}-large-{index}");
        let text = format!("{prefix}{}", large_text(index));
        written.push(seeded(config, workspace, &put(&name, &text)).await);
    }
    written
}

impl Daemon {
    async fn page(&self, root: &Path, object_ids: Option<&[&str]>) -> (Vec<String>, bool) {
        let read = self.read(root, object_ids).await;
        let ids = read["rows"]
            .as_array()
            .expect("an available read holds rows")
            .iter()
            .map(|row| row["object"]["object_id"].as_str().unwrap().to_owned())
            .collect();
        (ids, read["truncated"] == true)
    }
}

fn find_request(handle: &str, query: &str, limit: u32) -> FindRequest {
    FindRequest {
        request_id: "f-1".to_owned(),
        handle: handle.to_owned(),
        query: query.to_owned(),
        sources: vec!["memory".to_owned()],
        limit,
        deadline_ms: BUDGET_MS,
        candidates: None,
    }
}

async fn find<D: Seam>(gateway: &Gateway<D>, request: &FindRequest) -> Vec<u8> {
    let received = Received {
        at: start(),
        ..Received::now()
    };
    let answer: FindAnswer = gateway.find(request, received).await;
    serde_json::to_vec(&answer).unwrap()
}

fn decoded(answer: &[u8]) -> Value {
    serde_json::from_slice(answer).unwrap()
}

fn result(key: &str, revision: u64) -> Value {
    json!({"source": "memory", "key": key, "revision": revision, "label": "inferred"})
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

/// Find returns byte-identical answers for the bound workspace after another workspace writes more than a page
/// of newer matching rows and after the bound workspace gains matching `secret`, rejected, and over-range rows.
/// Find excludes `secret` and rejected rows, filters out rows with `source_revision` above 2^53-1, and includes
/// matching `sensitive` rows from the bound workspace.
#[tokio::test]
async fn a_find_sees_its_own_workspace_and_no_hidden_row() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let alpha = Path::new(ALPHA_ROOT);
    let beta = Path::new(BETA_ROOT);
    let old = seeded(
        &config,
        "ws-alpha",
        &put("old", "the release checklist, first draft"),
    )
    .await;
    let new = seeded(&config, "ws-alpha", &put("new", "Release checklist again")).await;
    let sensitive = json!({"sensitivity": "sensitive"});
    let sensitive = insert_decision(
        "alpha-sensitive",
        "a sensitive release checklist",
        sensitive,
    );
    daemon.commit(alpha, "sensitive", vec![sensitive]).await;
    let stored = daemon
        .row(alpha, "alpha-sensitive")
        .await
        .expect("the sensitive row is served");
    assert_eq!(stored["object"]["sensitivity"], "sensitive", "{stored}");
    let mut gateway = frozen(&daemon);
    let handle = bound(&mut gateway, "b-1", "ws-alpha").await;
    let request = find_request(&handle, "release checklist", 3);
    let before = find(&gateway, &request).await;
    assert_eq!(
        decoded(&before),
        found(
            vec![
                result("alpha-sensitive", 1),
                result(&new.object_id, 1),
                result(&old.object_id, 1),
            ],
            complete()
        )
    );

    let beta_rows = large_rows(&config, "ws-beta", "release checklist ", LARGE_ROWS).await;
    assert!(
        daemon.page(beta, None).await.1,
        "the other workspace's rows pass one page"
    );
    let with_foreign = find(&gateway, &request).await;
    assert_eq!(
        with_foreign,
        before,
        "{}",
        String::from_utf8_lossy(&with_foreign)
    );

    let secret = json!({"sensitivity": "secret"});
    let secret = insert_decision(
        "alpha-secret",
        "release checklist release checklist",
        secret,
    );
    daemon.commit(alpha, "secret", vec![secret]).await;
    let rejected = insert_decision("alpha-rejected", "release checklist, rejected", json!({}));
    daemon.commit(alpha, "rejected", vec![rejected]).await;
    let over_range = json!({"source_revision": MAX_REVISION + 2});
    let over_range = insert_decision(
        "alpha-over-range",
        "release checklist, out of range",
        over_range,
    );
    daemon.commit(alpha, "over-range", vec![over_range]).await;
    let reject =
        json!({"op": "disposition", "object_id": "alpha-rejected", "event": "explicit_reject"});
    let disposed = daemon.commit(alpha, "reject", vec![reject]).await;
    assert_eq!(
        disposed["dispositions"][0]["disposition"], "rejected",
        "{disposed}"
    );
    let served = daemon
        .row(alpha, "alpha-over-range")
        .await
        .expect("the row over the range is served");
    assert_eq!(served["object"]["source_revision"], MAX_REVISION + 2);

    let after = find(&gateway, &request).await;
    assert_eq!(after, before, "{}", String::from_utf8_lossy(&after));
    gateway.close().await;

    let newest_first: Vec<Value> = beta_rows
        .iter()
        .rev()
        .map(|row| result(&row.object_id, row.revision))
        .collect();
    let mut beta_gateway = frozen(&daemon).with_scan_bound(1);
    let handle = bound(&mut beta_gateway, "b-2", "ws-beta").await;
    let beta_request = find_request(&handle, "release checklist", 32);
    let answer = decoded(&find(&beta_gateway, &beta_request).await);
    assert_eq!(
        answer,
        found(newest_first[..1].to_vec(), partial("scan_bound"))
    );
    beta_gateway.close().await;

    let mut beta_gateway = frozen(&daemon);
    let handle = bound(&mut beta_gateway, "b-3", "ws-beta").await;
    let heads: Vec<&str> = beta_rows.iter().map(|row| row.object_id.as_str()).collect();
    assert!(
        daemon.page(beta, Some(&heads)).await.1,
        "the heads pass one answer"
    );
    let tip = daemon.tip().await;
    let answer = decoded(
        &find(
            &beta_gateway,
            &find_request(&handle, "release checklist", 32),
        )
        .await,
    );
    assert_eq!(daemon.tip().await, tip, "Find writes nothing");
    assert_eq!(answer, found(newest_first, complete()));
    beta_gateway.close().await;
}

#[tokio::test]
async fn rows_of_another_workspace_do_not_move_the_scan_bound() {
    let mut answers = Vec::new();
    for interleaved in [false, true] {
        let daemon = Daemon::start().await;
        let config = daemon.config();
        let mut memories = Vec::new();
        for index in 0..3 {
            let name = format!("alpha-{index}");
            memories.push(seeded(&config, "ws-alpha", &put(&name, "alpha beta")).await);
            if interleaved {
                let name = format!("beta-{index}");
                seeded(&config, "ws-beta", &put(&name, "alpha beta")).await;
            }
        }
        let mut gateway = frozen(&daemon).with_scan_bound(2);
        let handle = bound(&mut gateway, "b-1", "ws-alpha").await;
        let answer = find(&gateway, &find_request(&handle, "alpha beta", 8)).await;
        let newest = vec![
            result(&memories[2].object_id, 1),
            result(&memories[1].object_id, 1),
        ];
        assert_eq!(decoded(&answer), found(newest, partial("scan_bound")));
        gateway.close().await;
        answers.push(answer);
    }
    assert_eq!(answers[0], answers[1]);
}

/// The writes a test makes between the first page of a scan and the second.
struct Writes {
    /// The memory read on the first page and the one the second reads, both corrected.
    corrected: [Written; 2],
    /// A memory read on the first page and retired.
    retired: Written,
}

/// `Between` applies the test's writes once, between the first and second scan pages. It records the limit for
/// each `Rows::Tip` and `Rows::Next` read and retains the `Written` value for `newer`.
struct Between<'a> {
    wire: Wire,
    daemon: &'a Daemon,
    writes: Mutex<Option<Writes>>,
    limits: Arc<Mutex<Vec<Duration>>>,
    newer: Arc<Mutex<Option<Written>>>,
}

impl Between<'_> {
    async fn write(&self, writes: Writes) {
        let config = self.daemon.config();
        let newer = put("newer", "alpha beta, written during the scan");
        let newer = seeded(&config, "ws-alpha", &newer).await;
        *self.newer.lock().unwrap() = Some(newer);
        for predecessor in &writes.corrected {
            let correct = SeedStatement::Correct {
                predecessor,
                memory: SeedMemory::tool("DECISION", "alpha beta, corrected during the scan"),
                writer: "agent:test",
            };
            seeded(&config, "ws-alpha", &correct).await;
        }
        let retire = SeedStatement::Retire {
            memory: &writes.retired,
            writer: "agent:test",
        };
        seeded(&config, "ws-alpha", &retire).await;
        let reject =
            json!({"op": "disposition", "object_id": "alpha-doomed", "event": "explicit_reject"});
        self.daemon
            .commit(Path::new(ALPHA_ROOT), "reject-doomed", vec![reject])
            .await;
    }
}

impl Seam for Between<'_> {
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
        match rows {
            Rows::Tip => self.limits.lock().unwrap().push(limit),
            Rows::Next(_) => {
                self.limits.lock().unwrap().push(limit);
                let writes = self.writes.lock().unwrap().take();
                if let Some(writes) = writes {
                    self.write(writes).await;
                }
            }
            Rows::Objects { .. } => {}
        }
        self.wire.read(route, rows, limit).await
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

/// FD1: the pages of a scan read the first page's snapshot. A memory written between two pages is not returned,
/// though it would rank first; a memory corrected during the scan, read before or after its correction, is left
/// out, as is one rejected or retired before the answer, and the report is `partial` with `read_interrupted`, with
/// no memory from below the cut in its place. A Find after the writes finds the corrections under their first ids
/// at their present revision with `complete`. PC5: each call takes what is left of the budget as its time limit.
#[tokio::test]
async fn a_scan_reads_one_snapshot_while_the_store_moves() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let alpha = Path::new(ALPHA_ROOT);
    let bottom = seeded(
        &config,
        "ws-alpha",
        &put("bottom", "alpha beta, below the cut"),
    )
    .await;
    let oldest = seeded(
        &config,
        "ws-alpha",
        &put("oldest", "alpha beta, the oldest"),
    )
    .await;
    large_rows(&config, "ws-alpha", "", LARGE_ROWS).await;
    let newest = seeded(
        &config,
        "ws-alpha",
        &put("newest", "alpha beta, the newest"),
    )
    .await;
    let retired = seeded(
        &config,
        "ws-alpha",
        &put("retired", "alpha beta, to retire"),
    )
    .await;
    let doomed = insert_decision("alpha-doomed", "alpha beta, to reject", json!({}));
    daemon.commit(alpha, "doomed", vec![doomed]).await;
    assert!(daemon.page(alpha, None).await.1);
    let limits = Arc::new(Mutex::new(Vec::new()));
    let newer = Arc::new(Mutex::new(None));
    let seam = Between {
        wire: Wire::at(&daemon.fixture.connection_file()),
        daemon: &daemon,
        writes: Mutex::new(Some(Writes {
            corrected: [newest.clone(), oldest.clone()],
            retired,
        })),
        limits: Arc::clone(&limits),
        newer: Arc::clone(&newer),
    };
    let mut gateway = Gateway::with_daemon(config, seam).with_clock(start);
    let handle = bound(&mut gateway, "b-1", "ws-alpha").await;
    let request = find_request(&handle, "alpha beta", 4);
    let answer = find(&gateway, &request).await;
    assert_eq!(decoded(&answer), found(vec![], partial("read_interrupted")));
    let budget = Duration::from_millis(BUDGET_MS.into());
    assert_eq!(*limits.lock().unwrap(), [budget, budget]);

    // Find returns revision 2 of each corrected chain under its original `object_id`.
    let newer = newer.lock().unwrap().clone().expect("the writes ran");
    let settled = find(&gateway, &request).await;
    assert_eq!(
        decoded(&settled),
        found(
            vec![
                result(&oldest.object_id, 2),
                result(&newest.object_id, 2),
                result(&newer.object_id, 1),
                result(&bottom.object_id, 1),
            ],
            complete()
        )
    );

    // Find uses the remaining 1 ms as the page request limit.
    let late = Received {
        at: start() - Duration::from_millis(4_999),
        ..Received::now()
    };
    let answer: FindAnswer = gateway.find(&request, late).await;
    assert_eq!(
        serde_json::to_value(&answer).unwrap(),
        found(vec![], unavailable())
    );
    assert_eq!(limits.lock().unwrap()[4..], [Duration::from_millis(1)]);

    let wire = Wire::at(&daemon.fixture.connection_file());
    let route = wire.open(alpha, "limits").await.expect("route opens");
    let ids = [newer.object_id.as_str()];
    assert!(wire.chain(&route, &ids, budget).await.is_ok());
    assert_eq!(
        wire.chain(&route, &ids, Duration::ZERO).await,
        Err(CallFailed::Answered)
    );
}

/// A rejected approach whose `Expires at` line names `expires_ms`.
fn rejected_approach(expires_ms: u64) -> String {
    let required = "Trigger: deploy on friday\nRejected strategy: force push\nRejection reason: loses history\n";
    format!("{required}Expires at: {expires_ms}\n")
}

/// FD4, FD3, PC4: at limit 1 an expired rejected approach that would rank first is absent and an unexpired one
/// beside it is present, by the instant the Find was received; a query that matches nothing is zero results
/// with `complete`; and once the daemon is lost, Find answers `unavailable`.
#[tokio::test]
async fn expiry_runs_before_the_cut_and_a_lost_daemon_is_unavailable() {
    let mut daemon = Daemon::start().await;
    let config = daemon.config();
    let (lasting_text, expiring_text) = (rejected_approach(2_000), rejected_approach(1_000));
    let lasting = SeedStatement::Put {
        name: "lasting",
        memory: SeedMemory::tool(REJECTED_APPROACH, &lasting_text),
        writer: "agent:test",
    };
    let lasting = seeded(&config, "ws-alpha", &lasting).await;
    let expiring = SeedStatement::Put {
        name: "expiring",
        memory: SeedMemory::tool(REJECTED_APPROACH, &expiring_text),
        writer: "agent:test",
    };
    let expiring = seeded(&config, "ws-alpha", &expiring).await;
    let mut gateway = frozen(&daemon);
    let handle = bound(&mut gateway, "b-1", "ws-alpha").await;
    let request = find_request(&handle, "deploy force push", 1);
    let at = |unix_ms| Received {
        at: start(),
        unix_ms,
    };
    for (unix_ms, kept) in [(999, &expiring), (1_000, &lasting), (1_999, &lasting)] {
        let answer: FindAnswer = gateway.find(&request, at(unix_ms)).await;
        assert_eq!(
            serde_json::to_value(&answer).unwrap(),
            found(vec![result(&kept.object_id, 1)], complete()),
            "received at {unix_ms}"
        );
    }
    let answer = gateway.find(&request, at(2_000)).await;
    assert_eq!(
        serde_json::to_value(&answer).unwrap(),
        found(vec![], complete())
    );
    let nothing = gateway
        .find(&find_request(&handle, "nothing matches", 5), at(999))
        .await;
    assert_eq!(
        serde_json::to_value(&nothing).unwrap(),
        found(vec![], complete())
    );

    daemon.fixture.kill();
    let lost = find(&gateway, &request).await;
    assert_eq!(decoded(&lost), found(vec![], unavailable()));
    gateway.close().await;
}

/// What [`Shaped`] does to the fixture daemon's answers, the one state a test needs that a plugin's writes cannot
/// make: the daemon serves every row whole, and a plugin's memory is served with the labeled mark at every state.
#[derive(Clone, Copy)]
enum Shape {
    /// Let the whole budget pass while the read of the heads, the Find's last call, is answered.
    BudgetEndsAtTheHeads,
    /// Take the `decision` member out of the first page's decision rows.
    RowWithoutDecision,
    /// Serve the heads with no labeled mark, as the tip would after the record was verified.
    HeadsUnlabeled,
}

/// The fixture daemon's seam with one [`Shape`] laid on its answers, and the clock of the gateway it serves.
struct Shaped {
    wire: Wire,
    shape: Shape,
    elapsed_ms: Arc<AtomicU64>,
}

impl Shaped {
    fn reshaped(&self, body: Vec<u8>, edit: impl Fn(&mut Value)) -> Vec<u8> {
        let mut page: Value = serde_json::from_slice(&body).unwrap();
        for row in page["rows"].as_array_mut().unwrap() {
            edit(row);
        }
        serde_json::to_vec(&page).unwrap()
    }
}

impl Seam for Shaped {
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
        let heads = matches!(rows, Rows::Objects { .. });
        let first = matches!(rows, Rows::Tip);
        let body = self.wire.read(route, rows, limit).await?;
        Ok(match self.shape {
            Shape::BudgetEndsAtTheHeads if heads => {
                self.elapsed_ms
                    .fetch_add(u64::from(BUDGET_MS), Ordering::SeqCst);
                body
            }
            Shape::RowWithoutDecision if first => self.reshaped(body, |row| {
                if row["object"]["object_kind"] == "decision" {
                    row.as_object_mut().unwrap().remove("decision");
                }
            }),
            Shape::HeadsUnlabeled if heads => {
                self.reshaped(body, |row| row["labeled"] = json!(false))
            }
            _ => body,
        })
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

/// The answer of one Find for `alpha` at limit 1 over a store of one seeded memory, through a seam of `shape`, or
/// of the plain wire where `shape` is `None`.
async fn shaped_find(daemon: &Daemon, shape: Option<Shape>) -> Value {
    let elapsed_ms = Arc::new(AtomicU64::new(0));
    let clock = Arc::clone(&elapsed_ms);
    let seam = Shaped {
        wire: Wire::at(&daemon.fixture.connection_file()),
        shape: shape.unwrap_or(Shape::HeadsUnlabeled),
        elapsed_ms,
    };
    let now = move || start() + Duration::from_millis(clock.load(Ordering::SeqCst));
    let answer = if shape.is_some() {
        let mut gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(now);
        let handle = bound(&mut gateway, "b-1", "ws-alpha").await;
        find(&gateway, &find_request(&handle, "alpha", 1)).await
    } else {
        let mut gateway = frozen(daemon);
        let handle = bound(&mut gateway, "b-1", "ws-alpha").await;
        find(&gateway, &find_request(&handle, "alpha", 1)).await
    };
    decoded(&answer)
}

/// PC5, FD3, and the label as of the answer, each against the fixture daemon's rows with one state laid on them: a
/// budget that ends while the Find's last call is answered gives no result and `partial` with `deadline`; a first
/// page whose decision row comes without its decision fails, so the source answers `unavailable`; a head the tip
/// serves with no labeled mark gives a result with no label. The plain wire answers the seeded memory, labeled
/// `inferred`, with `complete`.
#[tokio::test]
async fn the_answer_follows_the_budget_the_page_and_the_tip() {
    let daemon = Daemon::start().await;
    let memory = seeded(
        &daemon.config(),
        "ws-alpha",
        &put("alpha", "alpha, the one memory"),
    )
    .await;
    let plain = shaped_find(&daemon, None).await;
    assert_eq!(plain, found(vec![result(&memory.object_id, 1)], complete()));

    let late = shaped_find(&daemon, Some(Shape::BudgetEndsAtTheHeads)).await;
    assert_eq!(late, found(vec![], partial("deadline")));

    let broken = shaped_find(&daemon, Some(Shape::RowWithoutDecision)).await;
    assert_eq!(broken, found(vec![], unavailable()));

    let unlabeled = shaped_find(&daemon, Some(Shape::HeadsUnlabeled)).await;
    let mut bare = result(&memory.object_id, 1);
    bare.as_object_mut().unwrap().remove("label");
    assert_eq!(unlabeled, found(vec![bare], complete()));
}
