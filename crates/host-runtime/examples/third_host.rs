//! h189 outside seat: a host that is neither Pi nor OpenCode, on the daemon's plugin road.
//!
//! It reads one JSON command a line from standard input and writes one JSON line for each:
//! `{"open":{"name","harness","session","root","principal"?,"capabilities"?}}` opens a connection and a Context route,
//! `{"call":{"route","body","timeout_ms"?,"cancel_after_ms"?}}` sends `body` (with `session_id` and `project_root`
//! of the route where the body names none) and prints the answer with the bytes both ways,
//! `{"close":"name"}`, `{"sleep_ms":n}` and `{"status":"name"}`.
//!
//! Run: cargo run -p host-runtime --example third_host -- <connection-file>

use std::collections::BTreeMap;
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

struct Bound {
    client: Arc<Client>,
    route: ClientRoute,
    session: String,
    root: String,
}

fn text(value: &Value, key: &str) -> String {
    value
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned()
}

#[tokio::main]
async fn main() {
    let connection_file = PathBuf::from(std::env::args().nth(1).expect("connection file"));
    let mut routes: BTreeMap<String, Bound> = BTreeMap::new();
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line.expect("line");
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let command: Value = serde_json::from_str(&line).expect("a JSON command");
        let answer = if let Some(open) = command.get("open") {
            let started = Instant::now();
            let (name, root, session) = (
                text(open, "name"),
                text(open, "root"),
                text(open, "session"),
            );
            match Client::connect(&connection_file).await {
                Err(error) => json!({"open": name, "error": error.code()}),
                Ok(client) => {
                    let client = Arc::new(client);
                    let identity = RouteIdentity {
                        project_root: PathBuf::from(&root),
                        harness: text(open, "harness"),
                        session: session.clone(),
                        principal: open
                            .get("principal")
                            .and_then(Value::as_str)
                            .map(str::to_owned),
                        consumer_module_id: None,
                        consumer_launch_nonce: None,
                        consumer_capabilities: (open.get("capabilities").and_then(Value::as_array))
                            .map(|all| {
                                all.iter()
                                    .filter_map(Value::as_str)
                                    .map(str::to_owned)
                                    .collect()
                            })
                            .unwrap_or_default(),
                        admission_facts: None,
                        credential_fingerprints: Default::default(),
                        provider_addresses: Default::default(),
                    };
                    let target = RouteTarget {
                        module_id: (open.get("module").and_then(Value::as_str))
                            .unwrap_or("context")
                            .to_owned(),
                        kind: if open.get("management").is_some() {
                            TargetKind::ManagementSurface
                        } else {
                            TargetKind::ToolProvider
                        },
                    };
                    match client.open_route(target, identity).await {
                        Err(error) => {
                            json!({"open": name, "error": error.code(), "message": error.message()})
                        }
                        Ok(route) => {
                            let ms = started.elapsed().as_millis() as u64;
                            let daemon_ver = client.daemon_ver().to_owned();
                            routes.insert(
                                name.clone(),
                                Bound {
                                    client,
                                    route,
                                    session,
                                    root,
                                },
                            );
                            json!({"open": name, "ok": true, "ms": ms, "daemon_ver": daemon_ver})
                        }
                    }
                }
            }
        } else if let Some(call) = command.get("call") {
            let name = text(call, "route");
            let bound = routes.get(&name).expect("an open route");
            let mut body = call.get("body").cloned().unwrap_or_else(|| json!({}));
            let fields = body.as_object_mut().expect("a body object");
            fields
                .entry("session_id")
                .or_insert_with(|| json!(bound.session));
            if !call
                .get("no_root")
                .is_some_and(|v| v.as_bool() == Some(true))
            {
                fields
                    .entry("project_root")
                    .or_insert_with(|| json!(bound.root));
            }
            let method = text(&body, "method");
            let bytes = body.to_string().into_bytes();
            let sent = bytes.len();
            let cancellation = call
                .get("cancel_after_ms")
                .and_then(Value::as_u64)
                .map(|after| {
                    let token = CancellationToken::new();
                    let fire = token.clone();
                    tokio::spawn(async move {
                        tokio::time::sleep(Duration::from_millis(after)).await;
                        fire.cancel();
                    });
                    token
                });
            let options = RequestOptions {
                timeout: Duration::from_millis(
                    call.get("timeout_ms")
                        .and_then(Value::as_u64)
                        .unwrap_or(30_000),
                ),
                cancellation,
                ..RequestOptions::default()
            };
            let started = Instant::now();
            let result = bound.client.request(bound.route, bytes, options).await;
            let ms = started.elapsed().as_millis() as u64;
            match result {
                Ok(response) => {
                    let got = response.body.len();
                    let parsed: Value = serde_json::from_slice(&response.body)
                        .unwrap_or_else(|_| json!({"unparsed_bytes": got}));
                    json!({"call": method, "route": name, "sent_bytes": sent, "got_bytes": got, "ms": ms, "answer": parsed})
                }
                Err(error) => json!({
                    "call": method, "route": name, "sent_bytes": sent, "ms": ms,
                    "error": error.code(), "message": error.message(),
                    "outcome": format!("{:?}", error.outcome()),
                }),
            }
        } else if let Some(name) = command.get("close").and_then(Value::as_str) {
            match routes.remove(name) {
                Some(bound) => {
                    let closed = bound.client.close().await.is_ok();
                    json!({"close": name, "ok": closed})
                }
                None => json!({"close": name, "ok": false}),
            }
        } else if let Some(control) = command.get("control") {
            // One line to the fixture daemon's control socket, one line back.
            use std::io::{BufRead as _, BufReader, Write as _};
            let request =
                json!({"id": 1, "command": control.get("command").cloned().unwrap_or_default()});
            let answered = std::os::unix::net::UnixStream::connect(text(control, "path")).and_then(
                |mut stream| {
                    stream.set_read_timeout(Some(Duration::from_secs(30)))?;
                    stream.write_all(format!("{request}\n").as_bytes())?;
                    let mut line = String::new();
                    BufReader::new(stream).read_line(&mut line)?;
                    Ok(line)
                },
            );
            match answered {
                Ok(line) => {
                    json!({"control": serde_json::from_str::<Value>(&line).unwrap_or(json!(line))})
                }
                Err(error) => json!({"control_error": error.to_string()}),
            }
        } else if let Some(ms) = command.get("sleep_ms").and_then(Value::as_u64) {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            json!({"slept_ms": ms})
        } else if let Some(name) = command.get("status").and_then(Value::as_str) {
            let bound = routes.get(name).expect("an open route");
            match bound.client.host_status().await {
                Ok(status) => json!({"status": format!("{status:?}")}),
                Err(error) => json!({"status_error": error.code()}),
            }
        } else {
            json!({"unknown_command": command})
        };
        writeln!(out, "{answer}").expect("stdout");
        out.flush().expect("flush");
    }
}
