//! A report's caller, and what the writer keeps, beside a standard error whose reader has stopped reading.

#![cfg(unix)]
#![forbid(unsafe_code)]

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::Duration;

/// Names the child role in the environment of the process the test starts from its own binary.
const CHILD: &str = "EIDNARA_STDERR_LINE_TEST_CHILD";

/// The child's reports hold 4 MiB together, far past the 64 lines that wait and the 64 KiB a pipe holds.
const REPORTS: usize = 4_096;

/// One report's length without its line feed.
const LENGTH: usize = 1_023;

const HANDED_OVER: &str = "every report is handed over";
const END: &str = "the last report";

/// The longest the parent waits for each step of the child, which takes milliseconds.
const WAIT: Duration = Duration::from_secs(20);

/// The first report arrives, so the writer writes. From then on nobody reads the pipe, and the child still hands over
/// every other report. Where a caller waits on the full queue, or writes the line itself, the child is still at it at
/// the bound. Once the parent reads again, the few reports that waited arrive whole and in front of a later one, where
/// a queue with no bound would deliver all of them. The first of them, of 1 MiB, arrives as its first 64 KiB.
#[test]
fn a_caller_hands_over_its_reports_while_nobody_reads_standard_error() {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_hands_over_its_reports"])
        .args(["--ignored", "--nocapture"])
        .env(CHILD, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let output = BufReader::new(child.stdout.take().unwrap());
    // One byte a read, so nothing behind the first line leaves the pipe ahead of its time.
    let reports = BufReader::with_capacity(1, child.stderr.take().unwrap());
    let (first_sender, first) = mpsc::channel();
    let (read_on, reading) = mpsc::channel();
    let (rest_sender, rest) = mpsc::channel();
    std::thread::spawn(move || {
        let mut lines = reports.lines().map_while(Result::ok);
        let _ = first_sender.send(lines.next());
        if reading.recv().is_ok() {
            let _ = rest_sender.send(lines.take_while(|line| line != END).collect::<Vec<_>>());
        }
    });
    let (handed_sender, handed_over) = mpsc::channel();
    std::thread::spawn(move || {
        for line in output.lines().map_while(Result::ok) {
            if line.ends_with(HANDED_OVER) {
                let _ = handed_sender.send(());
            }
        }
    });

    let first = first.recv_timeout(WAIT);
    let _ = input.write_all(b"\n");
    let handed_over = handed_over.recv_timeout(WAIT);
    let _ = read_on.send(());
    let rest = rest.recv_timeout(WAIT);
    let _ = child.kill();
    let _ = child.wait();

    assert_eq!(first.unwrap().as_deref(), Some("the first report"));
    handed_over.expect("the child still waits for a reader of its reports");
    let rest = rest.expect("the reports that waited did not arrive");
    // One byte and 32,767 letters of two bytes are 65,535 bytes, and one letter more would pass 65,536.
    let cut = format!("a{} [cut at 64 KiB]", "é".repeat(32_767));
    assert!(rest[0] == cut, "{} bytes", rest[0].len());
    assert!(rest[1..].iter().all(|line| *line == "x".repeat(LENGTH)));
    // 64 lines wait, and the pipe holds 64 KiB, or more where its pages are larger.
    assert!((64..REPORTS / 2).contains(&rest.len()), "{}", rest.len());
}

#[test]
#[ignore = "a child role that its parent test starts"]
fn child_hands_over_its_reports() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    host_runtime::reportln!("the {} report", "first");
    // The parent writes one line once it has read the first report.
    std::io::stdin().read_exact(&mut [0]).unwrap();
    host_runtime::reportln!("a{}", "é".repeat(512 * 1024));
    let text = "x".repeat(LENGTH);
    for _ in 0..REPORTS {
        host_runtime::reportln!("{text}");
    }
    println!("{HANDED_OVER}");
    // The queue is full until the parent reads on, so the last report is made until the parent ends this process.
    for _ in 0..2_000 {
        host_runtime::reportln!("{END}");
        std::thread::sleep(Duration::from_millis(10));
    }
}
