//! The client over a child it spawns: a shell gateway, apart from the pipe tests, since a child forked by one
//! test holds a copy of every open pipe end of its process until it executes.
#![cfg(unix)]

use std::path::PathBuf;
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use portable_contract::{
    BindReply, BindRequest, Client, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Reply,
};

fn read_request(deadline_ms: u32) -> ReadRequest {
    ReadRequest {
        request_id: String::new(),
        handle: "h-1".to_owned(),
        source: "memory".to_owned(),
        key: "k-1".to_owned(),
        revision: 4,
        deadline_ms,
    }
}

fn bind_request() -> BindRequest {
    BindRequest {
        request_id: String::new(),
        versions: vec![1],
        workspace: "ws-7".to_owned(),
        principal: "p-1".to_owned(),
        host_session: "s-3".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: None,
        existing_project: false,
    }
}

fn outcome(reply: Reply<ReadAnswer>) -> ReadOutcome {
    match reply {
        Reply::Answer(ReadAnswer {
            body: ReadBody::Answered(outcome),
            ..
        }) => outcome,
        other => panic!("{other:?} is an answered Read"),
    }
}

/// A shell gateway that writes its process id to a file of its own, then runs `body`.
fn gateway(name: &str, body: &str) -> (Client, PathBuf) {
    let pid_file =
        std::env::temp_dir().join(format!("portable-contract-{}-{name}", std::process::id()));
    let script = format!("echo $$ > '{}'\n{body}", pid_file.display());
    let client = Client::spawn(Command::new("sh").args(["-c", &script])).unwrap();
    (client, pid_file)
}

/// Whether the process the file names still runs, read once the file is written.
fn runs(pid_file: &PathBuf) -> bool {
    let pid = loop {
        match std::fs::read_to_string(pid_file) {
            Ok(pid) if pid.ends_with('\n') => break pid,
            _ => thread::sleep(Duration::from_millis(10)),
        }
    };
    Command::new("kill")
        .args(["-0", pid.trim()])
        .status()
        .unwrap()
        .success()
}

#[test]
fn a_spawned_gateway_answers_through_its_pipes_and_its_exit_ends_the_client() {
    // The child answers the first request with its own request id, then exits.
    let (mut client, pid_file) = gateway(
        "answers",
        r##"IFS= read -r line
id=$(printf '%s' "$line" | sed -n 's/.*"request_id":"\([^"]*\)".*/\1/p')
printf '{"request_id":"%s","outcome":"missing"}\n' "$id"
"##,
    );
    assert_eq!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Missing
    );
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert!(client.take_end());
    std::fs::remove_file(pid_file).unwrap();
}

#[test]
fn a_bind_with_no_answer_stops_the_child() {
    let (mut client, pid_file) = gateway("silent", "exec sleep 30");
    assert!(runs(&pid_file));
    assert_eq!(client.read(read_request(50)), Reply::Unavailable);
    assert!(!client.take_end(), "a late answer leaves the child serving");
    assert!(runs(&pid_file));
    assert_eq!(
        client.bind(bind_request(), Duration::from_millis(100)),
        BindReply::NoAnswer
    );
    assert!(!runs(&pid_file), "the client stopped the child");
    std::fs::remove_file(pid_file).unwrap();
}

#[test]
fn dropping_the_client_stops_the_child() {
    let (client, pid_file) = gateway("dropped", "exec sleep 30");
    assert!(runs(&pid_file));
    let started = Instant::now();
    drop(client);
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(!runs(&pid_file), "the drop stopped the child");
    std::fs::remove_file(pid_file).unwrap();
}
