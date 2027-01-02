//! Outside seat h712 (explore, fields), for the source's statement O2.7: the one search projection of a data root,
//! read as a shared multi-tenant index. Two projects of one data root stand for two organizations whose names differ,
//! as the README's sentence "So the names that two organizations choose must differ there" asks of them.
//! Each test states what organization A is answered before and behind organization B's writes under B's own names.
//! These tests are a seat's measurement on a branch of its own and belong to no ticket.

mod support;

use std::num::NonZeroUsize;
use std::path::PathBuf;

use daemon::claim_sources::{ClaimMaterializer, MaterializationEnd};
use daemon::query_route::QueryRouteLimits;
use host_runtime::RouteHandle;
use kernel::ProviderEgress;
use serde_json::{Value, json};
use support::kernel_daemon::commit_request;
use support::query_route::{Fixture, MEMORY, NOW, commit_bounds, limits, request_budget};

/// A memory of organization B's, under an object id that no record of A's has.
fn memory(id: &str, summary: &str) -> Value {
    json!({"op": "insert_decision", "spec": {
        "decision_id": format!("{id}-decision"),
        "object_id": id,
        "domain_id": MEMORY,
        "decision_kind": "PROJECT_RULES",
        "payload": {"summary": summary, "rationale": "kept"},
        "source_id": format!("{id}-lineage"),
        "source_revision": 1,
    }})
}

/// The second organization of the data root: a project root of its own, bound on the same daemon.
struct Neighbour {
    root: PathBuf,
    route: RouteHandle,
    _dir: tempfile::TempDir,
}

impl Neighbour {
    async fn bind(fixture: &Fixture, channel: u16) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("project");
        std::fs::create_dir_all(&root).unwrap();
        let route = fixture.daemon.bind_root(channel, &root).await;
        Self {
            root,
            route,
            _dir: dir,
        }
    }

    /// Commits `rows` as B's memories, at most 64 a commit, and publishes them to the claim sources.
    async fn writes(&self, fixture: &Fixture, batch: &str, rows: &[(String, String)]) {
        for (index, chunk) in rows.chunks(64).enumerate() {
            let operations = chunk.iter().map(|(id, text)| memory(id, text)).collect();
            let key = format!("{batch}-{index}");
            let answer = fixture
                .daemon
                .call_on(
                    self.route,
                    commit_request(&self.root, &key, &key, operations),
                )
                .await;
            assert_eq!(answer["state"]["kind"], "available", "{answer}");
            published(fixture);
        }
    }
}

/// Runs the claim materializer until it has reached the Kernel's tip.
fn published(fixture: &Fixture) {
    for _ in 0..4096 {
        let report = ClaimMaterializer::new(&fixture.store, ProviderEgress::LocalOnly)
            .run_episode(commit_bounds(), NOW)
            .unwrap();
        if matches!(report.end, MaterializationEnd::ReachedTarget) {
            return;
        }
    }
    panic!("the claim sources did not reach the tip");
}

/// The rows of the projection's lexical table: (original, occurrence id).
fn lexical_rows(fixture: &Fixture) -> Vec<(String, String)> {
    fixture
        .projection
        .read(|conn| {
            let mut statement =
                conn.prepare("SELECT original, occurrence_id FROM lexical ORDER BY rowid")?;
            let rows = statement
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<Result<Vec<_>, _>>()?;
            Ok(rows)
        })
        .unwrap()
}

/// What A is answered for `query`: the whole body of the route's answer.
fn asked(fixture: &Fixture, limits: &QueryRouteLimits, query: &str) -> Value {
    let (_token, budget) = request_budget(20_000);
    fixture
        .run(limits, budget.shared(), query, |_| {})
        .unwrap()
        .body
}

/// The objects of A's answer in served order, each with its lexical `raw` value.
fn served(body: &Value) -> Vec<(String, f64)> {
    body["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| {
            (
                entry["canonical"]["decision_object_id"]
                    .as_str()
                    .unwrap_or("-")
                    .to_string(),
                entry["lanes"]["lexical"]["raw"]
                    .as_f64()
                    .unwrap_or(f64::NAN),
            )
        })
        .collect()
}

fn objects(body: &Value) -> Vec<String> {
    served(body).into_iter().map(|(object, _)| object).collect()
}

/// `count` memories of B's whose text is `text` and a running number.
fn neighbours_rows(prefix: &str, text: &str, count: usize) -> Vec<(String, String)> {
    (0..count)
        .map(|n| (format!("{prefix}-{n}"), format!("{text} {n}")))
        .collect()
}

/// Organization A's memories in every test: plain lower-case words, so a row's tokens are its words.
const A_ROWS: [(&str, &str, &str); 3] = [
    (
        "a-one",
        "PROJECT_RULES",
        "quartz ledger entries stay append only",
    ),
    (
        "a-two",
        "PROJECT_RULES",
        "basalt ledger entries stay append only",
    ),
    (
        "a-three",
        "PROJECT_RULES",
        "basalt vault entries stay append only",
    ),
];

/// Mechanism 1, order: bm25's row count and term counts are the table's, so B's memories that hold `quartz`
/// change which of A's unchanged records is served first for A's unchanged question.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_neighbours_writes_leave_the_order_of_ones_own_ranked_answer() {
    let mut fixture = Fixture::build_with(&A_ROWS).await;
    let before = asked(&fixture, &limits(), "quartz basalt");
    let neighbour = Neighbour::bind(&fixture, 9).await;
    neighbour
        .writes(
            &fixture,
            "b",
            &neighbours_rows("b-quartz", "quartz mine shift plan", 3),
        )
        .await;
    fixture.rebuild_projection();
    let after = asked(&fixture, &limits(), "quartz basalt");
    println!("RESULT order before {:?}", served(&before));
    println!("RESULT order after  {:?}", served(&after));
    assert!(
        objects(&after)
            .iter()
            .all(|object| object.starts_with("a-")),
        "A is served nothing of B's"
    );
    assert_eq!(
        objects(&before),
        objects(&after),
        "B's writes under its own names changed the order of A's own records"
    );
    fixture.daemon.shutdown().await;
}

/// Mechanism 1, values: memories of B's that hold none of A's words still change every `raw` value of A's answer,
/// since the table's row count and average length moved.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_neighbours_writes_leave_ones_own_answer_byte_equal() {
    let mut fixture = Fixture::build_with(&A_ROWS).await;
    let before = asked(&fixture, &limits(), "quartz basalt");
    let neighbour = Neighbour::bind(&fixture, 9).await;
    neighbour
        .writes(
            &fixture,
            "b",
            &neighbours_rows("b-other", "granite survey of the north face", 3),
        )
        .await;
    fixture.rebuild_projection();
    let after = asked(&fixture, &limits(), "quartz basalt");
    println!("RESULT values before {:?}", served(&before));
    println!("RESULT values after  {:?}", served(&after));
    assert_eq!(
        serde_json::to_string(&before).unwrap(),
        serde_json::to_string(&after).unwrap(),
        "B's writes, which hold none of A's words, changed A's answer"
    );
    fixture.daemon.shutdown().await;
}

/// bm25 as SQLite's FTS5 computes it for one phrase that a row of `tokens` tokens holds once:
/// `raw = -idf * 2.2 / (1.3 + 0.9 * tokens / average)`, `idf = ln((rows - hits + 0.5) / (hits + 0.5))`.
fn idf_of(raw: f64, tokens: f64, average: f64) -> f64 {
    -raw * (1.3 + 0.9 * tokens / average) / 2.2
}

/// What A reads off its own answer: the rows of the whole table, their average length, and the rows of the whole
/// table that hold `quartz`. A knows its own texts and that four of its rows hold its made-up word `zircon`.
fn read_off(body: &Value) -> (f64, f64, f64) {
    let raw_of = |object: &str| {
        served(body)
            .into_iter()
            .find(|(served, _)| served == object)
            .unwrap_or_else(|| panic!("{object} is not in {body}"))
            .1
    };
    let (short, long, probe) = (
        raw_of("a-cal-short"),
        raw_of("a-cal-long"),
        raw_of("a-probe"),
    );
    let (short_tokens, long_tokens, probe_tokens) = (2.0, 11.0, 6.0);
    let ratio = short / long;
    let average = 0.9 * (long_tokens - ratio * short_tokens) / (1.3 * (ratio - 1.0));
    let own_hits = 4.0;
    let rows = own_hits - 0.5 + (own_hits + 0.5) * idf_of(short, short_tokens, average).exp();
    let grown = idf_of(probe, probe_tokens, average).exp();
    let hits = (rows + 0.5 - 0.5 * grown) / (1.0 + grown);
    (rows, average, hits)
}

/// Mechanism 1, a count: from the `raw` values of its own three records A reads how many rows the data root holds
/// in all and how many of them hold a word of A's choosing, and so how many of B's do.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_rows_of_a_neighbour_that_hold_a_word_are_read_off_ones_own_answer() {
    let mut fixture = Fixture::build_with(&[
        ("a-cal-short", "PROJECT_RULES", "zircon rule"),
        (
            "a-cal-long",
            "PROJECT_RULES",
            "zircon entries stay append only for every ledger in the vault",
        ),
        (
            "a-probe",
            "PROJECT_RULES",
            "quartz ledger entries stay append only",
        ),
    ])
    .await;
    let neighbour = Neighbour::bind(&fixture, 9).await;
    let mut written = 0;
    for (step, more) in [0usize, 1, 1, 3, 20].into_iter().enumerate() {
        let rows: Vec<(String, String)> = (written..written + more)
            .map(|n| {
                (
                    format!("b-quartz-{n}"),
                    format!("quartz mine shift plan {n}"),
                )
            })
            .collect();
        neighbour.writes(&fixture, &format!("b{step}"), &rows).await;
        // Beside them B keeps twice as many memories without the word.
        let others: Vec<(String, String)> = (written..written + 2 * more)
            .map(|n| {
                (
                    format!("b-other-{step}-{n}"),
                    format!("granite survey of the north face {n}"),
                )
            })
            .collect();
        neighbour
            .writes(&fixture, &format!("o{step}"), &others)
            .await;
        written += more;
        fixture.rebuild_projection();
        let table = lexical_rows(&fixture);
        let held = table
            .iter()
            .filter(|(original, _)| original.split(' ').any(|word| word == "quartz"))
            .count();
        let body = asked(&fixture, &limits(), "zircon quartz");
        let (rows, average, hits) = read_off(&body);
        println!(
            "RESULT count step {step}: B wrote {written} memories with the word; the table holds {} rows, {held} with \
             the word, 2 of them A's; A reads rows={rows:.3} average={average:.3} hits={hits:.3}, so B's rows with \
             the word = {}",
            table.len(),
            hits.round() as i64 - 2
        );
        assert_eq!(
            rows.round() as usize,
            table.len(),
            "the rows of the whole data root"
        );
        assert_eq!(
            hits.round() as usize,
            held,
            "the rows of the whole data root that hold the word"
        );
    }
    fixture.daemon.shutdown().await;
}

fn lexical_lane(body: &Value) -> String {
    body["lanes"]["lexical"].to_string()
}

/// Mechanism 3, a threshold: a probe is ranked while at most `lexical_qualifying_matches` rows of the whole table
/// hold its word. The bound is 8 here and 10,000 in production; A holds four such rows throughout.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_neighbours_rows_leave_ones_lexical_lane_complete() {
    let mut fixture = Fixture::build_with(&A_ROWS).await;
    let mut limits = limits();
    limits.lexical_qualifying_matches = NonZeroUsize::new(8).unwrap();
    let before = asked(&fixture, &limits, "ledger");
    let neighbour = Neighbour::bind(&fixture, 9).await;
    neighbour
        .writes(
            &fixture,
            "b",
            &neighbours_rows("b-ledger", "ledger of the mine", 3),
        )
        .await;
    fixture.rebuild_projection();
    let after = asked(&fixture, &limits, "ledger");
    println!(
        "RESULT threshold before {} {:?}",
        lexical_lane(&before),
        served(&before)
    );
    println!(
        "RESULT threshold after  {} {:?}",
        lexical_lane(&after),
        served(&after)
    );
    assert_eq!(
        lexical_lane(&before),
        lexical_lane(&after),
        "B's rows that hold A's word changed what A's lexical lane reports"
    );
    assert_eq!(
        objects(&before),
        objects(&after),
        "and the order of A's own records"
    );
    fixture.daemon.shutdown().await;
}

/// Mechanism 2, the cut: a request keeps the `lexical_scan_rows` best matches of the whole table and asks the
/// Kernel only then which of them A may see. The bound is 8 here and 4,096 in production.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_neighbours_rows_leave_ones_own_record_in_the_answer() {
    let mut fixture = Fixture::build_with(&A_ROWS).await;
    let mut limits = limits();
    limits.lexical_scan_rows = NonZeroUsize::new(8).unwrap();
    let before = asked(&fixture, &limits, "quartz");
    let neighbour = Neighbour::bind(&fixture, 9).await;
    neighbour
        .writes(&fixture, "b", &neighbours_rows("b-quartz", "quartz", 4))
        .await;
    fixture.rebuild_projection();
    let after = asked(&fixture, &limits, "quartz");
    println!(
        "RESULT cut before {} {:?}",
        lexical_lane(&before),
        served(&before)
    );
    println!(
        "RESULT cut after  {} {:?}",
        lexical_lane(&after),
        served(&after)
    );
    assert_eq!(
        objects(&before),
        objects(&after),
        "B's eight rows took the places of A's own record, which holds the word A asked for"
    );
    assert_eq!(lexical_lane(&before), lexical_lane(&after));
    fixture.daemon.shutdown().await;
}

/// The arrangement the README prescribes: a data root each. B's root holds B's memories under the same object ids
/// as A's, and A's answer is byte-equal before and behind them.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn with_a_data_root_each_a_neighbours_writes_change_nothing() {
    let fixture = Fixture::build_with(&A_ROWS).await;
    let mut limits = limits();
    limits.lexical_scan_rows = NonZeroUsize::new(8).unwrap();
    limits.lexical_qualifying_matches = NonZeroUsize::new(8).unwrap();
    let questions = ["quartz basalt", "ledger", "quartz"];
    let before: Vec<String> = questions
        .iter()
        .map(|question| serde_json::to_string(&asked(&fixture, &limits, question)).unwrap())
        .collect();
    // B's own root: the same three object ids as A's, with B's texts, and forty more that hold A's words.
    let mut other = Fixture::build_with(&[
        ("a-one", "PROJECT_RULES", "quartz"),
        ("a-two", "PROJECT_RULES", "ledger of the mine"),
        ("a-three", "PROJECT_RULES", "quartz mine shift plan"),
    ])
    .await;
    let neighbour = Neighbour::bind(&other, 9).await;
    neighbour
        .writes(
            &other,
            "b",
            &neighbours_rows("b-quartz", "quartz ledger", 40),
        )
        .await;
    other.rebuild_projection();
    let after: Vec<String> = questions
        .iter()
        .map(|question| serde_json::to_string(&asked(&fixture, &limits, question)).unwrap())
        .collect();
    println!(
        "RESULT root-each bytes before {:?}",
        before.iter().map(String::len).collect::<Vec<_>>()
    );
    println!(
        "RESULT root-each bytes after  {:?}",
        after.iter().map(String::len).collect::<Vec<_>>()
    );
    assert_eq!(before, after);
    other.daemon.shutdown().await;
    fixture.daemon.shutdown().await;
}
