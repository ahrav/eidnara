//! Find's scan through the matching pages of `kernel.read`, against the scan of every row, on the fixture daemon: one
//! gateway sends what its scan asks for, and one goes through a double of the seam that drops the ask, so its scan
//! is served every row of the surface and counts the terms alone.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use portable_contract::{FindRequest, REJECTED_APPROACH};
use portable_gateway::{CallFailed, Daemon as Seam, Gateway, Route, Rows, Unreachable, Wire};
use serde_json::{Value, json};

use super::{
    ALPHA_ROOT, BETA_ROOT, Daemon, after_last, bind_request, decoded, find, handle_of,
    insert_decision, start, whole_pages,
};

/// The most rows of one commit.
const COMMIT_ROWS: usize = 256;

/// The time limit of each call to the daemon here: the gateway's clock stands still, and a fixture daemon may take
/// longer over a page of every row than a Find's longest deadline.
const CALL_LIMIT: Duration = Duration::from_secs(120);

/// The words that another workspace's rows and the hidden rows hold.
const EVERY_WORD: &str = "fewterm endsterm noneterm everyterm trione tritwo trithree";

/// Pages of the surface by the commit and the object each was asked behind, `None` for the first.
type Pages = HashMap<Option<(u64, String)>, Vec<u8>>;

/// The pages of one Find's scan, and those of them that say rows follow and hold none.
type Read = (usize, usize);

/// The fixture daemon's seam. It counts the pages of a scan that sends what it asks for. With `every_row` it drops the
/// ask, and gives a truncated page, which then carries no `next`, the position of its last row; it keeps each page
/// of the surface, since the store stands still while a test asks.
struct Arm {
    wire: Wire,
    every_row: bool,
    /// Drops the `top` of the scan's ask, so each page holds every row it gathered: the pages of the scan before the
    /// ranked pages of the outside seat h75's prototype.
    whole: bool,
    pages: Arc<Mutex<Read>>,
    /// The rows of the pages a scan that sends its ask was served.
    rows: Arc<AtomicUsize>,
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
        _limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let (at, every_row) = match rows {
            Rows::Tip(_) => (None, Rows::Tip(None)),
            Rows::Next(next, _) => {
                let at = (next.created_commit_seq, next.object_id.clone());
                (Some(at), Rows::Next(next, None))
            }
            Rows::Objects { .. } => return self.wire.read(route, rows, CALL_LIMIT).await,
        };
        if !self.every_row {
            let rows = if self.whole { whole_pages(rows) } else { rows };
            let body = self.wire.read(route, rows, CALL_LIMIT).await?;
            let page: Value = serde_json::from_slice(&body).unwrap();
            let served = page["rows"].as_array().map_or(0, Vec::len);
            self.rows.fetch_add(served, Ordering::Relaxed);
            let rowless = page["truncated"] == true && page["rows"] == json!([]);
            let mut pages = self.pages.lock().unwrap();
            pages.0 += 1;
            pages.1 += usize::from(rowless);
            return Ok(body);
        }
        if let Some(page) = self.kept.lock().unwrap().get(&at) {
            return Ok(page.clone());
        }
        let body = self.wire.read(route, every_row, CALL_LIMIT).await?;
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
    pages: Arc<Mutex<Read>>,
    rows: Arc<AtomicUsize>,
}

impl Asker {
    /// A gateway whose scan reads whole pages: every row of the surface with `every_row`, and else the rows that
    /// hold a term of its query.
    async fn bound(daemon: &Daemon, every_row: bool, scan_bound: usize) -> Self {
        Self::asking(daemon, every_row, true, scan_bound).await
    }

    /// A gateway whose scan sends what it asks for: the best `limit` rows of each page of the rows that hold a term.
    async fn ranked(daemon: &Daemon, scan_bound: usize) -> Self {
        Self::asking(daemon, false, false, scan_bound).await
    }

    async fn asking(daemon: &Daemon, every_row: bool, whole: bool, scan_bound: usize) -> Self {
        let pages = Arc::<Mutex<Read>>::default();
        let rows = Arc::<AtomicUsize>::default();
        let seam = Arm {
            wire: Wire::at(&daemon.fixture.connection_file()),
            every_row,
            whole,
            pages: Arc::clone(&pages),
            rows: Arc::clone(&rows),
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
            rows,
        }
    }

    /// The rows of the pages the scan of [`Asker::find`]'s last Find was served.
    fn rows_served(&self) -> usize {
        self.rows.load(Ordering::Relaxed)
    }

    /// The answer of a Find for `query` at `limit`, and the pages its scan read.
    async fn find(&self, query: &str, limit: u32) -> (Value, Read) {
        *self.pages.lock().unwrap() = (0, 0);
        self.rows.store(0, Ordering::Relaxed);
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
        let pages = *self.pages.lock().unwrap();
        (answer, pages)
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

/// The rows no answer holds: 64 of another workspace, 64 observations of the memory domain in `ws-alpha` itself, and
/// there a secret memory and a rejected one, each of every word; and an expired rejected approach, which the daemon
/// serves and the gateway leaves out, so it holds neither `fewterm` nor `noneterm` and the first page for either holds
/// no row. They are the newest rows of the store, so one that reached an answer would lead it.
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
    let lapsed = "Trigger: endsterm everyterm trione tritwo trithree\nRejected strategy: none\n\
                  Rejection reason: none\nExpires at: 1";
    let hidden = vec![
        insert_decision("alpha-secret", EVERY_WORD, json!({"sensitivity": "secret"})),
        insert_decision("alpha-doomed", EVERY_WORD, json!({})),
        insert_decision(
            "alpha-lapsed",
            lapsed,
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
/// call of the daemon tests, so the first page for the oldest three, and the one for no memory, says that rows follow
/// and holds none, and the scan reads on behind it; and behind that call's cut stand more bytes than a page of every row holds. Six answers are worked by hand from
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
    let ranked = Asker::ranked(&daemon, usize::MAX).await;
    let three = "trione tritwo trithree";
    for query in ["fewterm", "endsterm", "noneterm", "everyterm", three] {
        for limit in [1, 3, 10, 32] {
            let (found, _) = asking.find(query, limit).await;
            let (expected, _) = every_row.find(query, limit).await;
            assert_eq!(found, expected, "{query:?} at limit {limit}");
            // Prototype (outside seat h75): the scan through ranked pages answers the same.
            let (found, _) = ranked.find(query, limit).await;
            assert_eq!(found, expected, "ranked, {query:?} at limit {limit}");
        }
    }

    // Prototype (outside seat h75): the rows a scan to the store's end is served. Three of each four memories hold
    // one of the three terms, 9,238 less 2,309, and the expired rejected approach holds all three: the scan of whole
    // pages is served those 6,930 rows in its 5 pages, of which the fourth ends where the large memories' text
    // passes the body's budget. The scan of ranked pages is served the best 3 rows of each page, and a ranked page
    // ends where its walk ends, behind 8,192 decisions at most in whole commits. Its first page holds the expired
    // approach, which the gateway leaves out, so it reads that page again whole, 512 rows to the memory 8,638. Behind
    // that memory stand 8,639 decisions: the walk tests the 168 left of its commit and 31 commits of 256, 8,104 in
    // all, and a further walk the last 535. So the scan reads 4 pages: of 3 rows, of 512, and two of 3.
    let (found, read) = asking.find(three, 3).await;
    assert_eq!(found, answer([8_982, 8_984, 8_985], complete()));
    assert_eq!((read, asking.rows_served()), ((5, 0), 6_930));
    let (found, read) = ranked.find(three, 3).await;
    assert_eq!(found, answer([8_982, 8_984, 8_985], complete()));
    assert_eq!((read, ranked.rows_served()), ((4, 0), 3 + 512 + 2 * 3));

    // The newest commit holds the memories 8,982 to 9,237, and 8,983 is the first of them with none of the three.
    for (query, limit, keys, pages) in [
        ("fewterm", 32, vec![0, 1, 2], (2, 1)),
        ("fewterm", 1, vec![0], (2, 1)),
        ("endsterm", 10, vec![9_237, 0], (2, 0)),
        ("noneterm", 10, vec![], (2, 1)),
        ("everyterm", 3, vec![8_982, 8_983, 8_984], (1, 0)),
        (three, 3, vec![8_982, 8_984, 8_985], (5, 0)),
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
    // Prototype (outside seat h75): a ranked page that gathered rows past the bound is read again whole, so the
    // scan of ranked pages stops at the same row.
    let ranked = Asker::ranked(&daemon, 100).await;
    let few = ranked.find("fewterm", 10).await.0;
    assert_eq!(few, answer([0, 1, 2], complete()));
    let half = ranked.find("halfterm rareterm", 2).await.0;
    assert_eq!(half, answer([150, 290], scan_bound()));
}

/// Prototype (outside seat h75). The scan bound counts the rows the binding may see, also behind a ranked page: a
/// hidden row among a page's candidates moves no stop. The newest commit holds 60 memories of `halfterm`, each third
/// of them secret, so 40 are served; behind 8,192 memories of no term, which end the first page's walk, the oldest
/// commit holds 30 more, and its memories 19 and 20 hold `rareterm` too. Under a bound of 60 a scan counts the 40
/// and then the memories 0 to 19 of the oldest commit, and stops at its memory 20: it answers the memory 19, of
/// both terms, and then the newest served memory. A scan that counted the 20 secret candidates of its first page
/// would stand at its bound behind that page, rank no row of the oldest commit, and answer the two newest.
#[tokio::test]
async fn hidden_candidates_of_a_ranked_page_move_no_stop_at_the_scan_bound() {
    let daemon = Daemon::start().await;
    hidden_candidates(&daemon).await;

    let result =
        |key: &str| json!({"source": "memory", "key": key, "revision": 1, "label": "inferred"});
    let expected = json!({
        "request_id": "f-1",
        "results": [result("alpha-old-19"), result("alpha-new-00")],
        "sources": [scan_bound()],
    });
    let whole = Asker::bound(&daemon, false, 60).await;
    assert_eq!(
        whole.find("halfterm rareterm", 2).await,
        (expected.clone(), (2, 0))
    );
    // The scan of ranked pages tells each page its room before the bound. The first page's 60 candidates fit a room
    // of 60, so it takes no count of them; the second page's 30 do not fit the room of none that is left, so it
    // counts, and the bound would stop the scan on a count that is not exact. The scan starts again and asks each
    // page for its count: 40 of the first, and the 30 of the second pass the bound, so it reads that page again
    // whole and stops at the row where the scan of whole pages stops. Five pages in all.
    let ranked = Asker::ranked(&daemon, 60).await;
    assert_eq!(
        ranked.find("halfterm rareterm", 2).await,
        (expected, (5, 0))
    );
}

/// The store of the test above: 30 memories of `halfterm` in the oldest commit, of which the memories 19 and 20 hold
/// `rareterm` too, 8,192 memories of neither word in 32 commits, and 60 memories of `halfterm` in the newest commit,
/// each third of them secret.
async fn hidden_candidates(daemon: &Daemon) {
    let alpha = Path::new(ALPHA_ROOT);
    let old = (0..30)
        .map(|index| {
            let rare = if index == 19 || index == 20 {
                " rareterm"
            } else {
                ""
            };
            let text = format!("old {index:02} halfterm{rare}");
            insert_decision(&format!("alpha-old-{index:02}"), &text, json!({}))
        })
        .collect();
    daemon.commit(alpha, "old", old).await;
    for commit in 0..32 {
        let fillers = (0..COMMIT_ROWS)
            .map(|row| {
                let id = format!("alpha-filler-{:05}", commit * COMMIT_ROWS + row);
                insert_decision(&id, "a filler of neither word", json!({}))
            })
            .collect();
        let name = format!("fillers-{commit}");
        daemon.commit(alpha, &name, fillers).await;
    }
    let new = (0..60)
        .map(|index| {
            let class = if index % 3 == 2 {
                json!({"sensitivity": "secret"})
            } else {
                json!({})
            };
            let text = format!("new {index:02} halfterm");
            insert_decision(&format!("alpha-new-{index:02}"), &text, class)
        })
        .collect();
    daemon.commit(alpha, "new", new).await;
}

/// The fixture daemon's seam, which commits `operations` in `ws-alpha` once, ahead of the read `at` of a scan's
/// pages, counted from one.
struct Planting<'a> {
    wire: Wire,
    daemon: &'a Daemon,
    at: usize,
    reads: AtomicUsize,
    operations: Mutex<Option<Vec<Value>>>,
}

impl Seam for Planting<'_> {
    type Route = Route;

    async fn open(&self, root: &Path, session: &str) -> Result<Route, Unreachable> {
        self.wire.open(root, session).await
    }

    async fn read(
        &self,
        route: &Route,
        rows: Rows<'_>,
        _limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        let page = !matches!(rows, Rows::Objects { .. });
        if page && self.reads.fetch_add(1, Ordering::Relaxed) + 1 == self.at {
            let operations = self.operations.lock().unwrap().take();
            if let Some(operations) = operations {
                let alpha = Path::new(ALPHA_ROOT);
                self.daemon.commit(alpha, "planted", operations).await;
            }
        }
        self.wire.read(route, rows, CALL_LIMIT).await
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

/// Prototype (outside seat h75). A scan that starts again for its count stays at the state of its first pass. On
/// the store of the test above, under the bound of 60, the scan of ranked pages starts again ahead of its third
/// read. A memory of both terms written there, the newest of the store, would lead the answer of a scan that read
/// the tip again; a record written during the scan is no result, so the answer is the one of the test above. The
/// Find behind it counts the written memory, stops one row sooner, at the memory 19 of the oldest commit, and
/// answers the written memory and then the newest served memory of one term.
#[tokio::test]
async fn a_scan_that_starts_again_for_its_count_reads_the_state_of_its_first_pass() {
    let daemon = Daemon::start().await;
    hidden_candidates(&daemon).await;
    let planted = insert_decision("alpha-planted", "planted halfterm rareterm", json!({}));
    let seam = Planting {
        wire: Wire::at(&daemon.fixture.connection_file()),
        daemon: &daemon,
        at: 3,
        reads: AtomicUsize::new(0),
        operations: Mutex::new(Some(vec![planted])),
    };
    let mut gateway = Gateway::with_daemon(daemon.config(), seam)
        .with_scan_bound(60)
        .with_clock(start);
    let handle = handle_of(
        &gateway
            .bind(&bind_request("b-1", &[1], "ws-alpha", "p-1"))
            .await,
    );
    let request = FindRequest {
        request_id: "f-1".to_owned(),
        handle,
        query: "halfterm rareterm".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 2,
        deadline_ms: 5_000,
        candidates: None,
    };
    let result =
        |key: &str| json!({"source": "memory", "key": key, "revision": 1, "label": "inferred"});
    let answer = |keys: [&str; 2]| {
        json!({
            "request_id": "f-1",
            "results": [result(keys[0]), result(keys[1])],
            "sources": [scan_bound()],
        })
    };
    let found = decoded(&find(&gateway, &request).await);
    assert_eq!(found, answer(["alpha-old-19", "alpha-new-00"]));
    let behind = decoded(&find(&gateway, &request).await);
    assert_eq!(behind, answer(["alpha-planted", "alpha-new-00"]));
}
