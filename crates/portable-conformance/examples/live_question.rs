//! A host's one question for one person over the memory and over a service of the host's own that changes meanwhile:
//! one ranked list of both, of which each result is read again before anything is printed.
//!
//! `live_question <service ip>:<port> <person> <workspace> <query> <gateway program> [<gateway argument>...]` asks
//! once, keeps nothing for a next run and writes no file. The host vouches for the person and for the service at
//! `<ip>:<port>`, whose connection is plain. The service takes one request a connection, a JSON line of `ask`, `person`
//! and `key`, which is `null` but for `record`. It answers a JSON line, ended by a line feed: `"denied"` where she may
//! read nothing, else `{"given":...}` with:
//!
//! - for `access`, `null`: she may read;
//! - for `records`, `{"records":[...],"all":...}`: the records that she may read, each a `key`, an unsigned 64-bit
//!   `revision` and a `text`, and whether these are all that the service holds for her;
//! - for `record`, the record of that key as it is now, or `null` where there is none that she may read.
//!
//! The example asks `access` ahead of any fetch, then `records`. It binds the workspace, an id that maps no project,
//! under version 2 with the person as principal, and sends a Find for at most 32 results over `memory` and
//! `host_records`, the records as its candidates. Where she is denied the Find names `memory` alone, and where the
//! service gave no usable answer it carries no candidates. Each result is read again, a memory by a Read that follows
//! `changed` and a record by `record`. One JSON line, `{"results":[...],"sources":[...]}`, is in the Find's order.
//!
//! A result holds `source`, `key`, `revision` and `text` as the second reading gave them, a memory's text being its
//! summary, the `label` of a memory that has one, and `told`: `content`, or `changed` where that reading gave another
//! key or revision than the ranking. What is gone is left out, and nothing takes its place.
//!
//! Each report is the gateway's as the client reads it, but for its `complete` for `host_records`, which speaks of the
//! candidates alone. In its place stands the host's word, `complete` where the service gave all, else `partial`, with
//! `fetched_at_ms`, the Unix time at which the records were asked for. The Find cuts its list at 32 ahead of the second
//! reading, so `complete` does not say that every matching record is in the line: this repository's gateway puts a
//! memory that holds as many terms ahead of a record, and a record behind the cut is not shown. A record that repeats a
//! key, or whose key, revision or text is out of the contract's bounds, is not sent, the word is then `partial` too,
//! and a line on standard error counts those records, behind the second readings and only beside that word. Where the
//! service denies her at any request, the host's word is `denied`, and where it gives no usable answer within
//! 5,000 ms, `unavailable`, and it is asked nothing more. A line on standard error then names the cause of
//! `unavailable`: no connection, no whole line in that time, an answer that ends ahead of a line feed, a line of
//! another form, another record than the one asked for, or an answer of more than 1,024 records or over 8 MiB. Where
//! she is denied or the service fails behind the Find, the example sends one Find more, without the records, so that
//! they leave no gap in the list. The line then holds what that Find gave, which a memory written in between can
//! change.
//!
//! The status is 0 behind a printed line, 2 for a usage error, and 1 otherwise, also where a memory changes at every
//! Read. A usage error is also an address that is no `<ip>:<port>`, a person or a workspace that is not of 1 to 256
//! bytes and a query over 4,096 bytes: a second line names the argument, and neither the service nor the gateway is
//! asked. But for the usage, each line of the example's on standard error, beside the gateway's log, is
//! `live_question: ` and a phrase that holds no text, key, query or handle. The log is the host's alone, since it tells
//! of each Find. It says nothing of a value that the client refuses itself.

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::io::{ErrorKind, Read, Write, stdout};
use std::net::{SocketAddr, TcpStream};
use std::process::{Command, ExitCode};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION_2, Candidate, Capability, Client, Coverage,
    DEADLINE_MS, FindAnswer, FindBody, FindRequest, FindResult, HOST_RECORDS_SOURCE, KEY_BYTES,
    LIMIT, MAX_CANDIDATE_FIELDS_TOTAL_BYTES, MAX_CANDIDATES, MAX_CHANGED_FOLLOWS, MAX_QUERY_BYTES,
    MAX_REVISION, NAME_BYTES, ReadBody, ReadOutcome, ReadRequest, Reply, SourceReport,
};
use serde::{Deserialize, de::DeserializeOwned};
use serde_json::{Value, json};

/// How long one request of the service may take, from the connect to the end of its answer's line.
const SERVICE_WAIT: Duration = Duration::from_millis(DEADLINE_MS.1 as u64);

/// The longest answer that is read of the service. A Find that carries its records stays under the contract's bound of
/// 16 MiB for a line, since a candidate is longer than its record by a source and the names of members alone.
const MAX_ANSWER_BYTES: usize = 8 * 1024 * 1024;

/// How long the gateway has to exit behind the end of its input, past which it is killed.
const EXIT_WAIT: Duration = Duration::from_secs(10);

/// The phrase that says why the run ends with 1.
type Fault = &'static str;
const OVER_BOUND: &str = "the service's answer is over 1024 records or 8 MiB";

/// The other phrases for a service that gave no usable answer, one for each cause that asks another act of its
/// operator: to start it, to wait for it, to look at what ends it, and to correct the form of its answers.
const NO_CONNECTION: &str = "the service took no connection";
const LATE: &str = "the service gave no whole line within 5000 ms";
const CUT: &str = "the service ended its answer ahead of a line feed";
const NO_FORM: &str = "the service's answer is not of the form";
const ANOTHER: &str = "the service gave another record than the one asked for";

/// What the service gave, or the outcome word for the source where it gave nothing: `denied` or `unavailable`.
type Given<T> = Result<T, Coverage>;

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Answer<T> {
    Denied,
    Given(T),
}

#[derive(Deserialize)]
struct Records {
    records: Vec<Record>,
    all: bool,
    /// How many of the records the host does not send, which the service does not say.
    #[serde(skip)]
    unsent: usize,
}

#[derive(Deserialize)]
struct Record {
    key: String,
    revision: u64,
    text: String,
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let question = match Question::of(&args) {
        Ok(question) => question,
        Err(untaken) => {
            let usage = "usage: live_question <service ip>:<port> <person> <workspace> <query> \
                         <gateway program> [<gateway argument>...]";
            let _ = writeln!(std::io::stderr(), "{usage}");
            say(untaken);
            return ExitCode::from(2);
        }
    };
    match question.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(fault) => {
            say(fault);
            ExitCode::FAILURE
        }
    }
}

fn say(line: &str) {
    let _ = std::io::stderr().write_all(format!("live_question: {line}\n").as_bytes());
}

struct Question<'a> {
    service: SocketAddr,
    person: &'a str,
    workspace: &'a str,
    query: &'a str,
    program: &'a OsStr,
    gateway_args: &'a [OsString],
}

impl<'a> Question<'a> {
    /// The question of `args`, or the phrase for the first of them that is not taken. The three values that go into a
    /// request are held to the contract's bounds here, so that a run that can ask nothing asks the service nothing.
    fn of(args: &'a [OsString]) -> Result<Self, Fault> {
        let [service, person, workspace, query, program, rest @ ..] = args else {
            return Err("fewer than five arguments");
        };
        let text = |of: &'a OsString| of.to_str().ok_or("an argument is no UTF-8");
        let named = |name: &str| (NAME_BYTES.0..=NAME_BYTES.1).contains(&name.len());
        let (person, workspace, query) = (text(person)?, text(workspace)?, text(query)?);
        let service = text(service)?.parse();
        let service = service.map_err(|_| "the service's address is no <ip>:<port>")?;
        if !named(person) {
            return Err("the person is not of 1 to 256 bytes");
        } else if !named(workspace) {
            return Err("the workspace is not of 1 to 256 bytes");
        } else if query.len() > MAX_QUERY_BYTES {
            return Err("the query is over 4096 bytes");
        }
        Ok(Self {
            service,
            person,
            workspace,
            query,
            program,
            gateway_args: rest,
        })
    }

    fn run(&self) -> Result<(), Fault> {
        let access = self.ask::<()>("access", None);
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let fetched_at_ms = since.ok().map(|since| since.as_millis() as u64);
        let mut given = access.and_then(|()| self.ask::<Records>("records", None));
        if matches!(&given, Ok(given) if given.records.len() > MAX_CANDIDATES) {
            say(OVER_BOUND);
            given = Err(Coverage::Unavailable);
        }
        if let Ok(Records {
            records,
            all,
            unsent,
        }) = &mut given
        {
            let count = records.len();
            let mut keys = HashSet::new();
            records.retain(|record| {
                (KEY_BYTES.0..=KEY_BYTES.1).contains(&record.key.len())
                    && record.revision <= MAX_REVISION
                    && record.text.len() <= MAX_CANDIDATE_FIELDS_TOTAL_BYTES
                    && keys.insert(record.key.clone())
            });
            *unsent = count - records.len();
            *all &= *unsent == 0;
        }
        let (mut client, handle) = self.bound(given.is_ok())?;
        let line = self.answered(&mut client, &handle, given, fetched_at_ms);
        let unwritten = |_| "the result was not written";
        let printed = line.and_then(|line| writeln!(stdout(), "{line}").map_err(unwritten));
        let _ = client.close(EXIT_WAIT);
        printed
    }

    fn ask<T: DeserializeOwned>(&self, ask: &str, key: Option<&str>) -> Given<T> {
        let request = json!({"ask": ask, "person": self.person, "key": key});
        let answer = self.exchange(&format!("{request}\n")).and_then(|line| {
            if line.len() > MAX_ANSWER_BYTES {
                return Err(OVER_BOUND);
            }
            serde_json::from_slice(&line).map_err(|_| NO_FORM)
        });
        match answer {
            Ok(Answer::Given(given)) => Ok(given),
            Ok(Answer::Denied) => Err(Coverage::Denied),
            Err(cause) => {
                say(cause);
                Err(Coverage::Unavailable)
            }
        }
    }

    /// The line of the service's answer to `request`, or the phrase for the way in which none came.
    fn exchange(&self, request: &str) -> Result<Vec<u8>, Fault> {
        // No time left is a timeout of zero, which the socket refuses, and so an end of the exchange.
        let until = Instant::now() + SERVICE_WAIT;
        let left = || until.saturating_duration_since(Instant::now());
        let ended = |error: std::io::Error| match error.kind() {
            ErrorKind::WouldBlock | ErrorKind::TimedOut | ErrorKind::InvalidInput => LATE,
            _ => CUT,
        };
        let stream = TcpStream::connect_timeout(&self.service, left());
        let mut stream = stream.map_err(|_| NO_CONNECTION)?;
        stream.set_write_timeout(Some(left())).map_err(ended)?;
        stream.write_all(request.as_bytes()).map_err(ended)?;
        let (mut line, mut part) = (Vec::new(), [0; 8192]);
        while !line.ends_with(b"\n") && line.len() <= MAX_ANSWER_BYTES {
            stream.set_read_timeout(Some(left())).map_err(ended)?;
            let read = stream.read(&mut part).map_err(ended)?;
            let mut lines = part[..read].split_inclusive(|byte| *byte == b'\n');
            line.extend_from_slice(lines.next().ok_or(CUT)?);
        }
        Ok(line)
    }

    fn bound(&self, sends: bool) -> Result<(Client, String), Fault> {
        let mut client = Client::spawn(Command::new(self.program).args(self.gateway_args))
            .map_err(|_| "the gateway did not start")?;
        let bind = BindRequest {
            request_id: String::new(),
            versions: vec![CONTRACT_VERSION_2],
            workspace: self.workspace.to_owned(),
            principal: self.person.to_owned(),
            host_session: "live-question".to_owned(),
            sources: vec!["memory".to_owned(), HOST_RECORDS_SOURCE.to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: None,
            existing_project: false,
        };
        let takes = |of: &Capability| of.candidates && of.source == HOST_RECORDS_SOURCE;
        let lacks = |listed: &[Capability]| sends && !listed.iter().any(takes);
        let fault = match client.bind(bind, portable_conformance::REFERENCE_BIND_WAIT) {
            BindReply::Answer(answer) => match answer.body {
                BindBody::Bound { capabilities, .. } if lacks(&capabilities) => {
                    "the gateway takes no candidates"
                }
                BindBody::Bound { handle, .. } => return Ok((client, handle)),
                BindBody::Refused { .. } => "the Bind was refused; see the gateway's log",
            },
            _ => "the Bind got no usable answer",
        };
        let _ = client.close(EXIT_WAIT);
        Err(fault)
    }

    fn answered(
        &self,
        client: &mut Client,
        handle: &str,
        given: Given<Records>,
        fetched_at_ms: Option<u64>,
    ) -> Result<String, Fault> {
        let candidate = |record: Record| Candidate {
            source: HOST_RECORDS_SOURCE.to_owned(),
            key: record.key,
            revision: record.revision,
            fields: vec![record.text],
        };
        let closed = given.as_ref().err().copied();
        let all = given.as_ref().is_ok_and(|given| given.all);
        let unsent = given.as_ref().map_or(0, |given| given.unsent);
        let records = given.ok().map(|given| given.records.into_iter());
        let mut sources = vec!["memory".to_owned()];
        if closed != Some(Coverage::Denied) {
            sources.push(HOST_RECORDS_SOURCE.to_owned());
        }
        let find = FindRequest {
            request_id: String::new(),
            handle: handle.to_owned(),
            query: self.query.to_owned(),
            sources,
            limit: LIMIT.1,
            deadline_ms: DEADLINE_MS.1,
            candidates: records.map(|records| records.map(candidate).collect()),
        };
        let of_memory = |ranked: &FindResult| ranked.source != HOST_RECORDS_SOURCE;
        let (results, reports) = match client.find(find) {
            Reply::Answer(FindAnswer {
                body: FindBody::Found { results, sources },
                ..
            }) if closed.is_none() || results.iter().all(of_memory) => (results, sources),
            _ => return Err("the Find was not served; see the gateway's log"),
        };
        let mut shown = Vec::new();
        for ranked in results {
            if of_memory(&ranked) {
                shown.extend(read(client, handle, ranked)?);
                continue;
            }
            let ended = match self.ask::<Option<Record>>("record", Some(&ranked.key)) {
                Ok(Some(now)) if now.key == ranked.key => {
                    shown.push(json!({
                        "source": ranked.source, "key": now.key, "revision": now.revision,
                        "told": if now.revision == ranked.revision { "content" } else { "changed" },
                        "text": now.text,
                    }));
                    continue;
                }
                Ok(None) => continue,
                Ok(Some(_)) => {
                    say(ANOTHER);
                    Coverage::Unavailable
                }
                Err(ended) => ended,
            };
            // The list was cut with her records in it, so the memories that they displaced would tell of them. The next
            // Find carries none, and an answer that names one all the same ends the run above, so the service rests.
            return self.answered(client, handle, Err(ended), fetched_at_ms);
        }
        // A gap word that the client does not know cannot be written. It reads as `partial`, which then stands alone.
        let report = |report: &SourceReport| {
            let partial = |_| json!({"source": report.source, "outcome": "partial"});
            serde_json::to_value(report).unwrap_or_else(partial)
        };
        let source = HOST_RECORDS_SOURCE.to_owned();
        let of_service = match closed.unwrap_or_else(|| reports[1].coverage) {
            Coverage::Complete { .. } => {
                // Said behind every second reading alone: a count of her records is no word for an access that ended.
                if unsent > 0 {
                    say(&format!(
                        "the host did not send {unsent} of the service's records"
                    ));
                }
                let outcome = if all { "complete" } else { "partial" };
                json!({"source": source, "outcome": outcome, "fetched_at_ms": fetched_at_ms})
            }
            coverage => report(&SourceReport { source, coverage }),
        };
        Ok(json!({"results": shown, "sources": [report(&reports[0]), of_service]}).to_string())
    }
}

fn read(client: &mut Client, handle: &str, ranked: FindResult) -> Result<Option<Value>, Fault> {
    let mut read = ReadRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        source: ranked.source,
        key: ranked.key,
        revision: ranked.revision,
        deadline_ms: DEADLINE_MS.1,
    };
    for follow in 0..=MAX_CHANGED_FOLLOWS {
        let Reply::Answer(answer) = client.read(read.clone()) else {
            break;
        };
        match answer.body {
            ReadBody::Answered(ReadOutcome::Content {
                revision,
                content,
                provenance,
            }) => {
                let mut shown = json!({
                    "source": read.source, "key": read.key, "revision": revision,
                    "told": if follow == 0 { "content" } else { "changed" }, "text": content.summary,
                });
                if let Some(label) = provenance.label {
                    shown["label"] = json!(label);
                }
                return Ok(Some(shown));
            }
            ReadBody::Answered(ReadOutcome::Changed { key, revision }) => {
                (read.key, read.revision) = (key, revision);
            }
            ReadBody::Answered(ReadOutcome::Missing) => return Ok(None),
            _ => break,
        }
    }
    Err("the Read was not served; see the gateway's log")
}
