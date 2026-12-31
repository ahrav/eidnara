//! handover: the seat h466's second probe. It reads the file of a `workspace export` and sends its lines over one held
//! route of the daemon under the data root that the environment names, as #2304 words its import's write: an insert
//! for a record's first line, a supersede of the replaced id for a correction, and a retirement behind the line of a
//! retired head, each with the line's own ids, revision, lineage, source kind, category and text. `group` is the most
//! operations in one `kernel.commit` (1 is #2304's form). With an operator's id each commit carries `under_archive`.
//! It names no person, so it sends no line that is kept for one. It stops at the first commit that is not taken and
//! prints how many lines stand. It was built as an example of the `daemon` crate and then taken out of its tree.
//!
//! With `levels` as its last argument the lines are sent by their place in their records and not in the file's order:
//! every record's first line, then every line that replaces a first line, and so on, and the retirements last, so
//! that a commit seldom has to end ahead of its bound.
//!
//! handover <workspace> <file> <group> [operator|-] [levels]

use std::time::{Duration, Instant};

use host_runtime::{Client, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

const SESSION: &str = "handover";

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let workspace = args[1].clone();
    let file = std::fs::read_to_string(&args[2]).expect("the file");
    let group: usize = args[3].parse().expect("the most operations in one commit");
    let operator = args.get(4).filter(|word| *word != "-").cloned();
    let by_levels = args.get(5).is_some_and(|word| word == "levels");
    let lines: Vec<Value> = file
        .lines()
        .map(|line| serde_json::from_str(line).expect("a line of JSON"))
        .collect();
    let revisions = &lines[1..lines.len() - 1];
    // One step for each operation: the line's place, its source kind, and the operation.
    let mut steps: Vec<(usize, String, Value)> = Vec::new();
    for (at, line) in revisions.iter().enumerate() {
        let text = |name: &str| line[name].as_str().expect("a string").to_owned();
        let spec = json!({
            "decision_id": text("decision_id"),
            "object_id": text("object_id"),
            "domain_id": "memory",
            "decision_kind": text("category"),
            "payload": {"summary": text("summary"), "rationale": text("rationale")},
            "source_id": text("lineage"),
            "source_revision": line["revision"],
        });
        let operation = match line.get("replaces").and_then(Value::as_str) {
            Some(replaced) => {
                json!({"op": "supersede_decision", "replaced_object_id": replaced, "spec": spec})
            }
            None => json!({"op": "insert_decision", "spec": spec}),
        };
        steps.push((at, text("source_kind"), operation));
        if line["state"] == "retired" {
            let retire = json!({"op": "retire_decision", "object_id": text("object_id")});
            steps.push((at, text("source_kind"), retire));
        }
    }
    if by_levels {
        // A line's level is one more than that of the line it replaces; a retirement stands behind every line.
        let mut level_of: std::collections::HashMap<String, usize> = std::collections::HashMap::new();
        let mut highest = 0;
        for line in revisions {
            let replaced = line.get("replaces").and_then(Value::as_str);
            let level = replaced.map_or(0, |id| level_of[id] + 1);
            highest = highest.max(level);
            level_of.insert(line["object_id"].as_str().expect("an id").to_owned(), level);
        }
        let level = |step: &(usize, String, Value)| match step.2["spec"]["object_id"].as_str() {
            Some(id) => level_of[id],
            None => highest + 1,
        };
        steps.sort_by_key(|step| (level(step), step.0));
    }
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
        let (mut commits, mut taken, mut stop) = (0_usize, 0_usize, Value::Null);
        let mut next = 0;
        while next < steps.len() {
            // A commit holds steps of one source kind, and a line's retirement stands in a commit behind the line's own
            // where `group` is 1. A step that replaces or retires a row which this commit creates ends the commit ahead
            // of it: the daemon refuses a commit that creates a row and ends it (`already_exists`).
            let kind = steps[next].1.clone();
            let mut made: std::collections::HashSet<&str> = std::collections::HashSet::new();
            let mut end = next;
            while end < steps.len() && end - next < group && steps[end].1 == kind {
                let operation = &steps[end].2;
                let ended = operation["replaced_object_id"]
                    .as_str()
                    .or(operation["object_id"].as_str());
                if ended.is_some_and(|id| made.contains(id)) {
                    break;
                }
                if let Some(id) = operation["spec"]["object_id"].as_str() {
                    made.insert(id);
                }
                end += 1;
            }
            let operations: Vec<Value> = steps[next..end].iter().map(|step| step.2.clone()).collect();
            let digest = Sha256::digest(serde_json::to_vec(&operations).expect("operations"));
            let first = operations[0]["spec"]["object_id"]
                .as_str()
                .or(operations[0]["object_id"].as_str())
                .expect("an id");
            let word = operations[0]["op"].as_str().expect("an operation");
            let mut body = json!({
                "method": "kernel.commit",
                "session_id": SESSION,
                "project_root": project.to_str().expect("a root in UTF-8"),
                "intent": {
                    "producer": "plugin",
                    "operation_key": format!("handover:{word}:{first}:{}", end - next),
                    "request_digest": format!("{digest:x}"),
                    "actor": "portable-seeder",
                    "cause": "portable_seed",
                },
                "tokens": [],
                "operations": operations,
                "source_kind": kind,
            });
            if let Some(operator) = &operator {
                body["under_archive"] = json!(operator);
            }
            let options = RequestOptions {
                timeout: Duration::from_secs(60),
                ..RequestOptions::default()
            };
            let body = serde_json::to_vec(&body).expect("a body");
            let response = client.request(route, body, options).await.expect("an answer");
            let answer: Value = serde_json::from_slice(&response.body).expect("JSON");
            if answer["state"]["kind"] != "available" {
                stop = json!({"at_line": steps[next].0 + 1, "operations_in_the_commit": end - next,
                    "state": answer["state"]});
                break;
            }
            commits += 1;
            taken = steps[end - 1].0 + 1;
            next = end;
        }
        let seconds = started.elapsed().as_secs_f64();
        client.close_route(route).await.expect("the route closes");
        println!(
            "{}",
            json!({"workspace": workspace, "lines_of_the_file": revisions.len(), "operations": steps.len(),
                "most_in_one_commit": group, "commits_taken": commits, "lines_that_stand": taken,
                "seconds": (seconds * 1000.0).round() / 1000.0, "staged": operator.is_some(), "stopped": stop})
        );
    });
}
