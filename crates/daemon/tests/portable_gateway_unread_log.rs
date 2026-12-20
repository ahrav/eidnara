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
//! The lines here are Reads before any Bind, which the gateway answers `denied` from its own state, so the test
//! needs no daemon. Found by the outside seat `outside-attack-faults` (h21) of the portable memory interface
//! campaign; its probes and figures stand in its finding.

#![cfg(unix)]
#![forbid(unsafe_code)]

use std::io::{BufRead as _, BufReader, Write as _};
use std::process::{Child, Command, Stdio};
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

/// Every line gets its answer, and the process exits 0 at the end of its input, while standard error is a pipe
/// that nobody reads. A gateway whose log write waits for a reader answers the lines whose log fits the pipe, 353
/// of them on the host that found it, and then neither answers nor exits.
#[test]
fn every_line_is_answered_and_the_process_exits_while_nobody_reads_its_log() {
    let root = tempfile::tempdir().expect("a data root");
    let mut child = Command::new(BIN)
        .arg("gateway")
        .env_clear()
        .env("XDG_DATA_HOME", root.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("eidnara-host gateway starts");
    let mut input = child.stdin.take().expect("standard input");
    let output = child.stdout.take().expect("standard output");
    // The read end stays open and unread to the end of the test: a closed one would fail the gateway's writes,
    // which it ignores.
    let _unread_log = child.stderr.take().expect("standard error");
    let mut gateway = Gateway(child);

    // The writer has its own thread: a gateway that stops reading its input leaves the write blocked, and the
    // process's end releases it.
    std::thread::spawn(move || {
        for number in 0..LINES {
            let line = json!({"read": {"request_id": request_id(number), "handle": "h", "source": "memory",
                "key": "k", "revision": 1, "deadline_ms": 1000}});
            if writeln!(input, "{line}").is_err() {
                return;
            }
        }
    });
    let (sender, answers) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines() {
            let Ok(line) = line else { break };
            if sender.send(line).is_err() {
                break;
            }
        }
    });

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

    let deadline = Instant::now() + WAIT;
    let status = loop {
        if let Some(status) = gateway.0.try_wait().expect("the process's status") {
            break status;
        }
        assert!(
            Instant::now() < deadline,
            "the process had not exited {WAIT:?} after the last answer of its input"
        );
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(status.code(), Some(0));
}
