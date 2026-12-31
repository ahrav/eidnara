//! The reference client of the portable contract: it binds a workspace, finds with a query and reads the first
//! result through the contract crate's client transport, and needs no harness, host system or model.
//!
//! `reference_client <workspace> <query> <gateway program> [<gateway argument>...]` starts the gateway. The client
//! writes each answer as one JSON line when serialization succeeds and reports serialization errors on standard
//! error. On `changed`, the client retries Read with the pair named in the reply, up to three times. The client
//! exits with 0 when Bind succeeds, Find returns a result, Read returns content, and every attempted standard output
//! write succeeds. The client exits with 2 for a usage error and 1 otherwise. An end with 1 says what ended the
//! round trip in one line on standard error, `reference_client: ` and one of these phrases:
//!
//! - `the gateway did not start: ` and the system's error;
//! - `the Bind got no usable answer`, where none came within the client's wait of 60 s, the gateway ended ahead of
//!   one or it bound a version the client did not offer;
//! - `the Bind was refused; see the gateway's log`, `the Find was refused; see the gateway's log`;
//! - `the client refused the Bind itself and sent nothing: ` and the fault, and the same for `the Find`: a request
//!   outside the contract's bounds, which the contract crate's client answers `malformed_request` itself, so that no
//!   gateway's log holds it. The fault is the JSON object that a gateway's log gives one, the rule and the member;
//! - `the Find got no answer`, `the Find named no result`;
//! - `the Read got no answer`, `the Read gave no content`, `the record changed at every Read`;
//! - `standard output took no write`.
//!
//! None holds the workspace, the query, a handle or a text of a record.
//!
//! When its round trip ends with the gateway still taken as running, the client closes
//! the gateway's input and waits up to 2 seconds for the gateway's exit, past which it kills the gateway, so that the
//! gateway's log on standard error can hold each answer's line. That wait is for a clean end. A gateway that binds a
//! version the client did not offer, gives the Bind no answer inside its wait, or ends its output during a Find or a
//! Read is killed at once, and its log may then lack its last line.

use std::ffi::OsString;
use std::io::Write;
use std::process::{Command, ExitCode};
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION, Client, FindBody, FindRequest, ReadBody,
    ReadOutcome, ReadRequest, Reply, Request, decode_request_or_fault,
};
use serde::Serialize;

/// The client's principal and host session.
const NAME: &str = "reference-client";

/// How long the client waits, at a clean end, for its gateway to exit behind the end of its input; past it, the gateway
/// is killed. The three early ends that the module documentation names kill the gateway at once, with no such wait, and
/// the gateway's log may then lack its last line.
const EXIT_WAIT: Duration = Duration::from_secs(2);

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let usage = "usage: reference_client <workspace> <query> <gateway program> [<argument>...]";
    let [workspace, query, program, gateway_args @ ..] = args.as_slice() else {
        let _ = writeln!(std::io::stderr(), "{usage}");
        return ExitCode::from(2);
    };
    let (Some(workspace), Some(query)) = (workspace.to_str(), query.to_str()) else {
        let _ = writeln!(
            std::io::stderr(),
            "{usage}, with the workspace and the query in UTF-8"
        );
        return ExitCode::from(2);
    };
    let completed = Client::spawn(Command::new(program).args(gateway_args))
        .map_err(|error| {
            writeln!(
                std::io::stderr(),
                "reference_client: the gateway did not start: {error}"
            )
        })
        .is_ok_and(|mut client| {
            let completed = round_trip(&mut client, workspace, query);
            // The round trip alone decides what the client reports, however its gateway ends.
            let _ = client.close(EXIT_WAIT);
            completed
        });
    if completed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// A serialization error lets the round trip continue; a standard output write error stops it.
fn relayed(answer: &impl Serialize) -> bool {
    let Ok(line) = serde_json::to_string(answer) else {
        let said = "reference_client: an answer holds a word this client does not know";
        let _ = writeln!(std::io::stderr(), "{said}");
        return true;
    };
    writeln!(std::io::stdout(), "{line}").is_ok()
}

/// Says what ended the round trip, in one line on standard error; `false`, which the round trip returns.
fn ended(what: &str) -> bool {
    let _ = writeln!(std::io::stderr(), "reference_client: {what}");
    false
}

/// Says the end at a refused `request`, which stands under the id that its answer carries. The contract crate's
/// client refuses a request outside the contract's bounds itself and writes no line, so no gateway's log names that
/// fault: the line here does, in the log's form, which holds the rule and the member and no value. Every other
/// refusal is the gateway's, and its log tells more of it.
fn refused(operation: &str, request: &Request) -> bool {
    let own = (serde_json::to_vec(request).ok())
        .and_then(|line| decode_request_or_fault(&line).err())
        .and_then(|(_, fault)| serde_json::to_string(&fault).ok());
    ended(&match own {
        Some(fault) => {
            format!("the client refused the {operation} itself and sent nothing: {fault}")
        }
        None => format!("the {operation} was refused; see the gateway's log"),
    })
}

/// The end where standard output took no write.
const UNWRITTEN: &str = "standard output took no write";

/// Binds, finds and reads; true when all three answered as the module documentation states.
fn round_trip(client: &mut Client, workspace: &str, query: &str) -> bool {
    let bind = BindRequest {
        request_id: String::new(),
        versions: vec![CONTRACT_VERSION],
        workspace: workspace.to_owned(),
        principal: NAME.to_owned(),
        host_session: NAME.to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: None,
        existing_project: false,
    };
    let sent = bind.clone();
    let BindReply::Answer(bound) = client.bind(bind, portable_conformance::REFERENCE_BIND_WAIT)
    else {
        return ended("the Bind got no usable answer");
    };
    if !relayed(&bound) {
        return ended(UNWRITTEN);
    }
    let BindBody::Bound { handle, .. } = bound.body else {
        let request_id = bound.request_id.unwrap_or_default();
        return refused("Bind", &Request::Bind(BindRequest { request_id, ..sent }));
    };
    let find = FindRequest {
        request_id: String::new(),
        handle: handle.clone(),
        query: query.to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 1,
        deadline_ms: 5000,
        candidates: None,
    };
    let sent = find.clone();
    let Reply::Answer(found) = client.find(find) else {
        return ended("the Find got no answer");
    };
    if !relayed(&found) {
        return ended(UNWRITTEN);
    }
    let FindBody::Found { results, .. } = found.body else {
        let request_id = found.request_id.unwrap_or_default();
        return refused("Find", &Request::Find(FindRequest { request_id, ..sent }));
    };
    let Some(first) = results.into_iter().next() else {
        return ended("the Find named no result");
    };
    let mut read = ReadRequest {
        request_id: String::new(),
        handle,
        source: first.source,
        key: first.key,
        revision: first.revision,
        deadline_ms: 5000,
    };
    for _ in 0..=portable_contract::MAX_CHANGED_FOLLOWS {
        let Reply::Answer(answer) = client.read(read.clone()) else {
            return ended("the Read got no answer");
        };
        match (relayed(&answer), answer.body) {
            (true, ReadBody::Answered(ReadOutcome::Content { .. })) => return true,
            (true, ReadBody::Answered(ReadOutcome::Changed { key, revision })) => {
                (read.key, read.revision) = (key, revision);
            }
            (false, _) => return ended(UNWRITTEN),
            _ => return ended("the Read gave no content"),
        }
    }
    ended("the record changed at every Read")
}
