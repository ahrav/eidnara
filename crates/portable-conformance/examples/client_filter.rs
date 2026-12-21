//! Prototype of an outside seat: a client as a process between the suite and a gateway. It speaks the contract
//! on both sides: it reads request lines on its standard input and writes answer lines on its standard output,
//! as a gateway does, and behind it the contract crate's client holds a gateway of its own.
//!
//! `client_filter <gateway program> [<gateway argument>...]` starts the gateway. Each line that decodes as a
//! request goes through the client, under a request id of the client's own, and the answer the client delivers
//! is written under the line's id. A line the client cannot say, one the contract's decoding refuses, is refused
//! here with `malformed_request` and never reaches the gateway. The client's own `unavailable` is written as the
//! contract's `unavailable` answer. When the client reports its gateway's end, the filter ends with status 1 and
//! no answer, as the build's gateway ends behind a lost daemon; at the end of its input it closes the gateway's
//! input and ends with the gateway's status.
//!
//! Where `CLIENT_FILTER_LOG` names a file, the filter appends one word for each line: `client`, `itself` or
//! `unavailable`.

use std::ffi::OsString;
use std::io::{BufRead, Write};
use std::process::{Command, ExitCode, Stdio};
use std::time::Duration;

use portable_contract::{
    BindReply, Client, Coverage, FindAnswer, FindBody, ReadAnswer, ReadBody, ReadOutcome, Reply,
    Request, SourceReport, decode_request,
};
use serde::Serialize;
use serde_json::json;

fn note(word: &str) {
    if let Some(path) = std::env::var_os("CLIENT_FILTER_LOG") {
        let log = std::fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(path);
        if let Ok(mut log) = log {
            let _ = writeln!(log, "{word}");
        }
    }
}

fn written(answer: &impl Serialize) -> bool {
    let Ok(line) = serde_json::to_string(answer) else {
        return false;
    };
    let mut output = std::io::stdout().lock();
    writeln!(output, "{line}")
        .and_then(|()| output.flush())
        .is_ok()
}

/// Serves one request through the client; `false` ends the filter with status 1.
fn served(client: &mut Client, request: Request) -> bool {
    let id = request.request_id().to_owned();
    match request {
        Request::Bind(bind) => match client.bind(bind, Duration::from_secs(60)) {
            BindReply::Answer(mut answer) => {
                note("client");
                answer.request_id = answer.request_id.map(|_| id);
                written(&answer)
            }
            BindReply::UnofferedVersion | BindReply::NoAnswer | BindReply::Unavailable => false,
        },
        Request::Find(find) => {
            let sources = find.sources.clone();
            let answer = match client.find(find) {
                Reply::Answer(mut answer) => {
                    note("client");
                    answer.request_id = answer.request_id.map(|_| id);
                    answer
                }
                Reply::Unavailable if client.take_end() => return false,
                Reply::Unavailable => {
                    note("unavailable");
                    let unavailable = |source: String| SourceReport {
                        source,
                        coverage: Coverage::Unavailable,
                    };
                    FindAnswer {
                        request_id: Some(id),
                        body: FindBody::Found {
                            results: Vec::new(),
                            sources: sources.into_iter().map(unavailable).collect(),
                        },
                    }
                }
            };
            written(&answer)
        }
        Request::Read(read) => {
            let answer = match client.read(read) {
                Reply::Answer(mut answer) => {
                    note("client");
                    answer.request_id = answer.request_id.map(|_| id);
                    answer
                }
                Reply::Unavailable if client.take_end() => return false,
                Reply::Unavailable => {
                    note("unavailable");
                    ReadAnswer {
                        request_id: Some(id),
                        body: ReadBody::Answered(ReadOutcome::Unavailable),
                    }
                }
            };
            written(&answer)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let [program, gateway_args @ ..] = args.as_slice() else {
        let _ = writeln!(
            std::io::stderr(),
            "usage: client_filter <gateway program> [<argument>...]"
        );
        return ExitCode::from(2);
    };
    let mut command = Command::new(program);
    command.args(gateway_args).stderr(Stdio::inherit());
    let Ok(mut client) = Client::spawn(&mut command) else {
        return ExitCode::FAILURE;
    };
    let mut input = std::io::stdin().lock();
    loop {
        let mut line = Vec::new();
        if !matches!(input.read_until(b'\n', &mut line), Ok(read) if read > 0) {
            break;
        }
        let answered = match decode_request(&line) {
            Ok(request) => served(&mut client, request),
            Err(malformed) => {
                note("itself");
                let mut refusal = json!({"refusal": "malformed_request"});
                if let Some(id) = malformed.request_id {
                    refusal["request_id"] = id.into();
                }
                written(&refusal)
            }
        };
        if !answered {
            return ExitCode::FAILURE;
        }
    }
    // The end of the input: the gateway's input closes, and the filter ends as its gateway ended.
    match client.close(Duration::from_secs(10)) {
        Some(status) if status.success() => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
