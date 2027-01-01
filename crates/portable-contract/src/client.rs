//! The client transport of the contract; [`Client`] states its rules.

use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender};
use std::thread;
use std::time::{Duration, Instant};

use crate::answer::decode_noted;
use crate::held::{Held, HeldContent};
use crate::json::{Reader, text};
use crate::{
    Answer, BindAnswer, BindRequest, CLIENT_GRACE_MS, EndAnswer, EndBody, EndOutcome, EndRequest,
    FindAnswer, FindBody, FindRequest, FindResult, HOST_RECORDS_SOURCE, HOST_REFERENCES_SOURCE,
    MAX_LINE_BYTES, REQUEST_ID_BYTES, ReachAnswer, ReachBody, ReachOutcome, ReachRequest,
    ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, Request, WriteAnswer, WriteBody,
    WriteForm, WriteOutcome, WriteRequest,
};

/// The number of the next request of this process; a request id is `c` and its number.
static NEXT_REQUEST: AtomicU64 = AtomicU64::new(1);

/// How many waiting events the client reads before a request. It sees an end that waits there; an end that the
/// reader thread has yet to queue, behind a line it still holds, is seen by the next request's wait instead.
const DRAIN_EVENTS: usize = 4;

/// The reply to a Find, a Read, a `write`, a `reach` or an `end`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum Reply<T> {
    /// The gateway's answer to this request, or the client's own `malformed_request` for a request the contract
    /// refuses, which the client never writes.
    Answer(T),
    /// The client's own `unavailable`: no answer that the client delivers came within the deadline and the grace, or
    /// within the wait of a `reach` or an `end`, the caller cancelled, or the gateway has ended. A line that does not
    /// decode or does not fit its request is discarded, as [`Client`] states, so a gateway that answered in time can
    /// stand behind this reply. The caller acts on it as on the outcome `unavailable`; [`Client::take_end`] tells an
    /// end of the gateway apart, and [`Client::unanswered`] says how the request ended and how many lines the client
    /// discarded for it, for the host's own log.
    Unavailable,
}

/// How a request ended that the gateway's answer did not end: what [`Client::unanswered`] gives for the client's own
/// `unavailable`, for [`BindReply::NoAnswer`] and for [`BindReply::UnofferedVersion`]. It is for the engineer who reads
/// a host's log, and holds nothing of a record, a request or an answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unanswered {
    /// How the request ended.
    pub end: UnansweredEnd,
    /// The lines the client read and discarded while the request was pending.
    pub discarded: Discarded,
}

/// The end of a request that got no answer of the gateway's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnansweredEnd {
    /// No answer that the client delivers came within the deadline and the grace, or within the caller's wait.
    NoAnswerInTime,
    /// The caller cancelled.
    Cancelled,
    /// The gateway's output ended, or a read or a write of the client failed, while the request was pending.
    GatewayEnded,
    /// The gateway had ended before the client took the request up.
    GatewayHadEnded,
    /// A Bind was bound to a version that it did not offer.
    UnofferedVersion,
}

/// Counts of the answer lines that the client read while one request was pending and did not deliver.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Discarded {
    /// Lines under the request's own id that do not decode as an answer to its operation: the gateway answered, and
    /// the line breaks the contract's shape, as one that lacks a required member does.
    pub own_undecodable: u32,
    /// Lines under the request's own id that decode and do not fit the request by the client rules.
    pub own_unfit: u32,
    /// Every other line: one under another request id or under none, and one that is no JSON object.
    pub other: u32,
}

impl std::fmt::Display for Unanswered {
    /// One sentence for a person: how the request ended, and what was discarded while it was pending.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self.end {
            UnansweredEnd::NoAnswerInTime => {
                "no answer within its deadline and the grace, or its wait"
            }
            UnansweredEnd::Cancelled => "cancelled by the caller",
            UnansweredEnd::GatewayEnded => "the gateway ended while it was pending",
            UnansweredEnd::GatewayHadEnded => "the gateway had ended before it was sent",
            UnansweredEnd::UnofferedVersion => {
                "the gateway bound a version that the Bind did not offer"
            }
        })?;
        let Discarded {
            own_undecodable,
            own_unfit,
            other,
        } = self.discarded;
        if own_undecodable > 0 {
            write!(
                f,
                "; {own_undecodable} line(s) under its request id did not decode as its answer and were discarded"
            )?;
        }
        if own_unfit > 0 {
            write!(
                f,
                "; {own_unfit} answer(s) under its request id did not fit the request and were discarded"
            )?;
        }
        if other > 0 {
            write!(f, "; {other} other line(s) were discarded")?;
        }
        Ok(())
    }
}

/// The reply to a Bind.
#[derive(Debug, Clone, PartialEq, Eq)]
#[must_use]
pub enum BindReply {
    /// The gateway's answer to this request, or the client's own `malformed_request` for a request the contract
    /// refuses, which the client never writes. A line that holds a string `refusal` is a refusal whatever else it
    /// holds, so an `unsupported_version` refusal can come with no `versions`: the line gave none in a form that
    /// decodes.
    Answer(BindAnswer),
    /// The gateway bound a version the Bind did not offer. The client takes no such binding and treats the
    /// gateway, which holds it, as ended. The build does not keep the contract's rule for `version`, so the same
    /// Bind to a new gateway of the same build meets the same reply, and how often to try again is the caller's.
    /// See the client rule on `version` in `docs/portable-contract.md` for the next Bind.
    UnofferedVersion,
    /// The gateway gave no answer that decodes within the caller's wait, the caller cancelled, or, while the Bind was
    /// pending, the gateway's output ended, a read or a write failed, or a thread of the client ended. The client
    /// treats the gateway as ended, so the caller starts a new gateway and binds again.
    NoAnswer,
    /// The gateway had ended before the client took the Bind up. A Bind pending when the gateway ends answers
    /// [`BindReply::NoAnswer`].
    Unavailable,
}

/// What the reader thread, the writer thread and a [`Canceller`] send to the client.
enum Event {
    /// An answer line of at most [`MAX_LINE_BYTES`] with its newline, or a last one with no newline at the end of
    /// the output.
    Line(Vec<u8>),
    /// The writer has written the line it took.
    Written,
    /// The gateway's output ended, a read or a write failed, or a thread of the client ended.
    End,
    /// A cancel, which the client reads in [`Client::answer`].
    Wake,
}

/// Cancels one request of its client, from any thread.
///
/// A canceller reaches one request: the first the client takes up after [`Client::canceller`] made it. A cancel
/// that comes before that request starts applies when it starts, and the request is never written; a cancel that
/// comes after it ended does nothing. So a cancel never reaches another request than the one it names.
#[derive(Debug, Clone)]
pub struct Canceller {
    /// The client's count of requests taken up at the one this canceller names.
    request: u64,
    cancelled: Arc<AtomicU64>,
    wake: SyncSender<Event>,
}

impl Canceller {
    /// Cancels the request this canceller names: it answers `unavailable`, a Bind [`BindReply::NoAnswer`], and an
    /// answer that comes after is dropped.
    pub fn cancel(&self) {
        self.cancelled.fetch_max(self.request, Ordering::SeqCst);
        // A full channel holds an event that the client reads next, and it checks the cancel then.
        let _ = self.wake.try_send(Event::Wake);
    }
}

/// A client of one gateway process, which pairs each answer with its request.
///
/// The client keeps the contract's reply rules, its rule for the end of the gateway's output and its rule on
/// lines it never writes. It sends one request at a time, as one line, under a request id of its own that no
/// other request of this process carries, and it sends no request twice. A request the contract refuses, a value
/// out of its range or a line over the bound, it answers `malformed_request` itself and never writes. It delivers
/// an answer only to the pending request whose id the answer carries, and only when the answer decodes, fits the
/// request by the client rules of `docs/portable-contract.md` and is neither late nor behind a cancel; every other
/// line is discarded and the pending request runs on. It takes a
/// binding only of a version its Bind offered: a Bind bound to another version answers
/// [`BindReply::UnofferedVersion`], and the client ends that gateway. Version 1 has no cancel message, so
/// cancelling ([`Canceller`]) is the client's own act: the provider stops its work at the deadline. When the
/// gateway's output ends, a pending Find, Read, `write`, `reach` or `end` answers `unavailable`, a pending Bind
/// [`BindReply::NoAnswer`],
/// and every later request answers `unavailable`. No line is written behind the latch, which the client's threads
/// set when they end and the client sets when it ends the gateway: the client reads the latch before it hands a
/// line to its writer, and a line handed over between that read and the latch's setting is dropped by the writer,
/// which reads the latch before each write; a write that had passed the writer's check before the latch was set is
/// in flight and may still reach the gateway, and an answer to a line already handed over is still delivered. The
/// caller keeps the other client rules: at most three follows of `changed` for one Read of its own, whatever keys
/// the answers name; no field of a later build that Bind did not list; and, where it kept a pair for a task that
/// starts again, a Read of that pair on the new binding before it uses the memory.
///
/// It keeps the contract's rule on held content too: a Read of what it holds is sent as any other, and none is
/// answered from content it holds. What a Read answered it holds, up to a bound, as [`Client::held`] states,
/// which gives it beside a later Find's result that names the same source, key and revision.
///
/// A host acts on [`Reply::Unavailable`] by asking [`Client::take_end`]: when it reports the end, the host starts
/// a new gateway and binds again, unless it asked for an `end` of the whole binding. When it reports none, the host
/// may resend later.
/// The next Bind follows the rule at [`BindReply::UnofferedVersion`].
///
/// The client works over any line reader and line writer. A reader thread and a writer thread move the lines,
/// since the standard library reads and writes a pipe with no timeout, so the deadline and a cancel bound every
/// wait of a call, its write among them. The writer writes one line at a time, and a call has two timed waits.
/// While its line waits behind an earlier unwritten one, the request's time counts from the call; a Find, a Read or a
/// `write` still waiting when it ends answers `unavailable` and is never written, and the gateway keeps serving, while a
/// Bind answers [`BindReply::NoAnswer`] and ends the gateway, as every Bind with no answer does, and a `reach` or an
/// `end` answers `unavailable` and ends it too. Once the line is handed to the writer, the request's whole time
/// counts again from the hand-off. Checking and
/// encoding the request count against the time from the call; decoding its answer and ending the gateway fall
/// outside both waits.
#[derive(Debug)]
pub struct Client {
    /// The writer thread's queue; `None` once the client treats the gateway as ended.
    lines: Option<SyncSender<Vec<u8>>>,
    events: Receiver<Event>,
    wake: SyncSender<Event>,
    /// How many requests this client has taken up; the count names each one.
    taken: u64,
    /// The count of the latest request a [`Canceller`] cancelled.
    cancelled: Arc<AtomicU64>,
    /// Whether the gateway is to be treated as ended: set by a thread of the client when it ends, ahead of the
    /// end it sends, by the reader when it reads a last line with no newline, ahead of that line, and by the client
    /// when it ends the gateway. The client reads it before it hands a line to the writer, the writer before each
    /// write, the reader before each line it starts to read, the reader's discard of a long line before its reads,
    /// and [`Client::held`] before it gives content.
    closed: Arc<AtomicBool>,
    /// Whether the writer holds a line it has not reported written.
    writing: bool,
    /// How long past its deadline a Find, a Read or a `write` still takes an answer: [`CLIENT_GRACE_MS`], which a test
    /// of this module may widen.
    grace: Duration,
    /// The clock the client reads: [`Instant::now`], which a test of this module may replace to hold the time.
    now: fn() -> Instant,
    child: Option<Child>,
    end_reported: bool,
    /// What the Reads sent since the latest Bind answered. [`Client::held`] gives none of it once `closed` is set; the
    /// client empties it when it ends the gateway, to free the text: at its next request or
    /// [`Client::take_end`], where the end comes between two.
    held: Held,
    /// The lines discarded while the request in hand is pending; [`Client::exchange`] starts it anew.
    discarded: Discarded,
    /// How the latest request ended, where the gateway's answer did not end it.
    unanswered: Option<Unanswered>,
}

/// How a request ended inside the client.
enum Outcome<T> {
    Answer(T),
    /// A Bind's answer bound a version the Bind did not offer.
    Unoffered,
    Late,
    Cancelled,
    /// The gateway ended while the request was pending.
    Ended,
    /// The gateway had ended before the client took the request up.
    Closed,
}

impl Client {
    /// A client that writes requests to `writer` and reads answers from `reader`, each on a thread of its own.
    /// The reader thread ends at the end of the output; the writer thread ends when the client treats the gateway
    /// as ended or is dropped, and closes `writer` then, unless a write is still blocked in it. Where the client ends
    /// the gateway, it closes `writer` and no more: a host that holds another handle of the gateway's input, or whose
    /// gateway does not read, ends the process itself.
    ///
    /// Neither the end nor a drop can release a thread blocked in a read of `reader` or a write of `writer`: that
    /// thread ends when the peer reads, writes or closes its side. With [`Client::spawn`] the kill of the child
    /// releases them once no other process holds the pipes' ends. When a thread fails to start, `new` returns the
    /// error: the writer starts first, idle, and leaves when the queue goes with the failed call.
    pub fn new<R, W>(reader: R, writer: W) -> std::io::Result<Self>
    where
        R: BufRead + Send + 'static,
        W: Write + Send + 'static,
    {
        // One slot each. The reader thread waits while the client is not reading, so at most two answer lines
        // wait: one in the slot and one in the reader thread.
        let (wake, events) = mpsc::sync_channel(1);
        let (lines, queue) = mpsc::sync_channel(1);
        let closed = Arc::new(AtomicBool::new(false));
        // Each guard is made inside its thread, so a closure that a failed spawn drops sends nothing.
        let (write_events, write_closed) = (wake.clone(), Arc::clone(&closed));
        thread::Builder::new()
            .name("portable-contract-writer".to_owned())
            .spawn(move || write_lines(writer, &queue, &EndOnExit(write_events, write_closed)))?;
        let (read_events, read_closed) = (wake.clone(), Arc::clone(&closed));
        thread::Builder::new()
            .name("portable-contract-reader".to_owned())
            .spawn(move || read_lines(reader, &EndOnExit(read_events, read_closed)))?;
        Ok(Self {
            lines: Some(lines),
            events,
            wake,
            taken: 0,
            cancelled: Arc::new(AtomicU64::new(0)),
            closed,
            writing: false,
            grace: Duration::from_millis(u64::from(CLIENT_GRACE_MS)),
            now: Instant::now,
            child: None,
            end_reported: false,
            held: Held::default(),
            discarded: Discarded::default(),
            unanswered: None,
        })
    }

    /// Starts `command` as the gateway, with its standard input and output piped to the client. The client kills
    /// the child, with no grace, when it treats the gateway as ended and when it is dropped, and reaps it on a
    /// thread of its own, so a child that dies only when it leaves an uninterruptible wait holds no caller. Where
    /// no such thread can start, the killed child stays unreaped until the host exits. The kill reaches the child
    /// alone, so `command` is the gateway itself or a launcher that executes it in its own place.
    ///
    /// Standard error stays as `command` sets it: inherited, null, a file, or the write end of a pipe the caller
    /// reads. [`Stdio::piped`] leaves the read end with the client, where nothing reads it: once that pipe is full, the
    /// release 1 gateway drops its further log lines and goes on answering, and a launcher that writes to standard
    /// error itself blocks.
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

    /// A canceller of the first request this client takes up after this call. It names a place in the client's
    /// sequence of requests, not a call: a canceller made for a call that is then never made names the next request
    /// instead, so a host makes a canceller right before the call it may cancel.
    pub fn canceller(&self) -> Canceller {
        Canceller {
            request: self.taken + 1,
            cancelled: Arc::clone(&self.cancelled),
            wake: self.wake.clone(),
        }
    }

    /// Sends a Bind under a request id of the client's own and waits for its answer at most `wait` from when it
    /// hands the line to its writer, since Bind carries no deadline. With no answer that decodes in that time it
    /// returns [`BindReply::NoAnswer`] and ends the gateway. A wait longer than the clock can count has no bound. A binding
    /// of a version the request's `versions` do not list is not taken: the call returns
    /// [`BindReply::UnofferedVersion`] and ends the gateway. Every call drops what the client held for
    /// [`Client::held`].
    pub fn bind(&mut self, mut request: BindRequest, wait: Duration) -> BindReply {
        next_request(&mut request.request_id);
        // The offer is checked against this request's own list, in `unoffered`, ahead of the typed decode.
        let request = Request::Bind(request);
        match self.exchange(&request, wait) {
            Outcome::Answer(answer) => BindReply::Answer(answer),
            Outcome::Late | Outcome::Cancelled | Outcome::Ended => {
                self.end_gateway();
                BindReply::NoAnswer
            }
            Outcome::Unoffered => {
                self.end_gateway();
                BindReply::UnofferedVersion
            }
            Outcome::Closed => BindReply::Unavailable,
        }
    }

    /// Sends a Find under a request id of the client's own and waits for its answer until its deadline and the
    /// grace, both counted from when the client hands the line to its writer. Every call decides anew what
    /// [`Client::held`] gives, also one that is refused, cancelled or never written. A found answer that reports a source
    /// `denied` withdraws what is held of that source.
    pub fn find(&mut self, mut request: FindRequest) -> Reply<FindAnswer> {
        next_request(&mut request.request_id);
        let wait = self.with_grace(request.deadline_ms);
        let reply = reply(self.exchange(&Request::Find(request), wait));
        self.held.name(&reply);
        reply
    }

    /// Sends a Read under a request id of the client's own and waits for its answer until its deadline and the
    /// grace, both counted from when the client hands the line to its writer. A Read of a pair the client holds is
    /// sent as any other; a `content` answer is kept for [`Client::held`], unless an `end` named its source or it is
    /// of `host_records`, within the bound it states. A `missing` withdraws what is held of the request's key in its
    /// source, and a `denied` what is held of its source, as [`Client::held`] says.
    pub fn read(&mut self, mut request: ReadRequest) -> Reply<ReadAnswer> {
        next_request(&mut request.request_id);
        let wait = self.with_grace(request.deadline_ms);
        let request = Request::Read(request);
        let reply = reply(self.exchange(&request, wait));
        if let Request::Read(request) = &request {
            self.held.keep(request, &reply);
        }
        reply
    }

    /// Sends a `write` of version 2 under a request id of the client's own, whatever the request holds there, and waits
    /// for its answer until its deadline and the grace, both counted from when the client hands the line to its writer.
    /// The host calls it on a binding of version 2 whose Bind listed `write` and the request's source, where the build's
    /// capability for that source lists `write`; the client does not check that.
    ///
    /// [`Reply::Unavailable`] leaves open whether the `write` took effect or still will, also behind a cancel. The caller
    /// settles one of `memory` by the same `write`, sent again in the same store and under the same workspace identity,
    /// principal and `write_id`, with any answer but `unavailable` and `denied`.
    ///
    /// An answer that says that the record is gone, `missing` or the `written` of a `retire`, withdraws what is held of the
    /// request's key in its source, as [`Client::held`] says.
    pub fn write(&mut self, mut request: WriteRequest) -> Reply<WriteAnswer> {
        next_request(&mut request.request_id);
        let wait = self.with_grace(request.deadline_ms);
        let request = Request::Write(request);
        let reply = reply(self.exchange(&request, wait));
        if let Request::Write(request) = &request {
            self.held.withdraw(request, &reply);
        }
        reply
    }

    /// Sends a `reach` of version 2 under a request id of the client's own and waits for its answer at most `wait`
    /// from when it hands the line to its writer, since a `reach` carries no deadline. The host calls it on a binding
    /// of version 2 whose Bind listed `reach`; the client does not check that.
    ///
    /// Where no answer that decodes comes in that time, or the caller cancelled, the host cannot tell whether the
    /// `reach` took effect: the client ends the gateway and returns [`Reply::Unavailable`]. It ends the gateway behind
    /// an outcome word it does not know as well, under which the host takes no alias as mapped. A `denied` and a
    /// refusal leave the binding as it stood.
    pub fn reach(&mut self, mut request: ReachRequest, wait: Duration) -> Reply<ReachAnswer> {
        next_request(&mut request.request_id);
        let reply = reply(self.exchange(&Request::Reach(request), wait));
        match &reply {
            Reply::Answer(ReachAnswer {
                body:
                    ReachBody::Refused { .. }
                    | ReachBody::Answered {
                        outcome: ReachOutcome::Reached | ReachOutcome::Denied,
                    },
                ..
            }) => {}
            Reply::Answer(ReachAnswer {
                body:
                    ReachBody::Answered {
                        outcome: ReachOutcome::Unrecognized,
                    },
                ..
            })
            | Reply::Unavailable => self.end_gateway(),
        }
        reply
    }

    /// Sends an `end` of version 2 under a request id of the client's own and waits for its answer at most `wait`
    /// from when it hands the line to its writer, since an `end` carries no deadline. The host calls it on a binding
    /// of version 2 whose Bind listed `end`; the client does not check that.
    ///
    /// Ahead of the line, the client drops what it holds under the request's source, or under every source where the
    /// request names none, and keeps nothing of it again before the next Bind: from the instant a host writes an
    /// `end` it takes no text of that source, and no answer lifts that. So [`Client::held`] gives nothing of an
    /// ended source from this call on, whatever the reply. Once more than sixteen names are ended on one binding, the
    /// client holds nothing of any source before the next Bind.
    ///
    /// Only the outcome `ended` tells the host that the source, or the binding, is ended. Behind every other reply
    /// the contract has the host end the gateway, and the client does: at a `denied`, at a refusal, which a build
    /// that serves no `end` gives and the client itself for a request that is out of the contract's bounds, at an
    /// outcome word it does not know, and where no answer comes within `wait` or the caller cancelled. The reply is
    /// then the gateway's answer, the client's own refusal, or [`Reply::Unavailable`].
    ///
    /// A `source` of `memory` or `host_records`, which the contract lets no `end` name, is refused ahead of all of
    /// this: the client answers `malformed_request` by itself, writes no line, drops nothing and leaves the gateway
    /// serving.
    pub fn end(&mut self, mut request: EndRequest, wait: Duration) -> Reply<EndAnswer> {
        next_request(&mut request.request_id);
        if let Some("memory" | HOST_RECORDS_SOURCE) = request.source.as_deref() {
            return reply(self.exchange(&Request::End(request), wait));
        }
        let reply = reply(self.exchange(&Request::End(request), wait));
        let ended = EndBody::Answered {
            outcome: EndOutcome::Ended,
        };
        if !matches!(&reply, Reply::Answer(EndAnswer { body, .. }) if *body == ended) {
            self.end_gateway();
        }
        reply
    }

    /// The content, source kind and lineage that a Read of this binding answered for the source, key and revision of
    /// `result`, with the label of `result`; it sends nothing. `None`, on which the caller reads, unless the client's
    /// latest Find came behind that Read, named the three with that label and reported the source `current`, whether
    /// `complete` or `partial`, and the gateway has not ended. A result kept from an earlier Find gets nothing where
    /// the latest one gave its pair another label; a label that a later Read answers changes nothing here. A result whose
    /// `provenance` is not what the Read answered gets nothing, nor does its pair where the latest Find's is not. A result of
    /// `host_records` is never held, and no Read serves it: the host rereads its own record.
    ///
    /// Held content says what the pair names and not that the pair is still current, so it confirms nothing where
    /// the caller's action for a word asks for a Read, and a later Read that answers `changed` does not
    /// withdraw it: it stands until the next Find, which decides anew. A pair the latest Find does not name stays held
    /// for a later one. What takes a record from the binding withdraws what is held of it at once: a Read of its key
    /// that answers `missing`, a [`Client::write`] that answers so or that retired it, a Read or a Find's report that
    /// answers `denied` for its source, and [`Client::end`] for its source. Such a `denied` does so whatever its cause: a
    /// request under a handle that names no binding is answered so too. Behind a `missing` or a `denied` the caller takes
    /// the action for that word, and reads on a `None` again once a later Find names the pair. The client holds at most 8
    /// MiB of text: a record that would pass the bound is not held, and what is held stays until the next Bind, an `end`,
    /// a `missing`, the `written` of a `retire` or a `denied` as above, or the gateway's end, or until a Read answers a
    /// held pair with another content, source kind, lineage, scope, author or applicability, which drops all of it and
    /// holds nothing more before the next Bind.
    #[must_use]
    pub fn held(&self, result: &FindResult) -> Option<HeldContent> {
        if self.closed.load(Ordering::SeqCst) {
            return None;
        }
        self.held.beside(result)
    }

    /// How the latest request of this client ended, where no answer of the gateway's ended it: `None` behind a
    /// request that the gateway answered or that the client refused itself as malformed, and before any request.
    /// It tells the client's own `unavailable` apart by its cause, with the count of the lines that the client
    /// discarded while the request was pending. The caller still acts on the reply as the contract's table gives;
    /// this is what a host writes to its own log beside it.
    pub fn unanswered(&self) -> Option<Unanswered> {
        self.unanswered
    }

    /// Reports the gateway's end once: `true` the first time it is called after the client came to treat the
    /// gateway as ended, by the end of its output, a failed read or write, a thread of the client that ended, a Bind
    /// that answered [`BindReply::NoAnswer`], a binding of a version its Bind did not offer, or a [`Client::reach`]
    /// or [`Client::end`] behind which the client ends the gateway, and `false` at every other call.
    #[must_use = "the end is reported once"]
    pub fn take_end(&mut self) -> bool {
        self.see_end();
        let ended = self.lines.is_none();
        let report = ended && !self.end_reported;
        self.end_reported = ended;
        report
    }

    /// Ends the gateway by closing its input, which lets the gateway finish the line it is processing and exit. For a
    /// child gateway, `close` polls for exit until the `wait` deadline. If the deadline exceeds `Instant`'s range,
    /// `close` waits for the exit indefinitely. If the child exits during the wait, `close` returns its exit status.
    /// If a wait call fails or `try_wait()` reports a running child at or after the deadline, `close` passes the
    /// child to `stop` and returns `None`. `close` also returns `None` for a client with no child.
    pub fn close(mut self, wait: Duration) -> Option<std::process::ExitStatus> {
        let child = self.child.take();
        // `end_gateway()` sets the latch, drops the writer's queue, and releases the event slot.
        self.end_gateway();
        let mut child = child?;
        let Some(until) = Instant::now().checked_add(wait) else {
            return match child.wait() {
                Ok(status) => Some(status),
                Err(_) => {
                    stop(Some(child));
                    None
                }
            };
        };
        loop {
            match child.try_wait() {
                Ok(Some(status)) => return Some(status),
                Ok(None) if Instant::now() < until => {
                    let left = until.saturating_duration_since(Instant::now());
                    thread::sleep(left.min(Duration::from_millis(1)));
                }
                Ok(None) | Err(_) => {
                    stop(Some(child));
                    return None;
                }
            }
        }
    }

    /// Refuses a request the contract refuses, else sends it and waits for its answer.
    fn exchange<T: Paired>(&mut self, request: &Request, wait: Duration) -> Outcome<T> {
        let called_at = (self.now)();
        self.see_end();
        // Behind the two readings, so that a line that waits behind an earlier one counts the drop in its wait.
        match request {
            Request::Bind(_) => self.held = Held::default(),
            Request::End(end) if request.in_range() => self.held.end(end.source.as_deref()),
            _ => {}
        }
        self.taken += 1;
        let taken = self.taken;
        self.discarded = Discarded::default();
        let mut outcome = if self.lines.is_none() {
            Outcome::Closed
        } else if self.is_cancelled(taken) {
            Outcome::Cancelled
        } else if let Some(line) = encode(request) {
            self.answer(taken, request, wait, line, called_at)
        } else {
            let request_id = Some(request.request_id().to_owned());
            Outcome::Answer(T::refused(request_id, Refusal::MalformedRequest, None))
        };
        // One place decides a cancel against an answer or an end met while the request was pending: a recorded
        // cancel wins over both, the client's own refusal among the answers. A gateway that had ended before the
        // request was taken up stays the answer.
        if self.is_cancelled(taken) && !matches!(outcome, Outcome::Late | Outcome::Closed) {
            outcome = Outcome::Cancelled;
        }
        let end = match &outcome {
            Outcome::Answer(_) => None,
            Outcome::Unoffered => Some(UnansweredEnd::UnofferedVersion),
            Outcome::Late => Some(UnansweredEnd::NoAnswerInTime),
            Outcome::Cancelled => Some(UnansweredEnd::Cancelled),
            Outcome::Ended => Some(UnansweredEnd::GatewayEnded),
            Outcome::Closed => Some(UnansweredEnd::GatewayHadEnded),
        };
        let discarded = self.discarded;
        self.unanswered = end.map(|end| Unanswered { end, discarded });
        outcome
    }

    fn is_cancelled(&self, taken: u64) -> bool {
        self.cancelled.load(Ordering::SeqCst) >= taken
    }

    /// Hands `line` to the writer once it holds no earlier line and the latch shows no end, then reads events until an answer to the request,
    /// a cancel, the end of the output, or `wait` from the hand-off. Every other line is discarded, an answer under
    /// the request's id that does not fit it among them. A line still
    /// held when `wait` from the call ends is never written, and no answer is taken for it. A wait longer than the
    /// clock can count has no bound. A line that binds a Bind to a version outside its offer
    /// ends the wait ahead of its typed decode, as [`unoffered`] reads it.
    fn answer<T: Paired>(
        &mut self,
        taken: u64,
        request: &Request,
        wait: Duration,
        line: Vec<u8>,
        called_at: Instant,
    ) -> Outcome<T> {
        let request_id = request.request_id();
        let offer = match request {
            Request::Bind(bind) => Some(bind.versions.as_slice()),
            Request::Find(_)
            | Request::Read(_)
            | Request::Reach(_)
            | Request::End(_)
            | Request::Write(_)
            | Request::Capture(_) => None,
        };
        let mut until = called_at.checked_add(wait);
        // Whether the line has to wait behind an earlier one, which its time from the call then bounds.
        let behind = self.writing;
        let mut held = Some(line);
        loop {
            if !self.writing
                && let Some(line) = held.take()
            {
                // A held line is written only inside its time from the call, and never behind a cancel.
                if self.is_cancelled(taken) {
                    return Outcome::Cancelled;
                }
                let handed_at = (self.now)();
                if behind && until.is_some_and(|until| handed_at >= until) {
                    return Outcome::Late;
                }
                // The latch shows an end the client has yet to read, and no line goes to the writer behind it.
                let handed = !self.closed.load(Ordering::SeqCst)
                    && self
                        .lines
                        .as_ref()
                        .is_some_and(|lines| lines.try_send(line).is_ok());
                if !handed {
                    self.end_gateway();
                    return Outcome::Ended;
                }
                self.writing = true;
                // The client's clock starts when it hands the line to its writer, ahead of the write.
                until = handed_at.checked_add(wait);
            }
            let event = match until.map(|until| until.checked_duration_since((self.now)())) {
                None => self
                    .events
                    .recv()
                    .map_err(|_| RecvTimeoutError::Disconnected),
                Some(Some(left)) => self.events.recv_timeout(left),
                Some(None) => Err(RecvTimeoutError::Timeout),
            };
            let answer = match event {
                // A line read once `until` has passed came late, however promptly the read returned it.
                Ok(Event::Line(_)) if until.is_some_and(|until| (self.now)() >= until) => {
                    return Outcome::Late;
                }
                Ok(Event::Line(answer)) => Some(answer),
                Ok(Event::Written) => {
                    self.writing = false;
                    None
                }
                Ok(Event::Wake) => None,
                // `answer` runs only before `end_gateway`, while the receiver it reads has its senders, so `Disconnected`
                // does not come; it reads as the end all the same.
                Ok(Event::End) | Err(RecvTimeoutError::Disconnected) => {
                    self.end_gateway();
                    return Outcome::Ended;
                }
                Err(RecvTimeoutError::Timeout) => return Outcome::Late,
            };
            // Checked after each read, so an answer read behind a cancel is dropped.
            if self.is_cancelled(taken) {
                return Outcome::Cancelled;
            }
            // An answer pairs only with a request whose line the writer has taken.
            if held.is_none()
                && let Some(answer) = answer
            {
                if offer.is_some_and(|offer| unoffered(&answer, request_id, offer)) {
                    return Outcome::Unoffered;
                }
                match decode_noted::<T>(&answer) {
                    Some((answer, _)) if answer.request_id() != Some(request_id) => {
                        self.discarded.other = self.discarded.other.saturating_add(1);
                    }
                    Some((answer, unsearched)) if answer.fits(request, unsearched) => {
                        return Outcome::Answer(answer);
                    }
                    Some(_) => {
                        self.discarded.own_unfit = self.discarded.own_unfit.saturating_add(1);
                    }
                    None if carries(&answer, request_id) => {
                        self.discarded.own_undecodable =
                            self.discarded.own_undecodable.saturating_add(1);
                    }
                    None => self.discarded.other = self.discarded.other.saturating_add(1),
                }
            }
        }
    }

    /// Reads the events that wait while no request is pending, and the latch the client's threads set when they
    /// end, so that an end or a finished write is seen; the waiting lines are discarded.
    fn see_end(&mut self) {
        self.drain();
        if self.closed.load(Ordering::SeqCst) {
            self.end_gateway();
        }
    }

    /// Reads the events that wait while no request is pending, so that an end or a finished write among them is
    /// seen, and discards their lines.
    fn drain(&mut self) {
        for _ in 0..DRAIN_EVENTS {
            match self.events.try_recv() {
                Ok(Event::End) => self.end_gateway(),
                Ok(Event::Written) => self.writing = false,
                Ok(Event::Line(_) | Event::Wake) => {}
                Err(_) => break,
            }
        }
    }

    /// Treats the gateway as ended: the latch is set ahead of the close of the writer's queue, so the writer writes
    /// no line it takes behind it, the writer thread closes the gateway's input, a thread blocked on the full event
    /// slot is released, what the client held for the binding is dropped, and a child gateway is killed.
    fn end_gateway(&mut self) {
        self.closed.store(true, Ordering::SeqCst);
        self.lines = None;
        // The stand-in receiver has no sender, so a later read reports `Disconnected` and `drain` stops at once.
        self.events = mpsc::sync_channel(0).1;
        self.held = Held::default();
        stop(self.child.take());
    }

    fn with_grace(&self, deadline_ms: u32) -> Duration {
        Duration::from_millis(u64::from(deadline_ms)) + self.grace
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.end_gateway();
    }
}

/// Kills a child gateway, and reaps it on a thread of its own: a child in an uninterruptible wait dies only when it
/// leaves the wait. Where that thread cannot start, the child stays unreaped until the host exits.
fn stop(child: Option<Child>) {
    if let Some(mut child) = child {
        let _ = child.kill();
        let _ = thread::Builder::new()
            .name("portable-contract-reaper".to_owned())
            .spawn(move || {
                let _ = child.wait();
            });
    }
}

/// Sets `request_id` to the next request id of this process.
fn next_request(request_id: &mut String) {
    let number = NEXT_REQUEST.fetch_add(1, Ordering::Relaxed);
    *request_id = format!("c{number}");
}

fn reply<T>(outcome: Outcome<T>) -> Reply<T> {
    match outcome {
        Outcome::Answer(answer) => Reply::Answer(answer),
        Outcome::Unoffered
        | Outcome::Late
        | Outcome::Cancelled
        | Outcome::Ended
        | Outcome::Closed => Reply::Unavailable,
    }
}

/// Whether `line` is an object that holds the request id `request_id`, read under the decoder's framing and its rule on
/// a member that appears twice; a line that is no such object carries none.
fn carries(line: &[u8], request_id: &str) -> bool {
    let Some(mut line) = text(line).map(Reader::new) else {
        return false;
    };
    let mut id = None;
    let read = line.object(&["request_id"], |line, _| {
        id = line.string()?;
        Some(())
    });
    let mut spelled = [0; REQUEST_ID_BYTES.1];
    read.is_some() && line.ended() && id.is_some_and(|id| id.word(&mut spelled) == request_id)
}

/// Whether `line` binds the Bind `request_id` to a version `offer` does not list, read from the members that
/// keep their meaning in every version ahead of the rest of the line, under the decoder's framing and its rule on
/// a member that appears twice: a line under `request_id` that holds no `refusal` and a whole number `version`
/// outside `offer`. A line that holds `refusal` is a refusal whatever version stands beside it, and every other
/// line is left to the typed decode.
fn unoffered(line: &[u8], request_id: &str, offer: &[u32]) -> bool {
    let Some(mut line) = text(line).map(Reader::new) else {
        return false;
    };
    let (mut id, mut version) = (None, None);
    // The members of a Bind's answer that keep their names, types and meanings in every version.
    let read = line.object(&["request_id", "version", "refusal"], |line, member| {
        match member {
            0 => id = line.string()?,
            1 => version = line.raw()?.parse::<u64>().ok(),
            _ => return None,
        }
        Some(())
    });
    // No request id is longer than the buffer, so one that decodes to more bytes is another one's.
    let mut spelled = [0; REQUEST_ID_BYTES.1];
    read.is_some()
        && line.ended()
        && id.is_some_and(|id| id.word(&mut spelled) == request_id)
        && version
            .is_some_and(|version| !offer.iter().any(|&offered| u64::from(offered) == version))
}

/// The line of a request within its ranges and the line bound, with its newline; `None` for a request the
/// contract refuses. The ranges are checked on the typed request before it is encoded, and the encoding stops at
/// the bound.
fn encode(request: &Request) -> Option<Vec<u8>> {
    if !request.in_range() {
        return None;
    }
    let mut line = Bounded(Vec::with_capacity(128));
    serde_json::to_writer(&mut line, request).ok()?;
    let mut line = line.0;
    line.push(b'\n');
    Some(line)
}

/// A request line under encoding, refused once it would pass the line bound with its newline.
struct Bounded(Vec<u8>);

impl Write for Bounded {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        if self.0.len() + bytes.len() >= MAX_LINE_BYTES {
            return Err(std::io::Error::other("the line passes the bound"));
        }
        self.0.extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Sets the client's latch and sends [`Event::End`] when a thread of the client ends, a panic among the ways. The
/// latch comes first, so a request that starts while the end waits behind a full slot sees it.
struct EndOnExit(SyncSender<Event>, Arc<AtomicBool>);

impl Drop for EndOnExit {
    fn drop(&mut self) {
        self.1.store(true, Ordering::SeqCst);
        let _ = self.0.send(Event::End);
    }
}

/// Sends each line of `reader` that holds at most [`MAX_LINE_BYTES`] with its newline, and a last line that holds
/// no newline under the same bound, until the end of the output or a read error; the latch is set before that last
/// line is sent. The rest of a longer line is discarded unkept, and the discard stops when the client has ended.
/// Each new line's read starts only while the latch shows no end.
fn read_lines<R: BufRead>(mut reader: R, events: &EndOnExit) {
    let bound = u64::try_from(MAX_LINE_BYTES).unwrap_or(u64::MAX);
    loop {
        if events.1.load(Ordering::SeqCst) {
            return;
        }
        let mut line = Vec::new();
        match reader.by_ref().take(bound).read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) if line.len() == MAX_LINE_BYTES && !line.ends_with(b"\n") => {
                drop(line);
                if !discard_line(&mut reader, &events.1) {
                    return;
                }
            }
            // A line, or the last one with no newline at the end of the output, which the decoder reads alike.
            Ok(_) => {
                let last = !line.ends_with(b"\n");
                // The reader knows the output has ended once it reads such a line, so the latch shows that end
                // before the line waits on the slot, and the end still comes behind the line.
                if last {
                    events.1.store(true, Ordering::SeqCst);
                }
                if events.0.send(Event::Line(line)).is_err() || last {
                    return;
                }
            }
        }
    }
}

/// Discards `reader` through its next newline; `false` at the end of the output, a read error, or the client's end,
/// which it reads before each read and behind the read that ends the line.
fn discard_line<R: BufRead>(reader: &mut R, closed: &AtomicBool) -> bool {
    loop {
        if closed.load(Ordering::SeqCst) {
            return false;
        }
        let (seen, found) = match reader.fill_buf() {
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Ok([]) | Err(_) => return false,
            Ok(bytes) => match bytes.iter().position(|&byte| byte == b'\n') {
                Some(at) => (at + 1, true),
                None => (bytes.len(), false),
            },
        };
        reader.consume(seen);
        if found {
            return !closed.load(Ordering::SeqCst);
        }
    }
}

/// Writes each queued line and reports it written, until the client drops the queue, the latch shows the end or a
/// write fails; a line taken once the latch is set is not written. `writer` is closed when this returns, ahead of
/// the end the guard reports.
fn write_lines<W: Write>(mut writer: W, queue: &Receiver<Vec<u8>>, events: &EndOnExit) {
    for line in queue {
        if events.1.load(Ordering::SeqCst) {
            return;
        }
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

    /// Whether the answer fits `request`, by the client rule in `docs/portable-contract.md` that holds an answer to
    /// the request whose id it carries; `unsearched` is what [`decode_noted`] gives beside the answer. A Bind's
    /// answer always does: of the members that rest on its request, [`unoffered`] reads `version`, and no client rule
    /// compares `scope` with what the Bind named.
    fn fits(&self, request: &Request, unsearched: u32) -> bool;
}

impl Paired for BindAnswer {
    fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    fn fits(&self, _: &Request, _: u32) -> bool {
        true
    }
}

impl Paired for FindAnswer {
    fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    fn fits(&self, request: &Request, unsearched: u32) -> bool {
        let (Request::Find(find), FindBody::Found { results, sources }) = (request, &self.body)
        else {
            return true;
        };
        // The reports name the request's sources in its order, as the comparison below holds, so a source's place
        // among them is its report's.
        let searched = |result: &FindResult| {
            let place = find
                .sources
                .iter()
                .position(|source| *source == result.source);
            place.is_some_and(|place| unsearched & 1 << place == 0)
        };
        let repeated = |(at, result): (usize, &FindResult)| {
            let mut ahead = results[..at].iter();
            ahead.any(|other| (&other.source, &other.key) == (&result.source, &result.key))
        };
        results.len() <= find.limit as usize
            && sources
                .iter()
                .map(|report| &report.source)
                .eq(&find.sources)
            && results.iter().all(searched)
            && !results.iter().enumerate().any(repeated)
    }
}

impl Paired for ReadAnswer {
    fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    fn fits(&self, request: &Request, _: u32) -> bool {
        let (Request::Read(read), ReadBody::Answered(outcome)) = (request, &self.body) else {
            return true;
        };
        match outcome {
            ReadOutcome::Content { revision, .. } => *revision == read.revision,
            ReadOutcome::Changed { key, revision } => {
                (key, *revision) != (&read.key, read.revision)
            }
            _ => true,
        }
    }
}

impl Paired for WriteAnswer {
    fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    fn fits(&self, request: &Request, _: u32) -> bool {
        let Request::Write(WriteRequest { source, form, .. }) = request else {
            return true;
        };
        match &self.body {
            WriteBody::Answered(WriteOutcome::Written { key, revision }) => match form {
                WriteForm::Put(_) => true,
                WriteForm::Correct(it) => *key == it.key && *revision != it.revision,
                WriteForm::Retire(_) | WriteForm::Refer(_) => form.pair() == Some((key, *revision)),
            },
            WriteBody::Answered(WriteOutcome::Changed { key, revision }) => {
                match (source.as_str(), form) {
                    ("memory", WriteForm::Correct(_) | WriteForm::Retire(_)) => {
                        form.pair() != Some((key, *revision))
                    }
                    (HOST_REFERENCES_SOURCE, WriteForm::Retire(it)) => {
                        *key == it.key && *revision != it.revision
                    }
                    (HOST_REFERENCES_SOURCE, WriteForm::Refer(it)) => *key == it.key,
                    _ => false,
                }
            }
            WriteBody::Answered(WriteOutcome::Missing) => form.pair().is_some(),
            WriteBody::Refused {
                refusal: Refusal::RecordProtected,
            } => matches!(form, WriteForm::Correct(_) | WriteForm::Retire(_)),
            _ => true,
        }
    }
}

impl Paired for ReachAnswer {
    fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    fn fits(&self, _: &Request, _: u32) -> bool {
        true
    }
}

impl Paired for EndAnswer {
    fn request_id(&self) -> Option<&str> {
        self.request_id.as_deref()
    }

    fn fits(&self, _: &Request, _: u32) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ReferForm, RetireForm, WriteForm, WriteRequest};

    /// A `refer` built in Rust, which no decoder has counted, is in range with 16 fields and out of it with 17, at no bytes.
    #[test]
    fn a_refer_of_a_seventeenth_field_is_out_of_range_ahead_of_its_line() {
        for (count, is_in_range) in [(16, true), (17, false)] {
            let request = Request::Write(WriteRequest {
                request_id: "w".into(),
                handle: "h".into(),
                source: "host_references".into(),
                write_id: "a-lamp".into(),
                deadline_ms: 1000,
                form: WriteForm::Refer(ReferForm {
                    key: "k".into(),
                    revision: 7,
                    order: 1,
                    fields: vec![String::new(); count],
                }),
            });
            assert_eq!(request.in_range(), is_in_range, "{count}");
        }
    }

    /// The reader sends no line longer than the bound, and reads on after the newline of a longer one.
    #[test]
    fn the_reader_sends_no_line_over_the_bound_and_resumes_after_its_newline() {
        let mut input = vec![b'x'; MAX_LINE_BYTES];
        input.extend_from_slice(b"x\nshort\n");
        let (sender, events) = mpsc::sync_channel(4);
        let guard = EndOnExit(sender, Arc::new(AtomicBool::new(false)));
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

    /// A source that serves its chunks one at a time, sets the latch while it serves its second chunk, and counts the
    /// reads that start once the latch is set. The discard tests make the second chunk a part of the long first
    /// line or its end.
    struct LatchOnLineEnd {
        chunks: std::collections::VecDeque<Vec<u8>>,
        served: usize,
        closed: Arc<AtomicBool>,
        behind_latch: usize,
    }

    impl Read for LatchOnLineEnd {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            let bytes = self.fill_buf()?;
            let count = bytes.len().min(buffer.len());
            buffer[..count].copy_from_slice(&bytes[..count]);
            self.consume(count);
            Ok(count)
        }
    }

    impl BufRead for LatchOnLineEnd {
        fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
            if self.closed.load(Ordering::SeqCst) {
                self.behind_latch += 1;
            }
            if self.chunks.front().is_some_and(Vec::is_empty) {
                self.chunks.pop_front();
                self.served += 1;
            }
            if self.served == 1 {
                self.closed.store(true, Ordering::SeqCst);
            }
            Ok(self.chunks.front().map_or(&[], Vec::as_slice))
        }

        fn consume(&mut self, count: usize) {
            if let Some(chunk) = self.chunks.front_mut() {
                chunk.drain(..count);
            }
        }
    }

    /// The discard of a long line reads the latch behind the read that brings the line's end, so a client that
    /// ended during that read leaves the reader no further read.
    #[test]
    fn the_discard_reads_no_more_behind_a_latch_set_while_it_reads_the_line_s_end() {
        let closed = Arc::new(AtomicBool::new(false));
        let mut source = LatchOnLineEnd {
            chunks: [
                vec![b'x'; MAX_LINE_BYTES],
                b"x\n".to_vec(),
                b"next\n".to_vec(),
            ]
            .into(),
            served: 0,
            closed: Arc::clone(&closed),
            behind_latch: 0,
        };
        let (sender, events) = mpsc::sync_channel(4);
        read_lines(&mut source, &EndOnExit(sender, closed));
        assert_eq!(source.behind_latch, 0, "no read started behind the latch");
        assert!(matches!(events.try_recv(), Ok(Event::End)));
    }

    /// The discard of a long line reads the latch before each read, so a client that ended while the discard read a
    /// part of the line short of its end leaves the reader no further read.
    #[test]
    fn the_discard_reads_no_more_behind_a_latch_set_inside_the_line() {
        // If the latch closes during the bounded read, `discard_line` must check it before its first read.
        for lead in [vec![], vec![Vec::new()]] {
            let closed = Arc::new(AtomicBool::new(false));
            let mut source = LatchOnLineEnd {
                chunks: lead
                    .into_iter()
                    .chain([
                        vec![b'x'; MAX_LINE_BYTES],
                        b"x".to_vec(),
                        b"x\n".to_vec(),
                        b"next\n".to_vec(),
                    ])
                    .collect(),
                served: 0,
                closed: Arc::clone(&closed),
                behind_latch: 0,
            };
            let (sender, events) = mpsc::sync_channel(4);
            read_lines(&mut source, &EndOnExit(sender, closed));
            assert_eq!(source.behind_latch, 0, "no read started behind the latch");
            assert!(matches!(events.try_recv(), Ok(Event::End)));
            // The control: the source counts a read that does start behind the latch.
            source.fill_buf().unwrap();
            assert_eq!(source.behind_latch, 1);
        }
    }

    /// Called alone, the discard reports an end that was latched during the read that ends the line. `read_lines`
    /// reads the latch ahead of its next line, so through it a discard without that check ends the same way. The
    /// line of one chunk is the control: no latch is set, and the discard reports a line to go on from.
    #[test]
    fn the_discard_alone_reports_an_end_latched_during_the_read_that_ends_the_line() {
        for (chunks, goes_on) in [(vec!["x", "x\n"], false), (vec!["x\n"], true)] {
            let closed = Arc::new(AtomicBool::new(false));
            let mut source = LatchOnLineEnd {
                chunks: chunks.into_iter().map(Vec::from).collect(),
                served: 0,
                closed: Arc::clone(&closed),
                behind_latch: 0,
            };
            assert_eq!(discard_line(&mut source, &closed), goes_on);
        }
    }

    /// A reader that finds the latch set starts no read of a new line, so it sends no line and ends.
    #[test]
    fn the_reader_starts_no_line_behind_the_latch() {
        let closed = Arc::new(AtomicBool::new(true));
        let mut source = LatchOnLineEnd {
            chunks: [b"next\n".to_vec()].into(),
            served: 0,
            closed: Arc::clone(&closed),
            behind_latch: 0,
        };
        let (sender, events) = mpsc::sync_channel(4);
        read_lines(&mut source, &EndOnExit(sender, closed));
        assert_eq!(source.behind_latch, 0, "no read started behind the latch");
        assert!(matches!(events.try_recv(), Ok(Event::End)));
    }

    /// A client over channels the test holds, with no request taken up yet and the writer busy or not.
    fn bare_client(writing: bool) -> (Client, SyncSender<Event>, Receiver<Vec<u8>>) {
        let (wake, events) = mpsc::sync_channel(1);
        let (lines, queue) = mpsc::sync_channel(1);
        let client = Client {
            lines: Some(lines),
            events,
            wake: wake.clone(),
            taken: 0,
            cancelled: Arc::new(AtomicU64::new(0)),
            closed: Arc::new(AtomicBool::new(false)),
            writing,
            grace: Duration::from_millis(u64::from(CLIENT_GRACE_MS)),
            now: Instant::now,
            child: None,
            end_reported: false,
            held: Held::default(),
            discarded: Discarded::default(),
            unanswered: None,
        };
        (client, wake, queue)
    }

    /// A line that answers a request whose own line still waits behind an earlier one is not taken: the gateway
    /// never saw that request.
    #[test]
    fn no_answer_pairs_with_a_request_whose_line_was_never_handed_over() {
        let (mut client, wake, queue) = bare_client(true);
        wake.send(Event::Line(
            b"{\"request_id\":\"c7\",\"outcome\":\"missing\"}\n".to_vec(),
        ))
        .unwrap();
        let outcome = client.answer::<ReadAnswer>(
            1,
            &read_request(5000),
            Duration::from_millis(200),
            b"x\n".to_vec(),
            Instant::now(),
        );
        assert!(matches!(outcome, Outcome::Late));
        assert!(
            queue.try_recv().is_err(),
            "the held line was never handed over"
        );
    }

    /// A write the writer reports while no request is pending frees the writer for the next line.
    #[test]
    fn a_write_reported_while_idle_frees_the_writer() {
        let (mut client, wake, _queue) = bare_client(true);
        wake.send(Event::Written).unwrap();
        client.drain();
        assert!(!client.writing);
    }

    /// An end that waits unread when a request starts is read first, and the request's line is never handed over.
    #[test]
    fn a_request_reads_a_waiting_end_before_it_hands_over_its_line() {
        let (mut client, wake, queue) = bare_client(false);
        wake.send(Event::End).unwrap();
        let request = Request::Read(ReadRequest {
            request_id: "c7".to_owned(),
            handle: "h-1".to_owned(),
            source: "memory".to_owned(),
            key: "k-1".to_owned(),
            revision: 4,
            deadline_ms: 5000,
        });
        let outcome = client.exchange::<ReadAnswer>(&request, Duration::from_secs(5));
        assert!(matches!(outcome, Outcome::Closed));
        assert!(queue.try_recv().is_err(), "no line was handed over");
    }

    /// With a grace of seconds, which a test alone sets, an answer well behind the deadline is delivered; the
    /// contract's grace of 250 ms would leave a loaded machine too little slack to show it.
    #[test]
    fn an_answer_behind_the_deadline_but_inside_the_grace_is_delivered() {
        let (requests, to_peer) = std::io::pipe().unwrap();
        let (from_peer, mut answers) = std::io::pipe().unwrap();
        let peer = thread::spawn(move || {
            let mut line = Vec::new();
            BufReader::new(requests)
                .read_until(b'\n', &mut line)
                .unwrap();
            let id = crate::decode_request(&line)
                .unwrap()
                .request_id()
                .to_owned();
            // One second behind the deadline of 50 ms, and four inside the grace.
            thread::sleep(Duration::from_millis(1050));
            let answer = format!("{{\"request_id\":\"{id}\",\"outcome\":\"missing\"}}\n");
            answers.write_all(answer.as_bytes()).unwrap();
            answers
        });
        let mut client = Client::new(BufReader::new(from_peer), to_peer).unwrap();
        client.grace = Duration::from_secs(5);
        let reply = client.read(ReadRequest {
            request_id: String::new(),
            handle: "h-1".to_owned(),
            source: "memory".to_owned(),
            key: "k-1".to_owned(),
            revision: 4,
            deadline_ms: 50,
        });
        assert!(matches!(
            reply,
            Reply::Answer(ReadAnswer {
                body: crate::ReadBody::Answered(crate::ReadOutcome::Missing),
                ..
            })
        ));
        drop(peer.join().unwrap());
    }

    /// A Read of request id `c7` with a deadline.
    fn read_request(deadline_ms: u32) -> Request {
        Request::Read(ReadRequest {
            request_id: "c7".to_owned(),
            handle: "h-1".to_owned(),
            source: "memory".to_owned(),
            key: "k-1".to_owned(),
            revision: 4,
            deadline_ms,
        })
    }

    fn line(answer: &str) -> Event {
        Event::Line(format!("{answer}\n").into_bytes())
    }

    /// A line with no wait, on a writer that holds no earlier line, is handed over all the same.
    #[test]
    fn a_line_with_no_wait_on_an_idle_writer_is_handed_over() {
        let (mut client, _wake, queue) = bare_client(false);
        let outcome = client.answer::<ReadAnswer>(
            1,
            &read_request(5000),
            Duration::ZERO,
            b"x\n".to_vec(),
            Instant::now(),
        );
        assert!(matches!(outcome, Outcome::Late));
        assert_eq!(queue.try_recv().unwrap(), b"x\n");
    }

    /// A cancel whose wake finds the one slot full ends the wait at the next event, of whatever kind.
    #[test]
    fn a_cancel_whose_wake_finds_the_slot_full_ends_the_wait_at_the_next_event() {
        let (mut client, wake, queue) = bare_client(true);
        wake.send(line(r#"{"request_id":"c9","outcome":"missing"}"#))
            .unwrap();
        // The cancel runs on a thread of its own, so one that waited on the full slot fails the test, not hangs it.
        let canceller = client.canceller();
        let (done, cancelled) = mpsc::channel();
        thread::spawn(move || {
            canceller.cancel();
            let _ = done.send(());
        });
        cancelled
            .recv_timeout(Duration::from_secs(5))
            .expect("a cancel returns while the slot is full");
        let outcome = client.answer::<ReadAnswer>(
            1,
            &read_request(5000),
            Duration::from_secs(2),
            b"x\n".to_vec(),
            Instant::now(),
        );
        assert!(matches!(outcome, Outcome::Cancelled));
        assert!(
            queue.try_recv().is_err(),
            "the cancelled line was not handed over"
        );
    }

    /// `answer` checks for cancellation before handing the request line to the writer. If the caller cancels before
    /// the call, `answer` reports cancellation, the writer's queue stays empty, and the gateway keeps serving.
    #[test]
    fn a_request_cancelled_before_its_hand_off_hands_nothing_to_the_writer() {
        let (mut client, _wake, queue) = bare_client(false);
        client.canceller().cancel();
        let outcome = client.answer::<ReadAnswer>(
            1,
            &read_request(5000),
            Duration::from_secs(5),
            b"x\n".to_vec(),
            Instant::now(),
        );
        assert!(matches!(outcome, Outcome::Cancelled));
        assert!(
            matches!(queue.try_recv(), Err(mpsc::TryRecvError::Empty)),
            "the cancelled line was not handed over"
        );
        assert!(
            !client.take_end(),
            "a cancelled Read leaves the gateway serving"
        );
    }

    /// A finished request's canceller, fired while a later request waits, leaves that request to its answer.
    #[test]
    fn a_stale_cancel_while_a_later_request_waits_leaves_it_its_answer() {
        let (mut client, wake, _queue) = bare_client(false);
        let stale = client.canceller();
        let sender = wake.clone();
        // The finished request's canceller fires while the later request is pending, then its answer comes.
        let answering = thread::spawn(move || {
            thread::sleep(Duration::from_millis(30));
            stale.cancel();
            thread::sleep(Duration::from_millis(30));
            sender
                .send(line(r#"{"request_id":"c7","outcome":"missing"}"#))
                .unwrap();
        });
        let outcome = client.answer::<ReadAnswer>(
            2,
            &read_request(5000),
            Duration::from_secs(5),
            b"x\n".to_vec(),
            Instant::now(),
        );
        assert!(matches!(outcome, Outcome::Answer(_)));
        answering.join().unwrap();
    }

    thread_local! {
        /// Where the reporting clock sends each of its readings.
        static READINGS: std::cell::RefCell<Option<mpsc::Sender<()>>> = const { std::cell::RefCell::new(None) };
    }

    /// The real clock, which reports each reading on the thread that reads it.
    fn reporting_clock() -> Instant {
        READINGS.with(|readings| {
            if let Some(readings) = readings.borrow().as_ref() {
                let _ = readings.send(());
            }
        });
        Instant::now()
    }

    /// A cancel recorded for a request wins over an end the request meets, at the one place that decides.
    #[test]
    fn a_cancel_wins_over_an_end_and_the_end_is_kept() {
        let (mut client, wake, queue) = bare_client(true);
        let cancelled = Arc::clone(&client.cancelled);
        let (report, readings) = mpsc::channel();
        READINGS.with(|readings| *readings.borrow_mut() = Some(report));
        client.now = reporting_clock;
        // The client reads its clock at the call and, its line held behind the busy writer, right before it waits
        // for the next event: past the checks of a cancel at the request's start. Then a cancel is recorded with
        // no wake, and the end comes.
        let ending = thread::spawn(move || {
            for _ in 0..2 {
                readings
                    .recv_timeout(Duration::from_secs(5))
                    .expect("the client reads its clock twice");
            }
            cancelled.store(1, Ordering::SeqCst);
            wake.send(Event::End).unwrap();
        });
        let outcome = client.exchange::<ReadAnswer>(&read_request(5000), Duration::from_secs(5));
        ending.join().unwrap();
        assert!(matches!(outcome, Outcome::Cancelled));
        assert!(client.take_end());
        assert!(!client.take_end());
        assert!(queue.try_recv().is_err());
    }

    /// A request taken up after the end answers that the gateway had ended, a recorded cancel or not.
    #[test]
    fn a_request_after_the_end_answers_closed_even_when_cancelled() {
        let (mut client, wake, _queue) = bare_client(false);
        wake.send(Event::End).unwrap();
        client.canceller().cancel();
        let outcome = client.exchange::<ReadAnswer>(&read_request(5000), Duration::from_secs(5));
        assert!(matches!(outcome, Outcome::Closed));
    }

    /// Ending the client releases a thread blocked on the full event slot.
    #[test]
    fn the_end_releases_a_thread_blocked_on_the_full_slot() {
        let (mut client, wake, _queue) = bare_client(false);
        wake.send(Event::Wake).unwrap();
        // The blocked thread reports through a channel, so a send that stays blocked fails the test, not hangs it.
        let (done, released) = mpsc::channel();
        thread::spawn(move || {
            let _ = done.send(wake.send(Event::Wake).is_err());
        });
        thread::sleep(Duration::from_millis(50));
        client.end_gateway();
        assert_eq!(
            released.recv_timeout(Duration::from_secs(5)),
            Ok(true),
            "the blocked send failed once the client ended"
        );
    }

    /// A thread that ends sets the latch before it sends its end, so the latch shows while the end still waits
    /// behind the full slot.
    #[test]
    fn a_thread_s_end_sets_the_latch_before_it_waits_on_the_full_slot() {
        let (sender, events) = mpsc::sync_channel(1);
        sender.send(Event::Wake).unwrap();
        let closed = Arc::new(AtomicBool::new(false));
        let guard = EndOnExit(sender, Arc::clone(&closed));
        let ending = thread::spawn(move || drop(guard));
        let waited = Instant::now();
        while !closed.load(Ordering::SeqCst) {
            assert!(
                waited.elapsed() < Duration::from_secs(5),
                "the latch is set while the end waits"
            );
            thread::sleep(Duration::from_millis(1));
        }
        // The slot was full all along, so the end comes behind the event that filled it.
        assert!(matches!(events.recv(), Ok(Event::Wake)));
        assert!(matches!(events.recv(), Ok(Event::End)));
        ending.join().unwrap();
    }

    thread_local! {
        /// The held clock: an instant, and how many more readings give it before the clock jumps.
        static HELD: std::cell::Cell<Option<(Instant, u32)>> = const { std::cell::Cell::new(None) };
        /// How far the clock jumps.
        static JUMP: std::cell::Cell<Duration> = const { std::cell::Cell::new(Duration::from_secs(10)) };
    }

    /// A clock that stands still for the readings its test allows and then stands on by its jump, ten seconds where the
    /// test sets no other, as the real one does for a thread that loses the processor between two readings.
    fn held_clock() -> Instant {
        HELD.with(|held| {
            let (at, readings) = held.get().expect("the test holds the clock");
            match readings.checked_sub(1) {
                Some(left) => {
                    held.set(Some((at, left)));
                    at
                }
                None => at + JUMP.get(),
            }
        })
    }

    /// Holds the client's clock at an instant for `readings` readings, and returns the instant.
    fn hold_clock(client: &mut Client, readings: u32) -> Instant {
        let at = Instant::now();
        HELD.with(|held| held.set(Some((at, readings))));
        client.now = held_clock;
        at
    }

    /// A line read once the wait has passed is late, however promptly the read returned it. The clock stands still
    /// for the hand-off and the time left; with a third reading at the same instant the line is in time and is
    /// the answer, and with the jump before that reading it is late.
    #[test]
    fn a_line_read_once_its_wait_has_passed_is_late() {
        for (readings, late) in [(3, false), (2, true)] {
            let (mut client, wake, queue) = bare_client(false);
            wake.send(line(r#"{"request_id":"c7","outcome":"missing"}"#))
                .unwrap();
            let called_at = hold_clock(&mut client, readings);
            let outcome = client.answer::<ReadAnswer>(
                1,
                &read_request(5000),
                Duration::from_secs(5),
                b"x\n".to_vec(),
                called_at,
            );
            assert_eq!(
                matches!(outcome, Outcome::Late),
                late,
                "{readings} readings"
            );
            assert_eq!(
                matches!(outcome, Outcome::Answer(_)),
                !late,
                "{readings} readings"
            );
            assert_eq!(queue.try_recv().unwrap(), b"x\n");
            // A wait that ran out before the read would leave the line in the slot.
            assert!(
                wake.try_send(Event::Wake).is_ok(),
                "the waiting line was read"
            );
        }
    }

    /// Writes through `client` under `deadline_ms`, with `event` of the request's id sent once the line is handed over.
    fn write_answered(
        (mut client, wake, queue): (Client, SyncSender<Event>, Receiver<Vec<u8>>),
        deadline_ms: u32,
        event: fn(&str) -> Event,
    ) -> (Client, Reply<WriteAnswer>) {
        let answering = thread::spawn(move || {
            let written = queue.recv_timeout(Duration::from_secs(5)).unwrap();
            let request = crate::decode_request(&written).expect("a `write`");
            wake.send(event(request.request_id())).unwrap();
        });
        let reply = client.write(WriteRequest {
            request_id: String::new(),
            handle: "h-1".to_owned(),
            source: "memory".to_owned(),
            write_id: "a-lamp".to_owned(),
            deadline_ms,
            form: WriteForm::Retire(RetireForm {
                key: "k-1".to_owned(),
                revision: 4,
            }),
        });
        answering.join().unwrap();
        (client, reply)
    }

    /// A `write` takes its answer until the request's own deadline and the grace of 250 ms have passed since its hand-over,
    /// and none from that instant on. The clock stands still until the answer is read and then stands a nanosecond short of
    /// the instant, or at it. Rejects a wait of one length for every request, and one without the grace.
    #[test]
    fn a_write_waits_for_its_own_deadline_and_the_grace() {
        let missing = |id: &str| line(&format!(r#"{{"request_id":"{id}","outcome":"missing"}}"#));
        for deadline_ms in [4000, 5000] {
            let cutoff = Duration::from_millis(u64::from(deadline_ms) + 250);
            for (jump, in_time) in [(cutoff - Duration::from_nanos(1), true), (cutoff, false)] {
                let mut bare = bare_client(false);
                // The call, the hand-over and the time left.
                hold_clock(&mut bare.0, 3);
                JUMP.set(jump);
                let (_, reply) = write_answered(bare, deadline_ms, missing);
                assert_eq!(matches!(reply, Reply::Answer(_)), in_time, "{jump:?}");
            }
        }
    }

    /// A `write` that is pending when the output ends is answered `unavailable` there, with its deadline still to come, and the
    /// gateway is ended. The clock stands still, so a client that waits on past the end is seen by its open gateway.
    #[test]
    fn a_write_pending_at_the_end_of_the_output_ends_the_gateway() {
        let mut bare = bare_client(false);
        hold_clock(&mut bare.0, u32::MAX);
        let (mut client, reply) = write_answered(bare, 5000, |_| Event::End);
        assert_eq!(reply, Reply::Unavailable);
        assert!(client.lines.is_none(), "the gateway is ended");
        assert!(client.take_end() && !client.take_end());
    }

    /// A held line that the writer frees once the line's time from the call has passed is not handed over. The
    /// clock stands still for the time left; with the hand-off at the same instant the line is handed over, and
    /// with the jump before the hand-off it is not.
    #[test]
    fn a_line_freed_once_its_time_has_passed_is_not_handed_over() {
        for (readings, handed) in [(2, true), (1, false)] {
            let (mut client, wake, queue) = bare_client(true);
            wake.send(Event::Written).unwrap();
            let called_at = hold_clock(&mut client, readings);
            let outcome = client.answer::<ReadAnswer>(
                1,
                &read_request(5000),
                Duration::from_millis(200),
                b"x\n".to_vec(),
                called_at,
            );
            assert!(matches!(outcome, Outcome::Late));
            assert_eq!(queue.try_recv().is_ok(), handed, "{readings} readings");
            // A wait that ran out before the read would leave the writer's report in the slot.
            assert!(
                wake.try_send(Event::Wake).is_ok(),
                "the writer's report was read"
            );
        }
    }

    thread_local! {
        /// The report of an earlier write, which [`freeing_clock`] sends at its second reading.
        static FREES: std::cell::RefCell<Vec<Option<SyncSender<Event>>>> = const { std::cell::RefCell::new(Vec::new()) };
    }

    /// The held clock, at whose second reading the writer reports an earlier line written.
    fn freeing_clock() -> Instant {
        FREES.with_borrow_mut(|frees| {
            if let Some(Some(wake)) = frees.pop() {
                wake.send(Event::Written).unwrap();
            }
        });
        held_clock()
    }

    /// An `end` that waits behind an earlier line is not handed over where the writer comes free once the wait from the
    /// call has passed: it answers `unavailable`, the gateway is ended, and what was held is gone. With the hand-over
    /// at the instant of the call the line goes to the writer.
    #[test]
    fn an_end_freed_once_its_wait_has_passed_is_not_handed_over() {
        for (readings, handed) in [(3, true), (2, false)] {
            let (mut client, wake, queue) = bare_client(true);
            let result = hold_one(&mut client);
            hold_clock(&mut client, readings);
            FREES.set(vec![Some(wake), None]);
            client.now = freeing_clock;
            let end = EndRequest {
                request_id: String::new(),
                handle: "h-1".to_owned(),
                source: Some("team".to_owned()),
            };
            let reply = client.end(end, Duration::from_secs(5));
            assert_eq!(reply, Reply::Unavailable, "{readings} readings");
            assert!(FREES.take().is_empty(), "the writer came free");
            assert_eq!(queue.try_recv().is_ok(), handed, "{readings} readings");
            assert!(client.take_end(), "{readings} readings");
            assert_eq!(client.held(&result), None, "{readings} readings");
        }
    }

    /// Has `client` hold one record of the source `team`, and returns the Find's result that names it.
    fn hold_one(client: &mut Client) -> FindResult {
        let read = ReadRequest {
            request_id: "c7".to_owned(),
            handle: "h-1".to_owned(),
            source: "team".to_owned(),
            key: "k-1".to_owned(),
            revision: 4,
            deadline_ms: 5000,
        };
        let answer = br#"{"request_id":"c7","outcome":"content","revision":4,"content":{"category":"FACT","summary":"port 4321","rationale":"so"},"provenance":{"source_kind":"agent","lineage":"tool","scope":"workspace"}}"#;
        let answer = crate::decode_answer(answer).expect("a Read's answer");
        client.held.keep(&read, &Reply::Answer(answer));
        let found = br#"{"request_id":"c8","results":[{"source":"team","key":"k-1","revision":4}],"sources":[{"source":"team","outcome":"complete","freshness":"current"}]}"#;
        let found: FindAnswer = crate::decode_answer(found).expect("a Find's answer");
        let FindBody::Found { results, .. } = &found.body else {
            panic!("{found:?} is a found answer");
        };
        let result = results[0].clone();
        client.held.name(&Reply::Answer(found));
        assert!(client.held(&result).is_some());
        result
    }

    /// A clock that gives its instant for the readings its test allows and fails at the next one.
    fn failing_clock() -> Instant {
        HELD.with(|held| {
            let (at, readings) = held.get().expect("the test holds the clock");
            let left = readings.checked_sub(1).expect("the clock fails here");
            held.set(Some((at, left)));
            at
        })
    }

    /// An `end` or a Bind reads the clock for its wait from the call, then drops what is held, and then hands its line
    /// over. The clock fails at the first reading or at the hand-over's, and what is held there shows the order; with the drop
    /// ahead of the first reading its time would stand outside the wait, and behind the hand-over the `end` could be
    /// on its way while the client still holds the text.
    #[test]
    fn an_end_or_a_bind_drops_behind_the_start_of_its_wait_and_ahead_of_its_line() {
        fn end(client: &mut Client, source: Option<&str>) {
            let request = EndRequest {
                request_id: String::new(),
                handle: "h-1".to_owned(),
                source: source.map(str::to_owned),
            };
            let _ = client.end(request, Duration::from_secs(5));
        }
        fn bind(client: &mut Client) {
            let request = BindRequest {
                request_id: String::new(),
                versions: vec![2],
                workspace: "ws-8".to_owned(),
                principal: "p-1".to_owned(),
                host_session: "s-3".to_owned(),
                sources: vec!["memory".to_owned()],
                operations: vec!["find".to_owned()],
                directory: None,
                existing_project: false,
            };
            let _ = client.bind(request, Duration::from_secs(5));
        }
        // The `end` of a source, the `end` of the binding, and a Bind.
        let calls: [fn(&mut Client); 3] = [
            |client| end(client, Some("team")),
            |client| end(client, None),
            bind,
        ];
        for (at, call, readings) in
            (calls.iter().enumerate()).flat_map(|(at, call)| [(at, call, 0), (at, call, 1)])
        {
            let (mut client, _wake, queue) = bare_client(false);
            let result = hold_one(&mut client);
            hold_clock(&mut client, readings);
            client.now = failing_clock;
            let call = std::panic::AssertUnwindSafe(|| call(&mut client));
            assert!(std::panic::catch_unwind(call).is_err(), "the clock is read");
            assert!(client.lines.is_some(), "the gateway is not ended");
            assert!(queue.try_recv().is_err(), "no line is handed over");
            let held = client.held(&result).is_some();
            assert_eq!(held, readings == 0, "call {at}, {readings} readings");
        }
    }

    /// A thread's end that waits behind the full slot is seen through the latch: the request answers that the
    /// gateway had ended, and nothing is handed over.
    #[test]
    fn the_latch_shows_an_end_that_waits_behind_the_full_slot() {
        let (mut client, _wake, queue) = bare_client(false);
        client.closed.store(true, Ordering::SeqCst);
        let outcome = client.exchange::<ReadAnswer>(&read_request(5000), Duration::from_secs(5));
        assert!(matches!(outcome, Outcome::Closed));
        assert!(queue.try_recv().is_err());
        assert!(client.take_end());
    }

    /// A line held behind an earlier write is not handed over once the latch shows the end, though the writer's
    /// report of that write waits in the slot: the request answers as for an ended gateway, and the writer's queue
    /// stays empty.
    #[test]
    fn a_held_line_is_not_handed_over_behind_the_latch() {
        let (mut client, wake, queue) = bare_client(true);
        wake.send(Event::Written).unwrap();
        client.closed.store(true, Ordering::SeqCst);
        let outcome = client.answer::<ReadAnswer>(
            1,
            &read_request(5000),
            Duration::from_millis(200),
            b"x\n".to_vec(),
            Instant::now(),
        );
        assert!(matches!(outcome, Outcome::Ended));
        assert!(queue.try_recv().is_err(), "no line was handed over");
        assert!(client.take_end());
    }

    /// A line that waits in the writer's queue when the latch is set is not written.
    #[test]
    fn the_writer_writes_no_line_it_takes_behind_the_latch() {
        let (lines, queue) = mpsc::sync_channel(1);
        lines.send(b"x\n".to_vec()).unwrap();
        drop(lines);
        let (sender, events) = mpsc::sync_channel(4);
        let mut written = Vec::new();
        write_lines(
            &mut written,
            &queue,
            &EndOnExit(sender, Arc::new(AtomicBool::new(true))),
        );
        assert!(written.is_empty(), "the line was not written");
        assert!(matches!(events.try_recv(), Ok(Event::End)));
    }

    /// The reader that reaches the end of the output on a last line with no newline sets the latch before the line
    /// waits on the full slot, so a request that starts then meets the end and hands nothing over.
    #[test]
    fn a_last_line_with_no_newline_shows_the_end_while_it_waits_on_the_full_slot() {
        let (mut client, wake, queue) = bare_client(false);
        wake.send(Event::Wake).unwrap();
        let guard = EndOnExit(wake, Arc::clone(&client.closed));
        let reader = thread::spawn(move || {
            read_lines(&br#"{"request_id":"c1","outcome":"missing"}"#[..], &guard);
        });
        let waited = Instant::now();
        while !client.closed.load(Ordering::SeqCst) {
            assert!(
                waited.elapsed() < Duration::from_secs(5),
                "the latch shows the end while the last line waits"
            );
            thread::sleep(Duration::from_millis(1));
        }
        let outcome = client.exchange::<ReadAnswer>(&read_request(5000), Duration::from_secs(5));
        assert!(matches!(outcome, Outcome::Closed));
        assert!(queue.try_recv().is_err(), "no line was handed over");
        assert!(client.take_end());
        reader.join().unwrap();
    }

    /// The latch is set early for a last line with no newline alone: a line with its newline, and the full prefix
    /// of a longer line, leave it unset while the output stays open.
    #[test]
    fn a_line_with_its_newline_or_a_long_line_s_prefix_sets_no_latch() {
        let (source, mut output) = std::io::pipe().unwrap();
        let mut input = vec![b'x'; MAX_LINE_BYTES];
        input.extend_from_slice(b"x\nshort\n");
        // The writing thread keeps the output open until the test drops it, and writes past a pipe's buffer.
        let writing = thread::spawn(move || {
            output.write_all(&input).unwrap();
            output
        });
        let (sender, events) = mpsc::sync_channel(4);
        let closed = Arc::new(AtomicBool::new(false));
        let guard = EndOnExit(sender, Arc::clone(&closed));
        let reader = thread::spawn(move || read_lines(BufReader::new(source), &guard));
        assert!(matches!(
            events.recv_timeout(Duration::from_secs(5)),
            Ok(Event::Line(line)) if line == b"short\n"
        ));
        assert!(!closed.load(Ordering::SeqCst), "the output stays open");
        drop(writing.join().unwrap());
        assert!(matches!(
            events.recv_timeout(Duration::from_secs(5)),
            Ok(Event::End)
        ));
        reader.join().unwrap();
    }

    /// The encoding takes a request whose line, with its newline, comes to the bound, and refuses one a byte longer.
    /// Each `\u{1}` of a field takes six bytes of the line and each `x` one, and the keys are of one length, so
    /// serde's lengths of the line tell how many of each bring it to the bound.
    #[test]
    fn the_encoding_stops_at_the_line_bound() {
        let find = |full: usize, escaped: usize, plain: usize| {
            let candidates = (0..=full)
                .map(|n| crate::Candidate {
                    source: "memory".to_owned(),
                    key: format!("k-{n:04}"),
                    revision: 1,
                    fields: vec![if n < full {
                        "\u{1}".repeat(4000)
                    } else {
                        "\u{1}".repeat(escaped) + &"x".repeat(plain)
                    }],
                })
                .collect();
            Request::Find(FindRequest {
                request_id: "c7".to_owned(),
                handle: "h-1".to_owned(),
                query: "alpha".to_owned(),
                sources: vec!["memory".to_owned()],
                limit: 3,
                deadline_ms: 5000,
                candidates: Some(candidates),
            })
        };
        let length = |request: &Request| serde_json::to_vec(request).unwrap().len();
        let base = length(&find(0, 0, 0));
        let full = (MAX_LINE_BYTES - 1 - base) / (length(&find(1, 0, 0)) - base);
        let left = MAX_LINE_BYTES - 1 - length(&find(full, 0, 0));
        let (escaped, plain) = (left / 6, left % 6);
        let line = encode(&find(full, escaped, plain)).expect("a line at the bound is encoded");
        assert_eq!(line.len(), MAX_LINE_BYTES);
        assert!(line.ends_with(b"\n"));
        let over = find(full, escaped, plain + 1);
        assert!(
            over.in_range(),
            "the longer request is refused for its line alone"
        );
        assert!(encode(&over).is_none());
    }

    thread_local! {
        static CANCEL_ON_DECODE: std::cell::RefCell<Option<Canceller>> = const { std::cell::RefCell::new(None) };
    }

    /// A Read answer whose decoding cancels the pending request, as a cancel does that lands while the client
    /// decodes the answer it then returns.
    #[derive(serde::Deserialize)]
    struct CancelOnDecode(ReadAnswer);

    impl CancelOnDecode {
        fn decoded(answer: ReadAnswer) -> Self {
            CANCEL_ON_DECODE.with(|canceller| {
                if let Some(canceller) = canceller.borrow().as_ref() {
                    canceller.cancel();
                }
            });
            Self(answer)
        }
    }

    impl Paired for CancelOnDecode {
        fn request_id(&self) -> Option<&str> {
            self.0.request_id.as_deref()
        }

        fn fits(&self, request: &Request, unsearched: u32) -> bool {
            self.0.fits(request, unsearched)
        }
    }

    impl Answer for CancelOnDecode {}

    impl crate::answer::Sealed for CancelOnDecode {
        fn body(line: &mut Reader, unsearched: &mut u32) -> Option<Self> {
            <ReadAnswer as crate::answer::Sealed>::body(line, unsearched).map(Self::decoded)
        }

        /// The client's own refusal is built through this.
        fn refused(id: Option<String>, refusal: Refusal, versions: Option<&str>) -> Self {
            let refused = <ReadAnswer as crate::answer::Sealed>::refused(id, refusal, versions);
            Self::decoded(refused)
        }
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
        let outcome =
            client.exchange::<CancelOnDecode>(&read_request(5000), Duration::from_secs(5));
        assert!(matches!(outcome, Outcome::Cancelled));
        drop(peer.join().unwrap());
    }

    /// A cancel that lands while the client refuses a request itself turns the refusal into a cancel, and nothing
    /// is handed over.
    #[test]
    fn a_cancel_reaches_the_client_s_own_refusal() {
        let (mut client, _wake, queue) = bare_client(false);
        CANCEL_ON_DECODE.with(|canceller| *canceller.borrow_mut() = Some(client.canceller()));
        let outcome = client.exchange::<CancelOnDecode>(&read_request(0), Duration::from_secs(5));
        assert!(matches!(outcome, Outcome::Cancelled));
        assert!(queue.try_recv().is_err());
    }

    /// A line binds an unoffered version only where it is one whole line under the request's id that holds no
    /// `refusal` and a whole number `version` outside the offer; each row that reads false lacks one of these.
    #[test]
    fn a_line_binds_an_unoffered_version_only_as_the_stable_members_say() {
        let unoffered = |line: &str| unoffered(line.as_bytes(), "c7", &[1]);
        for line in [
            r#"{"request_id":"c7","version":2}"#,
            "{\"request_id\":\"c7\",\"version\":2}\n",
            r#" {"later":[1],"version":2,"handle":7,"request_id":"c\u0037"} "#,
            // A whole number above the 32 bits of a version a Bind can offer: a check that reads the version at
            // that width leaves this line to the typed decode, which drops it, and the Bind waits out its time.
            r#"{"request_id":"c7","version":18446744073709551615}"#,
            r#"{"request_id":"c7","version":4294967297}"#,
        ] {
            assert!(unoffered(line), "{line}");
        }
        for line in [
            r#"{"request_id":"c7","version":1}"#,
            r#"{"request_id":"c7","version":2} x"#,
            r#"{"request_id":"c7","version":2"#,
            "{\"request_id\":\"c7\",\n\"version\":2}",
            r#"{"request_id":"c8","version":2}"#,
            r#"{"request_id":"c7\u0000","version":2}"#,
            r#"{"request_id":7,"version":2}"#,
            r#"{"version":2}"#,
            r#"{"request_id":"c7","version":2,"version":2}"#,
            r#"{"request_id":"c7","request_id":"c7","version":2}"#,
            r#"{"request_id":"c7","version":2,"refusal":"already_bound"}"#,
            r#"{"refusal":7,"request_id":"c7","version":2}"#,
            r#"{"request_id":"c7","version":2.0}"#,
            r#"{"request_id":"c7","version":-0}"#,
            r#"{"request_id":"c7","version":"2"}"#,
            r#"{"request_id":"c7","version":18446744073709551616}"#,
            r#"{"request_id":"c7","later\ud800":1,"version":2}"#,
        ] {
            assert!(!unoffered(line), "{line}");
        }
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
