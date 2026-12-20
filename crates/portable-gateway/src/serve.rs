//! The gateway as a process: [`serve`] reads request lines from a reader, writes one answer line for each to a
//! writer and one diagnostic line for each answer to another; and [`SeedLine`], the one statement of the seeding
//! mode, which a process takes from its arguments and never from its input.

use std::io::{self, BufRead, Write};
use std::path::Path;

use portable_contract::{
    BindBody, BindRequest, CONTRACT_VERSION, FindBody, MAX_LINE_BYTES, Malformed, ReadBody,
    Refusal, Request, decode_request,
};
use serde::{Deserialize, Serialize};

use crate::{
    Daemon, Gateway, GatewayConfig, MEMORY_SOURCE, Received, SeedError, SeedMemory, SeedStatement,
    Written, seed,
};

/// How [`serve`] ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Served {
    /// The input ended, and each of its lines was answered.
    Ended,
    /// The daemon was lost during the request last answered, and no line after it was read.
    Lost,
}

/// Serves `gateway` on `input` and `output` until the input ends or the daemon is lost.
///
/// Each line of `input` holds one request; a last line with no line feed is served when the input ends. The
/// gateway works one request at a time: it reads a line, takes that moment as the request's receive instant, works
/// the request and writes its answer as one line of `output` before it reads the next line. A line that holds
/// [`MAX_LINE_BYTES`] bytes or more before its line feed is discarded up to it, keeping no more than the bound in
/// memory, and refused with `malformed_request` and no request id; a line that [`decode_request`] refuses is
/// refused with the request id it yielded. Bind, Find and Read are the gateway's own; `output` receives nothing but
/// answers. Once a Find or a Read finds the daemon lost ([`Gateway::lost`]), its answer is written and `serve`
/// returns [`Served::Lost`], so its caller exits.
///
/// `log` receives one JSON object on a line for each answer: the event `answered`, the request id as a JSON string
/// where the line yielded one, the outcome word and the microseconds from the receive instant to the answer's
/// write; and one line for the end, the event `input_ended` or `daemon_lost`. No line holds a handle, a query,
/// memory text, a key or a workspace id that the gateway copies from a request or an answer. A failed write to
/// `log` is ignored; a failed read of `input` or write of `output` ends `serve` with its error.
///
/// The reads are blocking calls, so a caller runs `serve` on a thread of its own, as `block_on` does, and not on
/// a runtime's worker. Receive instants are the system clock's, so `gateway` measures its deadlines on it.
pub async fn serve<D: Daemon>(
    gateway: &mut Gateway<D>,
    mut input: impl BufRead,
    mut output: impl Write,
    mut log: impl Write,
) -> io::Result<Served> {
    let mut line = Vec::new();
    while let Some(within) = next_line(&mut input, &mut line)? {
        let received = Received::now();
        let mut answered = if within {
            answer(gateway, &line, received).await?
        } else {
            refused(None)?
        };
        answered.line.push(b'\n');
        output.write_all(&answered.line)?;
        output.flush()?;
        let duration_us = u64::try_from(received.at.elapsed().as_micros()).unwrap_or(u64::MAX);
        note(
            &mut log,
            &Note {
                event: "answered",
                request_id: answered.request_id.as_deref(),
                outcome: Some(&answered.outcome),
                duration_us: Some(duration_us),
            },
        );
        if gateway.lost() {
            note(&mut log, &Note::event("daemon_lost"));
            return Ok(Served::Lost);
        }
    }
    note(&mut log, &Note::event("input_ended"));
    Ok(Served::Ended)
}

/// Reads the next line of `input` into `line`, without its line feed: `Some(true)` for a line within the bound,
/// `Some(false)` for one over it, whose bytes are discarded, and `None` at the end of the input.
fn next_line(input: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<Option<bool>> {
    line.clear();
    let (mut read, mut over) = (false, false);
    loop {
        let available = match input.fill_buf() {
            Ok(available) => available,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if available.is_empty() {
            return Ok(read.then_some(!over));
        }
        read = true;
        let end = available.iter().position(|&byte| byte == b'\n');
        let chunk = &available[..end.unwrap_or(available.len())];
        if !over && line.len() + chunk.len() < MAX_LINE_BYTES {
            line.extend_from_slice(chunk);
        } else {
            over = true;
            line.clear();
        }
        let used = chunk.len() + usize::from(end.is_some());
        input.consume(used);
        if end.is_some() {
            return Ok(Some(!over));
        }
    }
}

/// One answer as it goes out: its line, without the line feed, and what its diagnostic names.
struct Answered {
    line: Vec<u8>,
    request_id: Option<String>,
    outcome: String,
}

impl Answered {
    fn of(
        answer: &impl Serialize,
        request_id: Option<String>,
        outcome: String,
    ) -> io::Result<Self> {
        Ok(Self {
            line: serde_json::to_vec(answer)?,
            request_id,
            outcome,
        })
    }
}

/// The refusal of a line the contract does not define.
#[derive(Serialize)]
struct MalformedAnswer {
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<String>,
    refusal: Refusal,
}

fn refused(request_id: Option<String>) -> io::Result<Answered> {
    let answer = MalformedAnswer {
        request_id: request_id.clone(),
        refusal: Refusal::MalformedRequest,
    };
    Answered::of(&answer, request_id, word(&Refusal::MalformedRequest))
}

/// The answer to one line within the bound.
async fn answer<D: Daemon>(
    gateway: &mut Gateway<D>,
    line: &[u8],
    received: Received,
) -> io::Result<Answered> {
    match decode_request(line) {
        Err(Malformed { request_id }) => refused(request_id),
        Ok(Request::Bind(request)) => {
            let answer = gateway.bind(&request).await;
            let outcome = match &answer.body {
                BindBody::Bound { .. } => "bound".to_owned(),
                BindBody::Refused { refusal, .. } => word(refusal),
            };
            Answered::of(&answer, answer.request_id.clone(), outcome)
        }
        Ok(Request::Find(request)) => {
            let answer = gateway.find(&request, received).await;
            let outcome = match &answer.body {
                FindBody::Refused { refusal } => word(refusal),
                FindBody::Found { sources, .. } => sources
                    .iter()
                    .find(|report| report.source == MEMORY_SOURCE)
                    .map_or_else(|| "denied".to_owned(), |report| word(&report.coverage)),
            };
            Answered::of(&answer, answer.request_id.clone(), outcome)
        }
        Ok(Request::Read(request)) => {
            let answer = gateway.read(&request, received.at).await;
            let outcome = match &answer.body {
                ReadBody::Refused { refusal } => word(refusal),
                ReadBody::Answered(outcome) => word(outcome),
            };
            Answered::of(&answer, answer.request_id.clone(), outcome)
        }
    }
}

/// The word a refusal, a coverage or a Read's outcome carries on the line.
fn word(value: &impl Serialize) -> String {
    match serde_json::to_value(value) {
        Ok(serde_json::Value::String(word)) => word,
        Ok(value) => value["outcome"].as_str().unwrap_or("unknown").to_owned(),
        Err(_) => "unknown".to_owned(),
    }
}

/// One diagnostic line.
#[derive(Serialize)]
struct Note<'a> {
    event: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    outcome: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    duration_us: Option<u64>,
}

impl<'a> Note<'a> {
    fn event(event: &'a str) -> Self {
        Self {
            event,
            request_id: None,
            outcome: None,
            duration_us: None,
        }
    }
}

fn note(log: &mut impl Write, note: &Note<'_>) {
    if let Ok(mut line) = serde_json::to_vec(note) {
        line.push(b'\n');
        let _ = log.write_all(&line).and_then(|()| log.flush());
    }
}

/// The file whose presence in the data root's managed directory lets the seeding mode act.
pub const SEEDING_MARKER: &str = "portable-seeding.marker";

/// The principal, the host session and the writer of every statement of the seeding mode. Every principal of a
/// workspace reads the workspace's whole memory, so a Bind of any principal reads what the mode writes.
const SEEDER: (&str, &str) = ("portable-seeder", "portable-seed");

/// Whether the seeding mode may act: a regular file named [`SEEDING_MARKER`] stands in `managed_dir`, the managed
/// directory under the data root. A link of that name does not count.
pub fn seeding_allowed(managed_dir: &Path) -> bool {
    std::fs::symlink_metadata(managed_dir.join(SEEDING_MARKER))
        .is_ok_and(|metadata| metadata.is_file())
}

/// The one statement of the seeding mode: a workspace as a Bind names it, and one write, given as a JSON object
/// such as
///
/// ```json
/// {"workspace":"ws-1","write":{"put":{"name":"first","memory":{"category":"FACT","summary":"text",
///  "rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}
/// ```
///
/// with `directory` and `existing_project` beside `workspace` as Bind takes them, and `correct` with a
/// `predecessor` and a `memory`, or `retire` with a `memory`, in place of `put`; a predecessor and a retired memory
/// are an object id and a revision, as [`Written`] encodes. It holds memory text, so it has no `Debug`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeedLine {
    workspace: String,
    #[serde(default)]
    directory: Option<String>,
    #[serde(default)]
    existing_project: bool,
    write: SeedWrite,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
enum SeedWrite {
    Put {
        name: String,
        memory: SeedText,
    },
    Correct {
        predecessor: Written,
        memory: SeedText,
    },
    Retire {
        memory: Written,
    },
}

/// A memory's text and the names its writer gives it, as [`SeedMemory`] holds them.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SeedText {
    category: String,
    summary: String,
    rationale: String,
    source_kind: String,
    lineage: String,
}

impl SeedText {
    fn memory(&self) -> SeedMemory<'_> {
        SeedMemory {
            category: &self.category,
            summary: &self.summary,
            rationale: &self.rationale,
            source_kind: &self.source_kind,
            lineage: &self.lineage,
        }
    }
}

impl SeedLine {
    /// The statement `text` encodes, or `None` where it encodes none. The refusal names no part of `text`.
    pub fn parse(text: &str) -> Option<Self> {
        serde_json::from_str(text).ok()
    }

    /// Writes the statement through [`seed`] for its workspace, as the principal and host session the mode
    /// binds as.
    pub async fn seed(&self, config: &GatewayConfig) -> Result<Written, SeedError> {
        let bind = BindRequest {
            request_id: SEEDER.1.to_owned(),
            versions: vec![CONTRACT_VERSION],
            workspace: self.workspace.clone(),
            principal: SEEDER.0.to_owned(),
            host_session: SEEDER.1.to_owned(),
            sources: vec![MEMORY_SOURCE.to_owned()],
            operations: Vec::new(),
            directory: self.directory.clone(),
            existing_project: self.existing_project,
        };
        let statement = match &self.write {
            SeedWrite::Put { name, memory: text } => SeedStatement::Put {
                name,
                memory: text.memory(),
                writer: SEEDER.0,
            },
            SeedWrite::Correct {
                predecessor,
                memory: text,
            } => SeedStatement::Correct {
                predecessor,
                memory: text.memory(),
                writer: SEEDER.0,
            },
            SeedWrite::Retire { memory } => SeedStatement::Retire {
                memory,
                writer: SEEDER.0,
            },
        };
        seed(config, &bind, &statement).await
    }
}

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::io::BufReader;
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use portable_contract::MAX_LINE_BYTES;
    use serde_json::{Value, json};

    use super::{Served, next_line, serve};
    use crate::{Gateway, GatewayConfig};

    /// The lines `next_line` reads from `input` through a buffer of 4,096 bytes, each as its length and whether it
    /// stood within the bound.
    fn lines(input: &[u8]) -> Vec<(usize, bool)> {
        let mut reader = BufReader::with_capacity(4096, input);
        let mut line = Vec::new();
        let mut read = Vec::new();
        while let Some(within) = next_line(&mut reader, &mut line).unwrap() {
            assert!(
                line.len() < MAX_LINE_BYTES,
                "a line keeps no more than the bound"
            );
            read.push((line.len(), within));
        }
        read
    }

    /// The contract's bound counts the line feed: 16,777,215 bytes and a line feed fit, one byte more does not, and
    /// the line after either is read whole. A last line with no line feed is read at the end of the input.
    #[test]
    fn a_line_is_within_the_bound_up_to_16_mib_with_its_line_feed() {
        let mut input = vec![b'a'; 16_777_215];
        input.extend_from_slice(b"\nnext\n");
        input.extend(vec![b'b'; 16_777_216]);
        input.extend_from_slice(b"\nlast");
        assert_eq!(
            lines(&input),
            [(16_777_215, true), (4, true), (0, false), (4, true)]
        );
        assert_eq!(lines(b""), []);
        assert_eq!(lines(b"\n\n"), [(0, true), (0, true)]);
    }

    /// Polls a future that reaches no daemon to its end; none of the requests below awaits anything.
    fn ready<T>(future: impl Future<Output = T>) -> T {
        match pin!(future).poll(&mut Context::from_waker(Waker::noop())) {
            Poll::Ready(value) => value,
            Poll::Pending => panic!("the request reached for the daemon"),
        }
    }

    /// PC3, PC4 without a process: each line gets one answer line, in order, with its request id where the line
    /// yielded one; a line over the bound, a line that does not parse and a body with a member the contract does not
    /// define are refused with `malformed_request`, and the next line is served; a Find and a Read before Bind are
    /// `denied`. The log names each answer's id and word, and no handle, query, key or workspace id.
    #[test]
    fn each_line_gets_one_answer_and_the_log_names_no_request_text() {
        let find = json!({"find": {"request_id": "f-1", "handle": "h-secret", "query": "q-secret",
            "sources": ["memory", "other"], "limit": 4, "deadline_ms": 100}});
        let read = json!({"read": {"request_id": "r-1", "handle": "h-secret", "source": "memory",
            "key": "k-secret", "revision": 1, "deadline_ms": 100}});
        let mut named = find.clone();
        named["find"]["project"] = json!("/w-secret");
        let mut over = br#"{"read":{"request_id":"r-over","key":""#.to_vec();
        over.resize(MAX_LINE_BYTES, b'k');
        let mut input = Vec::new();
        for line in [
            &over,
            b"{\"bind\":".as_slice(),
            named.to_string().as_bytes(),
        ] {
            input.extend_from_slice(line);
            input.push(b'\n');
        }
        input.extend_from_slice(format!("{find}\n{read}").as_bytes());

        let mut gateway = Gateway::new(GatewayConfig::new("/nonexistent/connection.json"));
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let served = ready(serve(&mut gateway, input.as_slice(), &mut output, &mut log));
        assert_eq!(served.unwrap(), Served::Ended);

        let answers: Vec<Value> = output
            .split(|&byte| byte == b'\n')
            .filter(|line| !line.is_empty())
            .map(|line| serde_json::from_slice(line).unwrap())
            .collect();
        assert_eq!(
            answers,
            [
                json!({"refusal": "malformed_request"}),
                json!({"refusal": "malformed_request"}),
                json!({"request_id": "f-1", "refusal": "malformed_request"}),
                json!({"request_id": "f-1", "results": [], "sources": [
                    {"source": "memory", "outcome": "denied"},
                    {"source": "other", "outcome": "denied"},
                ]}),
                json!({"request_id": "r-1", "outcome": "denied"}),
            ]
        );
        assert!(output.ends_with(b"\n"));

        let log = String::from_utf8(log).unwrap();
        let notes: Vec<Value> = log
            .lines()
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        let words: Vec<(&str, Option<&str>, Option<&str>)> = notes
            .iter()
            .map(|note| {
                (
                    note["event"].as_str().unwrap(),
                    note["request_id"].as_str(),
                    note["outcome"].as_str(),
                )
            })
            .collect();
        assert_eq!(
            words,
            [
                ("answered", None, Some("malformed_request")),
                ("answered", None, Some("malformed_request")),
                ("answered", Some("f-1"), Some("malformed_request")),
                ("answered", Some("f-1"), Some("denied")),
                ("answered", Some("r-1"), Some("denied")),
                ("input_ended", None, None),
            ]
        );
        assert!(notes[..5].iter().all(|note| note["duration_us"].is_u64()));
        for secret in ["h-secret", "q-secret", "k-secret", "w-secret", "r-over"] {
            assert!(!log.contains(secret), "the log holds {secret}");
        }
    }
}
