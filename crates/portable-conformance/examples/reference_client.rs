//! The reference client of the portable contract: it binds a workspace, finds with a query and reads the first
//! result, through the contract crate's client transport and nothing else.
//!
//! ```text
//! reference_client <workspace> <query> <gateway program> [<gateway argument>...]
//! ```
//!
//! The gateway command line starts one gateway process, which the client talks to over its standard input and
//! output. The client prints each answer that arrives as one JSON line, as the gateway sent it. It exits with 0 when
//! Bind was accepted, Find returned at least one result and Read answered with content; a refusal, `unavailable`,
//! a Find with no result and an answer that did not arrive each exit with 1, with every answer that did arrive
//! printed first. A usage error exits with 2.

use std::process::{Command, ExitCode};
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION, Client, FindBody, FindRequest, ReadBody,
    ReadOutcome, ReadRequest, Reply,
};
use serde::Serialize;

/// The longest the client waits for Bind's answer, which carries no deadline.
const BIND_WAIT: Duration = Duration::from_secs(30);

/// The deadline of the Find and the Read.
const DEADLINE_MS: u32 = 5000;

/// The principal and host session the client binds as.
const NAME: &str = "reference-client";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [workspace, query, program, gateway_args @ ..] = args.as_slice() else {
        eprintln!(
            "usage: reference_client <workspace> <query> <gateway program> [<gateway argument>...]"
        );
        return ExitCode::from(2);
    };
    let mut client = match Client::spawn(Command::new(program).args(gateway_args)) {
        Ok(client) => client,
        Err(error) => {
            eprintln!("reference_client: the gateway did not start: {error}");
            return ExitCode::FAILURE;
        }
    };
    if round_trip(&mut client, workspace, query) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Prints an answer as one JSON line.
fn print(answer: &impl Serialize) {
    println!(
        "{}",
        serde_json::to_string(answer).expect("an answer encodes")
    );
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
    let BindReply::Answer(bound) = client.bind(bind, BIND_WAIT) else {
        eprintln!("reference_client: Bind got no answer");
        return false;
    };
    print(&bound);
    let BindBody::Bound { handle, .. } = bound.body else {
        return false;
    };
    let find = FindRequest {
        request_id: String::new(),
        handle: handle.clone(),
        query: query.to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 1,
        deadline_ms: DEADLINE_MS,
        candidates: None,
    };
    let Reply::Answer(found) = client.find(find) else {
        eprintln!("reference_client: Find got no answer");
        return false;
    };
    print(&found);
    let FindBody::Found { results, .. } = found.body else {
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
        deadline_ms: DEADLINE_MS,
    };
    let Reply::Answer(read) = client.read(read) else {
        eprintln!("reference_client: Read got no answer");
        return false;
    };
    print(&read);
    matches!(read.body, ReadBody::Answered(ReadOutcome::Content { .. }))
}
