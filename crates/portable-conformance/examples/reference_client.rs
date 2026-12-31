//! The reference client of the portable contract: it binds a workspace, finds with a query and reads the first
//! result through the contract crate's client transport, and needs no harness, host system or model.
//!
//! `reference_client <workspace> <query> <gateway program> [<gateway argument>...]` starts the gateway. The client
//! writes each answer as one JSON line when serialization succeeds and reports serialization errors on standard
//! error. On `changed`, the client retries Read with the pair named in the reply, up to three times. The client
//! exits with 0 when Bind succeeds, Find returns a result, Read returns content, and every attempted standard output
//! write succeeds. A Find that names no result is said in one line on standard error, and so is a Find or a Read that
//! the client gave up at its deadline and the grace while the gateway ran on: an answer that came later was dropped,
//! and the gateway's log holds what it answered. The client exits with 2 for a
//! usage error and 1 otherwise. When its round trip ends with the gateway still taken as running, the client closes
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
    ReadOutcome, ReadRequest, Reply,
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

/// Says that the client gave `request` up while its gateway ran on. A gateway that ended says so in its own log and
/// status, and the client adds no line.
fn say_unanswered(client: &mut Client, request: &str) {
    if !client.take_end() {
        let said = "got no answer in time; the gateway's log tells whether it answered";
        let _ = writeln!(std::io::stderr(), "reference_client: the {request} {said}");
    }
}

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
    let BindReply::Answer(bound) = client.bind(bind, portable_conformance::REFERENCE_BIND_WAIT)
    else {
        return false;
    };
    let (true, BindBody::Bound { handle, .. }) = (relayed(&bound), bound.body) else {
        return false;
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
    let Reply::Answer(found) = client.find(find) else {
        say_unanswered(client, "Find");
        return false;
    };
    let (true, FindBody::Found { results, .. }) = (relayed(&found), found.body) else {
        return false;
    };
    let Some(first) = results.into_iter().next() else {
        let _ = writeln!(
            std::io::stderr(),
            "reference_client: the Find named no result"
        );
        return false;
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
            say_unanswered(client, "Read");
            return false;
        };
        match (relayed(&answer), answer.body) {
            (true, ReadBody::Answered(ReadOutcome::Content { .. })) => return true,
            (true, ReadBody::Answered(ReadOutcome::Changed { key, revision })) => {
                (read.key, read.revision) = (key, revision);
            }
            _ => return false,
        }
    }
    false
}
