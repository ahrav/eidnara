//! The outside seat h453 (explore, fields): three exercises of situations that the history of operations showed no
//! row of the fault registry to reach. Each drives a gateway process on the site's daemon as a host does, asserts
//! what a gateway must do by the contract, and prints what it answered; the history that `EIDNARA_OP_HISTORY` names
//! is the record of what the daemon met. `H453_NOTES` sets how many notes the workspace holds, so how long a Find
//! that matches none of them reads.

use std::time::Duration;

use rustix::process::Signal;
use serde_json::{Value, json};

use super::harness::{Site, Who};
use super::support::gateway_process::handle_of;

fn notes() -> usize {
    let count = std::env::var("H453_NOTES").ok();
    count.and_then(|count| count.parse().ok()).unwrap_or(200)
}

/// A workspace of `notes()` notes, none of which holds the word `zebra`, and a gateway bound to it that lists `end`.
/// The notes are written as a plugin's memory tool writes, 250 to a commit, at the root of the unmapped workspace.
async fn filled(site: &Site) -> (super::support::gateway_process::GatewayProcess, String) {
    let bob = Who::new("team-x", "bob");
    let root = portable_gateway::unmapped_root("team-x");
    let numbers: Vec<usize> = (0..notes()).collect();
    for (batch, numbers) in numbers.chunks(250).enumerate() {
        let operations = (numbers.iter())
            .map(|number| {
                let summary = format!(
                    "note {number} of the harbor ledger holds the word quay and the number {number}"
                );
                json!({"op": "insert_decision", "spec": {
                    "decision_id": format!("dec-bulk-{number}"),
                    "object_id": format!("bulk-{number}"),
                    "domain_id": "memory",
                    "decision_kind": "DECISION",
                    "payload": {"summary": summary, "rationale": ""},
                    "source_id": "eidnara_memory",
                    "source_revision": 1,
                }})
            })
            .collect();
        let answer = site
            .plugin_commit(&root, &format!("bulk-{batch}"), operations, None)
            .await;
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
    }
    op_history::mark("test", "filled", &format!("notes={}", notes()));
    let mut his = site.gateway(1).await;
    let bind = portable_contract::BindRequest {
        versions: vec![2],
        operations: ["find", "read", "end"].map(str::to_owned).to_vec(),
        ..bob.request("b-1")
    };
    let bound = his.exchange(&json!({ "bind": bind }));
    let handle = handle_of(&bound, "b-1");
    (his, handle)
}

fn find(request_id: &str, handle: &str, query: &str, deadline_ms: u32) -> String {
    let find = json!({"find": {"request_id": request_id, "handle": handle, "query": query, "sources": ["memory"],
        "limit": 8, "deadline_ms": deadline_ms}});
    find.to_string()
}

/// An `end` of the binding is written in one write with a Find that reads the whole workspace, so it arrives while the
/// Find is in flight. The contract has the gateway answer the Find first.
#[tokio::test]
async fn h453_an_end_arrives_while_a_find_is_in_flight() {
    let site = Site::start().await;
    let (mut his, handle) = filled(&site).await;
    let end = json!({"end": {"request_id": "u-1", "handle": handle}}).to_string();
    let lines = format!(
        "{}\n{end}\n{}",
        find("f-1", &handle, "zebra", 5000),
        find("f-2", &handle, "quay", 5000)
    );
    op_history::mark("test", "sent", "find+end+find");
    his.send(lines.as_bytes());
    let (found, ended, behind) = (his.answer(), his.answer(), his.answer());
    println!("h453 end-in-flight, the Find ahead of the end: {found}");
    println!("h453 end-in-flight, the end: {ended}");
    println!("h453 end-in-flight, the Find behind the end: {behind}");
    assert_eq!(found["request_id"], "f-1");
    assert_eq!(ended, json!({"request_id": "u-1", "outcome": "ended"}));
    assert_eq!(behind["sources"][0]["outcome"], "denied", "{behind}");
}

/// A gateway is ended by SIGKILL while its Find reads the workspace: what the daemon does with the request that it
/// is serving for a route whose caller is gone stands in the history.
#[tokio::test]
async fn h453_a_gateway_is_killed_while_a_find_is_in_flight() {
    let wait = std::env::var("H453_KILL_AFTER_MS").ok();
    let wait = wait.and_then(|wait| wait.parse().ok()).unwrap_or(20);
    let site = Site::start().await;
    let (mut his, handle) = filled(&site).await;
    // The control: the Find that the next gateway sends, answered ahead of the kill.
    let ahead: Value =
        his.exchange(&serde_json::from_str(&find("c-1", &handle, "quay", 5000)).unwrap());
    op_history::mark("test", "sent", "find");
    his.send(find("f-1", &handle, "zebra", 5000).as_bytes());
    tokio::time::sleep(Duration::from_millis(wait)).await;
    op_history::mark("test", "kill", &format!("after_ms={wait}"));
    his.signal(Signal::KILL);
    // The daemon learns of the end from the connection; a second's wait lets its lines reach the history.
    tokio::time::sleep(Duration::from_secs(1)).await;
    op_history::mark("test", "waited", "1s");
    // The workspace is served to the next gateway as before.
    let (mut next, handle) = site.bound(1, &Who::new("team-x", "bob")).await;
    let again: Value =
        next.exchange(&serde_json::from_str(&find("f-2", &handle, "quay", 5000)).unwrap());
    println!(
        "h453 killed-in-flight, the Find ahead of the kill: results={} sources={}",
        ahead["results"].as_array().map_or(0, Vec::len),
        ahead["sources"]
    );
    println!(
        "h453 killed-in-flight, the next gateway's Find: results={} sources={}",
        again["results"].as_array().map_or(0, Vec::len),
        again["sources"]
    );
    assert_eq!(
        (&again["results"], &again["sources"]),
        (&ahead["results"], &ahead["sources"]),
        "the workspace answers as ahead of the kill"
    );
}

/// A Find whose deadline ends while it reads the workspace: the gateway's call on the daemon carries what is left of
/// the budget as its limit, and the history tells whether the daemon's request went on behind a call given up.
#[tokio::test]
async fn h453_a_deadline_ends_a_find_in_flight() {
    let site = Site::start().await;
    let (mut his, handle) = filled(&site).await;
    let deadlines = [1, 2, 5, 10, 20, 50, 100, 200, 400, 5000];
    for (id, deadline_ms) in deadlines
        .iter()
        .enumerate()
        .map(|(at, ms)| (format!("d-{at}"), *ms))
    {
        op_history::mark("test", "sent", &format!("find deadline_ms={deadline_ms}"));
        let asked = std::time::Instant::now();
        let answer: Value =
            his.exchange(&serde_json::from_str(&find(&id, &handle, "zebra", deadline_ms)).unwrap());
        let took_us = asked.elapsed().as_micros();
        println!(
            "h453 deadline {deadline_ms} ms: took_us={took_us} results={} sources={}",
            answer["results"].as_array().map_or(0, Vec::len),
            answer["sources"]
        );
    }
}

/// A correction of the one note that holds the query's word is committed while a Find for that word reads the
/// workspace. The note stands at every instant, as its first revision or as its second, so an answer that reports the
/// source `complete` and holds neither would have lost it.
#[tokio::test]
async fn h453_a_correction_lands_while_a_find_is_in_flight() {
    use portable_gateway::{SeedMemory, SeedStanding, SeedStatement, seed_as};
    let wait = std::env::var("H453_CORRECT_AFTER_MS").ok();
    let wait = wait.and_then(|wait| wait.parse().ok()).unwrap_or(30);
    let site = Site::start().await;
    let bob = Who::new("team-x", "bob");
    // The oldest row of the workspace, so the Find reads every page before its scan ends.
    let first = site
        .write(&bob, "stripe", "the zebra crossing stands at the east gate")
        .await;
    let (mut his, handle) = filled(&site).await;
    let ask =
        |id: &str| -> Value { serde_json::from_str(&find(id, &handle, "zebra", 5000)).unwrap() };
    let control = his.exchange(&ask("c-1"));
    println!("h453 correction-in-flight, a Find with nothing beside it: {control}");
    op_history::mark("test", "sent", "find");
    his.send(find("f-1", &handle, "zebra", 5000).as_bytes());
    tokio::time::sleep(Duration::from_millis(wait)).await;
    op_history::mark("test", "correct", &format!("after_ms={wait}"));
    let correction = SeedStatement::Correct {
        predecessor: &first,
        memory: SeedMemory::tool("DECISION", "the zebra crossing stands at the west gate"),
        writer: "bob",
    };
    let corrected = seed_as(
        &site.config(),
        &bob.request("seed"),
        &correction,
        SeedStanding::Authored,
    )
    .await;
    let corrected = corrected.expect("the correction is written");
    op_history::mark("test", "corrected", "");
    let during = his.answer();
    println!("h453 correction-in-flight, the first revision: {first:?}; the second: {corrected:?}");
    println!("h453 correction-in-flight, the Find in flight at the correction: {during}");
    let after = his.exchange(&ask("f-2"));
    println!("h453 correction-in-flight, the Find behind it: {after}");
    let read = |id: &str, written: &portable_gateway::Written| {
        json!({"read": {"request_id": id, "handle": handle, "source": "memory", "key": first.object_id,
            "revision": written.revision, "deadline_ms": 5000}})
    };
    let old = his.exchange(&read("r-1", &first));
    let new = his.exchange(&read("r-2", &corrected));
    println!("h453 correction-in-flight, a Read of the first revision: {old}");
    println!("h453 correction-in-flight, a Read of the second revision: {new}");
}
