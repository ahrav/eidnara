//! A first host for pointers, written with the contract crate's client as an engineer would write it from the
//! published documents: it binds version 2 with `host_records`, hands in pointers as a Find's `candidates`, and
//! prints what it is told. Seat h360's prototype for a finding; it stands on the seat's branch alone.
//!
//! `pointer_host <gateway program> [<gateway argument>...]` starts the gateway and leaves the gateway's log on
//! standard error. For each Find it prints the reply the client returned and, beside it, what the crate's
//! `request_fault` says of the same request's line, which the host has to ask for itself.

use std::ffi::OsString;
use std::process::{Command, ExitCode};
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION_2, Candidate, Client, FindRequest, Reply,
    Request, request_fault,
};

fn pointer(key: &str, revision: u64, metadata: &str) -> Candidate {
    Candidate {
        source: "host_records".to_owned(),
        key: key.to_owned(),
        revision,
        fields: vec![metadata.to_owned()],
    }
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let [program, gateway_args @ ..] = args.as_slice() else {
        eprintln!("usage: pointer_host <gateway program> [<argument>...]");
        return ExitCode::from(2);
    };
    let Ok(mut client) = Client::spawn(Command::new(program).args(gateway_args)) else {
        eprintln!("pointer_host: the gateway did not start");
        return ExitCode::FAILURE;
    };
    let bind = BindRequest {
        request_id: String::new(),
        versions: vec![CONTRACT_VERSION_2],
        workspace: "ws-h360".to_owned(),
        principal: "engineer".to_owned(),
        host_session: "pointer-host".to_owned(),
        sources: vec!["host_records".to_owned()],
        operations: vec!["find".to_owned()],
        directory: None,
        existing_project: false,
    };
    let BindReply::Answer(bound) = client.bind(bind, Duration::from_secs(60)) else {
        eprintln!("pointer_host: no answer to Bind");
        return ExitCode::FAILURE;
    };
    let BindBody::Bound { handle, .. } = bound.body else {
        eprintln!("pointer_host: Bind was refused");
        return ExitCode::FAILURE;
    };
    let long_key = "k".repeat(513);
    let cases: [(&str, Vec<Candidate>); 4] = [
        (
            "three pointers in order",
            vec![
                pointer("wiki/12", 7, "harbor schedule"),
                pointer("wiki/13", 1, "lighthouse keys"),
                pointer("tickets/T-88", 40, "harbor crane schedule slips"),
            ],
        ),
        (
            "the second pointer's key holds 513 bytes",
            vec![
                pointer("wiki/12", 7, "harbor schedule"),
                pointer(&long_key, 1, "harbor"),
            ],
        ),
        (
            "the second pointer's revision is 2^53",
            vec![
                pointer("wiki/12", 7, "harbor schedule"),
                pointer("wiki/13", 9_007_199_254_740_992, "harbor"),
            ],
        ),
        (
            "the first and the third pointer share a key",
            vec![
                pointer("wiki/12", 7, "harbor schedule"),
                pointer("wiki/13", 1, "harbor"),
                pointer("wiki/12", 8, "harbor schedule"),
            ],
        ),
    ];
    for (name, candidates) in cases {
        let find = FindRequest {
            request_id: String::new(),
            handle: handle.clone(),
            query: "harbor schedule".to_owned(),
            sources: vec!["host_records".to_owned()],
            limit: 5,
            deadline_ms: 5000,
            candidates: Some(candidates),
        };
        // The client gives the request its id; the copy that is asked for its fault gets one of its own.
        let mut probe = find.clone();
        probe.request_id = "probe".to_owned();
        let line = serde_json::to_vec(&Request::Find(probe)).unwrap_or_default();
        let reply = match client.find(find) {
            Reply::Answer(answer) => serde_json::to_string(&answer).unwrap_or_default(),
            Reply::Unavailable => "the client's own unavailable".to_owned(),
        };
        let fault = request_fault(&line)
            .and_then(|fault| serde_json::to_string(&fault).ok())
            .unwrap_or_else(|| "none".to_owned());
        println!("{name}\n  reply of Client::find: {reply}\n  request_fault of the line: {fault}");
    }
    let _ = client.close(Duration::from_secs(2));
    ExitCode::SUCCESS
}
