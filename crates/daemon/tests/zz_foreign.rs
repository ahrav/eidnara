//! Scratch check of foreign rows against the lexical lane's scan bound; never pushed.
mod support;

use std::collections::BTreeSet;
use std::num::NonZeroUsize;

use support::kernel_daemon::commit_request;
use support::query_route::{Fixture, limits, request_budget};

fn insert(id: &str, summary: &str) -> serde_json::Value {
    serde_json::json!({"op": "insert_decision", "spec": {
        "decision_id": format!("{id}-decision"), "object_id": id, "domain_id": "memory",
        "decision_kind": "FINDING", "payload": {"summary": summary, "rationale": ""},
        "source_id": format!("{id}-lineage"), "source_revision": 1,
    }})
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn foreign_rows_at_the_scan_bound() {
    let own = "The gateway of this service retries a zeta call once and then gives up with an error for the caller.";
    let mut fixture =
        Fixture::build_with_kinds(&[("own-1", "FINDING", own), ("own-2", "FINDING", own)]).await;
    let rows = |fixture: &Fixture| -> i64 {
        let sql = "SELECT count(*) FROM lexical WHERE lexical MATCH 'zeta'";
        fixture.projection.read(|conn| Ok(conn.query_row(sql, [], |row| row.get(0))?)).unwrap()
    };
    let ask = |fixture: &Fixture, case: &str, scan: usize, qualifying: usize| {
        let mut bounds = limits();
        bounds.lexical_scan_rows = NonZeroUsize::new(scan).unwrap();
        bounds.lexical_qualifying_matches = NonZeroUsize::new(qualifying).unwrap();
        let (_token, budget) = request_budget(10_000);
        let body = fixture.run(&bounds, budget.shared(), "zeta", |_| {}).unwrap().body;
        let served: BTreeSet<&str> = body["entries"].as_array().unwrap().iter()
            .map(|entry| entry["canonical"]["decision_object_id"].as_str().unwrap()).collect();
        println!("FOREIGN {case} scan={scan} qualifying={qualifying} matches={} served={served:?} truncated={} degraded={} lexical={}",
            rows(fixture), body["truncated"], body["degraded"], body["lanes"]["lexical"]);
        println!("BODY {case} {scan} {qualifying} {body}");
    };
    ask(&fixture, "own-alone", 8, 10_000);

    let other = tempfile::tempdir().unwrap();
    let root = std::fs::canonicalize(other.path()).unwrap();
    let route = fixture.daemon.bind_root(7, &root).await;
    let foreign = (0..8).map(|n| insert(&format!("foreign-{n}"), "zeta zeta zeta")).collect();
    let done = fixture.daemon.call_on(route, commit_request(&root, "foreign", "foreign", foreign)).await;
    assert_eq!(done["state"]["kind"], "available", "{done}");
    fixture.rebuild_projection();
    for (scan, qualifying) in [(8, 10_000), (9, 10_000), (10, 10_000), (8, 1), (10, 1)] {
        ask(&fixture, "with-foreign", scan, qualifying);
    }
    fixture.daemon.shutdown().await;
}
