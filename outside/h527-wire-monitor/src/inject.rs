//! Planted faults of a client on its gateway's side, for the measurement alone.
//!
//! `wiretap inject <fault> -- <gateway program> [<argument>...]` stands between a client and its gateway, so that the
//! client and this program together are a client with one fault in what it writes. Each fault leaves the answers that
//! the client reads as the gateway gave them, but for the request id where the fault changed it, so the client's caller
//! sees nothing of it. The faults:
//!
//! - `none`: every line as it came, the control.
//! - `reuse-id`: every request goes out under the one request id `r`.
//! - `id-from-handle`: every request that holds a handle goes out under a request id that begins with that handle.
//! - `resend-denied`: a request that is answered `denied` goes out once more, unchanged but for its id.
//! - `write-ungated`: on a binding of version 1 a `write` of `memory` goes out ahead of every Find.

use std::collections::{HashMap, HashSet, VecDeque};
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::process::{ChildStdin, Command, ExitCode, Stdio};
use std::sync::{Arc, Mutex, PoisonError};

use serde_json::{Map, Value, json};

use crate::behind_the_dashes;

#[derive(Default)]
struct State {
    gateway: Option<ChildStdin>,
    /// `reuse-id`: the ids of the lines that went out under `r`, in their order.
    original: VecDeque<String>,
    /// `id-from-handle`: the id a line went out under, and the id it came with.
    renamed: HashMap<String, String>,
    /// The ids of this program's own lines, whose answers the client is not shown.
    own: HashSet<String>,
    /// `resend-denied`: each request by the id it came with.
    sent: HashMap<String, Value>,
    /// The version of the bound answer, once one came.
    version: Option<u64>,
    counter: u64,
}

impl State {
    fn send(&mut self, line: &[u8]) {
        if let Some(gateway) = self.gateway.as_mut() {
            let _ = gateway
                .write_all(line)
                .and_then(|()| gateway.write_all(b"\n"));
            let _ = gateway.flush();
        }
    }
}

fn body(value: &mut Value) -> Option<(String, &mut Map<String, Value>)> {
    let object = value.as_object_mut()?;
    if object.len() != 1 {
        return None;
    }
    let (operation, body) = object.iter_mut().next()?;
    Some((operation.clone(), body.as_object_mut()?))
}

fn encoded(value: &Value) -> Vec<u8> {
    serde_json::to_vec(value).unwrap_or_default()
}

/// What goes to the gateway for one line of the client's.
fn outgoing(fault: &str, line: Vec<u8>, state: &mut State) -> Vec<Vec<u8>> {
    let Ok(mut value) = serde_json::from_slice::<Value>(&line) else {
        return vec![line];
    };
    let Some((operation, request)) = body(&mut value) else {
        return vec![line];
    };
    let id = request
        .get("request_id")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let handle = request
        .get("handle")
        .and_then(Value::as_str)
        .map(str::to_owned);
    match (fault, id) {
        ("reuse-id", Some(id)) => {
            state.original.push_back(id);
            request.insert("request_id".to_owned(), json!("r"));
            vec![encoded(&value)]
        }
        ("id-from-handle", Some(id)) => {
            let Some(handle) = handle else {
                return vec![line];
            };
            state.counter += 1;
            let mut new = format!("{handle}-{}", state.counter);
            while new.len() > 128 {
                new.remove(0);
            }
            state.renamed.insert(new.clone(), id);
            request.insert("request_id".to_owned(), json!(new));
            vec![encoded(&value)]
        }
        ("resend-denied", Some(id)) => {
            state.sent.insert(id, value.clone());
            vec![line]
        }
        ("write-ungated", Some(_)) if operation == "find" && state.version == Some(1) => {
            state.counter += 1;
            let own = format!("inject-w-{}", state.counter);
            let write_id = format!("inject-{}-{}", std::process::id(), state.counter);
            let content =
                json!({"category": "FACT", "summary": "a planted write", "rationale": ""});
            let write = json!({"write": {"request_id": own, "handle": handle.unwrap_or_default(), "source": "memory",
                "write_id": write_id, "deadline_ms": 1000, "put": {"content": content}}});
            state.own.insert(own);
            vec![encoded(&write), line]
        }
        _ => vec![line],
    }
}

/// What the client is shown for one line of the gateway's: the line, a changed line, or nothing.
fn incoming(fault: &str, line: Vec<u8>, state: &mut State) -> Option<Vec<u8>> {
    let Ok(mut value) = serde_json::from_slice::<Value>(&line) else {
        return Some(line);
    };
    let id = value
        .get("request_id")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let Some(id) = id else {
        return Some(line);
    };
    if state.own.remove(&id) {
        return None;
    }
    if value.get("refusal").is_none()
        && value.get("handle").is_some()
        && let Some(version) = value.get("version").and_then(Value::as_u64)
    {
        state.version.get_or_insert(version);
    }
    match fault {
        "reuse-id" if id == "r" => {
            let original = state.original.pop_front()?;
            value["request_id"] = json!(original);
            Some(encoded(&value))
        }
        "id-from-handle" => match state.renamed.remove(&id) {
            Some(original) => {
                value["request_id"] = json!(original);
                Some(encoded(&value))
            }
            None => Some(line),
        },
        "resend-denied" => {
            if value.get("outcome").and_then(Value::as_str) == Some("denied")
                && let Some(mut again) = state.sent.get(&id).cloned()
                && let Some((_, request)) = body(&mut again)
            {
                let own = format!("{id}-again");
                let own: String = own
                    .chars()
                    .rev()
                    .take(128)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect();
                request.insert("request_id".to_owned(), json!(own));
                state.own.insert(own);
                state.send(&encoded(&again));
            }
            Some(line)
        }
        _ => Some(line),
    }
}

pub fn main(args: &[OsString]) -> ExitCode {
    let (own, command) = behind_the_dashes(args);
    let ([fault], [program, arguments @ ..]) = (own, command) else {
        eprintln!("usage: wiretap inject <fault> -- <gateway program> [<argument>...]");
        return ExitCode::from(2);
    };
    let fault = fault.to_string_lossy().into_owned();
    let known = [
        "none",
        "reuse-id",
        "id-from-handle",
        "resend-denied",
        "write-ungated",
    ];
    if !known.contains(&fault.as_str()) {
        eprintln!("wiretap inject: the faults are {}", known.join(", "));
        return ExitCode::from(2);
    }
    let child = Command::new(program)
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn();
    let Ok(mut child) = child else {
        eprintln!("wiretap inject: the gateway did not start");
        return ExitCode::from(3);
    };
    let (Some(to_gateway), Some(from_gateway)) = (child.stdin.take(), child.stdout.take()) else {
        return ExitCode::from(3);
    };
    let state = Arc::new(Mutex::new(State {
        gateway: Some(to_gateway),
        ..State::default()
    }));
    let (requests, of_requests) = (Arc::clone(&state), fault.clone());
    std::thread::spawn(move || {
        for line in std::io::stdin().lock().split(b'\n') {
            let Ok(line) = line else { break };
            let mut state = requests.lock().unwrap_or_else(PoisonError::into_inner);
            for line in outgoing(&of_requests, line, &mut state) {
                state.send(&line);
            }
        }
        requests
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .gateway = None;
    });
    let mut output = std::io::stdout().lock();
    for line in BufReader::new(from_gateway).split(b'\n') {
        let Ok(line) = line else { break };
        let shown = incoming(
            &fault,
            line,
            &mut state.lock().unwrap_or_else(PoisonError::into_inner),
        );
        if let Some(shown) = shown
            && output
                .write_all(&shown)
                .and_then(|()| output.write_all(b"\n"))
                .and_then(|()| output.flush())
                .is_err()
        {
            break;
        }
    }
    let code = child.wait().ok().and_then(|status| status.code());
    std::process::exit(code.unwrap_or(1));
}
