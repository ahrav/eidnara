//! Seat h241: the contract crate's client over one gateway it spawns, driven by lines on standard input.
//!
//! `held-probe <eidnara-host> <directory>` binds version 1 to the project of `<directory>`, then takes one command a
//! line and prints one line for it: `find <query>`, `read <key> <revision>`, and `held <key> <revision> [label]`,
//! which asks the client what it holds beside a Find's result of that key, revision and label.
use std::io::{BufRead, Write};
use std::process::Command;
use std::time::Duration;

use portable_contract::{
    BindAnswer, BindBody, BindReply, BindRequest, Client, FindAnswer, FindBody, FindRequest, FindResult, Label,
    ReadRequest, Reply,
};

fn main() {
    let mut args = std::env::args().skip(1);
    let host = args.next().expect("the path of eidnara-host");
    let directory = args.next().expect("the project's directory");
    let mut command = Command::new(host);
    command.arg("gateway");
    let mut client = Client::spawn(&mut command).expect("the gateway starts");
    let bind = BindRequest {
        request_id: String::new(),
        versions: vec![1],
        workspace: "ws-h241".to_owned(),
        principal: "p-1".to_owned(),
        host_session: "s-crate".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: Some(directory),
        existing_project: true,
    };
    let handle = match client.bind(bind, Duration::from_secs(20)) {
        BindReply::Answer(BindAnswer { body: BindBody::Bound { handle, .. }, .. }) => handle,
        other => {
            println!("bind: {other:?}");
            return;
        }
    };
    println!("bound");
    let stdin = std::io::stdin();
    let mut last: Vec<FindResult> = Vec::new();
    for line in stdin.lock().lines() {
        let line = line.expect("a line");
        let mut words = line.splitn(2, ' ');
        let said = match (words.next(), words.next()) {
            (Some("find"), Some(query)) => {
                let reply = client.find(FindRequest {
                    request_id: String::new(),
                    handle: handle.clone(),
                    query: query.to_owned(),
                    sources: vec!["memory".to_owned()],
                    limit: 5,
                    deadline_ms: 5_000,
                    candidates: None,
                });
                if let Reply::Answer(FindAnswer { body: FindBody::Found { results, .. }, .. }) = &reply {
                    last = results.clone();
                }
                // Beside each result, what the client holds for it.
                let held: Vec<String> = last.iter().map(|result| format!("{:?}", client.held(result))).collect();
                format!("find: {reply:?} held beside each result: {held:?}")
            }
            (Some("read"), Some(rest)) => {
                let (key, revision) = rest.split_once(' ').expect("a key and a revision");
                let reply = client.read(ReadRequest {
                    request_id: String::new(),
                    handle: handle.clone(),
                    source: "memory".to_owned(),
                    key: key.to_owned(),
                    revision: revision.parse().expect("a revision"),
                    deadline_ms: 5_000,
                });
                format!("read: {reply:?}")
            }
            (Some("held"), Some(rest)) => {
                let mut parts = rest.split(' ');
                let key = parts.next().expect("a key").to_owned();
                let revision = parts.next().expect("a revision").parse().expect("a revision");
                let label = match parts.next() {
                    Some("inferred") => Some(Label::Inferred),
                    Some("outdated") => Some(Label::Outdated),
                    Some("disputed") => Some(Label::Disputed),
                    _ => None,
                };
                let result = FindResult { source: "memory".to_owned(), key, revision, label, provenance: None };
                format!("held: {:?}", client.held(&result))
            }
            _ => "unknown command".to_owned(),
        };
        println!("{}", said.replace('\n', "\\n"));
        std::io::stdout().flush().expect("standard output");
    }
}
