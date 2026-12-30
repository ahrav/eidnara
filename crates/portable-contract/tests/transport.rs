//! The client against a scripted peer on a pipe: the peer reads the client's request lines and writes the answer
//! lines a case scripts, at the times it scripts.

use std::collections::HashSet;
use std::io::{BufRead, BufReader, PipeReader, PipeWriter, Write, pipe};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use portable_contract::{
    BindAnswer, BindBody, BindReply, BindRequest, Canceller, Candidate, Client, CorrectForm,
    Coverage, FindAnswer, FindBody, FindRequest, Freshness, Gap, MAX_LINE_BYTES, MemoryContent,
    PutForm, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Refusal, Reply, Request, RetireForm,
    Scope, WriteAnswer, WriteBody, WriteForm, WriteOutcome, WriteRequest, decode_answer,
    decode_request,
};
use serde_json::Value;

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

    /// Sends a line behind the client's end of the gateway. The client's reader reads the latch ahead of each new
    /// line, so it may have left and closed the pipe, and the write then meets a broken pipe, lawfully.
    fn send_behind_the_end(&mut self, line: &str) {
        let written = self.answers.write_all(format!("{line}\n").as_bytes());
        assert!(
            written.as_ref().map_or_else(
                |error| error.kind() == std::io::ErrorKind::BrokenPipe,
                |()| true
            ),
            "{written:?}"
        );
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

/// A `write` that puts a record, or corrects or retires the one at `k-1` and revision 4.
fn write_request(form: Form, deadline_ms: u32) -> WriteRequest {
    let content = MemoryContent {
        category: "FACT".to_owned(),
        summary: "a velvet harbor".to_owned(),
        rationale: String::new(),
    };
    let (key, revision) = ("k-1".to_owned(), 4);
    WriteRequest {
        request_id: String::new(),
        handle: "h-1".to_owned(),
        source: "memory".to_owned(),
        write_id: "a-lamp".to_owned(),
        deadline_ms,
        form: match form {
            Form::Put => WriteForm::Put(PutForm { content }),
            Form::Correct => WriteForm::Correct(CorrectForm {
                key,
                revision,
                content,
            }),
            Form::Retire => WriteForm::Retire(RetireForm { key, revision }),
        },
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
        existing_project: false,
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
        // An id that the pending one begins with, as an earlier request's `c1` is to a pending `c12`.
        peer.send(&read_answer(&id[..id.len() - 1], "denied"));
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

/// A refusal that carries no request id reaches no pending request: a gateway writes one for a line it could not
/// read, and the pending Bind, Find and Read each run on to their own answers. A client that pairs a line under no
/// id with the request it has pending, as one that reads an absent id as a match does, takes the refusal for
/// each and fails here.
#[test]
fn a_refusal_with_no_request_id_is_discarded_and_the_pending_request_runs_on() {
    const UNPAIRED: &str = r#"{"refusal":"malformed_request"}"#;
    let (reply, client, peer) = bind_with(&[UNPAIRED, BOUND_ANSWER], Duration::from_secs(5));
    assert_eq!(handle(&reply), "h-1");
    drop((client, peer.join().unwrap()));
    let (mut client, peer) = connect(move |mut peer, _| {
        let id = peer.request_id();
        peer.send(UNPAIRED);
        peer.send(&found_answer(&id));
        let id = peer.request_id();
        peer.send(UNPAIRED);
        peer.send(&read_answer(&id, "missing"));
    });
    assert_eq!(found(client.find(find_request(2000))), 1);
    assert_eq!(
        outcome(client.read(read_request(2000))),
        ReadOutcome::Missing
    );
    peer.join().unwrap();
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
fn stray_lines_do_not_stretch_the_wait() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        for _ in 0..6 {
            thread::sleep(Duration::from_millis(80));
            peer.send(&read_answer(&format!("{id}x"), "denied"));
        }
        peer.send(&read_answer(&id, "missing"));
        peer
    });
    assert_eq!(client.read(read_request(50)), Reply::Unavailable);
    drop(peer.join().unwrap());
}

fn written_line(key: &str, revision: u64) -> String {
    format!(r#""outcome":"written","key":"{key}","revision":{revision}"#)
}

const PROTECTED: &str = r#""refusal":"record_protected""#;

/// Each line breaks one part of the client rule for a `write` of its form, as the bullet of "Client rules" in
/// `docs/portable-contract.md` has it: the client delivers the fitting line behind it, and with none it answers its own
/// `unavailable` at the deadline plus the grace. The last two lines hold a `written` short of its pair, which no answer
/// decodes from. Rejects a client that takes any answer that decodes, one that weighs the key or the revision of
/// `written` alone, one that has one rule for a `correct` and a `retire`, and one that lets a `put` have a pair.
#[test]
fn an_answer_that_no_write_of_its_form_can_have_is_discarded_and_the_write_runs_on() {
    let unfit = [
        (Form::Correct, written_line("k-2", 5)),
        (Form::Correct, written_line("k-1", 4)),
        (Form::Retire, written_line("k-1", 5)),
        (Form::Retire, written_line("k-2", 4)),
        (Form::Correct, changed_line("k-1", 4)),
        (Form::Retire, changed_line("k-1", 4)),
        (Form::Put, changed_line("k-2", 5)),
        (Form::Put, r#""outcome":"missing""#.to_owned()),
        (Form::Put, PROTECTED.to_owned()),
    ];
    let undecodable = [
        (Form::Put, r#""outcome":"written","revision":1"#.to_owned()),
        (Form::Put, r#""outcome":"written","key":"k-9""#.to_owned()),
    ];
    let decodes = |line: &str| {
        let line = format!(r#"{{"request_id":"r-1",{line}}}"#);
        decode_answer::<WriteAnswer>(line.as_bytes()).is_some()
    };
    assert!(!undecodable.iter().any(|(_, line)| decodes(line)));
    for (_, line) in &unfit {
        assert!(decodes(line), "{line} is refused for its fit alone");
    }
    thread::scope(|scope| {
        for (form, line) in unfit.iter().chain(&undecodable) {
            let fitting = match form {
                Form::Put => written_line("k-9", 1),
                Form::Correct => written_line("k-1", 5),
                Form::Retire => written_line("k-1", 4),
            };
            scope.spawn(move || {
                let (delivered, _) = exchanged(Asked::Write(*form), &[line, &fitting], 5000);
                let delivered = delivered.map(|body| body.json());
                assert_eq!(delivered, Some(object(&fitting)), "{form:?} behind {line}");
                let (delivered, waited) = exchanged(Asked::Write(*form), &[line], 1);
                assert_eq!(delivered, None, "{form:?}: {line} alone");
                assert!(waited >= Duration::from_millis(251), "{line}: {waited:?}");
            });
        }
    });
}

/// Every other answer of a `write` that decodes fits: what each form can have of the pair's state, and to each form
/// `denied`, `write_id_reused`, the client's fallbacks for an unknown outcome and an unknown refusal, and a refusal that a
/// `write` never has, which reads as an unknown one. Rejects a client that drops a refusal of a form that it does not
/// expect, and one that holds another revision to a higher one or a `correct`'s to the next.
#[test]
fn every_other_answer_of_a_write_fits_its_request() {
    for (form, line) in [
        (Form::Put, written_line("k-1", 4)),
        (Form::Correct, written_line("k-1", 9)),
        (Form::Correct, written_line("k-1", 3)),
        (Form::Correct, changed_line("k-1", 3)),
        (Form::Retire, changed_line("k-1", 3)),
        (Form::Correct, changed_line("k-1", 5)),
        (Form::Correct, changed_line("k-2", 4)),
        (Form::Correct, r#""outcome":"missing""#.to_owned()),
        (Form::Correct, PROTECTED.to_owned()),
        (Form::Retire, changed_line("k-1", 5)),
        (Form::Retire, changed_line("k-2", 4)),
        (Form::Retire, r#""outcome":"missing""#.to_owned()),
        (Form::Retire, PROTECTED.to_owned()),
    ] {
        let (delivered, _) = exchanged(Asked::Write(form), &[&line], 5000);
        let delivered = delivered.map(|body| body.json());
        assert_eq!(delivered, Some(object(&line)), "{form:?}");
    }
    let answered = |outcome| Some(Body::Write(WriteBody::Answered(outcome)));
    let refused = |refusal| Some(Body::Write(WriteBody::Refused { refusal }));
    for form in FORMS {
        for (line, body) in [
            (r#""outcome":"denied""#, answered(WriteOutcome::Denied)),
            (
                r#""outcome":"unavailable""#,
                answered(WriteOutcome::Unavailable),
            ),
            (
                r#""outcome":"a_later_word""#,
                answered(WriteOutcome::Unavailable),
            ),
            (
                r#""refusal":"write_id_reused""#,
                refused(Refusal::WriteIdReused),
            ),
            (
                r#""refusal":"malformed_request""#,
                refused(Refusal::MalformedRequest),
            ),
            (
                r#""refusal":"a_later_word""#,
                refused(Refusal::Unrecognized),
            ),
            (
                r#""refusal":"already_bound""#,
                refused(Refusal::Unrecognized),
            ),
        ] {
            let (delivered, _) = exchanged(Asked::Write(form), &[line], 5000);
            assert_eq!(delivered, body, "{form:?}: {line}");
        }
    }
}

/// A `write` that no fitting line answers is answered `unavailable` by the client itself: at its deadline plus the grace,
/// behind which the gateway serves on and the late answer reaches no later `write`, and when the output ends, behind which
/// every later `write` is answered so and none is written. Rejects a client that waits longer than the `write`'s own
/// deadline, which takes the late answer, and
/// one that takes a line which does not fit for the answer where the output ends behind it.
#[test]
fn a_pending_write_answers_unavailable_at_its_deadline_and_when_the_output_ends() {
    let (mut client, peer) = connect(|mut peer, _| {
        let late = peer.request_id();
        let answer = |id: &str, revision| {
            let line = written_line("k-1", revision);
            format!(r#"{{"request_id":"{id}",{line}}}"#)
        };
        // The late answer stands in the pipe before the next `write` is read, a second behind the first.
        thread::sleep(Duration::from_secs(1));
        peer.send(&answer(&late, 5));
        let next = peer.request_id();
        peer.send(&answer(&next, 6));
        let last = peer.request_id();
        let unfit = changed_line("k-1", 4);
        peer.send(&format!(r#"{{"request_id":"{last}",{unfit}}}"#));
        peer.remaining()
    });
    let correct = |deadline_ms| write_request(Form::Correct, deadline_ms);
    let started = Instant::now();
    assert_eq!(client.write(correct(50)), Reply::Unavailable);
    let waited = started.elapsed();
    assert!(waited >= Duration::from_millis(300), "{waited:?}");
    assert!(!client.take_end(), "the gateway serves on");
    let Reply::Answer(answer) = client.write(correct(5000)) else {
        panic!("the next `write` is answered");
    };
    let (key, revision) = ("k-1".to_owned(), 6);
    let written = WriteOutcome::Written { key, revision };
    assert_eq!(answer.body, WriteBody::Answered(written));
    assert_eq!(client.write(correct(5000)), Reply::Unavailable);
    assert!(client.take_end());
    for form in FORMS {
        assert_eq!(client.write(write_request(form, 5000)), Reply::Unavailable);
    }
    assert_eq!(peer.join().unwrap(), 0, "nothing is written behind the end");
}

/// The client sends each `write` once, as the caller gave it but for the request id, which is the client's own whatever
/// the caller names its request or its `write_id`, so the same `write_id` sent again goes under another request id. A
/// `write` that the contract refuses it refuses itself and never writes. Rejects a client that sends a `write` again by
/// itself, one that makes a part of the request id of the `write_id`, and one that makes a `write_id` of its own.
#[test]
fn a_write_goes_out_once_as_given_under_a_request_id_of_the_clients_own() {
    let (mut client, peer) = connect(|mut peer, _| {
        let mut sent = Vec::new();
        while let Some(request) = peer.next() {
            peer.send(&read_answer(request.request_id(), "unavailable"));
            sent.push(request);
        }
        sent
    });
    let given = |form| WriteRequest {
        request_id: "fixed".to_owned(),
        ..write_request(form, 5000)
    };
    let answer = |reply: Reply<WriteAnswer>| match reply {
        Reply::Answer(answer) => (answer.request_id.expect("an id"), answer.body),
        Reply::Unavailable => panic!("the gateway answers each"),
    };
    let twice = [FORMS, FORMS].concat();
    let mut ids = Vec::new();
    for &form in &twice {
        let (id, body) = answer(client.write(given(form)));
        assert_eq!(body, WriteBody::Answered(WriteOutcome::Unavailable));
        ids.push(id);
    }
    let unnamed = WriteRequest {
        write_id: String::new(),
        ..given(Form::Put)
    };
    let (_, body) = answer(client.write(unnamed));
    let refusal = Refusal::MalformedRequest;
    assert_eq!(body, WriteBody::Refused { refusal });
    drop(client);
    let expected: Vec<Request> = (ids.iter().zip(&twice))
        .map(|(id, &form)| {
            Request::Write(WriteRequest {
                request_id: id.clone(),
                ..given(form)
            })
        })
        .collect();
    assert_eq!(peer.join().unwrap(), expected);
    let distinct: HashSet<&str> = ids.iter().map(String::as_str).collect();
    assert_eq!(distinct.len(), 6, "{ids:?}");
    for own in ["fixed", "a-lamp", "h-1", "k-1", "velvet"] {
        assert!(ids.iter().all(|id| !id.contains(own)), "{own}: {ids:?}");
    }
}

#[test]
fn a_read_answered_behind_the_deadline_and_the_grace_is_dropped() {
    let (mut client, peer) = connect(|mut peer, _| {
        let late = peer.request_id();
        let next = peer.request_id();
        peer.send(&read_answer(&late, "missing"));
        peer.send(&read_answer(&next, "denied"));
        peer.remaining()
    });
    let started = Instant::now();
    assert_eq!(client.read(read_request(50)), Reply::Unavailable);
    let waited = started.elapsed();
    assert!(
        waited >= Duration::from_millis(300) && waited < Duration::from_millis(800),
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
        let next = peer.request_id();
        let stale = found_line(
            &[result("memory", "late", 1)],
            r#"{"source":"memory","outcome":"complete","freshness":"current"}"#,
        );
        peer.send(&format!(r#"{{"request_id":"{late}",{stale}}}"#));
        peer.send(&found_answer(&next));
        peer.remaining()
    });
    let started = Instant::now();
    assert_eq!(client.find(find_request(50)), Reply::Unavailable);
    let waited = started.elapsed();
    assert!(
        waited >= Duration::from_millis(300) && waited < Duration::from_millis(800),
        "the client waited the deadline and the grace, not {waited:?}"
    );
    // The late answer, which a Find decodes, reaches the client while the next Find is pending.
    assert_eq!(found(client.find(find_request(5000))), 1);
    drop(client);
    assert_eq!(peer.join().unwrap(), 0);
}

#[test]
fn a_cancel_before_its_request_starts_holds_and_reaches_that_request_alone() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        peer.send(&read_answer(&id, "missing"));
        // The output stays open while the peer counts the request lines that follow, so no end of the gateway
        // stands in for a cancel.
        let Peer { requests, answers } = peer;
        (requests.split(b'\n').count(), answers)
    });
    let first = client.canceller();
    first.cancel();
    // The cancel came before the request started, so the request is never written.
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    // The canceller named the first request; the second is no business of it.
    first.cancel();
    assert_eq!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Missing
    );
    // A newer request's cancel holds against the ended request's canceller, fired behind it.
    client.canceller().cancel();
    first.cancel();
    assert_eq!(client.read(read_request(200)), Reply::Unavailable);
    assert!(!client.take_end(), "the cancels left the gateway serving");
    drop(client);
    let (lines, _answers) = peer.join().unwrap();
    assert_eq!(lines, 0, "the cancelled requests were not written");
}

#[test]
fn an_answer_behind_a_cancel_is_dropped() {
    let (mut client, peer) = connect(|mut peer, canceller| {
        let cancelled = peer.request_id();
        // The request is pending once its line is read.
        canceller.cancel();
        // The cancelled answer comes once the next request is pending, and before that request's own answer.
        let next = peer.request_id();
        peer.send(&read_answer(&cancelled, "missing"));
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
        started.elapsed() < Duration::from_millis(1500),
        "the cancel ended the wait at once, not at the deadline"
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

/// A Bind's answer under a wait, from a peer that sends `lines` for its request id and keeps its output open,
/// with the peer's thread, which the test joins behind its assertions on the reply.
fn bind_with(
    lines: &'static [&'static str],
    wait: Duration,
) -> (BindReply, Client, JoinHandle<Peer>) {
    let (mut client, peer) = connect(move |mut peer, _| {
        let id = peer.request_id();
        for line in lines {
            peer.send(&line.replace("ID", &id));
        }
        peer
    });
    let reply = client.bind(bind_request(), wait);
    (reply, client, peer)
}

const BOUND_ANSWER: &str = r#"{"request_id":"ID","version":1,"handle":"h-1","capabilities":[{"source":"memory","operations":["find","read"]}],"scope":{"workspace":"ws-7","principal":"p-1"}}"#;

/// A binding whose scope is not the one that Bind named, which no client rule holds against it.
const BOUND_TO_ANOTHER_SCOPE: &str = r#"{"request_id":"ID","version":1,"handle":"h-1","capabilities":[],"scope":{"workspace":"ws-8","principal":"p-2"}}"#;

fn handle(reply: &BindReply) -> &str {
    match reply {
        BindReply::Answer(BindAnswer {
            body: BindBody::Bound { handle, .. },
            ..
        }) => handle,
        other => panic!("{other:?} is a binding"),
    }
}

#[test]
fn a_bind_answered_within_its_wait_is_delivered() {
    for lines in [&[BOUND_ANSWER], &[BOUND_TO_ANOTHER_SCOPE]] {
        let (reply, mut client, peer) = bind_with(lines, Duration::from_secs(5));
        assert_eq!(handle(&reply), "h-1");
        assert!(!client.take_end());
        let peer = peer.join().unwrap();
        drop(client);
        assert_eq!(peer.remaining(), 0);
    }
}

#[test]
fn a_bind_with_no_bound_on_its_wait_is_delivered() {
    // A wait past what an instant can hold is a wait with no bound, not an overflow; a watchdog cancels the Bind
    // after five seconds, so a client that delivers nothing fails the test instead of hanging it.
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        peer.send(&BOUND_ANSWER.replace("ID", &id));
        peer
    });
    let watchdog = client.canceller();
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(5));
        watchdog.cancel();
    });
    let reply = client.bind(bind_request(), Duration::MAX);
    assert_eq!(handle(&reply), "h-1");
    drop(peer.join().unwrap());
}

#[test]
fn a_bind_line_that_holds_a_refusal_is_a_refusal() {
    // Versions that do not decode read as absent, and the members of a binding beside the refusal are no answer,
    // its version among them, which the Bind did not offer.
    const REFUSED: &str = concat!(
        r#"{"request_id":"ID","refusal":"unsupported_version","versions":["1"],"version":2,"handle":"h-x","#,
        r#""capabilities":[],"scope":{"workspace":"ws-7","principal":"p-1"}}"#
    );
    let (reply, mut client, peer) = bind_with(&[REFUSED, BOUND_ANSWER], Duration::from_secs(5));
    assert!(matches!(
        reply,
        BindReply::Answer(BindAnswer {
            body: BindBody::Refused {
                refusal: Refusal::UnsupportedVersion,
                versions: None
            },
            ..
        })
    ));
    assert!(!client.take_end(), "a refusal leaves the gateway serving");
    drop(peer.join().unwrap());
}

#[test]
fn a_valid_refusal_of_a_bind_is_delivered_with_its_versions() {
    let (reply, _client, peer) = bind_with(
        &[r#"{"request_id":"ID","refusal":"unsupported_version","versions":[2,3]}"#],
        Duration::from_secs(5),
    );
    assert!(matches!(
        reply,
        BindReply::Answer(BindAnswer {
            body: BindBody::Refused {
                refusal: Refusal::UnsupportedVersion,
                versions: Some(ref versions)
            },
            ..
        }) if versions == &[2, 3]
    ));
    drop(peer.join().unwrap());
    let (reply, _client, peer) = bind_with(
        &[r#"{"request_id":"ID","refusal":"already_bound"}"#],
        Duration::from_secs(5),
    );
    assert!(matches!(
        reply,
        BindReply::Answer(BindAnswer {
            body: BindBody::Refused {
                refusal: Refusal::AlreadyBound,
                versions: None
            },
            ..
        })
    ));
    drop(peer.join().unwrap());
}

/// A peer that answers the Bind it reads with `line`, under the request's id in place of `ID`, then counts the
/// request lines that follow until its input closes and reports the count, with its own output kept open.
fn answering_peer(
    line: String,
) -> (
    Client,
    std::sync::mpsc::Receiver<usize>,
    JoinHandle<PipeWriter>,
) {
    let (report, counted) = std::sync::mpsc::channel();
    let (client, peer) = connect(move |mut peer, _| {
        let id = peer.request_id();
        peer.send(&line.replace("ID", &id));
        let Peer { requests, answers } = peer;
        let _ = report.send(requests.split(b'\n').count());
        answers
    });
    (client, counted, peer)
}

/// A Bind that offers `versions`, answered by a binding of `version`, with the count the peer reports once its
/// input closes and the peer's thread.
fn bind_offering(
    versions: &[u32],
    version: u32,
) -> (
    BindReply,
    Client,
    std::sync::mpsc::Receiver<usize>,
    JoinHandle<PipeWriter>,
) {
    let mut request = bind_request();
    request.versions = versions.to_vec();
    let (mut client, counted, peer) = answering_peer(format!(
        r#"{{"request_id":"ID",{}}}"#,
        BOUND.replace(r#""version":1"#, &format!(r#""version":{version}"#))
    ));
    let reply = client.bind(request, Duration::from_secs(5));
    (reply, client, counted, peer)
}

#[test]
fn a_binding_of_a_version_the_bind_did_not_offer_is_not_taken_and_ends_the_gateway() {
    // Version 2 lies between the two offered ones, so a check against the lowest and the highest offered version
    // would take it. The second offer leaves version 1 out, so a client that takes version 1 whatever it offered
    // would take it there.
    for (offer, version) in [([1, 3], 2), ([2, 3], 1)] {
        let (reply, mut client, counted, peer) = bind_offering(&offer, version);
        assert_eq!(
            reply,
            BindReply::UnofferedVersion,
            "{offer:?} answered by {version}"
        );
        // The Bind's own end of the gateway closes the peer's input, ahead of any report of the end that could close
        // it instead, while the peer's output stays open.
        assert_eq!(
            counted.recv_timeout(Duration::from_secs(5)),
            Ok(0),
            "the peer's input ended with no request behind the Bind"
        );
        assert!(client.take_end());
        assert!(!client.take_end());
        assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
        drop(client);
        drop(peer.join().unwrap());
    }
}

#[test]
fn a_binding_of_an_unoffered_version_is_read_from_its_version_ahead_of_the_rest() {
    // Version 2's body is not version 1's, so a client that decodes the whole line under version 1 ahead of its
    // version drops it and waits out the Bind.
    let (mut client, counted, peer) =
        answering_peer(r#"{"request_id":"ID","version":2,"session":"s-9"}"#.to_owned());
    assert_eq!(
        client.bind(bind_request(), Duration::from_secs(5)),
        BindReply::UnofferedVersion
    );
    assert_eq!(
        counted.recv_timeout(Duration::from_secs(5)),
        Ok(0),
        "the peer's input ended with no request behind the Bind"
    );
    assert!(client.take_end());
    drop(client);
    drop(peer.join().unwrap());
}

#[test]
fn a_binding_of_any_offered_version_is_taken() {
    // The first offered version and the last, so a check against one entry of the offer fails one of the two.
    for version in [1, 3] {
        let (reply, mut client, _counted, peer) = bind_offering(&[1, 3], version);
        assert_eq!(handle(&reply), "h-1");
        assert!(!client.take_end());
        drop(client);
        drop(peer.join().unwrap());
    }
}

#[test]
fn a_line_of_an_unoffered_version_that_binds_no_request_of_the_bind_is_discarded() {
    // Each line ahead of the answer names version 2, which the Bind did not offer: one answers another request id,
    // one holds no request id, one holds `version` twice, one a `refusal` that is no string, one a `refusal` that is
    // `null` and one a `version` with a fraction. None binds the Bind, so each is discarded and the binding behind
    // them is the reply.
    const UNOFFERED: &[&str] = &[
        r#"{"request_id":"other","version":2,"handle":"h-2","capabilities":[],"scope":{"workspace":"ws-7","principal":"p-1"}}"#,
        r#"{"version":2,"handle":"h-2","capabilities":[],"scope":{"workspace":"ws-7","principal":"p-1"}}"#,
        r#"{"request_id":"ID","version":2,"version":2,"handle":"h-2","capabilities":[],"scope":{"workspace":"ws-7","principal":"p-1"}}"#,
        r#"{"request_id":"ID","refusal":7,"version":2,"handle":"h-2","capabilities":[],"scope":{"workspace":"ws-7","principal":"p-1"}}"#,
        r#"{"request_id":"ID","refusal":null,"version":2,"handle":"h-2","capabilities":[],"scope":{"workspace":"ws-7","principal":"p-1"}}"#,
        r#"{"request_id":"ID","version":2.0,"handle":"h-2","capabilities":[],"scope":{"workspace":"ws-7","principal":"p-1"}}"#,
        BOUND_ANSWER,
    ];
    let (reply, mut client, peer) = bind_with(UNOFFERED, Duration::from_secs(5));
    assert_eq!(handle(&reply), "h-1");
    assert!(!client.take_end(), "the gateway is not taken as ended");
    let peer = peer.join().unwrap();
    drop(client);
    assert_eq!(peer.remaining(), 0);
}

/// A peer that reads one request, holds its late answer until the test releases it, then counts the request lines
/// that follow until its input closes, with its own output still open.
fn holding_peer(
    cancel_at_once: bool,
) -> (
    Client,
    std::sync::mpsc::Sender<()>,
    JoinHandle<(usize, PipeWriter)>,
) {
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (client, peer) = connect(move |mut peer, canceller| {
        // A wait that ends while the Bind's line still waits in the writer's queue leaves the line unwritten, so
        // the end of the input ahead of the line is a lawful outcome.
        let Some(request) = peer.next() else {
            return (0, peer.answers);
        };
        let id = request.request_id().to_owned();
        if cancel_at_once {
            canceller.cancel();
        }
        released.recv().unwrap();
        peer.send_behind_the_end(&format!(r#"{{"request_id":"{id}",{BOUND}}}"#));
        let Peer { requests, answers } = peer;
        (requests.split(b'\n').count(), answers)
    });
    (client, release, peer)
}

#[test]
fn a_bind_with_no_answer_within_its_wait_ends_the_gateway_and_its_late_answer_is_dropped() {
    let (mut client, release, peer) = holding_peer(false);
    let started = Instant::now();
    assert_eq!(
        client.bind(bind_request(), Duration::from_millis(150)),
        BindReply::NoAnswer
    );
    assert!(started.elapsed() >= Duration::from_millis(150));
    assert!(client.take_end());
    // The late answer comes now; the client treats the gateway as ended, writes no later request and delivers
    // no later answer. A peer whose input ended ahead of the Bind's line has left, and takes no release.
    let _ = release.send(());
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert_eq!(
        client.bind(bind_request(), Duration::from_secs(5)),
        BindReply::Unavailable
    );
    assert!(!client.take_end());
    // The peer's count ends when its input closes, which the client's end does while the client lives.
    let (lines, _answers) = peer.join().unwrap();
    assert_eq!(lines, 0, "no request followed the Bind");
    drop(client);
}

#[test]
fn a_bind_answered_behind_its_wait_has_no_grace() {
    // The answer comes 50 ms behind the wait of 150 ms, where the grace of a Find or a Read would still take it.
    // The peer counts its 200 ms from when it read the line, which is behind the client's hand-off, so the answer
    // is behind the wait however the threads are scheduled. A wait that ends while the line still waits in the
    // writer's queue leaves it unwritten, and the peer then meets the end of its input ahead of it, lawfully.
    let (mut client, peer) = connect(|mut peer, _| {
        let Some(request) = peer.next() else {
            return peer;
        };
        let id = request.request_id().to_owned();
        thread::sleep(Duration::from_millis(200));
        peer.send_behind_the_end(&BOUND_ANSWER.replace("ID", &id));
        peer
    });
    assert_eq!(
        client.bind(bind_request(), Duration::from_millis(150)),
        BindReply::NoAnswer
    );
    assert!(client.take_end());
    drop(peer.join().unwrap());
}

#[test]
fn a_bind_pending_when_the_output_ends_answers_that_the_gateway_gave_no_answer() {
    let (mut client, peer) = connect(|mut peer, _| {
        peer.request_id();
        // The peer closes its output alone, and keeps reading its input.
        let Peer { requests, answers } = peer;
        drop(answers);
        requests
    });
    let started = Instant::now();
    assert_eq!(
        client.bind(bind_request(), Duration::from_secs(5)),
        BindReply::NoAnswer
    );
    assert!(
        started.elapsed() < Duration::from_secs(2),
        "the end, not the wait, ended the Bind"
    );
    assert!(client.take_end());
    assert!(!client.take_end());
    // A Bind after the end answers unavailable.
    assert_eq!(
        client.bind(bind_request(), Duration::from_secs(5)),
        BindReply::Unavailable
    );
    drop(peer.join().unwrap());
}

#[test]
fn a_cancelled_bind_answers_no_answer_and_ends_the_gateway() {
    // The peer holds its answer until the Bind has returned, so the bound shows that the cancel, not the wait of
    // five seconds, ended the Bind.
    let (mut client, release, peer) = holding_peer(true);
    let started = Instant::now();
    assert_eq!(
        client.bind(bind_request(), Duration::from_secs(5)),
        BindReply::NoAnswer
    );
    assert!(
        started.elapsed() < Duration::from_millis(1500),
        "the cancel ended the wait at once, not at its end"
    );
    assert!(client.take_end());
    release.send(()).unwrap();
    let (lines, _answers) = peer.join().unwrap();
    assert_eq!(lines, 0);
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
    // The reader thread queues the end in its own time.
    let waited = Instant::now();
    while !client.take_end() {
        assert!(
            waited.elapsed() < Duration::from_secs(5),
            "the end is reported"
        );
        thread::sleep(Duration::from_millis(5));
    }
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
fn a_last_line_with_no_newline_at_the_end_of_the_output_is_delivered() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        peer.answers
            .write_all(read_answer(&id, "missing").as_bytes())
            .unwrap();
        peer.remaining()
    });
    assert_eq!(
        outcome(client.read(read_request(5000))),
        ReadOutcome::Missing
    );
    // The reader reports the end of the output in its own time, once.
    let waited = Instant::now();
    while !client.take_end() {
        assert!(
            waited.elapsed() < Duration::from_secs(5),
            "the end is reported"
        );
        thread::sleep(Duration::from_millis(5));
    }
    assert!(!client.take_end());
    assert_eq!(peer.join().unwrap(), 0);
}

#[test]
fn a_truncated_last_line_is_not_delivered() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        let answer = read_answer(&id, "missing");
        peer.answers
            .write_all(&answer.as_bytes()[..answer.len() - 3])
            .unwrap();
        peer.remaining()
    });
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert!(client.take_end());
    assert!(!client.take_end());
    assert_eq!(peer.join().unwrap(), 0);
}

#[test]
fn a_line_the_gateway_does_not_read_bounds_each_call() {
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
    assert!(
        !client.take_end(),
        "a gateway behind on its input is not ended"
    );
    let peer = peer.join().unwrap();
    drop(client);
    let _ = peer.remaining();
}

#[test]
fn a_gateway_behind_on_a_cancelled_request_keeps_serving() {
    let (mut client, peer) = connect(|mut peer, canceller| {
        peer.request_id();
        canceller.cancel();
        // The gateway works the cancelled request inside its deadline and reads nothing meanwhile.
        thread::sleep(Duration::from_millis(2000));
        peer.request_id();
        let next = peer.request_id();
        // The answer comes inside the deadline and the grace counted from the write, and past them counted from
        // the call, which came about 1,400 ms before the write.
        thread::sleep(Duration::from_millis(1500));
        peer.send(&read_answer(&next, "denied"));
        peer
    });
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    let field = "x".repeat(4000);
    assert_eq!(
        client.find(find_with_candidates(50, 100, &field)),
        Reply::Unavailable
    );
    // Its line waits behind the large one past its time, so it is never written.
    assert_eq!(client.read(read_request(50)), Reply::Unavailable);
    assert!(!client.take_end());
    assert_eq!(
        outcome(client.read(read_request(2000))),
        ReadOutcome::Denied
    );
    let peer = peer.join().unwrap();
    assert!(!client.take_end());
    drop(client);
    assert_eq!(peer.remaining(), 0);
}

struct Panics;

impl std::io::Read for Panics {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> {
        panic!("a reader that fails by panic")
    }
}

impl BufRead for Panics {
    fn fill_buf(&mut self) -> std::io::Result<&[u8]> {
        panic!("a reader that fails by panic")
    }

    fn consume(&mut self, _: usize) {}
}

impl Write for Panics {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        panic!("a writer that fails by panic")
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn a_reader_that_panics_ends_the_gateway() {
    let (_requests, to_peer) = pipe().unwrap();
    let mut client = Client::new(Panics, to_peer).unwrap();
    let started = Instant::now();
    // The reader's end comes before the Bind starts, which answers unavailable, or while it is pending, which
    // answers that the gateway gave no answer; either way within the wait.
    assert!(matches!(
        client.bind(bind_request(), Duration::from_secs(5)),
        BindReply::Unavailable | BindReply::NoAnswer
    ));
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(client.take_end());
}

#[test]
fn a_writer_that_panics_ends_the_gateway() {
    let (from_peer, _answers) = pipe().unwrap();
    let mut client = Client::new(BufReader::new(from_peer), Panics).unwrap();
    let started = Instant::now();
    assert_eq!(client.read(read_request(5000)), Reply::Unavailable);
    assert!(started.elapsed() < Duration::from_secs(2));
    assert!(client.take_end());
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
    let read = client.read(ReadRequest {
        deadline_ms: 0,
        ..read_request(5000)
    });
    assert!(matches!(
        read,
        Reply::Answer(ReadAnswer {
            request_id: Some(_),
            body: ReadBody::Refused {
                refusal: Refusal::MalformedRequest
            },
        })
    ));
    let bind = client.bind(
        BindRequest {
            versions: Vec::new(),
            ..bind_request()
        },
        Duration::from_secs(5),
    );
    assert!(matches!(
        bind,
        BindReply::Answer(BindAnswer {
            request_id: Some(_),
            body: BindBody::Refused {
                refusal: Refusal::MalformedRequest,
                versions: None
            },
        })
    ));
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
    // The caller's own id is overwritten, so a caller cannot make two requests share one.
    let request = || ReadRequest {
        request_id: "fixed".to_owned(),
        ..read_request(5000)
    };
    for _ in 0..3 {
        assert_eq!(outcome(first.read(request())), ReadOutcome::Missing);
        assert_eq!(outcome(second.read(request())), ReadOutcome::Missing);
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

fn result(source: &str, key: &str, revision: u64) -> String {
    format!(r#"{{"source":"{source}","key":"{key}","revision":{revision}}}"#)
}

fn found_line(results: &[String], reports: &str) -> String {
    let results = results.join(",");
    format!(r#""results":[{results}],"sources":[{reports}]"#)
}

fn content_line(revision: u64, scope: &str) -> String {
    format!(
        r#""outcome":"content","revision":{revision},"content":{{"category":"c","summary":"s","rationale":"r"}},"provenance":{{"source_kind":"k","lineage":"l","scope":"{scope}"}}"#
    )
}

fn changed_line(key: &str, revision: u64) -> String {
    format!(r#""outcome":"changed","key":"{key}","revision":{revision}"#)
}

/// What a client delivers for a Find, a Read or a `write`, without its request id.
#[derive(Debug, PartialEq)]
enum Body {
    Find(FindBody),
    Read(ReadBody),
    Write(WriteBody),
}

impl Body {
    /// The body as a provider encodes it, for one that holds no word which is never encoded.
    fn json(&self) -> Value {
        match self {
            Self::Find(body) => serde_json::to_value(body),
            Self::Read(body) => serde_json::to_value(body),
            Self::Write(body) => serde_json::to_value(body),
        }
        .unwrap()
    }
}

/// The three forms of a `write`.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Form {
    Put,
    Correct,
    Retire,
}

const FORMS: [Form; 3] = [Form::Put, Form::Correct, Form::Retire];

/// A Find of the named sources at a limit of 3, a Read of `k-1` at revision 4, or a `write` as [`write_request`] has it.
#[derive(Clone, Copy)]
enum Asked<'a> {
    Find(&'a [&'a str]),
    Read,
    Write(Form),
}

const BOTH: Asked = Asked::Find(&["memory", "notes"]);

/// What a client delivers for the request `asked`, and its wait for it, where the peer answers it with `lines` in
/// their order under the request's id. A client that writes no request fails the peer, and so the test.
fn exchanged(asked: Asked, lines: &[&str], deadline_ms: u32) -> (Option<Body>, Duration) {
    let lines: Vec<String> = lines.iter().map(|&line| line.to_owned()).collect();
    let (mut client, peer) = connect(move |mut peer, _| {
        let id = peer.request_id();
        for line in lines {
            peer.send(&format!(r#"{{"request_id":"{id}",{line}}}"#));
        }
        peer
    });
    let started = Instant::now();
    let delivered = match asked {
        Asked::Find(sources) => {
            let request = FindRequest {
                sources: sources.iter().map(|&source| source.to_owned()).collect(),
                ..find_request(deadline_ms)
            };
            match client.find(request) {
                Reply::Answer(answer) => Some(Body::Find(answer.body)),
                Reply::Unavailable => None,
            }
        }
        Asked::Read => match client.read(read_request(deadline_ms)) {
            Reply::Answer(answer) => Some(Body::Read(answer.body)),
            Reply::Unavailable => None,
        },
        Asked::Write(form) => match client.write(write_request(form, deadline_ms)) {
            Reply::Answer(answer) => Some(Body::Write(answer.body)),
            Reply::Unavailable => None,
        },
    };
    let waited = started.elapsed();
    assert!(!client.take_end(), "the gateway serves on");
    // The peer has a bounded time to send its lines, behind which the client's end releases it.
    let until = Instant::now() + Duration::from_secs(10);
    while !peer.is_finished() && Instant::now() < until {
        thread::sleep(Duration::from_millis(1));
    }
    drop(client);
    drop(peer.join().unwrap());
    (delivered, waited)
}

fn object(line: &str) -> Value {
    serde_json::from_str(&format!("{{{line}}}")).unwrap()
}

/// Each line breaks one part of the client rule that holds an answer to its request, and decodes. Rejects a client
/// that delivers one, one that ends the request at it, one that weighs the first result alone, a record beside its
/// neighbour or beside the first alone, and one that takes the reports as a set, by their count and first name, or by
/// the spelling of a word on the line.
#[test]
fn an_answer_that_does_not_fit_its_request_is_discarded_and_the_pending_request_runs_on() {
    let memory = |key| result("memory", key, 1);
    let one = [memory("k-1")];
    let [current, notes, denied, other] = [
        r#"{"source":"memory","outcome":"complete","freshness":"current"}"#,
        r#"{"source":"notes","outcome":"complete","freshness":"current"}"#,
        r#"{"source":"notes","outcome":"denied"}"#,
        r#"{"source":"other","outcome":"denied"}"#,
    ];
    let decided = format!("{current},{denied}");
    let beside = |outcome: &str| {
        let report = format!(r#"{{"source":"memory","outcome":{outcome}}},{notes}"#);
        found_line(&one, &report)
    };
    let finds = [
        found_line(&["k-1", "k-2", "k-3", "k-4"].map(memory), &decided),
        found_line(&[memory("k-1"), result("other", "k-2", 1)], &decided),
        found_line(&[], ""),
        found_line(&one, current),
        found_line(&one, &format!("{notes},{current}")),
        found_line(&one, &format!("{current},{current}")),
        found_line(&one, &format!("{decided},{denied}")),
        found_line(&one, &format!("{current},{other}")),
        found_line(&one, &format!("{decided},{other}")),
        found_line(&[], &vec![denied; 33].join(",")),
        found_line(&["k-1", "k-2", "k-1"].map(memory), &decided),
        found_line(&["k-2", "k-1", "k-1"].map(memory), &decided),
        found_line(&[memory("k-1"), result("memory", "k-1", 2)], &decided),
        beside(r#""unavailable""#),
        beside(r#""unav\u0061ilable""#),
        beside(r#""denied""#),
        found_line(&[memory("k-1"), result("notes", "k-2", 1)], &decided),
    ];
    let reads = [
        content_line(3, "workspace"),
        content_line(5, "workspace"),
        changed_line("k-1", 4),
    ];
    let decodes = |line: &String| {
        let line = format!(r#"{{"request_id":"r-1",{line}}}"#);
        let find = decode_answer::<FindAnswer>(line.as_bytes()).is_some();
        find || decode_answer::<ReadAnswer>(line.as_bytes()).is_some()
    };
    let fitting = [found_line(&one, &decided), content_line(4, "workspace")];
    let finds = finds.iter().map(|line| (BOTH, line, &fitting[0]));
    let reads = reads.iter().map(|line| (Asked::Read, line, &fitting[1]));
    thread::scope(|scope| {
        for (asked, line, fitting) in finds.chain(reads) {
            assert!(decodes(line), "{line} is refused for its fit alone");
            scope.spawn(move || {
                let (delivered, _) = exchanged(asked, &[line, fitting], 5000);
                let delivered = delivered.map(|body| body.json());
                assert_eq!(delivered, Some(object(fitting)), "behind {line}");
                let (delivered, waited) = exchanged(asked, &[line], 1);
                assert_eq!(delivered, None, "{line} alone");
                assert!(waited >= Duration::from_millis(251), "{line}: {waited:?}");
            });
        }
    });
}

/// The other side of each part of that rule. Rejects a client that discards a result beside an outcome that reads as
/// `unavailable` by its fallback alone, a refusal, or an answer with another unknown word, one that takes a key for a
/// record whatever its source, and one that takes the key or the revision of `changed` alone for the asked pair.
#[test]
fn every_other_answer_of_a_find_or_a_read_fits_its_request() {
    let memory = |key| result("memory", key, 1);
    let both = |outcome: &str| {
        let notes = r#"{"source":"notes","outcome":"complete","freshness":"stale"}"#;
        format!(r#"{{"source":"memory","outcome":{outcome}}},{notes}"#)
    };
    let kept = both(r#""unavailable""#);
    let same_key = [memory("k-1"), result("notes", "k-1", 1)];
    let current = both(r#""complete","freshness":"current""#);
    let refusal = r#""refusal":"malformed_request""#.to_owned();
    for (asked, line, reads_as) in [
        (
            BOTH,
            found_line(&["k-1", "k-2", "k-3"].map(memory), &current),
            None,
        ),
        (BOTH, found_line(&[], &kept), None),
        (BOTH, found_line(&[result("notes", "k-1", 1)], &kept), None),
        (
            BOTH,
            found_line(&same_key, &both(r#""sampled""#)),
            Some(found_line(&same_key, &kept)),
        ),
        (
            BOTH,
            found_line(&same_key, &both("7")),
            Some(found_line(&same_key, &kept)),
        ),
        (BOTH, refusal.clone(), None),
        (Asked::Read, refusal, None),
        (Asked::Read, content_line(4, "workspace"), None),
        (Asked::Read, changed_line("k-1", 5), None),
        (Asked::Read, changed_line("k-2", 4), None),
        (Asked::Read, r#""outcome":"missing""#.to_owned(), None),
    ] {
        let (delivered, _) = exchanged(asked, &[&line], 5000);
        let delivered = delivered.map(|body| body.json());
        assert_eq!(
            delivered,
            Some(object(reads_as.as_ref().unwrap_or(&line))),
            "{line}"
        );
    }

    // Words that are never encoded: the typed values are written out here.
    let refused = r#""refusal":"later_word""#;
    let refusal = Refusal::Unrecognized;
    let (find, _) = exchanged(BOTH, &[refused], 5000);
    assert_eq!(find, Some(Body::Find(FindBody::Refused { refusal })));
    let (read, _) = exchanged(Asked::Read, &[refused], 5000);
    assert_eq!(read, Some(Body::Read(ReadBody::Refused { refusal })));
    let partial = r#"{"source":"memory","outcome":"partial","gap":"later","freshness":"current"}"#;
    let line = found_line(&[memory("k-1")], partial);
    let (gap, _) = exchanged(Asked::Find(&["memory"]), &[&line], 5000);
    let Some(Body::Find(FindBody::Found { results, sources })) = gap else {
        panic!("{gap:?} is a found answer");
    };
    let (gap, freshness) = (Gap::Unrecognized, Freshness::Current);
    assert_eq!(sources[0].coverage, Coverage::Partial { gap, freshness });
    assert_eq!(results[0].key, "k-1");
    let (scope, _) = exchanged(Asked::Read, &[&content_line(4, "later")], 5000);
    let Some(Body::Read(ReadBody::Answered(ReadOutcome::Content { provenance, .. }))) = scope
    else {
        panic!("{scope:?} is content");
    };
    assert_eq!(provenance.scope, Scope::Unrecognized);
}

/// The three answers differ in the word of the last report alone. Rejects a client that loses the word of a report
/// behind the first few.
#[test]
fn a_result_of_the_sixteenth_source_fits_by_the_word_of_its_own_report() {
    let names: Vec<String> = (1..=16).map(|at| format!("source_{at}")).collect();
    let names: Vec<&str> = names.iter().map(|name| &**name).collect();
    let last = [result("source_16", "k-1", 1)];
    for (outcome, fits) in [("denied", false), ("unavailable", false), ("sampled", true)] {
        let report = |&name: &&str| {
            let outcome = if name == "source_16" {
                outcome
            } else {
                "complete"
            };
            format!(r#"{{"source":"{name}","outcome":"{outcome}","freshness":"current"}}"#)
        };
        let reports: Vec<String> = names.iter().map(report).collect();
        let line = found_line(&last, &reports.join(","));
        let deadline = if fits { 5000 } else { 1 };
        let (delivered, _) = exchanged(Asked::Find(&names), &[&line], deadline);
        assert_eq!(delivered.is_some(), fits, "{outcome}");
    }
}

/// An answer that does not fit comes inside the wait of 300 ms, and one that does behind it. Rejects a client that
/// counts its wait anew from the answer it discards, which ends 200 ms later. A slow scheduler delays the lines alone.
#[test]
fn an_unfit_answer_does_not_stretch_the_wait() {
    let (mut client, peer) = connect(|mut peer, _| {
        let id = peer.request_id();
        thread::sleep(Duration::from_millis(200));
        peer.send(&format!(
            r#"{{"request_id":"{id}",{}}}"#,
            changed_line("k-1", 4)
        ));
        thread::sleep(Duration::from_millis(200));
        peer.send(&read_answer(&id, "missing"));
        peer
    });
    assert_eq!(client.read(read_request(50)), Reply::Unavailable);
    drop(peer.join().unwrap());
}
