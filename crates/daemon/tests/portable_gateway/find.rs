//! Find against the fixture daemon: what the binding sees and nothing else (IS1), one snapshot while the store
//! moves (FD1), expiry before the cut (FD4), the scan bound over real pages, and a lost daemon (PC4). The rows
//! are the daemon's own, so these cases also decode the read route's rows as the daemon serves them.
//!
//! A page of `kernel.read` holds at most 8 MiB of decision payload, and one commit at most about 1 MiB, so a
//! store of more than a page is built from rows of one large text field each, in commits of their own.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use portable_contract::{FindAnswer, FindRequest, MAX_REVISION, REJECTED_APPROACH};
use portable_gateway::{
    CallFailed, Daemon as Seam, Gateway, GatewayConfig, Received, Route, Rows, SeedMemory,
    SeedStatement, Unreachable, Wire, Written, seed,
};
use serde_json::{Value, json};

use super::support::direct_host::request_json;
use super::{ALPHA_ROOT, BETA_ROOT, Daemon, bind_request, handle_of};

/// The bytes of a large row's summary: 18 of them pass a page's 8 MiB, and each fits a commit.
const LARGE_TEXT_BYTES: usize = 480 * 1024;

/// Rows of one large text field in a store of more than one page.
const LARGE_ROWS: usize = 19;

/// The text of a large row; it holds no term of the queries below.
fn large_text(index: usize) -> String {
    format!("{index:04} {}", "z".repeat(LARGE_TEXT_BYTES))
}

pub(super) fn put<'a>(name: &'a str, text: &'a str) -> SeedStatement<'a> {
    SeedStatement::Put {
        name,
        memory: SeedMemory::tool("DECISION", text),
        writer: "agent:test",
    }
}

/// Seeds `statement` in the unmapped workspace `workspace`.
pub(super) async fn seeded(
    config: &GatewayConfig,
    workspace: &str,
    statement: &SeedStatement<'_>,
) -> Written {
    seed(
        config,
        &bind_request("s", &[1], workspace, "p-1"),
        statement,
    )
    .await
    .expect("seeded")
}

/// Writes `count` large rows in `workspace`, one commit each.
async fn large_rows(config: &GatewayConfig, workspace: &str, count: usize) {
    for index in 0..count {
        let text = large_text(index);
        seeded(config, workspace, &put(&format!("large-{index}"), &text)).await;
    }
}

/// A memory decision spec as the memory tool writes one, with `extra` members merged in.
pub(super) fn spec(object_id: &str, category: &str, summary: &str, extra: Value) -> Value {
    let mut spec = json!({
        "decision_id": format!("dec-{object_id}"),
        "object_id": object_id,
        "domain_id": "memory",
        "decision_kind": category,
        "payload": {"summary": summary, "rationale": ""},
        "source_id": "eidnara_memory",
        "source_revision": 1,
    });
    spec.as_object_mut()
        .unwrap()
        .extend(extra.as_object().unwrap().clone());
    spec
}

impl Daemon {
    /// Commits `operations` through a plugin's route at `root` and answers the daemon's reply, which must be
    /// available.
    pub(super) async fn commit(&self, root: &Path, key: &str, operations: Vec<Value>) -> Value {
        let route = self.plugin_route(root, "plugin-session").await;
        let answer = request_json(
            &self.client,
            route,
            json!({
                "method": "kernel.commit",
                "session_id": "plugin-session",
                "project_root": root.to_str().unwrap(),
                "intent": {
                    "producer": "plugin",
                    "operation_key": key,
                    "request_digest": super::hex(serde_json::to_string(&operations).unwrap().as_bytes()),
                    "actor": "agent:opencode",
                    "cause": "eidnara_memory",
                },
                "tokens": [],
                "operations": operations,
                "source_kind": "assistant",
            }),
        )
        .await;
        self.client.close_route(route).await.expect("route closes");
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        answer
    }

    /// The object ids of the first page of the explicit-search surface at `root`, and whether the page is
    /// truncated: the surface holds more than one page.
    async fn first_page(&self, root: &Path) -> (Vec<String>, bool) {
        let route = self.plugin_route(root, "reader").await;
        let read = request_json(
            &self.client,
            route,
            json!({
                "method": "kernel.read",
                "session_id": "reader",
                "project_root": root.to_str().unwrap(),
                "surface": "explicit_search",
                "gated": false,
            }),
        )
        .await;
        self.client.close_route(route).await.expect("route closes");
        let ids = read["rows"]
            .as_array()
            .unwrap()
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
        deadline_ms: 5000,
        candidates: None,
    }
}

/// The encoded answer of a Find received now.
async fn find<D: Seam>(gateway: &Gateway<D>, request: &FindRequest) -> Vec<u8> {
    let answer: FindAnswer = gateway.find(request, Received::now()).await;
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

/// IS1: a Find of one workspace is byte-equal before and after another workspace writes more than a page of
/// rows newer than the binding's newest, which would rank first, and after the binding's own project gains rows
/// that rank first and that the explicit-search surface hides, by the class `secret` and by a rejection, and a row
/// whose revision passes 2^53-1, which is not served. The workspace's own `sensitive` memory is found with its
/// label as any other. The answer's keys are the rows' first ids, and it holds the results and one report alone.
/// The other workspace's own Find at limit 32 stops at a scan bound of one row with `scan_bound` after its first
/// page, which holds fewer rows that match every term than the limit, with two more on the page it did not read,
/// and each row the page read is a result. At the default bound it reads both pages and answers each of its rows
/// with `complete`: their heads pass one answer's byte budget, so they are read again.
#[tokio::test]
async fn a_find_sees_its_own_workspace_and_no_hidden_row() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    let alpha = Path::new(ALPHA_ROOT);
    let old = seeded(
        &config,
        "ws-alpha",
        &put("old", "the release checklist, first draft"),
    )
    .await;
    let new = seeded(&config, "ws-alpha", &put("new", "Release checklist again")).await;
    let sensitive = json!({"sensitivity": "sensitive"});
    let sensitive = spec(
        "alpha-sensitive",
        "DECISION",
        "a sensitive release checklist",
        sensitive,
    );
    daemon
        .commit(
            alpha,
            "sensitive",
            vec![json!({"op": "insert_decision", "spec": sensitive})],
        )
        .await;
    let mut gateway = daemon.gateway();
    let handle = handle_of(
        &gateway
            .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
            .await,
    );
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

    for index in 0..LARGE_ROWS {
        let text = format!("release checklist {}", large_text(index));
        seeded(&config, "ws-beta", &put(&format!("beta-{index}"), &text)).await;
    }
    let (beta_first_page, truncated) = daemon.first_page(Path::new(BETA_ROOT)).await;
    assert!(truncated, "the other workspace's rows pass one page");
    let secret = spec(
        "alpha-secret",
        "DECISION",
        "release checklist release checklist",
        json!({"sensitivity": "secret"}),
    );
    let rejected = spec(
        "alpha-rejected",
        "DECISION",
        "release checklist, rejected",
        json!({}),
    );
    let over_range = json!({"source_revision": MAX_REVISION + 2});
    let over_range = spec(
        "alpha-over-range",
        "DECISION",
        "release checklist, out of range",
        over_range,
    );
    let inserts = [secret, rejected, over_range]
        .into_iter()
        .map(|spec| json!({"op": "insert_decision", "spec": spec}))
        .collect();
    daemon.commit(alpha, "hidden", inserts).await;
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

    let keys_of = |answer: &Value| -> Vec<String> {
        let mut keys: Vec<String> = answer["results"]
            .as_array()
            .unwrap()
            .iter()
            .map(|result| result["key"].as_str().unwrap().to_owned())
            .collect();
        keys.sort();
        keys
    };
    let mut beta = daemon.gateway().with_scan_bound(1);
    let handle = handle_of(
        &beta
            .bind(&bind_request("b-2", &[1], "ws-beta", "p-1"))
            .await,
    );
    let answer = decoded(&find(&beta, &find_request(&handle, "release checklist", 32)).await);
    let mut first_page = beta_first_page.clone();
    first_page.sort();
    assert!(first_page.len() < LARGE_ROWS, "{}", first_page.len());
    assert_eq!(keys_of(&answer), first_page);
    assert_eq!(
        answer["sources"],
        json!([{"source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"}])
    );
    beta.close().await;

    let mut beta = daemon.gateway();
    let handle = handle_of(
        &beta
            .bind(&bind_request("b-3", &[1], "ws-beta", "p-1"))
            .await,
    );
    let answer = decoded(&find(&beta, &find_request(&handle, "release checklist", 32)).await);
    assert_eq!(keys_of(&answer).len(), LARGE_ROWS, "{answer}");
    assert_eq!(answer["sources"], json!([complete()]));
    beta.close().await;
}

/// The writes a test makes between the first page of a scan and the second.
struct Writes {
    /// The memory read on the first page and the one the second reads, both corrected.
    corrected: [Written; 2],
    /// A memory read on the first page and retired.
    retired: Written,
}

/// The fixture daemon's seam, which makes the test's writes once, after the first page and before the second,
/// and counts the pages read.
struct Between<'a> {
    wire: Wire,
    daemon: &'a Daemon,
    writes: Mutex<Option<Writes>>,
    pages: Arc<AtomicUsize>,
}

impl Between<'_> {
    async fn write(&self, writes: Writes) {
        let config = self.daemon.config();
        let newer = put("newer", "alpha beta, written during the scan");
        seeded(&config, "ws-alpha", &newer).await;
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
        if !matches!(rows, Rows::Objects(_)) {
            self.pages.fetch_add(1, Ordering::SeqCst);
        }
        if matches!(rows, Rows::Next(_)) {
            let writes = self.writes.lock().unwrap().take();
            if let Some(writes) = writes {
                self.write(writes).await;
            }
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
/// though it would rank first; a memory read on the first page and corrected before the second is returned with
/// its own first id and the revision it was read at, and so is one the second page reads after its correction. A
/// memory read on the first page and rejected or retired before the answer is left out, and the report is
/// `partial` with `read_interrupted`, with no memory from below the cut in its place. PC5: each call takes what
/// is left of the budget as its time limit.
#[tokio::test]
async fn a_scan_reads_one_snapshot_while_the_store_moves() {
    let daemon = Daemon::start().await;
    let config = daemon.config();
    seeded(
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
    large_rows(&config, "ws-alpha", LARGE_ROWS).await;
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
    let doomed = spec(
        "alpha-doomed",
        "DECISION",
        "alpha beta, to reject",
        json!({}),
    );
    daemon
        .commit(
            Path::new(ALPHA_ROOT),
            "doomed",
            vec![json!({"op": "insert_decision", "spec": doomed})],
        )
        .await;
    assert!(daemon.first_page(Path::new(ALPHA_ROOT)).await.1);
    let seam = Between {
        wire: Wire::at(&daemon.fixture.connection_file()),
        daemon: &daemon,
        writes: Mutex::new(Some(Writes {
            corrected: [newest.clone(), oldest.clone()],
            retired,
        })),
        pages: Arc::default(),
    };
    let pages = Arc::clone(&seam.pages);
    let mut gateway = Gateway::with_daemon(config, seam);
    let handle = handle_of(
        &gateway
            .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
            .await,
    );
    let answer = find(&gateway, &find_request(&handle, "alpha beta", 4)).await;
    let interrupted = json!({
        "source": "memory", "outcome": "partial", "gap": "read_interrupted", "freshness": "current",
    });
    assert_eq!(
        decoded(&answer),
        found(
            vec![result(&newest.object_id, 1), result(&oldest.object_id, 1)],
            interrupted
        )
    );
    assert_eq!(pages.load(Ordering::SeqCst), 2, "the scan read two pages");

    // PC5 over the wire: with one millisecond left, the first page's call gets that millisecond as its limit and
    // ends unanswered, where a page that ignored the limit would arrive and answer `partial`. A Find whose budget
    // ended before the call was sent proves nothing, so the case runs until one call is sent.
    let unavailable = found(
        vec![],
        json!({"source": "memory", "outcome": "unavailable"}),
    );
    let mut sent = false;
    for _ in 0..20 {
        let before = pages.load(Ordering::SeqCst);
        let late = Received {
            at: Instant::now() - Duration::from_millis(4_999),
            ..Received::now()
        };
        let answer: FindAnswer = gateway
            .find(&find_request(&handle, "alpha beta", 4), late)
            .await;
        assert_eq!(serde_json::to_value(&answer).unwrap(), unavailable);
        if pages.load(Ordering::SeqCst) > before {
            sent = true;
            break;
        }
    }
    assert!(sent, "no late Find sent its first page");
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
    let mut gateway = daemon.gateway();
    let handle = handle_of(
        &gateway
            .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
            .await,
    );
    let request = find_request(&handle, "deploy force push", 1);
    let at = |unix_ms| Received {
        at: Instant::now(),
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
    let nothing = find(&gateway, &find_request(&handle, "nothing matches", 5)).await;
    assert_eq!(decoded(&nothing), found(vec![], complete()));

    daemon.fixture.kill();
    let lost = find(&gateway, &request).await;
    assert_eq!(
        decoded(&lost),
        found(
            vec![],
            json!({"source": "memory", "outcome": "unavailable"})
        )
    );
    gateway.close().await;
}
