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
    /// B's project as the Kernel names it, read from B's own route.
    async fn scope(&self, fixture: &Fixture) -> kernel::ProjectScope {
        let read = fixture
            .daemon
            .call_on(
                self.route,
                json!({
                    "method": "kernel.read",
                    "session_id": support::kernel_daemon::SESSION,
                    "project_root": self.root.to_str().unwrap(),
                    "surface": "explicit_search",
                    "as_of": null,
                    "gated": false,
                }),
            )
            .await;
        let scope = read["rows"][0]["scope_id"].as_str().unwrap().to_string();
        kernel::ProjectScope::new(scope.strip_prefix("project:").unwrap()).unwrap()
    }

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

/// A projection built anew from all the Kernel holds, under bounds wide enough for tens of thousands of rows.
/// The fixture's own `rebuild_projection` stops at 1,024 rows.
fn rebuild_wide(fixture: &mut Fixture) -> tempfile::TempDir {
    use kernel::{SourceHoldAdmission, SourceHoldBinding, SourceHoldBounds, SourcePageBounds};
    use retrieval::batch::{
        BatchBounds, MutationIdentity, batch_from_rows, register_generation, row_identities,
    };
    use std::num::NonZeroU64;
    use support::query_route::{
        CONSUMER, DAY_MS, GENERATION, POLICY, generation, projection_identity,
    };

    published(fixture);
    let wide = NonZeroUsize::new(1 << 24).unwrap();
    let wide_bytes = NonZeroU64::new(1 << 32).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let projection = daemon::search_projection::SearchProjection::open(dir.path()).unwrap();
    projection
        .write(|conn| {
            retrieval::install_identity(
                conn,
                &projection_identity(&fixture.kernel_incarnation),
                1,
            )?;
            register_generation(conn, &generation(), 1).map(|_| ())
        })
        .unwrap();
    let binding = SourceHoldBinding {
        consumer_id: CONSUMER.to_string(),
        lease_epoch: fixture.store.lease_epoch(),
        source_policy_version: POLICY.to_string(),
    };
    let hold = fixture
        .store
        .capture_source_hold(
            &binding,
            SourceHoldBounds {
                max_descriptor_rows: wide,
                admission: SourceHoldAdmission {
                    max_references: wide,
                    max_encoded_bytes: wide_bytes,
                },
                expiry_ms: NonZeroU64::new((20 * DAY_MS) as u64).unwrap(),
            },
        )
        .unwrap();
    let mut rows = Vec::new();
    let mut cursor = None;
    loop {
        let page = fixture
            .store
            .export_source_page(
                &binding,
                &hold.hold_id,
                hold.captured_at,
                kernel::ExportWindow::Snapshot,
                cursor.as_ref(),
                SourcePageBounds {
                    max_rows: NonZeroUsize::new(4096).unwrap(),
                    max_encoded_bytes: wide_bytes,
                    max_decoded_bytes: wide_bytes,
                    max_row_bytes: NonZeroU64::new(1 << 16).unwrap(),
                },
            )
            .unwrap();
        rows.extend(page.rows);
        match page.next {
            Some(next) => cursor = Some(next),
            None => break,
        }
    }
    let identities = row_identities(&rows);
    let batch = batch_from_rows(
        &rows,
        &identities,
        MutationIdentity {
            kernel_incarnation_id: fixture.kernel_incarnation.clone(),
            hold_id: hold.hold_id.clone(),
            snapshot_commit_seq: hold.snapshot,
            through_commit_seq: hold.snapshot,
        },
        Some(GENERATION),
    )
    .unwrap();
    projection
        .apply_batch(
            &batch,
            BatchBounds {
                persist: retrieval::PersistBounds {
                    max_records: wide,
                    max_payload_bytes: NonZeroUsize::new(1 << 30).unwrap(),
                    max_tuple_bytes: NonZeroUsize::new(2048).unwrap(),
                },
                max_source_bytes: NonZeroUsize::new(1 << 30).unwrap(),
                max_local_mutations: wide,
                max_pending: wide,
            },
            2,
        )
        .unwrap();
    fixture
        .store
        .release_source_hold(&binding, &hold.hold_id, hold.captured_at)
        .unwrap();
    fixture.projection = projection;
    dir
}

/// The fixture's limits with the lexical lane's bounds as production has them.
fn production_lexical_limits() -> QueryRouteLimits {
    let production = QueryRouteLimits::production();
    let mut limits = limits();
    limits.lexical_scan_rows = production.lexical_scan_rows;
    limits.lexical_accepted = production.lexical_accepted;
    limits.lexical_qualifying_matches = production.lexical_qualifying_matches;
    limits.lexical_rank_budget = production.lexical_rank_budget;
    limits.validation_batch = production.validation_batch;
    limits.fused_union = production.fused_union;
    limits.result_rows = production.result_rows;
    limits.response_bytes = production.response_bytes;
    limits
}

/// Mechanisms 2 and 3 at production's bounds (4,096 kept matches, 10,000 qualifying matches): how many of A's six
/// rows that hold `deploy` A is served as B's memories with the word grow. Each memory of B's gives two rows.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn at_production_bounds_a_neighbours_rows_decide_what_one_finds_of_ones_own() {
    let mut fixture = Fixture::build_with(&[
        (
            "a-d1",
            "PROJECT_RULES",
            "deploy only behind a green build of the main branch",
        ),
        (
            "a-d2",
            "PROJECT_RULES",
            "deploy notes go to the release channel first",
        ),
        (
            "a-d3",
            "PROJECT_RULES",
            "never deploy on a friday afternoon without the release owner",
        ),
    ])
    .await;
    let limits = production_lexical_limits();
    let neighbour = Neighbour::bind(&fixture, 9).await;
    let mut written = 0usize;
    let mut seen = Vec::new();
    let mut dirs = Vec::new();
    let steps: Vec<usize> = std::env::var("H712_STEPS")
        .ok()
        .map(|steps| steps.split(',').map(|step| step.parse().unwrap()).collect())
        .unwrap_or_else(|| vec![0, 2045, 2046, 2047, 2048, 4997, 4998]);
    for target in steps {
        let started = std::time::Instant::now();
        let rows: Vec<(String, String)> = (written..target)
            .map(|n| (format!("b-deploy-{n}"), format!("deploy {n}")))
            .collect();
        neighbour
            .writes(&fixture, &format!("b{target}"), &rows)
            .await;
        written = target;
        dirs.push(rebuild_wide(&mut fixture));
        let built = started.elapsed();
        let table = lexical_rows(&fixture);
        let held = table
            .iter()
            .filter(|(original, _)| original.split(' ').any(|word| word == "deploy"))
            .count();
        let mut times = Vec::new();
        let mut body = Value::Null;
        for _ in 0..5 {
            let asked_at = std::time::Instant::now();
            body = asked(&fixture, &limits, "deploy");
            times.push(asked_at.elapsed());
        }
        times.sort();
        let took = format!(
            "{:.1?}/{:.1?}/{:.1?} (least/median/most of 5)",
            times[0], times[2], times[4]
        );
        let own = objects(&body);
        println!(
            "RESULT production: B's memories with the word {written}; table rows {}; rows with the word {held} (6 are \
             A's); A is served {} of its 6 rows {:?}; lane {}; degraded {}; build {:.1?}, question {}",
            table.len(),
            own.len(),
            own,
            lexical_lane(&body),
            body["degraded"],
            built,
            took
        );
        assert!(
            own.iter().all(|object| object.starts_with("a-")),
            "A is served nothing of B's"
        );
        seen.push((written, own.len(), lexical_lane(&body)));
    }
    let alone = &seen[0];
    for (written, own, lane) in &seen {
        assert_eq!(
            (own, lane),
            (&alone.1, &alone.2),
            "with {written} memories of B's that hold the word, A's answer is not the one A had alone"
        );
    }
    fixture.daemon.shutdown().await;
}

/// What the project `project` is answered for `query` with the dense lane ready.
fn asked_dense(
    fixture: &Fixture,
    project: &kernel::ProjectScope,
    limits: &QueryRouteLimits,
    query: &str,
) -> Value {
    use daemon::query_route::{DenseLane, ExactAuthority, ExhaustiveProducer, execute};
    use support::query_route::{GENERATION, NOW_MS, query_vector};
    let producer = ExhaustiveProducer {
        limits: limits.dense.unwrap(),
    };
    let (_token, budget) = request_budget(20_000);
    let vector = query_vector();
    execute(
        &fixture.projection,
        &fixture.store,
        retrieval::eligibility::Authority {
            project,
            destination: kernel::ArtifactDestination::Local,
        },
        ExactAuthority::NOT_SOUGHT,
        limits,
        budget.shared(),
        query,
        DenseLane::Ready {
            query: &vector,
            generation_id: GENERATION,
            producer: &producer,
        },
        NOW_MS,
        |_| {},
    )
    .unwrap()
    .body
}

/// Gives every row a vector: B's rows the question's own vector, A's record one close to it, every other row the
/// fixture's vector of its identifier.
fn vectors(fixture: &Fixture) {
    use support::query_route::{query_vector, unit, vector_for};
    let texts: std::collections::HashMap<String, String> = lexical_rows(fixture)
        .into_iter()
        .map(|(original, id)| (id, original))
        .collect();
    fixture.store_vectors(|id| match texts.get(id).map(String::as_str) {
        Some(text) if text.starts_with("granite") => query_vector(),
        Some("quartz ledger entries stay append only") => {
            unit([0.9, 0.1, 0.6, 0.2, 0.3, 0.7, 0.1, 0.0])
        }
        _ => vector_for(id),
    });
}

/// Mechanism 2 on the dense lane: the lane takes the `k` nearest vectors of the whole table (8 here, 64 in
/// production). A asks a question that no word of its records holds, so the dense lane alone answers.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_neighbours_vectors_leave_ones_own_record_in_the_dense_answer() {
    let mut fixture = Fixture::build_with(&[(
        "a-one",
        "PROJECT_RULES",
        "quartz ledger entries stay append only",
    )])
    .await;
    let mut limits = limits();
    limits.dense = Some(support::query_route::dense_limits(8));
    vectors(&fixture);
    let before = asked_dense(&fixture, &fixture.project, &limits, "mineral bookkeeping");
    let neighbour = Neighbour::bind(&fixture, 9).await;
    neighbour
        .writes(
            &fixture,
            "b",
            &neighbours_rows("b-granite", "granite survey of the north face", 4),
        )
        .await;
    fixture.rebuild_projection();
    vectors(&fixture);
    let after = asked_dense(&fixture, &fixture.project, &limits, "mineral bookkeeping");
    // The control: asked as B, the same question is answered B's eight rows, so they are the nearest of the table.
    let as_b = asked_dense(
        &fixture,
        &neighbour.scope(&fixture).await,
        &limits,
        "mineral bookkeeping",
    );
    println!("RESULT dense asked as B {:?}", objects(&as_b));
    assert_eq!(objects(&as_b).len(), 8);
    assert!(
        objects(&as_b)
            .iter()
            .all(|object| object.starts_with("b-granite"))
    );
    let lane = |body: &Value| body["lanes"]["dense"].to_string();
    println!(
        "RESULT dense before {} {:?}",
        lane(&before),
        objects(&before)
    );
    println!("RESULT dense after  {} {:?}", lane(&after), objects(&after));
    assert_eq!(
        objects(&before),
        objects(&after),
        "B's eight nearer vectors took the places of A's records in the dense lane"
    );
    fixture.daemon.shutdown().await;
}

/// Mechanism 1 by order alone, as a person at the search tool sees it, with no `raw` value read: A keeps a ladder
/// of made-up words, the k-th in k memories of its own, all rows of one length, and asks one question a rung. The
/// record with the word A wants to know about stands ahead of a rung's rows only where fewer rows of the whole
/// table hold that word than hold the rung's, so the rung at which the order turns gives B's count.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_memories_of_a_neighbour_that_hold_a_word_are_read_off_the_order_alone() {
    let rungs = [
        "ardent", "brisk", "cobalt", "dusky", "ember", "fjord", "glade", "hazel",
    ];
    let mut own: Vec<(String, String)> = vec![(
        "a-quartz".to_string(),
        "quartz alpha beta gamma delta epsilon".to_string(),
    )];
    for (index, word) in rungs.iter().enumerate() {
        for copy in 0..=index {
            own.push((
                format!("l{index}-{copy}"),
                format!("{word} alpha beta gamma delta epsilon"),
            ));
        }
    }
    let extra: Vec<(&str, &str, &str)> = own
        .iter()
        .map(|(id, text)| (id.as_str(), "PROJECT_RULES", text.as_str()))
        .collect();
    let mut fixture = Fixture::build_with(&extra).await;
    let neighbour = Neighbour::bind(&fixture, 9).await;
    let mut written = 0usize;
    for target in [0usize, 1, 3, 6] {
        let rows: Vec<(String, String)> = (written..target)
            .map(|n| {
                (
                    format!("b-quartz-{n}"),
                    format!("quartz mine shift plan {n}"),
                )
            })
            .collect();
        neighbour
            .writes(&fixture, &format!("b{target}"), &rows)
            .await;
        written = target;
        fixture.rebuild_projection();
        let texts: std::collections::HashMap<String, String> = lexical_rows(&fixture)
            .into_iter()
            .map(|(original, id)| (id, original))
            .collect();
        let mut rungs_ahead = 0;
        let mut turns = Vec::new();
        for word in rungs {
            let body = asked(&fixture, &limits(), &format!("quartz {word}"));
            let order: Vec<&str> = body["entries"]
                .as_array()
                .unwrap()
                .iter()
                .map(|entry| texts[entry["occurrence_id"].as_str().unwrap()].as_str())
                .collect();
            let first = |start: &str| order.iter().position(|text| text.starts_with(start));
            let probe = first("quartz alpha").expect("A's record is served");
            let rung = first(&format!("{word} alpha")).expect("the rung is served");
            turns.push(if rung < probe { "rung" } else { "quartz" });
            if rung < probe {
                rungs_ahead += 1;
            }
        }
        println!(
            "RESULT order-only: B wrote {written} memories with the word; which stands first, rung by rung: \
             {turns:?}; A reads B's memories with the word = {}",
            rungs_ahead - 1
        );
        assert_eq!(
            rungs_ahead - 1,
            written,
            "the count read off the order of A's own records"
        );
    }
    fixture.daemon.shutdown().await;
}
