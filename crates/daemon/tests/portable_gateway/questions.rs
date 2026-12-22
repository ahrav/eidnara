//! A measurement, and no test of the tree: the repository's set of project memories and of questions a developer asks
//! in other words (`packages/e2e-tests/tests/fixture-production-search.test.ts`, read at run time) through the
//! gateway's Find on the fixture daemon. Both tests are ignored and run by name, and neither asserts a figure.
//!
//! `the_question_set_through_find` writes the set's memories in the fixture's order, one commit each, and asks every
//! question at the fixture's limit of 10. It prints where the memory that answers a question stands among the
//! results, and the pages, rows and bytes a Find's scan is served, for the build's scan and for a seam double that
//! drops the scan's ask and so is served every row, as the scan of the default branch is.
//!
//! `the_question_set_at_scale` writes the set's memories many times over and times each question's Find twice a
//! round, so the spread of one build against itself stands beside each figure. Run it with `--release` and with
//! `EIDNARA_DIRECT_HOST_FIXTURE_BIN` naming a release build of the `direct_host_fixture` example: the test support
//! builds that example in debug otherwise, also under `cargo test --release`.
//!
//! The build under measurement is the tree's own. To compare two term rules, run the tests at each commit.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use portable_contract::FindRequest;
use portable_gateway::{CallFailed, Daemon as Seam, Gateway, Route, Rows, Unreachable, Wire};
use serde_json::{Value, json};

use super::{
    ALPHA_ROOT, Daemon, after_last, bind_request, decoded, find, handle_of, insert_decision, start,
};

const SET: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../packages/e2e-tests/tests/fixture-production-search.test.ts"
);

/// The fixture's limit.
const LIMIT: u32 = 10;

/// The time limit of each call to the daemon here: the gateway's clock stands still, so no deadline cuts a Find.
const CALL_LIMIT: Duration = Duration::from_secs(600);

/// The lines of the array literal that `open` starts in the set's file, each without its closing comma.
fn block(text: &str, open: &str) -> Vec<String> {
    let start = text.find(open).unwrap_or_else(|| panic!("no {open}")) + open.len();
    let rest = &text[start..];
    let end = rest.find("\n];").expect("the array ends");
    rest[..end]
        .lines()
        .map(|line| line.trim().trim_end_matches(',').to_owned())
        .filter(|line| !line.is_empty())
        .collect()
}

/// The set's memories, and each question with the index of the memory that answers it.
fn set() -> (Vec<String>, Vec<(String, usize)>) {
    let text = std::fs::read_to_string(SET).expect("the set's file reads");
    let memories = block(&text, "const MEMORIES: readonly string[] = [")
        .iter()
        .map(|line| serde_json::from_str(line).expect("a memory"))
        .collect();
    let questions = block(
        &text,
        "const QUESTIONS: readonly (readonly [string, number])[] = [",
    )
    .iter()
    .map(|line| serde_json::from_str(line).expect("a question"))
    .collect();
    (memories, questions)
}

/// A count the environment names, or `default`.
fn number(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .map_or(default, |value| value.parse().expect("a count"))
}

/// What the scans through one seam were served: pages, body bytes, and rows, which are counted only while
/// `count_rows` is set, since counting them decodes each page once more.
#[derive(Default)]
struct Served {
    pages: AtomicUsize,
    rows: AtomicUsize,
    bytes: AtomicUsize,
    count_rows: AtomicBool,
}

/// The fixture daemon's seam. With `every_row` it drops a scan's ask and answers a truncated page's `next` from its
/// last row, so the scan is served every row of the surface; else it sends what the scan asks for.
struct Arm {
    wire: Wire,
    every_row: bool,
    served: Arc<Served>,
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
        let scan = !matches!(rows, Rows::Objects { .. });
        let body = if self.every_row && scan {
            let rows = match rows {
                Rows::Tip(_) => Rows::Tip(None),
                Rows::Next(next, _) => Rows::Next(next, None),
                objects @ Rows::Objects { .. } => objects,
            };
            let body = self.wire.read(route, rows, CALL_LIMIT).await?;
            let mut page: Value = serde_json::from_slice(&body).unwrap();
            if page["truncated"] == true {
                page["next"] = after_last(page["rows"].as_array().unwrap());
            }
            serde_json::to_vec(&page).unwrap()
        } else {
            self.wire.read(route, rows, CALL_LIMIT).await?
        };
        if scan {
            self.served.pages.fetch_add(1, Ordering::Relaxed);
            self.served.bytes.fetch_add(body.len(), Ordering::Relaxed);
            if self.served.count_rows.load(Ordering::Relaxed) {
                let page: Value = serde_json::from_slice(&body).unwrap();
                let rows = page["rows"].as_array().map_or(0, Vec::len);
                self.served.rows.fetch_add(rows, Ordering::Relaxed);
            }
        }
        Ok(body)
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

/// A gateway bound to `ws-alpha` through an [`Arm`], with the default scan bound and a clock that stands still.
struct Asker {
    gateway: Gateway<Arm>,
    handle: String,
    served: Arc<Served>,
}

impl Asker {
    async fn bound(daemon: &Daemon, every_row: bool) -> Self {
        let served = Arc::<Served>::default();
        let seam = Arm {
            wire: Wire::at(&daemon.fixture.connection_file()),
            every_row,
            served: Arc::clone(&served),
        };
        let mut gateway = Gateway::with_daemon(daemon.config(), seam).with_clock(start);
        let request = bind_request("b-1", &[1], "ws-alpha", "p-1");
        let handle = handle_of(&gateway.bind(&request).await);
        Self {
            gateway,
            handle,
            served,
        }
    }

    /// The answer of a Find for `question` at the fixture's limit, which must be `complete`.
    async fn find(&self, question: &str) -> Value {
        let request = FindRequest {
            request_id: "f-1".to_owned(),
            handle: self.handle.clone(),
            query: question.to_owned(),
            sources: vec!["memory".to_owned()],
            limit: LIMIT,
            deadline_ms: 5_000,
            candidates: None,
        };
        let answer = decoded(&find(&self.gateway, &request).await);
        assert_eq!(answer["sources"][0]["outcome"], "complete", "{answer}");
        answer
    }

    /// The pages, rows and bytes served since the last call, for each of `finds` Finds.
    fn per_find(&self, finds: usize) -> (f64, f64, f64) {
        let take = |count: &AtomicUsize| count.swap(0, Ordering::Relaxed) as f64 / finds as f64;
        (
            take(&self.served.pages),
            take(&self.served.rows),
            take(&self.served.bytes),
        )
    }
}

/// The object id of the memory `index`, which is its key.
fn key(index: usize) -> String {
    format!("alpha-{index:06}")
}

/// The rows of a store: how many of the set's memories a row's text holds, and how many observation rows of the
/// memory domain stand beside each memory.
#[derive(Clone, Copy)]
struct Shape {
    join: usize,
    observations: usize,
}

impl Shape {
    /// The set as the fixture writes it: one memory a row, an empty rationale, no observation.
    const AS_WRITTEN: Self = Self {
        join: 1,
        observations: 0,
    };

    /// The shape `QUESTIONS_JOIN` and `QUESTIONS_OBSERVATIONS` name, or [`Shape::AS_WRITTEN`] where neither is given.
    fn named() -> Self {
        Self {
            join: number("QUESTIONS_JOIN", 1),
            observations: number("QUESTIONS_OBSERVATIONS", 0),
        }
    }
}

/// Writes `count` memories in `ws-alpha`, at most `per_commit` operations to a commit: the memory `index` holds the
/// set's memory `index % memories.len()` as its summary. Its rationale is empty, as the memory tool writes one,
/// unless the shape joins more than one memory: it then holds the set's next memories, so a row's text is that many
/// of them, and the set's memory stands in that many rows. Each observation row holds the memory's own text.
async fn store(
    daemon: &Daemon,
    memories: &[String],
    count: usize,
    per_commit: usize,
    shape: Shape,
) {
    let Shape { join, observations } = shape;
    let per_commit = (per_commit / (1 + observations)).max(1);
    let of = |index: usize| memories[index % memories.len()].as_str();
    for first in (0..count).step_by(per_commit) {
        let mut operations = Vec::new();
        for index in first..count.min(first + per_commit) {
            let rationale: Vec<&str> = (1..join).map(|next| of(index + next)).collect();
            let payload = json!({"summary": of(index), "rationale": rationale.join(" ")});
            operations.push(insert_decision(
                &key(index),
                of(index),
                json!({"payload": payload}),
            ));
            for nth in 0..observations {
                operations.push(json!({"op": "insert_observation", "spec": {
                    "observation_id": format!("observation-{index}-{nth}"),
                    "object_id": format!("observed-{index}-{nth}"),
                    "domain_id": "memory",
                    "observation_kind": "code_present",
                    "payload": {"summary": of(index), "classification": "code_present"},
                    "observed_at": 1,
                    "dependencies": [],
                    "source_id": "eidnara_memory",
                    "source_revision": 1,
                }}));
            }
        }
        let name = format!("memories-{first}");
        daemon
            .commit(Path::new(ALPHA_ROOT), &name, operations)
            .await;
    }
}

/// The share of `places`, each a wanted memory's place among the results from 1 or none, within the first `k`.
fn share(places: &[Option<usize>], k: usize) -> f64 {
    let within = places
        .iter()
        .filter(|place| place.is_some_and(|place| place <= k));
    within.count() as f64 / places.len() as f64
}

/// The set through the gateway: the memories in the fixture's order, one commit each, and every question at the
/// fixture's limit, through the build's scan and through the seam double that drops the scan's ask.
#[tokio::test]
#[ignore = "a measurement of the question set through Find: run by name with --ignored --nocapture"]
async fn the_question_set_through_find() {
    let (memories, questions) = set();
    let daemon = Daemon::start().await;
    store(&daemon, &memories, memories.len(), 1, Shape::AS_WRITTEN).await;
    let every_row = Asker::bound(&daemon, true).await;
    let asking = Asker::bound(&daemon, false).await;
    println!(
        "set: {} memories, {} questions, limit {LIMIT}",
        memories.len(),
        questions.len()
    );
    println!(
        "{:<28} {:>5} {:>5} {:>5} {:>8} {:>7} {:>7} {:>9}",
        "scan", "r@1", "r@5", "r@10", "results", "pages", "rows", "bytes"
    );
    for (name, asker) in [
        ("the scan's ask dropped", &every_row),
        ("the build's scan", &asking),
    ] {
        asker.served.count_rows.store(true, Ordering::Relaxed);
        let mut places = Vec::new();
        let mut results = 0;
        for (question, target) in &questions {
            let answer = asker.find(question).await;
            let found = answer["results"].as_array().unwrap();
            results += found.len();
            let wanted = key(*target);
            let place = found.iter().position(|result| result["key"] == wanted);
            places.push(place.map(|at| at + 1));
        }
        let (pages, rows, bytes) = asker.per_find(questions.len());
        println!(
            "{name:<28} {:>5.3} {:>5.3} {:>5.3} {:>8.2} {pages:>7.2} {rows:>7.2} {bytes:>9.0}",
            share(&places, 1),
            share(&places, 5),
            share(&places, 10),
            results as f64 / questions.len() as f64,
        );
    }
}

/// The set's memories `QUESTIONS_COPIES` times over (100 unless given), in rows of the shape [`Shape::named`]
/// reads from the environment, and each question timed at the fixture's
/// limit for `QUESTIONS_ROUNDS` rounds (5 unless given), twice a round: the second run of a round states the spread
/// of one build against itself. It prints what a Find's scan is served, through the build's scan and through the
/// double that drops its ask, then the median, fastest and slowest Find, each round's total, and the Finds that took
/// no longer than 500, 1,000 and 2,000 ms, with no deadline cutting any.
#[tokio::test]
#[ignore = "a measurement of the question set through Find: run by name with --release --ignored --nocapture"]
async fn the_question_set_at_scale() {
    let copies = number("QUESTIONS_COPIES", 100);
    let rounds = number("QUESTIONS_ROUNDS", 5);
    let (memories, questions) = set();
    let count = memories.len() * copies;
    let daemon = Daemon::start().await;
    let began = Instant::now();
    store(&daemon, &memories, count, 240, Shape::named()).await;
    println!(
        "store: {count} memories in {:.1} s; {} questions at limit {LIMIT}; {rounds} rounds",
        began.elapsed().as_secs_f64(),
        questions.len()
    );

    // Untimed: what each scan is served, which also reads every page once before a Find is timed.
    let every_row = Asker::bound(&daemon, true).await;
    let asking = Asker::bound(&daemon, false).await;
    println!(
        "{:<28} {:>8} {:>10} {:>12}",
        "scan", "pages", "rows", "bytes"
    );
    for (name, asker) in [
        ("the scan's ask dropped", &every_row),
        ("the build's scan", &asking),
    ] {
        asker.served.count_rows.store(true, Ordering::Relaxed);
        for (question, _) in &questions {
            asker.find(question).await;
        }
        let (pages, rows, bytes) = asker.per_find(questions.len());
        println!("{name:<28} {pages:>8.2} {rows:>10.1} {bytes:>12.0}");
        asker.served.count_rows.store(false, Ordering::Relaxed);
    }

    let arms = ["the build's scan", "the same again"];
    let mut finds: [Vec<Duration>; 2] = Default::default();
    let mut totals: [Vec<String>; 2] = Default::default();
    for _ in 0..rounds {
        for arm in 0..arms.len() {
            let mut total = Duration::ZERO;
            for (question, _) in &questions {
                let began = Instant::now();
                asking.find(question).await;
                let took = began.elapsed();
                finds[arm].push(took);
                total += took;
            }
            totals[arm].push(format!("{:.0}", total.as_secs_f64() * 1e3));
        }
    }
    let ms = |time: &Duration| time.as_secs_f64() * 1e3;
    for (arm, name) in arms.iter().enumerate() {
        let times = &mut finds[arm];
        times.sort();
        let within = |limit_ms: u64| {
            let limit = Duration::from_millis(limit_ms);
            times.iter().filter(|took| **took <= limit).count()
        };
        println!(
            "{name}: median Find {:.2} ms, fastest {:.2} ms, slowest {:.2} ms; the {} questions together, ms, round \
             by round: {}; of {} Finds, {} took 500 ms or less, {} took 1,000 ms or less, {} took 2,000 ms or less",
            ms(&times[times.len() / 2]),
            ms(&times[0]),
            ms(&times[times.len() - 1]),
            questions.len(),
            totals[arm].join(" "),
            times.len(),
            within(500),
            within(1_000),
            within(2_000),
        );
    }
}
