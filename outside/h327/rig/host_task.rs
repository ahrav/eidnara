//! A host's task of seat h288 (outside seat, use, usability), written as a developer would write it from
//! `reference_client.rs` and `docs/portable-contract.md`: a task that needs one decision of the project's memory,
//! can be killed half way, and when started again must go on with what the store holds now.
//!
//! `host_task <state file> <project directory> <query> <gateway program> [<gateway argument>...]`
//!
//! Where the state file is absent the task starts: it binds the existing project at the directory (the one change
//! to the reference client's Bind, which maps none), finds with the query, reads the first result, writes the result's
//! source, key and revision and the summary it read into the state file, prints `HALF WAY`, and waits to be killed.
//! Where the state file stands the task resumes: it binds again and, as the contract's client rules ask ("It answers
//! no Read from content it holds"; "a key and revision pair outlives a restart of the host, the gateway and the
//! daemon"), sends a Read of the saved pair. `content` is the saved decision still current; `changed` is followed up
//! to three times, as the reference client does; `missing` drops the saved key, as the caller's action for the word
//! says, and the task finds again with its query, which is this developer's own choice since the contract names none.
//! The last line on standard output is `RESULT: <summary>` with a word on what the Read of the saved pair answered.
//! Every answer of the gateway is written as one JSON line ahead of it, as the reference client writes them.
//!
//! Two variables of the environment came with the developer's second try, when a person who had named herself
//! (`"principal": "alice"` in the user's file) got `complete` with no result: `HOST_TASK_PRINCIPAL` is the Bind's
//! principal in place of `host-task`, and `HOST_TASK_VERSIONS=1,2` offers both versions in place of version 1 alone,
//! as the README's tool mode section asks of a launch that is to read rules kept under a name.
//!
//! A third try came with a rule that the user had marked stale: the Read of the saved pair answers `content` with
//! the label `outdated`, which the reference client never looks at. The result line now names a label. With
//! `HOST_TASK_LABELS=follow` the task does what the caller's action for `outdated` asks ("look for the current fact
//! before relying on it") in the one way the contract leaves it: it finds again with its query, up to eight results,
//! and reads the first result that carries no label.

use std::ffi::OsString;
use std::io::Write;
use std::process::{Command, ExitCode};
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION, Client, FindBody, FindRequest, ReadBody,
    ReadOutcome, ReadRequest, Reply,
};
use serde::Serialize;

const NAME: &str = "host-task";
const EXIT_WAIT: Duration = Duration::from_secs(2);

fn relayed(answer: &impl Serialize) {
    if let Ok(line) = serde_json::to_string(answer) {
        let _ = writeln!(std::io::stdout(), "{line}");
    }
}

/// What a Read of one pair came to, behind at most three follows of `changed`.
enum Outcome {
    Content { key: String, revision: u64, summary: String, follows: u32, label: Option<String> },
    Missing,
    Other(String),
}

fn read_pair(client: &mut Client, handle: &str, source: &str, key: &str, revision: u64) -> Outcome {
    let mut read = ReadRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        source: source.to_owned(),
        key: key.to_owned(),
        revision,
        deadline_ms: 5000,
    };
    for follows in 0..=portable_contract::MAX_CHANGED_FOLLOWS {
        let Reply::Answer(answer) = client.read(read.clone()) else {
            return Outcome::Other("the Read had no answer".to_owned());
        };
        relayed(&answer);
        match answer.body {
            ReadBody::Answered(ReadOutcome::Content { revision, content, provenance }) => {
                let label = provenance.label.and_then(|l| serde_json::to_value(l).ok()).and_then(|v| v.as_str().map(str::to_owned));
                return Outcome::Content { key: read.key, revision, summary: content.summary, follows, label };
            }
            ReadBody::Answered(ReadOutcome::Changed { key, revision }) => {
                (read.key, read.revision) = (key, revision);
            }
            ReadBody::Answered(ReadOutcome::Missing) => return Outcome::Missing,
            other => return Outcome::Other(format!("{other:?}")),
        }
    }
    Outcome::Other("changed more than three times".to_owned())
}

/// Finds with the query and reads the first result.
fn find_and_read(client: &mut Client, handle: &str, query: &str) -> Option<(String, Outcome)> {
    find_and_read_some(client, handle, query, false)
}

/// Finds with the query and reads the first result, or with `unlabelled` the first of up to eight that has no label.
fn find_and_read_some(client: &mut Client, handle: &str, query: &str, unlabelled: bool) -> Option<(String, Outcome)> {
    let find = FindRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        query: query.to_owned(),
        sources: vec!["memory".to_owned()],
        limit: if unlabelled { 8 } else { 1 },
        deadline_ms: 5000,
        candidates: None,
    };
    let Reply::Answer(found) = client.find(find) else {
        return None;
    };
    relayed(&found);
    let FindBody::Found { results, .. } = found.body else {
        return None;
    };
    let first = results.into_iter().find(|r| !unlabelled || r.label.is_none())?;
    let outcome = read_pair(client, handle, &first.source, &first.key, first.revision);
    Some((first.source, outcome))
}

fn task(client: &mut Client, state_file: &str, directory: &str, query: &str) -> bool {
    let bind = BindRequest {
        request_id: String::new(),
        versions: std::env::var("HOST_TASK_VERSIONS").map_or_else(
            |_| vec![CONTRACT_VERSION],
            |list| list.split(',').filter_map(|v| v.trim().parse().ok()).collect(),
        ),
        workspace: "host-task".to_owned(),
        principal: std::env::var("HOST_TASK_PRINCIPAL").unwrap_or_else(|_| NAME.to_owned()),
        host_session: NAME.to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: Some(directory.to_owned()),
        existing_project: true,
    };
    let BindReply::Answer(bound) = client.bind(bind, portable_conformance::REFERENCE_BIND_WAIT) else {
        eprintln!("host_task: the Bind had no answer");
        return false;
    };
    relayed(&bound);
    let BindBody::Bound { handle, .. } = bound.body else {
        eprintln!("host_task: the Bind was refused");
        return false;
    };
    let saved = std::fs::read_to_string(state_file)
        .ok()
        .and_then(|text| serde_json::from_str::<serde_json::Value>(&text).ok());
    let Some(saved) = saved else {
        // The start: read the decision, save the pair, and wait in the middle of the work.
        let Some((source, Outcome::Content { key, revision, summary, .. })) = find_and_read(client, &handle, query) else {
            eprintln!("host_task: the start found no decision to read");
            return false;
        };
        let state = serde_json::json!({"source": source, "key": key, "revision": revision, "summary": summary});
        if std::fs::write(state_file, state.to_string()).is_err() {
            return false;
        }
        println!("HALF WAY: read the decision: {summary}");
        let _ = std::io::stdout().flush();
        loop {
            std::thread::sleep(Duration::from_secs(3600));
        }
    };
    // The resume: the saved pair is read again, never answered from the summary the task holds.
    let (source, key, revision, old) = (
        saved["source"].as_str().unwrap_or("memory").to_owned(),
        saved["key"].as_str().unwrap_or_default().to_owned(),
        saved["revision"].as_u64().unwrap_or_default(),
        saved["summary"].as_str().unwrap_or_default().to_owned(),
    );
    match read_pair(client, &handle, &source, &key, revision) {
        Outcome::Content { summary, follows: 0, label: Some(label), .. } => {
            if label == "outdated" && std::env::var("HOST_TASK_LABELS").as_deref() == Ok("follow") {
                if let Some((_, Outcome::Content { summary: current, label: None, .. })) = find_and_read_some(client, &handle, query, true) {
                    println!("RESULT: {current} [the Read of the saved pair answered content with the label outdated; found anew with the query, the first result with no label; the task had read: {old}]");
                    return true;
                }
            }
            println!("RESULT: {summary} [the Read of the saved pair answered content with the label {label}: unchanged since the task read it]");
            true
        }
        Outcome::Content { summary, follows: 0, .. } => {
            println!("RESULT: {summary} [the Read of the saved pair answered content: unchanged since the task read it]");
            true
        }
        Outcome::Content { summary, follows, .. } => {
            println!("RESULT: {summary} [the Read of the saved pair answered changed, followed {follows} time(s); the task had read: {old}]");
            true
        }
        Outcome::Missing => {
            // The caller's action for `missing`: drop the key. The contract names no way on; this task finds again.
            match find_and_read(client, &handle, query) {
                Some((_, Outcome::Content { summary, .. })) => {
                    println!("RESULT: {summary} [the Read of the saved pair answered missing; found anew with the query; the task had read: {old}]");
                    true
                }
                _ => {
                    println!("RESULT: none [the Read of the saved pair answered missing and the query finds nothing; the task had read: {old}]");
                    false
                }
            }
        }
        Outcome::Other(word) => {
            println!("RESULT: none [the Read of the saved pair answered {word}; the task had read: {old}]");
            false
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let usage = "usage: host_task <state file> <project directory> <query> <gateway program> [<argument>...]";
    let [state_file, directory, query, program, gateway_args @ ..] = args.as_slice() else {
        eprintln!("{usage}");
        return ExitCode::from(2);
    };
    let (Some(state_file), Some(directory), Some(query)) = (state_file.to_str(), directory.to_str(), query.to_str()) else {
        eprintln!("{usage}, in UTF-8");
        return ExitCode::from(2);
    };
    let Ok(mut client) = Client::spawn(Command::new(program).args(gateway_args)) else {
        eprintln!("host_task: the gateway did not start");
        return ExitCode::FAILURE;
    };
    let done = task(&mut client, state_file, directory, query);
    let _ = client.close(EXIT_WAIT);
    if done { ExitCode::SUCCESS } else { ExitCode::FAILURE }
}
