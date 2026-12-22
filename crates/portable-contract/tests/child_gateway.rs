//! The client over a child it spawns: a shell gateway, apart from the pipe tests, since a child forked by one
//! test holds a copy of every open pipe end of its process until it executes.
#![cfg(unix)]

use std::io::{BufRead, BufReader, pipe};
use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use portable_contract::{
    BindReply, BindRequest, Candidate, Client, FindRequest, ReadAnswer, ReadBody, ReadOutcome,
    ReadRequest, Reply,
};

fn read_request(deadline_ms: u32) -> ReadRequest {
    ReadRequest {
        request_id: String::new(),
        handle: "h-1".to_owned(),
        source: "memory".to_owned(),
        key: "k-1".to_owned(),
        revision: 4,
        deadline_ms,
    }
}

fn bind_request() -> BindRequest {
    BindRequest {
        request_id: String::new(),
        versions: vec![1],
        workspace: "ws-7".to_owned(),
        principal: "p-1".to_owned(),
        host_session: "s-3".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: None,
        existing_project: false,
    }
}

fn outcome(reply: Reply<ReadAnswer>) -> ReadOutcome {
    match reply {
        Reply::Answer(ReadAnswer {
            body: ReadBody::Answered(outcome),
            ..
        }) => outcome,
        other => panic!("{other:?} is an answered Read"),
    }
}

/// A shell gateway that writes its process id on its standard error, a pipe the test reads, then runs `body`.
fn gateway(body: &str) -> (Client, String) {
    let (pid_reader, pid_writer) = pipe().unwrap();
    let mut command = Command::new("sh");
    command
        .args(["-c", &format!("echo $$ >&2\n{body}")])
        .stderr(pid_writer);
    let client = Client::spawn(&mut command).unwrap();
    // The command holds the test's copy of the write end; without it the read ends with the child's own copy.
    drop(command);
    let (sender, receiver) = std::sync::mpsc::channel();
    thread::spawn(move || {
        let mut pid = String::new();
        let read = BufReader::new(pid_reader).read_line(&mut pid);
        // Only a whole line counts: a read that failed or ended early sends nothing.
        if read.is_ok() && pid.ends_with('\n') {
            let _ = sender.send(pid);
        }
    });
    let pid = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the child writes its process id");
    let pid = pid.trim().to_owned();
    assert!(
        !pid.is_empty() && pid.bytes().all(|byte| byte.is_ascii_digit()),
        "{pid:?} is a process id"
    );
    (client, pid)
}

/// Whether the process runs, a zombie not yet reaped among the running.
fn runs(pid: &str) -> bool {
    Command::new("kill")
        .args(["-0", pid])
        .status()
        .unwrap()
        .success()
}

/// Whether the process is gone within two seconds; the client reaps it on a thread of its own.
fn ends(pid: &str) -> bool {
    let started = Instant::now();
    while runs(pid) {
        if started.elapsed() > Duration::from_secs(2) {
            return false;
        }
        thread::sleep(Duration::from_millis(10));
    }
    true
}

#[test]
fn a_spawned_gateway_answers_through_its_pipes_and_its_exit_ends_the_client() {
    // The child answers the first request with its own request id, then exits.
    let script = r##"IFS= read -r line
id=$(printf '%s' "$line" | sed -n 's/.*"request_id":"\([^"]*\)".*/\1/p')
printf '{"request_id":"%s","outcome":"missing"}\n' "$id"
"##;
    let mut client = Client::spawn(Command::new("sh").args(["-c", script])).unwrap();
    assert_eq!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Missing
    );
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert!(client.take_end());
}

#[test]
fn a_bind_with_no_answer_stops_the_child() {
    let (mut client, pid) = gateway("exec sleep 30");
    assert!(runs(&pid));
    assert_eq!(client.read(read_request(50)), Reply::Unavailable);
    assert!(!client.take_end(), "a late answer leaves the child serving");
    assert!(runs(&pid));
    assert_eq!(
        client.bind(bind_request(), Duration::from_millis(100)),
        BindReply::NoAnswer
    );
    assert!(ends(&pid), "the client stopped the child");
}

#[test]
fn dropping_the_client_stops_the_child() {
    let (client, pid) = gateway("exec sleep 30");
    assert!(runs(&pid));
    let started = Instant::now();
    drop(client);
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(ends(&pid), "the drop stopped the child");
}

/// A child that leaves at the end of its input reports its own exit status through the close, which a close that
/// killed it at once, or one that left its input open, would not report; the close returns when the child has left,
/// inside its wait, which a close that slept its wait out before it looked would not.
#[test]
fn closing_the_client_ends_the_child_s_input_and_reports_its_exit() {
    let script = r##"IFS= read -r line
id=$(printf '%s' "$line" | sed -n 's/.*"request_id":"\([^"]*\)".*/\1/p')
printf '{"request_id":"%s","outcome":"missing"}\n' "$id"
while IFS= read -r line; do :; done
exit 7
"##;
    let mut client = Client::spawn(Command::new("sh").args(["-c", script])).unwrap();
    assert_eq!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Missing
    );
    let (started, wait) = (Instant::now(), Duration::from_secs(10));
    let status = client.close(wait);
    assert_eq!(status.and_then(|status| status.code()), Some(7));
    assert!(started.elapsed() < wait);
}

/// A child that outlives its input is killed and reaped at the wait's end, where a close with no bound would hold
/// its caller, and the close reports no status.
#[test]
fn closing_the_client_kills_a_child_that_outlives_its_input_at_the_wait_s_end() {
    let (client, pid) = gateway("exec sleep 30");
    assert!(runs(&pid));
    let started = Instant::now();
    assert_eq!(client.close(Duration::from_millis(100)), None);
    let took = started.elapsed();
    assert!(
        took >= Duration::from_millis(100) && took < Duration::from_secs(2),
        "{took:?}"
    );
    assert!(ends(&pid), "the close stopped the child");
}

/// A client over two pipes closes its writer, so the far end reads the end of its input, and reports no status.
#[test]
fn closing_a_client_over_two_pipes_closes_its_writer() {
    let (requests, written) = pipe().unwrap();
    let (answers, _answered) = pipe().unwrap();
    let client = Client::new(BufReader::new(answers), written).unwrap();
    let (sender, receiver) = std::sync::mpsc::channel();
    thread::spawn(move || {
        let mut rest = Vec::new();
        let _ = sender.send(std::io::Read::read_to_end(&mut { requests }, &mut rest).map(|_| rest));
    });
    assert_eq!(client.close(Duration::from_secs(10)), None);
    let read = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("the far end reads the end of its input");
    assert_eq!(read.unwrap(), Vec::<u8>::new(), "no line is written");
}

#[test]
fn closing_the_client_ends_the_input_behind_a_writer_that_waits_on_an_unread_answer() {
    let stamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let name = format!(
        "child-gateway-{}-{}",
        std::process::id(),
        stamp.unwrap().as_nanos()
    );
    let dir = std::env::temp_dir().join(name);
    std::fs::create_dir(&dir).unwrap();
    let (marker, ready) = (dir.join("go"), dir.join("ready"));
    let script = r#"while [ ! -e "$0" ]; do sleep 0.01; done
printf '{}\n'
head -c 300000 /dev/zero | tr '\0' x; printf '\n'
: > "$1"
while IFS= read -r line; do :; done
exit 7
"#;
    let mut command = Command::new("sh");
    command.args(["-c", script]).arg(&marker).arg(&ready);
    let mut client = Client::spawn(&mut command).unwrap();
    let candidate = |number: u64| Candidate {
        source: "memory".to_owned(),
        key: format!("k-{number}"),
        revision: number,
        fields: vec!["x".repeat(4000)],
    };
    let find = FindRequest {
        request_id: String::new(),
        handle: "h-1".to_owned(),
        query: "x".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 5,
        deadline_ms: 1,
        candidates: Some((0..32).map(candidate).collect()),
        content_bytes: None,
    };
    assert_eq!(client.find(find), Reply::Unavailable);
    std::fs::write(&marker, b"").unwrap();
    let until = Instant::now() + Duration::from_secs(5);
    while !ready.exists() && Instant::now() < until {
        thread::sleep(Duration::from_millis(1));
    }
    assert!(ready.exists(), "the child wrote its two lines");
    let status = client.close(Duration::from_secs(5));
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(status.and_then(|status| status.code()), Some(7));
}

#[test]
fn closing_the_client_with_no_bound_on_its_wait_reports_the_child_s_exit() {
    let script = "while IFS= read -r line; do :; done\nsleep 1\nexit 7\n";
    let client = Client::spawn(Command::new("sh").args(["-c", script])).unwrap();
    let status = client.close(Duration::MAX);
    assert_eq!(status.and_then(|status| status.code()), Some(7));
}

#[test]
fn closing_a_client_whose_gateway_had_ended_reports_no_status() {
    let (mut client, pid) = gateway("exec sleep 30");
    assert_eq!(
        client.bind(bind_request(), Duration::from_millis(50)),
        BindReply::NoAnswer
    );
    assert!(client.take_end());
    let started = Instant::now();
    assert_eq!(client.close(Duration::from_secs(10)), None);
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(ends(&pid), "the end stopped the child");
}
