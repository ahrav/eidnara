//! A gateway's place for a host's program, served by the scripted provider: it reads the contract's request lines on
//! standard input and writes one answer line for each on standard output, as `eidnara-host gateway` does, with no daemon,
//! no harness and no model. The provider is [`ScriptedProvider::optional_operations`] with `write`, so a binding of
//! version 2 whose Bind lists `capture` and `infer` is served a `capture`: an `offer`, a `work` and a `result`.
//!
//! What it holds lives for this process alone, and one process is one gateway with at most one binding. It holds no
//! request to its deadline and no lease to its `lease_ms`, as the scripted provider's own page says. A workspace is known
//! to the store from the Bind that first names it.
//!
//! Two things differ from a build's gateway and can mislead a host's developer. The scripted provider labels every
//! memory `inferred` and names `assistant` as its source kind, also a statement that it stored as the user's own, whose
//! summary opens with `User stated:`. And this program writes no log, so no `fault` names the rule that a refused line
//! broke.
//!
//! ```text
//! cargo run --locked -p portable-conformance --example scripted_gateway
//! ```

use std::io::{BufRead, Write};

use portable_conformance::{Provider, ScriptedProvider, Sent, SentCapture, Statement};
use portable_contract::{Request, decode_request};
use serde::Serialize;
use serde_json::{Map, Value, json};

const GATEWAY: &str = "g";

fn line_of(answer: &impl Serialize) -> String {
    serde_json::to_string(answer).expect("an answer encodes")
}

fn sent<T>(request: T) -> Sent<T> {
    Sent {
        request,
        extra: Map::new(),
    }
}

/// The `capture` of a line that decoded, in the form the suite's providers take: the form's one member as it stands.
fn sent_capture(line: &[u8]) -> SentCapture {
    let value: Value = serde_json::from_slice(line).expect("a line that decoded is JSON");
    let mut body = match value {
        Value::Object(mut outer) => match outer.remove("capture") {
            Some(Value::Object(body)) => body,
            _ => Map::new(),
        },
        _ => Map::new(),
    };
    let text = |value: Option<Value>| value.and_then(|value| value.as_str().map(str::to_owned));
    let request_id = text(body.remove("request_id")).unwrap_or_default();
    let handle = text(body.remove("handle")).unwrap_or_default();
    let deadline_ms = body
        .remove("deadline_ms")
        .and_then(|value| value.as_u64())
        .and_then(|value| u32::try_from(value).ok())
        .unwrap_or(1);
    SentCapture {
        request_id,
        handle,
        deadline_ms,
        form: body,
    }
}

fn answer(provider: &mut ScriptedProvider, line: &[u8]) -> Result<String, String> {
    let failed = |error: portable_conformance::ProviderError| error.0;
    let request = match decode_request(line) {
        Ok(request) => request,
        Err(malformed) => {
            let mut refusal = Map::new();
            if let Some(request_id) = malformed.request_id {
                refusal.insert("request_id".into(), json!(request_id));
            }
            refusal.insert("refusal".into(), json!("malformed_request"));
            return Ok(Value::Object(refusal).to_string());
        }
    };
    match request {
        Request::Bind(bind) => {
            let statement = Statement::Workspace {
                workspace: bind.workspace.clone(),
                directory: bind.directory.clone(),
                existing_project: bind.existing_project,
                resolves: true,
                has_repository: false,
            };
            provider.seed(&statement).map_err(failed)?;
            (provider.bind(GATEWAY, &sent(bind))).map(|answer| line_of(&answer))
        }
        Request::Find(find) => (provider.find(GATEWAY, &sent(find))).map(|answer| line_of(&answer)),
        Request::Read(read) => (provider.read(GATEWAY, &sent(read))).map(|answer| line_of(&answer)),
        Request::Reach(reach) => {
            (provider.reach(GATEWAY, &sent(reach))).map(|answer| line_of(&answer))
        }
        Request::End(end) => (provider.end(GATEWAY, &sent(end))).map(|answer| line_of(&answer)),
        Request::Write(write) => {
            (provider.write(GATEWAY, &sent(write))).map(|answer| line_of(&answer))
        }
        Request::Capture(_) => {
            (provider.capture(GATEWAY, &sent_capture(line))).map(|answer| line_of(&answer))
        }
    }
    .map_err(failed)
}

fn main() {
    let mut provider = ScriptedProvider::optional_operations().with_write();
    provider.open(None).expect("the scripted store opens");
    let (input, mut output) = (std::io::stdin().lock(), std::io::stdout().lock());
    for line in input.split(b'\n') {
        let line = line.expect("standard input reads");
        match answer(&mut provider, &line) {
            Ok(answer) => {
                writeln!(output, "{answer}").expect("standard output writes");
                output.flush().expect("standard output flushes");
            }
            Err(error) => {
                eprintln!("scripted_gateway: {error}");
                std::process::exit(3);
            }
        }
    }
}
