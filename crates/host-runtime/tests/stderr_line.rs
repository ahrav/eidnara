//! A report's caller beside a standard error whose reader has stopped reading.

#![cfg(unix)]
#![forbid(unsafe_code)]

use std::io::{BufRead as _, BufReader, Read as _};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

/// The child's reports hold 4 MiB together, far past the 64 lines that wait and the 64 KiB a pipe holds.
const REPORTS: usize = 4_096;

/// The longest the parent waits for the first report and for the child's end, which take milliseconds.
const WAIT: Duration = Duration::from_secs(20);

/// The first report arrives, so the writer writes. From then on nobody reads the pipe, and the child still hands
/// over every other report and ends. Where a caller waits on the full queue, or writes the line itself, the child
/// is still running at the bound.
#[test]
fn a_caller_hands_over_its_reports_while_nobody_reads_standard_error() {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "child_hands_over_its_reports",
            "--ignored",
            "--nocapture",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // One byte a read, so nothing behind the first line leaves the pipe.
    let mut reports = BufReader::with_capacity(1, child.stderr.take().unwrap());
    let (sender, received) = mpsc::channel();
    std::thread::spawn(move || {
        let mut line = String::new();
        reports.read_line(&mut line).unwrap();
        // The pipe goes back unread and open: a closed one would fail the writer's writes in place of filling.
        let _ = sender.send((line, reports));
    });
    let first = received.recv_timeout(WAIT);
    drop(child.stdin.take());
    let deadline = Instant::now() + WAIT;
    let mut status = child.try_wait().unwrap();
    while status.is_none() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(10));
        status = child.try_wait().unwrap();
    }
    let _ = child.kill();
    let _ = child.wait();
    let (line, _unread) = first.expect("no report arrived");
    assert_eq!(line, "the first report\n");
    let status = status.expect("the child still waits for a reader of its reports");
    assert!(status.success(), "{status}");
}

#[test]
#[ignore = "a child role that its parent test starts"]
fn child_hands_over_its_reports() {
    host_runtime::reportln!("the {} report", "first");
    // The parent closes standard input once it has read the first report.
    std::io::stdin().read_to_end(&mut Vec::new()).unwrap();
    let text = "x".repeat(1_023);
    for _ in 0..REPORTS {
        host_runtime::reportln!("{text}");
    }
}
