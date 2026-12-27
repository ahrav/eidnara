//! A report's caller, and what the writer keeps, beside a standard error whose reader has stopped reading, and what
//! the writer does behind a report that standard error refused, and behind one that met no new thread to write it. Each
//! report arrives behind the UTC time it was made at.

#![cfg(unix)]
#![forbid(unsafe_code)]

use std::io::{BufRead as _, BufReader, Read as _, Write as _};
use std::os::fd::AsFd as _;
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Names the child role in the environment of the process the test starts from its own binary.
const CHILD: &str = "EIDNARA_STDERR_LINE_TEST_CHILD";

/// The child's reports hold 4 MiB together, far past the 64 lines that wait and what a pipe holds.
const REPORTS: usize = 4_096;

/// One report's length without its line feed.
const LENGTH: usize = 1_023;

/// The length of a report's place among the others, four digits and a colon, at the report's start.
const PLACE: usize = 5;

const HANDED_OVER: &str = "every report is handed over";
const END: &str = "the last report";

/// The longest the parent waits for each step of the child, which takes milliseconds.
const WAIT: Duration = Duration::from_secs(20);

/// The time at the head of `line`, of the form `YYYY-MM-DDTHH:MM:SSZ`, and the text behind it.
fn timed(line: &str) -> (&str, &str) {
    let (time, text) = line.split_once(' ').unwrap_or((line, ""));
    let digits_as_zero = |c: char| if c.is_ascii_digit() { '0' } else { c };
    let shape: String = time.chars().map(digits_as_zero).collect();
    assert_eq!(shape, "0000-00-00T00:00:00Z", "{} bytes", line.len());
    (time, text)
}

/// Each text is what `date -u -d @<seconds> +%Y-%m-%dT%H:%M:%SZ` prints.
#[test]
fn a_time_is_written_in_utc() {
    for (seconds, text) in [
        (0, "1970-01-01T00:00:00Z"),
        (951_782_400, "2000-02-29T00:00:00Z"),
        (1_774_915_200, "2026-03-31T00:00:00Z"),
        (1_782_864_307, "2026-07-01T00:05:07Z"),
        (1_798_761_599, "2026-12-31T23:59:59Z"),
    ] {
        let at = UNIX_EPOCH + Duration::from_secs(seconds);
        assert_eq!(host_runtime::utc_time(at), text);
    }
    let ahead = UNIX_EPOCH - Duration::from_secs(1);
    assert_eq!(host_runtime::utc_time(ahead), "1970-01-01T00:00:00Z");
}

/// The first report arrives, so the writer writes. From then on nobody reads the pipe, and the child still hands over
/// every other report. Where a caller waits on the full queue, or writes the line itself, the child is still at it at
/// the bound. Once the parent reads again, the reports that waited arrive whole and in front of a later one: the one
/// the writer held, of 1 MiB, as its first 64 KiB, and the 64 that the queue held, where a queue of another length
/// would deliver another count. Each report names its place among the 4,096, and the 64 are the first 64 in the
/// order the child made them, where a queue that gives its newest line first delivers them from the last. The parent
/// reads on in a later second than the one the reports were handed over in, so a time taken at the write is too late.
/// The reports behind them are made once the parent reads on, so each carries a later time than theirs, where a time
/// that is taken once for a process stands still.
#[test]
fn a_caller_hands_over_its_reports_while_nobody_reads_standard_error() {
    let began = host_runtime::utc_time(SystemTime::now());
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
    let reports = child.stderr.take().unwrap();
    // A pipe of one page holds less than the long report on every page size, so the writer stops inside that report.
    #[cfg(target_os = "linux")]
    rustix::pipe::fcntl_setpipe_size(&reports, 4_096).unwrap();
    let pipe = reports.as_fd().try_clone_to_owned().unwrap();
    // One byte a read, so nothing behind the first line leaves the pipe ahead of its time.
    let reports = BufReader::with_capacity(1, reports);
    let (first_sender, first) = mpsc::channel();
    let (read_on, reading) = mpsc::channel();
    let (rest_sender, rest) = mpsc::channel();
    std::thread::spawn(move || {
        let mut lines = reports.lines().map_while(Result::ok);
        let _ = first_sender.send(lines.next());
        if reading.recv().is_ok() {
            let ended = |line: &String| line.ends_with(END);
            let waited: Vec<_> = lines.by_ref().take_while(|line| !ended(line)).collect();
            let _ = rest_sender.send((waited, lines.next()));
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
    // Once a byte of the long report lies in the pipe the writer holds that report, and all 64 places are free.
    let deadline = Instant::now() + WAIT;
    let mut held = false;
    while !held && Instant::now() < deadline && matches!(child.try_wait(), Ok(None)) {
        std::thread::sleep(Duration::from_millis(1));
        held = rustix::io::ioctl_fionread(&pipe).unwrap() > 0;
    }
    let _ = input.write_all(b"\n");
    let handed_over = handed_over.recv_timeout(WAIT);
    let handed_at = host_runtime::utc_time(SystemTime::now());
    std::thread::sleep(Duration::from_millis(1_100));
    let _ = read_on.send(());
    let rest = rest.recv_timeout(WAIT);
    let _ = child.kill();
    let _ = child.wait();

    let first = first.unwrap().expect("the first report");
    assert_eq!(timed(&first).1, "the first report");
    assert!(held, "the writer wrote nothing of the long report");
    handed_over.expect("the child still waits for a reader of its reports");
    let (rest, later) = rest.expect("the reports that waited did not arrive");
    let (times, rest): (Vec<_>, Vec<_>) = rest.iter().map(|line| timed(line)).unzip();
    let made = &*began..=&*handed_at;
    assert!(
        times.iter().all(|time| made.contains(time)),
        "{made:?} {times:?}"
    );
    // The queue was full of the 64 until the parent read on, so on Linux no later report entered it ahead of that.
    if cfg!(target_os = "linux") {
        let later = later.expect("a report behind the ones that waited");
        assert!(timed(&later).0 > &*handed_at, "{handed_at} {later}");
    }
    // One byte and 32,767 letters of two bytes are 65,535 bytes, and one letter more would pass 65,536.
    let cut = format!("a{} [cut at 64 KiB]", "é".repeat(32_767));
    assert!(rest[0] == cut, "{} bytes", rest[0].len());
    let places: Vec<usize> = rest[1..]
        .iter()
        .map(|line| {
            let (place, text) = line.split_at(PLACE);
            assert!(text == "x".repeat(LENGTH - PLACE), "{place}");
            place.trim_end_matches(':').parse().unwrap()
        })
        .collect();
    // The long report and the 64 that waited. Off Linux a pipe can hold the long report and reports behind it.
    if cfg!(target_os = "linux") {
        assert_eq!(places, (0..64).collect::<Vec<_>>());
    } else {
        assert!((65..REPORTS / 2).contains(&rest.len()), "{}", rest.len());
        assert!(
            places.is_sorted_by(|earlier, later| earlier < later),
            "{places:?}"
        );
    }
}

#[test]
#[ignore = "a child role that its parent test starts"]
fn child_hands_over_its_reports() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    // The parent writes one line once it has read the first report, and one once the writer holds the long one.
    let wait = || std::io::stdin().read_exact(&mut [0]).unwrap();
    host_runtime::reportln!("the {} report", "first");
    wait();
    host_runtime::reportln!("a{}", "é".repeat(512 * 1024));
    wait();
    let text = "x".repeat(LENGTH - PLACE);
    for place in 0..REPORTS {
        host_runtime::reportln!("{place:04}:{text}");
    }
    println!("{HANDED_OVER}");
    // The queue is full until the parent reads on, so the last report is made until the parent ends this process.
    for _ in 0..2_000 {
        host_runtime::reportln!("{END}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The length of the report that the socket refuses: past its send buffer, and short of the 64 KiB of a cut.
#[cfg(target_os = "linux")]
const REFUSED: usize = 32 * 1024;

/// The length of the report behind it: within the socket's send buffer, and past the 8 KiB a buffered writer holds.
#[cfg(target_os = "linux")]
const TAKEN: usize = 12_000;

/// Standard error is a datagram socket that refuses a message longer than its send buffer, so the first report's
/// write fails, as a write to a full volume does, and the second report's does not. The second arrives, as one
/// message that ends with its line feed. Where the writer ends at a refused write nothing arrives, where the first
/// report was not refused it arrives first, and where a line feed goes out in a write of its own the message has none.
#[cfg(target_os = "linux")]
#[test]
fn a_report_arrives_in_one_write_behind_a_report_that_standard_error_refused() {
    let (reports, refusing) = std::os::unix::net::UnixDatagram::pair().unwrap();
    // The kernel doubles the size, and refuses a longer message with `EMSGSIZE`.
    rustix::net::sockopt::set_socket_send_buffer_size(&refusing, 8_192).unwrap();
    reports.set_read_timeout(Some(WAIT)).unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_reports_behind_a_refused_report"])
        .args(["--ignored", "--nocapture"])
        .env(CHILD, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(std::os::fd::OwnedFd::from(refusing))
        .spawn()
        .unwrap();
    let mut message = vec![0; 2 * REFUSED];
    let received = reports.recv(&mut message);
    let _ = child.kill();
    let _ = child.wait();

    let length = received.expect("no report arrived behind the refused one");
    let message = String::from_utf8_lossy(&message[..length]);
    let taken = format!("{}\n", "t".repeat(TAKEN));
    assert!(timed(&message).1 == taken, "{length} bytes");
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "a child role that its parent test starts"]
fn child_reports_behind_a_refused_report() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    host_runtime::reportln!("{}", "r".repeat(REFUSED));
    host_runtime::reportln!("{}", "t".repeat(TAKEN));
    // A report that is queued when its process ends is lost, so the parent ends this process once it has read.
    let _ = std::io::stdin().read(&mut [0]);
}

#[cfg(target_os = "linux")]
const BEHIND: &str = "the report \u{1b}[2K behind\nthe moment";

#[cfg(target_os = "linux")]
const UNBOUND: &str = "the lowered limit refused no thread, so this run shows nothing";

/// The child's first report falls in a moment in which the system gives it no new thread, so its writer does not
/// start, and that report is lost. The next one, behind the moment, arrives alone. Where the outcome of the first
/// start is kept, nothing arrives; where the first report waits for a writer, it arrives too. The line feed in the
/// report begins no line of its own, and the terminal's sequence for an empty line stands in it as text.
#[cfg(target_os = "linux")]
#[test]
fn a_report_behind_one_that_met_no_new_thread_arrives() {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args([
            "--exact",
            "child_reports_inside_and_behind_a_moment_with_no_new_thread",
        ])
        .args(["--ignored", "--nocapture"])
        .env(CHILD, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let reports = BufReader::new(child.stderr.take().unwrap());
    let (sender, arrived) = mpsc::channel();
    std::thread::spawn(move || {
        let mut seen = Vec::new();
        for line in reports.lines().map_while(Result::ok) {
            let end = line.ends_with(END);
            seen.push(line);
            if end {
                break;
            }
        }
        sender.send(seen)
    });
    let arrived = arrived.recv_timeout(WAIT);
    let _ = child.kill();
    let _ = child.wait();

    let reports = arrived.expect("the report behind the moment with no new thread did not arrive");
    if reports == [UNBOUND] {
        assert!(std::env::var_os("CI").is_none(), "{UNBOUND}");
        eprintln!("{UNBOUND}");
        return;
    }
    let reports: Vec<_> = reports.iter().map(|line| timed(line).1).collect();
    assert_eq!(reports, [r"the report \u{1b}[2K behind\nthe moment", END]);
}

#[cfg(target_os = "linux")]
#[test]
#[ignore = "a child role that its parent test starts"]
fn child_reports_inside_and_behind_a_moment_with_no_new_thread() {
    use rustix::process::{Resource, Rlimit, getrlimit, setrlimit};
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    let whole = getrlimit(Resource::Nproc);
    let short = Rlimit {
        current: Some(1),
        maximum: whole.maximum,
    };
    setrlimit(Resource::Nproc, short).unwrap();
    if std::thread::Builder::new().spawn(|| {}).is_ok() {
        // The limit does not bind root or a process that holds CAP_SYS_RESOURCE or CAP_SYS_ADMIN.
        eprintln!("{UNBOUND}");
        return;
    }
    host_runtime::reportln!("the report inside the moment");
    setrlimit(Resource::Nproc, whole).unwrap();
    host_runtime::reportln!("{BEHIND}");
    host_runtime::reportln!("{END}");
    // A report that is queued when its process ends is lost, so the parent ends this process once it has read.
    let _ = std::io::stdin().read(&mut [0]);
}

/// The length of each report whose room the last test measures. The allocator gives room of this length back to the
/// system once it is freed or cut, so what stays resident is what the waiting reports hold.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const LONG: usize = 40 * 1024 * 1024;

#[cfg(all(target_os = "linux", target_env = "gnu"))]
const GREW: &str = "resident KiB grew by ";

/// Eight reports of 40 MiB wait behind a standard error that nobody reads, and the process that made them holds
/// their cut text, about 512 KiB: a report can quote a request, and a log that stalls must not keep the request's
/// bytes. Where a report waits uncut, is cut once it is written, or keeps the room of its whole text behind its mark,
/// the eight hold 320 MiB.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[test]
fn reports_that_wait_hold_their_cut_text_and_no_room_of_their_whole_text() {
    // A pipe of one page holds no cut report whole, so the writer stands in the first one and the others wait.
    let (reports, unread) = std::io::pipe().unwrap();
    rustix::pipe::fcntl_setpipe_size(&reports, 4_096).unwrap();
    let mut child = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "child_measures_what_waiting_reports_hold"])
        .args(["--ignored", "--nocapture"])
        .env(CHILD, "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(unread)
        .spawn()
        .unwrap();
    // Once a byte of the first report lies in the pipe the writer stands in it, and the child goes on from there:
    // the eight are made behind a writer that holds the first, and the child ends no sooner.
    let deadline = Instant::now() + WAIT;
    let mut held = false;
    while !held && Instant::now() < deadline && matches!(child.try_wait(), Ok(None)) {
        std::thread::sleep(Duration::from_millis(1));
        held = rustix::io::ioctl_fionread(&reports).unwrap() > 0;
    }
    let _ = child.stdin.take().unwrap().write_all(b"\n");
    let output = child.wait_with_output().unwrap();
    drop(reports);

    let said = String::from_utf8_lossy(&output.stdout);
    let grew = said.lines().find_map(|line| line.split_once(GREW));
    assert!(held, "the writer wrote nothing of the first report");
    let grew = grew.unwrap_or_else(|| panic!("{} {said}", output.status)).1;
    let grew: usize = grew.parse().unwrap();
    assert!(grew < 32 * 1024, "{grew} KiB");
}

#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[test]
#[ignore = "a child role that its parent test starts"]
fn child_measures_what_waiting_reports_hold() {
    if std::env::var_os(CHILD).is_none() {
        return;
    }
    // The child's own bound, where a caller waits for the reader that its parent is not.
    std::thread::spawn(|| {
        std::thread::sleep(WAIT);
        std::process::exit(1);
    });
    let resident = || {
        let status = std::fs::read_to_string("/proc/self/status").unwrap();
        let resident = status.lines().find_map(|line| line.strip_prefix("VmRSS:"));
        let kib = resident.unwrap().split_whitespace().next().unwrap();
        kib.parse::<usize>().unwrap()
    };
    // The writer starts with this report and stands in its write. The parent writes one line once a part of the
    // report lies in the pipe.
    host_runtime::reportln!("{}", "r".repeat(LONG));
    std::io::stdin().read_exact(&mut [0]).unwrap();
    let before = resident();
    for _ in 0..8 {
        host_runtime::reportln!("{}", "r".repeat(LONG));
    }
    println!("{GREW}{}", resident().saturating_sub(before));
}
