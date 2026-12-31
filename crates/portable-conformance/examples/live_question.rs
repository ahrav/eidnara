//! A host's one question for one person over the memory and over a service of the host's own that changes meanwhile: one
//! ranked list of both, of which each result is read again before anything is printed.
//!
//! `live_question <service address> <person> <workspace> <query> <gateway program> [<gateway argument>...]` asks once,
//! keeps nothing for a next run and writes no file. The service listens at `<ip>:<port>` and takes one request a
//! connection, one JSON line of `ask`, `person` and `key`, which is `null` but for `record`. It answers one JSON line,
//! `"denied"` where the person may not read, else `{"given":...}` with:
//!
//! - for `access`, `null`: she may read;
//! - for `records`, `{"records":[...],"all":...}`: the records that she may read, each a `key`, a `revision` and a
//!   `text`, and whether these are all that the service holds for her;
//! - for `record`, the record of that key as it is now, or `null` where there is none.
//!
//! The example asks `access` first and fetches nothing where she may not read. It then fetches `records`, binds the
//! workspace with the person as principal, and sends one Find over `memory` and `host_records`, the records as its
//! candidates. It reads each result again, a memory by a Read that follows `changed` within the client rules' bound and
//! a record by `record`, and prints one JSON line, `{"results":[...],"sources":[...]}`, in the Find's order.
//!
//! A result holds `source`, `key`, `revision` and `text` as the second reading gave them, a memory's text being its
//! summary, the `label` of a memory that has one, and `told`: `content`, or `changed` where that reading gave another
//! revision than the ranking. What is gone is left out.
//!
//! The report for `memory` is the gateway's as it came, and speaks of no record of the service. The gateway's `complete`
//! for `host_records` speaks of the candidates alone. In its place stands the host's word, `complete` where the service
//! gave all and else `partial`, with `fetched_at_ms`, the Unix time at which the records were asked for. A record that
//! repeats a key or is out of the contract's bounds for a candidate is not sent, and the word is then `partial` too.
//! Where the service denies her at any request, the word is `denied`, and where it gives no usable answer to one within
//! the Find's largest deadline, `unavailable`: no record is shown then, also none that was read again already, and the
//! service is asked nothing more.
//!
//! The status is 0 behind a printed line, 2 for a usage error, and 1 otherwise. An end with 1 says what failed in one
//! line on standard error, beside the gateway's log: `live_question: ` and one of these phrases, none of which holds a
//! text, a key, the query or a handle.
//!
//! - `the service's answer is over 8 MiB`, `the service gave more than 1024 records`, `the result was not written`;
//! - `the gateway did not start`, `the Bind got no usable answer`, `the Bind was refused; see the gateway's log`;
//! - `the Find was not served; see the gateway's log`, `the Read was not served; see the gateway's log`, the latter also
//!   where a memory changed at every Read.

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::io::{ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::process::{Command, ExitCode};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION_2, Candidate, Client, Coverage, DEADLINE_MS,
    FindBody, FindRequest, FindResult, HOST_RECORDS_SOURCE, KEY_BYTES, LIMIT,
    MAX_CANDIDATE_FIELDS_TOTAL_BYTES, MAX_CANDIDATES, MAX_CHANGED_FOLLOWS, MAX_REVISION, ReadBody,
    ReadOutcome, ReadRequest, Reply,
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

/// Why the run ends with 1: one of the phrases that the module documentation lists.
type Fault = &'static str;

const UNFOUND: Fault = "the Find was not served; see the gateway's log";
const UNWRITTEN: Fault = "the result was not written";

/// What the service gave, or the outcome word for the source where it gave nothing: `denied` or `unavailable`.
type Given<T> = Result<T, &'static str>;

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
}

#[derive(Deserialize)]
struct Record {
    key: String,
    revision: u64,
    text: String,
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    let Some(question) = Question::of(&args) else {
        let usage = "usage: live_question <service address> <person> <workspace> <query> \
                     <gateway program> [<gateway argument>...]";
        let _ = writeln!(std::io::stderr(), "{usage}");
        return ExitCode::from(2);
    };
    match question.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(fault) => {
            let _ = std::io::stderr().write_all(format!("live_question: {fault}\n").as_bytes());
            ExitCode::FAILURE
        }
    }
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
    fn of(args: &'a [OsString]) -> Option<Self> {
        let [service, person, workspace, query, program, rest @ ..] = args else {
            return None;
        };
        Some(Self {
            service: service.to_str()?.parse().ok()?,
            person: person.to_str()?,
            workspace: workspace.to_str()?,
            query: query.to_str()?,
            program,
            gateway_args: rest,
        })
    }

    fn run(&self) -> Result<(), Fault> {
        let access = self.ask::<()>("access", None)?;
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        let fetched_at_ms = since.map_or(0, |since| since.as_millis() as u64);
        let mut given = match access {
            Ok(()) => self.ask::<Records>("records", None)?,
            Err(outcome) => Err(outcome),
        };
        if let Ok(Records { records, all }) = &mut given {
            let count = records.len();
            if count > MAX_CANDIDATES {
                return Err("the service gave more than 1024 records");
            }
            let mut keys = HashSet::new();
            records.retain(|record| {
                (KEY_BYTES.0..=KEY_BYTES.1).contains(&record.key.len())
                    && record.revision <= MAX_REVISION
                    && record.text.len() <= MAX_CANDIDATE_FIELDS_TOTAL_BYTES
                    && keys.insert(record.key.clone())
            });
            *all &= records.len() == count;
        }
        let (mut client, handle) = self.bound()?;
        let line = self.answered(&mut client, handle, given, fetched_at_ms);
        let _ = client.close(EXIT_WAIT);
        writeln!(std::io::stdout(), "{}", line?).map_err(|_| UNWRITTEN)
    }

    fn ask<T: DeserializeOwned>(&self, ask: &str, key: Option<&str>) -> Result<Given<T>, Fault> {
        let request = json!({"ask": ask, "person": self.person, "key": key});
        let line = self.exchange(&format!("{request}\n")).unwrap_or_default();
        if line.len() > MAX_ANSWER_BYTES {
            return Err("the service's answer is over 8 MiB");
        }
        Ok(match serde_json::from_slice(&line) {
            Ok(Answer::Given(given)) => Ok(given),
            Ok(Answer::Denied) => Err("denied"),
            Err(_) => Err("unavailable"),
        })
    }

    fn exchange(&self, request: &str) -> std::io::Result<Vec<u8>> {
        let until = Instant::now() + SERVICE_WAIT;
        let left = || until.saturating_duration_since(Instant::now());
        let mut stream = TcpStream::connect_timeout(&self.service, left())?;
        stream.set_write_timeout(Some(left()))?;
        stream.write_all(request.as_bytes())?;
        let (mut line, mut part) = (Vec::new(), [0; 8192]);
        while line.last() != Some(&b'\n') && line.len() <= MAX_ANSWER_BYTES {
            stream.set_read_timeout(Some(left()))?;
            match stream.read(&mut part)? {
                0 => return Err(ErrorKind::UnexpectedEof.into()),
                read => line.extend_from_slice(&part[..read]),
            }
        }
        Ok(line)
    }

    fn bound(&self) -> Result<(Client, String), Fault> {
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
        let fault = match client.bind(bind, portable_conformance::REFERENCE_BIND_WAIT) {
            BindReply::Answer(answer) => match answer.body {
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
        handle: String,
        given: Given<Records>,
        fetched_at_ms: u64,
    ) -> Result<String, Fault> {
        let mut outcome = given.as_ref().err().copied();
        let mut sources = vec!["memory".to_owned()];
        if outcome != Some("denied") {
            sources.push(HOST_RECORDS_SOURCE.to_owned());
        }
        let all = given.as_ref().is_ok_and(|given| given.all);
        let candidate = |record: Record| Candidate {
            source: HOST_RECORDS_SOURCE.to_owned(),
            key: record.key,
            revision: record.revision,
            fields: vec![record.text],
        };
        let candidates = given.map(|given| given.records.into_iter().map(candidate).collect());
        let find = FindRequest {
            request_id: String::new(),
            handle: handle.clone(),
            query: self.query.to_owned(),
            sources,
            limit: LIMIT.1,
            deadline_ms: DEADLINE_MS.1,
            candidates: candidates.ok(),
        };
        let Reply::Answer(answer) = client.find(find) else {
            return Err(UNFOUND);
        };
        let FindBody::Found { results, sources } = answer.body else {
            return Err(UNFOUND);
        };
        let mut shown = Vec::new();
        for ranked in results {
            if ranked.source != HOST_RECORDS_SOURCE {
                shown.extend(read(client, &handle, ranked)?);
            } else if outcome.is_none() {
                match self.ask::<Option<Record>>("record", Some(&ranked.key))? {
                    Ok(Some(now)) if now.key == ranked.key => shown.push(json!({
                        "source": ranked.source, "key": now.key, "revision": now.revision,
                        "told": told(now.revision != ranked.revision), "text": now.text,
                    })),
                    Ok(Some(_)) => outcome = Some("unavailable"),
                    Ok(None) => {}
                    Err(closed) => outcome = Some(closed),
                }
            }
        }
        if outcome.is_some() {
            shown.retain(|shown| shown["source"] != HOST_RECORDS_SOURCE);
        }
        let of_service = match (outcome, sources.get(1)) {
            (Some(outcome), _) => json!({"source": HOST_RECORDS_SOURCE, "outcome": outcome}),
            (None, Some(report)) if !matches!(report.coverage, Coverage::Complete { .. }) => {
                serde_json::to_value(report).map_err(|_| UNWRITTEN)?
            }
            (None, _) => {
                let outcome = if all { "complete" } else { "partial" };
                json!({"source": HOST_RECORDS_SOURCE, "outcome": outcome, "fetched_at_ms": fetched_at_ms})
            }
        };
        let of_memory = serde_json::to_value(&sources[0]).map_err(|_| UNWRITTEN)?;
        Ok(json!({"results": shown, "sources": [of_memory, of_service]}).to_string())
    }
}

fn told(changed: bool) -> &'static str {
    if changed { "changed" } else { "content" }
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
                    "told": told(follow > 0), "text": content.summary,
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
