//! The `gateway` subcommand of `eidnara-host` beside a reader of its standard error that has stopped reading.
//!
//! The contract's framing gives the gateway two outputs, answers alone on standard output and its log on standard
//! error, and says that it exits at the end of its input. `serve` writes one log line behind each answer and ignores
//! a write to the log that fails. A write that blocks does not fail: where standard error is a pipe and its reader
//! stops (a host that pipes the stream and reads it late or never, a log collector that is paused), the pipe fills
//! after some hundreds of answers, the gateway blocks in the log line of the answer it has just written, and it
//! reads no further line. Each later request then gets no answer, and the process does not exit at the end of its
//! input, until somebody reads the log.
//!
//! The lines here are Reads before any Bind, which the gateway answers `denied` from its own state, and a Bind of a
//! gateway with no data directory, which it answers `daemon_unreachable`, so the tests need no daemon. Found by the
//! outside seat `outside-attack-faults` (h21) of the portable memory interface campaign; its probes and figures
//! stand in its finding.

#![cfg(unix)]
#![forbid(unsafe_code)]

use std::io::{BufRead as _, BufReader, PipeReader, PipeWriter, Write as _};
use std::path::Path;
use std::process::{Child, ChildStdout, Command, ExitStatus, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The lines of one session. Their log lines hold about 740 KiB together, eleven times the 64 KiB a pipe holds
/// unless its owner asks for more.
const LINES: usize = 4_096;

/// The longest the test waits for one answer and for the exit. A served line takes under a millisecond.
const WAIT: Duration = Duration::from_secs(10);

/// A gateway process that is killed and reaped when the test ends, also by a failed assertion.
struct Gateway(Child);

impl Gateway {
    /// The process's exit status. A process that stays for `WAIT` fails the test and is killed.
    fn exit(&mut self) -> ExitStatus {
        let deadline = Instant::now() + WAIT;
        loop {
            if let Some(status) = self.0.try_wait().expect("the process's status") {
                return status;
            }
            assert!(
                Instant::now() < deadline,
                "the process had not exited {WAIT:?} after the last answer of its input"
            );
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// The request id of line `number`: 107 bytes, so that each log line holds about 185.
fn request_id(number: usize) -> String {
    format!("r-{number:04}-{}", "x".repeat(100))
}

fn read_request(number: usize, handle: &str, key: &str) -> Value {
    json!({"read": {"request_id": request_id(number), "handle": handle, "source": "memory",
        "key": key, "revision": 1, "deadline_ms": 1000}})
}

fn spawn_gateway(root: &Path, stderr: impl Into<Stdio>) -> Child {
    Command::new(BIN)
        .arg("gateway")
        .env_clear()
        .env("XDG_DATA_HOME", root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(stderr)
        .spawn()
        .expect("eidnara-host gateway starts")
}

/// The answer lines of `output`, read by a thread of their own, so that a test waits for each with a bound: a
/// gateway that stops answering leaves a read of its output blocked.
fn answers(output: ChildStdout) -> mpsc::Receiver<String> {
    let (sender, answers) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines() {
            let Ok(line) = line else { break };
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    answers
}

/// A pipe filled with blank lines: a write to it waits until somebody reads the other end.
fn full_pipe() -> (PipeReader, PipeWriter) {
    let (reader, mut writer) = std::io::pipe().expect("a pipe for standard error");
    let flags = rustix::fs::fcntl_getfl(&writer).expect("the pipe's flags");
    rustix::fs::fcntl_setfl(&writer, flags | rustix::fs::OFlags::NONBLOCK)
        .expect("a writer that fails at once");
    loop {
        match writer.write(b"\n") {
            Ok(_) => {}
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => break,
            Err(error) => panic!("the pipe does not fill: {error}"),
        }
    }
    rustix::fs::fcntl_setfl(&writer, flags).expect("a writer that waits");
    (reader, writer)
}

/// Every line gets its answer, and the process exits 0 at the end of its input, while standard error is a pipe
/// that nobody reads. A gateway whose log write waits for a reader answers the lines whose log fits the pipe, 353
/// of them on the host that found it, and then neither answers nor exits. The exit stays the 2 s out that it gives a
/// reader to come: one that leaves sooner, with 500 ms or with the 100 ms of a lifecycle command's error line, takes the
/// queued lines from a reader that comes inside the 2 s.
#[test]
fn every_line_is_answered_and_the_process_exits_while_nobody_reads_its_log() {
    let root = tempfile::tempdir().expect("a data root");
    let mut child = spawn_gateway(root.path(), Stdio::piped());
    let mut input = child.stdin.take().expect("standard input");
    let output = child.stdout.take().expect("standard output");
    // The read end stays open and unread to the end of the test: a closed one would fail the gateway's writes,
    // which it ignores.
    let _unread_log = child.stderr.take().expect("standard error");
    let mut gateway = Gateway(child);

    // The writer has its own thread: a gateway that stops reading its input leaves the write blocked, and the
    // process's end releases it. It tells the instant ahead of its close of the input, which no exit can precede.
    let (closing, closed) = mpsc::channel();
    std::thread::spawn(move || {
        for number in 0..LINES {
            let line = read_request(number, "h", "k");
            if writeln!(input, "{line}").is_err() {
                return;
            }
        }
        let _ = closing.send(Instant::now());
    });
    let answers = answers(output);

    for number in 0..LINES {
        let line = answers.recv_timeout(WAIT).unwrap_or_else(|_| {
            panic!(
                "line {number} of {LINES} had no answer within {WAIT:?} of the answer before it, \
                 with standard error a pipe that nobody reads"
            )
        });
        let answer: Value = serde_json::from_str(&line).expect("an answer line is JSON");
        assert_eq!(
            answer,
            json!({"request_id": request_id(number), "outcome": "denied"})
        );
    }

    let closed = closed.recv_timeout(WAIT).expect("the input's end");
    assert_eq!(gateway.exit().code(), Some(0));
    let took = closed.elapsed();
    assert!(
        took >= Duration::from_secs(2),
        "the exit came {took:?} behind the end of the input, with queued lines that nobody had read"
    );
}

/// A reader of standard error that keeps up sees what it saw before the log had a queue: one `answered` line behind
/// each answer, in the order of the answers, with the line's request id and outcome and no request text, and the
/// `input_ended` line last; no line is dropped, so none counts dropped lines. The lines go one at a time, each
/// behind the answer before it, while a thread of the test reads the log as it comes.
#[test]
fn a_reader_that_keeps_up_sees_every_log_line_in_order() {
    const SENT: usize = 2_048;
    let root = tempfile::tempdir().expect("a data root");
    let mut child = spawn_gateway(root.path(), Stdio::piped());
    let mut input = child.stdin.take().expect("standard input");
    let mut output = BufReader::new(child.stdout.take().expect("standard output"));
    let log = child.stderr.take().expect("standard error");
    let mut gateway = Gateway(child);
    let reader = std::thread::spawn(move || {
        BufReader::new(log)
            .lines()
            .map(|line| line.expect("a log line"))
            .collect::<Vec<String>>()
    });

    for number in 0..SENT {
        let line = read_request(number, "h-secret", "k-secret");
        writeln!(input, "{line}").expect("a request line");
        let mut answer = String::new();
        output.read_line(&mut answer).expect("an answer line");
        let answer: Value = serde_json::from_str(&answer).expect("an answer line is JSON");
        assert_eq!(answer["request_id"], request_id(number));
    }
    drop(input);
    assert_eq!(gateway.exit().code(), Some(0));

    let lines = reader.join().expect("the log's reader");
    assert_eq!(lines.len(), SENT + 1, "{:?}", lines.last());
    for (number, line) in lines[..SENT].iter().enumerate() {
        assert!(!line.contains("secret"), "{line}");
        let note: Value = serde_json::from_str(line).expect("a log line is JSON");
        assert_eq!(note["event"], "answered", "{line}");
        assert_eq!(note["request_id"], request_id(number), "{line}");
        assert_eq!(note["outcome"], "denied", "{line}");
    }
    assert_eq!(lines[SENT], r#"{"event":"input_ended"}"#);
}

/// A reader that stops and comes back loses lines, never their count: while nobody reads standard error the
/// gateway answers on and drops the log lines that find its queue full, and once the reader reads again a
/// `log_lines_dropped` line with their count is queued ahead of the next line. Where the count takes the last free
/// slot, that line is dropped too and counted in turn, and a second count stands ahead of a later line. Read in order,
/// each `answered` line names the next request id once the counts before it are added, and `input_ended` ends the
/// log. Each answer is awaited with a bound, so a gateway whose log write waits for the reader fails the test and
/// does not hold it.
#[test]
fn a_reader_that_comes_back_reads_the_count_of_the_lines_it_lost() {
    let (unread, read) = (LINES, 2_048);
    let root = tempfile::tempdir().expect("a data root");
    let mut child = spawn_gateway(root.path(), Stdio::piped());
    let mut input = child.stdin.take().expect("standard input");
    let answers = answers(child.stdout.take().expect("standard output"));
    let log = child.stderr.take().expect("standard error");
    let mut gateway = Gateway(child);
    let mut exchange = |number: usize| {
        let line = read_request(number, "h", "k");
        writeln!(input, "{line}").expect("a request line");
        let answer = answers.recv_timeout(WAIT).unwrap_or_else(|_| {
            panic!("line {number} had no answer within {WAIT:?}; the log has no reader before line {unread}")
        });
        let answer: Value = serde_json::from_str(&answer).expect("an answer line is JSON");
        assert_eq!(answer["request_id"], request_id(number));
    };
    (0..unread).for_each(&mut exchange);
    let reader = std::thread::spawn(move || {
        BufReader::new(log)
            .lines()
            .map(|line| line.expect("a log line"))
            .collect::<Vec<String>>()
    });
    (unread..unread + read).for_each(&mut exchange);
    drop(input);
    assert_eq!(gateway.exit().code(), Some(0));

    let lines = reader.join().expect("the log's reader");
    let (last, notes) = lines.split_last().expect("a log");
    assert_eq!(last, r#"{"event":"input_ended"}"#);
    let (mut next, mut counts, mut answered_behind_a_count) = (0, 0, false);
    for line in notes {
        let note: Value = serde_json::from_str(line).expect("a log line is JSON");
        if note["event"] == "log_lines_dropped" {
            let count = note["count"].as_u64().expect("a count");
            assert!(count > 0, "{line}");
            next += usize::try_from(count).unwrap();
            counts += 1;
        } else {
            assert_eq!(note["event"], "answered", "{line}");
            assert_eq!(note["request_id"], request_id(next), "{line}");
            next += 1;
            answered_behind_a_count |= counts > 0;
        }
    }
    assert_eq!(
        next,
        unread + read,
        "the lines and the counts cover every answer"
    );
    assert!(counts >= 1, "no line was dropped while nobody read the log");
    // An `answered` line behind a count shows that the log went on recording answers after its overflow.
    assert!(
        answered_behind_a_count,
        "the counts of dropped lines are followed by no answered line"
    );
}

/// The gateway's exit waits for its log's writer: a reader that comes 300 ms behind the end of the input, to a pipe
/// that was full when the gateway started, reads the line of each answer and then the line of the end. The 300 ms count
/// from this test's close of the input: a gateway that reads that end within 200 ms and gives the writer 100 ms has
/// exited by then, and its queued lines have ended with it. One that a loaded host slows past that can still pass.
#[test]
fn a_reader_that_comes_300_ms_behind_the_end_of_the_input_reads_every_queued_line() {
    let (log, full) = full_pipe();
    let root = tempfile::tempdir().expect("a data root");
    let ahead = a_late_reader_reads_every_queued_line(root.path(), log, full);
    assert_eq!(ahead, Vec::<String>::new());
}

/// The same where the pipe's writer does not wait, as one that a host has set to `O_NONBLOCK`: a full pipe then refuses
/// the log's writer at once. A gateway that drops the line there leaves the late reader none of the nine. The first line
/// quotes a data root of 100,000 bytes, more than a pipe holds, so the pipe takes it in parts: a gateway that drops or
/// repeats a part does not pass.
#[test]
fn a_late_reader_of_a_pipe_whose_writer_does_not_wait_reads_every_queued_line() {
    let (log, full) = full_pipe();
    let flags = rustix::fs::fcntl_getfl(&full).expect("the pipe's flags");
    rustix::fs::fcntl_setfl(&full, flags | rustix::fs::OFlags::NONBLOCK)
        .expect("a writer that fails at once");
    let relative = "x".repeat(100_000);
    let ahead = a_late_reader_reads_every_queued_line(Path::new(&relative), log, full);
    let notice = format!(
        "eidnara-host gateway: no data directory (XDG_DATA_HOME=\"{relative}\" is not an absolute path; a harness \
         given this value goes by $HOME/.local/share), so Bind answers daemon_unreachable"
    );
    assert!(
        ahead == [notice],
        "the notice arrived cut or not once: {:?} bytes",
        ahead.iter().map(String::len).collect::<Vec<_>>()
    );
}

/// The exit's wait holds the count of the lines that found the queue full, too. The pipe was full when the gateway
/// started, so its log keeps the lines that its queue holds and owes a count of the rest, the line of the input's end
/// among them, with no slot free for that count when the input ends. A reader that comes 300 ms behind that end reads
/// the kept lines in order and then the count, and the two cover every line. A gateway that tries the count once at its
/// exit leaves the reader none.
#[test]
fn a_late_reader_of_a_log_that_overflowed_reads_the_queued_lines_and_the_count_of_the_rest() {
    let (log, full) = full_pipe();
    let root = tempfile::tempdir().expect("a data root");
    let lines = a_late_reader_s_log(root.path(), log, full, LINES);
    let (count, kept) = lines.split_last().expect("a log");
    for (number, line) in kept.iter().enumerate() {
        let note: Value = serde_json::from_str(line).expect("a log line is JSON");
        assert_eq!(note["event"], "answered", "{line}");
        assert_eq!(note["request_id"], request_id(number), "{line}");
    }
    let rest = u64::try_from(LINES + 1 - kept.len()).expect("a count");
    assert_eq!(
        serde_json::from_str::<Value>(count).expect("a log line is JSON"),
        json!({"event": "log_lines_dropped", "count": rest}),
        "behind {} kept lines",
        kept.len()
    );
}

/// Reads the log of a gateway from 300 ms behind the end of its input, holds its last nine lines to be the gateway's own
/// and returns the plain lines ahead of them.
fn a_late_reader_reads_every_queued_line(
    root: &Path,
    log: PipeReader,
    full: PipeWriter,
) -> Vec<String> {
    const SENT: usize = 8;
    let mut ahead = a_late_reader_s_log(root, log, full, SENT);
    let own = ahead.iter().position(|line| line.starts_with('{'));
    let lines = ahead.split_off(own.unwrap_or(ahead.len()));
    assert_eq!(lines.len(), SENT + 1, "{lines:?}");
    for (number, line) in lines[..SENT].iter().enumerate() {
        let note: Value = serde_json::from_str(line).expect("a log line is JSON");
        assert_eq!(note["event"], "answered", "{line}");
        assert_eq!(note["request_id"], request_id(number), "{line}");
    }
    assert_eq!(lines[SENT], r#"{"event":"input_ended"}"#);
    ahead
}

/// The lines, the blank ones apart, that a reader reads who comes to the log of a gateway 300 ms behind the end of its
/// input of `sent` Reads. The gateway has answered each Read and exits 0.
fn a_late_reader_s_log(root: &Path, log: PipeReader, full: PipeWriter, sent: usize) -> Vec<String> {
    let mut child = spawn_gateway(root, full);
    let mut input = child.stdin.take().expect("standard input");
    let answers = answers(child.stdout.take().expect("standard output"));
    let mut gateway = Gateway(child);
    for number in 0..sent {
        let line = read_request(number, "h", "k");
        writeln!(input, "{line}").expect("a request line");
        let answer = answers.recv_timeout(WAIT).expect("an answer line");
        let answer: Value = serde_json::from_str(&answer).expect("an answer line is JSON");
        assert_eq!(answer["request_id"], request_id(number));
    }
    drop(input);
    std::thread::sleep(Duration::from_millis(300));
    let reader = std::thread::spawn(move || {
        BufReader::new(log)
            .lines()
            .map(|line| line.expect("a log line"))
            .filter(|line| !line.is_empty())
            .collect::<Vec<String>>()
    });
    assert_eq!(gateway.exit().code(), Some(0));
    reader.join().expect("the log's reader")
}

/// When the data directory is missing and standard error is a full pipe that nobody reads, the gateway answers Bind
/// with `daemon_unreachable`.
#[test]
fn a_gateway_with_no_data_directory_answers_its_bind_behind_a_full_log() {
    let (_unread_log, log) = full_pipe();
    let mut child = Command::new(BIN)
        .arg("gateway")
        .env_clear()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(log)
        .spawn()
        .expect("eidnara-host gateway starts");
    let mut input = child.stdin.take().expect("standard input");
    let output = child.stdout.take().expect("standard output");
    let _gateway = Gateway(child);
    let bind = json!({"bind": {"request_id": "b-1", "versions": [1], "workspace": "ws-rootless",
        "principal": "p-1", "host_session": "s-1", "sources": ["memory"], "operations": ["find"]}});
    writeln!(input, "{bind}").expect("the Bind line");
    let (sender, answers) = mpsc::channel();
    std::thread::spawn(move || {
        let mut answer = String::new();
        let _ = BufReader::new(output).read_line(&mut answer);
        let _ = sender.send(answer);
    });
    let answer = answers
        .recv_timeout(WAIT)
        .unwrap_or_else(|_| panic!("the Bind had no answer within {WAIT:?} behind a full log"));
    let answer: Value = serde_json::from_str(&answer).expect("an answer line is JSON");
    assert_eq!(
        answer,
        json!({"request_id": "b-1", "refusal": "daemon_unreachable"})
    );
}
