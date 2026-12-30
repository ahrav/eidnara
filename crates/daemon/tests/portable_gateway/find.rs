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
use std::sync::{Arc, Mutex};
use std::time::Duration;

use portable_contract::{FindAnswer, FindRequest, MAX_REVISION, REJECTED_APPROACH};
use portable_gateway::{
    CallFailed, Daemon as Seam, Gateway, Matching, Received, Route, Rows, SeedMemory,
    SeedStatement, Unreachable, Wire, Written, seed,
};
use serde_json::{Value, json};

use super::host_records::{self, find_both, hosted, of_both};
use super::label::{read, read_request};
use super::matching::memories;
use super::{
    ALPHA_ROOT, BETA_ROOT, Daemon, bind_request, decoded, find, handle_of, insert_decision, start,
    whole_pages,
};

/// The bytes of a large row's summary: 18 of them pass a page's 8 MiB, and each fits a commit.
const LARGE_TEXT_BYTES: usize = 480 * 1024;

/// Rows of one large text field in a store of more than one page.
const LARGE_ROWS: usize = 19;

const BUDGET_MS: u32 = 5_000;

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

/// Seeds `statement` in the unmapped workspace `workspace`. A seed sent right after another's end can find the daemon
/// still ending that connection; the route's open behind `seed` sends its connect again within its window, so one call
/// stands for the seed.
async fn seeded(daemon: &Daemon, workspace: &str, statement: &SeedStatement<'_>) -> Written {
    let request = bind_request("s", &[1], workspace, "p-1");
    seed(&daemon.config(), &request, statement)
        .await
        .expect("seeded")
}

/// Each large row gets its own commit to keep the payload within the commit limit.
async fn large_rows(daemon: &Daemon, workspace: &str, prefix: &str, count: usize) -> Vec<Written> {
    let mut written = Vec::with_capacity(count);
    for index in 0..count {
        let name = format!("{workspace}-large-{index}");
        let text = format!("{prefix}{}", large_text(index));
        written.push(seeded(daemon, workspace, &put(&name, &text)).await);
    }
    written
}

impl Daemon {
    async fn truncated(&self, root: &Path, object_ids: Option<&[&str]>) -> bool {
        self.read(root, object_ids).await["truncated"] == true
    }
}

pub(super) fn find_request(handle: &str, query: &str, limit: u32) -> FindRequest {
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
    let alpha = Path::new(ALPHA_ROOT);
    let beta = Path::new(BETA_ROOT);
    let old = seeded(
        &daemon,
        "ws-alpha",
        &put("old", "the release checklist, first draft"),
    )
    .await;
    let new = seeded(&daemon, "ws-alpha", &put("new", "Release checklist again")).await;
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

    let beta_rows = large_rows(&daemon, "ws-beta", "release checklist ", LARGE_ROWS).await;
    assert!(
        daemon.truncated(beta, None).await,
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
        daemon.truncated(beta, Some(&heads)).await,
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
        let mut memories = Vec::new();
        for index in 0..3 {
            let name = format!("alpha-{index}");
            memories.push(seeded(&daemon, "ws-alpha", &put(&name, "alpha beta")).await);
            if interleaved {
                let name = format!("beta-{index}");
                seeded(&daemon, "ws-beta", &put(&name, "alpha beta")).await;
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
/// each `Rows::Tip` and `Rows::Next` read and retains the `Written` value for `newer`. With `ranked` unset it asks
/// for whole pages ([`whole_pages`]), which bring the store of large rows a second page;
/// with it set, it holds the first page of the Find that the writes run in to four rows, of the nine it counts.
struct Between<'a> {
    wire: Wire,
    daemon: &'a Daemon,
    ranked: bool,
    writes: Mutex<Option<Writes>>,
    limits: Arc<Mutex<Vec<Duration>>>,
    newer: Arc<Mutex<Option<Written>>>,
}

impl Between<'_> {
    async fn write(&self, writes: Writes) {
        let newer = put("newer", "alpha beta, written during the scan");
        let newer = seeded(self.daemon, "ws-alpha", &newer).await;
        *self.newer.lock().unwrap() = Some(newer);
        for predecessor in &writes.corrected {
            let correct = SeedStatement::Correct {
                predecessor,
                memory: SeedMemory::tool("DECISION", "alpha beta, corrected during the scan"),
                writer: "agent:test",
            };
            seeded(self.daemon, "ws-alpha", &correct).await;
        }
        let retire = SeedStatement::Retire {
            memory: &writes.retired,
            writer: "agent:test",
        };
        seeded(self.daemon, "ws-alpha", &retire).await;
        let reject =
            json!({"op": "disposition", "object_id": "alpha-doomed", "event": "explicit_reject"});
        self.daemon
            .commit(Path::new(ALPHA_ROOT), "reject-doomed", vec![reject])
            .await;
    }
}

impl Seam for Between<'_> {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        self.wire.open(root, session, principal).await
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        match rows {
            Rows::Tip(_) => self.limits.lock().unwrap().push(limit),
            Rows::Next(..) => {
                self.limits.lock().unwrap().push(limit);
                let writes = self.writes.lock().unwrap().take();
                if let Some(writes) = writes {
                    self.write(writes).await;
                }
            }
            Rows::Objects { .. } => {}
        }
        let first = matches!(rows, Rows::Tip(_)) && self.writes.lock().unwrap().is_some();
        let rows = if self.ranked { rows } else { whole_pages(rows) };
        let answer = self.wire.read(route, rows, limit).await;
        if first && self.ranked {
            let page: Value = serde_json::from_slice(answer.as_ref().unwrap()).unwrap();
            assert_eq!(page["rows"].as_array().unwrap().len(), 4);
            assert_eq!(page["ranked_at_most"], 9);
        }
        answer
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

/// Runs a Find of limit 4 over the memories `bottom` and `oldest` and three newer ones of both terms, with the writes of
/// [`Between`] ahead of its second page, which `oldest` stands on, and then the Find behind the writes; both answers
/// are the ones [`a_scan_reads_one_snapshot_while_the_store_moves`] states. Answers the gateway, the request, the time
/// limits of the page reads and the memory written during the scan.
async fn moves_between_two_pages<'a>(
    daemon: &'a Daemon,
    ranked: bool,
    [bottom, oldest]: [&Written; 2],
) -> (
    Gateway<Between<'a>>,
    FindRequest,
    Arc<Mutex<Vec<Duration>>>,
    Written,
) {
    let newest = seeded(daemon, "ws-alpha", &put("newest", "alpha beta, the newest")).await;
    let retired = seeded(daemon, "ws-alpha", &put("retired", "alpha beta, to retire")).await;
    let doomed = insert_decision("alpha-doomed", "alpha beta, to reject", json!({}));
    daemon
        .commit(Path::new(ALPHA_ROOT), "doomed", vec![doomed])
        .await;
    let limits = Arc::new(Mutex::new(Vec::new()));
    let newer = Arc::new(Mutex::new(None));
    let seam = Between {
        wire: Wire::at(&daemon.fixture.connection_file()),
        daemon,
        ranked,
        writes: Mutex::new(Some(Writes {
            corrected: [newest.clone(), oldest.clone()],
            retired,
        })),
        limits: Arc::clone(&limits),
        newer: Arc::clone(&newer),
    };
    let mut gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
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
    (gateway, request, limits, newer)
}

/// FD1: the pages of a scan read the first page's snapshot. A memory written between two pages is not returned,
/// though it would rank first; a memory corrected during the scan, read before or after its correction, is left
/// out, as is one rejected or retired before the answer, and the report is `partial` with `read_interrupted`, with
/// no memory from below the cut in its place. A Find after the writes finds the corrections under their first ids
/// at their present revision with `complete`. PC5: each call takes what is left of the budget as its time limit.
#[tokio::test]
async fn a_scan_reads_one_snapshot_while_the_store_moves() {
    let daemon = Daemon::start().await;
    let alpha = Path::new(ALPHA_ROOT);
    let bottom = seeded(
        &daemon,
        "ws-alpha",
        &put("bottom", "alpha beta, below the cut"),
    )
    .await;
    let oldest = seeded(
        &daemon,
        "ws-alpha",
        &put("oldest", "alpha beta, the oldest"),
    )
    .await;
    large_rows(&daemon, "ws-alpha", "alpha ", LARGE_ROWS).await;
    assert!(daemon.truncated(alpha, None).await);
    let (gateway, request, limits, newer) =
        moves_between_two_pages(&daemon, false, [&bottom, &oldest]).await;

    // Find uses the remaining 1 ms as the page request limit, and as that of the same page asked again whole: the
    // gateway's clock stands still, so the budget outlasts the call that failed.
    let late = Received {
        at: start() - Duration::from_millis(4_999),
        ..Received::now()
    };
    let answer: FindAnswer = gateway.find(&request, late).await;
    assert_eq!(
        serde_json::to_value(&answer).unwrap(),
        found(vec![], unavailable())
    );
    assert_eq!(limits.lock().unwrap()[4..], [Duration::from_millis(1); 2]);

    let wire = Wire::at(&daemon.fixture.connection_file());
    let route = wire.open(alpha, "limits", None).await.expect("route opens");
    let ids = [newer.object_id.as_str()];
    let budget = Duration::from_millis(BUDGET_MS.into());
    assert!(wire.chain(&route, &ids, budget).await.is_ok());
    assert_eq!(
        wire.chain(&route, &ids, Duration::ZERO).await,
        Err(CallFailed::Answered)
    );
}

/// FD1, G3: the test above for a scan of ranked pages, with the rows a ranked page left out. The store holds 8,192
/// memories of no term between its two oldest memories and the newer ones, so the first page's walk ends ahead of the
/// two. That page counts nine memories, six of them of one term, and holds its best four; with `oldest` from the second
/// page the scan keeps four memories of both terms, and `bottom` stands below the cut.
#[tokio::test]
async fn a_scan_of_ranked_pages_reads_one_snapshot_while_the_store_moves() {
    let daemon = Daemon::start().await;
    let bottom = put("bottom", "alpha beta, below the cut");
    let bottom = seeded(&daemon, "ws-alpha", &bottom).await;
    let oldest = put("oldest", "alpha beta, the oldest");
    let oldest = seeded(&daemon, "ws-alpha", &oldest).await;
    memories(&daemon, 0..32 * 256, 256, |_| {
        "gamma delta, of no term".to_owned()
    })
    .await;
    memories(&daemon, 8_192..8_198, 6, |_| "alpha alone".to_owned()).await;
    let (_, _, limits, _) = moves_between_two_pages(&daemon, true, [&bottom, &oldest]).await;
    // Two pages of the first Find and two of the one behind the writes: no page was asked for twice.
    assert_eq!(limits.lock().unwrap().len(), 4);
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
    let (lasting_text, expiring_text) = (rejected_approach(2_000), rejected_approach(1_000));
    let lasting = SeedStatement::Put {
        name: "lasting",
        memory: SeedMemory::tool(REJECTED_APPROACH, &lasting_text),
        writer: "agent:test",
    };
    let lasting = seeded(&daemon, "ws-alpha", &lasting).await;
    let expiring = SeedStatement::Put {
        name: "expiring",
        memory: SeedMemory::tool(REJECTED_APPROACH, &expiring_text),
        writer: "agent:test",
    };
    let expiring = seeded(&daemon, "ws-alpha", &expiring).await;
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

enum Shape {
    /// Leave the daemon's answers as they are.
    Plain,
    /// Let the whole budget pass while the read of the heads, the Find's last call, is answered.
    BudgetEndsAtTheHeads,
    /// Take the `decision` member out of the first page's decision rows.
    RowWithoutDecision,
}

/// The fixture daemon's seam with one [`Shape`] laid on its answers, and the clock of the gateway it serves.
struct Shaped {
    wire: Wire,
    shape: Shape,
    elapsed_ms: Arc<AtomicU64>,
}

impl Seam for Shaped {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        self.wire.open(root, session, principal).await
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let heads = matches!(rows, Rows::Objects { .. });
        let first = matches!(rows, Rows::Tip(_));
        let body = self.wire.read(route, rows, limit).await?;
        Ok(match self.shape {
            Shape::BudgetEndsAtTheHeads if heads => {
                self.elapsed_ms
                    .fetch_add(u64::from(BUDGET_MS), Ordering::SeqCst);
                body
            }
            Shape::RowWithoutDecision if first => {
                let mut page: Value = serde_json::from_slice(&body).unwrap();
                for row in page["rows"].as_array_mut().unwrap() {
                    if row["object"]["object_kind"] == "decision" {
                        row.as_object_mut().unwrap().remove("decision");
                    }
                }
                serde_json::to_vec(&page).unwrap()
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

/// The answer of one Find for `alpha` at limit 1 over a store of one seeded memory, through a seam of `shape`.
async fn shaped_find(daemon: &Daemon, shape: Shape) -> Value {
    let elapsed_ms = Arc::new(AtomicU64::new(0));
    let clock = Arc::clone(&elapsed_ms);
    let seam = Shaped {
        wire: Wire::at(&daemon.fixture.connection_file()),
        shape,
        elapsed_ms,
    };
    let now = move || start() + Duration::from_millis(clock.load(Ordering::SeqCst));
    let mut gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(now);
    let handle = bound(&mut gateway, "b-1", "ws-alpha").await;
    decoded(&find(&gateway, &find_request(&handle, "alpha", 1)).await)
}

#[tokio::test]
async fn the_answer_follows_the_budget_the_page_and_the_lookup() {
    let daemon = Daemon::start().await;
    let memory = seeded(&daemon, "ws-alpha", &put("alpha", "alpha, the one memory")).await;
    let plain = shaped_find(&daemon, Shape::Plain).await;
    assert_eq!(plain, found(vec![result(&memory.object_id, 1)], complete()));

    let late = shaped_find(&daemon, Shape::BudgetEndsAtTheHeads).await;
    assert_eq!(late, found(vec![], partial("deadline")));

    let broken = shaped_find(&daemon, Shape::RowWithoutDecision).await;
    assert_eq!(broken, found(vec![], unavailable()));
}

/// What a test does once, ahead of one call of a Find.
#[derive(Debug)]
enum Act {
    /// Write a memory that holds every term of the query, so it would rank first.
    Put,
    /// Reject the memory of this object id.
    Reject(&'static str),
    /// Give the call no time, so the internal client fails it while the connection stands.
    Starve,
    /// End the daemon.
    Kill,
}

/// The call of a Find that an [`Act`] runs ahead of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Moment {
    SecondPage,
    Lookup,
    /// A read of the heads behind the first, which a truncated answer of the heads brings.
    SecondHeads,
}

/// The fixture daemon's seam with the act a test staged done once, ahead of the first call its moment names. It asks
/// for whole pages ([`whole_pages`]), which bring the store of large rows the second page its moments name.
struct Staged {
    wire: Wire,
    daemon: Arc<tokio::sync::Mutex<Daemon>>,
    next: Arc<Mutex<Option<(Moment, Act)>>>,
    put: Arc<Mutex<Vec<Written>>>,
}

impl Staged {
    /// Whether the act staged is to starve the second page. The ranked ask of that page leaves the act staged, and the
    /// ask for it whole takes it, so the page fails for both.
    fn starves(&self) -> bool {
        let next = self.next.lock().unwrap();
        matches!(*next, Some((Moment::SecondPage, Act::Starve)))
    }

    /// Does the act staged for `moment`, if one is; `true` where the act is to give the call no time.
    async fn reached(&self, moment: Moment) -> bool {
        let act = {
            let mut next = self.next.lock().unwrap();
            let due = next.as_ref().is_some_and(|(at, _)| *at == moment);
            due.then(|| next.take()).flatten()
        };
        match act {
            Some((_, Act::Put)) => {
                let name = format!("during-{}", self.put.lock().unwrap().len());
                let text = "alpha beta, written during a Find";
                let daemon = self.daemon.lock().await;
                let written = seeded(&daemon, "ws-alpha", &put(&name, text)).await;
                self.put.lock().unwrap().push(written);
            }
            Some((_, Act::Reject(object_id))) => {
                let daemon = self.daemon.lock().await;
                reject(&daemon, object_id).await;
            }
            Some((_, Act::Starve)) => return true,
            Some((_, Act::Kill)) => drop(self.daemon.lock().await.fixture.kill()),
            None => {}
        }
        false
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

impl Seam for Staged {
    type Route = Route;

    async fn open(
        &self,
        root: &Path,
        session: &str,
        principal: Option<&str>,
    ) -> Result<Route, Unreachable> {
        self.wire.open(root, session, principal).await
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let starved = match rows {
            Rows::Next(_, Some(Matching { best: Some(_), .. })) if self.starves() => true,
            Rows::Next(..) => self.reached(Moment::SecondPage).await,
            Rows::Objects { as_of: Some(_), .. } => self.reached(Moment::SecondHeads).await,
            _ => false,
        };
        let limit = if starved { Duration::ZERO } else { limit };
        self.wire.read(route, whole_pages(rows), limit).await
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let _ = self.reached(Moment::Lookup).await;
        self.wire.chain(route, ids, limit).await
    }
}

/// A gateway bound to `ws-alpha` through a [`Staged`] seam, the fixture daemon behind it, the place a test stages
/// its next act, and the memories the acts wrote.
struct Stage {
    gateway: Gateway<Staged>,
    handle: String,
    daemon: Arc<tokio::sync::Mutex<Daemon>>,
    next: Arc<Mutex<Option<(Moment, Act)>>>,
    put: Arc<Mutex<Vec<Written>>>,
}

impl Stage {
    async fn new(daemon: Daemon) -> Self {
        let wire = Wire::at(&daemon.fixture.connection_file());
        let config = daemon.config();
        let daemon = Arc::new(tokio::sync::Mutex::new(daemon));
        let next = Arc::new(Mutex::new(None));
        let put = Arc::new(Mutex::new(Vec::new()));
        let seam = Staged {
            wire,
            daemon: Arc::clone(&daemon),
            next: Arc::clone(&next),
            put: Arc::clone(&put),
        };
        let mut gateway = Gateway::with_daemon(config, seam).with_clock(start);
        let handle = bound(&mut gateway, "b-1", "ws-alpha").await;
        Self {
            gateway,
            handle,
            daemon,
            next,
            put,
        }
    }

    /// The answer of a Find for `alpha beta` at `limit`, with `act` done ahead of the call its moment names.
    async fn find(&self, limit: u32, act: Option<(Moment, Act)>) -> Vec<u8> {
        *self.next.lock().unwrap() = act;
        let request = find_request(&self.handle, "alpha beta", limit);
        let answer = find(&self.gateway, &request).await;
        let left = self.next.lock().unwrap().take();
        assert!(left.is_none(), "the Find reached no {left:?}");
        answer
    }
}

/// FD1, FD3, PC4: what is written while a Find runs does not reach its answer. A memory written between two pages,
/// which would rank first, is not returned, and the answer is `complete`, since the later page reads the first
/// page's state; a memory written between two reads of the heads leaves every result in its place, since the later
/// read is pinned to the first one's state. By the stop rule that the follow of #1344 gives the scan, a Find whose
/// first page settles its rows, `limit` rows that each hold every term with the page ended in an older commit,
/// sends no second page and is `complete`. A later page that the
/// internal client fails while the connection stands answers the first page's results with `read_interrupted`, and
/// a daemon that ends between two pages answers `unavailable`.
#[tokio::test]
async fn writes_during_a_find_stay_out_of_its_answer_and_a_killed_daemon_is_unavailable() {
    let daemon = Daemon::start().await;
    let alpha = Path::new(ALPHA_ROOT);
    let bottom = seeded(
        &daemon,
        "ws-alpha",
        &put("bottom", "alpha beta, the oldest"),
    )
    .await;
    let large = large_rows(&daemon, "ws-alpha", "alpha ", LARGE_ROWS).await;
    let newest = seeded(
        &daemon,
        "ws-alpha",
        &put("newest", "alpha beta, the newest"),
    )
    .await;
    assert!(daemon.truncated(alpha, None).await);
    let heads: Vec<&str> = large.iter().map(|row| row.object_id.as_str()).collect();
    assert!(
        daemon.truncated(alpha, Some(&heads)).await,
        "the heads pass one answer"
    );
    let stage = Stage::new(daemon).await;

    let between_pages = stage.find(2, Some((Moment::SecondPage, Act::Put))).await;
    let pinned = vec![result(&newest.object_id, 1), result(&bottom.object_id, 1)];
    assert_eq!(decoded(&between_pages), found(pinned.clone(), complete()));

    let newer = stage.put.lock().unwrap()[0].clone();
    let mut all = vec![result(&newer.object_id, 1)];
    all.extend(pinned);
    let newest_first = large.iter().rev();
    all.extend(newest_first.map(|row| result(&row.object_id, row.revision)));
    let between_heads = stage.find(32, Some((Moment::SecondHeads, Act::Put))).await;
    assert_eq!(decoded(&between_heads), found(all, complete()));

    let written: Vec<Value> = {
        let put = stage.put.lock().unwrap();
        let newest_first = put.iter().rev();
        newest_first.map(|row| result(&row.object_id, 1)).collect()
    };
    assert_eq!(written.len(), 2);
    // The two memories the acts wrote hold every term and stand in commits newer than the first page's last row.
    *stage.next.lock().unwrap() = Some((Moment::SecondPage, Act::Put));
    let request = find_request(&stage.handle, "alpha beta", 2);
    let settled = find(&stage.gateway, &request).await;
    assert_eq!(decoded(&settled), found(written.clone(), complete()));
    let unsent = stage.next.lock().unwrap().take();
    assert!(unsent.is_some(), "a settled scan sends no second page");

    // At limit 4 the first page holds three memories of every term, so the scan reads on.
    let mut first_page = written;
    first_page.push(result(&newest.object_id, 1));
    let newest_large = &large[LARGE_ROWS - 1];
    first_page.push(result(&newest_large.object_id, newest_large.revision));
    let failed = stage.find(4, Some((Moment::SecondPage, Act::Starve))).await;
    assert_eq!(
        decoded(&failed),
        found(first_page, partial("read_interrupted"))
    );

    let ended = stage.find(4, Some((Moment::SecondPage, Act::Kill))).await;
    assert_eq!(decoded(&ended), found(vec![], unavailable()));
}

/// FD1, I2, at limit 1: where the record that would rank first is absent, or hidden throughout the Find, the answer
/// is the next record with `complete`, the same bytes in both; where it is hidden after the cut and ahead of the
/// read of the heads, the answer holds no result and is `partial` with `read_interrupted`, and the next record
/// does not take its place.
#[tokio::test]
async fn at_limit_1_a_record_hidden_after_the_cut_leaves_no_result() {
    let daemon = Daemon::start().await;
    let alpha = Path::new(ALPHA_ROOT);
    let lesser = seeded(
        &daemon,
        "ws-alpha",
        &put("lesser", "alpha, the lesser match"),
    )
    .await;
    let stage = Stage::new(daemon).await;
    let absent = stage.find(1, None).await;
    let only_lesser = found(vec![result(&lesser.object_id, 1)], complete());
    assert_eq!(decoded(&absent), only_lesser);

    let better = insert_decision("alpha-better", "alpha beta, the better match", json!({}));
    let best = insert_decision("alpha-best", "alpha beta, the best match", json!({}));
    {
        let daemon = stage.daemon.lock().await;
        daemon.commit(alpha, "better", vec![better]).await;
        reject(&daemon, "alpha-better").await;
    }
    let hidden_throughout = stage.find(1, None).await;
    assert_eq!(hidden_throughout, absent);

    stage
        .daemon
        .lock()
        .await
        .commit(alpha, "best", vec![best])
        .await;
    let hide = Some((Moment::Lookup, Act::Reject("alpha-best")));
    let hidden_after_the_cut = stage.find(1, hide).await;
    assert_eq!(
        decoded(&hidden_after_the_cut),
        found(vec![], partial("read_interrupted"))
    );
    assert_eq!(stage.find(1, None).await, absent, "hidden throughout");
}

/// The contract's document says a build of release 1 ranks by the reference function: the count of the query's
/// distinct terms a row's text holds, then recency. Of five rows, the four newer hold `north` and `road`, two terms
/// of the query `north kiwi road`, and the oldest holds `kiwi` alone, one term that no other row holds. Worked by
/// hand from that rule: the four newer rows rank newest first ahead of the oldest, so the newest is the one result
/// at limit 1 and the oldest is last at limit 5. An order that weighs a term by how few rows hold it keeps both
/// ranking guarantees and puts the oldest row first. No word of the query is a stop word of the gateway.
#[tokio::test]
async fn two_terms_most_rows_hold_outrank_one_term_a_single_row_holds() {
    let daemon = Daemon::start().await;
    let texts = [
        "kiwi orchard",
        "north road plan",
        "north road list",
        "north road end",
        "north road hill",
    ];
    let written = rows(&daemon, &texts).await;
    let mut gateway = frozen(&daemon);
    let handle = bound(&mut gateway, "b-1", "ws-alpha").await;
    let newest_first = [4, 3, 2, 1, 0].map(|index| result(&written[index].object_id, 1));
    let all = find(&gateway, &find_request(&handle, "north kiwi road", 5)).await;
    assert_eq!(decoded(&all), found(newest_first.to_vec(), complete()));
    let first = find(&gateway, &find_request(&handle, "north kiwi road", 1)).await;
    assert_eq!(
        decoded(&first),
        found(newest_first[..1].to_vec(), complete())
    );
}

/// `tâche` with one character for the letter and its mark, and with the letter and a combining mark.
const COMPOSED: &str = "t\u{e2}che";
const DECOMPOSED: &str = "ta\u{302}che";

/// Seeds each of `texts` in `ws-alpha`, the first as the oldest.
async fn rows(daemon: &Daemon, texts: &[&str]) -> Vec<Written> {
    let mut written = Vec::with_capacity(texts.len());
    for (index, text) in texts.iter().enumerate() {
        written.push(seeded(daemon, "ws-alpha", &put(&format!("row-{index}"), text)).await);
    }
    written
}

/// One rule holds the word composed, and ten newer ones hold `ta`, the piece that a cut at the mark leaves ahead of it.
/// Under each version the word finds the one rule, however it is typed. A gateway that cuts the query at the mark, or
/// one that leaves it to the daemon to compose, answers the ten too.
#[tokio::test]
async fn a_word_typed_with_a_combining_mark_finds_the_row_that_holds_it_composed_and_no_other() {
    let daemon = Daemon::start().await;
    let french = format!("Chaque {COMPOSED} longue passe par la file.");
    let texts = [
        french.as_str(),
        "Start the server from the root.",
        "Keep each table under one owner.",
        "Tag a release on Tuesday.",
        "Stage every migration first.",
        "Take a backup ahead of a move.",
        "Detail each alert in the runbook.",
        "Obtain a review from the owner.",
        "Retain the logs for a month.",
        "Mount the metadata volume read only.",
        "State the reason in the commit.",
    ];
    let written = rows(&daemon, &texts).await;
    for version in [1, 2] {
        let mut only = result(&written[0].object_id, 1);
        if version == 2 {
            only["provenance"] = json!({"scope": "workspace"});
        }
        let only = found(vec![only], complete());
        let mut gateway = frozen(&daemon);
        let request = bind_request("b-1", &[version], "ws-alpha", "p-1");
        let handle = handle_of(&gateway.bind(&request).await);
        for query in [COMPOSED, DECOMPOSED] {
            let answer = find(&gateway, &find_request(&handle, query, 20)).await;
            assert_eq!(decoded(&answer), only, "version {version}, {query:?}");
        }
        gateway.close().await;
    }
}

/// No row and no candidate is composed: one that holds the word with a combining mark is no result of it, however the
/// query is typed, and Read answers the row as it was written. A build that composes a row where it is written, or both
/// in the daemon's page and in the gateway's count, or a field of a candidate, answers one more result.
#[tokio::test]
async fn a_row_and_a_candidate_that_hold_a_word_with_a_combining_mark_are_not_found_by_it() {
    let daemon = Daemon::start().await;
    let text = format!("Une {DECOMPOSED} par personne.");
    let written = seeded(&daemon, "ws-alpha", &put("decomposed", &text)).await;
    let mut gateway = frozen(&daemon);
    let bind = of_both(bind_request("b-1", &[1], "ws-alpha", "p-1"));
    let handle = handle_of(&gateway.bind(&bind).await);
    let (composed, decomposed) = (format!("la {COMPOSED}"), format!("la {DECOMPOSED}"));
    for query in [COMPOSED, DECOMPOSED] {
        let request = find_both(&handle, query, &composed, &decomposed);
        let results = decoded(&find(&gateway, &request).await);
        assert_eq!(
            results,
            host_records::answer(vec![hosted("strong")]),
            "{query:?}"
        );
    }
    let stored = read(&gateway, &read_request(&handle, &written.object_id, 1)).await;
    let content = decoded(&stored);
    assert_eq!(content["outcome"], "content", "{content}");
    assert_eq!(content["content"]["summary"], text, "{content}");
}

/// A word that Form C lengthens, or whose marks it only puts in another order, is searched as it is typed: each finds the
/// row that holds the same characters, and not one that holds a piece of it or the same word in another form. A word
/// beside it is composed for itself, so a query of both finds both rows and none that holds `ta` alone. A gateway that
/// takes the whole query in Form C misses the row of a letter that the form takes apart, or answers another one beside
/// it. The last query would take 5,460 bytes in Form C, which the daemon refuses, and is answered.
#[tokio::test]
async fn a_word_that_form_c_does_not_shorten_finds_the_row_that_holds_the_same_characters() {
    let daemon = Daemon::start().await;
    let (road, time) = ("\u{938}\u{95c}\u{915}", "\u{9b8}\u{9ae}\u{9df}");
    let (truly, peace) = (
        "\u{62d}\u{642}\u{651}\u{64b}\u{627}",
        "\u{fb2a}\u{5dc}\u{5d5}\u{5dd}",
    );
    let (pen, apart) = ("\u{958}\u{932}\u{92e}", "\u{938}\u{921}\u{93c}\u{915}");
    let texts = [
        COMPOSED,
        road,
        time,
        truly,
        peace,
        pen,
        apart,
        "\u{932}\u{92e}",
        "\u{5dc}\u{5d5}\u{5dd}",
        "Keep each table under one owner.",
    ];
    let written = rows(&daemon, &texts).await;
    let mut gateway = frozen(&daemon);
    let handle = bound(&mut gateway, "b-1", "ws-alpha").await;
    let mixed = format!("{DECOMPOSED} {road}");
    let long = "\u{fb2a}".repeat(1_365);
    for (query, answered) in [
        (road, &[1][..]),
        (time, &[2]),
        (truly, &[3]),
        (peace, &[4]),
        (pen, &[5]),
        (apart, &[6]),
        (&mixed, &[1, 0]),
        (&long, &[]),
    ] {
        let results = (answered.iter()).map(|index: &usize| result(&written[*index].object_id, 1));
        let answer = find(&gateway, &find_request(&handle, query, 10)).await;
        assert_eq!(
            decoded(&answer),
            found(results.collect(), complete()),
            "{query:?}"
        );
    }
}

/// The parts of a Korean syllable are letters that Form C joins to one, so the word typed in them is shortened, and each
/// way of typing asks for the syllables. Under
/// each version it finds the row and the candidate that hold the syllables, and neither the row nor the candidate that
/// hold the parts, which Read answers as they were written.
#[tokio::test]
async fn a_row_and_a_candidate_in_the_parts_of_korean_syllables_are_not_found_by_that_word() {
    let daemon = Daemon::start().await;
    let parts = "\u{1112}\u{1161}\u{11ab}\u{1100}\u{1173}\u{11af}";
    let syllables = "\u{d55c}\u{ae00}";
    let written = rows(&daemon, &[parts, syllables]).await;
    for version in [1, 2] {
        let mut gateway = frozen(&daemon);
        let bind = of_both(bind_request("b-1", &[version], "ws-alpha", "p-1"));
        let handle = handle_of(&gateway.bind(&bind).await);
        for query in [parts, syllables] {
            let request = FindRequest {
                limit: 10,
                ..find_both(&handle, query, syllables, parts)
            };
            let answer = decoded(&find(&gateway, &request).await);
            let results = answer["results"].as_array().unwrap();
            let keys: Vec<&str> = results.iter().map(|r| r["key"].as_str().unwrap()).collect();
            assert_eq!(
                keys,
                [written[1].object_id.as_str(), "strong"],
                "version {version}, {query:?}: {answer}"
            );
            assert_eq!(
                answer["sources"],
                host_records::answer(vec![])["sources"],
                "version {version}, {query:?}"
            );
        }
        let stored = read(&gateway, &read_request(&handle, &written[0].object_id, 1)).await;
        assert_eq!(decoded(&stored)["content"]["summary"], parts);
        gateway.close().await;
    }
}

/// A mark shortens each of the two words, and Form C then replaces the other letter of the first, U+F900, and puts two
/// marks of the second in another order. So each misses the row that holds it but for that mark in the characters it is
/// typed in. Typed as the row holds it, each finds the row, since the form shortens nothing there.
#[tokio::test]
async fn a_word_that_form_c_shortens_misses_a_text_in_other_characters_than_its_form() {
    let daemon = Daemon::start().await;
    let (replaced, reordered) = ("\u{f900}\u{e9}", "\u{623}\u{64a}\u{651}\u{64b}\u{627}");
    let written = rows(&daemon, &[replaced, reordered]).await;
    let mut gateway = frozen(&daemon);
    let handle = bound(&mut gateway, "b-1", "ws-alpha").await;
    for (query, answered) in [
        (replaced, Some(0)),
        ("\u{f900}e\u{301}", None),
        (reordered, Some(1)),
        ("\u{627}\u{654}\u{64a}\u{651}\u{64b}\u{627}", None),
    ] {
        let results = answered.map(|index: usize| result(&written[index].object_id, 1));
        let answer = find(&gateway, &find_request(&handle, query, 10)).await;
        assert_eq!(
            decoded(&answer),
            found(results.into_iter().collect(), complete()),
            "{query:?}"
        );
    }
}

/// Form C makes one letter of a Korean syllable typed in its parts, which is too short to be a term, so the word is
/// taken as it is sent. It finds the row that holds the same characters, alone and behind a stop word. A gateway that
/// takes the form reads no page for the first query and answers the row of the stop word for the second.
#[tokio::test]
async fn one_korean_syllable_typed_in_its_parts_keeps_its_term() {
    let daemon = Daemon::start().await;
    let syllable = "\u{1112}\u{1161}\u{11ab}";
    let written = rows(&daemon, &[syllable, "the lamp"]).await;
    let mut gateway = frozen(&daemon);
    let handle = bound(&mut gateway, "b-1", "ws-alpha").await;
    let only = found(vec![result(&written[0].object_id, 1)], complete());
    for query in [syllable, &format!("the {syllable}")] {
        let answer = find(&gateway, &find_request(&handle, query, 10)).await;
        assert_eq!(decoded(&answer), only, "{query:?}");
    }
}
