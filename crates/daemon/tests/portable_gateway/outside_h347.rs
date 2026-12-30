//! Seat h347's measurement, kept on its own branch and in no tree that a ticket lands: what one Find through the gateway
//! library over the fixture daemon costs three readers of one workspace as the other workspaces of the same store grow.
//! The readers are a binding of version 1, a binding of version 2 whose principal holds no record of its own, and a
//! binding of version 2 whose principal holds one, which one Find reads beside the workspace's shared records.
//!
//! Run it as `EIDNARA_DIRECT_HOST_FIXTURE_BIN=<release fixture> H347_OTHERS=100000 cargo test --release --locked -p
//! daemon --test portable_gateway outside_h347 -- --ignored --nocapture`. Each Find is received at the instant it is
//! sent, on the real clock, so its deadline is the request's own.

use std::time::Instant;

use portable_gateway::{Received, SeedMemory, SeedStanding, SeedStatement, seed_as, unmapped_root};
use serde_json::{Value, json};

use super::scripted::find_request;
use super::{Daemon, bind_request, handle_of, insert_decision};

const WORKSPACE: &str = "ws-h347";
/// The made-up word that every record holds, and the one that the principal's own records hold beside it. A Find asks
/// for both, so a record of the principal's own stands first in the answer of a reader that is served it.
const WORD: &str = "quorvane";
const OWN_WORD: &str = "vexilant";

fn env(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

/// About 200 bytes of text that holds the word once.
fn text(n: usize) -> String {
    format!(
        "{WORD} record {n}: the build runs its checks before a push, the notes of the week stand in the tracker, \
         and the release is cut from the default branch once the required jobs have passed on its head commit"
    )
}

/// Commits `rows` memories from `first` on under `root`, as the memory tool writes them, 256 a commit at most.
async fn fill(daemon: &Daemon, root: &std::path::Path, kind: &str, first: usize, rows: usize) {
    let mut written = 0;
    while written < rows {
        let count = 256.min(rows - written);
        let operations: Vec<Value> = (first + written..first + written + count)
            .map(|n| insert_decision(&format!("mem_{kind}{n:09}"), &text(n), json!({})))
            .collect();
        daemon
            .commit(
                root,
                &format!("h347-{kind}-{}", first + written),
                operations,
            )
            .await;
        written += count;
    }
}

#[tokio::test]
#[ignore = "a measurement: run it by name with --ignored --nocapture"]
async fn what_a_find_costs_each_reader_as_the_other_workspaces_grow() {
    let others = env("H347_OTHERS", 10_000);
    let workspaces = env("H347_WORKSPACES", 50).max(1);
    let shared = env("H347_SHARED", 200);
    let own = env("H347_OWN", 1);
    let reps = env("H347_REPS", 15);
    let deadlines: Vec<u32> = std::env::var("H347_DEADLINES")
        .unwrap_or_else(|_| "5000".to_owned())
        .split(',')
        .filter_map(|word| word.parse().ok())
        .collect();
    let daemon = Daemon::start().await;
    let began = Instant::now();
    // The workspace's shared records stand in eight runs among the others', and its principal's own behind the fourth.
    let home = unmapped_root(WORKSPACE);
    let (slices, mut filled) = (8, 0);
    for slice in 0..slices {
        let part = others / slices + usize::from(slice < others % slices);
        let mut left = part;
        while left > 0 {
            let count = left.min(256 * 16);
            let root = unmapped_root(&format!("h347-other-{}", (filled / 4096) % workspaces));
            fill(&daemon, &root, "other", filled, count).await;
            filled += count;
            left -= count;
        }
        let part = shared / slices + usize::from(slice < shared % slices);
        fill(&daemon, &home, "shared", slice * 1_000_000, part).await;
        if slice == 3 {
            for n in 0..own {
                let (name, summary) = (
                    format!("own-{n}"),
                    format!("{OWN_WORD} {}", text(900_000_000 + n)),
                );
                let statement = SeedStatement::Put {
                    name: &name,
                    memory: SeedMemory::tool("DECISION", &summary),
                    writer: "aun",
                };
                let request = bind_request("s", &[1], WORKSPACE, "aun");
                let ended = daemon.ended_connections().await;
                seed_as(&daemon.config(), &request, &statement, SeedStanding::Own)
                    .await
                    .expect("the principal's own record is written");
                daemon.await_ended_connections(ended + 1).await;
            }
        }
    }
    println!(
        "H347 e2e store others={others} workspaces={workspaces} shared={shared} own={own} tip={} filled_ms={} merge={}",
        daemon.tip().await,
        began.elapsed().as_millis(),
        std::env::var("EIDNARA_H347_MERGE").unwrap_or_else(|_| "on".to_owned()),
    );
    let readers = [
        ("version-1", 1, "bex"),
        ("version-2-no-own", 2, "bex"),
        ("version-2-own", 2, "aun"),
    ];
    for (name, version, principal) in readers {
        let mut gateway = daemon.gateway();
        let bound = gateway
            .bind(&bind_request("b-1", &[version], WORKSPACE, principal))
            .await;
        let handle = handle_of(&bound);
        for deadline_ms in &deadlines {
            let mut millis: Vec<f64> = Vec::new();
            let mut words: std::collections::BTreeMap<String, usize> =
                std::collections::BTreeMap::new();
            let mut first: Option<Value> = None;
            for _ in 0..reps {
                let request = find_request(&handle, &format!("{WORD} {OWN_WORD}"), 8, *deadline_ms);
                let sent = Instant::now();
                let answer = gateway.find(&request, Received::now()).await;
                millis.push(sent.elapsed().as_secs_f64() * 1000.0);
                let answer = serde_json::to_value(&answer).unwrap();
                let report = &answer["sources"][0];
                let word = format!(
                    "{}{}/{}results/first={}",
                    report["outcome"].as_str().unwrap_or("?"),
                    report["gap"]
                        .as_str()
                        .map(|gap| format!("({gap})"))
                        .unwrap_or_default(),
                    answer["results"].as_array().map_or(0, Vec::len),
                    answer["results"][0]["provenance"]["scope"]
                        .as_str()
                        .unwrap_or("none"),
                );
                *words.entry(word).or_default() += 1;
                first.get_or_insert(answer);
            }
            millis.sort_by(f64::total_cmp);
            println!(
                "H347 e2e find reader={name} principal={principal} others={others} deadline_ms={deadline_ms} \
                 reps={reps} min_ms={:.2} median_ms={:.2} max_ms={:.2} answers={words:?}",
                millis[0],
                millis[millis.len() / 2],
                millis[millis.len() - 1],
            );
            println!(
                "H347 e2e first-answer reader={name} deadline_ms={deadline_ms} {}",
                first.unwrap()
            );
        }
        gateway.close().await;
    }
}

/// What one Find costs as the sources it names grow: sixteen workspaces of `H347_ROWS` memories each, and a binding of
/// version 2 that reaches the first k of them (its own as `memory`, the others by one `reach`), for k of 1, 2, 4, 8 and
/// 16. Every record holds the word, so each source's scan reads all of its rows. The line of a k gives the time and each
/// source's report in the request's order.
#[tokio::test]
#[ignore = "a measurement: run it by name with --ignored --nocapture"]
async fn what_a_find_costs_as_its_sources_grow() {
    use portable_contract::{ReachRequest, ReachSource};
    let rows = env("H347_ROWS", 20_000);
    let reps = env("H347_REPS", 10);
    let deadlines: Vec<u32> = std::env::var("H347_DEADLINES")
        .unwrap_or_else(|_| "5000".to_owned())
        .split(',')
        .filter_map(|word| word.parse().ok())
        .collect();
    let daemon = Daemon::start().await;
    let began = Instant::now();
    let name = |n: usize| format!("h347-src-{n}");
    for n in 0..16 {
        fill(
            &daemon,
            &unmapped_root(&name(n)),
            &format!("src{n:02}x"),
            0,
            rows,
        )
        .await;
    }
    println!(
        "H347 sources store workspaces=16 rows_each={rows} tip={} filled_ms={}",
        daemon.tip().await,
        began.elapsed().as_millis()
    );
    for k in [1usize, 2, 4, 8, 16] {
        let mut gateway = daemon.gateway();
        let mut bind = bind_request("b-1", &[2], &name(0), "bex");
        let aliases: Vec<String> = (1..k).map(|n| format!("shelf{n}")).collect();
        bind.sources.extend(aliases.iter().cloned());
        bind.operations.push("reach".to_owned());
        let handle = handle_of(&gateway.bind(&bind).await);
        if k > 1 {
            let reach = ReachRequest {
                request_id: "h-1".to_owned(),
                handle: handle.clone(),
                sources: (1..k)
                    .map(|n| ReachSource {
                        source: format!("shelf{n}"),
                        workspace: name(n),
                        directory: None,
                        existing_project: false,
                    })
                    .collect(),
            };
            let answer = serde_json::to_value(gateway.reach(&reach).await).unwrap();
            assert_eq!(answer, json!({"request_id": "h-1", "outcome": "reached"}));
        }
        for deadline_ms in &deadlines {
            let mut millis: Vec<f64> = Vec::new();
            let mut words: std::collections::BTreeMap<String, usize> =
                std::collections::BTreeMap::new();
            for _ in 0..reps {
                let mut request = find_request(&handle, WORD, 8, *deadline_ms);
                request.sources = bind.sources.clone();
                let sent = Instant::now();
                let answer = gateway.find(&request, Received::now()).await;
                millis.push(sent.elapsed().as_secs_f64() * 1000.0);
                let answer = serde_json::to_value(&answer).unwrap();
                let reports: Vec<String> = answer["sources"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|report| {
                        let gap = report["gap"].as_str().map(|gap| format!("({gap})"));
                        format!(
                            "{}{}",
                            report["outcome"].as_str().unwrap_or("?"),
                            gap.unwrap_or_default()
                        )
                    })
                    .collect();
                let results = answer["results"].as_array().map_or(0, Vec::len);
                *words
                    .entry(format!("{results}results:{}", reports.join(",")))
                    .or_default() += 1;
            }
            millis.sort_by(f64::total_cmp);
            println!(
                "H347 sources find k={k} rows_each={rows} deadline_ms={deadline_ms} reps={reps} min_ms={:.2} \
                 median_ms={:.2} max_ms={:.2} answers={words:?}",
                millis[0],
                millis[millis.len() / 2],
                millis[millis.len() - 1],
            );
        }
        gateway.close().await;
    }
}
