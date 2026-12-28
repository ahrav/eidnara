//! Outside seat h193 (explore, system): the automatic surfaces. A record of the class the automatic surfaces serve
//! (admitted on a code observation, written in the store as the daemon's own writers write) cites bytes its
//! workspace holds as `normal`; a second reference to the same bytes is then ingested as `normal`, `sensitive` or
//! `secret`, as another workspace's ingest would write it. Every `H193A|` line is what the first workspace's route
//! is then served on a surface. A measurement: it asserts nothing about the answers.
//!
//! `cargo test --locked -p daemon --test kernel_routes outside_h193 -- --nocapture`

use daemon::kernel_route_fixtures::{admission, ingest_request, intent, read_request, seed_domain};
use host_runtime::CompositeComponent as _;
use kernel::{EventKind, Sensitivity, SourceClass, TaintClass};
use serde_json::{Value, json};

use super::{Daemon, SESSION, code_observation, insert_decision, store_decision};

/// What a read of `surface` by the id `object_id` serves the daemon's first route.
async fn served(daemon: &Daemon, surface: &str, object_id: &str) -> String {
    let mut request = read_request(&daemon.project, SESSION, surface, None);
    request["object_ids"] = json!([object_id]);
    let read: Value = daemon.call(daemon.route, request).await;
    let state = &read["state"]["kind"];
    match read["rows"].as_array().and_then(|rows| rows.first()) {
        Some(row) => format!(
            "state={state} rows=1 object.sensitivity={} visibility={}",
            row["object"]["sensitivity"], row["visibility"]
        ),
        None => format!("state={state} rows=0"),
    }
}

/// The ids a first page of `surface` serves the daemon's first route.
async fn page(daemon: &Daemon, surface: &str) -> String {
    let read = daemon.read(surface, None).await;
    let ids: Vec<&str> = read["rows"]
        .as_array()
        .map(|rows| {
            rows.iter()
                .filter_map(|row| row["object"]["object_id"].as_str())
                .collect()
        })
        .unwrap_or_default();
    format!("state={} ids={ids:?}", read["state"]["kind"])
}

#[tokio::test]
async fn outside_h193_automatic_surfaces_of_one_holder_by_another_reference() {
    let daemon = Daemon::start().await;
    let store = daemon.store();
    seed_domain(&store);
    daemon
        .commit("seed", vec![insert_decision(1)], vec![])
        .await;
    let scope_id = daemon.project_scope_id().await;
    for (index, (label, class)) in [
        ("normal", Sensitivity::Normal),
        ("sensitive", Sensitivity::Sensitive),
        ("secret", Sensitivity::Secret),
    ]
    .into_iter()
    .enumerate()
    {
        let index = 10 + index as i64;
        let bytes = format!("h193 made-up bytes for the automatic surfaces, case {label}\n");
        let held = store
            .ingest_artifact(ingest_request(
                &format!("w-{label}"),
                bytes.as_bytes(),
                Sensitivity::Normal,
            ))
            .unwrap();
        let object_id = format!("store-decision-object-{index}");
        let lineage = format!("verified-lineage-{label}");
        store
            .commit(intent(&format!("verified-{label}")), |envelope| {
                envelope.insert_observation(code_observation(index, &lineage))?;
                let mut spec = store_decision(index, &scope_id, &lineage);
                spec.evidence_id = Some(held.evidence_id.clone());
                envelope.insert_decision(spec)?;
                envelope.record_admission(admission(
                    &object_id,
                    EventKind::CodeObserved,
                    Some(&format!("observation-object-{index}")),
                    (SourceClass::TrustedLocalCode, TaintClass::CurrentCode),
                ))?;
                Ok(String::new())
            })
            .unwrap();
        for surface in ["auto_inject", "auto_search", "explicit_search"] {
            let answer = served(&daemon, surface, &object_id).await;
            println!("H193A|before|{label}|{surface} by id|{answer}");
        }
        println!(
            "H193A|before|{label}|auto_inject page|{}",
            page(&daemon, "auto_inject").await
        );
        let other = store
            .ingest_artifact(ingest_request(
                &format!("x-{label}"),
                bytes.as_bytes(),
                class,
            ))
            .unwrap();
        assert_eq!(other.digest, held.digest);
        for surface in ["auto_inject", "auto_search", "explicit_search"] {
            let answer = served(&daemon, surface, &object_id).await;
            println!("H193A|after another reference as {label}|{label}|{surface} by id|{answer}");
        }
        println!(
            "H193A|after another reference as {label}|{label}|auto_inject page|{}",
            page(&daemon, "auto_inject").await
        );
    }
    daemon.handler.shutdown().await.unwrap();
}
