//! The client transport: one client for one gateway process, which pairs each answer with its request.
//!
//! The client keeps the client rules of the contract document. It sends one request at a time, as one line, under
//! a request id of its own that no other request of this process carries, and it sends no request twice. It
//! delivers an answer only to the pending request whose id the answer carries, and only when the answer decodes
//! and is neither late nor behind a cancel; every other line is discarded and the pending request runs on. Version
//! 1 has no cancel message, so cancelling is the client's own act: the provider stops its work at the deadline.
//! After the gateway's output ends, every pending and later request answers `unavailable` without a line being
//! written.
//!
//! The client works over any line reader and line writer. A reader thread reads the lines, since the standard
//! library reads a pipe with no timeout.

use std::io::{BufRead, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender, TryRecvError};
use std::thread;
use std::time::{Duration, Instant};

use serde::de::DeserializeOwned;

use crate::{
    BindAnswer, BindRequest, CLIENT_GRACE_MS, FindAnswer, FindRequest, MAX_LINE_BYTES, ReadAnswer,
    ReadRequest, Request, decode_answer,
};

/// The number of the next request of this process; a request id is `c` and its number.
static NEXT_REQUEST: AtomicU64 = AtomicU64::new(1);

/// The reply to a Find or a Read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Reply<T> {
    /// The gateway's answer to this request.
    Answer(T),
    /// The client's own `unavailable`: no answer came within the deadline and the grace, the caller cancelled,
    /// or the gateway's output has ended. The caller acts on it as on the outcome `unavailable`.
    Unavailable,
}

/// The reply to a Bind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BindReply {
    /// The gateway's answer to this request.
    Answer(BindAnswer),
    /// The gateway gave no answer within the caller's wait, or the caller cancelled. The client treats the
    /// gateway as ended, so the caller starts a new gateway and binds again.
    NoAnswer,
    /// The gateway's output had ended, or ended before an answer came.
    Unavailable,
}

/// What the reader thread and a [`Canceller`] send to the client.
enum Event {
    Line(Vec<u8>),
    End,
    Wake,
}

/// The number of the pending request, 0 when none is, and of the request last cancelled.
struct Shared {
    pending: AtomicU64,
    cancelled: AtomicU64,
}

/// Cancels the pending request of its client, from any thread.
#[derive(Clone)]
pub struct Canceller {
    shared: Arc<Shared>,
    wake: SyncSender<Event>,
}

impl Canceller {
    /// Cancels the request pending now: it answers `unavailable`, a Bind [`BindReply::NoAnswer`], and an answer
    /// that comes after is dropped. With no request pending it does nothing, so it never cancels a later request.
    pub fn cancel(&self) {
        // Request numbers start at 1, so with no request pending this cancels none.
        let pending = self.shared.pending.load(Ordering::SeqCst);
        self.shared.cancelled.store(pending, Ordering::SeqCst);
        // A full channel holds an event that the client reads next, and it checks the cancel then.
        let _ = self.wake.try_send(Event::Wake);
    }
}

/// A client of one gateway process.
pub struct Client {
    writer: Box<dyn Write + Send>,
    events: Receiver<Event>,
    wake: SyncSender<Event>,
    shared: Arc<Shared>,
    child: Option<Child>,
    ended: bool,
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
    /// A client that writes requests to `writer` and reads answers from `reader`.
    pub fn new<R, W>(reader: R, writer: W) -> Self
    where
        R: BufRead + Send + 'static,
        W: Write + Send + 'static,
    {
        // One slot: the reader thread waits while the client is not reading, so no more than one line is held.
        let (wake, events) = mpsc::sync_channel(1);
        let lines = wake.clone();
        thread::spawn(move || read_lines(reader, &lines));
        Self {
            writer: Box::new(writer),
            events,
            wake,
            shared: Arc::new(Shared {
                pending: AtomicU64::new(0),
                cancelled: AtomicU64::new(0),
            }),
            child: None,
            ended: false,
            end_reported: false,
        }
    }

    /// Starts `command` as the gateway, with its standard input and output piped to the client. The client ends
    /// the child when it treats the gateway as ended and when it is dropped.
    pub fn spawn(command: &mut Command) -> std::io::Result<Self> {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let stdin = child.stdin.take().expect("standard input is piped");
        let stdout = child.stdout.take().expect("standard output is piped");
        let mut client = Self::new(std::io::BufReader::new(stdout), stdin);
        client.child = Some(child);
        Ok(client)
    }

    /// A canceller of this client's pending request.
    pub fn canceller(&self) -> Canceller {
        Canceller {
            shared: Arc::clone(&self.shared),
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
    /// gateway as ended, by the end of its output or by a Bind with no answer, and `false` at every other call.
    pub fn take_end(&mut self) -> bool {
        loop {
            match self.events.try_recv() {
                Ok(Event::Line(_) | Event::Wake) => {}
                Ok(Event::End) | Err(TryRecvError::Disconnected) => {
                    self.end();
                    break;
                }
                Err(TryRecvError::Empty) => break,
            }
        }
        let report = self.ended && !self.end_reported;
        self.end_reported = self.ended;
        report
    }

    /// Writes the request's line and waits for its answer at most `wait` from just before the write.
    fn exchange<T: Paired>(
        &mut self,
        number: u64,
        request: &Request,
        wait: Duration,
    ) -> Outcome<T> {
        if self.ended {
            return Outcome::Ended;
        }
        let mut line = serde_json::to_vec(request).expect("a request encodes as JSON");
        line.push(b'\n');
        let written_at = Instant::now();
        self.shared.pending.store(number, Ordering::SeqCst);
        let outcome = match self
            .writer
            .write_all(&line)
            .and_then(|()| self.writer.flush())
        {
            Ok(()) => self.answer(number, request.request_id(), written_at.checked_add(wait)),
            Err(_) => Outcome::Ended,
        };
        self.shared.pending.store(0, Ordering::SeqCst);
        if matches!(outcome, Outcome::Ended) {
            self.end();
        }
        outcome
    }

    /// Reads lines until one answers the pending request, the request is cancelled, `until` passes or the output
    /// ends. Every other line is discarded. With no `until` the wait has no bound.
    fn answer<T: Paired>(
        &mut self,
        number: u64,
        request_id: &str,
        until: Option<Instant>,
    ) -> Outcome<T> {
        loop {
            let event = match until.map(|until| until.checked_duration_since(Instant::now())) {
                None => self
                    .events
                    .recv()
                    .map_err(|_| RecvTimeoutError::Disconnected),
                Some(Some(left)) => self.events.recv_timeout(left),
                Some(None) => Err(RecvTimeoutError::Timeout),
            };
            let line = match event {
                Ok(Event::Line(line)) => Some(line),
                Ok(Event::Wake) => None,
                Ok(Event::End) | Err(RecvTimeoutError::Disconnected) => return Outcome::Ended,
                Err(RecvTimeoutError::Timeout) => return Outcome::Late,
            };
            // Checked after each read, so an answer read behind a cancel is dropped.
            if self.shared.cancelled.load(Ordering::SeqCst) == number {
                return Outcome::Cancelled;
            }
            if let Some(answer) = line.and_then(|line| decode_answer::<T>(&line))
                && answer.request_id() == Some(request_id)
            {
                return Outcome::Answer(answer);
            }
        }
    }

    /// Treats the gateway as ended: no later request is written, and a child gateway is stopped.
    fn end(&mut self) {
        self.ended = true;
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

/// Sends each line of `reader` that ends with a newline and holds at most [`MAX_LINE_BYTES`] with it, then
/// [`Event::End`] at the end of the output or a read error. The rest of a longer line is skipped unkept.
fn read_lines<R: BufRead>(mut reader: R, events: &SyncSender<Event>) {
    loop {
        let mut line = Vec::new();
        let bound = u64::try_from(MAX_LINE_BYTES).unwrap_or(u64::MAX);
        match reader.by_ref().take(bound).read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => break,
            Ok(_) if line.ends_with(b"\n") => {
                if events.send(Event::Line(line)).is_err() {
                    return;
                }
            }
            Ok(_) if line.len() == MAX_LINE_BYTES => {
                if reader.skip_until(b'\n').is_err() {
                    break;
                }
            }
            // A last line with no newline is no line.
            Ok(_) => break,
        }
    }
    let _ = events.send(Event::End);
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
