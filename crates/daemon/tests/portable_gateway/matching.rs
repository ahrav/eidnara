//! Find's scan through the matching pages of `kernel.read`, against the scan of every row, on the fixture daemon: one
//! gateway sends what its scan asks for, and one goes through a double of the seam that drops the ask, so its scan
//! is served every row of the surface and counts the terms alone.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use portable_contract::{FindRequest, REJECTED_APPROACH};
use portable_gateway::{
    CallFailed, Daemon as Seam, Gateway, Matching, Route, Rows, Unreachable, Wire,
};
use serde_json::{Value, json};

use super::{
    ALPHA_ROOT, BETA_ROOT, Daemon, after_last, bind_request, decoded, find, handle_of,
    insert_decision, start,
};

/// The most rows of one commit.
const COMMIT_ROWS: usize = 256;

/// The time limit of each call to the daemon here: the gateway's clock stands still, and a fixture daemon may take
/// longer over a page of every row than a Find's longest deadline.
const CALL_LIMIT: Duration = Duration::from_secs(120);

/// The words that rows outside every answer hold: another workspace's, a hidden one and an expired one.
const EVERY_WORD: &str = "fewterm endsterm noneterm everyterm trione tritwo trithree";

/// Pages of the surface by the commit and the object each was asked behind, `None` for the first.
type Pages = HashMap<Option<(u64, String)>, Vec<u8>>;

/// The fixture daemon's seam, which counts the pages of a scan. With `every_row` it drops what the scan asks for, and
/// gives a truncated page, which then carries no `next`, the position of its last row; it keeps each page of the
/// surface, since the store stands still while a test asks.
struct Arm {
    wire: Wire,
    every_row: bool,
    pages: Arc<AtomicUsize>,
    kept: Mutex<Pages>,
}

impl Seam for Arm {
    type Route = Route;

    async fn open(&self, root: &Path, session: &str) -> Result<Route, Unreachable> {
        self.wire.open(root, session).await
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        matching: Option<Matching<'_>>,
        _limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.pages
            .fetch_add(usize::from(matching.is_some()), Ordering::SeqCst);
        if !self.every_row {
            return self.wire.read(route, rows, matching, CALL_LIMIT).await;
        }
        let at = match rows {
            Rows::Tip => None,
            Rows::Next(next) => Some((next.created_commit_seq, next.object_id.clone())),
            Rows::Objects { .. } => return self.wire.read(route, rows, None, CALL_LIMIT).await,
        };
        if let Some(page) = self.kept.lock().unwrap().get(&at) {
            return Ok(page.clone());
        }
        let body = self.wire.read(route, rows, None, CALL_LIMIT).await?;
        let mut page: Value = serde_json::from_slice(&body).unwrap();
        if page["truncated"] == true {
            page["next"] = after_last(page["rows"].as_array().unwrap());
        }
        let page = serde_json::to_vec(&page).unwrap();
        self.kept.lock().unwrap().insert(at, page.clone());
        Ok(page)
    }

    async fn chain(
        &self,
        route: &Route,
        ids: &[&str],
        _limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        self.wire.chain(route, ids, CALL_LIMIT).await
    }
}

/// A gateway bound to `ws-alpha` through an [`Arm`], and the count of the pages its scans read.
struct Asker {
    gateway: Gateway<Arm>,
    handle: String,
    pages: Arc<AtomicUsize>,
}

impl Asker {
    async fn bound(daemon: &Daemon, every_row: bool, scan_bound: usize) -> Self {
        let pages = Arc::new(AtomicUsize::new(0));
        let seam = Arm {
            wire: Wire::at(&daemon.fixture.connection_file()),
            every_row,
            pages: Arc::clone(&pages),
            kept: Mutex::default(),
        };
        let mut gateway = Gateway::with_daemon(daemon.config(), seam)
            .with_scan_bound(scan_bound)
            .with_clock(start);
        let request = bind_request("b-1", &[1], "ws-alpha", "p-1");
        let handle = handle_of(&gateway.bind(&request).await);
        Self {
            gateway,
            handle,
            pages,
        }
    }

    /// The answer of a Find for `query` at `limit`, and the pages its scan read.
    async fn find(&self, query: &str, limit: u32) -> (Value, usize) {
        self.pages.store(0, Ordering::SeqCst);
        let request = FindRequest {
            request_id: "f-1".to_owned(),
            handle: self.handle.clone(),
            query: query.to_owned(),
            sources: vec!["memory".to_owned()],
            limit,
            deadline_ms: 5_000,
            candidates: None,
        };
        let answer = decoded(&find(&self.gateway, &request).await);
        (answer, self.pages.load(Ordering::SeqCst))
    }
}

fn answer(keys: impl IntoIterator<Item = usize>, report: Value) -> Value {
    let results: Vec<Value> = keys
        .into_iter()
        .map(|index| json!({"source": "memory", "key": key(index), "revision": 1, "label": "inferred"}))
        .collect();
    json!({"request_id": "f-1", "results": results, "sources": [report]})
}

fn complete() -> Value {
    json!({"source": "memory", "outcome": "complete", "freshness": "current"})
}

fn scan_bound() -> Value {
    json!({"source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"})
}

/// The object id of the memory `index`, which is its key.
fn key(index: usize) -> String {
    format!("alpha-{index:05}")
}

/// Writes the memories `indexes` in `ws-alpha`, `per_commit` to a commit, each with the text `text` gives it. Of two
/// memories the one of the later commit is served and ranked first, and inside a commit the one of the lower index.
async fn memories(
    daemon: &Daemon,
    indexes: std::ops::Range<usize>,
    per_commit: usize,
    text: impl Fn(usize) -> String,
) {
    let end = indexes.end;
    for first in indexes.step_by(per_commit) {
        let operations = (first..end.min(first + per_commit))
            .map(|index| insert_decision(&key(index), &text(index), json!({})))
            .collect();
        let name = format!("memories-{first}");
        daemon
            .commit(Path::new(ALPHA_ROOT), &name, operations)
            .await;
    }
}

/// The rows no answer holds, each of every word: 64 of another workspace, 64 observations of the memory domain in
/// `ws-alpha` itself, and there a secret memory, a rejected one and an expired rejected approach. They are the newest
/// rows of the store, so one that reached an answer would lead it.
async fn rows_outside_every_answer(daemon: &Daemon) {
    let alpha = Path::new(ALPHA_ROOT);
    let foreign = (0..64)
        .map(|index| insert_decision(&format!("beta-{index:05}"), EVERY_WORD, json!({})))
        .collect();
    daemon
        .commit(Path::new(BETA_ROOT), "foreign", foreign)
        .await;
    let observations = (0..64)
        .map(|index| {
            json!({"op": "insert_observation", "spec": {
                "observation_id": format!("observation-{index}"),
                "object_id": format!("observed-{index}"),
                "domain_id": "memory",
                "observation_kind": "code_present",
                "payload": {"summary": EVERY_WORD, "classification": "code_present"},
                "observed_at": 1,
                "dependencies": [],
                "source_id": "eidnara_memory",
                "source_revision": 1,
            }})
        })
        .collect();
    daemon.commit(alpha, "observations", observations).await;
    let lapsed = format!(
        "Trigger: {EVERY_WORD}\nRejected strategy: none\nRejection reason: none\nExpires at: 1"
    );
    let hidden = vec![
        insert_decision("alpha-secret", EVERY_WORD, json!({"sensitivity": "secret"})),
        insert_decision("alpha-doomed", EVERY_WORD, json!({})),
        insert_decision(
            "alpha-lapsed",
            &lapsed,
            json!({"decision_kind": REJECTED_APPROACH}),
        ),
    ];
    daemon.commit(alpha, "hidden", hidden).await;
    let reject =
        json!({"op": "disposition", "object_id": "alpha-doomed", "event": "explicit_reject"});
    let disposed = daemon.commit(alpha, "reject", vec![reject]).await;
    assert_eq!(
        disposed["dispositions"][0]["disposition"], "rejected",
        "{disposed}"
    );
}

/// F1, FD1, I2: a Find answers the same through the pages its scan asks for as through every row of the surface, at
/// four limits, for a query the three oldest memories hold, one the oldest and the newest hold, one no memory holds,
/// one every memory holds and one of three terms no memory holds together. The store holds more memories than one
/// call of the daemon tests, so the first page for the oldest three holds no row and the scan reads on behind it;
/// and behind that call's cut stand more bytes than a page of every row holds. Six answers are worked by hand from
/// the texts: a memory of more terms leads, then the newer commit, then the lower index.
#[tokio::test]
async fn a_find_through_matching_pages_answers_as_a_scan_of_every_row() {
    const FEW: usize = 3;
    const LARGE: usize = 19;
    const COUNT: usize = FEW + LARGE + 36 * COMMIT_ROWS;
    let text = |index: usize| {
        let mut text = format!("note {index:05} everyterm");
        if index < FEW {
            text.push_str(" fewterm");
        }
        if index == 0 || index == COUNT - 1 {
            text.push_str(" endsterm");
        }
        text.push_str([" trione", " tritwo", " trithree", ""][index % 4]);
        text
    };
    let daemon = Daemon::start().await;
    memories(&daemon, 0..FEW, FEW, text).await;
    // One field of 480 KiB each, in commits of their own: together they pass the 8 MiB of one page.
    memories(&daemon, FEW..FEW + LARGE, 1, |index| {
        format!("{} {}", text(index), "z".repeat(480 * 1024))
    })
    .await;
    memories(&daemon, FEW + LARGE..COUNT, COMMIT_ROWS, text).await;
    rows_outside_every_answer(&daemon).await;

    let asking = Asker::bound(&daemon, false, usize::MAX).await;
    let every_row = Asker::bound(&daemon, true, usize::MAX).await;
    let three = "trione tritwo trithree";
    for query in ["fewterm", "endsterm", "noneterm", "everyterm", three] {
        for limit in [1, 3, 10, 32] {
            let (found, _) = asking.find(query, limit).await;
            let (expected, _) = every_row.find(query, limit).await;
            assert_eq!(found, expected, "{query:?} at limit {limit}");
        }
    }

    // The newest commit holds the memories 8,982 to 9,237, and 8,983 is the first of them with none of the three.
    for (query, limit, keys, pages) in [
        ("fewterm", 32, vec![0, 1, 2], 2),
        ("fewterm", 1, vec![0], 2),
        ("endsterm", 10, vec![9_237, 0], 2),
        ("noneterm", 10, vec![], 2),
        ("everyterm", 3, vec![8_982, 8_983, 8_984], 1),
        (three, 3, vec![8_982, 8_984, 8_985], 5),
    ] {
        let (found, read) = asking.find(query, limit).await;
        assert_eq!(
            found,
            answer(keys, complete()),
            "{query:?} at limit {limit}"
        );
        assert_eq!(read, pages, "{query:?} at limit {limit}");
    }
}

/// The scan bound counts the memories the scan is served, which hold a term of the query. Of 300 memories under a
/// bound of 100, the three oldest hold `fewterm`: the scan answers them `complete`, where the scan of every row stops
/// at its bound with none. `halfterm` stands in every second memory and `rareterm` in the memory 150: both scans stop
/// at the bound, and the scan of the served rows has ranked the newest 200 memories and leads with 150, which the
/// scan of every row, over the newest 100, does not reach.
#[tokio::test]
async fn the_scan_bound_counts_the_memories_that_hold_a_term() {
    let daemon = Daemon::start().await;
    memories(&daemon, 0..300, 10, |index| {
        let mut text = format!("note {index:05}");
        if index < 3 {
            text.push_str(" fewterm");
        }
        if index % 2 == 0 {
            text.push_str(" halfterm");
        }
        if index == 150 {
            text.push_str(" rareterm");
        }
        text
    })
    .await;
    let asking = Asker::bound(&daemon, false, 100).await;
    let every_row = Asker::bound(&daemon, true, 100).await;
    let few = asking.find("fewterm", 10).await.0;
    assert_eq!(few, answer([0, 1, 2], complete()));
    let few = every_row.find("fewterm", 10).await.0;
    assert_eq!(few, answer([], scan_bound()));
    let half = asking.find("halfterm rareterm", 2).await.0;
    assert_eq!(half, answer([150, 290], scan_bound()));
    let half = every_row.find("halfterm rareterm", 2).await.0;
    assert_eq!(half, answer([290, 292], scan_bound()));
}
