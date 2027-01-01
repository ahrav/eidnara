//! A second reference client of the portable contract: it binds a workspace under version 2 and sends one `write`, or
//! reads the pair that an earlier one answered, through the contract crate's client transport.
//!
//! `reference_writer [--existing-project <directory>] <workspace> <act> <gateway program> [<gateway argument>...]` starts
//! the gateway. With the option it binds the project that the absolute path `directory` maps to. `<act>` is one of
//! `put <write_id> <category> <summary> <rationale>`, `retire <write_id> <key> <revision>`,
//! `correct <write_id> <key> <revision> <category> <summary> <rationale>` and `read <key> <revision>`, which follows
//! `changed` with the pair named in the reply, up to three times.
//!
//! Each answer is one JSON line on standard output as the client decoded it. Bind's lacks its one member `handle`, and
//! nothing stands in its place. A `write` answered `unavailable` is sent again under its `write_id`, at most three times,
//! since that answer does not say whether the write stands. One that gets no answer in its time is not: its line may still
//! occupy the gateway. Either is settled by a new start with the same arguments over the same data root, by any answer but
//! `unavailable` and `denied`.
//!
//! The status is 0 behind `written` or `content`, 2 for a usage error, and 1 otherwise, behind a line on standard error
//! that says why and holds no value of the arguments. The gateway's log stands on standard error too.

use std::io::Write as _;
use std::process::{Command, ExitCode};
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION_2, Client, CorrectForm, DEADLINE_MS,
    MAX_CHANGED_FOLLOWS, MemoryContent, Operation, PutForm, ReadBody, ReadOutcome, ReadRequest,
    Reply, Request, RetireForm, WriteBody, WriteForm, WriteOutcome, WriteRequest,
};

/// The client's principal and host session.
const NAME: &str = "reference-writer";
/// How long the client waits for Bind's answer, which has no deadline of its own.
const BIND_WAIT: Duration = Duration::from_secs(60);
/// How long the gateway has to exit behind the end of its input, past which the client kills it.
const EXIT_WAIT: Duration = Duration::from_secs(2);
/// How often a `write` whose outcome is unknown is sent again.
const MAX_RESENDS: u32 = 3;

const USAGE: &str = "usage: reference_writer [--existing-project <directory>] <workspace> (put <write_id> <category> \
    <summary> <rationale> | correct <write_id> <key> <revision> <category> <summary> <rationale> | retire <write_id> \
    <key> <revision> | read <key> <revision>) <gateway program> [<argument>...], in UTF-8";

/// The request that `args` opens with, without its handle, and what stands behind it; `None` for a usage error.
fn request(args: &[String]) -> Option<(Request, &[String])> {
    let content = |[category, summary, rationale]: [&String; 3]| MemoryContent {
        category: category.clone(),
        summary: summary.clone(),
        rationale: rationale.clone(),
    };
    let pair = |key: &String, revision: &String| Some((key.clone(), revision.parse().ok()?));
    let (request_id, handle) = (String::new(), String::new());
    let (source, deadline_ms) = ("memory".to_owned(), DEADLINE_MS.1);
    let (write_id, form, gateway) = match args {
        [act, key, revision, gateway @ ..] if act == "read" => {
            let (key, revision) = pair(key, revision)?;
            let read = ReadRequest {
                request_id,
                handle,
                source,
                key,
                revision,
                deadline_ms,
            };
            return Some((Request::Read(read), gateway));
        }
        [act, id, key, revision, gateway @ ..] if act == "retire" => {
            let (key, revision) = pair(key, revision)?;
            (id, WriteForm::Retire(RetireForm { key, revision }), gateway)
        }
        [act, id, a, b, c, gateway @ ..] if act == "put" => {
            let content = content([a, b, c]);
            (id, WriteForm::Put(PutForm { content }), gateway)
        }
        [act, id, key, revision, a, b, c, gateway @ ..] if act == "correct" => {
            let ((key, revision), content) = (pair(key, revision)?, content([a, b, c]));
            let form = CorrectForm {
                key,
                revision,
                content,
            };
            (id, WriteForm::Correct(form), gateway)
        }
        _ => return None,
    };
    let write = WriteRequest {
        request_id,
        handle,
        source,
        write_id: write_id.clone(),
        deadline_ms,
        form,
    };
    Some((Request::Write(write), gateway))
}

/// Says why the client ends with 1.
fn say(why: &str) -> ExitCode {
    let _ = writeln!(std::io::stderr(), "reference_writer: {why}");
    ExitCode::FAILURE
}

fn main() -> ExitCode {
    let args = std::env::args_os()
        .skip(1)
        .map(std::ffi::OsString::into_string);
    let args: Vec<String> = args.collect::<Result<_, _>>().unwrap_or_default();
    let (directory, args) = match args.as_slice() {
        [flag, directory, args @ ..] if flag == "--existing-project" => (Some(directory), args),
        args => (None, args),
    };
    let stated = args.split_first().and_then(|(workspace, args)| {
        let (request, gateway) = request(args)?;
        Some((workspace, request, gateway.split_first()?))
    });
    let Some((workspace, request, (program, gateway_args))) = stated else {
        let _ = writeln!(std::io::stderr(), "{USAGE}");
        return ExitCode::from(2);
    };
    let bind = BindRequest {
        request_id: String::new(),
        versions: vec![CONTRACT_VERSION_2],
        workspace: workspace.clone(),
        principal: NAME.to_owned(),
        host_session: NAME.to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["read".to_owned(), "write".to_owned()],
        directory: directory.cloned(),
        existing_project: directory.is_some(),
    };
    let ended = Client::spawn(Command::new(program).args(gateway_args))
        .map_err(|_| "the gateway did not start")
        .and_then(|mut client| {
            let ended = served(&mut client, bind, request);
            let _ = client.close(EXIT_WAIT);
            ended
        });
    ended.map_or_else(say, |()| ExitCode::SUCCESS)
}

/// Prints `answer` as one line, less the member `handle`.
fn print(answer: &impl serde::Serialize) -> Result<(), &'static str> {
    let mut answer = serde_json::to_value(answer)
        .map_err(|_| "an answer holds a word this client does not know")?;
    (answer.as_object_mut()).and_then(|members| members.remove("handle"));
    writeln!(std::io::stdout(), "{answer}").map_err(|_| "an answer was not printed")
}

/// Binds, and sends `request` under the binding.
fn served(client: &mut Client, bind: BindRequest, request: Request) -> Result<(), &'static str> {
    let BindReply::Answer(answer) = client.bind(bind, BIND_WAIT) else {
        return Err("the Bind got no usable answer");
    };
    print(&answer)?;
    let BindBody::Bound {
        handle,
        capabilities,
        ..
    } = answer.body
    else {
        return Err("the Bind was refused");
    };
    let writes = (capabilities.iter())
        .any(|it| it.source == "memory" && it.operations.contains(&Operation::Write));
    match request {
        Request::Read(read) => follow(client, ReadRequest { handle, ..read }),
        Request::Write(write) if writes => settle(client, &WriteRequest { handle, ..write }),
        _ => Err("the gateway's build serves no write"),
    }
}

/// Sends `write`, and again while the answer is `unavailable`, within the bound on resends. A `denied` to a resend leaves
/// open whether an earlier send took effect.
fn settle(client: &mut Client, write: &WriteRequest) -> Result<(), &'static str> {
    for resends in 0..=MAX_RESENDS {
        let Reply::Answer(answer) = client.write(write.clone()) else {
            break;
        };
        print(&answer)?;
        match answer.body {
            WriteBody::Answered(WriteOutcome::Written { .. }) => return Ok(()),
            WriteBody::Answered(WriteOutcome::Unavailable) => {}
            WriteBody::Answered(WriteOutcome::Denied) if resends > 0 => break,
            _ => return Err("the write was not answered `written`"),
        }
    }
    Err("the write may stand; the same write settles it on a binding of this memory that allows it")
}

/// Sends `read` and follows `changed`.
fn follow(client: &mut Client, mut read: ReadRequest) -> Result<(), &'static str> {
    for _ in 0..=MAX_CHANGED_FOLLOWS {
        let Reply::Answer(answer) = client.read(read.clone()) else {
            break;
        };
        print(&answer)?;
        match answer.body {
            ReadBody::Answered(ReadOutcome::Content { .. }) => return Ok(()),
            ReadBody::Answered(ReadOutcome::Changed { key, revision }) => {
                (read.key, read.revision) = (key, revision);
            }
            _ => break,
        }
    }
    Err("the Read was not answered `content`")
}
