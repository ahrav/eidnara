//! A host's one question for one person over the memory and over a service of the host's own that changes meanwhile:
//! one ranked list of both, of which each result is read again before anything is printed.
//!
//! `live_question <service address> <person> <workspace> <query> <gateway program> [<gateway argument>...]` asks once,
//! keeps nothing for a next run and writes no file. The host vouches for the person and for the service at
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
//! key or revision than the ranking. What is gone is left out, and so is a memory that has expired by then, which a Read
//! still answers. A list of 32 results can lack a match behind its cut, and so can one beside another report than
//! `complete`. What is gone of such a list can have held that match's place, and so can what is `changed`, whose new text
//! the Find did not rank: the example asks `access` and `records` anew and sends the Find again with what they give and
//! without what is gone, at most twice. Her access can still end ahead of that Find.
//! Where one is gone or changed behind the last Find too, each `complete` reads `partial` with the `gap`
//! `second_reading`, a word of this example and no gap of the contract, since the lost place can be a memory's or a
//! record's. Any other list held every match, so it stays `complete` without what is gone.
//!
//! Each report is else the gateway's as the client reads it, but for its `complete` for `host_records`, which speaks of the
//! candidates alone. In its place stands the host's word, `complete` where the service gave all, else `partial`, with
//! `fetched_at_ms`, the Unix time when the records were last asked for. The Find cuts its list at 32 ahead of the second
//! reading, so `complete` does not say that every matching record is in the line: this repository's gateway puts a
//! memory that holds as many terms ahead of a record, and a record behind the cut is not shown. A record that repeats a
//! key, that `record` gave as gone at that revision, or whose key, revision or text is out of the contract's
//! bounds, is not sent, and the word is then `partial` too. Where the service denies her at any request, the host's word
//! is `denied`, and where it gives no usable answer within 5,000 ms, `unavailable`, and it is asked nothing more. An
//! answer of more than 1,024 records or over 8 MiB is no usable one, and a line on standard error names the bound. Where
//! she is denied or the service fails behind a Find, the example sends one Find more, without the records, so that they
//! leave no gap in the list. It is beside the two above. The line holds what the last Find gave, which a memory written in
//! between can change.
//!
//! The status is 0 behind a printed line, 2 for a usage error, and 1 otherwise, also where a memory changes at every
//! Read. But for the usage, each line of the example's on standard error, beside the gateway's log, is `live_question: `
//! and a phrase that holds no text, key, query or handle. The log is the host's alone, since it tells of each Find. It
//! says nothing of a value that the client refuses itself.

use std::collections::HashSet;
use std::ffi::{OsStr, OsString};
use std::io::{ErrorKind, Read, Write, stdout};
use std::net::{SocketAddr, TcpStream};
use std::process::{Command, ExitCode};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use portable_contract::{
    BindBody, BindReply, BindRequest, CONTRACT_VERSION_2, Candidate, Capability, Client, Coverage,
    DEADLINE_MS, FindAnswer, FindBody, FindRequest, FindResult, HOST_RECORDS_SOURCE, KEY_BYTES,
    LIMIT, MAX_CANDIDATE_FIELDS_TOTAL_BYTES, MAX_CANDIDATES, MAX_CHANGED_FOLLOWS, MAX_REVISION,
    ReadBody, ReadOutcome, ReadRequest, Reply, SourceReport, expired,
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
/// How often the Find is sent again behind a list that was cut and of which a result was gone or changed.
const ASKS_AGAIN: u32 = 2;

/// What the service gave, or the outcome word for the source where it gave nothing: `denied` or `unavailable`.
type Given<T> = Result<T, Coverage>;
type Gone = HashSet<(String, u64)>;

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
    #[serde(skip)]
    fetched_at_ms: Option<u64>,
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
        let given = self.records(&HashSet::new());
        let (mut client, handle) = self.bound(given.is_ok())?;
        let line = self.answered(&mut client, &handle, given, ASKS_AGAIN, HashSet::new());
        let unwritten = |_| "the result was not written";
        let printed = line.and_then(|line| writeln!(stdout(), "{line}").map_err(unwritten));
        let _ = client.close(EXIT_WAIT);
        printed
    }

    /// What the service gives her now, less the records that are no candidates and the pairs that it said are `gone`. Her
    /// access is asked ahead of each fetch, since it can have ended behind the last one.
    fn records(&self, gone: &Gone) -> Given<Records> {
        self.ask::<()>("access", None)?;
        let fetched_at_ms = now_ms();
        let mut given: Records = self.ask("records", None)?;
        let count = given.records.len();
        if count > MAX_CANDIDATES {
            say(OVER_BOUND);
            return Err(Coverage::Unavailable);
        }
        let mut keys = HashSet::new();
        given.records.retain(|record| {
            (KEY_BYTES.0..=KEY_BYTES.1).contains(&record.key.len())
                && record.revision <= MAX_REVISION
                && record.text.len() <= MAX_CANDIDATE_FIELDS_TOTAL_BYTES
                && keys.insert(record.key.clone())
                && !gone.contains(&(record.key.clone(), record.revision))
        });
        given.all &= given.records.len() == count;
        given.fetched_at_ms = fetched_at_ms;
        Ok(given)
    }

    fn ask<T: DeserializeOwned>(&self, ask: &str, key: Option<&str>) -> Given<T> {
        let request = json!({"ask": ask, "person": self.person, "key": key});
        let line = self.exchange(&format!("{request}\n")).unwrap_or_default();
        if line.len() > MAX_ANSWER_BYTES {
            say(OVER_BOUND);
            return Err(Coverage::Unavailable);
        }
        match serde_json::from_slice(&line) {
            Ok(Answer::Given(given)) => Ok(given),
            Ok(Answer::Denied) => Err(Coverage::Denied),
            Err(_) => Err(Coverage::Unavailable),
        }
    }

    fn exchange(&self, request: &str) -> std::io::Result<Vec<u8>> {
        // No time left is a timeout of zero, which the socket refuses, and so an end of the exchange.
        let until = Instant::now() + SERVICE_WAIT;
        let left = || until.saturating_duration_since(Instant::now());
        let mut stream = TcpStream::connect_timeout(&self.service, left())?;
        stream.set_write_timeout(Some(left()))?;
        stream.write_all(request.as_bytes())?;
        let (mut line, mut part) = (Vec::new(), [0; 8192]);
        while !line.ends_with(b"\n") && line.len() <= MAX_ANSWER_BYTES {
            stream.set_read_timeout(Some(left()))?;
            let read = stream.read(&mut part)?;
            let mut lines = part[..read].split_inclusive(|byte| *byte == b'\n');
            line.extend_from_slice(lines.next().ok_or(ErrorKind::UnexpectedEof)?);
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
        again: u32,
        mut gone: Gone,
    ) -> Result<String, Fault> {
        let candidate = |record: Record| Candidate {
            source: HOST_RECORDS_SOURCE.to_owned(),
            key: record.key,
            revision: record.revision,
            fields: vec![record.text],
        };
        let closed = given.as_ref().err().copied();
        let of_all = |given: &Records| (given.all, given.fetched_at_ms);
        let (all, fetched_at_ms) = given.as_ref().map_or((false, None), of_all);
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
        let whole = |of: &SourceReport| matches!(of.coverage, Coverage::Complete { .. });
        let cut = results.len() == LIMIT.1 as usize || !reports.iter().all(whole);
        let (mut shown, mut holed) = (Vec::new(), false);
        for ranked in results {
            let now = if of_memory(&ranked) {
                read(client, handle, ranked)?
            } else {
                match self.ask::<Option<Record>>("record", Some(&ranked.key)) {
                    Ok(Some(now)) if now.key == ranked.key => Some(json!({
                        "source": ranked.source, "key": now.key, "revision": now.revision,
                        "told": if now.revision == ranked.revision { "content" } else { "changed" },
                        "text": now.text,
                    })),
                    Ok(None) => {
                        gone.insert((ranked.key, ranked.revision));
                        None
                    }
                    // The list was cut with her records in it, so the memories that they displaced would tell of them.
                    // The next Find carries none, and an answer that names one all the same ends the run above, so the
                    // service rests.
                    ended => {
                        let ended = Err(ended.err().unwrap_or(Coverage::Unavailable));
                        return self.answered(client, handle, ended, again, gone);
                    }
                }
            };
            // It can have held the place of a match behind the cut. Whether a new text still does is the ranking's to say.
            holed |= cut && now.as_ref().is_none_or(|now| now["told"] == "changed");
            shown.extend(now);
        }
        if holed && again > 0 {
            let given = closed.map_or_else(|| self.records(&gone), Err);
            return self.answered(client, handle, given, again - 1, gone);
        }
        // A gap word that the client does not know cannot be written. It reads as `partial`, which then stands alone.
        let report = |report: &SourceReport| {
            let partial = |_| json!({"source": report.source, "outcome": "partial"});
            serde_json::to_value(report).unwrap_or_else(partial)
        };
        let vouched = |mut report: Value| {
            if holed && report["outcome"] == "complete" {
                report["outcome"] = json!("partial");
                report["gap"] = json!("second_reading");
            }
            report
        };
        let source = HOST_RECORDS_SOURCE.to_owned();
        let of_service = match closed.unwrap_or_else(|| reports[1].coverage) {
            Coverage::Complete { .. } => {
                let outcome = if all { "complete" } else { "partial" };
                json!({"source": source, "outcome": outcome, "fetched_at_ms": fetched_at_ms})
            }
            coverage => report(&SourceReport { source, coverage }),
        };
        let sources = [report(&reports[0]), of_service].map(vouched);
        Ok(json!({"results": shown, "sources": sources}).to_string())
    }
}

fn now_ms() -> Option<u64> {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.ok().map(|since| since.as_millis() as u64)
}

fn read(client: &mut Client, handle: &str, ranked: FindResult) -> Result<Option<Value>, Fault> {
    let mut read = ReadRequest {
        request_id: String::new(),
        handle: handle.to_owned(),
        source: ranked.source,
        key: ranked.key,
        revision: ranked.revision,
        deadline_ms: DEADLINE_MS.1,
        from: None,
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
                // A Read answers a memory that has expired, which a new Find leaves out.
                if now_ms().is_some_and(|now| expired(&content.category, &content.summary, now)) {
                    return Ok(None);
                }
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
