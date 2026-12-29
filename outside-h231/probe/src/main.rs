//! Seat h231: the roads of a plugin's route, driven against a running daemon over the internal host wire, as the
//! tree's own isolation target drives them (`crates/daemon/tests/portable_isolation/case1.rs`, `harness.rs`).
//! No model is called: the extraction that a plugin's capture worker would get from its model is written here, as a
//! scripted model would answer it.
//!
//! usage: h231-probe <data root> <project root> <command> <harness> <session> <principal or -> <args...>
//!   typed <message> <quote> <category>   a typed message, captured with a scripted extraction
//!   tool <object id> <summary> <kind>    one `kernel.commit` insert, as the memory tool writes
//!   pass <needle>                        one transform pass; the strings of the answer that hold the needle
//!   list <needle>                        `kernel.read` of the explicit-search surface; the rows that hold the needle

use std::path::Path;
use std::time::Duration;

use host_runtime::{Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

fn route_request(method: &str, session: &str, project: &Path) -> Value {
    json!({"method": method, "session_id": session, "project_root": project.to_str().unwrap()})
}

async fn send(client: &Client, route: ClientRoute, body: Value) -> Value {
    let options = RequestOptions { timeout: Duration::from_secs(30), ..RequestOptions::default() };
    let bytes = serde_json::to_vec(&body).expect("request serializes");
    match client.request(route, bytes, options).await {
        Ok(response) => serde_json::from_slice(&response.body).expect("response JSON"),
        Err(error) => json!({"call_error": format!("{error:?}")}),
    }
}

fn holding(answer: &Value, needle: &str, found: &mut Vec<String>) {
    match answer {
        Value::String(text) if text.contains(needle) => found.push(text.clone()),
        Value::Array(values) => values.iter().for_each(|value| holding(value, needle, found)),
        Value::Object(members) => members.values().for_each(|value| holding(value, needle, found)),
        _ => {}
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [root, project, command, harness, session, principal, rest @ ..] = &args[..] else {
        panic!("usage: <data root> <project root> <command> <harness> <session> <principal or -> <args...>");
    };
    let project = Path::new(project);
    let connection = host_runtime::runtime_dir_path(Some(Path::new(root)))
        .expect("the runtime directory")
        .join(host_runtime::CONNECTION_FILE_NAME);
    let client = Client::connect(connection).await.expect("the client connects");
    let identity = RouteIdentity {
        project_root: project.to_path_buf(),
        harness: harness.clone(),
        session: session.clone(),
        principal: (principal != "-").then(|| principal.clone()),
        consumer_module_id: None,
        consumer_launch_nonce: None,
        consumer_capabilities: Vec::new(),
        admission_facts: None,
        credential_fingerprints: Default::default(),
        provider_addresses: Default::default(),
    };
    let target = RouteTarget { module_id: "context".to_owned(), kind: TargetKind::ToolProvider };
    let route = match client.open_route(target, identity).await {
        Ok(route) => route,
        Err(error) => {
            println!("route refused: {error:?}");
            return;
        }
    };
    match (command.as_str(), rest) {
        ("typed", [message, quote, category]) => {
            let id = format!("{session}-typed");
            let mut capture = route_request("memory.capture", session, project);
            capture["messages"] = json!([{"id": id, "role": "user", "text": message}]);
            let accepted = send(&client, route, capture).await;
            println!("memory.capture -> state={} jobs={}", accepted["state"], accepted["jobs"].as_array().map_or(0, Vec::len));
            let work = send(&client, route, route_request("memory.capture.next", session, project)).await;
            println!("memory.capture.next -> state={}", work["state"]);
            if work["state"] != "work" {
                println!("  {work}");
            } else {
                let prompt: Value = serde_json::from_str(work["prompt"].as_str().unwrap_or("null")).unwrap_or(Value::Null);
                let offered = prompt["messages"].as_array().cloned().unwrap_or_default();
                println!("  offered messages: {}", offered.len());
                let decisions: Vec<Value> = offered
                    .iter()
                    .map(|offer| {
                        let hers = offer["text"].as_str().is_some_and(|text| text.contains(quote.as_str()));
                        let memory = json!({"category": category, "content": quote, "quote": quote, "speaker": "user", "lifetime": "lasting"});
                        json!({"message_id": offer["id"], "memories": if hers { json!([memory]) } else { json!([]) }})
                    })
                    .collect();
                let extraction = json!({"version": 1, "decisions": decisions});
                let mut submit = route_request("memory.capture.submit", session, project);
                submit["lease"] = work["lease"].clone();
                submit["model"] = work["model"].clone();
                submit["output"] = json!(extraction.to_string());
                let processed = send(&client, route, submit).await;
                println!("memory.capture.submit -> {processed}");
            }
        }
        ("tool", [object_id, summary, kind]) => {
            let operations = vec![json!({"op": "insert_decision", "spec": {
                "decision_id": format!("dec-{object_id}"),
                "object_id": object_id,
                "domain_id": "memory",
                "decision_kind": kind,
                "payload": {"summary": summary, "rationale": ""},
                "source_id": "eidnara_memory",
                "source_revision": 1,
            }})];
            let digest = sha256_hex(serde_json::to_string(&operations).unwrap().as_bytes());
            let mut request = route_request("kernel.commit", session, project);
            request["intent"] = json!({"producer": "plugin", "operation_key": object_id, "request_digest": digest,
                "actor": format!("agent:{harness}"), "cause": "eidnara_memory"});
            request["tokens"] = json!([]);
            request["operations"] = json!(operations);
            request["source_kind"] = json!("assistant");
            let answer = send(&client, route, request).await;
            println!("kernel.commit -> state={} {}", answer["state"], answer.get("call_error").map_or(String::new(), Value::to_string));
        }
        ("pass", [needle]) => {
            let content = json!([{"kind": {"type": "text", "text": "Please tidy the README headings."}}]);
            let request = json!({
                "kind": "transform", "boundary": null, "base_revision": "base-1", "serializer_profile": "owned-llmrunner",
                "session_id": session, "render_config": "config-1",
                "messages": [{"mid": "m-1", "ck": {"role": "user", "content": content}}],
            });
            let answer = send(&client, route, request).await;
            let mut found = Vec::new();
            holding(&answer, needle, &mut found);
            println!("transform -> status={} project_memory={} strings holding the needle: {}", answer["status"], answer["project_memory"]["kind"], found.len());
            for text in found {
                let whole = std::env::var_os("H231_WHOLE").is_some();
                for line in text.lines().filter(|line| whole || line.contains(needle.as_str())) {
                    println!("  | {line}");
                }
            }
        }
        ("list", [needle]) => {
            let mut request = route_request("kernel.read", session, project);
            request["surface"] = json!("explicit_search");
            request["as_of"] = Value::Null;
            request["gated"] = json!(false);
            let read = send(&client, route, request).await;
            let rows = read["rows"].as_array().cloned().unwrap_or_default();
            println!("kernel.read explicit_search -> state={} rows={}", read["state"]["kind"], rows.len());
            for row in rows.iter().filter(|row| row.to_string().contains(needle.as_str())) {
                if std::env::var_os("H231_RAW").is_some() {
                    println!("  raw {row}");
                }
                println!("  | scope_id={} object_id={} kind={} summary={} attribution={}",
                    row["scope_id"], row["object"]["object_id"], row["decision"]["decision_kind"],
                    row["decision"]["payload"]["summary"], json!({"author": row["decision"]["payload"]["author"], "applies_to": row["decision"]["payload"]["applies_to"], "source_kind": row["object"]["source_kind"], "source_id": row["object"]["source_id"], "visibility": row["visibility"]}));
            }
        }
        _ => panic!("unknown command or wrong arguments: {command}"),
    }
    let _ = client.close_route(route).await;
}
