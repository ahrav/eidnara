//! Seat h424's measurement (outside seat, explore, statement O2.5), kept on its own branch and in no tree that a ticket
//! lands: what bindings of the portable gateway are answered behind each way from a note that one person alone reads
//! to a note of the workspace's. The writers are routes that name a person, as a plugin's are; the readers are a
//! binding of version 2 for alice, one for bob, and one of version 1 for bob.
//!
//! Run it as `cargo test --locked -p daemon --test portable_gateway outside_h424 -- --nocapture`. Each line that
//! begins `H424` is a cell of the seat's table.

use std::path::Path;

use host_runtime::{ClientRoute, RouteTarget, TargetKind};
use portable_contract::ReadAnswer;
use portable_gateway::unmapped_root;
use serde_json::{Value, json};

use super::scripted::{find_request, read_request};
use super::{Daemon, bind_request, decoded, find, handle_of, insert_decision, start};

const WORKSPACE: &str = "ws-h424";

/// The readers: a name for the table, the contract version of the binding, and its principal.
const READERS: [(&str, u32, &str); 3] = [
    ("alice-v2", 2, "alice"),
    ("bob-v2", 2, "bob"),
    ("bob-v1", 1, "bob"),
];

/// A route at the workspace's root that names `principal`, as a plugin opens one for a session of a named person.
async fn named_route(daemon: &Daemon, root: &Path, session: &str, principal: &str) -> ClientRoute {
    let mut identity = super::route_identity(root, "opencode", session);
    identity.principal = Some(principal.to_owned());
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    daemon
        .client
        .open_route(target, identity)
        .await
        .expect("the named route opens")
}

/// A note of the memory tool's lineage, for the route's principal alone where `own` says so.
fn note(id: &str, text: &str, own: bool) -> Value {
    let extra = if own {
        json!({"principal_only": true})
    } else {
        json!({})
    };
    insert_decision(id, text, extra)
}

fn retire(id: &str) -> Value {
    json!({"op": "retire_decision", "object_id": id})
}

/// The state of a commit's answer in one word, with its reason where it has one.
fn word(answer: &Value) -> String {
    let state = &answer["state"];
    match state["reason"].as_str() {
        Some(reason) => format!("{}:{reason}", state["kind"].as_str().unwrap_or("?")),
        None => state["kind"].as_str().unwrap_or("?").to_owned(),
    }
}

/// What each reader's Find for `query` answers, and what its Read of each pair of `pairs` answers: one line a reader.
async fn look(daemon: &Daemon, step: &str, query: &str, pairs: &[(&str, u64)]) -> Vec<String> {
    let mut lines = Vec::new();
    for (name, version, principal) in READERS {
        let mut gateway = daemon.gateway().with_clock(start);
        let bound = gateway
            .bind(&bind_request("b-1", &[version], WORKSPACE, principal))
            .await;
        let handle = handle_of(&bound);
        let answer = decoded(&find(&gateway, &find_request(&handle, query, 8, 5000)).await);
        let outcome: Vec<String> = answer["sources"]
            .as_array()
            .map(|reports| {
                reports
                    .iter()
                    .map(|report| {
                        let gap = report.get("gap").map(|gap| format!(" gap={gap}"));
                        format!(
                            "{}{}",
                            report["outcome"].as_str().unwrap_or("?"),
                            gap.unwrap_or_default()
                        )
                    })
                    .collect()
            })
            .unwrap_or_else(|| vec![answer.to_string()]);
        let results: Vec<String> = answer["results"]
            .as_array()
            .map(|results| {
                results
                    .iter()
                    .map(|result| {
                        let said = &result["provenance"];
                        let name = |member: &str| match said.get(member) {
                            Some(value) => value.to_string(),
                            None => "-".to_owned(),
                        };
                        format!(
                            "{}@{} scope={} author={} applies_to={}",
                            result["key"].as_str().unwrap_or("?"),
                            result["revision"],
                            name("scope"),
                            name("author"),
                            name("applies_to")
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        let mut reads = Vec::new();
        for (key, revision) in pairs {
            let request = read_request(&handle, key, *revision, 5000);
            let read: ReadAnswer = gateway.read(&request, start()).await;
            let read = serde_json::to_value(&read).unwrap();
            let told = match read["outcome"].as_str() {
                Some("content") => format!("content {}", read["content"]["summary"]),
                Some("changed") => format!(
                    "changed to {}@{}",
                    read["key"].as_str().unwrap_or("?"),
                    read["revision"]
                ),
                Some(outcome) => outcome.to_owned(),
                None => read.to_string(),
            };
            reads.push(format!("{key}@{revision}: {told}"));
        }
        gateway.close().await;
        let line = format!(
            "H424 gateway | {step} | {name} | find {} [{}] | read [{}]",
            outcome.join(","),
            results.join("; "),
            reads.join("; ")
        );
        println!("{line}");
        lines.push(line);
    }
    lines
}

/// The README's road, two commits with the note held twice between them, and the same two operations in one commit.
/// Behind either, each binding is answered one note of the workspace's that names alice as its author and nobody whom
/// it applies to, under a key of its own: the note's first key reads `missing` to every reader.
#[tokio::test]
async fn outside_h424_the_ways_from_one_persons_note_to_the_workspaces() {
    let daemon = Daemon::start().await;
    let root = unmapped_root(WORKSPACE);
    let alice = named_route(&daemon, &root, "h424-alice", "alice").await;
    let commit = async |step: &str, key: &str, operations: Vec<Value>| {
        let answer = daemon
            .commit_answer(alice, &root, "h424-alice", key, operations)
            .await;
        println!("H424 act | {step} | {}", word(&answer));
        answer
    };

    // The README's road.
    let text = "Open every report in the viewer qvx21.";
    commit(
        "r.1 alice keeps a note for herself",
        "r-own",
        vec![note("r-own", text, true)],
    )
    .await;
    let pairs = [("r-own", 1), ("r-ours", 1)];
    look(&daemon, "r.1", "qvx21", &pairs).await;
    commit(
        "r.2 alice has the same words written for the workspace",
        "r-copy",
        vec![note("r-ours", text, false)],
    )
    .await;
    let twice = look(&daemon, "r.2", "qvx21", &pairs).await;
    assert!(
        twice[0].contains("r-own@1") && twice[0].contains("r-ours@1"),
        "{twice:?}"
    );
    commit(
        "r.3 alice retires her own copy",
        "r-retire",
        vec![retire("r-own")],
    )
    .await;
    let behind = look(&daemon, "r.3", "qvx21", &pairs).await;
    for line in &behind {
        assert!(
            line.contains("r-own@1: missing") && !line.contains("r-own@1 scope"),
            "{line}"
        );
    }

    // One commit of two operations.
    let text = "Quote the ticket in each commit qvx22.";
    commit(
        "m.1 alice keeps a note for herself",
        "m-own",
        vec![note("m-own", text, true)],
    )
    .await;
    let pairs = [("m-own", 1), ("m-ours", 1)];
    look(&daemon, "m.1", "qvx22", &pairs).await;
    let moved = vec![note("m-ours", text, false), retire("m-own")];
    let answer = commit("m.2 alice sends both in one commit", "m-move", moved).await;
    assert_eq!(word(&answer), "available");
    let behind = look(&daemon, "m.2", "qvx22", &pairs).await;
    for line in &behind {
        assert!(
            line.contains("m-own@1: missing") && line.contains("m-ours@1: content"),
            "{line}"
        );
    }
    daemon
        .client
        .close_route(alice)
        .await
        .expect("route closes");
}
