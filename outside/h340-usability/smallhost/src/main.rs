//! smallhost: a small third host of seat h340.
//!
//! It connects to the daemon of one data root with the managed Rust client, and then reads one JSON command a line
//! from standard input and writes one JSON line for each on standard output:
//!
//! - `{"open":{"name":"r","project_root":"/p","session":"s","harness":"cli","principal":"x"}}` opens a Context route.
//! - `{"send":{"method":...},"route":"r","timeout_ms":30000,"save":{"lease":"/lease"}}` sends one request on the route;
//!   `session_id` and `project_root` are filled from the route where the body holds none; `save` keeps values of the
//!   answer (by JSON pointer) as variables. A string `${name}` in a later body is replaced by the variable.
//! - `{"run":{"work":"w","script":"good","delay_ms":0,"deadline_ms":90000},"save_as":"out"}` runs a kept piece of
//!   work on the scripted provider under this host's own deadline and meter; the output is kept as a variable.
//! - `{"sleep_ms":1000}`, `{"close_route":"r"}`, `{"close":true}`, `{"die":true}` (exit at once, no goodbye),
//!   `{"meter":true}` (prints this host's own account).

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use host_runtime::{Client, ClientRoute, RequestOptions, RouteIdentity, RouteTarget, TargetKind};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, BufReader};

struct Opened {
    route: ClientRoute,
    project_root: String,
    session: String,
}

#[derive(Default)]
struct Meter {
    calls: u64,
    input_tokens: u64,
    output_tokens: u64,
    cancelled_by_own_deadline: u64,
}

/// Four bytes a token: the estimate this host bills by. It is the host's own account, and no figure of the product.
fn tokens(text: &str) -> u64 {
    (text.len() as u64).div_ceil(4)
}

fn substitute(value: &mut Value, vars: &HashMap<String, Value>) {
    match value {
        Value::String(text) => {
            if let Some(name) = text
                .strip_prefix("${")
                .and_then(|rest| rest.strip_suffix('}'))
                && let Some(var) = vars.get(name)
            {
                *value = var.clone();
                return;
            }
            for (name, var) in vars {
                let mark = format!("${{{name}}}");
                if text.contains(&mark) {
                    let with = var
                        .as_str()
                        .map(str::to_owned)
                        .unwrap_or_else(|| var.to_string());
                    *text = text.replace(&mark, &with);
                }
            }
        }
        Value::Array(items) => items.iter_mut().for_each(|item| substitute(item, vars)),
        Value::Object(members) => members.values_mut().for_each(|item| substitute(item, vars)),
        _ => {}
    }
}

fn say(n: u64, start: Instant, began: Instant, what: Value) {
    let wall = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|at| at.as_millis() as u64 % 100_000_000)
        .unwrap_or(0);
    let mut line = json!({"n": n, "t_ms": start.elapsed().as_millis() as u64, "ms": began.elapsed().as_millis() as u64, "wall": wall});
    if let (Some(line), Some(what)) = (line.as_object_mut(), what.as_object()) {
        line.extend(what.clone());
    }
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{line}");
    let _ = out.flush();
}

#[tokio::main]
async fn main() {
    let mut args = std::env::args().skip(1);
    let data_root = PathBuf::from(args.next().expect("usage: smallhost <data root>"));
    let connection_file = data_root.join("eidnara/run/connection.json");
    let start = Instant::now();
    let client = match Client::connect(&connection_file).await {
        Ok(client) => client,
        Err(error) => {
            say(0, start, start, json!({"connect_error": error.code()}));
            std::process::exit(2);
        }
    };
    say(0, start, start, json!({"connected": client.daemon_ver()}));
    let mut routes: HashMap<String, Opened> = HashMap::new();
    let mut vars: HashMap<String, Value> = HashMap::new();
    let mut meter = Meter::default();
    let mut lines = BufReader::new(tokio::io::stdin()).lines();
    let mut n = 0u64;
    while let Ok(Some(line)) = lines.next_line().await {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        n += 1;
        let began = Instant::now();
        let mut command: Value = match serde_json::from_str(&line) {
            Ok(command) => command,
            Err(error) => {
                say(n, start, began, json!({"bad_command": error.to_string()}));
                continue;
            }
        };
        substitute(&mut command, &vars);
        if let Some(open) = command.get("open") {
            let text = |name: &str| open.get(name).and_then(Value::as_str).map(str::to_owned);
            let project_root = text("project_root").expect("open.project_root");
            let session = text("session").expect("open.session");
            let identity = RouteIdentity {
                project_root: PathBuf::from(&project_root),
                harness: text("harness").unwrap_or_else(|| "cli".to_owned()),
                session: session.clone(),
                principal: text("principal"),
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
            match client.open_route(target, identity).await {
                Ok(route) => {
                    let name = text("name").unwrap_or_else(|| "r".to_owned());
                    routes.insert(
                        name.clone(),
                        Opened {
                            route,
                            project_root,
                            session,
                        },
                    );
                    say(n, start, began, json!({"opened": name}));
                }
                Err(error) => say(
                    n,
                    start,
                    began,
                    json!({"open_error": error.code(), "message": error.message()}),
                ),
            }
        } else if let Some(body) = command.get("send") {
            let name = command.get("route").and_then(Value::as_str).unwrap_or("r");
            let Some(opened) = routes.get(name) else {
                say(n, start, began, json!({"no_route": name}));
                continue;
            };
            let mut body = body.clone();
            if let Some(members) = body.as_object_mut() {
                members
                    .entry("session_id")
                    .or_insert_with(|| json!(opened.session));
                members
                    .entry("project_root")
                    .or_insert_with(|| json!(opened.project_root));
            }
            let timeout = command
                .get("timeout_ms")
                .and_then(Value::as_u64)
                .unwrap_or(30_000);
            let options = RequestOptions {
                timeout: Duration::from_millis(timeout),
                ..RequestOptions::default()
            };
            match client
                .request(opened.route, body.to_string().into_bytes(), options)
                .await
            {
                Ok(response) => {
                    let answer: Value = serde_json::from_slice(&response.body).unwrap_or_else(
                        |_| json!({"unparsed": String::from_utf8_lossy(&response.body)}),
                    );
                    if let Some(save) = command.get("save").and_then(Value::as_object) {
                        for (var, pointer) in save {
                            let found =
                                pointer.as_str().and_then(|pointer| answer.pointer(pointer));
                            vars.insert(var.clone(), found.cloned().unwrap_or(Value::Null));
                        }
                    }
                    if let Some(var) = command.get("save_as").and_then(Value::as_str) {
                        vars.insert(var.to_owned(), answer.clone());
                    }
                    let quiet = command
                        .get("quiet")
                        .and_then(Value::as_bool)
                        .unwrap_or(false);
                    let shown = if quiet { brief(&answer) } else { answer };
                    say(
                        n,
                        start,
                        began,
                        json!({"method": body.get("method"), "answer": shown}),
                    );
                }
                Err(error) => say(
                    n,
                    start,
                    began,
                    json!({"method": body.get("method"), "error": error.code(), "outcome": error.outcome().to_string(), "message": error.message()}),
                ),
            }
        } else if let Some(body) = command.get("poll") {
            // Repeats one request until the answer's `state` is the word asked for, or the time is up; a line is
            // written for each change of the answer's state alone.
            let name = command.get("route").and_then(Value::as_str).unwrap_or("r");
            let Some(opened) = routes.get(name) else {
                say(n, start, began, json!({"no_route": name}));
                continue;
            };
            let mut body = body.clone();
            if let Some(members) = body.as_object_mut() {
                members
                    .entry("session_id")
                    .or_insert_with(|| json!(opened.session));
                members
                    .entry("project_root")
                    .or_insert_with(|| json!(opened.project_root));
            }
            let until = command
                .get("until_state")
                .and_then(Value::as_str)
                .unwrap_or("work")
                .to_owned();
            let every = command
                .get("every_ms")
                .and_then(Value::as_u64)
                .unwrap_or(1_000);
            let max = command
                .get("max_ms")
                .and_then(Value::as_u64)
                .unwrap_or(60_000);
            let (mut polls, mut last, mut reached) = (0u64, String::new(), false);
            while began.elapsed() < Duration::from_millis(max) {
                polls += 1;
                let options = RequestOptions {
                    timeout: Duration::from_millis(30_000),
                    ..RequestOptions::default()
                };
                let (state, answer) = match client
                    .request(opened.route, body.to_string().into_bytes(), options)
                    .await
                {
                    Ok(response) => {
                        let answer: Value =
                            serde_json::from_slice(&response.body).unwrap_or(Value::Null);
                        (
                            answer
                                .get("state")
                                .and_then(Value::as_str)
                                .unwrap_or("?")
                                .to_owned(),
                            answer,
                        )
                    }
                    Err(error) => (format!("error:{}", error.code()), Value::Null),
                };
                if state != last {
                    say(
                        n,
                        start,
                        began,
                        json!({"poll": polls, "state": state, "answer": brief(&answer)}),
                    );
                    last = state.clone();
                }
                if state == until {
                    if let Some(save) = command.get("save").and_then(Value::as_object) {
                        for (var, pointer) in save {
                            let found =
                                pointer.as_str().and_then(|pointer| answer.pointer(pointer));
                            vars.insert(var.clone(), found.cloned().unwrap_or(Value::Null));
                        }
                    }
                    if let Some(var) = command.get("save_as").and_then(Value::as_str) {
                        vars.insert(var.to_owned(), answer.clone());
                    }
                    reached = true;
                    break;
                }
                tokio::time::sleep(Duration::from_millis(every)).await;
            }
            say(
                n,
                start,
                began,
                json!({"poll_done": until, "reached": reached, "polls": polls}),
            );
        } else if let Some(run) = command.get("run") {
            let work = run
                .get("work")
                .and_then(Value::as_str)
                .and_then(|name| vars.get(name))
                .cloned();
            let Some(work) = work else {
                say(n, start, began, json!({"run_error": "no such work"}));
                continue;
            };
            let (output, report) = provider::run(&work, run, &mut meter).await;
            if let Some(var) = command.get("save_as").and_then(Value::as_str) {
                vars.insert(
                    var.to_owned(),
                    output.map(Value::String).unwrap_or(Value::Null),
                );
            }
            say(n, start, began, report);
        } else if let Some(ms) = command.get("sleep_ms").and_then(Value::as_u64) {
            tokio::time::sleep(Duration::from_millis(ms)).await;
            say(n, start, began, json!({"slept_ms": ms}));
        } else if let Some(name) = command.get("close_route").and_then(Value::as_str) {
            let closed = match routes.remove(name) {
                Some(opened) => client
                    .close_route(opened.route)
                    .await
                    .map_err(|error| error.code().to_owned()),
                None => Err("no_route".to_owned()),
            };
            say(
                n,
                start,
                began,
                json!({"closed_route": name, "result": format!("{closed:?}")}),
            );
        } else if command.get("host_status").is_some() {
            let shown = match client.host_status().await {
                Ok(snapshot) => {
                    let context = snapshot
                        .metrics
                        .pointer("/components/context")
                        .cloned()
                        .unwrap_or(Value::Null);
                    let queue = context.pointer("/metrics/memory_capture").cloned();
                    match (command.get("host_status").and_then(Value::as_str), queue) {
                        (Some("full"), _) | (_, None) => json!({"host_status": snapshot.metrics}),
                        (_, Some(queue)) => json!({"capture_queue": queue}),
                    }
                }
                Err(error) => json!({"host_status_error": error.code()}),
            };
            say(n, start, began, shown);
        } else if command.get("meter").is_some() {
            say(n, start, began, meter_json(&meter));
        } else if command.get("die").is_some() {
            say(
                n,
                start,
                began,
                json!({"died": true, "meter": meter_json(&meter)}),
            );
            std::process::exit(9);
        } else if command.get("close").is_some() {
            break;
        } else {
            say(n, start, began, json!({"unknown_command": command}));
        }
    }
    let began = Instant::now();
    let closed = client.close().await.map_err(|error| error.code());
    say(
        n + 1,
        start,
        began,
        json!({"closed": format!("{closed:?}"), "meter": meter_json(&meter)}),
    );
}

fn meter_json(meter: &Meter) -> Value {
    json!({"own_meter": {"calls": meter.calls, "input_tokens": meter.input_tokens, "output_tokens": meter.output_tokens,
        "cancelled_by_own_deadline": meter.cancelled_by_own_deadline}})
}

/// The answer with each long string cut, for a log a person reads.
fn brief(answer: &Value) -> Value {
    match answer {
        Value::String(text) if text.len() > 160 => {
            let cut = text
                .char_indices()
                .map(|(at, _)| at)
                .take_while(|at| *at <= 120)
                .last()
                .unwrap_or(0);
            json!(format!("{}… [{} bytes]", &text[..cut], text.len()))
        }
        Value::Array(items) => Value::Array(items.iter().map(brief).collect()),
        Value::Object(members) => Value::Object(
            members
                .iter()
                .map(|(name, item)| (name.clone(), brief(item)))
                .collect(),
        ),
        other => other.clone(),
    }
}

mod provider;
