//! h189 outside seat: the reference road of a host that is neither Pi nor OpenCode.
//!
//! Binds through the contract crate's client to a gateway process, mapped to an existing project, finds one query and
//! reads its first result, and prints each request as the client writes it and each answer as it decodes, with the
//! bytes of both.
//!
//! Run, with the data root in the environment: `cargo run -p portable-gateway --example third_host_reference --
//! <eidnara-host> <workspace> <directory> <query>`

use std::process::Command;
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, Client, FindBody, FindRequest, ReadRequest, Reply,
};
use serde::Serialize;

fn line(name: &str, value: &impl Serialize) {
    let text = serde_json::to_string(value).expect("a contract value serializes");
    println!("{name} {} bytes: {text}", text.len());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [binary, workspace, directory, query] = args.as_slice() else {
        panic!("usage: third_host_reference <eidnara-host> <workspace> <directory> <query>");
    };
    let mut client = Client::spawn(Command::new(binary).arg("gateway")).expect("a gateway starts");
    let bind = BindRequest {
        request_id: "b-1".to_owned(),
        versions: vec![1],
        workspace: workspace.clone(),
        principal: "p-h189".to_owned(),
        host_session: "reference-1".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: Some(directory.clone()),
        existing_project: true,
    };
    line("bind", &bind);
    let BindReply::Answer(bound) = client.bind(bind, Duration::from_secs(20)) else {
        panic!("the gateway gave no answer to the Bind");
    };
    line("bound", &bound);
    let BindBody::Bound { handle, .. } = bound.body else {
        return;
    };
    let find = FindRequest {
        request_id: "f-1".to_owned(),
        handle: handle.clone(),
        query: query.clone(),
        sources: vec!["memory".to_owned()],
        limit: 5,
        deadline_ms: 5_000,
        candidates: None,
    };
    line("find", &find);
    let Reply::Answer(found) = client.find(find) else {
        panic!("the client answered the Find unavailable");
    };
    line("found", &found);
    if let FindBody::Found { results, .. } = &found.body
        && let Some(first) = results.first()
    {
        let read = ReadRequest {
            request_id: "r-1".to_owned(),
            handle,
            source: first.source.clone(),
            key: first.key.clone(),
            revision: first.revision,
            deadline_ms: 5_000,
        };
        line("read", &read);
        match client.read(read) {
            Reply::Answer(answer) => line("content", &answer),
            Reply::Unavailable => println!("content: the client answered the Read unavailable"),
        }
    }
    let ended = client.close(Duration::from_secs(10));
    println!("gateway ended: {ended:?}");
}
