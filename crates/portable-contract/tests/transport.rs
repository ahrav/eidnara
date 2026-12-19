//! The client against a scripted peer on a pipe: the peer reads the client's request lines and writes the answer
//! lines a case scripts, at the times it scripts.

use std::collections::HashSet;
use std::io::{BufRead, BufReader, PipeReader, PipeWriter, Write, pipe};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use portable_contract::{
    BindBody, BindReply, BindRequest, Canceller, Candidate, Client, FindAnswer, FindBody,
    FindRequest, MAX_LINE_BYTES, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, Reply,
    Request, decode_request,
};

/// The gateway's side of the two pipes.
struct Peer {
    requests: BufReader<PipeReader>,
    answers: PipeWriter,
}

impl Peer {
    /// The next request line, decoded; `None` once the client's side is closed.
    fn next(&mut self) -> Option<Request> {
        let mut line = Vec::new();
        let read = self.requests.read_until(b'\n', &mut line).unwrap();
        (read > 0).then(|| decode_request(&line).expect("the client writes a valid request"))
    }

    /// The next request's id.
    fn request_id(&mut self) -> String {
        self.next().expect("a request").request_id().to_owned()
    }

    fn send(&mut self, line: &str) {
        self.answers.write_all(line.as_bytes()).unwrap();
        self.answers.write_all(b"\n").unwrap();
        self.answers.flush().unwrap();
    }

    /// Closes the peer's output and counts the request lines that follow until the client's side closes.
    fn remaining(self) -> usize {
        let Self { requests, answers } = self;
        drop(answers);
        requests.split(b'\n').count()
    }
}

/// A client whose peer runs `script` on a thread of its own, with a canceller of the client.
fn connect<T: Send + 'static>(
    script: impl FnOnce(Peer, Canceller) -> T + Send + 'static,
) -> (Client, JoinHandle<T>) {
    let (requests, to_peer) = pipe().unwrap();
    let (from_peer, answers) = pipe().unwrap();
    let client = Client::new(BufReader::new(from_peer), to_peer).unwrap();
    let peer = Peer {
        requests: BufReader::new(requests),
        answers,
    };
    let canceller = client.canceller();
    (client, thread::spawn(move || script(peer, canceller)))
}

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

fn find_request(deadline_ms: u32) -> FindRequest {
    FindRequest {
        request_id: String::new(),
        handle: "h-1".to_owned(),
        query: "alpha".to_owned(),
        sources: vec!["memory".to_owned()],
        limit: 3,
        deadline_ms,
        candidates: None,
    }
}

/// A Find whose line holds about `count` × 4,000 bytes of candidates.
fn find_with_candidates(deadline_ms: u32, count: usize, field: &str) -> FindRequest {
    let candidates = (0..count)
        .map(|n| Candidate {
            source: "memory".to_owned(),
            key: format!("k-{n}"),
            revision: 1,
            fields: vec![field.to_owned()],
        })
        .collect();
    FindRequest {
        candidates: Some(candidates),
        ..find_request(deadline_ms)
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
        existing_project: None,
    }
}

fn read_answer(request_id: &str, outcome: &str) -> String {
    format!(r#"{{"request_id":"{request_id}","outcome":"{outcome}"}}"#)
}

fn found_answer(request_id: &str) -> String {
    format!(
        r#"{{"request_id":"{request_id}","results":[],"sources":[{{"source":"memory","outcome":"complete","freshness":"current"}}]}}"#
    )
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

fn found(reply: Reply<FindAnswer>) -> usize {
    match reply {
        Reply::Answer(FindAnswer {
            body: FindBody::Found { results, sources },
            ..
        }) => {
            assert!(results.is_empty());
            sources.len()
        }
        other => panic!("{other:?} is a found answer"),
    }
}

#[test]
fn an_answer_with_another_request_id_is_discarded_and_the_pending_request_runs_on() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        peer.send(&read_answer(&format!("{id}x"), "denied"));
        peer.send(r#"{"outcome":"denied"}"#);
        peer.send(&read_answer(&id, "missing"));
        peer.remaining()
    });
    assert_eq!(
        outcome(client.read(read_request(2000))),
        ReadOutcome::Missing
    );
    drop(client);
    assert_eq!(peer.join().unwrap(), 0, "the client sent its request once");
}

#[test]
fn an_unknown_field_is_ignored_and_an_unknown_outcome_reads_as_unavailable() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        peer.send(&format!(
            r#"{{"request_id":"{id}","outcome":"vanished","extra":[1]}}"#
        ));
    });
    assert_eq!(
        outcome(client.read(read_request(2000))),
        ReadOutcome::Unavailable
    );
    peer.join().unwrap();
}

#[test]
fn an_answer_behind_the_deadline_but_inside_the_grace_is_delivered() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        // The deadline is 50 ms and the grace 250 ms more.
        thread::sleep(Duration::from_millis(150));
        peer.send(&found_answer(&id));
    });
    assert_eq!(found(client.find(find_request(50))), 1);
    peer.join().unwrap();
}

#[test]
fn a_read_answered_behind_the_deadline_and_the_grace_is_dropped() {
    let (mut client, peer) = connect(|mut peer, _| {
        let late = peer.request_id();
        thread::sleep(Duration::from_millis(450));
        peer.send(&read_answer(&late, "missing"));
        let next = peer.request_id();
        peer.send(&read_answer(&next, "denied"));
        peer.remaining()
    });
    let started = Instant::now();
    assert_eq!(client.read(read_request(50)), Reply::Unavailable);
    let waited = started.elapsed();
    assert!(
        waited >= Duration::from_millis(300),
        "the client waited the deadline and the grace, not {waited:?}"
    );
    assert!(
        !client.take_end(),
        "a late answer leaves the gateway serving"
    );
    // The late answer reaches the client first, while the next request is pending.
    assert_eq!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Denied
    );
    drop(client);
    assert_eq!(peer.join().unwrap(), 0);
}

#[test]
fn a_find_answered_behind_the_deadline_and_the_grace_is_dropped() {
    let (mut client, peer) = connect(|mut peer, _| {
        let late = peer.request_id();
        thread::sleep(Duration::from_millis(450));
        peer.send(&found_answer(&late));
        let next = peer.request_id();
        peer.send(&read_answer(&next, "denied"));
        peer.remaining()
    });
    assert_eq!(client.find(find_request(50)), Reply::Unavailable);
    assert_eq!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Denied
    );
    drop(client);
    assert_eq!(peer.join().unwrap(), 0);
}

#[test]
fn an_answer_behind_a_cancel_is_dropped() {
    let (mut client, peer) = connect(|mut peer, canceller| {
        let cancelled = peer.request_id();
        // The request is pending once its line is read.
        canceller.cancel();
        thread::sleep(Duration::from_millis(1000));
        peer.send(&read_answer(&cancelled, "missing"));
        let next = peer.request_id();
        peer.send(&format!(
            r#"{{"request_id":"{next}","outcome":"changed","key":"k-2","revision":5}}"#
        ));
        let after = peer.request_id();
        peer.send(&read_answer(&after, "denied"));
        peer.remaining()
    });
    let canceller = client.canceller();
    let started = Instant::now();
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert!(
        started.elapsed() < Duration::from_millis(500),
        "the cancel ended the wait at once, before the cancelled answer came"
    );
    assert!(
        !client.take_end(),
        "a cancel after the write leaves the gateway serving"
    );
    assert!(matches!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Changed { revision: 5, .. }
    ));
    // A cancel with no request pending cancels no later request.
    canceller.cancel();
    assert_eq!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Denied
    );
    drop(client);
    assert_eq!(peer.join().unwrap(), 0);
}

const BOUND: &str = r#""version":1,"handle":"h-1","capabilities":[{"source":"memory","operations":["find","read"]}],"scope":{"workspace":"ws-7","principal":"p-1"}"#;

#[test]
fn a_bind_answered_within_its_wait_is_delivered() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        peer.send(&format!(r#"{{"request_id":"{id}",{BOUND}}}"#));
        // The peer's output stays open while the test holds it.
        peer
    });
    // A wait past what an instant can hold is a wait with no bound, not an overflow.
    let reply = client.bind(bind_request(), Duration::MAX);
    let BindReply::Answer(answer) = reply else {
        panic!("{reply:?} is an answer");
    };
    assert!(matches!(answer.body, BindBody::Bound { version: 1, .. }));
    let peer = peer.join().unwrap();
    assert!(!client.take_end());
    drop(client);
    assert_eq!(peer.remaining(), 0);
}

#[test]
fn a_bind_with_no_answer_within_its_wait_ends_the_gateway_and_its_late_answer_is_dropped() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        thread::sleep(Duration::from_millis(300));
        peer.send(&format!(r#"{{"request_id":"{id}",{BOUND}}}"#));
        peer.remaining()
    });
    let started = Instant::now();
    assert_eq!(
        client.bind(bind_request(), Duration::from_millis(150)),
        BindReply::NoAnswer
    );
    assert!(started.elapsed() >= Duration::from_millis(150));
    // The client treats the gateway as ended: it writes no later request and delivers no later answer.
    thread::sleep(Duration::from_millis(300));
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert_eq!(
        client.bind(bind_request(), Duration::from_secs(5)),
        BindReply::Unavailable
    );
    assert!(client.take_end());
    assert!(!client.take_end());
    // The peer counts its lines when its input closes, which the client's end does without a drop.
    assert_eq!(peer.join().unwrap(), 0, "no request followed the Bind");
    drop(client);
}

#[test]
fn a_cancelled_bind_answers_no_answer_and_ends_the_gateway() {
    let (mut client, peer) = connect(|mut peer, canceller| {
        let id = peer.request_id();
        canceller.cancel();
        thread::sleep(Duration::from_millis(200));
        peer.send(&format!(r#"{{"request_id":"{id}",{BOUND}}}"#));
        peer.remaining()
    });
    assert_eq!(
        client.bind(bind_request(), Duration::from_secs(5)),
        BindReply::NoAnswer
    );
    assert!(client.take_end());
    assert_eq!(peer.join().unwrap(), 0);
    drop(client);
}

#[test]
fn after_the_output_ends_the_pending_and_later_requests_answer_unavailable_and_the_end_is_reported_once()
 {
    let (mut client, peer) = connect(|mut peer, _| {
        peer.request_id();
        peer.remaining()
    });
    assert!(!client.take_end());
    let started = Instant::now();
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "the end ended the wait"
    );
    assert!(client.take_end());
    assert!(!client.take_end());
    assert_eq!(client.find(find_request(5000)), Reply::Unavailable);
    assert!(!client.take_end());
    assert_eq!(
        peer.join().unwrap(),
        0,
        "no request was written after the end"
    );
    drop(client);
}

#[test]
fn an_end_seen_while_no_request_is_pending_writes_no_later_line() {
    let (mut client, peer) = connect(|peer, _| {
        let Peer { requests, answers } = peer;
        drop(answers);
        requests
    });
    let requests = peer.join().unwrap();
    // The reader thread reads the end at once; the wait lets it queue the end before the request.
    thread::sleep(Duration::from_millis(100));
    assert!(client.take_end());
    assert!(!client.take_end());
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    drop(client);
    assert_eq!(requests.split(b'\n').count(), 0);
}

#[test]
fn a_failed_write_ends_the_gateway() {
    let (mut client, peer) = connect(|peer, _| {
        let Peer { requests, answers } = peer;
        drop(requests);
        answers
    });
    let _answers = peer.join().unwrap();
    let started = Instant::now();
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert!(started.elapsed() < Duration::from_secs(5));
    assert!(client.take_end());
}

#[test]
fn a_last_line_with_no_newline_is_not_delivered() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        peer.answers
            .write_all(read_answer(&id, "missing").as_bytes())
            .unwrap();
        peer.remaining()
    });
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert!(client.take_end());
    assert_eq!(peer.join().unwrap(), 0);
}

#[test]
fn a_line_the_gateway_does_not_read_bounds_the_call_and_ends_the_gateway() {
    let (mut client, peer) = connect(|peer, _| {
        // The peer reads nothing for two seconds and keeps both pipes open.
        thread::sleep(Duration::from_secs(2));
        peer
    });
    // About 400 KiB, far past a pipe's buffer.
    let field = "x".repeat(4000);
    let started = Instant::now();
    assert_eq!(
        client.find(find_with_candidates(50, 100, &field)),
        Reply::Unavailable
    );
    assert_eq!(
        client.find(find_with_candidates(50, 100, &field)),
        Reply::Unavailable
    );
    let waited = started.elapsed();
    assert!(
        waited < Duration::from_millis(1500),
        "each call ended at its deadline and grace, not {waited:?}"
    );
    assert!(client.take_end(), "the second call found the input wedged");
    drop(client);
    drop(peer.join().unwrap());
}

#[test]
fn a_request_the_contract_refuses_is_refused_by_the_client_and_not_written() {
    // The peer's output stays open while the test holds it.
    let (mut client, peer) = connect(|peer, _| peer);
    let refused = |reply: Reply<FindAnswer>| match reply {
        Reply::Answer(FindAnswer {
            request_id: Some(id),
            body: FindBody::Refused { refusal },
        }) => {
            assert_eq!(refusal, Refusal::MalformedRequest);
            id
        }
        other => panic!("{other:?} is a refusal"),
    };
    let out_of_range = FindRequest {
        limit: 33,
        ..find_request(5000)
    };
    assert!(refused(client.find(out_of_range)).starts_with('c'));
    // Each control byte escapes to six bytes, so the line passes the bound though every field is in range.
    let escaped = "\u{1}".repeat(4096);
    refused(client.find(find_with_candidates(5000, 1024, &escaped)));
    let peer = peer.join().unwrap();
    assert!(!client.take_end());
    drop(client);
    assert_eq!(peer.remaining(), 0);
}

#[test]
fn a_line_over_the_bound_and_an_undecodable_line_are_not_delivered() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        // The bound's worth of spaces, then an answer that would decode if the rest of the line were read as a
        // line of its own.
        let tail = read_answer(&id, "missing");
        peer.send(&format!("{}{tail}", " ".repeat(MAX_LINE_BYTES)));
        peer.send(&format!(r#"{{"request_id":"{id}","outcome":"#));
        peer.send(&format!(r#"{{"request_id":"{id}","outcome":"content"}}"#));
        peer.send(&read_answer(&id, "denied"));
    });
    assert_eq!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Denied
    );
    peer.join().unwrap();
}

#[test]
fn a_line_at_the_bound_is_delivered_and_one_byte_over_it_is_not() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        // With its newline a padded answer holds `bytes` bytes.
        let padded = |outcome: &str, bytes: usize| {
            let head = format!(r#"{{"request_id":"{id}","outcome":"{outcome}","pad":""#);
            format!("{head}{}\"}}", "x".repeat(bytes - head.len() - 3))
        };
        peer.send(&padded("missing", MAX_LINE_BYTES + 1));
        peer.send(&padded("denied", MAX_LINE_BYTES));
    });
    assert_eq!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Denied
    );
    peer.join().unwrap();
}

#[test]
fn every_request_carries_a_request_id_of_its_own() {
    let script = |mut peer: Peer, _| {
        let mut ids = Vec::new();
        while let Some(request) = peer.next() {
            let id = request.request_id().to_owned();
            peer.send(&read_answer(&id, "missing"));
            ids.push(id);
        }
        ids
    };
    let (mut first, first_peer) = connect(script);
    let (mut second, second_peer) = connect(script);
    for _ in 0..3 {
        assert_eq!(
            outcome(first.read(read_request(5000))),
            ReadOutcome::Missing
        );
        assert_eq!(
            outcome(second.read(read_request(5000))),
            ReadOutcome::Missing
        );
    }
    drop((first, second));
    let ids: Vec<String> = [first_peer, second_peer]
        .into_iter()
        .flat_map(|peer| peer.join().unwrap())
        .collect();
    assert_eq!(ids.len(), 6, "each call wrote one line");
    assert_eq!(
        ids.iter().collect::<HashSet<_>>().len(),
        6,
        "{ids:?} are distinct"
    );
}

#[cfg(unix)]
mod child {
    use std::path::PathBuf;
    use std::process::Command;

    use super::*;

    /// A shell gateway that writes its process id to a file of its own, then runs `body`.
    fn gateway(name: &str, body: &str) -> (Client, PathBuf) {
        let pid_file =
            std::env::temp_dir().join(format!("portable-contract-{}-{name}", std::process::id()));
        let script = format!("echo $$ > '{}'\n{body}", pid_file.display());
        let client = Client::spawn(Command::new("sh").args(["-c", &script])).unwrap();
        (client, pid_file)
    }

    /// Whether the process the file names still runs, read once the file is written.
    fn runs(pid_file: &PathBuf) -> bool {
        let pid = loop {
            match std::fs::read_to_string(pid_file) {
                Ok(pid) if pid.ends_with('\n') => break pid,
                _ => thread::sleep(Duration::from_millis(10)),
            }
        };
        Command::new("kill")
            .args(["-0", pid.trim()])
            .status()
            .unwrap()
            .success()
    }

    #[test]
    fn a_spawned_gateway_answers_through_its_pipes_and_its_exit_ends_the_client() {
        // The child answers the first request with its own request id, then exits.
        let (mut client, pid_file) = gateway(
            "answers",
            r##"IFS= read -r line
id=$(printf '%s' "$line" | sed -n 's/.*"request_id":"\([^"]*\)".*/\1/p')
printf '{"request_id":"%s","outcome":"missing"}\n' "$id"
"##,
        );
        assert_eq!(
            outcome(client.read(read_request(5000))),
            ReadOutcome::Missing
        );
        assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
        assert!(client.take_end());
        std::fs::remove_file(pid_file).unwrap();
    }

    #[test]
    fn a_bind_with_no_answer_stops_the_child() {
        let (mut client, pid_file) = gateway("silent", "exec sleep 30");
        assert!(runs(&pid_file));
        assert_eq!(client.read(read_request(50)), Reply::Unavailable);
        assert!(!client.take_end(), "a late answer leaves the child serving");
        assert!(runs(&pid_file));
        assert_eq!(
            client.bind(bind_request(), Duration::from_millis(100)),
            BindReply::NoAnswer
        );
        assert!(!runs(&pid_file), "the client stopped the child");
        std::fs::remove_file(pid_file).unwrap();
    }

    #[test]
    fn dropping_the_client_stops_the_child() {
        let (client, pid_file) = gateway("dropped", "exec sleep 30");
        assert!(runs(&pid_file));
        let started = Instant::now();
        drop(client);
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(!runs(&pid_file), "the drop stopped the child");
        std::fs::remove_file(pid_file).unwrap();
    }
}
