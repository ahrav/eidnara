//! onroute: the seat h466's probe. It holds one route of the daemon under the data root that the environment names and
//! sends `lines` decisions of one made-up workspace over it, `group` of them in each `kernel.commit`, as inserts with
//! no token, and prints the seconds that the commits took. With an operator's id as its fifth argument each commit
//! carries `under_archive`. It was built as an example of the `daemon` crate and then taken out of that crate's tree.
//!
//! onroute <workspace> <lines> <group> <tag> [operator]

use std::time::{Duration, Instant};

use host_runtime::{Client, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use serde_json::{Value, json};

const SESSION: &str = "onroute";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (workspace, tag) = (args[1].clone(), args[4].clone());
    let lines: usize = args[2].parse().expect("a count of lines");
    let group: usize = args[3].parse().expect("a count of lines in one commit");
    let operator = args.get(5).cloned();
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("a runtime");
    runtime.block_on(async {
        let runtime_dir = host_runtime::runtime_dir_path(None).expect("a data root");
        let connection = runtime_dir.join(host_runtime::CONNECTION_FILE_NAME);
        let client = Client::connect(connection).await.expect("the daemon is reached");
        let project = portable_gateway::unmapped_root(&workspace);
        let identity = RouteIdentity {
            project_root: project.clone(),
            harness: "cli".to_owned(),
            session: SESSION.to_owned(),
            principal: None,
            consumer_module_id: None,
            consumer_launch_nonce: None,
            consumer_capabilities: Vec::new(),
            admission_facts: None,
            credential_fingerprints: Default::default(),
            provider_addresses: Default::default(),
        };
        let target = RouteTarget {
            module_id: "context".to_owned(),
            kind: TargetKind::ToolProvider,
        };
        let route = client.open_route(target, identity).await.expect("a route");
        let started = Instant::now();
        let (mut commits, mut longest) = (0_usize, Duration::ZERO);
        for first in (0..lines).step_by(group) {
            let operations: Vec<Value> = (first..lines.min(first + group))
                .map(|line| {
                    let id = format!("{:0>24}{line:08x}", tag);
                    let summary = format!("onroute {tag} line {line}: the tide table hangs by door {line}");
                    json!({"op": "insert_decision", "spec": {
                        "decision_id": format!("dec_{id}"),
                        "object_id": format!("mem_{id}"),
                        "domain_id": "memory",
                        "decision_kind": "FACT",
                        "payload": {"summary": summary, "rationale": ""},
                        "source_id": "eidnara_memory",
                        "source_revision": 1,
                    }})
                })
                .collect();
            let mut body = json!({
                "method": "kernel.commit",
                "session_id": SESSION,
                "project_root": project.to_str().expect("a root in UTF-8"),
                "intent": {
                    "producer": "plugin",
                    "operation_key": format!("onroute-{tag}-{group}-{first}"),
                    "request_digest": format!("{:0>56}{first:08x}", tag),
                    "actor": "portable-seeder",
                    "cause": "portable_seed",
                },
                "tokens": [],
                "operations": operations,
                "source_kind": "assistant",
            });
            if let Some(operator) = &operator {
                body["under_archive"] = json!(operator);
            }
            let options = RequestOptions {
                timeout: Duration::from_secs(60),
                ..RequestOptions::default()
            };
            let sent = Instant::now();
            let body = serde_json::to_vec(&body).expect("a body");
            let response = client.request(route, body, options).await;
            let response = response.expect("an answer");
            longest = longest.max(sent.elapsed());
            let answer: Value = serde_json::from_slice(&response.body).expect("JSON");
            assert_eq!(answer["state"]["kind"], "available", "{answer}");
            commits += 1;
        }
        let seconds = started.elapsed().as_secs_f64();
        client.close_route(route).await.expect("the route closes");
        println!(
            "{}",
            json!({"workspace": workspace, "lines": lines, "in_one_commit": group, "commits": commits,
                "seconds": (seconds * 1000.0).round() / 1000.0,
                "longest_commit_ms": (longest.as_secs_f64() * 10000.0).round() / 10.0,
                "staged": operator.is_some()})
        );
    });
}
