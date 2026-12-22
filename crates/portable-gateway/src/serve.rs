//! The gateway as a process: [`serve`] reads request lines from a reader, writes one answer line for each to a
//! writer and one diagnostic line for each answer to another.

use std::io::{self, BufRead, Read, Write};

use portable_contract::{
    BindBody, FindBody, MAX_LINE_BYTES, Malformed, ReadBody, ReadOutcome, Refusal, Request,
    decode_request,
};
use serde::Serialize;

use crate::{Daemon, Gateway, MEMORY_SOURCE, Received, word};

/// How [`serve`] ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use = "a gateway that ended `Lost` serves no later request, so its caller ends"]
pub enum Served {
    /// The input ended, and each of its lines was answered.
    Ended,
    /// `serve` stopped at entry because the gateway was already lost, or after it answered the request that
    /// detected the loss.
    Lost,
}

/// Serves `gateway` on `input` and `output` until the input ends or the daemon is lost.
///
/// Each line of `input` holds one request; a last line with no line feed is served when the input ends. The
/// gateway works one request at a time: it reads a line, takes that moment as the request's receive instant, works
/// the request and writes its answer as one line of `output` before it reads the next line. A line that holds
/// [`MAX_LINE_BYTES`] bytes or more before its line feed is discarded up to it, keeping no more than the bound in
/// memory, and refused with `malformed_request` and no request id; a line that [`decode_request`] refuses is
/// refused with the request id it yielded. `serve` writes answers alone to `output` and its JSON events to `log`.
/// Once a Find or a Read finds its connection to the daemon closed, `serve` returns [`Served::Lost`] after
/// flushing that request's answer.
///
/// For each answer, `serve` logs one JSON line with `event` set to `answered`, `request_id` as a JSON string where
/// the line yielded one, `outcome`, and `duration_us`, which measures microseconds from receipt through completion
/// of `output.flush()`. The outcome is `bound` or the refusal word for a Bind; the refusal word, or the coverage
/// word of the report for the source `memory`, for a Find, `denied` where the Find names no `memory`; and the
/// refusal word, `content` or the outcome word for a Read. Where `serve` returns `Ok`, it logs a final `input_ended`
/// or `daemon_lost` event. Each `answered` line contains only `event`, `outcome`, `duration_us`, and `request_id`
/// when available. A failed write or flush of `log` is ignored; a failed read of `input`, or a failed write or flush
/// of `output`, ends `serve` with its error, with no `answered` line for that answer and no final event.
///
/// Run `serve` on a dedicated thread because its input reads block. On a single-threaded runtime, a blocking read
/// prevents the client's connection tasks from processing daemon frames until the read returns. `serve` uses the
/// gateway's clock to timestamp receipt and measure elapsed time.
pub async fn serve<D: Daemon>(
    gateway: &mut Gateway<D>,
    mut input: impl BufRead,
    mut output: impl Write,
    mut log: impl Write,
) -> io::Result<Served> {
    let mut line = Vec::new();
    while !gateway.lost() {
        let Some(read) = next_line(&mut input, &mut line)? else {
            note(&mut log, &Note::event("input_ended"));
            return Ok(Served::Ended);
        };
        let received = Received {
            at: (gateway.clock)(),
            ..Received::now()
        };
        let mut answered = match read {
            Line::Within => answer(gateway, &line, received).await?,
            Line::Over => refused(None)?,
        };
        answered.line.push(b'\n');
        output.write_all(&answered.line)?;
        output.flush()?;
        let took = (gateway.clock)().saturating_duration_since(received.at);
        note(
            &mut log,
            &Note {
                event: "answered",
                request_id: answered.request_id.as_deref(),
                outcome: Some(&answered.outcome),
                duration_us: Some(u64::try_from(took.as_micros()).unwrap_or(u64::MAX)),
            },
        );
    }
    note(&mut log, &Note::event("daemon_lost"));
    Ok(Served::Lost)
}

/// What [`next_line`] read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Line {
    /// A line within the bound, its bytes in the buffer.
    Within,
    /// A line over the bound, whose bytes were discarded.
    Over,
}

/// `Some(Line::Within)` leaves the line in `line` with its line feed removed, and `None` marks the end of the input
/// before a new line's first byte.
fn next_line(input: &mut impl BufRead, line: &mut Vec<u8>) -> io::Result<Option<Line>> {
    line.clear();
    line.reserve_exact(MAX_LINE_BYTES);
    let bound = u64::try_from(MAX_LINE_BYTES).unwrap_or(u64::MAX);
    let read = Read::take(&mut *input, bound).read_until(b'\n', line)?;
    if read == 0 {
        return Ok(None);
    }
    if line.last() == Some(&b'\n') {
        line.pop();
        return Ok(Some(Line::Within));
    }
    if read < MAX_LINE_BYTES {
        return Ok(Some(Line::Within));
    }
    line.clear();
    input.skip_until(b'\n')?;
    Ok(Some(Line::Over))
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
    use std::io::{self, BufReader, BufWriter, Read, Write};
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
    /// the line after either is read whole. A last line with no line feed is read at the end of the input, and it is
    /// held to the same bound: 16,777,215 bytes fit, 16,777,216 do not.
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
        let unterminated = vec![b'c'; 16_777_216];
        assert_eq!(lines(&unterminated[1..]).0, [(16_777_215, true)]);
        assert_eq!(lines(unterminated.as_slice()).0, [(0, false)]);
    }

    /// A line three times the bound is discarded while the buffer the reader is given holds no more than the bound's
    /// 16,777,216 bytes; a reader that read the whole line into it before it refused the line would hold 2^26.
    #[test]
    fn a_line_over_the_bound_is_discarded_in_bounded_memory() {
        let mut start = b"a\n".to_vec();
        start.resize(4096, b'x');
        let over = std::io::repeat(b'x').take(3 * 16_777_216);
        let (read, held) = lines(start.as_slice().chain(over).chain(b"\nnext\n".as_slice()));
        assert_eq!(read, [(1, true), (0, false), (4, true)]);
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
    /// yielded one; a line over the bound, an empty line, a line that does not parse and a body with a member the
    /// contract does not define are refused with `malformed_request`, and the next line is served; a Find and a Read
    /// before Bind are `denied`. The log names each answer's id, written as a JSON string, so an id that holds a
    /// quote and a line feed stays one member of one line, and its word, and no handle, query, key or workspace id.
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
            b"".as_slice(),
            b"{\"bind\":".as_slice(),
            named.to_string().as_bytes(),
        ] {
            input.extend_from_slice(line);
            input.push(b'\n');
        }
        input.extend_from_slice(format!("{find}\n{read}").as_bytes());

        let mut gateway = unbound();
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let served = ready(serve(&mut gateway, input.as_slice(), &mut output, &mut log));
        assert_eq!(served.unwrap(), Served::Ended);

        assert_eq!(
            values(&output),
            [
                json!({"refusal": "malformed_request"}),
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

        let log_values = values(&log);
        assert!(
            log_values[..6]
                .iter()
                .all(|note| note["duration_us"].is_u64())
        );
        // ID4: an `answered` line holds the four members the documentation names, and no other.
        assert_eq!(
            notes(&log),
            [
                answered(None, "malformed_request"),
                answered(None, "malformed_request"),
                answered(None, "malformed_request"),
                answered(Some("f-1"), "malformed_request"),
                answered(Some("f-1"), "denied"),
                answered(Some(escaped), "denied"),
                json!({"event": "input_ended"}),
            ]
        );
        let log = String::from_utf8(log).unwrap();
        for secret in ["h-secret", "q-secret", "k-secret", "w-secret", "r-over"] {
            assert!(!log.contains(secret), "the log holds {secret}");
        }
    }

    /// The JSON values of the lines of `bytes`, each ended by a line feed, so an empty line fails to parse.
    fn values(bytes: &[u8]) -> Vec<Value> {
        let lines = (bytes.strip_suffix(b"\n")).expect("the last line has a line feed");
        lines
            .split(|&byte| byte == b'\n')
            .map(|line| serde_json::from_slice(line).unwrap())
            .collect()
    }

    /// The lines of `log` with their durations taken out.
    fn notes(log: &[u8]) -> Vec<Value> {
        let mut notes = values(log);
        for note in &mut notes {
            note.as_object_mut().unwrap().remove("duration_us");
        }
        notes
    }

    /// A Read before any Bind, which the gateway answers `denied` from its own state.
    fn unbound_read(request_id: &str) -> String {
        let read = json!({"read": {"request_id": request_id, "handle": "h", "source": "memory", "key": "k",
            "revision": 1, "deadline_ms": 100}});
        format!("{read}\n")
    }

    fn denied(request_id: &str) -> Value {
        json!({"request_id": request_id, "outcome": "denied"})
    }

    fn answered(request_id: Option<&str>, outcome: &str) -> Value {
        let mut note = json!({"event": "answered", "outcome": outcome});
        if let Some(request_id) = request_id {
            note["request_id"] = json!(request_id);
        }
        note
    }

    fn unbound() -> Gateway {
        Gateway::new(GatewayConfig::new("/nonexistent/connection.json"))
    }

    /// A log, an output, or an input, whose every write and read fails. Its flush succeeds, so a buffered writer
    /// over it fails only where it hands on bytes it took.
    struct Failing;

    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("the writer is gone"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Read for Failing {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::Error::other("the input is gone"))
        }
    }

    /// A log whose every write fails costs no answer: each line is answered and `serve` returns at the end of its
    /// input. A `serve` that ended on the failed write of a log line would answer the first line alone.
    #[test]
    fn a_log_whose_every_write_fails_leaves_every_answer() {
        let input = unbound_read("r-1") + &unbound_read("r-2");
        let (mut gateway, mut output) = (unbound(), Vec::new());
        let served = ready(serve(&mut gateway, input.as_bytes(), &mut output, Failing));
        assert_eq!(served.unwrap(), Served::Ended);
        assert_eq!(values(&output), [denied("r-1"), denied("r-2")]);
    }

    /// An output whose write fails ends `serve` with that error and logs nothing: an `answered` line stands behind
    /// the write of its answer, and no `input_ended` follows. A `serve` that logged an answer ahead of its write
    /// would log one that no reader received. So does an output whose flush fails behind a write it buffered: a
    /// `serve` that logged the answer between the two would log one that never left the buffer, and one that
    /// flushed ahead of the write would log an answer it left there.
    #[test]
    fn an_output_that_fails_ends_serve_with_its_error_and_no_answer_logged() {
        let input = unbound_read("r-1") + &unbound_read("r-2");
        // The buffer holds an answer whole, so the buffered output's first failure is its flush of one.
        let outputs: [(&str, Box<dyn Write>); 2] = [
            ("write", Box::new(Failing)),
            ("flush", Box::new(BufWriter::with_capacity(4096, Failing))),
        ];
        for (failed, output) in outputs {
            let (mut gateway, mut log) = (unbound(), Vec::new());
            let served = ready(serve(&mut gateway, input.as_bytes(), output, &mut log));
            let error = served.expect_err("the output's failure ended serve");
            assert_eq!(error.to_string(), "the writer is gone", "{failed}");
            assert_eq!(String::from_utf8(log).unwrap(), "", "{failed}");
        }
    }

    /// An input that fails behind an answered line ends `serve` with that error, the answer written and logged and
    /// no `input_ended` logged. A `serve` that took the failure for the input's end would return `Ended`.
    #[test]
    fn an_input_that_fails_behind_an_answered_line_ends_serve_with_its_error() {
        let line = unbound_read("r-1");
        let input = BufReader::new(line.as_bytes().chain(Failing));
        let (mut gateway, mut output, mut log) = (unbound(), Vec::new(), Vec::new());
        let served = ready(serve(&mut gateway, input, &mut output, &mut log));
        let error = served.expect_err("the input's failure ended serve");
        assert_eq!(error.to_string(), "the input is gone");
        assert_eq!(values(&output), [denied("r-1")]);
        assert_eq!(notes(&log), [answered(Some("r-1"), "denied")]);
    }

    /// The log names each answer by its own word: a refused Bind by its refusal, not `bound`; a refused Find by its
    /// refusal, not `denied`; and a Find of another source alone, whose answer holds no report of `memory`, `denied`.
    #[test]
    fn a_refused_bind_a_refused_find_and_a_find_of_another_source_are_logged_by_their_words() {
        let bind = json!({"bind": {"request_id": "b-1", "versions": [99], "workspace": "ws",
            "principal": "p-1", "host_session": "s-1", "sources": ["memory"], "operations": ["find"]}});
        let find = |request_id: &str, sources: Value| {
            json!({"find": {"request_id": request_id, "handle": "h", "query": "q", "sources": sources,
                "limit": 4, "deadline_ms": 100}})
        };
        let mut refused = find("f-1", json!(["memory"]));
        refused["find"]["candidates"] = json!([]);
        let other = find("f-2", json!(["other"]));
        let input = format!("{bind}\n{refused}\n{other}\n");
        let (mut gateway, mut output, mut log) = (unbound(), Vec::new(), Vec::new());
        let served = ready(serve(&mut gateway, input.as_bytes(), &mut output, &mut log));
        assert_eq!(served.unwrap(), Served::Ended);
        assert_eq!(
            values(&output),
            [
                json!({"request_id": "b-1", "refusal": "unsupported_version", "versions": [1]}),
                json!({"request_id": "f-1", "refusal": "malformed_request"}),
                json!({"request_id": "f-2", "results": [], "sources": [{"source": "other", "outcome": "denied"}]}),
            ]
        );
        assert_eq!(
            notes(&log),
            [
                answered(Some("b-1"), "unsupported_version"),
                answered(Some("f-1"), "malformed_request"),
                answered(Some("f-2"), "denied"),
                json!({"event": "input_ended"}),
            ]
        );
    }

    /// PC3: a line that is not UTF-8 is refused with `malformed_request` and no request id, also where the rest of it
    /// is a Read that names its id, and the line behind it is served. A `serve` that read its lines as strings would
    /// end at that line with an error.
    #[test]
    fn a_line_that_is_not_utf8_is_refused_with_no_request_id_and_the_next_is_served() {
        let mut input =
            br#"{"read":{"request_id":"r-0","handle":"h","source":"memory","key":"k"#.to_vec();
        input.push(0xff);
        input.extend_from_slice(br#"","revision":1,"deadline_ms":100}}"#);
        input.push(b'\n');
        input.extend_from_slice(unbound_read("r-1").as_bytes());
        let (mut gateway, mut output, mut log) = (unbound(), Vec::new(), Vec::new());
        let served = ready(serve(&mut gateway, input.as_slice(), &mut output, &mut log));
        assert_eq!(served.unwrap(), Served::Ended);
        assert_eq!(
            values(&output),
            [json!({"refusal": "malformed_request"}), denied("r-1")]
        );
        assert_eq!(
            notes(&log),
            [
                answered(None, "malformed_request"),
                answered(Some("r-1"), "denied"),
                json!({"event": "input_ended"}),
            ]
        );
    }
}
