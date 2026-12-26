//! The `gateway` subcommand of `eidnara-host` with its log in a file that stands at a file-size limit.
//!
//! A limit on the size of a file (`RLIMIT_FSIZE`, a shell's `ulimit -f`) is inherited by every process a host
//! starts. The kernel refuses a write that would take a regular file past the limit with `EFBIG`, and first sends
//! the process `SIGXFSZ`, whose default action ends it. The standard library ignores `SIGPIPE` at a program's start
//! and no other signal, so the refusal does not reach the gateway as an error: the process ends inside the write.
//!
//! The contract's framing gives the gateway its log on standard error, and `serve` writes one log line behind each
//! answer and ignores a write to the log that fails. Where standard error is a regular file at the limit (a host
//! that keeps its gateways' log in a file, under a limit it runs with), the log line of an answer ends the gateway
//! instead: the lines behind it get no answer, and the process does not exit with its status for the end of its
//! input. A gateway started with `SIGXFSZ` ignored takes the same write as a failed one and serves on.
//!
//! The lines here are Reads before any Bind, which the gateway answers `denied` from its own state, so the test
//! needs no daemon. Found by the outside seat `outside-attack-hardening` (h77) of the portable memory interface
//! campaign; its sweep and figures stand in its finding.

#![cfg(unix)]
#![forbid(unsafe_code)]

use std::io::{BufRead as _, BufReader, Write as _};
use std::os::unix::process::ExitStatusExt as _;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The lines of one session.
const LINES: usize = 3;

/// The longest the test waits for one answer and for the exit. A served line takes under a millisecond.
const WAIT: Duration = Duration::from_secs(30);

/// A Read before any Bind, under the request id of line `number`.
fn read(number: usize) -> Value {
    json!({"read": {"request_id": format!("r-{number}"), "handle": "no-binding", "source": "memory", "key": "k-1",
        "revision": 1, "deadline_ms": 5000}})
}

/// A gateway whose log is a regular file at its size limit answers each line and exits at the end of its input.
///
/// The wrong implementations this rejects: a gateway that takes the kernel's refusal of a log line as `SIGXFSZ`
/// with its default action, and so ends behind an answer with later lines unanswered, and one whose log's writer tries
/// a refused line again, which holds the exit for the 2 s it gives that writer.
#[test]
fn a_gateway_whose_log_file_stands_at_its_size_limit_answers_each_line_and_exits_at_its_input_s_end()
 {
    let root = tempfile::tempdir().expect("a data root");
    let log = tempfile::NamedTempFile::new().expect("a file for the log");
    // The shell lowers the limit to no byte and puts the gateway in its own place.
    let mut child = Command::new("/bin/sh")
        .args(["-c", "ulimit -f 0 && exec \"$0\" gateway", BIN])
        .env_clear()
        .env("XDG_DATA_HOME", root.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(log.reopen().expect("the log's file"))
        .spawn()
        .expect("eidnara-host gateway starts");
    let output = child.stdout.take().expect("standard output");
    let (sender, answers) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(output).lines().map_while(Result::ok) {
            if sender.send(line).is_err() {
                break;
            }
        }
    });
    let mut input = child.stdin.take().expect("standard input");
    for number in 1..=LINES {
        let line = read(number).to_string();
        // A write fails where the gateway has ended already; its status below says how.
        let _ = input
            .write_all(line.as_bytes())
            .and_then(|()| input.write_all(b"\n"))
            .and_then(|()| input.flush());
    }
    let mut lines: Vec<String> = (0..LINES)
        .map_while(|_| answers.recv_timeout(WAIT).ok())
        .collect();
    drop(input);
    let closed = Instant::now();
    let status = loop {
        match child.try_wait().expect("the gateway's status") {
            Some(status) => break status,
            None if closed.elapsed() < WAIT => std::thread::sleep(Duration::from_millis(5)),
            None => {
                let _ = child.kill();
                let _ = child.wait();
                panic!("the gateway did not exit at the end of its input");
            }
        }
    };
    let took = closed.elapsed();
    lines.extend(answers);
    let answered: Vec<Value> = lines
        .iter()
        .map(|line| serde_json::from_str(line).expect("an answer line is JSON"))
        .collect();
    assert!(
        status.signal().is_none(),
        "the gateway was ended by signal {:?} with {} of {LINES} lines answered",
        status.signal(),
        answered.len()
    );
    assert_eq!(status.code(), Some(0), "the gateway's exit");
    assert!(
        took < Duration::from_millis(1500),
        "the log's refused lines held the exit for {took:?}"
    );
    assert_eq!(answered.len(), LINES, "{answered:?}");
    for (number, answer) in (1..).zip(&answered) {
        assert_eq!(answer["request_id"], format!("r-{number}"), "{answer}");
        assert_eq!(answer["outcome"], "denied", "{answer}");
    }
}
