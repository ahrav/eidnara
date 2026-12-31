//! Prototype of the outside seat h453 (explore, fields): a history of the operations a process serves.
//!
//! A process that finds `EIDNARA_OP_HISTORY` in its environment appends one line to the file it names where an
//! operation starts and one where it ends, as a Jepsen history holds an `invoke` and a completion for each
//! operation, and one line for an event that has no span. A process that finds no such variable does nothing.
//! The reader of the file tells from the lines alone which operations overlapped which event: an operation that
//! started and never ended was in flight when its process died.
//!
//! A line holds seven fields with a tab between: the wall clock in microseconds, the process id, the layer
//! (`gateway`, `gateway_call`, `daemon`), the kind (`invoke`, `complete`, `dropped`, `mark`), the span's number within the process,
//! the operation's name, and a detail of `key=value` pairs with a space between. No field holds a request's text:
//! a body is named by a 64-bit FNV-1a digest of its bytes.
//!
//! Each line is one `write` on a file opened for appending, so the lines of several processes do not mix.

use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

/// The environment variable that names the history's file.
pub const VARIABLE: &str = "EIDNARA_OP_HISTORY";

static FILE: OnceLock<Option<Mutex<File>>> = OnceLock::new();
static SPANS: AtomicU64 = AtomicU64::new(1);

fn file() -> Option<&'static Mutex<File>> {
    FILE.get_or_init(|| {
        let path = std::env::var_os(VARIABLE)?;
        let file = OpenOptions::new().create(true).append(true).open(path);
        file.ok().map(Mutex::new)
    })
    .as_ref()
}

/// Whether this process writes a history.
pub fn enabled() -> bool {
    file().is_some()
}

/// The wall clock in microseconds.
pub fn now_us() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_micros())
}

fn line(at_us: u128, layer: &str, kind: &str, span: u64, operation: &str, detail: &str) {
    let Some(file) = file() else { return };
    let clean = |text: &str| text.replace(['\t', '\n', '\r'], " ");
    let (operation, detail) = (clean(operation), clean(detail));
    let pid = std::process::id();
    let line = format!("{at_us}\t{pid}\t{layer}\t{kind}\t{span}\t{operation}\t{detail}\n");
    if let Ok(mut file) = file.lock() {
        let _ = file.write_all(line.as_bytes());
    }
}

/// The 64-bit FNV-1a digest of `bytes`, in hexadecimal.
pub fn digest(bytes: &[u8]) -> String {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// An operation that started and has not ended. A span that is dropped with no end, as the future of a handler that its
/// caller gave up is, writes a `dropped` line; a process that dies writes none.
#[derive(Debug)]
pub struct Span {
    layer: &'static str,
    operation: String,
    number: u64,
    ended: bool,
}

/// Writes the line of an operation's start, now.
pub fn invoke(layer: &'static str, operation: &str, detail: &str) -> Span {
    invoke_at(now_us(), layer, operation, detail)
}

/// Writes the line of an operation's start, with `at_us` as its instant: a line that waited in a queue started to
/// wait when it arrived.
pub fn invoke_at(at_us: u128, layer: &'static str, operation: &str, detail: &str) -> Span {
    let number = SPANS.fetch_add(1, Ordering::Relaxed);
    line(at_us, layer, "invoke", number, operation, detail);
    Span {
        layer,
        operation: operation.to_owned(),
        number,
        ended: false,
    }
}

impl Span {
    /// Writes a line between the start and the end, as the take-up of a line that waited.
    pub fn mark(&self, detail: &str) {
        line(
            now_us(),
            self.layer,
            "mark",
            self.number,
            &self.operation,
            detail,
        );
    }

    /// Writes the line of the operation's end.
    pub fn complete(mut self, detail: &str) {
        self.ended = true;
        line(
            now_us(),
            self.layer,
            "complete",
            self.number,
            &self.operation,
            detail,
        );
    }
}

impl Drop for Span {
    fn drop(&mut self) {
        if !self.ended {
            line(
                now_us(),
                self.layer,
                "dropped",
                self.number,
                &self.operation,
                "",
            );
        }
    }
}

/// Writes the line of an event that has no span.
pub fn mark(layer: &'static str, event: &str, detail: &str) {
    line(now_us(), layer, "mark", 0, event, detail);
}
