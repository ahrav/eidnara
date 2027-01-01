//! `wiretap`: a passive monitor for the portable contract. A prototype of outside seat h527.
//!
//! `wiretap record <trace dir> -- <gateway program> [<argument>...]` stands in a gateway's place. It starts the
//! command behind `--` as the gateway, hands every byte of its own standard input to that gateway and every byte of the
//! gateway's standard output to its own, as they arrive, and leaves the gateway's standard error to its caller. It
//! writes each line of both directions, with the nanoseconds since its own start at which it read the line's last
//! byte, into a new file of the trace directory, one file for each gateway process. It exits with the gateway's status.
//!
//! `wiretap check [--label <text>] [--show <count>] <trace dir or file>...` holds recorded wires to the rules of the
//! contract that a wire decides, and prints one row a rule: the instances it saw and the lines that broke the rule.
//!
//! `wiretap strict -- <gateway program> [<argument>...]` is the writing side of a client by itself: it hands on the lines
//! that a client may write and answers the others itself.
//!
//! `wiretap inject <fault> -- <gateway program> [<argument>...]` is a client's fault on its gateway's side, for the
//! measurement: it stands between a client and its gateway and changes what the client writes.
//!
//! A trace holds handles, queries and memory text. `record` makes each file for its owner alone (mode 0600).

mod check;
mod inject;
mod strict;

use std::ffi::OsString;
use std::fs::{File, OpenOptions};
use std::io::{ErrorKind, Read, Write};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// The most bytes of a line ahead of its line feed: the contract's line bound of 16 MiB less the line feed.
pub const MOST_OF_A_LINE: u64 = 16_777_215;
/// What a trace keeps of a line over the bound.
const KEPT_OF_A_LONG_LINE: usize = 256;

/// One gateway process's trace file. A record is one line of five fields that tabs part: the nanoseconds since the
/// relay's start, the side (`C` the client, `G` the gateway, `X` the gateway's exit, `H` the header), the kind (`L` a
/// line, `P` a last line with no line feed, `E` the end of the stream, `W` a failed write of the relay's), the line's
/// bytes ahead of its line feed, and the payload: `u` and the line where it is UTF-8, else `x` and its bytes in hex.
struct Trace {
    file: Mutex<File>,
    started: Instant,
}

impl Trace {
    fn now(&self) -> u128 {
        self.started.elapsed().as_nanos()
    }

    fn record(&self, at: u128, side: char, kind: char, length: u64, payload: &[u8]) {
        let mut record = format!("{at}\t{side}\t{kind}\t{length}\t").into_bytes();
        if std::str::from_utf8(payload).is_ok() {
            record.push(b'u');
            record.extend_from_slice(payload);
        } else {
            record.push(b'x');
            for byte in payload {
                record.extend_from_slice(format!("{byte:02x}").as_bytes());
            }
        }
        record.push(b'\n');
        let mut file = self.file.lock().unwrap_or_else(PoisonError::into_inner);
        let _ = file.write_all(&record);
    }
}

/// Hands `from`'s bytes to `to` as they arrive and records each line of them. Ends at the end of `from` or at the first
/// write that `to` refuses, and drops both ends there, so that the far side sees the end.
fn relay(mut from: impl Read, mut to: impl Write, side: char, trace: &Trace) {
    let mut buffer = vec![0u8; 64 * 1024];
    let mut line: Vec<u8> = Vec::new();
    let mut length: u64 = 0;
    let kept = |line: &[u8], length: u64| -> usize {
        if length > MOST_OF_A_LINE {
            line.len().min(KEPT_OF_A_LONG_LINE)
        } else {
            line.len()
        }
    };
    loop {
        let read = match from.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(error) if error.kind() == ErrorKind::Interrupted => continue,
            Err(_) => break,
        };
        let at = trace.now();
        let forwarded = to.write_all(&buffer[..read]).and_then(|()| to.flush());
        for piece in buffer[..read].split_inclusive(|byte| *byte == b'\n') {
            let (body, ended) = match piece.split_last() {
                Some((b'\n', body)) => (body, true),
                _ => (piece, false),
            };
            length += body.len() as u64;
            let room = (MOST_OF_A_LINE as usize + 1).saturating_sub(line.len());
            line.extend_from_slice(&body[..body.len().min(room)]);
            if ended {
                trace.record(at, side, 'L', length, &line[..kept(&line, length)]);
                line.clear();
                length = 0;
            }
        }
        if forwarded.is_err() {
            trace.record(trace.now(), side, 'W', 0, b"");
            break;
        }
    }
    if length > 0 {
        trace.record(trace.now(), side, 'P', length, &line[..kept(&line, length)]);
    }
    trace.record(trace.now(), side, 'E', 0, b"");
}

/// The words behind `--`, or nothing.
pub fn behind_the_dashes(args: &[OsString]) -> (&[OsString], &[OsString]) {
    match args.iter().position(|arg| arg == "--") {
        Some(at) => (&args[..at], &args[at + 1..]),
        None => (args, &[]),
    }
}

fn record(args: &[OsString]) -> ExitCode {
    let (own, command) = behind_the_dashes(args);
    let ([directory], [program, arguments @ ..]) = (own, command) else {
        eprintln!("usage: wiretap record <trace dir> -- <gateway program> [<argument>...]");
        return ExitCode::from(2);
    };
    let wall = SystemTime::now().duration_since(UNIX_EPOCH);
    let wall = wall.map_or(0, |since| since.as_nanos());
    let name = format!("{wall:020}-{}.trace", std::process::id());
    let path = Path::new(directory).join(name);
    let file = OpenOptions::new()
        .append(true)
        .create_new(true)
        .mode(0o600)
        .open(&path);
    let file = match file {
        Ok(file) => file,
        Err(error) => {
            eprintln!("wiretap: no trace file at {}: {error}", path.display());
            return ExitCode::from(3);
        }
    };
    let trace = Arc::new(Trace {
        file: Mutex::new(file),
        started: Instant::now(),
    });
    let words: Vec<String> = command
        .iter()
        .map(|word| word.to_string_lossy().into_owned())
        .collect();
    let header = serde_json::to_string(&words).unwrap_or_default();
    trace.record(wall, 'H', 'A', words.len() as u64, header.as_bytes());
    let child = Command::new(program)
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn();
    let mut child = match child {
        Ok(child) => child,
        Err(error) => {
            eprintln!("wiretap: the gateway did not start: {error}");
            trace.record(trace.now(), 'X', 'S', 0, b"not started");
            return ExitCode::from(3);
        }
    };
    let (Some(to_gateway), Some(from_gateway)) = (child.stdin.take(), child.stdout.take()) else {
        return ExitCode::from(3);
    };
    let requests = Arc::clone(&trace);
    // The thread is left behind at the end: it may wait in a read of an input that its caller keeps open.
    std::thread::spawn(move || relay(std::io::stdin().lock(), to_gateway, 'C', &requests));
    relay(from_gateway, std::io::stdout().lock(), 'G', &trace);
    let status = child.wait();
    let code = status.ok().and_then(|status| status.code());
    let said = code.map_or_else(|| "signal".to_owned(), |code| code.to_string());
    trace.record(trace.now(), 'X', 'S', 0, said.as_bytes());
    std::process::exit(code.unwrap_or(1));
}

fn main() -> ExitCode {
    let args: Vec<OsString> = std::env::args_os().skip(1).collect();
    match args.first().and_then(|word| word.to_str()) {
        Some("record") => record(&args[1..]),
        Some("check") => check::main(&args[1..]),
        Some("inject") => inject::main(&args[1..]),
        Some("strict") => strict::main(&args[1..]),
        _ => {
            eprintln!("usage: wiretap record|check|inject|strict ...");
            ExitCode::from(2)
        }
    }
}
