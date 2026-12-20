//! The gateway as a process: [`serve`] reads request lines from a reader, writes one answer line for each to a
//! writer and one diagnostic line for each answer to another.

use std::io::{self, BufRead, Write};

use portable_contract::{
    BindBody, FindBody, MAX_LINE_BYTES, Malformed, ReadBody, ReadOutcome, Refusal, Request,
    decode_request,
};
use serde::Serialize;

use crate::{Daemon, Gateway, MEMORY_SOURCE, Received};

/// How [`serve`] ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use = "a gateway that ended `Lost` serves no later request, so its caller ends"]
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
/// answers. Once a Find or a Read finds the daemon lost, its connection ended or its root refused, that request's
/// answer is written and `serve` returns [`Served::Lost`] with no further line read, so its caller exits.
///
/// `log` receives one JSON object on a line for each answer: the event `answered`, the request id as a JSON string
/// where the line yielded one, the outcome word and the microseconds from the receive instant to the answer's
/// write; and one line for the end, the event `input_ended` or `daemon_lost`. No line holds a handle, a query,
/// memory text, a key or a workspace id that the gateway copies from a request or an answer. A failed write to
/// `log` is ignored; a failed read of `input` or write of `output` ends `serve` with its error.
///
/// The reads are blocking calls, so a caller runs `serve` on a thread of its own, as `block_on` does, and not on
/// a runtime's worker; on a runtime with no worker of its own the internal client's connection tasks would wait
/// with the read, and the daemon's pings would go unanswered. Receive instants are the system clock's, so
/// `gateway` measures its deadlines on it.
pub async fn serve<D: Daemon>(
    gateway: &mut Gateway<D>,
    mut input: impl BufRead,
    mut output: impl Write,
    mut log: impl Write,
) -> io::Result<Served> {
    let mut line = Vec::new();
    while let Some(read) = next_line(&mut input, &mut line)? {
        let received = Received::now();
        let mut answered = match read {
            Line::Within => answer(gateway, &line, received).await?,
            Line::Over => refused(None)?,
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

/// What [`next_line`] read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Line {
    /// A line within the bound, its bytes in the buffer.
    Within,
    /// A line over the bound, whose bytes were discarded.
    Over,
}

/// Reads the next line of `input` into `line`, without its line feed, or `None` at the end of the input.
fn next_line(input: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<Option<Line>> {
    line.clear();
    let (mut read, mut over) = (false, false);
    let kind = |over: bool| if over { Line::Over } else { Line::Within };
    loop {
        let available = match input.fill_buf() {
            Ok(available) => available,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        };
        if available.is_empty() {
            return Ok(read.then_some(kind(over)));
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
            return Ok(Some(kind(over)));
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
                ReadBody::Answered(ReadOutcome::Content { .. }) => "content".to_owned(),
                ReadBody::Answered(outcome) => word(outcome),
            };
            Answered::of(&answer, answer.request_id.clone(), outcome)
        }
    }
}

/// The word a refusal, a coverage or a Read's outcome other than its content carries on the line.
pub(crate) fn word(value: &impl Serialize) -> String {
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

#[cfg(test)]
mod tests {
    use std::future::Future;
    use std::io::{BufReader, Read};
    use std::pin::pin;
    use std::task::{Context, Poll, Waker};

    use portable_contract::MAX_LINE_BYTES;
    use serde_json::{Value, json};

    use super::{Line, Served, next_line, serve};
    use crate::{Gateway, GatewayConfig};

    /// The lines `next_line` reads from `input` through a buffer of 4,096 bytes, each as its length and whether it
    /// stood within the bound, and the most memory the line's buffer held.
    fn lines(input: impl Read) -> (Vec<(usize, bool)>, usize) {
        let mut reader = BufReader::with_capacity(4096, input);
        let mut line = Vec::new();
        let mut read = Vec::new();
        let mut held = 0;
        while let Some(kind) = next_line(&mut reader, &mut line).unwrap() {
            held = held.max(line.capacity());
            read.push((line.len(), kind == Line::Within));
        }
        (read, held)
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
            lines(input.as_slice()).0,
            [(16_777_215, true), (4, true), (0, false), (4, true)]
        );
        assert_eq!(lines(b"".as_slice()).0, []);
        assert_eq!(lines(b"\n\n".as_slice()).0, [(0, true), (0, true)]);
    }

    /// A line three times the bound is discarded while the buffer the reader is given holds no more than the bound's
    /// 16,777,216 bytes; a reader that read the whole line into it before it refused the line would hold 2^26.
    #[test]
    fn a_line_over_the_bound_is_discarded_in_bounded_memory() {
        let over = std::io::repeat(b'x').take(3 * 16_777_216);
        let (read, held) = lines(over.chain(b"\nnext\n".as_slice()));
        assert_eq!(read, [(0, false), (4, true)]);
        assert!(held <= 16_777_216, "the buffer held {held} bytes");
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
    /// `denied`. The log names each answer's id, written as a JSON string, so an id that holds a quote and a line
    /// feed stays one member of one line, and its word, and no handle, query, key or workspace id.
    #[test]
    fn each_line_gets_one_answer_and_the_log_names_no_request_text() {
        let find = json!({"find": {"request_id": "f-1", "handle": "h-secret", "query": "q-secret",
            "sources": ["memory", "other"], "limit": 4, "deadline_ms": 100}});
        let escaped = "r-1\"\n{\"event\":\"input_ended\"}";
        let read = json!({"read": {"request_id": escaped, "handle": "h-secret", "source": "memory",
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
                json!({"request_id": escaped, "outcome": "denied"}),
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
                ("answered", Some(escaped), Some("denied")),
                ("input_ended", None, None),
            ]
        );
        assert!(notes[..5].iter().all(|note| note["duration_us"].is_u64()));
        for secret in ["h-secret", "q-secret", "k-secret", "w-secret", "r-over"] {
            assert!(!log.contains(secret), "the log holds {secret}");
        }
    }
}
