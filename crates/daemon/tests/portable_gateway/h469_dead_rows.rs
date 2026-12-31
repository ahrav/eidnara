//! Outside seat h469 (explore, fields): a measurement and no test of the tree. One gateway's Find over a fixed set of
//! eight live memories while dead rows of the same scope grow, by kind: `corr`, superseded revisions of the live
//! memories themselves; `retired`, retired memories that hold the query's term; `foreign`, retired memories that hold
//! none of it; `filler`, live memories that hold none of it, as the control that a dead row is held against; `stale`, live
//! memories that hold the term and are marked stale, which a Find answers with the label `outdated`. It prints
//! one line a stage and a question: the rows, the results, the source's report and the times.
//!
//! Run by name, a kind a process:
//! `H469_KIND=retired H469_STAGES=0,8,80,800,8000 cargo test --release --locked -p daemon --test portable_gateway
//! h469_dead_rows_table -- --ignored --nocapture`. `H469_VERSION=2` binds under version 2.

use std::path::Path;
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::read_request;
use portable_gateway::{Gateway, Received};
use serde_json::{Value, json};

use super::find::find_request;
use super::read::supersede;
use super::support::direct_host::request_json;
use super::{ALPHA_ROOT, Daemon, bind_request, handle_of, insert_decision};

/// The live memories that hold the query's term, the oldest rows of the scope.
const LIVE: usize = 8;

/// The rows of one commit.
const PER_COMMIT: usize = 250;

/// The Finds of one question at one stage: the first is printed by itself, the median and the least are of the rest.
const RUNS: usize = 21;

fn stages() -> Vec<usize> {
    let stated = std::env::var("H469_STAGES").unwrap_or_else(|_| "0,8,80,800,8000".to_owned());
    let parsed = stated.split(',').map(|stage| stage.trim().parse::<usize>());
    parsed
        .collect::<Result<_, _>>()
        .expect("H469_STAGES is a list of counts")
}

fn millis(took: Duration) -> f64 {
    took.as_secs_f64() * 1000.0
}

/// One Find on the real clock: its answer and its time.
async fn timed_find(gateway: &Gateway, handle: &str, query: &str, limit: u32) -> (Value, Duration) {
    let request = find_request(handle, query, limit);
    let begun = Instant::now();
    let answer = gateway.find(&request, Received::now()).await;
    let took = begun.elapsed();
    (serde_json::to_value(&answer).expect("an answer"), took)
}

/// [`RUNS`] Finds of one question: the results and the report of the last, the first run's time, and the median and the
/// least of the others.
async fn asked(gateway: &Gateway, handle: &str, query: &str, limit: u32) -> String {
    let mut times = Vec::with_capacity(RUNS);
    let mut last = Value::Null;
    let mut counts = std::collections::BTreeSet::new();
    for _ in 0..RUNS {
        let (answer, took) = timed_find(gateway, handle, query, limit).await;
        counts.insert(answer["results"].as_array().map_or(0, Vec::len));
        times.push(millis(took));
        last = answer;
    }
    let first = times.remove(0);
    times.sort_by(f64::total_cmp);
    let report = &last["sources"][0];
    // The results of the last Find that carry the label of a memory marked stale.
    let outdated = last["results"].as_array().map_or(0, |results| {
        let stale = results
            .iter()
            .filter(|result| result["label"] == "outdated");
        stale.count()
    });
    format!(
        "results={counts:?} outdated={outdated} outcome={} gap={} first_ms={first:.3} median_ms={:.3} least_ms={:.3}",
        report["outcome"],
        report["gap"],
        times[times.len() / 2],
        times[0]
    )
}

/// The first page of the explicit-search surface through the held route: its rows and the median and least time of
/// [`RUNS`] reads behind a first.
async fn page(daemon: &Daemon, route: host_runtime::ClientRoute, alpha: &Path) -> String {
    let mut times = Vec::with_capacity(RUNS);
    let mut rows = 0;
    for _ in 0..RUNS {
        let request = read_request(alpha, "plugin-session", "explicit_search", None);
        let begun = Instant::now();
        let read = request_json(&daemon.client, route, request).await;
        times.push(millis(begun.elapsed()));
        rows = read["rows"].as_array().map_or(0, Vec::len);
    }
    let first = times.remove(0);
    times.sort_by(f64::total_cmp);
    format!(
        "rows={rows} first_ms={first:.3} median_ms={:.3} least_ms={:.3}",
        times[times.len() / 2],
        times[0]
    )
}

/// The object id of the live memory `index` at `revision`.
fn live_id(index: usize, revision: usize) -> String {
    format!("live-{index}-r{revision}")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a measurement of the outside seat h469, run by name"]
async fn h469_dead_rows_table() {
    let kind = std::env::var("H469_KIND").unwrap_or_else(|_| "retired".to_owned());
    let version: u32 =
        std::env::var("H469_VERSION").map_or(1, |stated| stated.parse().expect("a version"));
    let daemon = Daemon::start().await;
    let alpha = Path::new(ALPHA_ROOT);
    let route = daemon.route(alpha, "opencode", "plugin-session").await;
    let commit = async |key: String, operations: Vec<Value>| {
        daemon
            .commit_through(route, alpha, "plugin-session", &key, operations)
            .await;
    };
    let live = (0..LIVE)
        .map(|index| {
            insert_decision(
                &live_id(index, 1),
                &format!("liveterm record {index} version 1"),
                json!({}),
            )
        })
        .collect();
    commit("h469-live".to_owned(), live).await;
    let mut gateway = daemon.gateway();
    let handle = handle_of(
        &gateway
            .bind(&bind_request("b-1", &[version], "ws-alpha", "p-1"))
            .await,
    );
    // What stands so far: the dead rows, or for `filler` the live rows that hold no term.
    let mut made = 0;
    let mut seeding = Duration::ZERO;
    for stage in stages() {
        let begun = Instant::now();
        while made < stage {
            let batch = PER_COMMIT.min(stage - made);
            match kind.as_str() {
                "corr" => {
                    // One commit a revision: each live memory is superseded once, so the commit leaves `LIVE` dead rows.
                    let revision = made / LIVE + 2;
                    let operations = (0..LIVE)
                        .map(|index| {
                            let text = format!("liveterm record {index} version {revision}");
                            let replaced = live_id(index, revision - 1);
                            supersede(&replaced, &live_id(index, revision), &text, revision as u64)
                        })
                        .collect();
                    commit(format!("h469-corr-{revision}"), operations).await;
                    made += LIVE;
                }
                "retired" | "foreign" | "filler" | "stale" => {
                    let word = if kind == "retired" || kind == "stale" {
                        "liveterm"
                    } else {
                        "otherword"
                    };
                    let ids: Vec<String> = (made..made + batch)
                        .map(|row| format!("{kind}-{row}"))
                        .collect();
                    let inserts = ids
                        .iter()
                        .map(|id| {
                            insert_decision(id, &format!("{word} of the row {id}"), json!({}))
                        })
                        .collect();
                    commit(format!("h469-put-{made}"), inserts).await;
                    if kind == "stale" {
                        // The records stay live and are marked stale, which the gateway answers as `outdated`.
                        let marks = ids
                            .iter()
                            .map(|id| json!({"op": "disposition", "object_id": id, "event": "mark_stale"}))
                            .collect();
                        commit(format!("h469-mark-{made}"), marks).await;
                    } else if kind != "filler" {
                        let retires = ids
                            .iter()
                            .map(|id| json!({"op": "retire_decision", "object_id": id}))
                            .collect();
                        commit(format!("h469-retire-{made}"), retires).await;
                    }
                    made += batch;
                }
                other => {
                    panic!("H469_KIND is corr, retired, foreign, filler or stale, not {other}")
                }
            }
        }
        seeding += begun.elapsed();
        let head = format!(
            "h469 version={version} kind={kind} made={made} seeding_s={:.1}",
            seeding.as_secs_f64()
        );
        for (name, query, limit) in [
            ("term-8", "liveterm", 8),
            ("term-16", "liveterm", 16),
            ("term-32", "liveterm", 32),
            ("absent-8", "absentterm", 8),
        ] {
            println!(
                "{head} find={name} {}",
                asked(&gateway, &handle, query, limit).await
            );
        }
        println!("{head} page {}", page(&daemon, route, alpha).await);
        // The kernel store's file and its write-ahead log, as they stand behind the stage's reads.
        let file = daemon.kernel_file();
        let bytes = |path: &Path| std::fs::metadata(path).map_or(0, |found| found.len());
        let log = file.with_file_name("kernel.sqlite-wal");
        println!(
            "{head} store kernel_bytes={} wal_bytes={}",
            bytes(&file),
            bytes(&log)
        );
    }
}
