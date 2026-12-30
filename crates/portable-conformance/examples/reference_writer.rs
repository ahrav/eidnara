//! The second reference example of the portable contract: a host's task that writes to memory through the contract crate's
//! client, and that needs no harness, host system or model.
//!
//! `reference_writer <workspace> [--existing-project <directory>] <task> -- <gateway program> [<gateway argument>...]`
//! starts
//! the gateway, binds the workspace under version 2 and does the one task, which is one of:
//!
//! - `put <write id> <category> <summary> <rationale>` adds a record;
//! - `correct <write id> <key> <revision> <category> <summary> <rationale>` replaces the text of the record at that pair;
//! - `retire <write id> <key> <revision>` retires the record at that pair;
//! - `read <key> <revision>` reads the pair and follows `changed` up to three times.
//!
//! It writes each answer of the gateway as one JSON line, Bind's with the handle left empty, which nobody but the host
//! holds. It sends a `write` only where Bind's capabilities list the word for `memory`. A `write` that the gateway answers
//! `unavailable` is sent again under the same write id, up to three times: that answer does not say whether the write
//! stands. Where none of them settles it, where a `denied` or a refusal that this client does not know answers one that is
//! sent again, and where no answer came at all, the write is left open and the task says so on standard error. The
//! same task, started again with the same write id on the same store, can tell, and a write that stood takes no second
//! effect. A task does
//! not know that it was started again: a `denied` that it then gets leaves the earlier write open too. The task ends with
//! status 0 where the write answered
//! `written` or the Read `content` and standard output took each line, with 2 for a usage error and with 1 otherwise.

use std::io::Write;
use std::process::{Command, ExitCode};
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION_2, Client, CorrectForm, MAX_CHANGED_FOLLOWS,
    MemoryContent, Operation, PutForm, ReadBody, ReadOutcome, ReadRequest, Refusal, Reply,
    RetireForm, WriteBody, WriteForm, WriteOutcome, WriteRequest,
};
use serde::Serialize;

/// The task's principal and host session.
const NAME: &str = "reference-writer";

/// How long the task waits for Bind's answer, above the 37 s or so that a gateway of this build can take for one.
const BIND_WAIT: Duration = Duration::from_secs(60);

/// How long the task waits for its gateway to exit behind the end of its input.
const EXIT_WAIT: Duration = Duration::from_secs(2);

/// How often a `write` answered `unavailable` is sent again, and how long the task waits ahead of each: working values.
const RESENDS: usize = 3;
const RESEND_WAIT: Duration = Duration::from_millis(250);

const DEADLINE_MS: u32 = 5000;

const USAGE: &str = "usage: reference_writer <workspace> [--existing-project <directory>] <task> -- <gateway program> \
                     [<argument>...], where <task> is put <write id> <category> <summary> <rationale>, correct <write id> \
                     <key> <revision> <category> <summary> <rationale>, retire <write id> <key> <revision> or read <key> \
                     <revision>";

enum Task {
    Write(String, WriteForm),
    Read(String, u64),
}

fn main() -> ExitCode {
    // An argument outside UTF-8 is a usage error too.
    let args: Option<Vec<String>> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string().ok())
        .collect();
    let args = args.unwrap_or_default();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let Some((bind, task, [program, gateway_args @ ..])) = parsed(&args) else {
        said(USAGE);
        return ExitCode::from(2);
    };
    let mut client = match Client::spawn(Command::new(program).args(gateway_args)) {
        Ok(client) => client,
        Err(error) => {
            said(&format!(
                "reference_writer: the gateway did not start: {error}"
            ));
            return ExitCode::FAILURE;
        }
    };
    let is_done = done(&mut client, bind, task);
    let _ = client.close(EXIT_WAIT);
    if is_done {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// The Bind, the task and the gateway's command line that the arguments state.
fn parsed<'a, 'b>(args: &'a [&'b str]) -> Option<(BindRequest, Task, &'a [&'b str])> {
    let (workspace, directory, rest) = match args {
        [workspace, "--existing-project", directory, rest @ ..] => {
            (workspace, Some((*directory).to_owned()), rest)
        }
        [workspace, rest @ ..] => (workspace, None, rest),
        [] => return None,
    };
    let content = |category: &str, summary: &str, rationale: &str| MemoryContent {
        category: category.to_owned(),
        summary: summary.to_owned(),
        rationale: rationale.to_owned(),
    };
    let write = |id: &str, form| Task::Write(id.to_owned(), form);
    let (task, command) = match rest {
        ["put", id, category, summary, rationale, command @ ..] => {
            let content = content(category, summary, rationale);
            (write(id, WriteForm::Put(PutForm { content })), command)
        }
        [
            "correct",
            id,
            key,
            revision,
            category,
            summary,
            rationale,
            command @ ..,
        ] => {
            let form = CorrectForm {
                key: (*key).to_owned(),
                revision: revision.parse().ok()?,
                content: content(category, summary, rationale),
            };
            (write(id, WriteForm::Correct(form)), command)
        }
        ["retire", id, key, revision, command @ ..] => {
            let form = RetireForm {
                key: (*key).to_owned(),
                revision: revision.parse().ok()?,
            };
            (write(id, WriteForm::Retire(form)), command)
        }
        ["read", key, revision, command @ ..] => {
            let revision = revision.parse().ok()?;
            (Task::Read((*key).to_owned(), revision), command)
        }
        _ => return None,
    };
    let ["--", command @ ..] = command else {
        return None;
    };
    let bind = BindRequest {
        request_id: String::new(),
        versions: vec![CONTRACT_VERSION_2],
        workspace: (*workspace).to_owned(),
        principal: NAME.to_owned(),
        host_session: NAME.to_owned(),
        sources: vec!["memory".to_owned()],
        operations: ["read", "write"].map(str::to_owned).to_vec(),
        existing_project: directory.is_some(),
        directory,
    };
    Some((bind, task, command))
}

/// Binds and does the task; true where it ended as the module documentation states for status 0.
fn done(client: &mut Client, bind: BindRequest, task: Task) -> bool {
    let BindReply::Answer(mut bound) = client.bind(bind, BIND_WAIT) else {
        said("reference_writer: the gateway gave the Bind no answer that this client takes");
        return false;
    };
    let (handle, writes) = match &mut bound.body {
        BindBody::Bound {
            handle,
            capabilities,
            ..
        } => {
            let writes = capabilities
                .iter()
                .any(|it| it.source == "memory" && it.operations.contains(&Operation::Write));
            (std::mem::take(handle), writes)
        }
        BindBody::Refused { .. } => {
            relayed(&bound);
            return false;
        }
    };
    if !relayed(&bound) {
        return false;
    }
    match task {
        Task::Write(..) if !writes => {
            said("reference_writer: the build serves no `write` of `memory`");
            false
        }
        Task::Write(write_id, form) => written(client, handle, write_id, form),
        Task::Read(key, revision) => read(client, handle, key, revision),
    }
}

/// Sends the write, and again while its answer is `unavailable`; true where it answered `written`.
fn written(client: &mut Client, handle: String, write_id: String, form: WriteForm) -> bool {
    let request = WriteRequest {
        request_id: String::new(),
        handle,
        source: "memory".to_owned(),
        write_id,
        deadline_ms: DEADLINE_MS,
        form,
    };
    for sent in 0..=RESENDS {
        if sent > 0 {
            std::thread::sleep(RESEND_WAIT);
        }
        // The client gave up, so the gateway has ended or an earlier line still occupies it: no line is sent behind that.
        let Reply::Answer(answer) = client.write(request.clone()) else {
            break;
        };
        let is_shown = relayed(&answer);
        match answer.body {
            WriteBody::Answered(WriteOutcome::Unavailable) if is_shown => {}
            WriteBody::Answered(WriteOutcome::Unavailable) => break,
            WriteBody::Answered(WriteOutcome::Written { .. }) => return is_shown,
            // Neither tells what became of the write as it was sent before.
            WriteBody::Answered(WriteOutcome::Denied)
            | WriteBody::Refused {
                refusal: Refusal::Unrecognized,
            } if sent > 0 => break,
            _ => return false,
        }
    }
    said(
        "reference_writer: the write may stand; the same task with the same write id, on the same store, can tell",
    );
    false
}

/// Reads the pair and follows `changed`; true where a Read answered `content`.
fn read(client: &mut Client, handle: String, key: String, revision: u64) -> bool {
    let mut request = ReadRequest {
        request_id: String::new(),
        handle,
        source: "memory".to_owned(),
        key,
        revision,
        deadline_ms: DEADLINE_MS,
    };
    for _ in 0..=MAX_CHANGED_FOLLOWS {
        let Reply::Answer(answer) = client.read(request.clone()) else {
            return false;
        };
        match (relayed(&answer), answer.body) {
            (true, ReadBody::Answered(ReadOutcome::Content { .. })) => return true,
            (true, ReadBody::Answered(ReadOutcome::Changed { key, revision })) => {
                (request.key, request.revision) = (key, revision);
            }
            _ => return false,
        }
    }
    false
}

/// Writes an answer as one line of standard output, and says instead that it cannot where the answer holds a word that
/// this client does not know; false where standard output takes no line.
fn relayed(answer: &impl Serialize) -> bool {
    match serde_json::to_string(answer) {
        Ok(line) => writeln!(std::io::stdout(), "{line}").is_ok(),
        Err(_) => {
            said("reference_writer: an answer holds a word this client does not know");
            true
        }
    }
}

fn said(line: &str) {
    let _ = writeln!(std::io::stderr(), "{line}");
}
