//! A harness that can only call tools, in a gateway's place: it reads the contract's request lines on its standard
//! input and writes answer lines on its standard output, as a gateway does, and behind it stands `gateway --tools`,
//! which it gives each request as a tool call. `tests/portable_build.rs` runs the conformance suite's case files
//! through it. It links the contract crate and `serde_json` alone, so nothing of the gateway judges itself.
//!
//! `tool_caller <gateway program> gateway [<argument>...]` starts the server at its input's Bind, with that Bind's
//! request as the launch and the arguments behind it, and shakes hands with it. The Bind's answer holds `version` and
//! `capabilities` as the server's log has them, a handle of the program's own and the line's scope; a launch that does
//! not bind is answered with the log's refusal. A Find or a Read is one call, without the members the server states
//! itself, and the JSON of its result's first text block, less the tool mode's own `next_steps`, is the answer, under
//! the line's request id. The server works each call under its launch's one deadline, the default, and not under the
//! line's. The program ends at the end of its input, with status 0 where its server then ended with 0 or no launch
//! bound, and else with 1; a server that ends earlier shows at the next line alone.
//! A line that it gives no call ends it with status 1: one the contract does not define, a second Bind, a line of any
//! operation but Bind, Find and Read, and a Find or a Read under another handle.
//!
//! Where `TOOL_CALLER_LOG` names a file, the program appends the line `call` to it for each call.

use std::error::Error;
use std::io::{BufRead, BufReader, Lines, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, ExitCode, Stdio};
use std::time::{SystemTime, UNIX_EPOCH};

use portable_contract::{
    Answer, BindRequest, FindAnswer, ReadAnswer, Request, decode_answer, decode_request,
};
use serde_json::{Value, json};

type Failure = Box<dyn Error>;

struct Server {
    child: Child,
    input: ChildStdin,
    output: Lines<BufReader<ChildStdout>>,
    requests: u64,
    /// The binding's handle, which is this program's and not the server's: another for each process.
    handle: String,
}

impl Server {
    /// Starts the server with `bind` as its launch, and returns it where it bound, with its log's line of the launch.
    fn launch(command: &[String], bind: &Value) -> Result<(Option<Self>, Value), Failure> {
        let [program, gateway, arguments @ ..] = command else {
            return Err("no gateway program is named".into());
        };
        let mut child = Command::new(program)
            .args([gateway, "--tools", &bind.to_string()])
            .args(arguments)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut log = BufReader::new(child.stderr.take().ok_or("no log")?).lines();
        let launched = loop {
            let line = log.next().ok_or("the log holds no line of the launch")??;
            let note = serde_json::from_str::<Value>(&line).unwrap_or_default();
            if note["event"] == "answered" {
                break note;
            }
        };
        std::thread::spawn(move || log.for_each(drop));
        if launched["outcome"] != "bound" {
            child.wait()?;
            return Ok((None, launched));
        }
        let mut server = Self {
            input: child.stdin.take().ok_or("no input")?,
            output: BufReader::new(child.stdout.take().ok_or("no output")?).lines(),
            child,
            requests: 0,
            handle: handle()?,
        };
        let offer = json!({"protocolVersion": "2025-11-25", "capabilities": {},
            "clientInfo": {"name": "tool_caller", "version": "1"}});
        let revision = &server.request("initialize", &offer)?["protocolVersion"];
        if revision != "2025-11-25" {
            return Err("the server serves another revision".into());
        }
        let initialized = json!({"jsonrpc": "2.0", "method": "notifications/initialized"});
        writeln!(server.input, "{initialized}")?;
        Ok((Some(server), launched))
    }

    fn request(&mut self, method: &str, params: &Value) -> Result<Value, Failure> {
        self.requests += 1;
        let id = self.requests;
        let request = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.input, "{request}")?;
        let line = self.output.next().ok_or("the server's output ended")??;
        let mut reply: Value = serde_json::from_str(&line)?;
        // The reason repeats nothing of the reply, which can hold a memory.
        if reply["id"] != id {
            return Err("the server replied to another id".into());
        }
        if !reply["result"].is_object() {
            return Err("the server replied with no result".into());
        }
        Ok(reply["result"].take())
    }

    /// The answer to a Find or a Read with the members of `body`, through one call of `tool`.
    fn call<T: Answer>(&mut self, tool: &str, mut body: Value) -> Result<Value, Failure> {
        let members = body.as_object_mut().ok_or("no request")?;
        let request_id = members.remove("request_id").ok_or("no request id")?;
        if members.remove("handle") != Some(self.handle.clone().into()) {
            return Err("no call carries another handle".into());
        }
        members.remove("deadline_ms");
        let result = self.request("tools/call", &json!({"name": tool, "arguments": body}))?;
        if let Some(path) = std::env::var_os("TOOL_CALLER_LOG") {
            let mut log = std::fs::File::options()
                .append(true)
                .create(true)
                .open(path)?;
            writeln!(log, "call")?;
        }
        let text = result["content"][0]["text"].as_str();
        let text = text.ok_or("the result holds no text")?;
        decode_answer::<T>(text.as_bytes()).ok_or("the first text block is no answer")?;
        let mut answer: Value = serde_json::from_str(text)?;
        let members = answer.as_object_mut().ok_or("the result holds no answer")?;
        // The tool mode's own member, which the contract's answer has not.
        members.remove("next_steps");
        members.insert("request_id".to_owned(), request_id);
        Ok(answer)
    }
}

fn handle() -> Result<String, Failure> {
    let since = SystemTime::now().duration_since(UNIX_EPOCH)?;
    Ok(format!("tools-{}-{}", std::process::id(), since.as_nanos()))
}

/// The answer to `bind` from the server's log, under `handle` where the server bound.
fn bound(bind: &BindRequest, launched: &Value, handle: Option<&str>) -> Value {
    let Some(handle) = handle else {
        let mut refused = json!({"request_id": bind.request_id, "refusal": launched["outcome"]});
        if let Some(versions) = launched.get("versions") {
            refused["versions"] = versions.clone();
        }
        return refused;
    };
    json!({
        "request_id": bind.request_id,
        "version": launched["version"],
        "handle": handle,
        "capabilities": launched["capabilities"],
        "scope": {"workspace": bind.workspace, "principal": bind.principal},
    })
}

/// Serves the input to its end; whether the server, where one bound, then ended with status 0.
fn serve(command: &[String]) -> Result<bool, Failure> {
    let mut server: Option<Server> = None;
    for line in std::io::stdin().lines() {
        let line = line?;
        let answer = match (decode_request(line.as_bytes()), &mut server) {
            (Ok(Request::Bind(bind)), None) => {
                let (started, launched) = Server::launch(command, &json!(bind))?;
                server = started;
                let handle = server.as_ref().map(|server| server.handle.as_str());
                bound(&bind, &launched, handle)
            }
            (Ok(Request::Find(find)), Some(server)) => {
                server.call::<FindAnswer>("memory_find", json!(find))?
            }
            (Ok(Request::Read(read)), Some(server)) => {
                server.call::<ReadAnswer>("memory_read", json!(read))?
            }
            _ => return Err("no call carries the line".into()),
        };
        let mut output = std::io::stdout().lock();
        writeln!(output, "{answer}")?;
        output.flush()?;
    }
    let Some(Server {
        mut child, input, ..
    }) = server
    else {
        return Ok(true);
    };
    drop(input);
    Ok(child.wait()?.success())
}

fn main() -> ExitCode {
    let command: Vec<String> = std::env::args().skip(1).collect();
    match serve(&command) {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(error) => {
            let _ = writeln!(std::io::stderr(), "tool_caller: {error}");
            ExitCode::FAILURE
        }
    }
}
