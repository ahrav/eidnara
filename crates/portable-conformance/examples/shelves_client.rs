//! A client of version 2 of the portable contract for a host that keeps several shelves of memory: it binds a workspace
//! for a principal, maps each `<alias>=<workspace>` it is given by one `reach`, asks one Find over the binding's own
//! memory and every alias, reads each result, and prints the results shelf by shelf.
//!
//! `shelves_client <workspace> <principal> <query> [<alias>=<workspace>...] -- <gateway program> [<argument>...]`
//! starts the gateway. The aliases are the host's own names for its wider shelves, widest first: an organization's, a
//! team's, a task's. The store keeps no kind for a workspace, so the shelf of a result is the alias that this call gave.
//!
//! The Find's own order is the provider's: more of the query's terms first, and of equal records the one written
//! last, whichever source holds it. This client prints in the host's order instead: each alias in the order given,
//! then the binding's own workspace, then the principal's own records, which apply to that principal alone. Inside a
//! shelf the Find's order stands. Each line is one JSON object: `shelf`, `place` (the place in the Find's answer),
//! `scope`, `author` and `applies_to` as the answer gives them, `label`, and the record's `category` and `summary`.
//! The first line holds the Find's report for each source.
//!
//! The client exits with 0 when Bind binds version 2, the `reach` answers `reached`, the Find answers, and every
//! result reads `content`; with 2 for a usage error and 1 otherwise. A build that binds version 1 serves no alias and
//! no record of scope `principal`, and the client says so and exits 1.

use std::ffi::OsString;
use std::io::Write;
use std::process::{Command, ExitCode};
use std::time::Duration;

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION, CONTRACT_VERSION_2, Client, FindBody,
    FindRequest, FindResult, ReachBody, ReachOutcome, ReachRequest, ReachSource, ReadBody,
    ReadOutcome, ReadRequest, Reply, Scope,
};
use serde_json::{Value, json};

/// The client's host session.
const NAME: &str = "shelves-client";

/// The most results the one Find answers.
const LIMIT: u32 = 10;

/// As the reference client: the wait for a clean exit of the gateway behind the end of its input.
const EXIT_WAIT: Duration = Duration::from_secs(2);

const USAGE: &str = "usage: shelves_client <workspace> <principal> <query> [<alias>=<workspace>...] -- <gateway program> [<argument>...]";

fn said(line: &str) {
    let _ = writeln!(std::io::stderr(), "shelves_client: {line}");
}

/// A word or a report as JSON; `null` for one that holds a word this client does not know, which does not encode.
fn word(value: &impl serde::Serialize) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let Some(cut) = args.iter().position(|arg| arg == "--") else {
        let _ = writeln!(std::io::stderr(), "{USAGE}");
        return ExitCode::from(2);
    };
    let texts: Option<Vec<&str>> = args[..cut].iter().map(|arg| arg.to_str()).collect();
    let (Some([workspace, principal, query, shelves @ ..]), [program, gateway_args @ ..]) =
        (texts.as_deref(), &args[cut + 1..])
    else {
        let _ = writeln!(std::io::stderr(), "{USAGE}");
        return ExitCode::from(2);
    };
    let Some(shelves) = shelves
        .iter()
        .map(|shelf| shelf.split_once('='))
        .collect::<Option<Vec<_>>>()
    else {
        let _ = writeln!(std::io::stderr(), "{USAGE}");
        return ExitCode::from(2);
    };
    let Ok(mut client) = Client::spawn(Command::new(program).args(gateway_args)) else {
        said("the gateway did not start");
        return ExitCode::FAILURE;
    };
    let completed = asked(&mut client, workspace, principal, query, &shelves);
    let _ = client.close(EXIT_WAIT);
    if completed {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Binds, maps the shelves, finds once and reads; true when all of it answered as the module documentation states.
fn asked(
    client: &mut Client,
    workspace: &str,
    principal: &str,
    query: &str,
    shelves: &[(&str, &str)],
) -> bool {
    let aliases = shelves.iter().map(|(alias, _)| (*alias).to_owned());
    let sources: Vec<String> = std::iter::once("memory".to_owned())
        .chain(aliases)
        .collect();
    let bind = BindRequest {
        request_id: String::new(),
        versions: vec![CONTRACT_VERSION, CONTRACT_VERSION_2],
        workspace: workspace.to_owned(),
        principal: principal.to_owned(),
        host_session: NAME.to_owned(),
        sources: sources.clone(),
        operations: ["find", "read", "reach"].map(str::to_owned).to_vec(),
        directory: None,
        existing_project: false,
    };
    let BindReply::Answer(bound) = client.bind(bind, portable_conformance::REFERENCE_BIND_WAIT)
    else {
        said("Bind had no answer");
        return false;
    };
    let BindBody::Bound {
        version, handle, ..
    } = bound.body
    else {
        said("Bind was refused");
        return false;
    };
    if version != CONTRACT_VERSION_2 {
        said("the build bound version 1, which serves no alias and no record of scope principal");
        return false;
    }
    if !shelves.is_empty() {
        let reach = ReachRequest {
            request_id: String::new(),
            handle: handle.clone(),
            sources: shelves
                .iter()
                .map(|(alias, workspace)| ReachSource {
                    source: (*alias).to_owned(),
                    workspace: (*workspace).to_owned(),
                    directory: None,
                    existing_project: false,
                })
                .collect(),
        };
        let reached = client.reach(reach, portable_conformance::REFERENCE_BIND_WAIT);
        let reached = matches!(
            reached,
            Reply::Answer(answer) if matches!(
                answer.body,
                ReachBody::Answered { outcome: ReachOutcome::Reached }
            )
        );
        if !reached {
            said(
                "the reach was not reached: each alias is a lower-case name that no other names, and no two name one workspace",
            );
            return false;
        }
    }
    let find = FindRequest {
        request_id: String::new(),
        handle: handle.clone(),
        query: query.to_owned(),
        sources: sources.clone(),
        limit: LIMIT,
        deadline_ms: 5000,
        candidates: None,
    };
    let Reply::Answer(found) = client.find(find) else {
        said("the Find had no answer");
        return false;
    };
    let FindBody::Found {
        results,
        sources: reports,
    } = found.body
    else {
        said("the Find was refused");
        return false;
    };
    let mut lines = vec![(0, json!({ "sources": word(&reports) }))];
    let mut whole = true;
    for (place, result) in results.into_iter().enumerate() {
        match line_of(client, &handle, &sources, place + 1, result) {
            Some(line) => lines.push(line),
            None => whole = false,
        }
    }
    // A stable sort: inside one shelf the Find's order stands.
    lines.sort_by_key(|(shelf, _)| *shelf);
    lines.iter().all(|(_, line)| {
        serde_json::to_string(line).is_ok_and(|line| writeln!(std::io::stdout(), "{line}").is_ok())
    }) && whole
}

/// One result's line beside the place of its shelf in the host's order: the aliases as given from 1, then the
/// binding's own workspace, then the principal's own records.
fn line_of(
    client: &mut Client,
    handle: &str,
    sources: &[String],
    place: usize,
    result: FindResult,
) -> Option<(usize, Value)> {
    let own = (result.provenance.as_ref()).is_some_and(|stated| stated.scope == Scope::Principal);
    let alias = sources.iter().position(|source| *source == result.source)?;
    let shelf = match (alias, own) {
        (0, false) => sources.len(),
        (0, true) => sources.len() + 1,
        (alias, _) => alias,
    };
    let mut read = ReadRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        source: result.source.clone(),
        key: result.key,
        revision: result.revision,
        deadline_ms: 5000,
    };
    for _ in 0..=portable_contract::MAX_CHANGED_FOLLOWS {
        let Reply::Answer(answer) = client.read(read.clone()) else {
            break;
        };
        match answer.body {
            ReadBody::Answered(ReadOutcome::Content {
                content,
                provenance,
                ..
            }) => {
                let line = json!({
                    "shelf": if own { "own" } else { result.source.as_str() },
                    "place": place,
                    "scope": word(&provenance.scope),
                    "author": provenance.author,
                    "applies_to": provenance.applies_to,
                    "label": word(&provenance.label),
                    "category": content.category,
                    "summary": content.summary,
                });
                return Some((shelf, line));
            }
            ReadBody::Answered(ReadOutcome::Changed { key, revision }) => {
                (read.key, read.revision) = (key, revision);
            }
            _ => break,
        }
    }
    said("a result did not read as content");
    None
}
