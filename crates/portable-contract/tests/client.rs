//! The client against a scripted peer on a pipe: the peer reads the client's request lines and writes the answer
//! lines a case scripts, at the times it scripts.

use std::collections::HashSet;
use std::io::{BufRead, BufReader, PipeReader, PipeWriter, Write, pipe};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use portable_contract::{
    BindBody, BindReply, BindRequest, Client, FindAnswer, FindBody, FindRequest, MAX_LINE_BYTES,
    ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Reply, Request, decode_request,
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

/// A client whose peer runs `script` on a thread of its own.
fn connect<T: Send + 'static>(
    script: impl FnOnce(Peer) -> T + Send + 'static,
) -> (Client, JoinHandle<T>) {
    let (requests, to_peer) = pipe().unwrap();
    let (from_peer, answers) = pipe().unwrap();
    let client = Client::new(BufReader::new(from_peer), to_peer);
    let peer = Peer {
        requests: BufReader::new(requests),
        answers,
    };
    (client, thread::spawn(move || script(peer)))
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

fn outcome(reply: Reply<ReadAnswer>) -> ReadOutcome {
    match reply {
        Reply::Answer(ReadAnswer {
            body: ReadBody::Answered(outcome),
            ..
        }) => outcome,
        other => panic!("{other:?} is an answered Read"),
    }
}

#[test]
fn an_answer_with_another_request_id_is_discarded_and_the_pending_request_runs_on() {
    let (mut client, peer) = connect(|mut peer| {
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
    let (mut client, peer) = connect(|mut peer| {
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
    let (mut client, peer) = connect(|mut peer| {
        let id = peer.request_id();
        // The deadline is 50 ms and the grace 250 ms more.
        thread::sleep(Duration::from_millis(150));
        peer.send(&format!(
            r#"{{"request_id":"{id}","results":[],"sources":[{{"source":"memory","outcome":"complete","freshness":"current"}}]}}"#
        ));
    });
    let reply = client.find(find_request(50));
    let Reply::Answer(FindAnswer {
        body: FindBody::Found { results, sources },
        ..
    }) = reply
    else {
        panic!("{reply:?} is a found answer");
    };
    assert!(results.is_empty());
    assert_eq!(sources.len(), 1);
    peer.join().unwrap();
}

#[test]
fn an_answer_behind_the_deadline_and_the_grace_is_dropped() {
    let (mut client, peer) = connect(|mut peer| {
        let late = peer.request_id();
        thread::sleep(Duration::from_millis(700));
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
    // The late answer reaches the client first, while the next request is pending.
    assert_eq!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Denied
    );
    drop(client);
    assert_eq!(peer.join().unwrap(), 0);
}

#[test]
fn an_answer_behind_a_cancel_is_dropped() {
    let (mut client, peer) = connect(|mut peer| {
        let cancelled = peer.request_id();
        thread::sleep(Duration::from_millis(400));
        peer.send(&read_answer(&cancelled, "missing"));
        let next = peer.request_id();
        peer.send(&read_answer(&next, "denied"));
        peer.remaining()
    });
    let canceller = client.canceller();
    let cancelling = thread::spawn(move || {
        thread::sleep(Duration::from_millis(100));
        canceller.cancel();
        canceller
    });
    let started = Instant::now();
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert!(
        started.elapsed() < Duration::from_millis(400),
        "the cancel ended the wait before the answer came"
    );
    // A cancel with no request pending cancels no later request.
    let canceller = cancelling.join().unwrap();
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
    let (mut client, peer) = connect(|mut peer| {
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
    let (mut client, peer) = connect(|mut peer| {
        let id = peer.request_id();
        thread::sleep(Duration::from_millis(400));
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
    thread::sleep(Duration::from_millis(400));
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert_eq!(
        client.bind(bind_request(), Duration::from_secs(5)),
        BindReply::Unavailable
    );
    assert!(client.take_end());
    assert!(!client.take_end());
    drop(client);
    assert_eq!(peer.join().unwrap(), 0, "no request followed the Bind");
}

#[test]
fn after_the_output_ends_the_pending_and_later_requests_answer_unavailable_and_the_end_is_reported_once()
 {
    let (mut client, peer) = connect(|mut peer| {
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
    drop(client);
    assert_eq!(
        peer.join().unwrap(),
        0,
        "no request was written after the end"
    );
}

#[test]
fn an_end_while_no_request_is_pending_answers_the_next_request_unavailable() {
    let (mut client, peer) = connect(|peer| {
        drop(peer.answers);
        peer.requests
    });
    let requests = peer.join().unwrap();
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert!(client.take_end());
    assert!(!client.take_end());
    drop(requests);
}

#[test]
fn a_line_over_the_bound_and_an_undecodable_line_are_not_delivered() {
    let (mut client, peer) = connect(|mut peer| {
        let id = peer.request_id();
        let head = format!(r#"{{"request_id":"{id}","outcome":"missing","pad":""#);
        // With its newline the line holds one byte more than the bound; the answer would decode if delivered.
        let pad = "x".repeat(MAX_LINE_BYTES - head.len() - 2);
        peer.send(&format!("{head}{pad}\"}}"));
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
fn a_line_at_the_bound_is_delivered() {
    let (mut client, peer) = connect(|mut peer| {
        let id = peer.request_id();
        let head = format!(r#"{{"request_id":"{id}","outcome":"missing","pad":""#);
        // With its newline the line holds exactly the bound.
        let pad = "x".repeat(MAX_LINE_BYTES - head.len() - 3);
        peer.send(&format!("{head}{pad}\"}}"));
    });
    assert_eq!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Missing
    );
    peer.join().unwrap();
}

#[test]
fn every_request_carries_a_request_id_of_its_own() {
    let script = |mut peer: Peer| {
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
#[test]
fn a_spawned_gateway_answers_through_its_pipes_and_its_exit_ends_the_client() {
    use std::process::Command;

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
