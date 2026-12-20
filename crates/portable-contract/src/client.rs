//! The client transport of the contract; [`Client`] states its rules.

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

use serde_json::json;

use crate::{
    Answer, BindAnswer, BindRequest, CLIENT_GRACE_MS, FindAnswer, FindRequest, MAX_LINE_BYTES,
    ReadAnswer, ReadRequest, Request, decode_answer, decode_request,
};

/// The number of the next request of this process; a request id is `c` and its number.
static NEXT_REQUEST: AtomicU64 = AtomicU64::new(1);

/// How many waiting events the client reads before a request. It sees an end that waits there; an end that the
/// reader thread has yet to queue, behind a line it still holds, is seen by the next request's wait instead.
const DRAIN_EVENTS: usize = 4;

/// The reply to a Find or a Read.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum Reply<T> {
    /// The gateway's answer to this request, or the client's own `malformed_request` for a request the contract
    /// refuses, which the client never writes.
    Answer(T),
    /// The client's own `unavailable`: no answer came within the deadline and the grace, the caller cancelled,
    /// or the gateway has ended. The caller acts on it as on the outcome `unavailable`; [`Client::take_end`] tells
    /// an end of the gateway apart.
    Unavailable,
}

/// The reply to a Bind.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum BindReply {
    /// The gateway's answer to this request, or the client's own `malformed_request` for a request the contract
    /// refuses, which the client never writes.
    Answer(BindAnswer),
    /// The gateway gave no answer within the caller's wait, or the caller cancelled. The client treats the
    /// gateway as ended, so the caller starts a new gateway and binds again.
    NoAnswer,
    /// The gateway had ended, or ended before an answer came.
    Unavailable,
}

/// What the reader thread, the writer thread and a [`Canceller`] send to the client.
enum Event {
    /// An answer line of at most [`MAX_LINE_BYTES`] with its newline.
    Line(Vec<u8>),
    /// The writer has written the line it took.
    Written,
    /// The gateway's output ended, a read or a write failed, or a thread of the client ended.
    End,
    /// A cancel, which the client reads in [`Client::answer`].
    Wake,
}

/// Cancels the pending request of its client, from any thread.
///
/// A cancel reaches the request pending at the call and no other. A caller that decides to cancel one request
/// while the client may already have sent the next one can cancel that next one; a cancel that comes before the
/// client has taken a request up does nothing.
#[derive(Debug, Clone)]
pub struct Canceller {
    pending: Arc<AtomicU64>,
    wake: SyncSender<Event>,
}

impl Canceller {
    /// Cancels the request pending at the call: it answers `unavailable`, a Bind [`BindReply::NoAnswer`], and an
    /// answer that comes after is dropped. With no request pending it does nothing.
    pub fn cancel(&self) {
        if self.pending.swap(0, Ordering::SeqCst) != 0 {
            // A full channel holds an event that the client reads next, and it checks the cancel then.
            let _ = self.wake.try_send(Event::Wake);
        }
    }
}

/// A client of one gateway process, which pairs each answer with its request.
///
/// The client keeps the contract's reply rules, its rule for the end of the gateway's output and its rule on
/// lines it never writes. It sends one request at a time, as one line, under a request id of its own that no
/// other request of this process carries, and it sends no request twice. A request the contract refuses, a value
/// out of its range or a line over the bound, it answers `malformed_request` itself and never writes. It delivers
/// an answer only to the pending request whose id the answer carries, and only when the answer decodes and is
/// neither late nor behind a cancel; every other line is discarded and the pending request runs on. Version 1 has
/// no cancel message, so cancelling ([`Canceller`]) is the client's own act: the provider stops its work at the
/// deadline. Once the client has seen the gateway's output end, every pending and later request answers
/// `unavailable` and no later line is written. The caller keeps the other client rules: at most three follows of
/// `changed` for one Read of its own, whatever keys the answers name, and no field of a later build that Bind did
/// not list.
///
/// A host acts on [`Reply::Unavailable`] by asking [`Client::take_end`]: when it reports the end, the host starts
/// a new gateway and binds again, and else it may resend later.
///
/// The client works over any line reader and line writer. A reader thread and a writer thread move the lines,
/// since the standard library reads and writes a pipe with no timeout, so the deadline and a cancel bound every
/// call, its write among it. The writer writes one line at a time: a request whose line still waits behind an
/// earlier unwritten one when its time ends answers `unavailable` and is never written. A gateway that never
/// reads its input again is therefore seen as ended only when its output ends.
#[derive(Debug)]
pub struct Client {
    /// The writer thread's queue; `None` once the client treats the gateway as ended.
    lines: Option<SyncSender<Vec<u8>>>,
    events: Receiver<Event>,
    wake: SyncSender<Event>,
    /// The number of the pending request, 0 when none is or a cancel took it.
    pending: Arc<AtomicU64>,
    /// Whether the writer holds a line it has not reported written.
    writing: bool,
    child: Option<Child>,
    end_reported: bool,
}

/// How a request ended inside the client.
enum Outcome<T> {
    Answer(T),
    Late,
    Cancelled,
    Ended,
}

impl Client {
    /// A client that writes requests to `writer` and reads answers from `reader`, each on a thread of its own.
    /// The reader thread ends at the end of the output; the writer thread ends when the client treats the gateway
    /// as ended or is dropped, and closes `writer` then, unless a write is still blocked in it.
    pub fn new<R, W>(reader: R, writer: W) -> std::io::Result<Self>
    where
        R: BufRead + Send + 'static,
        W: Write + Send + 'static,
    {
        // One slot each. The reader thread waits while the client is not reading, so at most two answer lines
        // wait: one in the slot and one in the reader thread.
        let (wake, events) = mpsc::sync_channel(1);
        let (lines, queue) = mpsc::sync_channel(1);
        // Each guard is made inside its thread, so a closure that a failed spawn drops sends nothing.
        let read_events = wake.clone();
        thread::Builder::new()
            .name("portable-contract-reader".to_owned())
            .spawn(move || read_lines(reader, &EndOnExit(read_events)))?;
        let write_events = wake.clone();
        thread::Builder::new()
            .name("portable-contract-writer".to_owned())
            .spawn(move || write_lines(writer, &queue, &EndOnExit(write_events)))?;
        Ok(Self {
            lines: Some(lines),
            events,
            wake,
            pending: Arc::new(AtomicU64::new(0)),
            writing: false,
            child: None,
            end_reported: false,
        })
    }

    /// Starts `command` as the gateway, with its standard input and output piped to the client. The client kills
    /// and reaps the child, with no grace, when it treats the gateway as ended and when it is dropped.
    ///
    /// Standard error stays as `command` sets it: inherited, null, a file, or the write end of a pipe the caller
    /// reads. [`Stdio::piped`] leaves the read end where nothing reads it, and the gateway then blocks once its
    /// log fills the pipe.
    pub fn spawn(command: &mut Command) -> std::io::Result<Self> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let stdin = child.stdin.take().expect("standard input is piped");
        let stdout = child.stdout.take().expect("standard output is piped");
        match Self::new(BufReader::new(stdout), stdin) {
            Ok(mut client) => {
                client.child = Some(child);
                Ok(client)
            }
            Err(error) => {
                stop(Some(child));
                Err(error)
            }
        }
    }

    /// A canceller of this client's pending request.
    pub fn canceller(&self) -> Canceller {
        Canceller {
            pending: Arc::clone(&self.pending),
            wake: self.wake.clone(),
        }
    }

    /// Sends a Bind under a request id of the client's own and waits for its answer at most `wait` from when it
    /// writes the line, since Bind carries no deadline. With no answer in that time it returns
    /// [`BindReply::NoAnswer`] and ends the gateway. A wait longer than the clock can count has no bound.
    pub fn bind(&mut self, mut request: BindRequest, wait: Duration) -> BindReply {
        let number = next_request(&mut request.request_id);
        match self.exchange(number, &Request::Bind(request), wait) {
            Outcome::Answer(answer) => BindReply::Answer(answer),
            Outcome::Late | Outcome::Cancelled => {
                self.end();
                BindReply::NoAnswer
            }
            Outcome::Ended => BindReply::Unavailable,
        }
    }

    /// Sends a Find under a request id of the client's own and waits for its answer until its deadline and the
    /// grace, both counted from when the client writes the line.
    pub fn find(&mut self, mut request: FindRequest) -> Reply<FindAnswer> {
        let number = next_request(&mut request.request_id);
        let wait = with_grace(request.deadline_ms);
        reply(self.exchange(number, &Request::Find(request), wait))
    }

    /// Sends a Read under a request id of the client's own and waits for its answer until its deadline and the
    /// grace, both counted from when the client writes the line.
    pub fn read(&mut self, mut request: ReadRequest) -> Reply<ReadAnswer> {
        let number = next_request(&mut request.request_id);
        let wait = with_grace(request.deadline_ms);
        reply(self.exchange(number, &Request::Read(request), wait))
    }

    /// Reports the gateway's end once: `true` the first time it is called after the client came to treat the
    /// gateway as ended, by the end of its output, a failed write or a Bind with no answer, and `false` at every
    /// other call.
    #[must_use = "the end is reported once"]
    pub fn take_end(&mut self) -> bool {
        self.drain();
        let ended = self.lines.is_none();
        let report = ended && !self.end_reported;
        self.end_reported = ended;
        report
    }

    /// Refuses a request the contract refuses, else sends it and waits for its answer.
    fn exchange<T: Paired>(
        &mut self,
        number: u64,
        request: &Request,
        wait: Duration,
    ) -> Outcome<T> {
        self.drain();
        if self.lines.is_none() {
            return Outcome::Ended;
        }
        let mut line = serde_json::to_vec(request).expect("a request encodes as JSON");
        line.push(b'\n');
        if decode_request(&line).is_err() {
            let refusal =
                json!({"request_id": request.request_id(), "refusal": "malformed_request"});
            return Outcome::Answer(serde_json::from_value(refusal).expect("a refusal decodes"));
        }
        self.pending.store(number, Ordering::SeqCst);
        let mut outcome = self.answer(number, request.request_id(), wait, line);
        // This clears the pending number on every outcome, and a cancel that took it first turns an answer into a
        // cancel.
        let cancelled = self.pending.swap(0, Ordering::SeqCst) != number;
        if cancelled && matches!(outcome, Outcome::Answer(_)) {
            outcome = Outcome::Cancelled;
        }
        if matches!(outcome, Outcome::Ended) {
            self.end();
        }
        outcome
    }

    /// Hands `line` to the writer once it holds no earlier line, then reads events until an answer to the pending
    /// request, a cancel, the end of the output, or `wait` from the hand-off. Every other line is discarded. A line
    /// still held when `wait` from the call ends is never written. A wait longer than the clock can count has no
    /// bound.
    fn answer<T: Paired>(
        &mut self,
        number: u64,
        request_id: &str,
        wait: Duration,
        line: Vec<u8>,
    ) -> Outcome<T> {
        let mut until = Instant::now().checked_add(wait);
        let mut held = Some(line);
        loop {
            if !self.writing
                && let Some(line) = held.take()
            {
                // A cancel that came while the line waited sends nothing.
                if self.pending.load(Ordering::SeqCst) != number {
                    return Outcome::Cancelled;
                }
                let handed = self
                    .lines
                    .as_ref()
                    .is_some_and(|lines| lines.try_send(line).is_ok());
                if !handed {
                    return Outcome::Ended;
                }
                self.writing = true;
                // The client's clock starts when it writes the line.
                until = Instant::now().checked_add(wait);
            }
            let event = match until.map(|until| until.checked_duration_since(Instant::now())) {
                None => self
                    .events
                    .recv()
                    .map_err(|_| RecvTimeoutError::Disconnected),
                Some(Some(left)) => self.events.recv_timeout(left),
                Some(None) => Err(RecvTimeoutError::Timeout),
            };
            let answer = match event {
                // A line read once `until` has passed came late, however promptly the read returned it.
                Ok(Event::Line(_)) if until.is_some_and(|until| Instant::now() >= until) => {
                    return Outcome::Late;
                }
                Ok(Event::Line(answer)) => Some(answer),
                Ok(Event::Written) => {
                    self.writing = false;
                    None
                }
                Ok(Event::Wake) => None,
                Ok(Event::End) | Err(RecvTimeoutError::Disconnected) => return Outcome::Ended,
                Err(RecvTimeoutError::Timeout) => return Outcome::Late,
            };
            // Checked after each read, so an answer read behind a cancel is dropped.
            if self.pending.load(Ordering::SeqCst) != number {
                return Outcome::Cancelled;
            }
            if let Some(answer) = answer.and_then(|answer| decode_answer::<T>(&answer))
                && answer.request_id() == Some(request_id)
            {
                return Outcome::Answer(answer);
            }
        }
    }

    /// Reads the events that wait while no request is pending, so that an end or a finished write among them is
    /// seen, and discards their lines.
    fn drain(&mut self) {
        for _ in 0..DRAIN_EVENTS {
            match self.events.try_recv() {
                Ok(Event::End) => self.end(),
                Ok(Event::Written) => self.writing = false,
                Ok(Event::Line(_) | Event::Wake) => {}
                Err(_) => break,
            }
        }
    }

    /// Treats the gateway as ended: no later line is written, the writer thread closes the gateway's input, and a
    /// child gateway is killed and reaped.
    fn end(&mut self) {
        self.lines = None;
        stop(self.child.take());
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.end();
    }
}

fn stop(child: Option<Child>) {
    if let Some(mut child) = child {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Sets `request_id` to the next request id of this process and returns its number.
fn next_request(request_id: &mut String) -> u64 {
    let number = NEXT_REQUEST.fetch_add(1, Ordering::Relaxed);
    *request_id = format!("c{number}");
    number
}

fn with_grace(deadline_ms: u32) -> Duration {
    Duration::from_millis(u64::from(deadline_ms) + u64::from(CLIENT_GRACE_MS))
}

fn reply<T>(outcome: Outcome<T>) -> Reply<T> {
    match outcome {
        Outcome::Answer(answer) => Reply::Answer(answer),
        Outcome::Late | Outcome::Cancelled | Outcome::Ended => Reply::Unavailable,
    }
}

/// Sends [`Event::End`] when a thread of the client ends, a panic among the ways.
struct EndOnExit(SyncSender<Event>);

impl Drop for EndOnExit {
    fn drop(&mut self) {
        let _ = self.0.send(Event::End);
    }
}

/// Sends each line of `reader` that ends with a newline and holds at most [`MAX_LINE_BYTES`] with it, until the
/// end of the output or a read error. The rest of a longer line is skipped unkept.
fn read_lines<R: BufRead>(mut reader: R, events: &EndOnExit) {
    let bound = u64::try_from(MAX_LINE_BYTES).unwrap_or(u64::MAX);
    loop {
        let mut line = Vec::new();
        match reader.by_ref().take(bound).read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) if line.ends_with(b"\n") => {
                if events.0.send(Event::Line(line)).is_err() {
                    return;
                }
            }
            Ok(_) if line.len() == MAX_LINE_BYTES => {
                if reader.skip_until(b'\n').is_err() {
                    return;
                }
            }
            // A last line with no newline is no line.
            Ok(_) => return,
        }
    }
}

/// Writes each queued line and reports it written, until the client drops the queue or a write fails; `writer`
/// is closed when this returns, ahead of the end the guard reports.
fn write_lines<W: Write>(mut writer: W, queue: &Receiver<Vec<u8>>, events: &EndOnExit) {
    for line in queue {
        if writer
            .write_all(&line)
            .and_then(|()| writer.flush())
            .is_err()
            || events.0.send(Event::Written).is_err()
        {
            return;
        }
    }
}

/// An answer type, which carries the request id it answers.
trait Paired: Answer {
    fn request_id(&self) -> Option<&str>;
}

impl Paired for BindAnswer {
    fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }
}

impl Paired for FindAnswer {
    fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }
}

impl Paired for ReadAnswer {
    fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The reader sends no line longer than the bound, and reads on after the newline of a longer one.
    #[test]
    fn the_reader_sends_no_line_over_the_bound_and_resumes_after_its_newline() {
        let mut input = vec![b'x'; MAX_LINE_BYTES];
        input.extend_from_slice(b"x\nshort\n");
        let (sender, events) = mpsc::sync_channel(4);
        let guard = EndOnExit(sender);
        read_lines(&input[..], &guard);
        let lines: Vec<Vec<u8>> = events
            .try_iter()
            .filter_map(|event| match event {
                Event::Line(line) => Some(line),
                _ => None,
            })
            .collect();
        assert_eq!(lines, [b"short\n".to_vec()]);
    }

    /// An answer that waits in the slot when a cancel finds the slot full, so that the cancel's wake is lost, is
    /// dropped all the same.
    #[test]
    fn an_answer_read_behind_a_lost_wake_is_dropped() {
        let (wake, events) = mpsc::sync_channel(1);
        let (lines, _queue) = mpsc::sync_channel(1);
        wake.send(Event::Line(
            b"{\"request_id\":\"c7\",\"outcome\":\"missing\"}\n".to_vec(),
        ))
        .unwrap();
        let mut client = Client {
            lines: Some(lines),
            events,
            wake,
            // A cancel took the number 7.
            pending: Arc::new(AtomicU64::new(0)),
            // The writer still holds an earlier line, so the line of request 7 waits.
            writing: true,
            child: None,
            end_reported: false,
        };
        let outcome = client.answer::<ReadAnswer>(7, "c7", Duration::from_secs(5), b"x\n".to_vec());
        assert!(matches!(outcome, Outcome::Cancelled));
    }

    thread_local! {
        static CANCEL_ON_DECODE: std::cell::RefCell<Option<Canceller>> = const { std::cell::RefCell::new(None) };
    }

    /// A Read answer whose decoding cancels the pending request, as a cancel does that lands while the client
    /// decodes the answer it then returns.
    struct CancelOnDecode(ReadAnswer);

    impl<'de> serde::Deserialize<'de> for CancelOnDecode {
        fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
            let answer = ReadAnswer::deserialize(deserializer)?;
            CANCEL_ON_DECODE.with(|canceller| {
                if let Some(canceller) = canceller.borrow().as_ref() {
                    canceller.cancel();
                }
            });
            Ok(Self(answer))
        }
    }

    impl Paired for CancelOnDecode {
        fn request_id(&self) -> Option<&str> {
            self.0.request_id.as_deref()
        }
    }

    impl Answer for CancelOnDecode {}

    impl crate::answer::Sealed for CancelOnDecode {
        const SHAPE: &'static crate::answer::Shape = <ReadAnswer as crate::answer::Sealed>::SHAPE;
    }

    #[test]
    fn an_answer_decoded_behind_a_cancel_is_dropped() {
        let (requests, to_peer) = std::io::pipe().unwrap();
        let (from_peer, mut answers) = std::io::pipe().unwrap();
        let peer = thread::spawn(move || {
            let mut line = Vec::new();
            BufReader::new(requests)
                .read_until(b'\n', &mut line)
                .unwrap();
            answers
                .write_all(b"{\"request_id\":\"c7\",\"outcome\":\"missing\"}\n")
                .unwrap();
            answers
        });
        let mut client = Client::new(BufReader::new(from_peer), to_peer).unwrap();
        CANCEL_ON_DECODE.with(|canceller| *canceller.borrow_mut() = Some(client.canceller()));
        let request = Request::Read(ReadRequest {
            request_id: "c7".to_owned(),
            handle: "h-1".to_owned(),
            source: "memory".to_owned(),
            key: "k-1".to_owned(),
            revision: 4,
            deadline_ms: 5000,
        });
        let outcome = client.exchange::<CancelOnDecode>(7, &request, Duration::from_secs(5));
        assert!(matches!(outcome, Outcome::Cancelled));
        drop(peer.join().unwrap());
    }

    /// A host moves its client to the thread that serves the gateway, and a canceller to any thread.
    #[test]
    fn the_client_and_its_canceller_cross_threads() {
        fn sendable<T: Send>() {}
        fn shareable<T: Send + Sync>() {}
        sendable::<Client>();
        shareable::<Canceller>();
    }
}
