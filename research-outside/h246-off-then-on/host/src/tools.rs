//! The gateway's tool mode as a third road behind the return: `eidnara-host gateway --tools '<bind>'`, which binds at
//! its launch and serves `memory_find` and `memory_read` as two tools of the Model Context Protocol. The caller of a
//! tool is shown no answer of the launch's Bind.

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{Child, ChildStdin, ChildStdout, Stdio};

use serde_json::{Value, json};

use crate::site::Site;

pub struct Tools {
    child: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
    sent: u64,
}

impl Tools {
    /// Launches the server under `site` with `bind`, the fields of a Bind request, and completes the protocol's
    /// handshake; `None` where the launch does not bind or the handshake has no answer.
    pub fn launch(site: &Site, bind: &Value, log: &std::path::Path) -> Option<Self> {
        let log = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
            .ok()?;
        let mut child = site
            .command(&["gateway", "--tools", &bind.to_string()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(log)
            .spawn()
            .ok()?;
        let input = child.stdin.take()?;
        let output = BufReader::new(child.stdout.take()?);
        let mut tools = Self {
            child,
            input,
            output,
            sent: 0,
        };
        let hello = json!({"protocolVersion": "2025-11-25", "capabilities": {},
            "clientInfo": {"name": "offon-host", "version": "0"}});
        tools.ask("initialize", &hello)?;
        let ready = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        writeln!(tools.input, "{ready}").ok()?;
        Some(tools)
    }

    /// One request and the `result` of its reply.
    fn ask(&mut self, method: &str, params: &Value) -> Option<Value> {
        self.sent += 1;
        let request =
            json!({"jsonrpc": "2.0", "id": self.sent, "method": method, "params": params});
        writeln!(self.input, "{request}").ok()?;
        self.input.flush().ok()?;
        let mut line = String::new();
        if self.output.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let reply: Value = serde_json::from_str(&line).ok()?;
        (reply["id"] == json!(self.sent)).then(|| reply["result"].clone())
    }

    /// A call of one tool: the contract's answer, which the result holds whole as `structuredContent`.
    fn call(&mut self, name: &str, arguments: &Value) -> Value {
        let result = self.ask("tools/call", &json!({"name": name, "arguments": arguments}));
        result.map_or(Value::Null, |result| result["structuredContent"].clone())
    }

    pub fn find(&mut self, query: &str, limit: u32) -> Value {
        self.call(
            "memory_find",
            &json!({"query": query, "sources": ["memory"], "limit": limit}),
        )
    }

    pub fn read(&mut self, key: &str, revision: u64) -> Value {
        self.call(
            "memory_read",
            &json!({"source": "memory", "key": key, "revision": revision}),
        )
    }
}

impl Drop for Tools {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// How a `memory_find` answer holds the record `key` that the host kept at `revision`, in the words of the other roads.
pub fn find_cell(answer: &Value, key: &str, revision: u64) -> String {
    let Some(results) = answer["results"].as_array() else {
        return format!("gap: {}", answer["refusal"].as_str().unwrap_or("no answer"));
    };
    let report = answer["sources"]
        .as_array()
        .and_then(|reports| reports.first());
    let outcome = report
        .and_then(|report| report["outcome"].as_str())
        .unwrap_or("no report");
    match results.iter().find(|result| result["key"] == key) {
        Some(result) if result["revision"] == json!(revision) => {
            "present at the kept revision".to_owned()
        }
        Some(result) => format!("present at revision {}", result["revision"]),
        None if outcome == "complete" => "absent".to_owned(),
        None => format!("gap: {outcome}"),
    }
}

/// A `memory_read` answer's word, in the words of the other roads.
pub fn read_cell(answer: &Value) -> String {
    match answer["outcome"].as_str() {
        Some("changed") => format!("changed (revision {})", answer["revision"]),
        Some(outcome) => outcome.to_owned(),
        None => format!("gap: {}", answer["refusal"].as_str().unwrap_or("no answer")),
    }
}
