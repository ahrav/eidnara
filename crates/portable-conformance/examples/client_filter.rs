//! A client that is a program and speaks the contract on both sides: it reads request lines on its standard input
//! and writes answer lines on its standard output, as a gateway does, and behind it the contract crate's client
//! holds a gateway of its own. `ThroughProgram` starts it with a relay as that gateway, and a test of the daemon
//! crate stands it in a gateway's place on a real build.
//!
//! `client_filter <gateway program> [<argument>...]` starts the gateway with the contract crate's `Client` and
//! serves its standard input as a gateway does. Each line that decodes as a request goes through the client, under
//! a request id of the client's own, and the answer the client delivers is written under the line's id. A line the
//! contract's decoding refuses, one with a member the contract does not define or a typed value out of its range,
//! is refused here with `malformed_request` and never reaches the gateway. The client's own `unavailable` to a
//! Find or a Read is written as the contract's `unavailable` answer, also once the client has taken the gateway's
//! end, so the filter keeps serving behind a gateway that ended for a lost daemon. A Bind the client returns no
//! answer for ends the filter with status 1 and no answer, as a gateway ends. At the end of its input the filter
//! ends its gateway with `Client::close` and exits with 0 where the close reports that the gateway exited with 0,
//! and with 1 otherwise: a gateway that ended by itself has no status left to report.
//!
//! The filter holds no key: its gateway does. Where `CLIENT_FILTER_LOG` names a file, the filter appends one word
//! for each line it answers: `client` for an answer of its client's gateway, `itself` for its own refusal, and
//! `unavailable` for its client's own `unavailable`.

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

/// How long a Bind waits for its answer: no shorter than the conformance suite's default Bind wait.
const BIND_WAIT: Duration = Duration::from_secs(120);
/// How long the gateway has to exit once its input closes.
const CLOSE_WAIT: Duration = Duration::from_secs(10);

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

/// Serves one request through the client; `false` ends the filter with status 1 and no answer. A Find or a Read
/// the client answers with its own `unavailable`, also behind its gateway's end, gets the contract's `unavailable`
/// answer.
fn served(client: &mut Client, request: Request) -> bool {
    let id = request.request_id().to_owned();
    match request {
        Request::Bind(bind) => match client.bind(bind, BIND_WAIT) {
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
                Reply::Unavailable => {
                    note("unavailable");
                    let unavailable = |source| SourceReport {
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
    match client.close(CLOSE_WAIT) {
        Some(status) if status.success() => ExitCode::SUCCESS,
        _ => ExitCode::FAILURE,
    }
}
