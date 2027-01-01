//! The second reference example of the portable contract: it binds a workspace under version 2 and writes to its memory
//! through the contract crate's client transport, as a host's task would, and needs no harness, host system or model.
//!
//! `reference_writer [--existing-project <directory>] <workspace> <act> -- <gateway program> [<gateway argument>...]`,
//! where `<act>` is one of these:
//!
//! - `put <write_id> <category> <summary> <rationale>` records a memory;
//! - `correct <write_id> <key> <revision> <category> <summary> <rationale>` gives the record of a pair a new text;
//! - `retire <write_id> <key> <revision>` retires the record of a pair;
//! - `read <key> <revision>` reads a pair and follows `changed` up to three times.
//!
//! With `--existing-project` the Bind maps the workspace to the existing project at the absolute path `<directory>`. The
//! binding's principal is `reference-writer`, whoever starts the example.
//!
//! What stands in the arguments, a memory's text and the `write_id` among it, can be read by other users of the machine
//! in its list of processes, and can stay in a shell's history: a host that writes a person's text calls
//! `Client::write` from its own process. A key that holds U+0000, which the contract allows, is no argument.
//!
//! A write that its gateway answers `unavailable` may stand all the same. The example sends it again under the same
//! `write_id`, up to three times with a growing pause ahead of each, which takes no second effect. Where the last send is
//! answered so too, where a `denied` comes behind one that was, which does not settle it, or where the gateway gives no
//! answer, the example says on standard error that the outcome is unknown. The same command then sends the same write again
//! on a new gateway, but only where that gateway has the same store and the same workspace: on any other, as with another
//! principal, it is a first write and can take effect a second time. A `denied` of that start leaves the earlier one open
//! too, and the example says so behind each `denied`, since it knows no earlier start.
//!
//! It prints each answer to the write or the Read as one JSON line, and the answer of a refused Bind; that of a Bind that
//! bound holds the handle, and it prints none. An `outcome` of a write or a Read that the example does not know is printed
//! as `unavailable`; an answer whose refusal or scope is such a word has no line, which it says on standard error. It
//! exits with 0 behind a printed `written` or `content`, with 2 for a usage error and with 1 otherwise; where a `written`
//! could not be printed, it says that the write took effect. The gateway's log stands on standard error.

use std::ffi::OsString;
use std::io::Write;
use std::process::{Command, ExitCode};
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION_2, Client, CorrectForm, DEADLINE_MS,
    MAX_CHANGED_FOLLOWS, MemoryContent, Operation, PutForm, ReadBody, ReadOutcome, ReadRequest,
    Reply, RetireForm, WriteBody, WriteForm, WriteOutcome, WriteRequest,
};
use serde::Serialize;

/// The example's principal and host session.
const NAME: &str = "reference-writer";

/// How often a write that was answered `unavailable` is sent again: a working value.
const RESENDS: u32 = 3;

/// The pause ahead of the first resend, and by how much each later one is longer: a working value, which a store that
/// starts can outlast.
const PAUSE: Duration = Duration::from_millis(250);

/// How long the example waits for the Bind's answer, above what a Bind of the release's build can take. It is
/// `portable_conformance::REFERENCE_BIND_WAIT`, written again since this example links the contract crate alone: change the
/// two together.
const BIND_WAIT: Duration = Duration::from_secs(60);

/// How long it waits for its gateway to exit behind the end of the gateway's input, past which it kills it.
const EXIT_WAIT: Duration = Duration::from_secs(2);

const USAGE: &str = "usage: reference_writer [--existing-project <directory>] <workspace> <act> -- <gateway program> [<argument>...]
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
            let form = WriteForm::Retire(RetireForm {
                key,
                revision,
                order: None,
            });
            let write_id = text(write_id)?;
            (Act::Write { write_id, form }, command)
        }
        ("read", [key, revision, command @ ..]) => {
            let (key, revision) = (text(key)?, number(revision)?);
            (Act::Read { key, revision }, command)
        }
        _ => return None,
    };
    // At its one place, so no act that lacks a text takes the gateway's program for it.
    let (separator, command) = command.split_first()?;
    let (program, gateway_args) = command.split_first().filter(|_| separator == "--")?;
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
    let operation = match act {
        Act::Write { .. } => Operation::Write,
        Act::Read { .. } => Operation::Read,
    };
    let bound = bound(&mut client, workspace, directory, operation);
    let done = bound.is_some_and(|handle| match act {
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

/// Prints an answer; `false`, and a word on standard error, where standard output takes no line or the answer has none,
/// since it holds a word that this client does not know.
fn relayed(answer: &impl Serialize) -> bool {
    let Ok(line) = serde_json::to_string(answer) else {
        say("an answer holds a word this client does not know");
        return false;
    };
    let is_printed = writeln!(std::io::stdout(), "{line}").is_ok();
    if !is_printed {
        say("an answer could not be printed");
    }
    is_printed
}

/// Binds the workspace for Read and `write` of its memory; the handle, where the binding serves `operation`.
fn bound(
    client: &mut Client,
    workspace: String,
    directory: Option<String>,
    operation: Operation,
) -> Option<String> {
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
        unsupported,
        ..
    } = &answer.body
    else {
        relayed(&answer);
        return None;
    };
    // A client sends a `write` only where the build's capability lists it. What `unsupported` names is not served, for
    // whatever reason.
    let is_served = (capabilities.iter())
        .any(|it| it.source == "memory" && it.operations.contains(&operation))
        && unsupported.iter().all(|it| it.operation != operation);
    if !is_served {
        let word = operation.word();
        say(&format!("the binding serves no `{word}` of `memory`"));
        return None;
    }
    Some(handle.clone())
}

/// Sends the write, and again while the gateway answers `unavailable`; true where it took effect and its answer was printed.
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
    for resend in 0..=RESENDS {
        std::thread::sleep(PAUSE * resend);
        // The gateway ended, or it can still work the line that the client gave up: a resend is left to a new gateway.
        let Reply::Answer(answer) = client.write(write.clone()) else {
            is_unknown = true;
            break;
        };
        let is_printed = relayed(&answer);
        match answer.body {
            WriteBody::Answered(WriteOutcome::Written { .. }) => {
                if !is_printed {
                    say("the write took effect");
                }
                return is_printed;
            }
            WriteBody::Answered(WriteOutcome::Unavailable) => is_unknown = true,
            // This says nothing of an earlier send.
            WriteBody::Answered(WriteOutcome::Denied) => {
                if !is_unknown {
                    say(
                        "the write was denied; where an earlier start sent it, that send may stand",
                    );
                }
                break;
            }
            _ => return false,
        }
        if !is_printed {
            break;
        }
    }
    if is_unknown {
        say("the write's outcome is unknown: it may stand");
    }
    false
}

/// Reads the pair and follows `changed`; true where a Read answered with content and that answer was printed.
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
