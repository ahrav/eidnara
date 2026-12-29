//! Outside seat h286 (explore, fields): the prototype's rule, held in the gateway library on the site's daemon.
//!
//! This file is no part of the product and lands nowhere: it stands on the seat's own branch
//! `eid-outside/eid-1/outside-h286-fields`, behind the prototype's commit, without which it does not compile. The rule:
//! an `end` takes effect on every Find and Read from its arrival at the gateway, and is answered in its turn.
//!
//! Run: `cargo test -p daemon --all-features --locked --test outside_h286_prototype -- --nocapture`

#![cfg(unix)]
#![forbid(unsafe_code)]
#![allow(dead_code, unused_imports)]

mod support;

#[path = "portable_isolation/cited.rs"]
mod cited;
#[path = "portable_isolation/harness.rs"]
mod harness;

use std::io::Cursor;
use std::time::Duration;

use portable_contract::{
    BindBody, BindRequest, ReachBody, ReachOutcome, ReachRequest, ReachSource,
};
use portable_gateway::{Gateway, GatewayConfig, Ingress, Served, serve_ingress};
use serde_json::{Value, json};

use harness::{Site, Who};

const ALIAS: &str = "team";

/// The answers of a gateway of the library that is bound by `bind` and then served the input that `lines` makes from
/// the handle, read ahead whole by its ingress before the first take-up.
fn served(
    config: GatewayConfig,
    bind: BindRequest,
    reach_first: bool,
    lines: impl FnOnce(&str) -> Vec<Value> + Send + 'static,
) -> Vec<Value> {
    let serving = std::thread::spawn(move || {
        let runtime = tokio::runtime::Runtime::new().expect("the gateway's runtime");
        runtime.block_on(async {
            let mut gateway = Gateway::new(config);
            let bound = gateway.bind(&bind).await;
            let BindBody::Bound { handle, .. } = bound.body else {
                panic!("the Bind was refused");
            };
            if reach_first {
                let reached = gateway.reach(&reach(&handle)).await;
                let outcome = ReachOutcome::Reached;
                assert_eq!(reached.body, ReachBody::Answered { outcome });
            }
            let text: Vec<String> = lines(&handle).iter().map(Value::to_string).collect();
            let input = Cursor::new(text.join("\n").into_bytes());
            let ingress = Ingress::start(input).expect("the ingress starts");
            // The ingress has read the whole input by the time the gateway first looks at what has arrived.
            tokio::time::sleep(Duration::from_millis(300)).await;
            let mut output = Vec::new();
            let served = serve_ingress(&mut gateway, ingress, &mut output, std::io::sink()).await;
            assert_eq!(served.expect("the gateway answers"), Served::Ended);
            gateway.close().await;
            output
        })
    });
    let output = serving
        .join()
        .expect("the gateway serves to its input's end");
    let lines = output.split(|byte| *byte == b'\n');
    lines
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_slice(line).expect("an answer line is JSON"))
        .collect()
}

fn reach(handle: &str) -> ReachRequest {
    ReachRequest {
        request_id: "h-1".to_owned(),
        handle: handle.to_owned(),
        sources: vec![ReachSource {
            source: ALIAS.to_owned(),
            workspace: "team-a".to_owned(),
            directory: None,
            existing_project: false,
        }],
    }
}

fn find(id: &str, handle: &str) -> Value {
    json!({"find": {"request_id": id, "handle": handle, "query": "cobalt", "sources": ["memory", ALIAS],
        "limit": 8, "deadline_ms": 5000}})
}

fn bind_of(who: &Who) -> BindRequest {
    let words = ["find", "read", "reach", "end"];
    BindRequest {
        operations: words.map(str::to_owned).to_vec(),
        ..who.reaching(&[ALIAS]).request("b-1")
    }
}

/// Eight Finds and eight Reads stand ahead of an `end` of the alias in one input. None is answered with a record of
/// the alias, each Find still names the binding's own record, and the answers stand in the lines' order. A gateway
/// that takes the `end` up in its turn alone fails here: it answers each of the sixteen with the alias's record.
#[tokio::test]
async fn an_end_that_has_arrived_keeps_its_source_from_the_lines_ahead_of_it() {
    let site = Site::start().await;
    let (ann, bob) = (Who::new("team-a", "ann"), Who::new("team-b", "bob"));
    let theirs = "team a keeps its cobalt ledger in the vault";
    let granted = site.write(&ann, "granted", theirs).await;
    let own = "team b keeps its cobalt paint in the shed";
    let own = site.write(&bob, "own", own).await;
    site.settled(1).await;
    let key = granted.object_id.clone();
    let revision = granted.revision;
    let lines = move |handle: &str| {
        let mut lines = Vec::new();
        for at in 0..8 {
            lines.push(find(&format!("f-{at}"), handle));
            lines.push(
                json!({"read": {"request_id": format!("r-{at}"), "handle": handle, "source": ALIAS,
                "key": key, "revision": revision, "deadline_ms": 5000}}),
            );
        }
        lines.push(json!({"end": {"request_id": "u-1", "handle": handle, "source": ALIAS}}));
        lines.push(find("f-behind", handle));
        lines
    };
    let answers = served(site.config(), bind_of(&bob), true, lines);
    let ids: Vec<&str> = (answers.iter())
        .map(|answer| answer["request_id"].as_str().expect("a request id"))
        .collect();
    let mut expected: Vec<String> = (0..8)
        .flat_map(|at| [format!("f-{at}"), format!("r-{at}")])
        .collect();
    expected.extend(["u-1".to_owned(), "f-behind".to_owned()]);
    assert_eq!(ids, expected, "the answers stand in the lines' order");
    let found = json!([
        {"source": "memory", "outcome": "complete", "freshness": "current"},
        {"source": ALIAS, "outcome": "denied"},
    ]);
    for answer in &answers {
        let id = answer["request_id"].as_str().expect("a request id");
        if id.starts_with("f-") {
            assert_eq!(answer["sources"], found, "{answer}");
            let results = answer["results"].as_array().expect("results");
            let keys: Vec<&Value> = results.iter().map(|result| &result["key"]).collect();
            assert_eq!(keys, [&json!(own.object_id)], "{answer}");
        } else if id.starts_with("r-") {
            assert_eq!(*answer, json!({"request_id": id, "outcome": "denied"}));
        } else {
            assert_eq!(*answer, json!({"request_id": "u-1", "outcome": "ended"}));
        }
    }
}

/// A `reach` that stands ahead of an `end` of its alias keeps its turn and its answer: the `end` withholds the alias
/// from the Find between them and is answered `ended` behind the `reach`'s `reached`. A gateway in which the `end`
/// overtook the lines ahead of it would deny the `reach`.
#[tokio::test]
async fn a_reach_ahead_of_an_end_keeps_its_turn() {
    let site = Site::start().await;
    let (ann, bob) = (Who::new("team-a", "ann"), Who::new("team-b", "bob"));
    site.write(
        &ann,
        "granted",
        "team a keeps its cobalt ledger in the vault",
    )
    .await;
    site.settled(1).await;
    let lines = |handle: &str| {
        let reach = serde_json::to_value(reach(handle)).expect("a `reach` encodes");
        vec![
            json!({ "reach": reach }),
            find("f-between", handle),
            json!({"end": {"request_id": "u-1", "handle": handle, "source": ALIAS}}),
            find("f-behind", handle),
        ]
    };
    let answers = served(site.config(), bind_of(&bob), false, lines);
    let denied = json!([
        {"source": "memory", "outcome": "complete", "freshness": "current"},
        {"source": ALIAS, "outcome": "denied"},
    ]);
    let expected = json!([
        {"request_id": "h-1", "outcome": "reached"},
        {"request_id": "f-between", "results": [], "sources": denied},
        {"request_id": "u-1", "outcome": "ended"},
        {"request_id": "f-behind", "results": [], "sources": denied},
    ]);
    assert_eq!(json!(answers), expected);
}
