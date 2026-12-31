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

/// The model of the capture in the test below, as the user tier names it.
const MODEL: &str = "glasshouse/teallantern";

/// Has the daemon capture `text` as a lasting statement of the user's in `session` at the workspace's root, on a route
/// that names `principal` or nobody, with the test in the model's place, as a harness's model is.
async fn typed(daemon: &Daemon, root: &Path, session: &str, principal: Option<&str>, text: &str) {
    let mut identity = super::route_identity(root, "pi", session);
    identity.principal = principal.map(str::to_owned);
    let target = RouteTarget {
        module_id: "context".to_owned(),
        kind: TargetKind::ToolProvider,
    };
    let route = daemon.client.open_route(target, identity).await;
    let route = route.expect("the route opens");
    let call = |method: &str, mut body: Value| {
        body["method"] = json!(method);
        body["session_id"] = json!(session);
        super::support::direct_host::request_json(&daemon.client, route, body)
    };
    let messages = json!([{"id": format!("{session}-1"), "role": "user", "text": text}]);
    let taken = call("memory.capture", json!({"messages": messages})).await;
    assert_eq!(taken["state"], "accepted", "{taken}");
    for _ in 0..16 {
        let work = call("memory.capture.next", json!({"model": MODEL})).await;
        if work["state"] == "ready" {
            daemon
                .client
                .close_route(route)
                .await
                .expect("route closes");
            return;
        }
        assert_eq!(work["state"], "work", "{work}");
        let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap()).unwrap();
        let output = match prompt["messages"].as_array() {
            Some(messages) => {
                let decisions: Vec<Value> = messages
                    .iter()
                    .map(|message| {
                        let memory = json!({
                            "category": "CONSTRAINTS", "content": text, "quote": text,
                            "lifetime": "lasting", "speaker": "user",
                        });
                        let said = message["text"] == text;
                        let memories = if said { vec![memory] } else { Vec::new() };
                        json!({"message_id": message["id"], "memories": memories})
                    })
                    .collect();
                json!({"version": 1, "decisions": decisions})
            }
            None => json!({"statements": []}),
        };
        let submission =
            json!({"lease": work["lease"], "model": work["model"], "output": output.to_string()});
        let submitted = call("memory.capture.submit", submission).await;
        assert_eq!(submitted["state"], "processed", "{submitted}");
    }
    panic!("the capture's queue did not drain");
}

/// A typed rule of alice's on the two roads to the workspace, as bindings read it: the README's road, the sentence
/// typed again in a session that names nobody, and the prototype's `share_decision`, her own word. Behind the first a
/// binding of bob's is answered a record with no author, and alice's own binding finds the sentence twice. Behind the
/// second every binding of version 2 is answered one record that names alice as its author and nobody whom it applies
/// to.
#[tokio::test]
async fn outside_h424_a_typed_rule_on_the_two_roads_to_the_workspace() {
    let daemon = Daemon::start().await;
    let tier = daemon.scratch.path().join("config-home/eidnara");
    std::fs::create_dir(&tier).expect("the user tier's directory");
    let settings = json!({"history_summarizer": {"model": MODEL}});
    std::fs::write(tier.join("eidnara.jsonc"), settings.to_string()).expect("the user tier");
    let root = unmapped_root(WORKSPACE);

    // The README's road.
    let again = "Write the release notes in French zvq51.";
    typed(&daemon, &root, "h424-alice-1", Some("alice"), again).await;
    look(
        &daemon,
        "t.1 alice types a rule under her name",
        "zvq51",
        &[],
    )
    .await;
    typed(&daemon, &root, "h424-plain-1", None, again).await;
    let behind = look(
        &daemon,
        "t.2 the same sentence typed with the name taken out",
        "zvq51",
        &[],
    )
    .await;
    assert_eq!(
        behind[0].matches("zvq51").count(),
        0,
        "the lines hold keys and no text"
    );
    assert_eq!(
        behind[0].matches("scope=").count(),
        2,
        "alice finds it twice: {}",
        behind[0]
    );
    assert!(
        behind[1].contains("scope=\"workspace\" author=- applies_to=-"),
        "{}",
        behind[1]
    );

    // The prototype's road: her own word.
    let shared = "Cut each release from a tagged commit zvq52.";
    typed(&daemon, &root, "h424-alice-2", Some("alice"), shared).await;
    look(
        &daemon,
        "s.1 alice types a second rule under her name",
        "zvq52",
        &[],
    )
    .await;
    let alice = named_route(&daemon, &root, "h424-alice-3", "alice").await;
    let page =
        daemon::kernel_route_fixtures::read_request(&root, "h424-alice-3", "explicit_search", None);
    let page = super::support::direct_host::request_json(&daemon.client, alice, page).await;
    let rows = page["rows"].as_array().expect("a page of rows");
    let hers = rows.iter().find(|row| row.to_string().contains("zvq52"));
    let id = hers.expect("her statement's row")["object"]["object_id"]
        .as_str()
        .unwrap()
        .to_owned();
    let operations = vec![json!({"op": "share_decision", "object_id": id})];
    let mut request = daemon::kernel_route_fixtures::commit_request(
        &root,
        "h424-alice-3",
        "h424-share",
        operations,
        vec![],
    );
    request["source_kind"] = json!("user");
    let answer = super::support::direct_host::request_json(&daemon.client, alice, request).await;
    println!(
        "H424 act | s.2 alice's own word shares it | {}",
        word(&answer)
    );
    assert_eq!(word(&answer), "available", "{answer}");
    let behind = look(&daemon, "s.2", "zvq52", &[(&id, 1)]).await;
    for line in &behind[..2] {
        assert_eq!(
            line.matches("scope=\"workspace\" author=\"alice\" applies_to=-")
                .count(),
            1,
            "{line}"
        );
        assert_eq!(line.matches("scope=").count(), 1, "one record: {line}");
    }
    daemon
        .client
        .close_route(alice)
        .await
        .expect("route closes");
}
