//! The gateway as a process: [`serve`] reads request lines from a reader, writes one answer line for each to a
//! writer and one diagnostic line for each answer to another. [`serve_arrivals`] does the same over lines an
//! [`Ingress`] read ahead of their turn, each with the instant it arrived.

use std::fmt;
use std::io::{self, BufRead, Read, Write};
use std::sync::mpsc::{Receiver, sync_channel};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use portable_contract::{
    BindBody, CLIENT_GRACE_MS, FindBody, MAX_LINE_BYTES, Malformed, ReadBody, ReadOutcome, Refusal,
    Request, decode_request,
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
/// refusal word, `content` or the outcome word for a Read. A final `input_ended` or `daemon_lost` event ends the
/// log. Each `answered` line contains only `event`, `outcome`, `duration_us`, and `request_id` when available. A
/// failed write to `log` is ignored; a failed read of `input` or write of `output` ends `serve` with its error.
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
        let line = (read == Line::Within).then_some(line.as_slice());
        respond(gateway, line, received, received.at, &mut output, &mut log).await?;
    }
    note(&mut log, &Note::event("daemon_lost"));
    Ok(Served::Lost)
}

/// Answers one line, `None` for a line over the bound, as a request received at `received`, and logs the answer
/// with the time since `since`.
async fn respond<D: Daemon>(
    gateway: &mut Gateway<D>,
    line: Option<&[u8]>,
    received: Received,
    since: Instant,
    output: &mut impl Write,
    log: &mut impl Write,
) -> io::Result<()> {
    let mut answered = match line {
        Some(line) => answer(gateway, line, received).await?,
        None => refused(None)?,
    };
    answered.line.push(b'\n');
    output.write_all(&answered.line)?;
    output.flush()?;
    let took = (gateway.clock)().saturating_duration_since(since);
    note(
        log,
        &Note {
            event: "answered",
            request_id: answered.request_id.as_deref(),
            outcome: Some(&answered.outcome),
            duration_us: Some(u64::try_from(took.as_micros()).unwrap_or(u64::MAX)),
        },
    );
    Ok(())
}

/// A request line as it arrived: its bytes without the line feed, or `None` for a line over the bound, whose bytes
/// were discarded, and the instant its last byte was read, on the gateway's clock and as wall time.
pub struct Arrival {
    pub line: Option<Vec<u8>>,
    pub arrived: Received,
}

impl fmt::Debug for Arrival {
    /// Leaves out the line, which holds a request's handle and text.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Arrival").finish_non_exhaustive()
    }
}

/// Where the budget of a line starts that arrived at `arrived` and that the gateway takes up at `now`, as
/// [`serve_arrivals`] states it: at `now` where the line waited no longer than the client's grace, and else that
/// grace behind its arrival.
fn taken_up(arrived: Received, now: Instant) -> Received {
    let grace = Duration::from_millis(CLIENT_GRACE_MS.into());
    let waited = now.saturating_duration_since(arrived.at).min(grace);
    let waited_ms = u64::try_from(waited.as_millis()).unwrap_or(u64::MAX);
    Received {
        at: arrived.at + waited,
        unix_ms: arrived.unix_ms.saturating_add(waited_ms),
    }
}

/// [`serve`] over lines that were read ahead of their turn: each of `arrivals` holds a line and the instant it
/// arrived. A line's budget starts at the instant the gateway takes the line up, as [`serve`] starts it, unless
/// the line waited longer than the client's grace of [`CLIENT_GRACE_MS`]: then it starts that grace behind the
/// line's arrival, and the wall time that decides what has expired is that instant's.
///
/// A client counts a request's deadline and its grace from the instant it hands the line to be written, which is
/// no later than the line's arrival. So the budget of a line that waited longer than the grace ends where that
/// client has given the request up at the latest, and the work it leaves out would make an answer the client drops
/// as late. A line that waited longer than its deadline and the grace has no budget left when it is taken up: it
/// is checked as every line is, reads no record and answers `unavailable`.
///
/// The gateway takes no further arrival once it is lost, and an error among the arrivals ends the serving with
/// it. Each `answered` line of the log measures its `duration_us` from the line's arrival, so it holds the line's
/// wait behind earlier lines.
pub async fn serve_arrivals<D: Daemon>(
    gateway: &mut Gateway<D>,
    arrivals: impl IntoIterator<Item = io::Result<Arrival>>,
    mut output: impl Write,
    mut log: impl Write,
) -> io::Result<Served> {
    let mut arrivals = arrivals.into_iter();
    while !gateway.lost() {
        let Some(arrival) = arrivals.next().transpose()? else {
            note(&mut log, &Note::event("input_ended"));
            return Ok(Served::Ended);
        };
        let Arrival { line, arrived } = arrival;
        let received = taken_up(arrived, (gateway.clock)());
        respond(
            gateway,
            line.as_deref(),
            received,
            arrived.at,
            &mut output,
            &mut log,
        )
        .await?;
    }
    note(&mut log, &Note::event("daemon_lost"));
    Ok(Served::Lost)
}

/// The most lines an [`Ingress`] holds ahead of the gateway.
const INGRESS_LINES: usize = 1024;

/// The most bytes of lines an [`Ingress`] holds ahead of the gateway; a line longer than this is held alone.
const INGRESS_BYTES: usize = 1 << 20;

/// The lines of an input, read by a thread of their own as they arrive and stamped with [`Received::now`] when
/// their last byte is read, so that a line's wait behind the request the gateway works is known when the gateway
/// takes the line up. The stamp is of the process's clock, which is the gateway's unless a test replaced it.
///
/// The thread holds at most 1,024 lines of 1 MiB together ahead of the gateway, a longer line alone, and one line
/// more that it has read and waits to hand over; while they are held it reads no further, so the input's
/// writer waits as it does behind [`serve`]. A line over the contract's bound is discarded as [`serve`] discards
/// it. The thread ends at the end of the input, at a failed read, which it hands on, or at the next line it would
/// hand over once the `Ingress` is dropped; a thread blocked in a read of the input stays so until the read ends.
#[derive(Debug)]
pub struct Ingress {
    arrivals: Receiver<io::Result<Arrival>>,
    room: Arc<Room>,
}

impl Ingress {
    /// Starts the thread that reads `input`; an error is the thread's failure to start.
    pub fn start(mut input: impl BufRead + Send + 'static) -> io::Result<Self> {
        let (lines, arrivals) = sync_channel(INGRESS_LINES);
        let room = Arc::new(Room::default());
        let held = Arc::clone(&room);
        std::thread::Builder::new()
            .name("gateway-ingress".to_owned())
            .spawn(move || {
                let mut buffer = Vec::new();
                loop {
                    let read = match next_line(&mut input, &mut buffer) {
                        Ok(Some(read)) => read,
                        Ok(None) => return,
                        Err(error) => {
                            let _ = lines.send(Err(error));
                            return;
                        }
                    };
                    let arrived = Received::now();
                    let line = (read == Line::Within).then(|| buffer.clone());
                    let bytes = line.as_ref().map_or(0, Vec::len);
                    if !held.take(bytes) || lines.send(Ok(Arrival { line, arrived })).is_err() {
                        return;
                    }
                }
            })?;
        Ok(Self { arrivals, room })
    }
}

impl Iterator for Ingress {
    type Item = io::Result<Arrival>;

    /// The next line, waiting for it as a read of the input waits; `None` at the end of the input.
    fn next(&mut self) -> Option<Self::Item> {
        let arrival = self.arrivals.recv().ok()?;
        if let Ok(Arrival {
            line: Some(line), ..
        }) = &arrival
        {
            self.room.give(line.len());
        }
        Some(arrival)
    }
}

impl Drop for Ingress {
    fn drop(&mut self) {
        self.room.close();
    }
}

/// The bytes of the lines an [`Ingress`] holds, and whether it was dropped.
#[derive(Debug, Default)]
struct Room {
    held: Mutex<(usize, bool)>,
    freed: Condvar,
}

impl Room {
    /// Waits until a line of `bytes` fits beside the lines held, a longer line than [`INGRESS_BYTES`] until none is
    /// held, and counts it; `false` once the `Ingress` is dropped.
    fn take(&self, bytes: usize) -> bool {
        let bytes = bytes.min(INGRESS_BYTES);
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        while !held.1 && held.0 + bytes > INGRESS_BYTES {
            held = self
                .freed
                .wait(held)
                .unwrap_or_else(PoisonError::into_inner);
        }
        held.0 += bytes;
        !held.1
    }

    /// Counts a line of `bytes` as handed over.
    fn give(&self, bytes: usize) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        held.0 = held.0.saturating_sub(bytes.min(INGRESS_BYTES));
        self.freed.notify_one();
    }

    fn close(&self) {
        self.held.lock().unwrap_or_else(PoisonError::into_inner).1 = true;
        self.freed.notify_one();
    }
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
    use std::io::{BufReader, Read};
    use std::pin::pin;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Context, Poll, Waker};

    use portable_contract::MAX_LINE_BYTES;
    use serde_json::{Value, json};

    use super::{Arrival, Ingress, Line, Served, next_line, serve};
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
        let mut start = b"a\n".to_vec();
        start.resize(4096, b'x');
        let over = std::io::repeat(b'x').take(3 * 16_777_216);
        let (read, held) = lines(start.as_slice().chain(over).chain(b"\nnext\n".as_slice()));
        assert_eq!(read, [(1, true), (0, false), (4, true)]);
        assert!(held <= 16_777_216, "the buffer held {held} bytes");
    }

    /// An ingress hands over each line of its input once and in order, a line over the bound as no line and a last
    /// line with no line feed at the input's end, and no arrival is stamped earlier than the one before it.
    #[test]
    fn an_ingress_hands_over_each_line_in_order_with_its_arrival() {
        let mut input = b"first\n".to_vec();
        input.extend(vec![b'x'; MAX_LINE_BYTES]);
        input.extend_from_slice(b"\n\nlast");
        let started = std::time::Instant::now();
        let arrivals: Vec<Arrival> = Ingress::start(std::io::Cursor::new(input))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        let lines: Vec<Option<&[u8]>> = arrivals
            .iter()
            .map(|arrival| arrival.line.as_deref())
            .collect();
        let expected: [Option<&[u8]>; 4] = [Some(b"first"), None, Some(b""), Some(b"last")];
        assert_eq!(lines, expected);
        let mut previous = started;
        for arrival in &arrivals {
            assert!(arrival.arrived.at >= previous);
            previous = arrival.arrived.at;
        }
    }

    /// A reader that counts the bytes it has handed out.
    struct Counted<R>(R, Arc<AtomicUsize>);

    impl<R: Read> Read for Counted<R> {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            let read = self.0.read(buffer)?;
            self.1.fetch_add(read, Ordering::SeqCst);
            Ok(read)
        }
    }

    /// While the gateway takes no line, an ingress reads no further than its bound: of 1,024 lines of 4,096 bytes
    /// with their line feeds it holds 256, which are 1,048,320 bytes of lines, reads one more, which waits, and its
    /// reader of 4,096 bytes has read at most one buffer ahead; an ingress with no bound would read all 4 MiB.
    /// Every line still arrives once the gateway takes them.
    #[test]
    fn an_ingress_reads_no_further_than_its_bound_ahead_of_the_gateway() {
        let mut line = vec![b'a'; 4095];
        line.push(b'\n');
        let input = std::io::Cursor::new(line.repeat(1024));
        let read = Arc::new(AtomicUsize::new(0));
        let counted = Counted(input, Arc::clone(&read));
        let mut ingress = Ingress::start(BufReader::with_capacity(4096, counted)).unwrap();
        let mut held = 0;
        loop {
            std::thread::sleep(std::time::Duration::from_millis(20));
            let now = read.load(Ordering::SeqCst);
            if now > 0 && now == held {
                break;
            }
            held = now;
        }
        assert!(held <= 257 * 4096 + 4096, "the ingress read {held} bytes");
        assert_eq!(ingress.by_ref().count(), 1024);
        assert_eq!(read.load(Ordering::SeqCst), 1024 * 4096);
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

        let mut gateway = Gateway::new(GatewayConfig::new("/nonexistent/connection.json"));
        let (mut output, mut log) = (Vec::new(), Vec::new());
        let served = ready(serve(&mut gateway, input.as_slice(), &mut output, &mut log));
        assert_eq!(served.unwrap(), Served::Ended);

        // One line feed ends the output; every piece before it is one answer, so an empty piece fails to parse.
        let answers: Vec<Value> = output
            .strip_suffix(b"\n")
            .expect("the output ends with a line feed")
            .split(|&byte| byte == b'\n')
            .map(|line| serde_json::from_slice(line).unwrap())
            .collect();
        assert_eq!(
            answers,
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
                ("answered", None, Some("malformed_request")),
                ("answered", Some("f-1"), Some("malformed_request")),
                ("answered", Some("f-1"), Some("denied")),
                ("answered", Some(escaped), Some("denied")),
                ("input_ended", None, None),
            ]
        );
        assert!(notes[..6].iter().all(|note| note["duration_us"].is_u64()));
        for secret in ["h-secret", "q-secret", "k-secret", "w-secret", "r-over"] {
            assert!(!log.contains(secret), "the log holds {secret}");
        }
    }
}
