//! Outside seat h469 (explore, fields): a measurement and no test of the tree. The `retrieval.query` route in the
//! window between a retirement and the projection's catch-up: the kernel holds the retirement, the projection still
//! holds the retired records' rows. Two live records hold the query's word in a long sentence; the retired ones hold it
//! three times in a short one, so the lexical ranking puts every retired row ahead of both live ones. It prints, for a
//! scan bound and a count of retired records, the live records among the answer's entries and what the answer says of
//! its lanes.
//!
//! Run by name: `cargo test --release --locked -p daemon --test h469_route_lag -- --ignored --nocapture`.

mod support;

use std::num::NonZeroUsize;

use support::query_route::{Fixture, limits, request_budget};

const LIVE: [(&str, &str); 2] = [
    (
        "live-0",
        "The zeta rule holds for the first module and for each of its neighbours in the build.",
    ),
    (
        "live-1",
        "The zeta rule holds for the second module and for each of its neighbours in the build.",
    ),
];

/// One fixture a cell: the two live records, then `dead` records beside them in commits of six, each published and the
/// projection built anew over all of them, and then the `dead` retired in the kernel with the projection's rows left in
/// place. The commits are small because the fixture's materializer reads at most 64 rows of one commit.
async fn cell(scan_rows: usize, dead: usize) -> String {
    let texts: Vec<(String, String)> = (0..dead)
        .map(|index| {
            (
                format!("dead-{index:03}"),
                format!("zeta zeta zeta {index:03}"),
            )
        })
        .collect();
    let mut fixture = Fixture::build_with(&LIVE).await;
    for (chunk, records) in texts.chunks(6).enumerate() {
        let inserts = records
            .iter()
            .map(|(object, summary)| {
                serde_json::json!({"op": "insert_decision", "spec": {
                    "decision_id": format!("{object}-decision"),
                    "object_id": object,
                    "domain_id": "memory",
                    "decision_kind": "PROJECT_RULES",
                    "payload": {"summary": summary, "rationale": format!("because {object}")},
                    "source_id": format!("{object}-lineage"),
                    "source_revision": 1,
                }})
            })
            .collect();
        let created = fixture
            .daemon
            .commit(&format!("dead-{chunk}"), inserts)
            .await;
        assert_eq!(created["state"]["kind"], "available", "{created}");
        fixture.rebuild_projection();
    }
    for (object, _) in &texts {
        fixture.retire(object).await;
    }
    let mut bounds = limits();
    bounds.lexical_scan_rows = NonZeroUsize::new(scan_rows).unwrap();
    let (_token, budget) = request_budget(60_000);
    let begun = std::time::Instant::now();
    let outcome = fixture.run(&bounds, budget.shared(), "zeta", |_| {});
    let took = begun.elapsed();
    let line = match outcome {
        Ok(outcome) => {
            let entries = outcome.body["entries"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            let object = |entry: &serde_json::Value| {
                entry["canonical"]["decision_object_id"]
                    .as_str()
                    .map(str::to_owned)
            };
            let live = entries
                .iter()
                .filter_map(object)
                .filter(|id| id.starts_with("live-"))
                .count();
            let retired = entries
                .iter()
                .filter_map(object)
                .filter(|id| id.starts_with("dead-"))
                .count();
            format!(
                "live={live} of {} retired_in_answer={retired} entries={} degraded={} truncated={} lanes={} statuses={:?}",
                LIVE.len(),
                entries.len(),
                outcome.body["degraded"],
                outcome.body["truncated"],
                outcome.body["lanes"],
                outcome.statuses
            )
        }
        Err(failure) => format!("failure={failure:?}"),
    };
    fixture.daemon.shutdown().await;
    format!(
        "h469-route scan_rows={scan_rows} retired={dead} {line} ms={:.3}",
        took.as_secs_f64() * 1000.0
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a measurement of the outside seat h469, run by name"]
async fn h469_route_lag_table() {
    for scan_rows in [8, 16, 256] {
        for dead in [0, 2, 4, 6, 8, 12, 16] {
            println!("{}", cell(scan_rows, dead).await);
        }
    }
}
