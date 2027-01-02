//! The gateway as a process: [`serve`] reads request lines from a reader, writes one answer line for each to a
//! writer and one diagnostic line for each answer to another. [`serve_arrivals`] does the same over lines an
//! [`Ingress`] read ahead of their turn, each with the instant it arrived, and sheds a line whose client has given
//! it up, as [`serve_arrivals`] states.

use std::collections::VecDeque;
use std::fmt;
use std::io::{self, BufRead, Read, Write};
use std::sync::mpsc::{Receiver, sync_channel};
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use portable_contract::{
    BindBody, CLIENT_GRACE_MS, CaptureBody, Coverage, EndBody, Fault, FindBody,
    HOST_REFERENCES_SOURCE, MAX_LINE_BYTES, Malformed, ReachBody, ReadBody, ReadOutcome, Refusal,
    Request, SourceReport, WriteBody, WriteForm, decode_request_or_fault,
};
use serde::Serialize;

use crate::identity::maps;
use crate::{Cause, Daemon, Gateway, Received, word};

/// How [`serve`], [`serve_arrivals`] or [`serve_tools`](crate::serve_tools) ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[must_use = "a gateway that ended `Lost` serves no later request, so its caller ends"]
pub enum Served {
    /// The input ended, and each of its lines was answered that asks for an answer.
    Ended,
    /// It stopped at entry because the gateway was already lost, or after it answered the request that
    /// detected the loss.
    Lost,
}

/// What a party of this build says of a daemon of another one, as the log does once. It names no path and holds nothing of a request.
pub const ANOTHER_BUILD: &str = "the daemon under this data root is of another build: close every harness of that build, stop it and start this build's";

/// Serves `gateway` on `input` and `output` until the input ends or the daemon is lost.
///
/// Each line of `input` holds one request; a last line with no line feed is served when the input ends. The
/// gateway works one request at a time: it reads a line, takes that moment as the request's receive instant, works
/// the request and writes its answer as one line of `output` before it reads the next line. A line that holds
/// [`MAX_LINE_BYTES`] bytes or more before its line feed is discarded up to it, keeping no more than the bound in
/// memory, and refused with `malformed_request` and no request id; a line that [`decode_request`] refuses
/// is refused with the request id it yielded. `serve` writes answers alone to
/// `output` and its JSON events to `log`.
/// Once a Find, a Read, a `write`, a `capture` or a `reach` finds the connection to the daemon ended, or one of the first
/// four the end
/// of Bind's own route, `serve` returns [`Served::Lost`] after flushing that request's answer. The end of a route that a `reach` opened
/// is the loss of its alias alone, and `serve` goes on.
///
/// Behind the flushed answer to an `end`, `serve` closes each route that it ended ahead of the next line. A close that
/// finds the connection ended, or ends it because it cannot be sent, ends the serving as a lost Find does. That time is in
/// no `duration_us`: [`serve_arrivals`] shows it in the `wait_us` of a line that waited behind it, and a `daemon_lost`
/// directly behind an `ended` is the close's.
///
/// For each answer, `serve` logs one JSON line with `event` set to `answered`, `request_id` as a JSON string where
/// the line yielded one, `outcome`, `duration_us`, which measures microseconds from receipt through completion of
/// `output.flush()`, and `wait_us`, the microseconds the line waited from its arrival to its receipt, which is 0
/// here, since `serve` reads a line as it takes it up. The outcome is `bound` or the refusal word for a Bind; `reached`,
/// `denied` or the refusal word for a `reach`; `ended`, `denied` or the refusal word for an `end`; `written`, another
/// outcome word or the refusal word for a `write`; the refusal word or the outcome word alone (`accepted`, `idle`, `work`,
/// `taken`, `expired`, `denied`, `unavailable`) for a `capture`; the refusal word, or the
/// least coverage word among the sources that a Find
/// asks for and the binding serves (`unavailable`, `partial` or `complete`; `denied` where the binding serves none of
/// those it asks for); the refusal word, `content` or the outcome word for a Read;
/// and `malformed_request` for a line that decodes as no request. Where `serve` returns `Ok`,
/// it logs a final `input_ended` or `daemon_lost` event. Each `answered` line contains only `event`, `outcome`,
/// `duration_us`, `wait_us`, `request_id` when available, `data_root` on the line of a Bind answered `bound`, which is
/// the path of [`GatewayConfig::with_data_root`](crate::GatewayConfig::with_data_root) where the caller gave one, `form` on
/// the line of a `refer` or a `retire` of `host_references`, which is that word, and the
/// cause of two refusals, which holds no value of the request:
/// - `fault` for `malformed_request`: an object with `what`, the word of the [`Rule`](portable_contract::Rule) the line
///   broke, and `member`, the member at fault, where [`request_fault`] names one; for a Find whose `candidates`
///   this build does not take, `not_served` and that member; for a well-formed `reach` that names one memory twice,
///   `out_of_range` and `sources`; for a well-formed Bind of version 2 whose principal holds a NUL, `out_of_range` and
///   `principal`.
/// - `cause` for the `daemon_unreachable` of a Bind or a `reach`: the word of the [`Cause`]: `discovery_failed`,
///   `discovery_replaced`, `discovery_insecure`, `dial_failed`, `handshake_timeout`, `authentication_failed`,
///   `connection_retired`, `connect_failed`, `another_build` or `route_not_opened`; a `reach` names the last, or
///   `connection_retired` where the binding's connection had ended.
///
/// Behind the `answered` line of the first Bind that meets a daemon of another build, or of the first Find, Read, or `write`
/// that reads its pair, whose request for a page the daemon does not take, `serve` logs one `another_build` event, whose
/// `message` says what to do. It logs that event once.
///
/// A failed write or flush of `log` is ignored; a failed read of `input`, or a failed write or flush of `output`,
/// ends `serve` with its error, with no `answered` line for that answer and no final event.
///
/// Run `serve` on a dedicated thread because its input reads block. On a single-threaded runtime, a blocking read
/// prevents the client's connection tasks from processing daemon frames until the read returns. `serve` uses the
/// gateway's clock to timestamp receipt and measure elapsed time.
///
/// [`decode_request`]: portable_contract::decode_request
/// [`request_fault`]: portable_contract::request_fault
pub async fn serve<D: Daemon>(
    gateway: &mut Gateway<D>,
    mut input: impl BufRead,
    mut output: impl Write,
    mut log: impl Write,
) -> io::Result<Served> {
    let mut line = Vec::new();
    // A serving that its caller dropped in a close left the rest to this one.
    gateway.close_ended().await;
    while !gateway.lost() {
        let Some(read) = next_line(&mut input, &mut line)? else {
            note(&mut log, &Note::event("input_ended"));
            return Ok(Served::Ended);
        };
        let received = gateway.received();
        let line = (read == Line::Within).then_some(line.as_slice());
        respond(gateway, line, received.at, received, &mut output, &mut log).await?;
    }
    note(&mut log, &Note::event("daemon_lost"));
    Ok(Served::Lost)
}

/// [`serve`] over lines read ahead of their turn, each of `arrivals` a line and the instant it arrived on the
/// gateway's clock; an error among them ends the serving with it, and the gateway takes no further arrival once it
/// is lost.
///
/// The gateway takes the lines up in their order, one at a time, and reads both clocks at the take-up as [`serve`]
/// reads them at its receipt: a line's budget and the instant its expiry rule reads start there. A shed line's
/// budget alone is counted from its arrival, so it is spent; its expiry instant stays the take-up's. The parts of an `offer`
/// are dated by its line's arrival. A Find, a Read, a
/// `write` or a `capture` that waited from its arrival to its take-up longer than its deadline plus the client's grace of
/// [`CLIENT_GRACE_MS`] is shed: a client that keeps the client rules counts both from its handoff of the line, which
/// is no later than the arrival, so it has given that line up. A shed line is decoded and checked as every line is,
/// so a malformed one, and one that the binding or the form alone denies or refuses, answers as it would; it then reads no record,
/// calls no daemon and answers
/// `unavailable`, as a request whose budget is spent. A shed `write` therefore asks nothing of the memory switch or of
/// an archive, and answers `unavailable` also where that question would have denied it. A wait of exactly the deadline
/// and the grace is not shed, a
/// Bind, a `reach` and an `end` never are, and every other line is answered
/// as [`serve`] answers it.
///
/// The log is [`serve`]'s, and an `answered` line's `wait_us` holds the line's wait from its arrival to its take-up.
/// A wait for the next arrival blocks as a read of [`serve`]'s input does.
pub async fn serve_arrivals<D: Daemon>(
    gateway: &mut Gateway<D>,
    arrivals: impl IntoIterator<Item = io::Result<Arrival>>,
    mut output: impl Write,
    mut log: impl Write,
) -> io::Result<Served> {
    let mut arrivals = arrivals.into_iter();
    gateway.close_ended().await;
    while !gateway.lost() {
        let Some(arrival) = arrivals.next().transpose()? else {
            note(&mut log, &Note::event("input_ended"));
            return Ok(Served::Ended);
        };
        let received = gateway.received();
        let line = arrival.line.as_deref();
        respond(gateway, line, arrival.at, received, &mut output, &mut log).await?;
    }
    note(&mut log, &Note::event("daemon_lost"));
    Ok(Served::Lost)
}

/// Answers one line, `None` for a line over the bound, that arrived at `arrived` and is taken up at `received`,
/// writes the answer, logs it, and then closes what an `end` ended, so no close stands ahead of an answer. A failed
/// write is not logged, and the routes are closed behind it too.
async fn respond<D: Daemon>(
    gateway: &mut Gateway<D>,
    line: Option<&[u8]>,
    arrived: Instant,
    received: Received,
    output: &mut impl Write,
    log: &mut impl Write,
) -> io::Result<()> {
    let waited = received.at.saturating_duration_since(arrived);
    let mut answered = match line {
        Some(line) => answer(gateway, line, arrived, waited, received).await?,
        None => refused(None, Fault::UNREAD)?,
    };
    answered.line.push(b'\n');
    let written = (output.write_all(&answered.line)).and_then(|()| output.flush());
    if written.is_ok() {
        let took = (gateway.clock)().saturating_duration_since(received.at);
        let mut line = Note::answered(&answered, took, waited);
        if keeps_trail() {
            line = line.with_trail(&answered, received.unix_ms);
        }
        let root = gateway.config.data_root.as_deref();
        line.data_root = root.filter(|_| answered.outcome == "bound");
        note(log, &line);
        note_another_build(gateway, log);
    }
    gateway.close_ended().await;
    written
}

/// Writes the log's one `another_build` event where the request just answered is the first to meet a daemon of another
/// build.
pub(crate) fn note_another_build<D: Daemon>(gateway: &mut Gateway<D>, log: &mut impl Write) {
    if gateway.take_another_build() {
        let message = Some(ANOTHER_BUILD);
        note(
            log,
            &Note {
                message,
                ..Note::event("another_build")
            },
        );
    }
}

fn micros(time: Duration) -> u64 {
    u64::try_from(time.as_micros()).unwrap_or(u64::MAX)
}

/// A request line as it arrived: its bytes without the line feed, or `None` for a line over the bound, whose bytes
/// were discarded, and the instant its last byte was read, on the gateway's clock.
pub struct Arrival {
    pub line: Option<Vec<u8>>,
    pub at: Instant,
}

impl fmt::Debug for Arrival {
    /// Leaves out the line, which holds a request's handle and text.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Arrival")
            .field("at", &self.at)
            .finish_non_exhaustive()
    }
}

/// The most lines an [`Ingress`] holds ahead of the gateway.
const INGRESS_LINES: usize = 1024;

/// The byte budget of an [`Ingress`] ahead of the gateway. A line's charge is its length clamped to
/// `1..=INGRESS_BYTES`, so a longer line waits for an empty queue and then holds the whole budget alone.
const INGRESS_BYTES: usize = 1 << 20;

/// The lines of an input, read by a thread of their own as they arrive and stamped with [`Instant::now`] when their
/// last byte is read, so the gateway knows how long a line waited when it takes the line up. The stamp is of the
/// process's clock, which is the gateway's unless a test replaced it. On Linux that clock leaves out time the host
/// spent suspended, so a suspension counts toward no line's wait and errs toward working the line.
///
/// The thread holds at most 1,024 lines of 1 MiB together ahead of the gateway, a longer line with no other line that
/// counts bytes, and one line more that it has read and waits to hand over, which it copies only once the byte bound
/// has room for it; while they are held it reads no further, so the input's writer waits. A line still in the input
/// while the thread waits is stamped when the thread reads it, so the time it waited there counts toward no wait. A
/// line over the contract's bound is discarded as [`serve`] discards it.
///
/// The thread ends at one of four points:
/// - at the end of the input;
/// - at a failed read, which it hands on behind the lines it read;
/// - at a panic of the input's reader, which [`Ingress::next`] hands on as an error in place of the input's end;
/// - at the next line it would hand over once the `Ingress` is dropped.
///
/// A thread blocked in a read of the input stays so until the read ends, and the process may end around it.
#[derive(Debug)]
pub struct Ingress {
    arrivals: Receiver<io::Result<Arrival>>,
    room: Arc<Room>,
    reader: Option<JoinHandle<()>>,
    ends: EndsAhead,
    /// The number of lines handed over, which is the place in the input of the next one.
    handed: u64,
}

/// The `end`s that stand in the input behind the line in work: those that an [`Ingress`] has read and not yet handed
/// over, each with its place in the input, its handle and its source. PROTOTYPE of the outside seat h588.
///
/// A host that takes a source from its principal writes the `end` behind whatever it wrote before, and may use no
/// answer to those earlier lines for that source. A gateway that is given these `end`s by
/// [`Gateway::with_ends_ahead`](crate::Gateway::with_ends_ahead) does not search such a source for them, so the
/// `end` does not wait for work whose every result the host drops, and what the host has just taken back does not
/// cross its pipe for the seconds that the lines ahead would take.
#[derive(Debug, Clone, Default)]
pub struct EndsAhead(Arc<Mutex<VecDeque<EndAhead>>>);

/// One `end` that stands ahead: its place in the input, its handle, and its source where it names one.
#[derive(Debug)]
struct EndAhead {
    place: u64,
    handle: String,
    source: Option<String>,
}

/// The bytes below which a line is looked at for an `end` ahead of its turn. An `end` whose members are written
/// without escapes holds at most 320 bytes of values.
const END_AHEAD_BYTES: usize = 1024;

impl EndsAhead {
    /// The `end`s among `lines`, each at its place, as an [`Ingress`] that has read them all and handed none over
    /// holds them: for a caller that serves lines it holds already.
    pub fn of_lines<'a>(lines: impl IntoIterator<Item = &'a [u8]>) -> Self {
        let ends = Self::default();
        for (place, line) in (0..).zip(lines) {
            ends.note(place, line);
        }
        ends
    }

    /// Notes the line at `place` where it decodes as an `end`. A line of [`END_AHEAD_BYTES`] or more is not decoded
    /// here, so that no long Find is decoded twice; an `end` that long is taken up in its turn alone.
    fn note(&self, place: u64, line: &[u8]) {
        if line.len() >= END_AHEAD_BYTES {
            return;
        }
        if let Ok(Request::End(end)) = decode_request_or_fault(line) {
            let mut ends = self.0.lock().unwrap_or_else(PoisonError::into_inner);
            ends.push_back(EndAhead {
                place,
                handle: end.handle,
                source: end.source,
            });
        }
    }

    /// The line at `place` is handed over, so it stands behind no line any more.
    fn handed_over(&self, place: u64) {
        let mut ends = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        while ends.front().is_some_and(|noted| noted.place <= place) {
            ends.pop_front();
        }
    }

    /// Whether `is_one` holds of the handle and the source of an `end` that stands ahead.
    pub(crate) fn any(&self, is_one: impl Fn(&str, Option<&str>) -> bool) -> bool {
        let ends = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        (ends.iter()).any(|end| is_one(&end.handle, end.source.as_deref()))
    }
}

impl Ingress {
    /// The `end`s that this ingress has read and not yet handed over, for [`Gateway::with_ends_ahead`](crate::Gateway::with_ends_ahead).
    pub fn ends_ahead(&self) -> EndsAhead {
        self.ends.clone()
    }

    /// Starts the thread that reads `input`; an error is the thread's failure to start.
    pub fn start(mut input: impl BufRead + Send + 'static) -> io::Result<Self> {
        let (lines, arrivals) = sync_channel(INGRESS_LINES);
        let room = Arc::new(Room::default());
        let shared = Arc::clone(&room);
        let ends = EndsAhead::default();
        let noted = ends.clone();
        let reader = std::thread::Builder::new()
            .name("gateway-ingress".to_owned())
            .spawn(move || {
                let mut buffer = Vec::new();
                for place in 0_u64.. {
                    let read = match next_line(&mut input, &mut buffer) {
                        Ok(Some(read)) => read,
                        Ok(None) => return,
                        Err(error) => {
                            let _ = lines.send(Err(error));
                            return;
                        }
                    };
                    let at = Instant::now();
                    #[cfg(test)]
                    shared
                        .stamped
                        .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    let within = read == Line::Within;
                    if !shared.take(if within { buffer.len() } else { 0 }) {
                        return;
                    }
                    let line = within.then(|| buffer.clone());
                    // Ahead of the hand-over, so that an `end` is known no later than the line behind it is served.
                    if let Some(line) = &line {
                        noted.note(place, line);
                    }
                    if lines.send(Ok(Arrival { line, at })).is_err() {
                        return;
                    }
                }
            })?;
        Ok(Self {
            arrivals,
            room,
            reader: Some(reader),
            ends,
            handed: 0,
        })
    }
}

impl Iterator for Ingress {
    type Item = io::Result<Arrival>;

    /// The next line, waiting for it as a read of the input waits. `None` once the thread has ended and every line it
    /// read has been handed over: at the end of the input, or behind an error, which is the failed read's own or,
    /// once, an error in place of the input's end where the input's reader panicked.
    fn next(&mut self) -> Option<Self::Item> {
        let Ok(arrival) = self.arrivals.recv() else {
            let panicked = self
                .reader
                .take()
                .is_some_and(|reader| reader.join().is_err());
            return panicked.then(|| Err(io::Error::other("the input's reader panicked")));
        };
        if let Ok(arrival) = &arrival {
            self.room.give(arrival.line.as_ref().map_or(0, Vec::len));
            // The line that is handed over is taken up next, so it stands ahead of no line any more.
            self.ends.handed_over(self.handed);
            self.handed += 1;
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
    held: Mutex<Held>,
    freed: Condvar,
    #[cfg(test)]
    stamped: std::sync::atomic::AtomicUsize,
}

#[derive(Debug, Default)]
struct Held {
    bytes: usize,
    closed: bool,
}

/// The one-byte minimum makes empty lines consume queue capacity.
fn charge(bytes: usize) -> usize {
    bytes.clamp(1, INGRESS_BYTES)
}

impl Room {
    /// `take` waits for room and reserves `charge(bytes)`. A line longer than [`INGRESS_BYTES`] requires the full byte
    /// budget.
    fn take(&self, bytes: usize) -> bool {
        let bytes = charge(bytes);
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        while !held.closed && held.bytes + bytes > INGRESS_BYTES {
            held = self
                .freed
                .wait(held)
                .unwrap_or_else(PoisonError::into_inner);
        }
        held.bytes += bytes;
        !held.closed
    }

    /// Counts a line of `bytes` as handed over; it was counted by [`Room::take`], so the count holds its charge.
    fn give(&self, bytes: usize) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        debug_assert!(
            held.bytes >= charge(bytes),
            "a line handed over was never counted"
        );
        held.bytes = held.bytes.saturating_sub(charge(bytes));
        self.freed.notify_one();
    }

    fn close(&self) {
        self.held
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .closed = true;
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
pub(crate) struct Answered {
    pub(crate) line: Vec<u8>,
    request_id: Option<String>,
    pub(crate) outcome: String,
    pub(crate) fault: Option<Fault>,
    cause: Option<Cause>,
    /// The form of a `write` of `host_references`, where it is one of that source.
    form: Option<&'static str>,
    /// Whether a decoded Bind maps its workspace to an existing project; `None` for every other line.
    pub(crate) mapped: Option<bool>,
    /// The trail's part of the line, `None` where the trail is off.
    trail: Option<Trail>,
}

/// PROTOTYPE of the outside seat h588 (no ticket): the smallest record from which a reader of the gateway's log can
/// say which source's records an answer held and which source an `end` ended.
#[derive(Default)]
struct Trail {
    /// The number of records of each source that the answer held: a Find's results by their source, and one for a
    /// Read that answered `content`. Empty where the answer held none.
    held: Vec<(String, u32)>,
    /// The source that an `end` answered `ended` named, `None` for the binding's end and for every other line.
    ended: Option<String>,
}

/// Whether this process keeps the trail: `EIDNARA_GATEWAY_TRAIL=1` in its environment, read once. The switch is the
/// prototype's instrument, so that one binary measures both sides; it is no setting of the product.
fn keeps_trail() -> bool {
    static KEEPS: OnceLock<bool> = OnceLock::new();
    *KEEPS.get_or_init(|| std::env::var_os("EIDNARA_GATEWAY_TRAIL").is_some_and(|on| on == "1"))
}

/// The records of each source among a Find's results, in the order in which the sources first stand.
fn held_by_source(results: &[portable_contract::FindResult]) -> Vec<(String, u32)> {
    let mut held: Vec<(String, u32)> = Vec::new();
    for result in results {
        match held.iter_mut().find(|(source, _)| *source == result.source) {
            Some((_, count)) => *count += 1,
            None => held.push((result.source.clone(), 1)),
        }
    }
    held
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
            fault: None,
            cause: None,
            form: None,
            mapped: None,
            trail: None,
        })
    }
}

/// The refusal of a line that version 1 does not define.
#[derive(Serialize)]
struct MalformedAnswer {
    #[serde(skip_serializing_if = "Option::is_none")]
    request_id: Option<String>,
    refusal: Refusal,
}

pub(crate) fn refused(request_id: Option<String>, fault: Fault) -> io::Result<Answered> {
    let answer = MalformedAnswer {
        request_id: request_id.clone(),
        refusal: Refusal::MalformedRequest,
    };
    let answered = Answered::of(&answer, request_id, word(&Refusal::MalformedRequest))?;
    Ok(Answered {
        fault: Some(fault),
        ..answered
    })
}

/// The least coverage among the sources that a Find asks for and the binding serves, `denied` where the binding serves
/// none of those it asks for.
fn least(sources: &[SourceReport]) -> Coverage {
    let rank = |coverage: &Coverage| match coverage {
        Coverage::Partial { .. } => 1,
        Coverage::Complete { .. } => 2,
        Coverage::Denied => 3,
        _ => 0,
    };
    (sources.iter().map(|report| report.coverage))
        .min_by_key(rank)
        .unwrap_or(Coverage::Denied)
}

/// The answer to one line within the bound that arrived at `arrived` and is taken up at `received`, `waited` later.
pub(crate) async fn answer<D: Daemon>(
    gateway: &mut Gateway<D>,
    line: &[u8],
    arrived: Instant,
    waited: Duration,
    received: Received,
) -> io::Result<Answered> {
    // A shed Find, Read, `write` or `capture` is worked on the budget its deadline gives from its arrival, which ended during
    // its wait,
    // before its take-up, so it passes the checks as any line does and then answers as a spent budget answers, with
    // no call: `search`, the lookup a Read starts with, each call of a `write` and `capture` return before any call once
    // the budget
    // is spent. Its wall
    // time stays the take-up's, which nothing then reads.
    let start = |deadline_ms: u32| {
        let given_up = Duration::from_millis(u64::from(deadline_ms) + u64::from(CLIENT_GRACE_MS));
        if waited > given_up {
            Received {
                at: arrived,
                ..received
            }
        } else {
            received
        }
    };
    match decode_request_or_fault(line) {
        Err((Malformed { request_id }, fault)) => refused(request_id, fault),
        Ok(Request::Reach(request)) => {
            let mut cause = None;
            let answer = gateway.reach_with_cause(&request, &mut cause).await;
            let (outcome, fault) = match &answer.body {
                ReachBody::Answered { outcome } => (word(outcome), None),
                // A decoded `reach` is malformed for two names of one memory alone.
                ReachBody::Refused { refusal } => (
                    word(refusal),
                    (*refusal == Refusal::MalformedRequest).then_some(Fault::MEMORY_REACHED_TWICE),
                ),
            };
            let answered = Answered::of(&answer, answer.request_id.clone(), outcome)?;
            Ok(Answered {
                fault,
                cause,
                ..answered
            })
        }
        Ok(Request::End(request)) => {
            let answer = gateway.end(&request);
            let outcome = match &answer.body {
                EndBody::Refused { refusal } => word(refusal),
                EndBody::Answered { outcome } => word(outcome),
            };
            let ended = (keeps_trail() && outcome == "ended").then(|| Trail {
                ended: request.source.clone(),
                ..Trail::default()
            });
            let answered = Answered::of(&answer, answer.request_id.clone(), outcome)?;
            Ok(Answered {
                trail: ended,
                ..answered
            })
        }
        Ok(Request::Write(request)) => {
            let answer = gateway
                .write_decoded(&request, start(request.deadline_ms).at)
                .await;
            let outcome = match &answer.body {
                WriteBody::Refused { refusal } => word(refusal),
                WriteBody::Answered(outcome) => word(outcome),
            };
            let form = match &request.form {
                _ if request.source != HOST_REFERENCES_SOURCE => None,
                WriteForm::Refer(_) => Some("refer"),
                WriteForm::Retire(_) => Some("retire"),
                _ => None,
            };
            let answered = Answered::of(&answer, answer.request_id.clone(), outcome)?;
            Ok(Answered { form, ..answered })
        }
        Ok(Request::Capture(request)) => {
            let mut received = start(request.deadline_ms);
            // A part was said ahead of its line's arrival, and the user may have turned capture on during the wait.
            let waited_ms = waited.as_micros().div_ceil(1_000);
            let waited_ms = u64::try_from(waited_ms).unwrap_or(u64::MAX);
            received.unix_ms = received.unix_ms.saturating_sub(waited_ms);
            let answer = gateway.capture(&request, received).await;
            let outcome = match &answer.body {
                CaptureBody::Refused { refusal } => word(refusal),
                CaptureBody::Answered(outcome) => word(outcome),
            };
            Answered::of(&answer, answer.request_id.clone(), outcome)
        }
        Ok(Request::Bind(request)) => {
            let mut cause = None;
            let answer = gateway.bind_with_cause(&request, &mut cause).await;
            let (outcome, fault) = match &answer.body {
                BindBody::Bound { .. } => ("bound".to_owned(), None),
                // A decoded Bind is malformed for its principal's NUL alone.
                BindBody::Refused { refusal, .. } => (
                    word(refusal),
                    (*refusal == Refusal::MalformedRequest).then_some(Fault::PRINCIPAL_HOLDS_NUL),
                ),
            };
            let answered = Answered::of(&answer, answer.request_id.clone(), outcome)?;
            Ok(Answered {
                fault,
                cause,
                mapped: Some(maps(&request)),
                ..answered
            })
        }
        Ok(Request::Find(request)) => {
            let answer = gateway.find(&request, start(request.deadline_ms)).await;
            let (outcome, fault) = match &answer.body {
                // A decoded Find is refused for its `candidates` alone.
                FindBody::Refused { refusal } => {
                    (word(refusal), Some(Fault::CANDIDATES_NOT_SERVED))
                }
                FindBody::Found { sources, .. } => (word(&least(sources)), None),
            };
            let trail = match &answer.body {
                FindBody::Found { results, .. } if keeps_trail() => Some(Trail {
                    held: held_by_source(results),
                    ..Trail::default()
                }),
                _ => None,
            };
            let answered = Answered::of(&answer, answer.request_id.clone(), outcome)?;
            Ok(Answered {
                fault,
                trail,
                ..answered
            })
        }
        Ok(Request::Read(request)) => {
            let answer = gateway.read(&request, start(request.deadline_ms).at).await;
            let outcome = match &answer.body {
                ReadBody::Refused { refusal } => word(refusal),
                ReadBody::Answered(ReadOutcome::Content { .. }) => "content".to_owned(),
                ReadBody::Answered(outcome) => word(outcome),
            };
            let trail = (keeps_trail() && outcome == "content").then(|| Trail {
                held: vec![(request.source.clone(), 1)],
                ..Trail::default()
            });
            let answered = Answered::of(&answer, answer.request_id.clone(), outcome)?;
            Ok(Answered { trail, ..answered })
        }
    }
}

/// One diagnostic line.
#[derive(Serialize)]
pub(crate) struct Note<'a> {
    event: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) request_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    outcome: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    form: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fault: Option<Fault>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cause: Option<Cause>,
    #[serde(skip_serializing_if = "Option::is_none")]
    duration_us: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    wait_us: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    data_root: Option<&'a str>,
    /// The trail's three members, each left out where the trail is off: the wall time of the line's take-up in
    /// milliseconds since 1970-01-01T00:00:00Z, to which `duration_us` adds the answer's own time; the number of
    /// records of each source that the answer held, left out where it held none; and the source that an `end` ended.
    #[serde(skip_serializing_if = "Option::is_none")]
    at_ms: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    held: Option<HeldCounts<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    source: Option<&'a str>,
}

/// The trail's counts as one JSON object, a member for each source in the order in which the answer first names it.
struct HeldCounts<'a>(&'a [(String, u32)]);

impl Serialize for HeldCounts<'_> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_map(self.0.iter().map(|(source, count)| (source, count)))
    }
}

impl<'a> Note<'a> {
    /// The `answered` line of an answer that took `took` behind a wait of `waited`.
    pub(crate) fn answered(answered: &'a Answered, took: Duration, waited: Duration) -> Self {
        Self {
            event: "answered",
            message: None,
            request_id: answered.request_id.as_deref(),
            outcome: Some(&answered.outcome),
            form: answered.form,
            fault: answered.fault,
            cause: answered.cause,
            duration_us: Some(micros(took)),
            wait_us: Some(micros(waited)),
            data_root: None,
            at_ms: None,
            held: None,
            source: None,
        }
    }

    /// This line with the trail of `answered`, taken up at the wall time `unix_ms`.
    fn with_trail(mut self, answered: &'a Answered, unix_ms: u64) -> Self {
        self.at_ms = Some(unix_ms);
        if let Some(trail) = &answered.trail {
            self.held = Some(HeldCounts(&trail.held)).filter(|held| !held.0.is_empty());
            self.source = trail.ended.as_deref();
        }
        self
    }

    pub(crate) fn event(event: &'a str) -> Self {
        Self {
            event,
            message: None,
            request_id: None,
            outcome: None,
            form: None,
            fault: None,
            cause: None,
            duration_us: None,
            wait_us: None,
            data_root: None,
            at_ms: None,
            held: None,
            source: None,
        }
    }
}

pub(crate) fn note(log: &mut impl Write, note: &impl Serialize) {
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
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::task::{Context, Poll, Waker};
    use std::time::{Duration, Instant};

    use portable_contract::{CLIENT_GRACE_MS, MAX_LINE_BYTES};
    use serde_json::{Value, json};

    use super::{
        Answered, Arrival, Ingress, Line, Note, Served, Trail, held_by_source, next_line, serve,
        serve_arrivals,
    };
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

    /// G3: an ingress hands over each line of its input once and in order, a line over the bound as no line and a
    /// last line with no line feed at the input's end, and no arrival is stamped earlier than the one before it.
    #[test]
    fn an_ingress_hands_over_each_line_in_order_with_its_arrival() {
        let mut input = b"first\n".to_vec();
        input.extend(vec![b'x'; MAX_LINE_BYTES]);
        input.extend_from_slice(b"\n\n");
        let long = vec![b'z'; super::INGRESS_BYTES + 1];
        input.extend_from_slice(&long);
        input.extend_from_slice(b"\nlast");
        let started = std::time::Instant::now();
        let arrivals = drained(Ingress::start(std::io::Cursor::new(input)).unwrap());
        let lines: Vec<Option<&[u8]>> = arrivals
            .iter()
            .map(|arrival| arrival.line.as_deref())
            .collect();
        let expected: [Option<&[u8]>; 5] =
            [Some(b"first"), None, Some(b""), Some(&long), Some(b"last")];
        let lengths: Vec<Option<usize>> = lines.iter().map(|line| line.map(<[u8]>::len)).collect();
        assert!(lines == expected, "the lines' lengths: {lengths:?}");
        let mut previous = started;
        for arrival in &arrivals {
            assert!(arrival.at >= previous);
            previous = arrival.at;
        }
    }

    /// A reader that counts the bytes it has handed out.
    struct Counted<R>(R, Arc<AtomicUsize>);

    impl<R: Read> Read for Counted<R> {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            let read = self.0.read(buffer)?;
            self.1.fetch_add(read, Ordering::SeqCst);
            Ok(read)
        }
    }

    /// G3: while the gateway takes no line, an ingress reads no further than its bound: of 1,024 lines of 4,112 bytes
    /// and a line feed it holds 255, 16 bytes short of 1 MiB, and reads one more, which waits for room. Through a
    /// reader that fills 4,096 bytes at a time it has then read 258 fills. An ingress with no byte bound would read
    /// the whole input, one that let a line in while no more than the bound was held, or while less than it was,
    /// would read a line more, and one that counted the line feeds would stop a line sooner. Every line still arrives
    /// once the gateway takes them.
    #[test]
    fn an_ingress_reads_no_further_than_its_bound_ahead_of_the_gateway() {
        let mut line = vec![b'a'; 4112];
        line.push(b'\n');
        let input = std::io::Cursor::new(line.repeat(1024));
        let read = Arc::new(AtomicUsize::new(0));
        let counted = Counted(input, Arc::clone(&read));
        let ingress = Ingress::start(BufReader::with_capacity(4096, counted)).unwrap();
        assert_eq!(settled(&read, 258 * 4096), 258 * 4096);
        assert_eq!(settled(&ingress.room.stamped, 256), 256);
        // Each line is stamped as the thread reads it, the 256th too, which then waits for room: the lines read
        // before the thread stopped arrived before now. A stamp taken where the gateway takes a line, or behind the
        // wait for room, would fall behind it.
        let taken = Instant::now();
        let arrivals = drained(ingress);
        assert_eq!(arrivals.len(), 1024);
        assert!(arrivals[..256].iter().all(|arrival| arrival.at <= taken));
        assert_eq!(read.load(Ordering::SeqCst), 1024 * 4113);
    }

    /// The line bound applies to empty lines.
    #[test]
    fn an_ingress_holds_no_more_than_1024_lines_ahead_of_the_gateway() {
        let input = std::io::Cursor::new(vec![b'\n'; 4096]);
        let read = Arc::new(AtomicUsize::new(0));
        let counted = Counted(input, Arc::clone(&read));
        let ingress = Ingress::start(BufReader::with_capacity(1, counted)).unwrap();
        assert_eq!(settled(&read, 1025), 1025);
        assert_eq!(drained(ingress).len(), 4096);
    }

    /// A line longer than the byte bound counts as the whole bound: behind a short line, a line that ends at 2 MiB of
    /// input waits until the short one is taken, so the thread has read exactly 2 MiB, through a reader of 4,096
    /// bytes; once it is let in, the line of 4,095 bytes behind it is read and waits beside it, and the line behind
    /// that is not read. A thread that counted the long line as no bytes, or let it in while less than the bound was
    /// held, would read on at the first point, and one that let it in and then counted it as 4,095 bytes or more short
    /// of the bound would read on at the second; one that held it to the bound like any line would wait for room that
    /// never comes. Then all four arrive whole.
    #[test]
    fn an_ingress_counts_a_line_longer_than_its_bound_as_the_whole_bound() {
        let mut input = b"a\n".to_vec();
        input.extend(vec![b'x'; (2 << 20) - 3]);
        input.push(b'\n');
        input.extend(vec![b'y'; 4095]);
        input.extend_from_slice(b"\nnext\n");
        let read = Arc::new(AtomicUsize::new(0));
        let counted = Counted(std::io::Cursor::new(input), Arc::clone(&read));
        let mut ingress = Ingress::start(BufReader::with_capacity(4096, counted)).unwrap();
        assert_eq!(settled(&read, 2 << 20), 2 << 20);
        let short = ingress.next().unwrap().unwrap();
        assert_eq!(short.line.as_deref(), Some(b"a".as_slice()));
        assert_eq!(settled(&read, (2 << 20) + 4096), (2 << 20) + 4096);
        let lengths: Vec<usize> = drained(ingress)
            .iter()
            .map(|arrival| arrival.line.as_ref().map_or(0, Vec::len))
            .collect();
        assert_eq!(lengths, [(2 << 20) - 3, 4095, 4]);
    }

    /// The oversized line holds the full `INGRESS_BYTES` budget, so even an empty line waits for admission.
    #[test]
    fn an_empty_line_waits_behind_a_line_longer_than_the_bound() {
        let mut input = vec![b'x'; super::INGRESS_BYTES + 1];
        input.extend_from_slice(b"\n\n");
        input.extend(vec![b'y'; 4095]);
        input.push(b'\n');
        let read = Arc::new(AtomicUsize::new(0));
        let counted = Counted(std::io::Cursor::new(input), Arc::clone(&read));
        let ingress = Ingress::start(BufReader::with_capacity(4096, counted)).unwrap();
        assert_eq!(settled(&read, 257 * 4096), 257 * 4096);
        let lengths: Vec<usize> = drained(ingress)
            .iter()
            .map(|arrival| arrival.line.as_ref().map_or(0, Vec::len))
            .collect();
        assert_eq!(lengths, [super::INGRESS_BYTES + 1, 0, 4095]);
    }

    /// G3: a line that waits for room is let in only once it fits beside the lines still held, and the bound is 1 MiB
    /// to the byte. 256 lines of 4,096 bytes fill the bound exactly, so the line of 8,192 bytes behind them is read,
    /// the 257th stamp, and waits. One line taken leaves it 4,096 bytes short of room, so it waits on and the thread
    /// reads no further. A second line taken leaves room for exactly it: the thread lets it in and reads the empty
    /// line behind it, the 258th stamp, which counts one byte and waits in its turn, with the last line unread. A
    /// thread that let the waiting line in at the first hand-over, or whose hand-over gave back more than the line
    /// taken, would read on at the first point; one whose bound were a byte more than 1 MiB would read on at the
    /// second. Then every line arrives whole and in order.
    #[test]
    fn an_ingress_lets_a_waiting_line_in_only_once_it_fits() {
        let mut line = vec![b'a'; 4096];
        line.push(b'\n');
        let mut input = line.repeat(256);
        input.extend(vec![b'w'; 8192]);
        input.extend_from_slice(b"\n\nlast\n");
        let mut ingress = Ingress::start(std::io::Cursor::new(input)).unwrap();
        assert_eq!(settled(&ingress.room.stamped, 257), 257);
        let first = ingress.next().unwrap().unwrap();
        assert_eq!(settled(&ingress.room.stamped, 257), 257);
        let second = ingress.next().unwrap().unwrap();
        assert_eq!(settled(&ingress.room.stamped, 258), 258);
        let lengths: Vec<usize> = [first, second]
            .into_iter()
            .chain(drained(ingress))
            .map(|arrival| arrival.line.as_ref().map_or(0, Vec::len))
            .collect();
        let mut expected = vec![4096; 256];
        expected.extend([8192, 0, 4]);
        assert_eq!(lengths, expected);
    }

    /// A reader that hands out `first` and then panics.
    struct Panicking(Option<&'static [u8]>);

    impl Read for Panicking {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            let first = self.0.take().expect("the input's reader panics");
            buffer[..first.len()].copy_from_slice(first);
            Ok(first.len())
        }
    }

    /// An ingress whose reader panics hands the line before the panic on, then an error in place of the input's end,
    /// then nothing. One that took the panic for the end would let the gateway end as if its input had.
    #[test]
    fn an_ingress_whose_reader_panics_ends_with_an_error() {
        let mut ingress = Ingress::start(BufReader::new(Panicking(Some(b"first\n")))).unwrap();
        let first = ingress.next().unwrap().unwrap();
        assert_eq!(first.line.as_deref(), Some(b"first".as_slice()));
        let error = ingress.next().unwrap().expect_err("the panic is an error");
        assert_eq!(error.to_string(), "the input's reader panicked");
        assert!(ingress.next().is_none());
    }

    /// An ingress whose read fails hands the line before the failure on, then the failure, once, and then nothing:
    /// its thread ended at the failed read. A thread that read on behind the failure would hand on a second one.
    #[test]
    fn an_ingress_whose_read_fails_hands_the_error_on_once_and_ends() {
        let input = BufReader::new(b"first\n".as_slice().chain(Failing));
        let mut ingress = Ingress::start(input).unwrap();
        let first = ingress.next().unwrap().unwrap();
        assert_eq!(first.line.as_deref(), Some(b"first".as_slice()));
        let error = ingress.next().unwrap().expect_err("the failed read");
        assert_eq!(error.to_string(), "the input is gone");
        assert!(ingress.next().is_none());
    }

    /// A reader that sends on `dropped` when it is dropped.
    struct Dropped<R>(R, std::sync::mpsc::Sender<()>);

    impl<R: Read> Read for Dropped<R> {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.0.read(buffer)
        }
    }

    impl<R> Drop for Dropped<R> {
        fn drop(&mut self) {
            let _ = self.1.send(());
        }
    }

    /// An ingress that is dropped while its thread waits for room ends the thread, which drops its reader. A thread
    /// that the drop did not wake would hold its reader and wait for ever. Its 256 lines of 4,096 bytes and a line
    /// feed fill the byte bound exactly, so the thread reads the 257th, 258 fills in all, before it waits; one that
    /// refused a line that fits the bound exactly would stop a line sooner.
    #[test]
    fn a_dropped_ingress_ends_its_thread() {
        let mut line = vec![b'a'; 4096];
        line.push(b'\n');
        let read = Arc::new(AtomicUsize::new(0));
        let (dropped, ended) = std::sync::mpsc::channel();
        let input = Dropped(
            Counted(std::io::Cursor::new(line.repeat(512)), Arc::clone(&read)),
            dropped,
        );
        let ingress = Ingress::start(BufReader::with_capacity(4096, input)).unwrap();
        assert_eq!(settled(&read, 258 * 4096), 258 * 4096);
        drop(ingress);
        assert!(
            ended.recv_timeout(Duration::from_secs(10)).is_ok(),
            "the thread held its reader"
        );
    }

    /// The bytes `read` counts once they reach `at_least` and then stay the same for five readings 20 ms apart. A count
    /// that has not reached `at_least` after 10 s fails the test, and so does one that never holds still.
    fn settled(read: &AtomicUsize, at_least: usize) -> usize {
        let deadline = Instant::now() + Duration::from_secs(10);
        let (mut last, mut same) = (usize::MAX, 0);
        while Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
            let now = read.load(Ordering::SeqCst);
            same = if now == last { same + 1 } else { 0 };
            last = now;
            if now >= at_least && same >= 5 {
                return now;
            }
        }
        assert!(
            last >= at_least,
            "the ingress read {last} bytes, short of {at_least}"
        );
        panic!("the ingress was still reading at {last} bytes");
    }

    /// Every arrival of `ingress`, taken on a thread of its own so that an ingress that never hands one over fails
    /// the test after 10 s and does not hang it.
    fn drained(ingress: Ingress) -> Vec<Arrival> {
        let (sender, arrivals) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = sender.send(ingress.map(Result::unwrap).collect::<Vec<_>>());
        });
        arrivals
            .recv_timeout(Duration::from_secs(10))
            .expect("the ingress handed every line over")
    }

    /// An ingress whose input fails behind a line hands the error on behind that line: `serve_arrivals` answers the
    /// line, logs it and ends with the error, logging no `input_ended`, as `serve` does. An ingress that took the
    /// failure for the input's end would let the gateway exit as if its input had ended.
    #[test]
    fn an_input_that_fails_behind_a_line_ends_serve_arrivals_with_its_error() {
        let line = unbound_read("r-1");
        let input = BufReader::new(io::Cursor::new(line.into_bytes()).chain(Failing));
        let arrivals = Ingress::start(input).unwrap();
        let (mut gateway, mut output, mut log) = (unbound(), Vec::new(), Vec::new());
        let served = ready(serve_arrivals(
            &mut gateway,
            arrivals,
            &mut output,
            &mut log,
        ));
        let error = served.expect_err("the input's failure ended the serving");
        assert_eq!(error.to_string(), "the input is gone");
        assert_eq!(values(&output), [denied("r-1")]);
        let logged: Vec<(Value, Value)> = values(&log)
            .into_iter()
            .map(|note| (note["event"].clone(), note["request_id"].clone()))
            .collect();
        assert_eq!(logged, [(json!("answered"), json!("r-1"))]);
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
        assert_eq!(
            notes(&log),
            [
                faulted(None, "unread", None),
                faulted(None, "not_json", None),
                faulted(None, "not_json", None),
                faulted(Some("f-1"), "unknown_member", None),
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
        let mut note = json!({"event": "answered", "outcome": outcome, "wait_us": 0});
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

    #[test]
    fn an_output_whose_flush_fails_ends_serve_with_its_error_and_no_answer_logged() {
        let input = unbound_read("r-1");
        let (mut gateway, mut log) = (unbound(), Vec::new());
        let output = io::BufWriter::new(Failing);
        let served = ready(serve(&mut gateway, input.as_bytes(), output, &mut log));
        let error = served.expect_err("the output's flush ended serve");
        assert_eq!(error.to_string(), "the writer is gone");
        assert_eq!(String::from_utf8(log).unwrap(), "");
    }

    #[test]
    fn an_arrivals_debug_form_leaves_out_its_line() {
        let at = Instant::now();
        let one = Arrival {
            line: Some(b"h-one".to_vec()),
            at,
        };
        let other = Arrival {
            line: Some(b"h-two".to_vec()),
            at,
        };
        assert_eq!(format!("{one:?}"), format!("{other:?}"));
        assert_eq!(format!("{one:#?}"), format!("{other:#?}"));
    }

    #[test]
    fn the_contract_document_states_the_grace_a_shed_line_waited_past() {
        let document = include_str!("../../../docs/portable-contract.md");
        let joined = document.split_whitespace().collect::<Vec<_>>().join(" ");
        let stated =
            format!("waited since that read longer than its deadline and {CLIENT_GRACE_MS} ms");
        assert!(joined.contains(&stated), "the document states {stated:?}");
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
                json!({"request_id": "b-1", "refusal": "unsupported_version", "versions": [1, 2]}),
                json!({"request_id": "f-1", "refusal": "malformed_request"}),
                json!({"request_id": "f-2", "results": [], "sources": [{"source": "other", "outcome": "denied"}]}),
            ]
        );
        assert_eq!(
            notes(&log),
            [
                answered(Some("b-1"), "unsupported_version"),
                faulted(Some("f-1"), "not_served", Some("candidates")),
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
                faulted(None, "unread", None),
                answered(Some("r-1"), "denied"),
                json!({"event": "input_ended"}),
            ]
        );
    }

    /// The log's `answered` line of a line refused with `malformed_request`.
    fn faulted(request_id: Option<&str>, what: &str, member: Option<&str>) -> Value {
        let mut note = answered(request_id, "malformed_request");
        note["fault"] = json!({"what": what});
        if let Some(member) = member {
            note["fault"]["member"] = json!(member);
        }
        note
    }

    /// Serves `lines` on an unbound gateway and holds each to its row: the log's line names the row's fault, and the
    /// answer is, byte for byte, the refusal alone with the row's request id.
    fn assert_faults(rows: &[(String, Option<&str>, &str, Option<&str>)]) {
        let input: String = rows.iter().map(|(line, ..)| format!("{line}\n")).collect();
        let (mut gateway, mut output, mut log) = (unbound(), Vec::new(), Vec::new());
        let served = ready(serve(&mut gateway, input.as_bytes(), &mut output, &mut log));
        assert_eq!(served.unwrap(), Served::Ended);
        let notes = notes(&log);
        assert_eq!(notes.len(), rows.len() + 1, "one line for each answer");
        for ((line, request_id, what, member), note) in rows.iter().zip(&notes) {
            let shown: String = line.chars().take(200).collect();
            assert_eq!(*note, faulted(*request_id, what, *member), "{shown}");
        }
        let answers: String = rows
            .iter()
            .map(|(_, request_id, ..)| match request_id {
                Some(id) => {
                    format!("{{\"request_id\":\"{id}\",\"refusal\":\"malformed_request\"}}\n")
                }
                None => "{\"refusal\":\"malformed_request\"}\n".to_owned(),
            })
            .collect();
        assert_eq!(String::from_utf8(output).unwrap(), answers);
    }

    /// Sixteen lines a host's author can write in a first hour, each with one fault put into it by hand: the log
    /// names the rule the line broke and, where the contract's table holds the member at fault, the member. A
    /// gateway that computed the fault and left it off its log fails at the first row, and so does one that wrote
    /// it on the answer.
    #[test]
    #[rustfmt::skip]
    fn the_log_names_the_fault_of_each_of_sixteen_refused_lines() {
        let bind = |id: &str, body: &str| format!(r#"{{"bind":{{"request_id":"{id}",{body}}}}}"#);
        let find = |id: &str, body: &str| format!(r#"{{"find":{{"request_id":"{id}","handle":"h",{body}}}}}"#);
        let read = |id: &str, body: &str| {
            format!(r#"{{"read":{{"request_id":"{id}","handle":"h","source":"memory","key":"k",{body}}}}}"#)
        };
        let rest = r#""workspace":"ws","principal":"p","host_session":"s","sources":["memory"],"operations":["find","read"]"#;
        let rows = [
            (bind("m01", &format!(r#""versions":1,{rest}"#)), Some("m01"), "wrong_type", Some("versions")),
            (bind("m02", r#""versions":[1],"workspace":"ws","principal":"p","sources":["memory"],"operations":["find"]"#),
                Some("m02"), "missing_member", Some("host_session")),
            (bind("m03", &format!(r#""versions":[1],{rest},"existing_project":true"#)),
                Some("m03"), "out_of_range", Some("existing_project")),
            (bind("m04", &format!(r#""versions":[1],{rest},"directory":"src/app""#)),
                Some("m04"), "out_of_range", Some("directory")),
            (bind("m05", r#""versions":[1],"workspace":"ws","principal":"p","host_session":"s","sources":["Memory"],"operations":["find"]"#),
                Some("m05"), "out_of_range", Some("sources")),
            (find("m06", r#""query":"tabs","sources":["memory"],"limit":5"#),
                Some("m06"), "missing_member", Some("deadline_ms")),
            (find("m07", r#""query":"tabs","sources":["memory"],"limit":50,"deadline_ms":500"#),
                Some("m07"), "out_of_range", Some("limit")),
            (find("m08", r#""query":"tabs","sources":"memory","limit":5,"deadline_ms":500"#),
                Some("m08"), "wrong_type", Some("sources")),
            (find("m09", r#""query":"tabs","sources":["memory"],"limit":5,"deadline_ms":500,"workspace":"ws""#),
                Some("m09"), "unknown_member", None),
            (find("m10", r#""query":"tabs","sources":["memory"],"limit":5,"deadline_ms":10000"#),
                Some("m10"), "out_of_range", Some("deadline_ms")),
            (find("m11", r#""query":"tabs","sources":["memory"],"limit":5.0,"deadline_ms":500"#),
                Some("m11"), "wrong_type", Some("limit")),
            (read("m12", r#""deadline_ms":500"#), Some("m12"), "missing_member", Some("revision")),
            (read("m13", r#""revision":null,"deadline_ms":500"#), Some("m13"), "wrong_type", Some("revision")),
            // No outer member names an operation, so the line yields no request id either.
            (r#"{"request_id":"m14","handle":"h","query":"tabs","sources":["memory"],"limit":5,"deadline_ms":500}"#.to_owned(),
                None, "no_operation", None),
            // The comma ahead of the closing brace is no JSON.
            (find("m15", r#""query":"tabs","sources":["memory"],"limit":5,"deadline_ms":500,"#), None, "not_json", None),
            (find("m16", r#""query":"tabs","sources":["memory"],"limit":4294967296,"deadline_ms":500"#),
                Some("m16"), "out_of_range", Some("limit")),
        ];
        assert_faults(&rows);
    }

    /// A `reach` ahead of any Bind is `denied` from the gateway's own state, as a Read is, and one that does not decode is
    /// refused by the rule it broke. A gateway of version 1 alone refuses the first line too.
    #[test]
    fn a_reach_ahead_of_any_bind_is_denied_and_a_malformed_one_is_refused() {
        let reach = |id: &str, sources: &str| {
            format!(r#"{{"reach":{{"request_id":"{id}","handle":"h","sources":{sources}}}}}"#)
        };
        let input = reach("h-1", r#"[{"source":"team","workspace":"ws-9"}]"#);
        let (mut gateway, mut output, mut log) = (unbound(), Vec::new(), Vec::new());
        let served = ready(serve(&mut gateway, input.as_bytes(), &mut output, &mut log));
        assert_eq!(served.unwrap(), Served::Ended);
        assert_eq!(values(&output), [denied("h-1")]);
        assert_eq!(notes(&log)[0], answered(Some("h-1"), "denied"));
        assert_faults(&[(
            reach("h-2", "[]"),
            Some("h-2"),
            "out_of_range",
            Some("sources"),
        )]);
    }

    /// A line over 64 KiB is not read a second time for its member: a value out of its range names the member as on a
    /// short line, and so it does in a request written as a list of its values, where a short line reads
    /// `no_operation`; a missing, a repeated or a wrongly typed member and a list past its bound name none, and an
    /// integer past 32 bits, an operation whose value is no object and a bare operation word are of another type.
    /// Whether a line of another outer form is JSON is still read to its end, as the two lines that differ in their
    /// last byte alone show. The bound itself is held by the line of 65,536 bytes and the one a byte longer.
    #[test]
    fn the_log_names_the_fault_of_a_line_too_long_to_be_read_twice() {
        let long = "x".repeat(70_000);
        let find = |id: &str, query: &str, body: &str| {
            format!(r#"{{"find":{{"request_id":"{id}","handle":"h","query":"{query}",{body}}}}}"#)
        };
        let sources = vec![r#""memory""#; 17].join(",");
        let unended = find("n", "", r#""sources":["memory"],"limit":5"#);
        let missing_at = |length: usize| {
            let query = "x".repeat(length - unended.len());
            find("n", &query, r#""sources":["memory"],"limit":5"#)
        };
        assert_eq!(missing_at(65_536).len(), 65_536);
        let long_find = |id: &str, body: &str| find(id, &long, body);
        let padded = |id: &str, body: &str| find(id, "", body) + &" ".repeat(70_000);
        #[rustfmt::skip]
        let rows = [
            (long_find("n01", r#""sources":["memory"],"limit":5,"deadline_ms":500"#), Some("n01"), "out_of_range", Some("query")),
            (long_find("n02", r#""sources":["memory"],"limit":5"#), Some("n02"), "missing_member", None),
            (long_find("n03", r#""sources":["memory"],"limit":5,"limit":5,"deadline_ms":500"#), Some("n03"), "repeated_member", None),
            (long_find("n04", r#""sources":["memory"],"limit":"5","deadline_ms":500"#), Some("n04"), "wrong_type", None),
            (long_find("n05", r#""sources":["memory"],"limit":4294967296,"deadline_ms":500"#), Some("n05"), "wrong_type", None),
            (long_find("n06", &format!(r#""sources":[{sources}],"limit":5,"deadline_ms":500"#)), Some("n06"), "out_of_range", None),
            (long_find("n07", r#""workspace":"ws""#), Some("n07"), "unknown_member", None),
            (long_find("n08", r#""sources":["memory"],"limit":1e999,"deadline_ms":500"#), Some("n08"), "wrong_type", None),
            (long_find("n09", r#""sources":["memory"],"limit":5,"deadline_ms":500,"candidates":[["memory","k",1,[],5]]"#), Some("n09"), "wrong_type", None),
            (padded("n10", r#""sources":["memory"],"limit":5,"deadline_ms":500,"candidates":[["memory","k",1,[]]]"#), Some("n10"), "wrong_type", None),
            (format!(r#"{{"find":"{long}"}}"#), None, "wrong_type", None),
            (format!(r#"{{"read":["r","h","memory","k",4,500]}}{}"#, " ".repeat(70_000)), None, "wrong_type", None),
            // The same list with an empty key: the range is weighed ahead of the form.
            (format!(r#"{{"read":["r","h","memory","",4,500]}}{}"#, " ".repeat(70_000)), None, "out_of_range", Some("key")),
            (format!(r#"{{"write":["r","h","memory","w",500]}}{}"#, " ".repeat(70_000)), None, "out_of_range", None),
            (format!(r#""bind"{}"#, " ".repeat(70_000)), None, "wrong_type", None),
            (format!(r#"{{"erase":{{"request_id":"n11","query":"{long}"}}}}"#), Some("n11"), "no_operation", None),
            (format!(r#"["{long}"]"#), None, "no_operation", None),
            (format!(r#"["{long}"}}"#), None, "not_json", None),
            (missing_at(65_536), Some("n"), "missing_member", Some("deadline_ms")),
            (missing_at(65_537), Some("n"), "missing_member", None),
        ];
        assert_faults(&rows);
    }

    /// The trail's line (prototype of the outside seat h588): the take-up's wall time, the count of records of each
    /// source that the answer held in the order in which the sources first stand, and the source that an `end` ended.
    /// The expected lines are written out by hand; a trail that named a key, a handle or a workspace would not equal
    /// them.
    #[test]
    fn a_trail_line_names_the_time_the_count_of_each_source_and_the_ended_source() {
        let result = |source: &str, key: &str| portable_contract::FindResult {
            source: source.to_owned(),
            key: key.to_owned(),
            revision: 1,
            label: None,
            provenance: None,
        };
        let results = [
            result("team", "k-1"),
            result("memory", "k-2"),
            result("team", "k-3"),
        ];
        let found = Answered {
            trail: Some(Trail {
                held: held_by_source(&results),
                ended: None,
            }),
            ..Answered::of(&json!({}), Some("f-1".to_owned()), "complete".to_owned()).unwrap()
        };
        let (took, waited) = (Duration::from_micros(7), Duration::from_micros(3));
        let line = Note::answered(&found, took, waited).with_trail(&found, 1_798_846_166_390);
        assert_eq!(
            serde_json::to_string(&line).unwrap(),
            r#"{"event":"answered","request_id":"f-1","outcome":"complete","duration_us":7,"wait_us":3,"at_ms":1798846166390,"held":{"team":2,"memory":1}}"#
        );
        let ended = Answered {
            trail: Some(Trail {
                held: Vec::new(),
                ended: Some("team".to_owned()),
            }),
            ..Answered::of(&json!({}), Some("e-1".to_owned()), "ended".to_owned()).unwrap()
        };
        let line = Note::answered(&ended, took, waited).with_trail(&ended, 5);
        assert_eq!(
            serde_json::to_string(&line).unwrap(),
            r#"{"event":"answered","request_id":"e-1","outcome":"ended","duration_us":7,"wait_us":3,"at_ms":5,"source":"team"}"#
        );
        let denied = Answered::of(&json!({}), Some("f-2".to_owned()), "denied".to_owned()).unwrap();
        let line = Note::answered(&denied, took, waited).with_trail(&denied, 5);
        assert_eq!(
            serde_json::to_string(&line).unwrap(),
            r#"{"event":"answered","request_id":"f-2","outcome":"denied","duration_us":7,"wait_us":3,"at_ms":5}"#
        );
    }

    /// PROTOTYPE of the outside seat h588. An ingress notes each `end` that it has read, with its handle and its
    /// source, and drops the note when it hands the line over: behind the hand-over of the first `end` the second
    /// alone stands ahead, and behind the second's none. An `end` of [`END_AHEAD_BYTES`] or more is not looked at. An
    /// ingress that kept a note past its hand-over would still name `h-1` behind the second line, and one that
    /// noted a line by its first member alone would name `h-4`, whose line the decoder refuses.
    #[test]
    fn an_ingress_notes_each_end_it_has_read_and_drops_the_note_at_the_hand_over() {
        let padding = " ".repeat(super::END_AHEAD_BYTES);
        let input = [
            r#"{"read":{"request_id":"r-1","handle":"h-1","source":"team","key":"k","revision":1,"deadline_ms":5}}"#,
            r#"{"end":{"request_id":"e-1","handle":"h-1","source":"team"}}"#,
            r#"{"end":{"request_id":"e-2","handle":"h-2"}}"#,
            &format!(r#"{{"end":{{"request_id":"e-3","handle":"h-3"}}}}{padding}"#),
            r#"{"end":{"request_id":"e-4","handle":"h-4","source":"memory"}}"#,
            "no request",
        ]
        .join("\n");
        let read = Arc::new(AtomicUsize::new(0));
        let counted = Counted(
            std::io::Cursor::new(input.clone().into_bytes()),
            Arc::clone(&read),
        );
        let mut ingress = Ingress::start(BufReader::new(counted)).unwrap();
        settled(&read, input.len());
        let ends = ingress.ends_ahead();
        let stands = |handle: &str, source: Option<&str>| {
            ends.any(|noted, of| noted == handle && of == source)
        };
        assert!(stands("h-1", Some("team")) && stands("h-2", None));
        assert!(!stands("h-3", None) && !stands("h-4", Some("memory")));
        assert!(ingress.next().is_some() && ingress.next().is_some());
        assert!(!stands("h-1", Some("team")) && stands("h-2", None));
        assert!(ingress.next().is_some());
        assert!(!stands("h-2", None));
        assert_eq!(drained(ingress).len(), 3);
    }
}
