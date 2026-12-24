//! An outside seat's probe (h121, attack, faults): a host command whose own standard output has no reader.
//!
//! `start`, `stop`, `status` and `probe` do their work and then print their answer as one JSON line. A caller that
//! gave the command up by then, a wrapper past its own wait or a pipeline whose reader has ended, has closed that
//! output. The answer is lost either way; what the caller still reads is the exit status.
//!
//! What the test holds: under a data root with no daemon, `status`, `probe` and `stop` exit with the same status
//! whether their output is read or has no reader. At the commit that added this file it failed: the answer is
//! printed with `println!`, which panics on the failed write, so each command ends with the status 101 and a panic
//! text on standard error, whatever its answer; `status` with no daemon ends with 1 once its output is read. Outside
//! this test the same holds behind a `start` that has started the daemon and a `stop` that has stopped it; the
//! seat's finding `OUTSIDE-attack-host-command-panics-where-its-output-has-no-reader` holds those runs.
//!
//! ```text
//! cargo test --locked -p daemon --test lifecycle_output_without_reader
//! ```
//!
//! Like the lifecycle tests that start the binary, this file compiles for Linux on x86-64 with glibc alone.

#![cfg(all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"))]
#![forbid(unsafe_code)]

use std::path::Path;
use std::process::{Command, Stdio};

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The exit status and the standard error of the host command `name` under `root`. Its standard output is read
/// to its end, or is a pipe whose reading end was closed before the command started.
fn run(root: &Path, name: &str, read: bool) -> (Option<i32>, String) {
    let mut command = Command::new(BIN);
    command
        .arg(name)
        .env_clear()
        .env("XDG_DATA_HOME", root)
        .stdin(Stdio::null())
        .stderr(Stdio::piped());
    if read {
        command.stdout(Stdio::piped());
    } else {
        let (reader, writer) = std::io::pipe().expect("a pipe");
        drop(reader);
        command.stdout(writer);
    }
    let output = command.output().expect("the host command runs");
    let said = String::from_utf8_lossy(&output.stderr).into_owned();
    (output.status.code(), said)
}

#[test]
fn a_command_whose_output_has_no_reader_exits_as_one_whose_output_is_read() {
    let scratch = tempfile::tempdir().expect("a scratch directory");
    let root = scratch.path().join("data");
    std::fs::create_dir(&root).expect("the data root");
    for name in ["status", "probe", "stop"] {
        let (read, _) = run(&root, name, true);
        let (unread, said) = run(&root, name, false);
        assert_eq!(
            unread, read,
            "`{name}` with no reader of its output exits with another status than with one; \
             its standard error: {said}"
        );
    }
}
