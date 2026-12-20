//! The reference client of the portable contract: it binds a workspace, finds with a query and reads the first
//! result through the contract crate's client transport, and needs no harness, host system or model.
//!
//! `reference_client <workspace> <query> <gateway program> [<gateway argument>...]` starts the gateway and prints
//! each answer that arrives as one JSON line, as the client decoded it. It exits with 0 when Bind was accepted, Find
//! returned a result and Read answered with content, and with 1 otherwise, every answer it can encode again printed.

use std::process::{Command, ExitCode};
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION, Client, FindBody, FindRequest, ReadBody,
    ReadOutcome, ReadRequest, Reply,
};
use serde::Serialize;

/// The client's principal and host session.
const NAME: &str = "reference-client";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [workspace, query, program, gateway_args @ ..] = args.as_slice() else {
        eprintln!("usage: reference_client <workspace> <query> <gateway program> [<argument>...]");
        return ExitCode::from(2);
    };
    let completed = Client::spawn(Command::new(program).args(gateway_args))
        .map_err(|error| eprintln!("reference_client: the gateway did not start: {error}"))
        .is_ok_and(|mut client| round_trip(&mut client, workspace, query));
    if completed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Prints an answer as one JSON line; false for one that holds a word this client cannot encode again.
fn printed(answer: &impl Serialize) -> bool {
    serde_json::to_string(answer)
        .map(|line| println!("{line}"))
        .map_err(|_| {
            eprintln!("reference_client: an answer holds a word this client does not know")
        })
        .is_ok()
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
    let BindReply::Answer(bound) = client.bind(bind, Duration::from_secs(30)) else {
        return false;
    };
    let (true, BindBody::Bound { handle, .. }) = (printed(&bound), bound.body) else {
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
        return false;
    };
    let (true, FindBody::Found { results, .. }) = (printed(&found), found.body) else {
        return false;
    };
    let Some(first) = results.into_iter().next() else {
        return false;
    };
    let read = ReadRequest {
        request_id: String::new(),
        handle,
        source: first.source,
        key: first.key,
        revision: first.revision,
        deadline_ms: 5000,
    };
    let Reply::Answer(read) = client.read(read) else {
        return false;
    };
    printed(&read) && matches!(read.body, ReadBody::Answered(ReadOutcome::Content { .. }))
}
