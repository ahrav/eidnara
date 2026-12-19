//! The client transport: one client for one gateway process, which pairs each answer with its request.
//!
//! The client keeps the contract's reply rules and its rule for the end of the gateway's output. It sends one
//! request at a time, as one line, under a request id of its own that no other request of this process carries,
//! and it sends no request twice. It delivers an answer only to the pending request whose id the answer carries,
//! and only when the answer decodes and is neither late nor behind a cancel; every other line is discarded and the
//! pending request runs on. Version 1 has no cancel message, so cancelling is the client's own act: the provider
//! stops its work at the deadline. Once the client has seen the gateway's output end, every pending and later
//! request answers `unavailable` and no later line is written. The caller keeps the other client rules: a request
//! within its ranges and the line bound, at most three follows of `changed` for one key, and no field of a later
//! build that Bind did not list.
//!
//! The client works over any line reader and line writer. A reader thread and a writer thread move the lines,
//! since the standard library reads and writes a pipe with no timeout, so the deadline and a cancel bound every
//! call, its write among it. The writer writes one line at a time: a request waits for the line before it, and
//! when that line is still unwritten at the end of the request's own time the gateway's input is wedged, and the
//! client then treats the gateway as ended.

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;
use serde_json::json;

use crate::{
    BindAnswer, BindRequest, CLIENT_GRACE_MS, FindAnswer, FindRequest, MAX_LINE_BYTES, ReadAnswer,
    ReadRequest, Request, decode_answer, decode_request,
};

/// The number of the next request of this process; a request id is `c` and its number.
static NEXT_REQUEST: AtomicU64 = AtomicU64::new(1);

/// The reply to a Find or a Read.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum Reply<T> {
    /// The gateway's answer to this request.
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
    /// The gateway's answer to this request.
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
    /// The line of the request of this number is written.
    Written(u64),
    /// The gateway's output ended, or a read or a write failed.
    End,
    /// A cancel, which the client reads in [`Client::answer`].
    Wake,
}

/// Cancels the pending request of its client, from any thread.
#[derive(Clone)]
pub struct Canceller {
    pending: Arc<AtomicU64>,
    wake: SyncSender<Event>,
}

impl Canceller {
    /// Cancels the request pending at the call: it answers `unavailable`, a Bind [`BindReply::NoAnswer`], and an
    /// answer that comes after is dropped. With no request pending it does nothing, so a cancel never reaches a
    /// request sent after it.
    pub fn cancel(&self) {
        if self.pending.swap(0, Ordering::SeqCst) != 0 {
            // A full channel holds an event that the client reads next, and it checks the cancel then.
            let _ = self.wake.try_send(Event::Wake);
        }
    }
}

/// A client of one gateway process.
pub struct Client {
    /// The writer thread's queue; `None` once the client treats the gateway as ended.
    lines: Option<SyncSender<(u64, Vec<u8>)>>,
    events: Receiver<Event>,
    wake: SyncSender<Event>,
    /// The number of the pending request, 0 when none is or a cancel took it.
    pending: Arc<AtomicU64>,
    /// The number of the request whose line the writer has taken and not yet reported written.
    unwritten: Option<u64>,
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
        let read_events = EndOnExit(wake.clone());
        thread::Builder::new()
            .name("portable-contract-reader".to_owned())
            .spawn(move || read_lines(reader, &read_events))?;
        let write_events = wake.clone();
        thread::Builder::new()
            .name("portable-contract-writer".to_owned())
            .spawn(move || write_lines(writer, &queue, &write_events))?;
        Ok(Self {
            lines: Some(lines),
            events,
            wake,
            pending: Arc::new(AtomicU64::new(0)),
            unwritten: None,
            child: None,
            end_reported: false,
        })
    }

    /// Starts `command` as the gateway, with its standard input and output piped to the client. The client ends
    /// the child when it treats the gateway as ended and when it is dropped. Standard error stays as `command`
    /// sets it; a caller that pipes it reads it, or the gateway blocks once the pipe is full.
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

    /// Sends a Bind under a request id of the client's own and waits for its answer at most `wait`, since Bind
    /// carries no deadline. With no answer in that time it returns [`BindReply::NoAnswer`] and ends the gateway. A
    /// wait longer than the clock can count has no bound.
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
    /// grace, both counted from the call.
    pub fn find(&mut self, mut request: FindRequest) -> Reply<FindAnswer> {
        let number = next_request(&mut request.request_id);
        let wait = with_grace(request.deadline_ms);
        reply(self.exchange(number, &Request::Find(request), wait))
    }

    /// Sends a Read under a request id of the client's own and waits for its answer until its deadline and the
    /// grace, both counted from the call.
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

    /// Hands the request's line to the writer once the writer has written the previous one, and waits for its
    /// answer at most `wait` from the call. A request the contract refuses, out of a range or over the line bound,
    /// is answered `malformed_request` by the client itself and never written.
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
        let until = Instant::now().checked_add(wait);
        self.pending.store(number, Ordering::SeqCst);
        let mut outcome = self.answer(number, request.request_id(), until, line);
        // A cancel that took the request after the client last looked turns its answer into a cancel.
        if self
            .pending
            .compare_exchange(number, 0, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
            && matches!(outcome, Outcome::Answer(_))
        {
            outcome = Outcome::Cancelled;
        }
        if matches!(outcome, Outcome::Ended) {
            self.end();
        }
        outcome
    }

    /// Hands `line` to the writer once no earlier line is unwritten, then reads events until an answer to the
    /// pending request, a cancel, `until` or the end of the output. Every other line is discarded. When `until`
    /// passes with `line` still held, the writer is stuck on an earlier line, so the gateway's input is wedged
    /// and the gateway ends. With no `until` the wait has no bound.
    fn answer<T: Paired>(
        &mut self,
        number: u64,
        request_id: &str,
        until: Option<Instant>,
        line: Vec<u8>,
    ) -> Outcome<T> {
        let mut held = Some(line);
        loop {
            if self.unwritten.is_none()
                && let Some(line) = held.take()
            {
                let handed = self
                    .lines
                    .as_ref()
                    .is_some_and(|lines| lines.try_send((number, line)).is_ok());
                if !handed {
                    return Outcome::Ended;
                }
                self.unwritten = Some(number);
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
                Ok(Event::Line(answer)) => Some(answer),
                Ok(Event::Written(written)) => {
                    self.note_written(written);
                    None
                }
                Ok(Event::Wake) => None,
                Ok(Event::End) | Err(RecvTimeoutError::Disconnected) => return Outcome::Ended,
                Err(RecvTimeoutError::Timeout) if held.is_some() => return Outcome::Ended,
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

    fn note_written(&mut self, written: u64) {
        if self.unwritten == Some(written) {
            self.unwritten = None;
        }
    }

    /// Reads the events that wait while no request is pending, so that an end or a finished write among them is
    /// seen, and discards their lines. It reads a bounded number, since a gateway can write lines as fast as they
    /// are read.
    fn drain(&mut self) {
        for _ in 0..4 {
            match self.events.try_recv() {
                Ok(Event::End) => self.end(),
                Ok(Event::Written(written)) => self.note_written(written),
                Ok(Event::Line(_) | Event::Wake) => {}
                Err(_) => break,
            }
        }
    }

    /// Treats the gateway as ended: no later line is written, the writer thread closes the gateway's input, and a
    /// child gateway is stopped.
    fn end(&mut self) {
        self.lines = None;
        stop(self.child.take());
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        stop(self.child.take());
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

/// Sends [`Event::End`] when the reader thread ends, a panic among the ways.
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

/// Writes each queued line and reports it written, until the client drops the queue; after a failed write it
/// closes `writer` and reports the end.
fn write_lines<W: Write>(
    mut writer: W,
    queue: &Receiver<(u64, Vec<u8>)>,
    events: &SyncSender<Event>,
) {
    for (number, line) in queue {
        if writer
            .write_all(&line)
            .and_then(|()| writer.flush())
            .is_err()
        {
            drop(writer);
            let _ = events.send(Event::End);
            return;
        }
        if events.send(Event::Written(number)).is_err() {
            return;
        }
    }
}

/// An answer type, which carries the request id it answers.
trait Paired: DeserializeOwned {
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

    /// The bound also bounds what the reader thread holds, where `decode_answer` would refuse the line later.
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
}
