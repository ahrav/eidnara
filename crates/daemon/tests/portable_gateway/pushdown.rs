//! Prototype of an outside seat (h47): Find's scan asks the daemon for the rows that hold a term of its query alone,
//! and the daemon tests the stored decision payloads before it runs the served read for the rows that pass
//! (predicate pushdown with late materialization, as a database's executor does it).
//!
//! The test holds the matching pages of `kernel.read` to the plain pages' rows that hold a term, row for row and
//! flag for flag, asked three ways; holds a Find through the matching pages to the Find through the plain pages,
//! on one store through one fixture daemon, for queries that few, no, some and most rows hold; and holds six
//! answers to keys worked by hand. It prints each arm's wall time and page count, so a run with
//! `H47_ROWS=131072 H47_RUNS=12` on a release build is the measurement of the idea. Two gateways of the every-row
//! arm run beside the matching arm: the difference between the two is the spread of one build against itself.
//!
//! `H47_ROWS` (default 2,048) is the bound workspace's row count, `H47_OTHER_ROWS` (default 512) another
//! workspace's, whose rows are written last and hold every term of every query, and `H47_RUNS` (default 2) the
//! timed runs of a cell, and `H47_ROW_BYTES` the bytes of a row's text where that is more than its 125 or so.
//! `H47_SHORT_DEADLINE_MS` adds one Find of a query no row holds at that deadline, printed
//! for each arm. `H47_PLAIN_ONLY=1` runs the every-row arms alone, for a fixture daemon built without the prototype,
//! whose `kernel.read` refuses the members the matching pages carry.

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use portable_contract::{FindAnswer, FindRequest};
use portable_gateway::{
    CallFailed, Daemon as Seam, Gateway, Matching, Received, Route, Rows, Unreachable, Wire,
};
use serde_json::{Value, json};

use super::{
    ALPHA_ROOT, BETA_ROOT, Daemon, bind_request, handle_of, insert_decision, read_request,
    request_json,
};

/// Rows of one commit, as the follow of #1344 seeded its store.
const COMMIT_ROWS: usize = 256;

fn setting(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

/// The fixture daemon's seam, counting the pages of a scan; `pushed` says whether a scan's page asks for the
/// matching rows or, as a seam that does not override [`Seam::read_matching`] does, for every row.
struct Counting {
    wire: Wire,
    pushed: bool,
    pages: std::sync::Arc<AtomicUsize>,
}

impl Counting {
    fn count(&self, rows: Rows<'_>) {
        if !matches!(rows, Rows::Objects { .. }) {
            self.pages.fetch_add(1, Ordering::SeqCst);
        }
    }
}

impl Seam for Counting {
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
        self.count(rows);
        self.wire.read(route, rows, limit).await
    }

    async fn read_matching(
        &self,
        route: &Route,
        rows: Rows<'_>,
        matching: Matching<'_>,
        limit: Duration,
    ) -> Result<Vec<u8>, CallFailed> {
        if self.pushed {
            self.count(rows);
            self.wire.read_matching(route, rows, matching, limit).await
        } else {
            self.read(route, rows, limit).await
        }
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

/// The summary of the bound workspace's row `index`, the oldest at 0: about 125 bytes, or about `H47_ROW_BYTES` where
/// that is more, filled with words that hold no term, with the terms of the queries below at its end. Half of the
/// rows hold `manyterm`; one row in 1,000 holds the three terms of `mid` and one in five holds one of them; the
/// three oldest rows hold `fewterm`; three rows in four hold one term of `three` and none holds two; no row holds
/// `noneterm`.
fn summary(index: usize) -> String {
    let mut text = format!(
        "note {index:06}: the release checklist of the storage engine, its page cache under load and the \
         order of its writes"
    );
    static ROW_BYTES: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    let row_bytes = *ROW_BYTES.get_or_init(|| setting("H47_ROW_BYTES", 0));
    while text.len() < row_bytes {
        text.push_str(", and the reader takes its turn at the store's own pace");
    }
    if index.is_multiple_of(2) {
        text.push_str(" manyterm");
    }
    match index % 10 {
        _ if index % 1_000 == 7 => text.push_str(" midone midtwo midthree"),
        1 => text.push_str(" midone"),
        2 => text.push_str(" midtwo"),
        _ => {}
    }
    if index < 3 {
        text.push_str(" fewterm");
    }
    text.push_str(match index % 4 {
        0 => " trione",
        1 => " tritwo",
        2 => " trithree",
        _ => "",
    });
    text
}

/// Another workspace's row: it holds every term of every query, so one that reached an answer would lead it.
fn foreign(index: usize) -> String {
    format!(
        "foreign {index:06} manyterm midone midtwo midthree fewterm noneterm trione tritwo trithree \
         judgedterm"
    )
}

/// `count` rows at `root` in commits of [`COMMIT_ROWS`], through a plugin's route, as the memory tool writes.
async fn rows(daemon: &Daemon, root: &str, prefix: &str, count: usize, text: fn(usize) -> String) {
    for (commit, first) in (0..count).step_by(COMMIT_ROWS).enumerate() {
        let operations: Vec<Value> = (first..(first + COMMIT_ROWS).min(count))
            .map(|index| insert_decision(&format!("{prefix}-{index:06}"), &text(index), json!({})))
            .collect();
        daemon
            .commit(
                Path::new(root),
                &format!("{prefix}-rows-{commit}"),
                operations,
            )
            .await;
    }
}

/// One gateway bound to `ws-alpha`, with its seam's page count.
struct Arm {
    name: &'static str,
    gateway: Gateway<Counting>,
    handle: String,
    pages: std::sync::Arc<AtomicUsize>,
}

/// What one Find of an arm answered, how long it took and how many pages its scan read.
struct Asked {
    answer: Value,
    took: Duration,
    pages: usize,
}

impl Arm {
    async fn bound(daemon: &Daemon, name: &'static str, pushed: bool) -> Self {
        let pages = std::sync::Arc::new(AtomicUsize::new(0));
        let seam = Counting {
            wire: Wire::at(&daemon.fixture.connection_file()),
            pushed,
            pages: std::sync::Arc::clone(&pages),
        };
        let mut gateway = Gateway::with_daemon(daemon.config(), seam).with_scan_bound(NO_BOUND);
        let request = bind_request(name, &[1], "ws-alpha", "p-1");
        let handle = handle_of(&gateway.bind(&request).await);
        Self {
            name,
            gateway,
            handle,
            pages,
        }
    }

    /// One Find of `query` at `limit`, received now, with a deadline of 5,000 ms on the gateway's own clock.
    async fn find(&self, query: &str, limit: u32) -> Asked {
        self.find_within(query, limit, 5_000).await
    }

    /// [`Arm::find`] with a deadline of `deadline_ms`.
    async fn find_within(&self, query: &str, limit: u32, deadline_ms: u32) -> Asked {
        let request = FindRequest {
            request_id: "f-1".to_owned(),
            handle: self.handle.clone(),
            query: query.to_owned(),
            sources: vec!["memory".to_owned()],
            limit,
            deadline_ms,
            candidates: None,
        };
        self.pages.store(0, Ordering::SeqCst);
        let started = Instant::now();
        let answer: FindAnswer = self.gateway.find(&request, Received::now()).await;
        let took = started.elapsed();
        Asked {
            answer: serde_json::to_value(&answer).unwrap(),
            took,
            pages: self.pages.load(Ordering::SeqCst),
        }
    }
}

/// The keys of an answer's results, in order, and whether its one source reports `complete` and `current`.
fn keys(answer: &Value) -> (Vec<String>, bool) {
    let keys = answer["results"]
        .as_array()
        .unwrap_or_else(|| panic!("{answer}"))
        .iter()
        .map(|result| result["key"].as_str().unwrap().to_owned())
        .collect();
    let complete = answer["sources"]
        == json!([{"source": "memory", "outcome": "complete", "freshness": "current"}]);
    (keys, complete)
}

fn alpha(indexes: impl IntoIterator<Item = usize>) -> Vec<String> {
    indexes
        .into_iter()
        .map(|index| format!("alpha-{index:06}"))
        .collect()
}

/// How the matching pages of one read are asked for: the query, the first page's most rows, and whether each page
/// behind it asks for twice the rows of the page before it, up to a plain page's 8,192, as the gateway's scan asks.
#[derive(Clone, Copy)]
struct Asking<'a> {
    query: &'a str,
    first: usize,
    doubling: bool,
}

/// Every page of the explicit-search surface at `root`, read through `kernel.read` as the gateway's scan reads
/// it: the first at the tip, each later one at the first page's snapshot behind the last row of the page before
/// it. With `matching`, each page asks for the rows that hold a term of its query.
async fn pages(daemon: &Daemon, root: &Path, matching: Option<Asking<'_>>) -> Vec<Value> {
    pages_as_of(daemon, root, matching, None).await
}

/// [`pages`] with the first page read at the snapshot `as_of`, where one is given, in place of the tip.
async fn pages_as_of(
    daemon: &Daemon,
    root: &Path,
    matching: Option<Asking<'_>>,
    as_of: Option<&Value>,
) -> Vec<Value> {
    let route = daemon.route(root, "cli", "page-reader").await;
    let mut pages: Vec<Value> = Vec::new();
    let mut most = matching.map_or(0, |asking| asking.first);
    loop {
        let mut request = read_request(root, "page-reader", "explicit_search", None);
        if let Some(as_of) = as_of {
            request["as_of"] = as_of.clone();
        }
        if let Some(asking) = matching {
            request["matching"] = json!(asking.query);
            request["matching_rows"] = json!(most);
            if asking.doubling {
                most = (most * 2).min(8_192);
            }
        }
        if let Some(last) = pages.last() {
            let row = last["rows"].as_array().unwrap().last().expect("a row");
            request["as_of"] = pages[0]["known_as_of"].clone();
            request["before"] = json!({
                "created_commit_seq": row["object"]["created_commit_seq"],
                "object_id": row["object"]["object_id"],
            });
        }
        let page = request_json(&daemon.client, route, request).await;
        assert_eq!(page["state"]["kind"], "available", "{page}");
        let more = page["truncated"] == true;
        pages.push(page);
        if !more {
            break;
        }
    }
    daemon
        .client
        .close_route(route)
        .await
        .expect("route closes");
    pages
}

/// The rows of `pages` in the order served, with each page's count of rows and its `truncated` flag checked: a
/// page that is not the last is truncated and holds a row, and the last is not truncated.
fn served_rows(pages: &[Value]) -> Vec<&Value> {
    let (last, earlier) = pages.split_last().expect("a page");
    for page in earlier {
        assert_eq!(page["truncated"], true);
        assert!(!page["rows"].as_array().unwrap().is_empty());
    }
    assert_eq!(last["truncated"], false);
    pages
        .iter()
        .flat_map(|page| page["rows"].as_array().unwrap())
        .collect()
}

/// Whether `row` is a decision whose summary, a line feed and rationale hold a term of `query`, by the reference
/// count of the contract crate, which searches the lowered text once for each term and shares no code with the
/// matcher the daemon counts with below 40 terms but the lowering.
fn holds(row: &Value, terms: &[String]) -> bool {
    let payload = &row["decision"]["payload"];
    let (Some(summary), Some(rationale)) =
        (payload["summary"].as_str(), payload["rationale"].as_str())
    else {
        return false;
    };
    portable_contract::matched_terms(terms, &format!("{summary}\n{rationale}")) > 0
}

fn median(times: &mut [Duration]) -> Duration {
    times.sort();
    times[times.len() / 2]
}

fn ms(duration: Duration) -> f64 {
    duration.as_secs_f64() * 1_000.0
}

/// The queries: a name and the query's text. [`summary`] says which rows hold their terms.
const QUERIES: [(&str, &str); 6] = [
    ("many", "manyterm"),
    ("mid", "midone midtwo midthree"),
    ("few", "fewterm"),
    ("none", "noneterm"),
    ("three", "trione tritwo trithree"),
    ("judged", "judgedterm"),
];

/// A scan bound no store of this test reaches, for every arm: the every-row scan counts each row it ranks against
/// its bound and the matching scan the rows it is served, so at the default bound a store of more rows than the
/// bound would answer `partial` on one arm and `complete` on the other.
const NO_BOUND: usize = 1 << 30;

/// The matching pages hold the rows of the plain pages that hold a term, row for row and in the same order, with
/// the plain pages' `truncated` flags; a Find through them answers what a Find through the plain pages answers, at
/// four limits; and six answers are the keys worked by hand from [`summary`] and the judged rows. The row a rejection
/// hides, the secret row and another workspace's rows hold terms and are in no answer, on either arm.
#[tokio::test]
async fn a_scan_of_the_matching_rows_answers_as_the_scan_of_every_row() {
    let count = setting("H47_ROWS", 2_048);
    let others = setting("H47_OTHER_ROWS", 512);
    let runs = setting("H47_RUNS", 2);
    let plain_only = setting("H47_PLAIN_ONLY", 0) == 1;
    assert!(
        count >= 2_048 && count.is_multiple_of(COMMIT_ROWS),
        "{count} rows"
    );
    let alpha_root = Path::new(ALPHA_ROOT);
    let daemon = Daemon::start().await;
    let seeding = Instant::now();
    rows(&daemon, ALPHA_ROOT, "alpha", count, summary).await;
    rows(&daemon, BETA_ROOT, "beta", others, foreign).await;
    // Rows of the bound workspace that the read by id judges, and rows whose stored text the candidate walk must
    // read as the gateway reads the served text: the term in the rationale alone, behind an escape and in upper
    // case, and the two halves of the term on either side of the line feed that joins summary and rationale,
    // which is no term of the text.
    let texts = |summary: &str, rationale: &str| json!({"payload": {"summary": summary, "rationale": rationale}});
    let judged = vec![
        insert_decision(
            "alpha-secret",
            "judgedterm, kept secret",
            json!({"sensitivity": "secret"}),
        ),
        insert_decision(
            "alpha-sensitive",
            "judgedterm, sensitive",
            json!({"sensitivity": "sensitive"}),
        ),
        insert_decision("alpha-doomed", "judgedterm, rejected below", json!({})),
        insert_decision(
            "alpha-rationale",
            "",
            texts("plain words", "the judgedterm of a rationale"),
        ),
        insert_decision(
            "alpha-escaped",
            "",
            texts("she said \"JUDGEDTERM\"\tand\nleft \\ it", ""),
        ),
        insert_decision(
            "alpha-split",
            "",
            texts(
                "this summary ends with judged",
                "term starts this rationale",
            ),
        ),
    ];
    daemon.commit(alpha_root, "judged", judged).await;
    let reject =
        json!({"op": "disposition", "object_id": "alpha-doomed", "event": "explicit_reject"});
    daemon
        .commit(alpha_root, "reject-doomed", vec![reject])
        .await;
    println!(
        "seeded {count} rows, {others} of another workspace and 6 judged rows in {:.1} s",
        seeding.elapsed().as_secs_f64()
    );

    if !plain_only {
        let plain = pages(&daemon, alpha_root, None).await;
        let plain_rows = served_rows(&plain);
        for (name, query) in QUERIES {
            let terms = portable_contract::query_terms(query);
            let expected: Vec<&Value> = plain_rows
                .iter()
                .copied()
                .filter(|row| holds(row, &terms))
                .collect();
            let mut counts = Vec::new();
            for (first, doubling) in [(512, true), (8_192, false), (300, false)] {
                let asking = Asking {
                    query,
                    first,
                    doubling,
                };
                let matching = pages(&daemon, alpha_root, Some(asking)).await;
                assert_eq!(
                    matching[0]["known_as_of"], plain[0]["known_as_of"],
                    "{name}"
                );
                assert_eq!(matching[0]["tip"], plain[0]["tip"], "{name}");
                let served = served_rows(&matching);
                assert_eq!(served.len(), expected.len(), "{name} from {first}");
                for (position, (served, expected)) in served.iter().zip(&expected).enumerate() {
                    assert_eq!(served, expected, "{name} from {first}, row {position}");
                }
                let most = matching
                    .iter()
                    .map(|page| page["rows"].as_array().unwrap().len())
                    .max();
                assert!(most <= Some(8_192), "{name} from {first}");
                assert!(doubling || most <= Some(first), "{name} from {first}");
                counts.push(matching.len());
            }
            println!(
                "pages of {name}: {} plain pages hold {} rows, {} of them with a term; those rows stand in \
                 {} matching pages asked as the scan asks, in {} asked whole and in {} of 300 rows",
                plain.len(),
                plain_rows.len(),
                expected.len(),
                counts[0],
                counts[1],
                counts[2]
            );
        }
    }

    let mut arms = vec![
        Arm::bound(&daemon, "every-a", false).await,
        Arm::bound(&daemon, "every-b", false).await,
    ];
    if !plain_only {
        arms.push(Arm::bound(&daemon, "matching", true).await);
    }
    for (name, query) in QUERIES {
        for limit in [1, 3, 10, 32] {
            let first = arms[0].find(query, limit).await;
            for arm in &arms[1..] {
                let other = arm.find(query, limit).await;
                assert_eq!(
                    other.answer, first.answer,
                    "{name} at limit {limit}: {} against {}",
                    arm.name, arms[0].name
                );
            }
        }
    }

    // Keys worked by hand from `summary`: the ranking orders by the terms a row holds, then the newer commit, then
    // the lower id, and the rows of one commit of 256 share its sequence.
    let newest = count - COMMIT_ROWS;
    let every_mid_term = (count - 8) / 1_000 * 1_000 + 7;
    let worked: [(&str, u32, Vec<String>); 6] = [
        ("manyterm", 10, alpha((0..10).map(|step| newest + 2 * step))),
        ("midone midtwo midthree", 1, alpha([every_mid_term])),
        ("fewterm", 10, alpha([0, 1, 2])),
        ("noneterm", 10, Vec::new()),
        (
            "trione tritwo trithree",
            3,
            alpha([newest, newest + 1, newest + 2]),
        ),
        (
            "judgedterm",
            10,
            vec![
                "alpha-escaped".to_owned(),
                "alpha-rationale".to_owned(),
                "alpha-sensitive".to_owned(),
            ],
        ),
    ];
    for (query, limit, expected) in worked {
        for arm in &arms {
            let asked = arm.find(query, limit).await;
            assert_eq!(
                keys(&asked.answer),
                (expected.clone(), true),
                "{query} at limit {limit} on {}: {}",
                arm.name,
                asked.answer
            );
        }
    }

    println!(
        "query, arm: median ms [min to max] of {runs} runs at limit 10; pages of the scan; results"
    );
    for (name, query) in QUERIES {
        let mut times: Vec<Vec<Duration>> = vec![Vec::new(); arms.len()];
        let mut pages_read = vec![0; arms.len()];
        let mut results = vec![0; arms.len()];
        for run in 0..runs {
            for offset in 0..arms.len() {
                let position = (run + offset) % arms.len();
                let asked = arms[position].find(query, 10).await;
                times[position].push(asked.took);
                pages_read[position] = asked.pages;
                results[position] = keys(&asked.answer).0.len();
            }
        }
        for (position, arm) in arms.iter().enumerate() {
            let times = &mut times[position];
            let median = median(times);
            println!(
                "{name}, {}: {:.1} [{:.1} to {:.1}]; {} pages; {} results",
                arm.name,
                ms(median),
                ms(times[0]),
                ms(times[times.len() - 1]),
                pages_read[position],
                results[position]
            );
        }
    }

    // With `H47_SHORT_DEADLINE_MS`, what each arm answers a query no row holds at that deadline: the every-row scan
    // has read pages when a deadline shorter than its scan ends it, and the matching scan's one page is one call.
    let short = setting("H47_SHORT_DEADLINE_MS", 0);
    if short > 0 {
        for arm in &arms {
            let asked = arm
                .find_within("noneterm", 10, u32::try_from(short).unwrap())
                .await;
            println!(
                "noneterm at a deadline of {short} ms, {}: {} after {:.1} ms and {} pages",
                arm.name,
                asked.answer["sources"],
                ms(asked.took),
                asked.pages
            );
        }
    }
}

/// Every behavior change has a witness: past its scan bound the every-row scan cannot vouch for a query the rows
/// it ranked do not settle, and answers `partial` with `scan_bound`; the matching scan counts against the bound the
/// rows it is served, which all hold a term, so with fewer such rows than the bound it ranks every one of them and
/// answers `complete`. The store holds 2,048 rows and the bound is 1,024: the three rows that hold `fewterm` are
/// the oldest, behind the bound, and 1,024 rows hold `manyterm`, of which a limit of 10 is settled by the newest.
#[tokio::test]
async fn past_a_scan_bound_the_matching_scan_ranks_every_row_that_holds_a_term() {
    if setting("H47_PLAIN_ONLY", 0) == 1 {
        return;
    }
    const BOUND: usize = 1_024;
    let count = 2 * BOUND;
    let daemon = Daemon::start().await;
    rows(&daemon, ALPHA_ROOT, "alpha", count, summary).await;
    let mut arms = Vec::new();
    for (name, pushed) in [("every", false), ("matching", true)] {
        let mut arm = Arm::bound(&daemon, name, pushed).await;
        arm.gateway = arm.gateway.with_scan_bound(BOUND);
        arms.push(arm);
    }
    let report = |outcome: Value| json!([outcome]);
    let partial = json!({
        "source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"
    });
    let complete = json!({"source": "memory", "outcome": "complete", "freshness": "current"});

    let every = arms[0].find("fewterm", 10).await.answer;
    assert_eq!(keys(&every).0, Vec::<String>::new(), "{every}");
    assert_eq!(every["sources"], report(partial), "{every}");
    let matching = arms[1].find("fewterm", 10).await.answer;
    assert_eq!(keys(&matching).0, alpha([0, 1, 2]), "{matching}");
    assert_eq!(matching["sources"], report(complete.clone()), "{matching}");

    // A query the newest rows settle answers the same on both, with its coverage.
    let newest = count - COMMIT_ROWS;
    for arm in &arms {
        let settled = arm.find("manyterm", 10).await.answer;
        assert_eq!(
            keys(&settled),
            (alpha((0..10).map(|step| newest + 2 * step)), true),
            "{}: {settled}",
            arm.name
        );
    }
}

/// One state: matching pages read at a snapshot hold what the plain pages read at that snapshot hold, also once the
/// store has moved. Behind the snapshot a row that holds the term is written and a row of the snapshot that holds
/// it is rejected; the pages of the snapshot, plain and matching, serve neither change, and the matching pages at
/// the tip lead with the late row and leave the rejected one out.
#[tokio::test]
async fn matching_pages_of_a_snapshot_stay_as_they_were_once_the_store_moves() {
    if setting("H47_PLAIN_ONLY", 0) == 1 {
        return;
    }
    let alpha_root = Path::new(ALPHA_ROOT);
    let daemon = Daemon::start().await;
    rows(&daemon, ALPHA_ROOT, "alpha", 2_048, summary).await;
    let asking = Asking {
        query: "manyterm",
        first: 300,
        doubling: false,
    };
    let before = pages(&daemon, alpha_root, Some(asking)).await;
    let snapshot = before[0]["known_as_of"].clone();
    let rows_before: Vec<Value> = served_rows(&before).into_iter().cloned().collect();
    assert_eq!(rows_before.len(), 1_024);
    // The rejected row stands on the second matching page of the snapshot.
    let doomed = rows_before[400]["object"]["object_id"]
        .as_str()
        .unwrap()
        .to_owned();

    let late = insert_decision(
        "alpha-late",
        "manyterm, written behind the snapshot",
        json!({}),
    );
    daemon.commit(alpha_root, "late", vec![late]).await;
    let reject = json!({"op": "disposition", "object_id": doomed, "event": "explicit_reject"});
    daemon
        .commit(alpha_root, "reject-doomed", vec![reject])
        .await;

    let pinned = pages_as_of(&daemon, alpha_root, Some(asking), Some(&snapshot)).await;
    let rows_pinned: Vec<Value> = served_rows(&pinned).into_iter().cloned().collect();
    assert_eq!(
        rows_pinned, rows_before,
        "the snapshot's matching pages moved"
    );
    let plain = pages_as_of(&daemon, alpha_root, None, Some(&snapshot)).await;
    let terms = portable_contract::query_terms(asking.query);
    let plain_rows: Vec<Value> = served_rows(&plain)
        .into_iter()
        .filter(|row| holds(row, &terms))
        .cloned()
        .collect();
    assert_eq!(rows_pinned, plain_rows);

    let tip = pages(&daemon, alpha_root, Some(asking)).await;
    let ids: Vec<&str> = served_rows(&tip)
        .into_iter()
        .map(|row| row["object"]["object_id"].as_str().unwrap())
        .collect();
    assert_eq!(ids[0], "alpha-late");
    assert_eq!(ids.len(), 1_024, "the late row in, the rejected row out");
    assert!(!ids.contains(&doomed.as_str()));
}

/// A page that hidden candidates leave exactly full is truncated. The newest commit holds 128 rows with
/// `manyterm`, one of them rejected, so a walk for a page of 127 rows ends behind that commit with 128 candidates,
/// of which the read by id serves 127: the page is at its cap with no row cut, and the rows of 895 more stand
/// behind it. A page that answered `truncated: false` there would end the scan with 127 of 1,023 rows.
#[tokio::test]
async fn a_page_that_hidden_candidates_leave_exactly_full_is_truncated() {
    if setting("H47_PLAIN_ONLY", 0) == 1 {
        return;
    }
    let alpha_root = Path::new(ALPHA_ROOT);
    let daemon = Daemon::start().await;
    rows(&daemon, ALPHA_ROOT, "alpha", 2_048, summary).await;
    let doomed = format!("alpha-{:06}", 2_048 - COMMIT_ROWS);
    let reject = json!({"op": "disposition", "object_id": doomed, "event": "explicit_reject"});
    daemon
        .commit(alpha_root, "reject-doomed", vec![reject])
        .await;

    let asking = Asking {
        query: "manyterm",
        first: 127,
        doubling: false,
    };
    let matching = pages(&daemon, alpha_root, Some(asking)).await;
    assert_eq!(matching[0]["rows"].as_array().unwrap().len(), 127);
    assert_eq!(matching[0]["truncated"], true);
    let served = served_rows(&matching);
    assert_eq!(served.len(), 1_023);
    let plain = pages(&daemon, alpha_root, None).await;
    let terms = portable_contract::query_terms(asking.query);
    let expected: Vec<&Value> = served_rows(&plain)
        .into_iter()
        .filter(|row| holds(row, &terms))
        .collect();
    assert_eq!(served, expected);
}
