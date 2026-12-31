//! The second reference example of the portable contract: it binds a workspace under version 2 and writes to its memory
//! through the contract crate's client transport, as a host's task would, and needs no harness, host system or model.
//!
//! `reference_writer [--existing-project <directory>] <workspace> <act> <gateway program> [<gateway argument>...]`, where
//! `<act>` is one of these:
//!
//! - `put <write_id> <category> <summary> <rationale>` records a memory;
//! - `correct <write_id> <key> <revision> <category> <summary> <rationale>` gives the record of a pair a new text;
//! - `retire <write_id> <key> <revision>` retires the record of a pair;
//! - `read <key> <revision>` reads a pair and follows `changed` up to three times.
//!
//! With `--existing-project` the Bind maps the workspace to the existing project at the absolute path `<directory>`. The
//! binding's principal is `reference-writer`, whoever starts the example.
//!
//! A write that its gateway answers `unavailable` may stand all the same. The example sends it again under the same
//! `write_id`, up to three times, which takes no second effect. Where the last send is answered so too, where a `denied`,
//! a `missing` or a `record_protected` comes behind one that was, which does not settle it, or where the gateway gives no
//! answer, the example says on standard error that the outcome is unknown. The same command then sends the same write
//! again, on a new gateway.
//!
//! It prints each answer to the write or the Read as one JSON line, and the answer of a refused Bind; that of a Bind that
//! bound holds the handle, and it prints none. It exits with 0 behind `written` or `content`, with 2 for a usage error
//! and with 1 otherwise. The gateway's log stands on standard error.

use std::ffi::OsString;
use std::io::Write;
use std::process::{Command, ExitCode};
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION_2, Client, CorrectForm, DEADLINE_MS,
    MAX_CHANGED_FOLLOWS, MemoryContent, Operation, PutForm, ReadBody, ReadOutcome, ReadRequest,
    Refusal, Reply, RetireForm, WriteBody, WriteForm, WriteOutcome, WriteRequest,
};
use serde::Serialize;

/// The example's principal and host session.
const NAME: &str = "reference-writer";

/// How often a write that was answered `unavailable` is sent again: a working value.
const RESENDS: u32 = 3;

/// How long the example waits for the Bind's answer, above what a Bind of the release's build can take.
const BIND_WAIT: Duration = Duration::from_secs(60);

/// How long it waits for its gateway to exit behind the end of the gateway's input, past which it kills it.
const EXIT_WAIT: Duration = Duration::from_secs(2);

const USAGE: &str = "usage: reference_writer [--existing-project <directory>] <workspace> <act> <gateway program> [<argument>...]
  <act>: put <write_id> <category> <summary> <rationale>
         correct <write_id> <key> <revision> <category> <summary> <rationale>
         retire <write_id> <key> <revision>
         read <key> <revision>";

/// The one thing that a start of the example does.
enum Act {
    Write { write_id: String, form: WriteForm },
    Read { key: String, revision: u64 },
}

/// The command line: the project's directory, the workspace, the act, and the gateway's command.
type Asked<'a> = (Option<String>, String, Act, &'a OsString, &'a [OsString]);

/// `None` for a usage error, a text outside UTF-8 among them.
fn asked(args: &[OsString]) -> Option<Asked<'_>> {
    let text = |arg: &OsString| arg.to_str().map(str::to_owned);
    let number = |arg: &OsString| arg.to_str()?.parse::<u64>().ok();
    let content = |[category, summary, rationale]: [&OsString; 3]| {
        Some(MemoryContent {
            category: text(category)?,
            summary: text(summary)?,
            rationale: text(rationale)?,
        })
    };
    let (directory, args) = match args {
        [flag, directory, args @ ..] if flag == "--existing-project" => {
            (Some(text(directory)?), args)
        }
        args => (None, args),
    };
    let [workspace, act, args @ ..] = args else {
        return None;
    };
    let (act, command) = match (act.to_str()?, args) {
        ("put", [write_id, category, summary, rationale, command @ ..]) => {
            let content = content([category, summary, rationale])?;
            let form = WriteForm::Put(PutForm { content });
            let write_id = text(write_id)?;
            (Act::Write { write_id, form }, command)
        }
        (
            "correct",
            [
                write_id,
                key,
                revision,
                category,
                summary,
                rationale,
                command @ ..,
            ],
        ) => {
            let form = WriteForm::Correct(CorrectForm {
                key: text(key)?,
                revision: number(revision)?,
                content: content([category, summary, rationale])?,
            });
            let write_id = text(write_id)?;
            (Act::Write { write_id, form }, command)
        }
        ("retire", [write_id, key, revision, command @ ..]) => {
            let (key, revision) = (text(key)?, number(revision)?);
            let form = WriteForm::Retire(RetireForm { key, revision });
            let write_id = text(write_id)?;
            (Act::Write { write_id, form }, command)
        }
        ("read", [key, revision, command @ ..]) => {
            let (key, revision) = (text(key)?, number(revision)?);
            (Act::Read { key, revision }, command)
        }
        _ => return None,
    };
    let (program, gateway_args) = command.split_first()?;
    Some((directory, text(workspace)?, act, program, gateway_args))
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let Some((directory, workspace, act, program, gateway_args)) = asked(&args) else {
        let _ = writeln!(std::io::stderr(), "{USAGE}");
        return ExitCode::from(2);
    };
    let mut client = match Client::spawn(Command::new(program).args(gateway_args)) {
        Ok(client) => client,
        Err(error) => {
            say(&format!("the gateway did not start: {error}"));
            return ExitCode::FAILURE;
        }
    };
    let done = bound(&mut client, workspace, directory).is_some_and(|handle| match act {
        Act::Write { write_id, form } => write(&mut client, handle, write_id, form),
        Act::Read { key, revision } => read(&mut client, handle, key, revision),
    });
    let _ = client.close(EXIT_WAIT);
    if done {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn say(line: &str) {
    let _ = std::io::stderr().write_all(format!("reference_writer: {line}\n").as_bytes());
}

/// Prints an answer; `false` where standard output takes no line. An answer that holds a word this client does not know
/// has no line.
fn relayed(answer: &impl Serialize) -> bool {
    let Ok(line) = serde_json::to_string(answer) else {
        say("an answer holds a word this client does not know");
        return true;
    };
    writeln!(std::io::stdout(), "{line}").is_ok()
}

/// Binds the workspace for Read and `write` of its memory; the handle, where the build serves `write`.
fn bound(client: &mut Client, workspace: String, directory: Option<String>) -> Option<String> {
    let bind = BindRequest {
        request_id: String::new(),
        versions: vec![CONTRACT_VERSION_2],
        workspace,
        principal: NAME.to_owned(),
        host_session: NAME.to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["read".to_owned(), "write".to_owned()],
        existing_project: directory.is_some(),
        directory,
    };
    let BindReply::Answer(answer) = client.bind(bind, BIND_WAIT) else {
        say("the Bind got no usable answer");
        return None;
    };
    let BindBody::Bound {
        handle,
        capabilities,
        ..
    } = &answer.body
    else {
        relayed(&answer);
        return None;
    };
    // A client sends a `write` only where the build's capability lists it.
    let is_served = (capabilities.iter())
        .any(|it| it.source == "memory" && it.operations.contains(&Operation::Write));
    if !is_served {
        say("the build serves no `write` of `memory`");
        return None;
    }
    Some(handle.clone())
}

/// Sends the write, and again while the gateway answers `unavailable`; true where it took effect.
fn write(client: &mut Client, handle: String, write_id: String, form: WriteForm) -> bool {
    let write = WriteRequest {
        request_id: String::new(),
        handle,
        source: "memory".to_owned(),
        write_id,
        deadline_ms: DEADLINE_MS.1,
        form,
    };
    let mut is_unknown = false;
    for _ in 0..=RESENDS {
        // The gateway ended, or it can still work the line that the client gave up: a resend is left to a new gateway.
        let Reply::Answer(answer) = client.write(write.clone()) else {
            is_unknown = true;
            break;
        };
        if !relayed(&answer) {
            return false;
        }
        match answer.body {
            WriteBody::Answered(WriteOutcome::Written { .. }) => return true,
            WriteBody::Answered(WriteOutcome::Unavailable) => is_unknown = true,
            // These say nothing of an earlier send.
            WriteBody::Answered(WriteOutcome::Denied | WriteOutcome::Missing)
            | WriteBody::Refused {
                refusal: Refusal::RecordProtected,
            } => break,
            _ => return false,
        }
    }
    if is_unknown {
        say("the write's outcome is unknown: it may stand");
    }
    false
}

/// Reads the pair and follows `changed`; true where a Read answered with content.
fn read(client: &mut Client, handle: String, key: String, revision: u64) -> bool {
    let mut read = ReadRequest {
        request_id: String::new(),
        handle,
        source: "memory".to_owned(),
        key,
        revision,
        deadline_ms: DEADLINE_MS.1,
    };
    for _ in 0..=MAX_CHANGED_FOLLOWS {
        let Reply::Answer(answer) = client.read(read.clone()) else {
            say("the Read got no answer");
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
