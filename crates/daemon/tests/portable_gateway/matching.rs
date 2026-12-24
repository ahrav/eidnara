//! Find's scan through the matching pages of `kernel.read`, against the scan of every row, on the fixture daemon: one
//! gateway sends what its scan asks for, and one goes through a double of the seam that drops the ask, so its scan
//! is served every row of the surface and counts the terms alone.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use portable_contract::{FindRequest, REJECTED_APPROACH};
use portable_gateway::{CallFailed, Daemon as Seam, Gateway, Route, Rows, Unreachable, Wire};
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
    pages: Arc<Mutex<Read>>,
    /// The rows of the pages of a scan that sends what it asks for.
    rows: Arc<Mutex<usize>>,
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
            let body = self.wire.read(route, rows, CALL_LIMIT).await?;
            let page: Value = serde_json::from_slice(&body).unwrap();
            let rowless = page["truncated"] == true && page["rows"] == json!([]);
            let mut pages = self.pages.lock().unwrap();
            pages.0 += 1;
            pages.1 += usize::from(rowless);
            *self.rows.lock().unwrap() += page["rows"].as_array().map_or(0, Vec::len);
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
    rows: Arc<Mutex<usize>>,
}

impl Asker {
    async fn bound(daemon: &Daemon, every_row: bool, scan_bound: usize) -> Self {
        let pages = Arc::<Mutex<Read>>::default();
        let rows = Arc::<Mutex<usize>>::default();
        let seam = Arm {
            wire: Wire::at(&daemon.fixture.connection_file()),
            every_row,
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

    /// The answer of a Find for `query` at `limit`, and the pages its scan read.
    async fn find(&self, query: &str, limit: u32) -> (Value, Read) {
        *self.pages.lock().unwrap() = (0, 0);
        *self.rows.lock().unwrap() = 0;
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
/// and holds none, and the scan reads on behind it; and behind that call's cut stand more bytes than a page of every row holds. Eight answers are worked by hand from
/// the texts: a memory of more terms leads, then the newer commit, then the lower index. One of them is at limit 32:
/// both arms rank and cut through the one gateway, so a cut that is short in both agrees with itself, and the three
/// keys of the other answers do not reach it.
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
        ("fewterm", 32, vec![0, 1, 2], (2, 1)),
        ("fewterm", 1, vec![0], (2, 1)),
        // The first call ends before the commit of the memories 1,046 to 1,301, and its first row holds the term.
        ("01046", 10, vec![1_046], (2, 1)),
        ("endsterm", 10, vec![9_237, 0], (2, 0)),
        ("noneterm", 10, vec![], (2, 1)),
        ("everyterm", 3, vec![8_982, 8_983, 8_984], (1, 0)),
        ("everyterm", 32, (8_982..=9_013).collect(), (1, 0)),
        // The first page leaves the scan three memories of one term, of newer commits than the page ends in, so the
        // scan asks behind it for the memories of two terms, which no memory holds: the second page ends at its
        // walk's bound with no row, and the third at the end of the rows.
        (three, 3, vec![8_982, 8_984, 8_985], (3, 1)),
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

/// The stop rule where rows share a commit: the scan vouches for the rows it holds only against a position, or a
/// first row past its bound, of an older commit than each of them, and reads on where a row of a held row's commit
/// could follow. The memories 1 and 2 stand in one commit, the newest, and the memory 0 in an older one; each holds
/// `twinterm`, and the scan is served 1 ahead of 2. Under a bound of one row the first row past it, 2, is of the held
/// row's commit: `scan_bound`. Under a bound of two it is 0, of an older commit than both: `complete`. Then a page
/// that its cap ends inside a commit: 600 memories of `pageterm` in commits of 256, so the first page of 512 rows
/// ends inside the oldest commit, at the memory 170, and holds the memory 100 of both terms; the memory 200, of both
/// terms and of that commit, is still to come. At limit 1 the scan holds its limit behind the first page and reads
/// the second, which a scan that stops with no test of the held row's commit does not.
#[tokio::test]
async fn a_scan_holds_no_stop_inside_the_commit_of_a_row_it_holds() {
    let daemon = Daemon::start().await;
    memories(&daemon, 0..1, 1, |_| "twinterm".to_owned()).await;
    memories(&daemon, 1..3, 2, |_| "twinterm".to_owned()).await;
    for (bound, limit, keys, report) in [
        (1, 1, vec![1], scan_bound()),
        (1, 2, vec![1], scan_bound()),
        (2, 1, vec![1], complete()),
        (2, 2, vec![1, 2], complete()),
        (3, 2, vec![1, 2], complete()),
    ] {
        let asking = Asker::bound(&daemon, false, bound).await;
        let (found, pages) = asking.find("twinterm", limit).await;
        assert_eq!(found, answer(keys, report), "bound {bound}, limit {limit}");
        assert_eq!(pages, (1, 0), "bound {bound}, limit {limit}");
    }

    memories(&daemon, 3..603, COMMIT_ROWS, |index| {
        let both = if index == 100 || index == 200 {
            " deepterm"
        } else {
            ""
        };
        format!("pageterm{both}")
    })
    .await;
    let asking = Asker::bound(&daemon, false, usize::MAX).await;
    for (query, limit, keys, pages) in [
        // The first page ends at the memory 170, in the commit of the memories 3 to 258, which holds 100 and 200.
        ("pageterm deepterm", 1, vec![100], (2, 0)),
        ("pageterm deepterm", 2, vec![100, 200], (2, 0)),
        // The newest commit holds the memories 515 to 602, and the first page ends in an older one.
        ("pageterm", 1, vec![515], (1, 0)),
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

/// A scan that holds its limit asks the pages behind it for the rows that can still change its results, and answers
/// as a scan of every row. Of 1,200 memories of `oneterm` in commits of 256, each with index 7 past a hundred holds
/// `twoterm` too, and the memories 3 and 603 hold all three terms. The first page ends at the memory 591, inside the
/// commit of the memories 512 to 767, and holds four memories of two terms, of newer commits than that one. At limit 1
/// and at limit 3 its last kept row holds two terms, so the second page is asked for the rows of three and serves the
/// memories 603 and 3; from limit 5 up its last kept row holds one, so the second page is asked for the rows of two
/// and serves those two and the eight memories of two terms behind the first page. The answers are worked by hand
/// from the texts: a memory of more terms leads, then the newer commit, then the lower index. A scan that asks for
/// one term more than its first kept row holds misses the memories of two terms at limit 14; one that asks for the
/// terms its last kept row holds, and no more, is served 522 rows at limit 1.
#[tokio::test]
async fn a_scan_that_holds_its_limit_asks_for_the_rows_that_can_change_it() {
    let text = |index: usize| {
        let more = match index {
            3 | 603 => " twoterm threeterm",
            _ if index % 100 == 7 => " twoterm",
            _ => "",
        };
        format!("note {index:05} oneterm{more}")
    };
    let daemon = Daemon::start().await;
    memories(&daemon, 0..1_200, COMMIT_ROWS, text).await;
    let asking = Asker::bound(&daemon, false, usize::MAX).await;
    let every_row = Asker::bound(&daemon, true, usize::MAX).await;
    let three = "oneterm twoterm threeterm";
    for query in [three, "twoterm threeterm", "threeterm oneterm", "twoterm"] {
        for limit in [1, 2, 3, 5, 14, 15, 32] {
            let (found, _) = asking.find(query, limit).await;
            let (expected, _) = every_row.find(query, limit).await;
            assert_eq!(found, expected, "{query:?} at limit {limit}");
        }
    }

    let two = [1_107, 807, 907, 1_007, 607, 707, 307, 407, 507, 7, 107, 207];
    let all = |ones: std::ops::Range<usize>| [603, 3].into_iter().chain(two).chain(ones).collect();
    for (limit, keys, rows) in [
        (1, vec![603], 512 + 2),
        (2, vec![603, 3], 512 + 2),
        (3, vec![603, 3, 1_107], 512 + 2),
        (5, vec![603, 3, 1_107, 807, 907], 512 + 10),
        (14, all(0..0), 512 + 10),
        (15, all(1_024..1_025), 512 + 10),
        (32, all(1_024..1_042), 512 + 10),
    ] {
        let (found, read) = asking.find(three, limit).await;
        assert_eq!(found, answer(keys, complete()), "at limit {limit}");
        assert_eq!(read, (2, 0), "at limit {limit}");
        assert_eq!(*asking.rows.lock().unwrap(), rows, "at limit {limit}");
    }
    // Fewer rows hold the term than the limit, so every page is asked for each row of it.
    let (found, _) = asking.find("twoterm", 32).await;
    let held = [
        1_107, 807, 907, 1_007, 603, 607, 707, 307, 407, 507, 3, 7, 107, 207,
    ];
    assert_eq!(found, answer(held, complete()));
}
