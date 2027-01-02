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
    // With `H712_MIXED` in the environment B's rows are of 2 to 13 words, some shorter than A's and some longer;
    // without it each is "deploy <n>", shorter than every row of A's, which is the worst case for A.
    let mixed = std::env::var_os("H712_MIXED").is_some();
    let fillers = [
        "the",
        "staging",
        "cluster",
        "goes",
        "first",
        "and",
        "production",
        "follows",
        "after",
        "an",
        "hour",
    ];
    for target in steps {
        let started = std::time::Instant::now();
        let rows: Vec<(String, String)> = (written..target)
            .map(|n| {
                let text = if mixed {
                    format!("deploy {} {n}", fillers[..n % 12].join(" "))
                } else {
                    format!("deploy {n}")
                };
                (format!("b-deploy-{n}"), text)
            })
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

/// The same through a running daemon's handler, as a plugin's route asks: `retrieval.query` as a JSON request, the
/// daemon's own slices publishing the claim sources and catching the projection up, production's limit set.
mod through_the_handler {
    use std::path::Path;
    use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

    use daemon::dispatch::PreparedOutcome;
    use daemon::projection_gates::ProjectionHook;
    use daemon::projection_lifecycle::{
        Cause, ConsumerBinding, ControlState, LifecycleRequest, ProjectionLifecycle, Transition,
    };
    use daemon::query_route::QueryRouteLimits;
    use host_runtime::RouteHandle;
    use kernel::KernelStore;
    use serde_json::{Value, json};

    use super::memory;
    use super::support::embedding_fixtures::{GENERATION, identity, kernel_incarnation_id};
    use super::support::kernel_daemon::{KernelDaemon, SESSION, StartOptions, commit_request};
    use super::support::projection_gate::{
        campaign_json, manifest_json_with, open_gate, write_records,
    };
    use super::support::query_route::insert;

    fn now() -> i64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_millis() as i64
    }

    /// A daemon whose scheduled slices converged a family over an empty Kernel, as `query_route_handler.rs` starts
    /// one, with production's limits on the route.
    async fn converged_daemon() -> KernelDaemon {
        let data = tempfile::tempdir().unwrap();
        let home = data.path().to_owned();
        let kernel_root = home.join("eidnara").join("context");
        drop(KernelStore::open(kernel_root.join("kernel")).unwrap());
        let incarnation = kernel_incarnation_id(&kernel_root);
        let identity = identity(&incarnation);
        write_records(
            &home,
            &manifest_json_with(
                &identity,
                &ProjectionHook::ALL,
                // The fixture's byte limits are 1,000,000 each, and a publication of some hundred memories in one
                // commit is over half of that; these are wide enough for the two thousand memories of the cut.
                &[
                    ("catchup_lag_commits", 1_000),
                    ("catchup_batch_encoded_bytes", 512 << 20),
                    ("catchup_batch_source_bytes", 256 << 20),
                    ("export_live_decoded_bytes", 512 << 20),
                    ("local_transaction_bytes", 1 << 30),
                    ("pending_bytes", 256 << 20),
                    ("capture_disk_bytes", 4 << 30),
                ],
            ),
            &campaign_json(&identity),
        );
        let request_record = LifecycleRequest {
            transition: Transition::Rebuilding,
            selected_generation: "unregistered".to_owned(),
            kernel_incarnation_id: incarnation,
            consumer: ConsumerBinding {
                consumer_id: "search-lifecycle".to_owned(),
                generation_id: GENERATION.to_owned(),
            },
            cause: Cause::DeletedAfterPruning,
            attempt_id: "rebuild-attempt".to_owned(),
            recovery_target: None,
            allowance: 3,
            deadline: now() + 60_000,
            authorization_ref: None,
        };
        let lifecycle = ProjectionLifecycle::open(&home).unwrap();
        lifecycle
            .record(&open_gate(), &request_record, now())
            .unwrap();
        let daemon = KernelDaemon::start_with(StartOptions {
            data: Some(data),
            ..Default::default()
        })
        .await;
        daemon
            .handler()
            .set_query_route_limits(Some(QueryRouteLimits::production()))
            .unwrap();
        let started = Instant::now();
        while !matches!(lifecycle.read(), ControlState::Current(_)) {
            assert!(
                started.elapsed() < Duration::from_secs(30),
                "{:?}",
                lifecycle.read()
            );
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        daemon
    }

    fn request(project: &Path, query: &str) -> Value {
        json!({
            "method": "retrieval.query",
            "session_id": SESSION,
            "project_root": project.to_str().unwrap(),
            "query": query,
            "remaining_ms": 5_000,
            "destination": "local",
        })
    }

    fn body(outcome: PreparedOutcome) -> Value {
        match outcome {
            PreparedOutcome::Response(output) => output.json_for_test().unwrap().clone(),
            PreparedOutcome::Error { code, message } => panic!("{code}: {message}"),
            PreparedOutcome::Streamed => panic!("streamed"),
        }
    }

    /// The entries of an answer that its lexical lane ranked, in that lane's order, each with its object and `raw`.
    /// A running daemon's dense lane adds entries of its own, which hold no word of the question.
    fn served(body: &Value) -> Vec<(String, f64)> {
        let mut ranked: Vec<(u64, String, f64)> = body["entries"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|entry| {
                let lexical = entry["lanes"].get("lexical")?;
                Some((
                    lexical["position"].as_u64().unwrap(),
                    entry["canonical"]["decision_object_id"]
                        .as_str()
                        .unwrap_or("-")
                        .to_string(),
                    lexical["raw"].as_f64().unwrap_or(f64::NAN),
                ))
            })
            .collect();
        ranked.sort_by_key(|(position, _, _)| *position);
        ranked
            .into_iter()
            .map(|(_, object, raw)| (object, raw))
            .collect()
    }

    /// The objects of an answer in its fused order, which is the order a plugin shows.
    fn fused(body: &Value) -> Vec<String> {
        body["entries"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|entry| {
                entry["canonical"]["decision_object_id"]
                    .as_str()
                    .unwrap_or("-")
                    .to_string()
            })
            .collect()
    }

    /// Asks `query` on `route` for `project` until `ready` holds of the answer, at most `wait` long.
    async fn asked_until(
        daemon: &KernelDaemon,
        route: Option<RouteHandle>,
        project: &Path,
        query: &str,
        wait: Duration,
        ready: impl Fn(&Value) -> bool,
    ) -> Value {
        let started = Instant::now();
        loop {
            let outcome = match route {
                Some(route) => daemon.outcome_on(route, request(project, query)).await,
                None => daemon.outcome(request(project, query)).await,
            };
            let answer = body(outcome);
            if answer["kind"] == "fused" && ready(&answer) {
                return answer;
            }
            assert!(
                started.elapsed() < wait,
                "{query:?} was not answered so within {wait:?}: {answer}"
            );
            tokio::time::sleep(Duration::from_millis(200)).await;
        }
    }

    /// B's project root on the same daemon, and a commit of B's memories through B's own route.
    async fn neighbour(
        daemon: &KernelDaemon,
        dir: &tempfile::TempDir,
    ) -> (std::path::PathBuf, RouteHandle) {
        let root = dir.path().join("project");
        std::fs::create_dir_all(&root).unwrap();
        let route = daemon.bind_root(9, &root).await;
        (root, route)
    }

    async fn neighbour_writes(
        daemon: &KernelDaemon,
        route: RouteHandle,
        root: &Path,
        batch: &str,
        rows: Vec<(String, String)>,
    ) {
        for (index, chunk) in rows.chunks(16).enumerate() {
            let operations = chunk.iter().map(|(id, text)| memory(id, text)).collect();
            let key = format!("{batch}-{index}");
            let answer = daemon
                .call_on(route, commit_request(root, &key, &key, operations))
                .await;
            assert_eq!(answer["state"]["kind"], "available", "{answer}");
        }
        daemon.handler().resume_claim_sources_for_test();
    }

    /// Mechanism 1 on a running daemon: three memories of B's reorder A's answer and move every `raw` of it.
    #[tokio::test(flavor = "multi_thread", worker_threads = 3)]
    async fn a_running_daemon_keeps_the_order_of_ones_own_answer_behind_a_neighbours_writes() {
        let daemon = converged_daemon().await;
        let project = daemon.project().to_owned();
        let own = [
            ("a-one", "quartz ledger entries stay append only"),
            ("a-two", "basalt ledger entries stay append only"),
            ("a-three", "basalt vault entries stay append only"),
        ]
        .iter()
        .map(|(id, text)| insert(id, "PROJECT_RULES", text, "kept"))
        .collect();
        let created = daemon.commit("create", own).await;
        assert_eq!(created["state"]["kind"], "available", "{created}");
        daemon.handler().resume_claim_sources_for_test();
        let wait = Duration::from_secs(60);
        let six = |answer: &Value| served(answer).len() == 6;
        // Nine entries: the six rows that hold a word of the question and, by the dense lane, A's three others.
        let whole = |answer: &Value| six(answer) && fused(answer).len() == 9;
        let before = asked_until(&daemon, None, &project, "quartz basalt", wait, whole).await;
        let dir = tempfile::tempdir().unwrap();
        let (root, route) = neighbour(&daemon, &dir).await;
        let rows = (0..3)
            .map(|n| {
                (
                    format!("b-quartz-{n}"),
                    format!("quartz mine shift plan {n}"),
                )
            })
            .collect();
        neighbour_writes(&daemon, route, &root, "b", rows).await;
        // B's six rows are in the index once B itself is served them.
        let as_b = asked_until(&daemon, Some(route), &root, "quartz", wait, six).await;
        let after = asked_until(&daemon, None, &project, "quartz basalt", wait, whole).await;
        println!("RESULT handler lexical before {:?}", served(&before));
        println!("RESULT handler lexical after  {:?}", served(&after));
        println!("RESULT handler fused before {:?}", fused(&before));
        println!("RESULT handler fused after  {:?}", fused(&after));
        println!("RESULT handler asked as B, lexical {:?}", served(&as_b));
        let objects = |answer: &Value| -> Vec<String> {
            served(answer)
                .into_iter()
                .map(|(object, _)| object)
                .collect()
        };
        assert!(
            objects(&after)
                .iter()
                .all(|object| object.starts_with("a-"))
        );
        assert!(objects(&as_b).iter().all(|object| object.starts_with("b-")));
        assert!(
            fused(&after).iter().all(|object| object.starts_with("a-")),
            "A is served nothing of B's on any lane"
        );
        assert!(fused(&as_b).iter().all(|object| object.starts_with("b-")));
        assert_eq!(
            objects(&before),
            objects(&after),
            "B's writes under its own names changed the order of A's own records"
        );
        daemon.shutdown().await;
    }

    /// Mechanism 2 on a running daemon at production's limits: 2,048 memories of B's that hold the word in shorter
    /// rows, and A's question for the word is answered none of A's own three memories that hold it.
    #[tokio::test(flavor = "multi_thread", worker_threads = 3)]
    async fn a_running_daemon_keeps_ones_own_records_in_the_answer_beside_a_neighbours_rows() {
        let daemon = converged_daemon().await;
        let project = daemon.project().to_owned();
        let own = [
            (
                "a-d1",
                "deploy only behind a green build of the main branch",
            ),
            ("a-d2", "deploy notes go to the release channel first"),
            (
                "a-d3",
                "never deploy on a friday afternoon without the release owner",
            ),
        ]
        .iter()
        .map(|(id, text)| insert(id, "PROJECT_RULES", text, "kept"))
        .collect();
        let created = daemon.commit("create", own).await;
        assert_eq!(created["state"]["kind"], "available", "{created}");
        daemon.handler().resume_claim_sources_for_test();
        let six = |answer: &Value| served(answer).len() == 6 && fused(answer).len() == 9;
        let before = asked_until(
            &daemon,
            None,
            &project,
            "deploy",
            Duration::from_secs(60),
            six,
        )
        .await;
        println!(
            "RESULT handler cut before {} {:?}",
            before["lanes"]["lexical"],
            served(&before)
        );
        let dir = tempfile::tempdir().unwrap();
        let (root, route) = neighbour(&daemon, &dir).await;
        let rows = (0..2048)
            .map(|n| (format!("b-deploy-{n}"), format!("deploy {n}")))
            .collect();
        let started = Instant::now();
        neighbour_writes(&daemon, route, &root, "b", rows).await;
        // The daemon's own slices index B's rows. B is served its own rows once the first of them are in the index.
        let after = asked_until(
            &daemon,
            Some(route),
            &root,
            "deploy",
            Duration::from_secs(600),
            |answer: &Value| !served(answer).is_empty(),
        )
        .await;
        println!(
            "RESULT handler cut B is served its own rows {:.0?} behind its first commit: {} rows on its lexical lane",
            started.elapsed(),
            served(&after).len()
        );
        // Then until the index has settled: A's answer the same six times, three seconds apart.
        let mut last = Value::Null;
        let mut equal = 0;
        while equal < 6 {
            tokio::time::sleep(Duration::from_secs(3)).await;
            let next = asked_until(
                &daemon,
                None,
                &project,
                "deploy",
                Duration::from_secs(600),
                |_| true,
            )
            .await;
            equal = if last != Value::Null
                && served(&next) == served(&last)
                && next["lanes"]["lexical"] == last["lanes"]["lexical"]
            {
                equal + 1
            } else {
                0
            };
            last = next;
            assert!(
                started.elapsed() < Duration::from_secs(900),
                "the index did not settle"
            );
        }
        println!(
            "RESULT handler cut settled, {:.0?} behind B's first commit: {} degraded {} {:?}",
            started.elapsed(),
            last["lanes"]["lexical"],
            last["degraded"],
            served(&last)
        );
        println!("RESULT handler cut fused before {:?}", fused(&before));
        println!(
            "RESULT handler cut fused settled, dense lane {}: {:?}",
            last["lanes"]["dense"],
            fused(&last)
        );
        assert_eq!(
            served(&before).len(),
            served(&last).len(),
            "A is no longer served its own records that hold the word"
        );
        daemon.shutdown().await;
    }

    /// While B writes: one memory of B's every 200 ms, none of which holds A's word, and A asks its question forty
    /// times. `H712_VOLUME` is the number of memories with A's word that B holds beforehand: 2,048 unless it is set,
    /// and 3 for the control, which prints its counts and asserts nothing, since one question in forty can meet a
    /// commit there. Counted: what A's lexical lane said each time, in a quiet root and under B's writes.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_running_daemon_answers_ones_question_while_the_neighbour_writes() {
        let volume: usize = std::env::var("H712_VOLUME")
            .ok()
            .map_or(2048, |volume| volume.parse().unwrap());
        let daemon = converged_daemon().await;
        let project = daemon.project().to_owned();
        let own = [
            (
                "a-d1",
                "deploy only behind a green build of the main branch",
            ),
            ("a-d2", "deploy notes go to the release channel first"),
            (
                "a-d3",
                "never deploy on a friday afternoon without the release owner",
            ),
        ]
        .iter()
        .map(|(id, text)| insert(id, "PROJECT_RULES", text, "kept"))
        .collect();
        let created = daemon.commit("create", own).await;
        assert_eq!(created["state"]["kind"], "available", "{created}");
        daemon.handler().resume_claim_sources_for_test();
        let wait = Duration::from_secs(60);
        asked_until(&daemon, None, &project, "deploy", wait, |answer: &Value| {
            served(answer).len() == 6
        })
        .await;
        let dir = tempfile::tempdir().unwrap();
        let (root, route) = neighbour(&daemon, &dir).await;
        let rows = (0..volume)
            .map(|n| (format!("b-deploy-{n}"), format!("deploy {n}")))
            .collect();
        neighbour_writes(&daemon, route, &root, "b", rows).await;
        asked_until(
            &daemon,
            Some(route),
            &root,
            "deploy",
            Duration::from_secs(600),
            |answer: &Value| !served(answer).is_empty(),
        )
        .await;
        // Let the index settle: forty seconds are enough for 2,048 memories in the runs above.
        tokio::time::sleep(Duration::from_secs(if volume > 100 { 60 } else { 10 })).await;
        let tally = |answers: &[Value]| -> std::collections::BTreeMap<String, usize> {
            let mut counts = std::collections::BTreeMap::new();
            for answer in answers {
                let key = if answer["kind"] == "fused" {
                    format!(
                        "lexical {} with {} of A's rows",
                        answer["lanes"]["lexical"],
                        served(answer).len()
                    )
                } else {
                    format!(
                        "terminal {} reason {}",
                        answer["terminal"], answer["reason"]
                    )
                };
                *counts.entry(key).or_insert(0) += 1;
            }
            counts
        };
        let ((quiet, quiet_took), (busy, busy_took)) = {
            let ask_forty = || async {
                let mut answers = Vec::new();
                let started = Instant::now();
                for _ in 0..40 {
                    answers.push(body(daemon.outcome(request(&project, "deploy")).await));
                    tokio::time::sleep(Duration::from_millis(50)).await;
                }
                (answers, started.elapsed())
            };
            let quiet = ask_forty().await;
            let writes = async {
                let mut written = 0;
                let started = Instant::now();
                // B writes until A's forty questions are through, and for two minutes at most.
                while started.elapsed() < Duration::from_secs(120) {
                    let operations = vec![memory(
                        &format!("b-note-{written}"),
                        &format!("granite survey {written}"),
                    )];
                    let key = format!("steady-{written}");
                    let answer = daemon
                        .call_on(route, commit_request(&root, &key, &key, operations))
                        .await;
                    assert_eq!(answer["state"]["kind"], "available", "{answer}");
                    written += 1;
                    tokio::time::sleep(Duration::from_millis(200)).await;
                }
                written
            };
            let asked = ask_forty();
            tokio::pin!(writes);
            tokio::pin!(asked);
            let busy = tokio::select! {
                result = &mut asked => result,
                _ = &mut writes => panic!("A's forty questions took more than two minutes"),
            };
            (quiet, busy)
        };
        println!(
            "RESULT steady, {volume} memories of B's in the root, quiet, 40 questions in {quiet_took:.1?}: {:?}",
            tally(&quiet)
        );
        println!(
            "RESULT steady, {volume} memories of B's in the root, B writing one memory every 200 ms, 40 questions in \
             {busy_took:.1?}: {:?}",
            tally(&busy)
        );
        if volume > 100 {
            assert_eq!(
                tally(&quiet),
                tally(&busy),
                "B's writes changed what A's questions were answered"
            );
        }
        daemon.shutdown().await;
    }

    /// The delete's road: B retires the three memories again. A's answer is then the one it had before B wrote, to
    /// the last digit, so nothing of B's retired rows stays in what A is answered.
    #[tokio::test(flavor = "multi_thread", worker_threads = 3)]
    async fn a_running_daemon_gives_ones_answer_back_once_the_neighbour_retires_its_memories() {
        let daemon = converged_daemon().await;
        let project = daemon.project().to_owned();
        let own = [
            ("a-one", "quartz ledger entries stay append only"),
            ("a-two", "basalt ledger entries stay append only"),
            ("a-three", "basalt vault entries stay append only"),
        ]
        .iter()
        .map(|(id, text)| insert(id, "PROJECT_RULES", text, "kept"))
        .collect();
        let created = daemon.commit("create", own).await;
        assert_eq!(created["state"]["kind"], "available", "{created}");
        daemon.handler().resume_claim_sources_for_test();
        let wait = Duration::from_secs(60);
        let six = |answer: &Value| served(answer).len() == 6;
        let whole = |answer: &Value| six(answer) && fused(answer).len() == 9;
        let before = asked_until(&daemon, None, &project, "quartz basalt", wait, whole).await;
        let dir = tempfile::tempdir().unwrap();
        let (root, route) = neighbour(&daemon, &dir).await;
        let rows = (0..3)
            .map(|n| {
                (
                    format!("b-quartz-{n}"),
                    format!("quartz mine shift plan {n}"),
                )
            })
            .collect();
        neighbour_writes(&daemon, route, &root, "b", rows).await;
        asked_until(&daemon, Some(route), &root, "quartz", wait, six).await;
        let beside = asked_until(&daemon, None, &project, "quartz basalt", wait, whole).await;
        let retired = (0..3)
            .map(|n| json!({"op": "retire_decision", "object_id": format!("b-quartz-{n}")}))
            .collect();
        let answer = daemon
            .call_on(
                route,
                commit_request(&root, "b-retire", "b-retire", retired),
            )
            .await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        daemon.handler().resume_claim_sources_for_test();
        // B itself is served none of its retired memories at once, since the Kernel refuses them for every reader.
        let gone = |answer: &Value| served(answer).is_empty();
        let retired_at = Instant::now();
        asked_until(&daemon, Some(route), &root, "quartz", wait, gone).await;
        println!(
            "RESULT handler retire B is served none of its own {:.1?} behind the retirement",
            retired_at.elapsed()
        );
        // A asks every half second until its answer is the one it had before B wrote, for at most three minutes.
        let mut back = Value::Null;
        let mut asks = 0;
        while retired_at.elapsed() < Duration::from_secs(180) {
            back = asked_until(&daemon, None, &project, "quartz basalt", wait, |_| true).await;
            asks += 1;
            if served(&back) == served(&before) {
                break;
            }
            tokio::time::sleep(Duration::from_millis(500)).await;
        }
        println!(
            "RESULT handler retire A asked {asks} times over {:.0?} behind the retirement",
            retired_at.elapsed()
        );
        println!("RESULT handler retire before {:?}", served(&before));
        println!("RESULT handler retire beside {:?}", served(&beside));
        println!("RESULT handler retire back   {:?}", served(&back));
        assert_ne!(
            served(&before),
            served(&beside),
            "B's memories moved A's answer"
        );
        assert_eq!(
            served(&before),
            served(&back),
            "B's retired memories still move A's answer"
        );
        daemon.shutdown().await;
    }
}

/// The cure's layout measured at the engine, with the product's own table arguments and the text of its three
/// statements: one lexical table for the whole root, as the default branch has it, beside one lexical table a
/// project, over the same rows. Fifty projects: A with 300 rows of which 6 hold `deploy`, B with 20,000 of which
/// 10,000 hold it, 48 others with 1,000 of which 100 hold it.
#[test]
fn layout_one_lexical_table_a_root_beside_one_a_project() {
    use rusqlite::Connection;
    use std::collections::HashMap;
    use std::time::{Duration, Instant};

    let args = retrieval::lexical::fts5_table_args();
    let dir = tempfile::tempdir().unwrap();
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut next = move || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state
    };
    let mut projects: Vec<(usize, usize)> = vec![(300, 6), (20_000, 10_000)];
    projects.extend(std::iter::repeat_n((1_000, 100), 48));
    // (project, rowid, text): a rowid is a hash, as the product derives a row's from its occurrence identifier.
    let mut rows: Vec<(usize, i64, String)> = Vec::new();
    for (project, &(count, holding)) in projects.iter().enumerate() {
        for index in 0..count {
            let words: Vec<String> = (0..5).map(|_| format!("w{:04}", next() % 5000)).collect();
            let text = if index < holding {
                format!("deploy {}", words.join(" "))
            } else {
                format!("{} {}", words.join(" "), format!("w{:04}", next() % 5000))
            };
            rows.push((project, (next() >> 1) as i64, text));
        }
    }
    let owner: HashMap<i64, usize> = rows
        .iter()
        .map(|(project, rowid, _)| (*rowid, *project))
        .collect();
    assert_eq!(owner.len(), rows.len(), "the made-up rowids are distinct");

    let timed = |what: &mut dyn FnMut()| -> [Duration; 3] {
        let mut times: Vec<Duration> = (0..30)
            .map(|_| {
                let started = Instant::now();
                what();
                started.elapsed()
            })
            .collect();
        times.sort();
        [times[0], times[15], times[29]]
    };
    let count_sql = |table: &str| {
        format!(
            "SELECT count(*) FROM (SELECT rowid FROM {table} WHERE {table} MATCH ?1 ORDER BY rowid LIMIT ?2)"
        )
    };
    let ranked_sql = |table: &str| {
        format!("SELECT rank, rowid FROM {table} WHERE {table} MATCH ?1 ORDER BY rowid LIMIT ?2")
    };
    let common_sql = |table: &str| {
        format!(
            "SELECT rowid FROM {table} WHERE {table} MATCH ?1 AND rowid <= ?2 ORDER BY rowid DESC LIMIT ?3"
        )
    };
    let count = |conn: &Connection, table: &str, probe: &str| -> i64 {
        conn.prepare_cached(&count_sql(table))
            .unwrap()
            .query_row(rusqlite::params![probe, 10_001], |row| row.get(0))
            .unwrap()
    };
    let ranked = |conn: &Connection, table: &str, probe: &str, limit: i64| -> Vec<(f64, i64)> {
        conn.prepare_cached(&ranked_sql(table))
            .unwrap()
            .query_map(rusqlite::params![probe, limit], |row| {
                Ok((row.get(0)?, row.get(1)?))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let common = |conn: &Connection, table: &str, probe: &str| -> Vec<i64> {
        conn.prepare_cached(&common_sql(table))
            .unwrap()
            .query_map(rusqlite::params![probe, i64::MAX, 4096], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };

    // One table for the root.
    let shared_path = dir.path().join("shared.sqlite");
    let mut shared = Connection::open(&shared_path).unwrap();
    shared
        .execute_batch(&format!("CREATE VIRTUAL TABLE lexical USING fts5({args});"))
        .unwrap();
    let started = Instant::now();
    {
        let tx = shared.transaction().unwrap();
        {
            let mut insert = tx
                .prepare("INSERT INTO lexical(rowid, original, parts, occurrence_id) VALUES (?1, ?2, '', ?3)")
                .unwrap();
            for (_, rowid, text) in &rows {
                insert
                    .execute(rusqlite::params![rowid, text, format!("{rowid:064x}")])
                    .unwrap();
            }
        }
        tx.commit().unwrap();
    }
    let shared_build = started.elapsed();

    // One table a project.
    let split_path = dir.path().join("split.sqlite");
    let mut split = Connection::open(&split_path).unwrap();
    for project in 0..projects.len() {
        split
            .execute_batch(&format!(
                "CREATE VIRTUAL TABLE lexical_p{project} USING fts5({args});"
            ))
            .unwrap();
    }
    let started = Instant::now();
    {
        let tx = split.transaction().unwrap();
        for (project, rowid, text) in &rows {
            tx.prepare_cached(&format!(
                "INSERT INTO lexical_p{project}(rowid, original, parts, occurrence_id) VALUES (?1, ?2, '', ?3)"
            ))
            .unwrap()
            .execute(rusqlite::params![rowid, text, format!("{rowid:064x}")])
            .unwrap();
        }
        tx.commit().unwrap();
    }
    let split_build = started.elapsed();
    let size = |path: &std::path::Path| std::fs::metadata(path).unwrap().len();
    println!(
        "RESULT layout build: {} rows in 50 projects; one table {:.2?}, {} bytes; a table a project {:.2?}, {} bytes",
        rows.len(),
        shared_build,
        size(&shared_path),
        split_build,
        size(&split_path)
    );

    // A asks for the word that 14,806 rows of the root hold and 6 of A's.
    let probe = "\"deploy\"";
    let shared_count = count(&shared, "lexical", probe);
    let kept = common(&shared, "lexical", probe);
    let own_kept = kept.iter().filter(|rowid| owner[rowid] == 0).count();
    let shared_count_time = timed(&mut || {
        count(&shared, "lexical", probe);
    });
    let shared_common_time = timed(&mut || {
        common(&shared, "lexical", probe);
    });
    println!(
        "RESULT layout one table, A asks deploy: counted {shared_count} (over 10,000, so unranked); of the 4,096 rows \
         kept {own_kept} are A's of its 6; count {shared_count_time:.1?}, read {shared_common_time:.1?} \
         (least/median/most of 30)"
    );
    let split_count = count(&split, "lexical_p0", probe);
    let own_ranked = ranked(&split, "lexical_p0", probe, split_count);
    let split_count_time = timed(&mut || {
        count(&split, "lexical_p0", probe);
    });
    let split_ranked_time = timed(&mut || {
        ranked(&split, "lexical_p0", probe, split_count);
    });
    println!(
        "RESULT layout a table a project, A asks deploy: counted {split_count}, ranked {} rows of A's; count \
         {split_count_time:.1?}, rank {split_ranked_time:.1?} (least/median/most of 30)",
        own_ranked.len()
    );
    let b_count = count(&split, "lexical_p1", probe);
    let b_ranked_time = timed(&mut || {
        ranked(&split, "lexical_p1", probe, b_count);
    });
    println!(
        "RESULT layout a table a project, B asks deploy: counted {b_count}; rank {b_ranked_time:.1?} (least/median/most \
         of 30)"
    );

    // Statistics: B gains 1,000 rows with the word. A's ranks in its own table stay; B's own move.
    let more: Vec<(i64, String)> = (0..1000)
        .map(|_| ((next() >> 1) as i64, "deploy again".to_string()))
        .collect();
    {
        let tx = split.transaction().unwrap();
        for (rowid, text) in &more {
            tx.prepare_cached("INSERT INTO lexical_p1(rowid, original, parts, occurrence_id) VALUES (?1, ?2, '', ?3)")
                .unwrap()
                .execute(rusqlite::params![rowid, text, format!("{rowid:064x}")])
                .unwrap();
        }
        tx.commit().unwrap();
    }
    let own_after = ranked(&split, "lexical_p0", probe, split_count);
    println!(
        "RESULT layout a table a project, A's ranks before and behind 1,000 more rows of B's with the word: {:?} and \
         {:?}",
        own_ranked.iter().map(|(rank, _)| *rank).collect::<Vec<_>>(),
        own_after.iter().map(|(rank, _)| *rank).collect::<Vec<_>>()
    );
    assert_eq!(own_ranked, own_after);
    assert_eq!(
        (shared_count, split_count, own_ranked.len()),
        (10_001, 6, 6)
    );
}

/// The dense lane's coverage counts every live row of the table that should have a vector, whoever may see it
/// (`crates/retrieval/src/dense/oracle.rs`: "A live required row without a vector is a coverage shortfall").
/// A's rows all have their vectors; B's new rows wait for theirs, as rows do behind a write.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_neighbours_rows_without_vectors_leave_ones_dense_lane_complete() {
    use support::query_route::{DIMENSION, GENERATION, vector_for};
    let mut fixture = Fixture::build_with(&[(
        "a-one",
        "PROJECT_RULES",
        "quartz ledger entries stay append only",
    )])
    .await;
    let mut limits = limits();
    limits.dense = Some(support::query_route::dense_limits(8));
    // Vectors for every row that is not B's.
    let own_vectors = |fixture: &Fixture| {
        let rows: Vec<String> = lexical_rows(fixture)
            .into_iter()
            .filter(|(original, _)| !original.starts_with("granite") && original != "kept")
            .map(|(_, id)| id)
            .collect();
        fixture
            .projection
            .write(|conn| {
                for id in &rows {
                    conn.execute(
                        "INSERT OR REPLACE INTO occurrence_vectors(occurrence_id,generation_id,vector,vector_dimension,input_bytes,input_tokens,completed_at) VALUES (?1,?2,?3,?4,1,1,1)",
                        rusqlite::params![id, GENERATION, retrieval::dense::codec::encode(&vector_for(id)), DIMENSION],
                    )?;
                    conn.execute("UPDATE embedding_jobs SET state='embedded' WHERE occurrence_id=?1", [id])?;
                }
                Ok(())
            })
            .unwrap();
        rows.len()
    };
    let own = own_vectors(&fixture);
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
    assert_eq!(own_vectors(&fixture), own, "A's rows are the same rows");
    let after = asked_dense(&fixture, &fixture.project, &limits, "mineral bookkeeping");
    let lane = |body: &Value| body["lanes"]["dense"].to_string();
    println!(
        "RESULT coverage before: dense {} degraded {} {:?}",
        lane(&before),
        before["degraded"],
        objects(&before)
    );
    println!(
        "RESULT coverage after:  dense {} degraded {} {:?}",
        lane(&after),
        after["degraded"],
        objects(&after)
    );
    assert_eq!(
        objects(&before),
        objects(&after),
        "A's rows are served as before"
    );
    assert_eq!(
        (lane(&before), before["degraded"].clone()),
        (lane(&after), after["degraded"].clone()),
        "B's rows that wait for their vectors changed what A's dense lane reports"
    );
    fixture.daemon.shutdown().await;
}

/// A person each in one project of one root: a statement that is kept for alice alone. The README says of the
/// ranked index that "Named statements, and the notes that the agent writes for you alone, are not indexed".
/// The question of a session that names nobody is asked before and behind alice's statement.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_statement_kept_for_one_person_moves_nothing_of_the_projects_answer() {
    use host_runtime::CompositeComponent as _;
    let mut fixture = Fixture::build_with(&A_ROWS).await;
    let before = asked(&fixture, &limits(), "quartz basalt");
    let rows_before = lexical_rows(&fixture).len();
    let project = fixture.daemon.project().to_owned();
    let route = RouteHandle {
        channel: 11,
        epoch: 1,
    };
    let mut identity =
        daemon::kernel_route_fixtures::route_identity(&project, "test", "alice-session");
    identity.principal = Some("alice".to_owned());
    let bound = fixture.daemon.handler().bind(route, identity).await;
    assert!(matches!(bound, host_runtime::BindOutcome::Accept));
    let mut statement = memory("alice-quartz", "quartz is what alice alone was told");
    statement["spec"]["principal_only"] = json!(true);
    let mut commit = commit_request(&project, "alice", "alice", vec![statement]);
    commit["session_id"] = json!("alice-session");
    let answer = fixture.daemon.call_on(route, commit).await;
    assert_eq!(answer["state"]["kind"], "available", "{answer}");
    published(&fixture);
    fixture.rebuild_projection();
    let rows = lexical_rows(&fixture);
    let held: Vec<&String> = rows
        .iter()
        .map(|(original, _)| original)
        .filter(|original| original.contains("alice alone"))
        .collect();
    let after = asked(&fixture, &limits(), "quartz basalt");
    println!(
        "RESULT person: lexical rows {rows_before} before and {} behind alice's statement; rows with her text {:?}",
        rows.len(),
        held
    );
    println!("RESULT person before {:?}", served(&before));
    println!("RESULT person after  {:?}", served(&after));
    assert!(
        objects(&after)
            .iter()
            .all(|object| object != "alice-quartz"),
        "a session that names nobody is served nothing of alice's"
    );
    assert_eq!(
        serde_json::to_string(&before).unwrap(),
        serde_json::to_string(&after).unwrap(),
        "alice's statement, kept for her alone, changed the answer of a session that names nobody"
    );
    assert!(
        held.is_empty(),
        "the README says that a named statement is not indexed"
    );
    fixture.daemon.shutdown().await;
}

/// The exact lane: A asks by an object id. An id that B holds is answered as an id that nobody ever wrote, so A
/// cannot tell from this lane that B holds a record of that name. A's own id is the control.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_id_that_a_neighbour_holds_is_answered_as_an_id_never_written() {
    let mut fixture = Fixture::build_with(&A_ROWS).await;
    let neighbour = Neighbour::bind(&fixture, 9).await;
    neighbour
        .writes(
            &fixture,
            "b",
            &neighbours_rows("b-quartz", "quartz mine shift plan", 3),
        )
        .await;
    fixture.rebuild_projection();
    let own = asked(&fixture, &limits(), "id:a-one");
    let held_by_b = asked(&fixture, &limits(), "id:b-quartz-0");
    let never = asked(&fixture, &limits(), "id:b-quartz-9");
    println!(
        "RESULT exact own id {} {:?}",
        own["lanes"]["exact"],
        objects(&own)
    );
    println!("RESULT exact B's id  {}", held_by_b);
    println!("RESULT exact no id   {}", never);
    assert!(
        objects(&own).iter().any(|object| object == "a-one"),
        "the control"
    );
    assert_eq!(
        serde_json::to_string(&held_by_b).unwrap(),
        serde_json::to_string(&never).unwrap(),
        "an id that B holds is answered otherwise than an id nobody wrote"
    );
    fixture.daemon.shutdown().await;
}
