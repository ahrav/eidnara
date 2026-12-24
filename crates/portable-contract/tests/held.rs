//! What the client holds of its Reads' answers, against a scripted peer that answers the client's lines in their
//! order. Each expected answer is written out by hand, and each test names the wrong clients it fails.

use std::io::{BufRead, BufReader, Write, pipe};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use portable_contract::{
    BindReply, BindRequest, Client, FindAnswer, FindBody, FindRequest, FindResult, HeldContent,
    Label, MemoryContent, ReadAnswer, ReadBody, ReadOutcome, ReadRequest, Reply, Request,
    decode_request,
};
use serde_json::{Value, json};

/// A client whose peer answers its requests with `answers`, in their order and each under its request's id, and
/// serves until the client is dropped. The peer returns the requests the client wrote, those behind the last answer
/// among them.
fn connect(answers: Vec<Value>) -> (Client, JoinHandle<Vec<Request>>) {
    connect_until(answers, false)
}

/// [`connect`], with a peer that, where `ends` is true, closes its output behind its last answer.
fn connect_until(answers: Vec<Value>, ends: bool) -> (Client, JoinHandle<Vec<Request>>) {
    let (requests, to_peer) = pipe().unwrap();
    let (from_peer, mut answered) = pipe().unwrap();
    let client = Client::new(BufReader::new(from_peer), to_peer).unwrap();
    let peer = thread::spawn(move || {
        let mut lines = BufReader::new(requests).split(b'\n');
        let mut seen = Vec::new();
        for mut answer in answers {
            let line = lines.next().expect("a request").unwrap();
            let request = decode_request(&line).expect("a valid request");
            answer["request_id"] = json!(request.request_id());
            seen.push(request);
            answered
                .write_all(format!("{answer}\n").as_bytes())
                .unwrap();
        }
        if ends {
            drop(answered);
        }
        seen.extend(lines.map(|line| decode_request(&line.unwrap()).expect("a valid request")));
        seen
    });
    (client, peer)
}

fn read(client: &mut Client, key: &str, revision: u64) -> ReadOutcome {
    let request = ReadRequest {
        request_id: String::new(),
        handle: "h-1".to_owned(),
        source: "memory".to_owned(),
        key: key.to_owned(),
        revision,
        deadline_ms: 5000,
    };
    match client.read(request) {
        Reply::Answer(ReadAnswer {
            body: ReadBody::Answered(outcome),
            ..
        }) => outcome,
        other => panic!("{other:?} is an answered Read"),
    }
}

fn find_request(limit: u32) -> FindRequest {
    FindRequest {
        request_id: String::new(),
        handle: "h-1".to_owned(),
        query: "port".to_owned(),
        sources: vec!["memory".to_owned()],
        limit,
        deadline_ms: 5000,
        candidates: None,
    }
}

/// A Find that is answered `found`.
fn find(client: &mut Client) {
    let reply = client.find(find_request(10));
    assert!(
        matches!(
            reply,
            Reply::Answer(FindAnswer {
                body: FindBody::Found { .. },
                ..
            })
        ),
        "{reply:?}"
    );
}

fn result(source: &str, key: &str, revision: u64, label: Option<Label>) -> FindResult {
    FindResult {
        source: source.to_owned(),
        key: key.to_owned(),
        revision,
        label,
    }
}

/// The pair `k-1` at revision 4 of the source `memory`, with no label.
fn first() -> FindResult {
    result("memory", "k-1", 4, None)
}

/// A `content` answer with the summary `summary` and no label. Its text with the source `memory` and a key of three
/// bytes takes 6 + 3 + 4 (`FACT`) + the summary's + 2 (`so`) + 5 (`agent`) + 4 (`tool`) bytes, 24 beside the summary's.
fn content(revision: u64, summary: &str) -> Value {
    json!({
        "outcome": "content",
        "revision": revision,
        "content": {"category": "FACT", "summary": summary, "rationale": "so"},
        "provenance": {"source_kind": "agent", "lineage": "tool", "scope": "workspace"},
    })
}

/// What the client gives for a record that [`content`] answered.
fn held(summary: &str, label: Option<Label>) -> Option<HeldContent> {
    Some(HeldContent {
        content: MemoryContent {
            category: "FACT".to_owned(),
            summary: summary.to_owned(),
            rationale: "so".to_owned(),
        },
        source_kind: "agent".to_owned(),
        lineage: "tool".to_owned(),
        label,
    })
}

/// A found answer of `results`, whose source `memory` reports `complete` and `current`.
fn found(results: &[FindResult]) -> Value {
    let current = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    json!({"results": results, "sources": [current]})
}

/// Fails a client whose `read` answers a pair from what it holds, or from what it read since the latest Find, sent or
/// not; one whose `held` sends a line; one that gives the label its Read answered in place of the result's; one that
/// drops what it holds at a `changed` answer, or takes it along to the pair the answer names; and one whose `Debug`
/// form holds memory text.
#[test]
fn held_content_stands_beside_a_later_find_under_the_results_label_and_every_read_is_sent() {
    let mut labeled = content(4, "port 4321");
    labeled["provenance"]["label"] = json!("inferred");
    let (mut client, peer) = connect(vec![
        labeled,
        found(&[first()]),
        content(4, "port 4321"),
        json!({"outcome": "changed", "key": "k-1", "revision": 5}),
        found(&[result("memory", "k-1", 5, None)]),
    ]);
    assert!(matches!(
        read(&mut client, "k-1", 4),
        ReadOutcome::Content { .. }
    ));
    find(&mut client);
    for label in [None, Some(Label::Outdated)] {
        assert_eq!(
            client.held(&result("memory", "k-1", 4, label)),
            held("port 4321", label)
        );
    }
    assert!(!format!("{client:?}").contains("port 4321"));
    assert!(matches!(
        read(&mut client, "k-1", 4),
        ReadOutcome::Content { .. }
    ));
    assert_eq!(
        read(&mut client, "k-1", 4),
        ReadOutcome::Changed {
            key: "k-1".to_owned(),
            revision: 5
        }
    );
    assert_eq!(client.held(&first()), held("port 4321", None));
    find(&mut client);
    assert_eq!(client.held(&result("memory", "k-1", 5, None)), None);
    drop(client);
    let sent = peer.join().unwrap();
    assert!(
        matches!(
            sent[..],
            [
                Request::Read(_),
                Request::Find(_),
                Request::Read(_),
                Request::Read(_),
                Request::Find(_)
            ]
        ),
        "{sent:?}"
    );
}

/// Fails a client that keeps what it holds across a Bind, accepted or refused.
#[test]
fn a_bind_starts_a_new_holder() {
    let bound = json!({
        "version": 1,
        "handle": "h-2",
        "capabilities": [],
        "scope": {"workspace": "ws-8", "principal": "p-1"},
    });
    for answer in [bound, json!({"refusal": "already_bound"})] {
        let (mut client, peer) = connect(vec![
            content(4, "port 4321"),
            found(&[first()]),
            answer,
            found(&[first()]),
        ]);
        let _ = read(&mut client, "k-1", 4);
        find(&mut client);
        assert_eq!(client.held(&first()), held("port 4321", None));
        let request = BindRequest {
            request_id: String::new(),
            versions: vec![1],
            workspace: "ws-8".to_owned(),
            principal: "p-1".to_owned(),
            host_session: "s-3".to_owned(),
            sources: vec!["memory".to_owned()],
            operations: vec!["find".to_owned(), "read".to_owned()],
            directory: None,
            existing_project: false,
        };
        let reply = client.bind(request, Duration::from_secs(5));
        assert!(matches!(reply, BindReply::Answer(_)), "{reply:?}");
        find(&mut client);
        assert_eq!(client.held(&first()), None);
        drop(client);
        peer.join().unwrap();
    }
}

/// Fails a client that lets content stand beside a pair the latest Find does not name, one that finds what it holds
/// by the key alone or without the source, and one that drops a record once a Find leaves its pair out.
#[test]
fn a_pair_the_latest_find_does_not_name_has_no_content_and_stays_held_for_a_later_find() {
    let corrected = result("memory", "k-1", 5, None);
    let elsewhere = result("notes", "k-1", 4, None);
    let mut others = found(&[corrected.clone(), elsewhere.clone()]);
    others["sources"]
        .as_array_mut()
        .unwrap()
        .push(json!({"source": "notes", "outcome": "complete", "freshness": "current"}));
    let (mut client, peer) = connect(vec![
        content(4, "port 4321"),
        others,
        found(&[first()]),
        found(&[]),
        found(&[first()]),
    ]);
    let _ = read(&mut client, "k-1", 4);
    assert_eq!(client.held(&first()), None, "no Find has named the pair");
    find(&mut client);
    for result in [first(), corrected, elsewhere] {
        assert_eq!(client.held(&result), None, "{result:?}");
    }
    find(&mut client);
    assert_eq!(client.held(&first()), held("port 4321", None));
    find(&mut client);
    assert_eq!(client.held(&first()), None, "a Find with no result");
    find(&mut client);
    assert_eq!(client.held(&first()), held("port 4321", None));
    drop(client);
    peer.join().unwrap();
}

/// Fails a client that lets content stand beside a result of a source that is reported `stale`, or with a freshness
/// this crate does not know, one that takes another source's freshness for the result's own, and one that gives
/// nothing beside a `partial` source's result that is `current`.
#[test]
fn held_content_stands_beside_a_result_of_a_source_reported_current_alone() {
    let memory = |outcome: &str, freshness: &str| {
        let gap = (outcome == "partial").then_some("scan_bound");
        json!([{"source": "memory", "outcome": outcome, "gap": gap, "freshness": freshness}])
    };
    for (sources, stands) in [
        (memory("complete", "current"), true),
        (memory("partial", "current"), true),
        (memory("complete", "stale"), false),
        (memory("partial", "stale"), false),
        (memory("complete", "recent"), false),
        (
            json!([{"source": "memory", "outcome": "unavailable"}]),
            false,
        ),
        (
            json!([
                {"source": "memory", "outcome": "complete", "freshness": "stale"},
                {"source": "notes", "outcome": "complete", "freshness": "current"},
            ]),
            false,
        ),
        (
            json!([
                {"source": "memory", "outcome": "complete", "freshness": "current"},
                {"source": "notes", "outcome": "complete", "freshness": "stale"},
            ]),
            true,
        ),
        (
            json!([{"source": "notes", "outcome": "complete", "freshness": "current"}]),
            false,
        ),
    ] {
        let (mut client, peer) = connect(vec![
            content(4, "port 4321"),
            json!({"results": [first()], "sources": sources}),
        ]);
        let _ = read(&mut client, "k-1", 4);
        let reply = client.find(find_request(10));
        assert!(matches!(reply, Reply::Answer(_)), "{reply:?}");
        let expected = held("port 4321", None).filter(|_| stands);
        assert_eq!(client.held(&first()), expected, "{sources}");
        drop(client);
        peer.join().unwrap();
    }
}

/// Fails a client that lets the content of a Read stand beside a result of a Find made ahead of that Read.
#[test]
fn content_read_behind_the_latest_find_stands_beside_the_next_find_alone() {
    let (mut client, peer) = connect(vec![
        found(&[first()]),
        content(4, "port 4321"),
        found(&[first()]),
    ]);
    find(&mut client);
    let _ = read(&mut client, "k-1", 4);
    assert_eq!(client.held(&first()), None);
    find(&mut client);
    assert_eq!(client.held(&first()), held("port 4321", None));
    drop(client);
    peer.join().unwrap();
}

/// Fails a client whose names outlive a Find that gave no found answer: one the gateway refused, one the client
/// refused itself and one that was cancelled.
#[test]
fn a_find_with_no_found_answer_leaves_no_earlier_finds_names() {
    let (mut client, peer) = connect(vec![
        content(4, "port 4321"),
        found(&[first()]),
        json!({"refusal": "malformed_request"}),
        found(&[first()]),
        found(&[first()]),
        found(&[first()]),
    ]);
    let _ = read(&mut client, "k-1", 4);
    for (what, limit, cancelled) in [
        ("refused by the gateway", 10, false),
        ("refused by the client", 33, false),
        ("cancelled", 10, true),
    ] {
        find(&mut client);
        assert_eq!(client.held(&first()), held("port 4321", None), "{what}");
        if cancelled {
            client.canceller().cancel();
        }
        let reply = client.find(find_request(limit));
        assert!(
            !matches!(
                reply,
                Reply::Answer(FindAnswer {
                    body: FindBody::Found { .. },
                    ..
                })
            ),
            "{what}: {reply:?}"
        );
        assert_eq!(client.held(&first()), None, "{what}");
    }
    find(&mut client);
    assert_eq!(client.held(&first()), held("port 4321", None));
    drop(client);
    peer.join().unwrap();
}

/// Fails a client that holds content answered at another revision than its Read asked for, under either revision.
#[test]
fn content_answered_at_another_revision_is_not_held() {
    let corrected = result("memory", "k-1", 5, None);
    let (mut client, peer) = connect(vec![
        content(5, "port 5555"),
        found(&[first(), corrected.clone()]),
    ]);
    let _ = read(&mut client, "k-1", 4);
    find(&mut client);
    for result in [first(), corrected] {
        assert_eq!(client.held(&result), None, "{result:?}");
    }
    drop(client);
    peer.join().unwrap();
}

/// Fails a client that gives held content behind its gateway's end: as soon as its reader has met the end, with no
/// request between.
#[test]
fn no_content_stands_behind_the_gateways_end() {
    let (mut client, _peer) = connect_until(vec![content(4, "port 4321"), found(&[first()])], true);
    let _ = read(&mut client, "k-1", 4);
    find(&mut client);
    let until = Instant::now() + Duration::from_secs(10);
    while client.held(&first()).is_some() {
        assert!(Instant::now() < until, "content stands behind the end");
        thread::sleep(Duration::from_millis(1));
    }
}

/// Fails a client with no bound on what it holds, or another one than 8 MiB, one that counts a pair it reads again
/// twice, and one that makes room for a record by dropping what it holds.
#[test]
fn a_record_past_the_bound_is_not_held() {
    // 8 MiB less the 24 + 1 bytes of the small record and the 24 bytes of the large one beside its summary.
    let room = 8 * 1024 * 1024 - 25 - 24;
    for (summary_bytes, large_is_held) in [(room, true), (room + 1, false)] {
        let large = "s".repeat(summary_bytes);
        let reads = [("k-1", "a"), ("k-1", "a"), ("k-2", &*large), ("k-3", "bb")];
        let named = ["k-1", "k-2", "k-3"].map(|key| result("memory", key, 1, None));
        let mut answers = reads.map(|(_, summary)| content(1, summary)).to_vec();
        answers.push(found(&named));
        let (mut client, peer) = connect(answers);
        for (key, summary) in reads {
            let ReadOutcome::Content { content, .. } = read(&mut client, key, 1) else {
                panic!("{key} is read, held or not");
            };
            assert!(
                content.summary == summary,
                "{key} is read whole, held or not"
            );
        }
        find(&mut client);
        let [small, second, last] = named.map(|result| client.held(&result));
        assert_eq!(small, held("a", None), "what is held stays");
        // The large record fills the bound to its last byte, so the last one finds no room; one byte more, and the
        // large one is not held and the last one is.
        let expected = held(&large, None).filter(|_| large_is_held);
        assert!(second == expected, "a summary of {summary_bytes} bytes");
        assert_eq!(last, held("bb", None).filter(|_| !large_is_held));
        drop(client);
        peer.join().unwrap();
    }
}
