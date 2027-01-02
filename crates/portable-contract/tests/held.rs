//! What the client holds of its Reads' answers, and what a `reach` and an `end` do to that and to the gateway, against
//! a scripted peer that answers the client's lines in their order. Each expected answer is written out by hand, and each test names the wrong clients it fails.

use std::collections::HashSet;
use std::io::{BufRead, BufReader, Write, pipe};
use std::sync::mpsc::{Receiver, channel};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use portable_contract::{
    Attribution, BindReply, BindRequest, Candidate, Client, CorrectForm, EndAnswer, EndBody,
    EndOutcome, EndRequest, FindAnswer, FindBody, FindRequest, FindResult, HeldContent, Label,
    MemoryContent, ReachBody, ReachOutcome, ReachRequest, ReachSource, ReadAnswer, ReadBody,
    ReadOutcome, ReadRequest, ReferForm, Refusal, Reply, Request, RetireForm, Scope, WriteForm,
    WriteRequest, decode_request,
};
use serde_json::{Value, json};

/// A client whose peer answers its requests with `answers`, in their order and each under its request's id, and
/// serves until the client is dropped. The peer returns the requests the client wrote, those behind the last answer
/// among them.
fn connect(answers: Vec<Value>) -> (Client, JoinHandle<Vec<Request>>) {
    connect_until(answers, None)
}

/// [`connect`], with a peer that closes its output once `end` tells it to, behind its last answer.
fn connect_until(
    answers: Vec<Value>,
    end: Option<Receiver<()>>,
) -> (Client, JoinHandle<Vec<Request>>) {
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
        if let Some(end) = end {
            end.recv().unwrap();
            drop(answered);
        }
        seen.extend(lines.map(|line| decode_request(&line.unwrap()).expect("a valid request")));
        seen
    });
    (client, peer)
}

fn read(client: &mut Client, key: &str, revision: u64) -> ReadOutcome {
    read_from(client, "memory", key, revision)
}

fn read_from(client: &mut Client, source: &str, key: &str, revision: u64) -> ReadOutcome {
    match client.read(read_request(source, key, revision)) {
        Reply::Answer(ReadAnswer {
            body: ReadBody::Answered(outcome),
            ..
        }) => outcome,
        other => panic!("{other:?} is an answered Read"),
    }
}

fn read_request(source: &str, key: &str, revision: u64) -> ReadRequest {
    ReadRequest {
        request_id: String::new(),
        handle: "h-1".to_owned(),
        source: source.to_owned(),
        key: key.to_owned(),
        revision,
        deadline_ms: 5000,
    }
}

fn find_request(limit: u32) -> FindRequest {
    find_request_in(&["memory"], limit)
}

fn find_request_in(sources: &[&str], limit: u32) -> FindRequest {
    FindRequest {
        request_id: String::new(),
        handle: "h-1".to_owned(),
        query: "port".to_owned(),
        sources: sources.iter().map(|&source| source.to_owned()).collect(),
        limit,
        deadline_ms: 5000,
        candidates: None,
    }
}

/// A Find of `memory` that is answered `found`.
fn find(client: &mut Client) {
    find_in(client, &["memory"]);
}

/// A Find of `sources` that is answered `found`.
fn find_in(client: &mut Client, sources: &[&str]) {
    let reply = client.find(find_request_in(sources, 32));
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

/// A Bind that is answered, bound or refused.
fn bind(client: &mut Client) {
    bind_to(client, "ws-8");
}

fn bind_to(client: &mut Client, workspace: &str) {
    let request = BindRequest {
        request_id: String::new(),
        versions: vec![1],
        workspace: workspace.to_owned(),
        principal: "p-1".to_owned(),
        host_session: "s-3".to_owned(),
        sources: vec!["memory".to_owned()],
        operations: vec!["find".to_owned(), "read".to_owned()],
        directory: None,
        existing_project: false,
    };
    let reply = client.bind(request, Duration::from_secs(5));
    assert!(matches!(reply, BindReply::Answer(_)), "{reply:?}");
}

/// The answer to a Bind that is bound.
fn bound() -> Value {
    json!({
        "version": 1,
        "handle": "h-2",
        "capabilities": [],
        "scope": {"workspace": "ws-8", "principal": "p-1"},
    })
}

fn result(source: &str, key: &str, revision: u64, label: Option<Label>) -> FindResult {
    FindResult {
        source: source.to_owned(),
        key: key.to_owned(),
        revision,
        label,
        lapsed: false,
        provenance: None,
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
        lapsed: false,
    })
}

/// A found answer of `results`, whose source `memory` reports `complete` and `current`.
fn found(results: &[FindResult]) -> Value {
    found_in(&["memory"], results)
}

/// A found answer of `results`, whose `sources` each report `complete` and `current`.
fn found_in(sources: &[&str], results: &[FindResult]) -> Value {
    let current = |source| json!({"source": source, "outcome": "complete", "freshness": "current"});
    let reports: Vec<Value> = sources.iter().map(current).collect();
    json!({"results": results, "sources": reports})
}

/// The label of a `content` answer.
fn label_of(outcome: &ReadOutcome) -> Option<Label> {
    match outcome {
        ReadOutcome::Content { provenance, .. } => provenance.label,
        other => panic!("{other:?} is content"),
    }
}

/// Fails a client that gives the label its Read answered in place of the result's, one that gives content to a result
/// kept from an earlier Find under a label that no longer stands, the latest Find's being none or another one, and
/// one whose `Debug` form holds memory text.
#[test]
fn held_content_stands_beside_the_latest_finds_result_under_its_label_alone() {
    let mut inferred = content(4, "port 4321");
    inferred["provenance"]["label"] = json!("inferred");
    let outdated = result("memory", "k-1", 4, Some(Label::Outdated));
    let (mut client, peer) = connect(vec![
        inferred,
        found(&[first()]),
        found(std::slice::from_ref(&outdated)),
        found(&[FindResult {
            provenance: Some(Attribution {
                scope: Scope::Principal,
                ..Attribution::WORKSPACE
            }),
            ..outdated.clone()
        }]),
    ]);
    let answer = read(&mut client, "k-1", 4);
    assert_eq!(label_of(&answer), Some(Label::Inferred));
    find(&mut client);
    assert_eq!(client.held(&first()), held("port 4321", None));
    assert_eq!(client.held(&outdated), None);
    find(&mut client);
    assert_eq!(client.held(&first()), None);
    let disputed = result("memory", "k-1", 4, Some(Label::Disputed));
    assert_eq!(client.held(&disputed), None);
    assert_eq!(
        client.held(&outdated),
        held("port 4321", Some(Label::Outdated))
    );
    let mut stated = outdated.clone();
    stated.provenance = Some(Attribution::WORKSPACE);
    assert_eq!(client.held(&stated), client.held(&outdated));
    let differing = [
        (Scope::Principal, None, None),
        (Scope::Workspace, Some("alice"), None),
        (Scope::Workspace, None, Some("alice")),
    ];
    for (scope, author, applies_to) in differing {
        stated.provenance = Some(Attribution {
            scope,
            author: author.map(str::to_owned),
            applies_to: applies_to.map(str::to_owned),
        });
        assert_eq!(client.held(&stated), None, "{stated:?}");
    }
    find(&mut client);
    for result in [&outdated, &stated] {
        assert_eq!(client.held(result), None, "the latest Find contradicts");
    }
    assert!(!format!("{client:?}").contains("port 4321"));
    drop(client);
    peer.join().unwrap();
}

/// Held content stands beside the latest Find's result with that result's `lapsed`, as it does with its label, and beside no
/// result that says otherwise. Fails a client that leaves it out, under which ended work stands as a claim alone, and one
/// that gives the Read's word, which the Find behind it may have left behind.
#[test]
fn held_content_says_lapsed_as_the_latest_finds_result_does() {
    let open = result("memory", "k-1", 4, Some(Label::Inferred));
    let over = FindResult {
        lapsed: true,
        ..open.clone()
    };
    let [first, second] = [&open, &over].map(|named| found(std::slice::from_ref(named)));
    let (mut client, peer) = connect(vec![content(4, "port 4321"), first, second]);
    let of = |lapsed| {
        let held = held("port 4321", Some(Label::Inferred));
        held.map(|held| HeldContent { lapsed, ..held })
    };
    read(&mut client, "k-1", 4);
    for (named, other) in [(&open, &over), (&over, &open)] {
        find(&mut client);
        assert_eq!(client.held(named), of(named.lapsed));
        assert_eq!(client.held(other), None);
    }
    drop(client);
    peer.join().unwrap();
}

/// Fails a client whose `read` answers a pair from what it holds, or from what it read since the latest Find, sent or
/// not; one whose `held` sends a line; one that drops what it holds at a `changed` answer, or takes it along to the
/// pair that `changed` names; and one that still gives a pair's content behind a Read of it that answered `missing`,
/// at which the contract has a caller drop the key.
#[test]
fn every_read_of_a_held_pair_is_sent_and_a_changed_withdraws_nothing_where_a_missing_does() {
    let corrected = result("memory", "k-1", 5, None);
    let mut disputed = content(4, "port 4321");
    disputed["provenance"]["label"] = json!("disputed");
    let (mut client, peer) = connect(vec![
        content(4, "port 4321"),
        found(&[first()]),
        disputed,
        json!({"outcome": "changed", "key": "k-1", "revision": 5}),
        found(std::slice::from_ref(&corrected)),
        found(&[first()]),
        json!({"outcome": "missing"}),
    ]);
    let _ = read(&mut client, "k-1", 4);
    find(&mut client);
    let answer = read(&mut client, "k-1", 4);
    assert_eq!(label_of(&answer), Some(Label::Disputed));
    let changed = ReadOutcome::Changed {
        key: "k-1".to_owned(),
        revision: 5,
    };
    assert_eq!(read(&mut client, "k-1", 4), changed);
    assert_eq!(client.held(&first()), held("port 4321", None));
    find(&mut client);
    assert_eq!(client.held(&corrected), None);
    find(&mut client);
    assert_eq!(client.held(&first()), held("port 4321", None));
    assert_eq!(read(&mut client, "k-1", 4), ReadOutcome::Missing);
    assert_eq!(client.held(&first()), None);
    drop(client);
    let sent = peer.join().unwrap();
    use Request::{Find, Read};
    assert!(
        matches!(
            &sent[..],
            [
                Read(_),
                Find(_),
                Read(_),
                Read(_),
                Find(_),
                Find(_),
                Read(_)
            ]
        ),
        "{sent:?}"
    );
}

/// Fails a client that fills in a Read of a held pair that brought no record from what it holds: one the gateway
/// answers `unavailable` or `denied`, one it refuses, and one the caller cancels, which is never sent. It fails as
/// well a client that drops what it holds where such a Read says nothing of the record, and one that still gives the
/// content behind the `denied`.
#[test]
fn a_read_of_a_held_pair_that_brings_no_record_is_not_filled_in_from_what_the_client_holds() {
    let (mut client, peer) = connect(vec![
        content(4, "port 4321"),
        found(&[first()]),
        json!({"outcome": "unavailable"}),
        json!({"refusal": "malformed_request"}),
        json!({"outcome": "denied"}),
    ]);
    let _ = read(&mut client, "k-1", 4);
    find(&mut client);
    assert_eq!(client.held(&first()), held("port 4321", None));
    assert_eq!(read(&mut client, "k-1", 4), ReadOutcome::Unavailable);
    let refused = client.read(read_request("memory", "k-1", 4));
    let refusal = ReadBody::Refused {
        refusal: Refusal::MalformedRequest,
    };
    assert!(
        matches!(&refused, Reply::Answer(ReadAnswer { body, .. }) if *body == refusal),
        "{refused:?}"
    );
    client.canceller().cancel();
    let cancelled = client.read(read_request("memory", "k-1", 4));
    assert_eq!(cancelled, Reply::Unavailable);
    assert_eq!(client.held(&first()), held("port 4321", None));
    assert_eq!(read(&mut client, "k-1", 4), ReadOutcome::Denied);
    assert_eq!(client.held(&first()), None);
    drop(client);
    let sent = peer.join().unwrap();
    assert!(
        matches!(&sent[..], [Request::Read(_), Request::Find(_), reads @ ..]
            if reads.len() == 3 && reads.iter().all(|request| matches!(request, Request::Read(_)))),
        "{sent:?}"
    );
}

/// Fails a client that goes on giving what it holds, of that pair or of another, once a Read has answered a pair with
/// another content, source kind, lineage, scope, author or applicability, which no provider that keeps the contract
/// does, whether a Find had named
/// the pair by then or not; one that holds what this provider answers behind that, or holds nothing behind the next
/// Bind; and one that takes another label for one of these.
#[test]
fn content_that_a_later_read_contradicts_stands_no_longer() {
    let changed = |place: [&str; 2], value: &str| {
        let mut answer = content(4, "port 4321");
        answer[place[0]][place[1]] = json!(value);
        answer
    };
    let cases = [
        (changed(["content", "category"], "RULE"), false),
        (changed(["content", "summary"], "port 5555"), false),
        (changed(["content", "rationale"], "since"), false),
        (changed(["provenance", "source_kind"], "user"), false),
        (changed(["provenance", "lineage"], "import"), false),
        (changed(["provenance", "scope"], "principal"), false),
        (changed(["provenance", "author"], "alice"), false),
        (changed(["provenance", "applies_to"], "alice"), false),
        (changed(["provenance", "label"], "disputed"), true),
    ];
    for ((answer, stands), named) in cases.iter().flat_map(|case| [(case, true), (case, false)]) {
        let other = result("memory", "k-2", 1, None);
        let mut answers = vec![content(1, "squash merge"), content(4, "port 4321")];
        answers.extend(named.then(|| found(&[first(), other.clone()])));
        answers.extend([
            answer.clone(),
            content(1, "squash merge"),
            found(&[first(), other.clone()]),
            json!({"refusal": "already_bound"}),
            content(1, "squash merge"),
            found(std::slice::from_ref(&other)),
        ]);
        let (mut client, peer) = connect(answers);
        let _ = read(&mut client, "k-2", 1);
        let _ = read(&mut client, "k-1", 4);
        let both = |client: &Client| [client.held(&first()), client.held(&other)];
        let given = [held("port 4321", None), held("squash merge", None)];
        let expected = given.clone().map(|held| held.filter(|_| *stands));
        if named {
            find(&mut client);
            assert_eq!(both(&client), given);
        }
        let _ = read(&mut client, "k-1", 4);
        if named {
            assert_eq!(both(&client), expected, "{answer}");
        }
        let _ = read(&mut client, "k-2", 1);
        find(&mut client);
        assert_eq!(both(&client), expected, "{answer}, named {named}");
        bind(&mut client);
        let _ = read(&mut client, "k-2", 1);
        find(&mut client);
        assert_eq!(client.held(&other), held("squash merge", None));
        drop(client);
        peer.join().unwrap();
    }
}

/// Fails a client that keeps what it holds across a Bind, accepted, refused or refused by the client itself, which
/// writes no line of it, also across a second Bind of the workspace and principal of the first.
#[test]
fn a_bind_starts_a_new_holder() {
    for (workspace, answer) in [
        ("ws-8", Some(bound())),
        ("ws-8", Some(json!({"refusal": "already_bound"}))),
        ("", None),
    ] {
        let mut round = vec![content(4, "port 4321"), found(&[first()])];
        round.extend(answer);
        round.push(found(&[first()]));
        let (mut client, peer) = connect([round.clone(), round].concat());
        for _ in 0..2 {
            let _ = read(&mut client, "k-1", 4);
            find(&mut client);
            assert_eq!(client.held(&first()), held("port 4321", None));
            bind_to(&mut client, workspace);
            find(&mut client);
            assert_eq!(client.held(&first()), None);
        }
        drop(client);
        peer.join().unwrap();
    }
}

/// Fails a client that lets content stand beside a pair the latest Find does not name, also one that differs from a
/// held pair in its key, its revision or its source alone, whichever of the two the Find names, and one that drops a
/// record once a Find leaves its pair out.
#[test]
fn a_pair_the_latest_find_does_not_name_has_no_content_and_stays_held_for_a_later_find() {
    let near = [
        result("memory", "k-2", 4, None),
        result("memory", "k-1", 5, None),
        result("notes", "k-1", 4, None),
    ];
    let both = ["memory", "notes"];
    let (mut client, peer) = connect(vec![
        content(4, "port 4321"),
        found_in(&both, &near),
        found_in(&both, &[first()]),
        found_in(&both, &[]),
        found_in(&both, &[first()]),
    ]);
    let _ = read(&mut client, "k-1", 4);
    assert_eq!(client.held(&first()), None, "no Find has named the pair");
    for stands in [false, true, false, true] {
        find_in(&mut client, &both);
        let expected = held("port 4321", None).filter(|_| stands);
        assert_eq!(client.held(&first()), expected);
        for other in &near {
            assert_eq!(client.held(other), None, "{other:?}");
        }
    }
    drop(client);
    peer.join().unwrap();
}

/// Fails a client that finds what it holds by the key alone, without the revision or without the source.
#[test]
fn a_key_at_another_revision_and_in_another_source_has_its_own_content() {
    let records = [
        ("memory", 4, "port 4321"),
        ("memory", 5, "port 5555"),
        ("notes", 4, "a note"),
    ];
    let named = records.map(|(source, revision, _)| result(source, "k-1", revision, None));
    // One Find names a key of a source once, so each revision has a Find of its own.
    let both = ["memory", "notes"];
    let [at_four, at_five, note] = named.clone();
    let mut answers = records
        .map(|(_, revision, summary)| content(revision, summary))
        .to_vec();
    answers.push(found_in(&both, &[at_four, note.clone()]));
    answers.push(found_in(&both, &[note, at_five]));
    let (mut client, peer) = connect(answers);
    for (source, revision, _) in records {
        let _ = read_from(&mut client, source, "k-1", revision);
    }
    for left_out in [1, 0] {
        find_in(&mut client, &both);
        for (at, (result, (_, _, summary))) in named.iter().zip(records).enumerate() {
            let expected = held(summary, None).filter(|_| at != left_out);
            assert_eq!(client.held(result), expected, "{result:?}");
        }
    }
    drop(client);
    peer.join().unwrap();
}

/// Fails a client that lets content stand beside a result of a source that is reported `stale`, with a freshness this
/// crate does not know or under an outcome it does not know, one that takes another source's freshness for the
/// result's own, and one that gives nothing beside a `partial` source's result that is `current`. Ahead of each Find
/// that leaves the result with nothing stands one that names it, so a client whose earlier names outlive such a Find
/// fails too; and behind it another, so a client that drops what it holds at such a report fails as well.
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
            json!([{"source": "memory", "outcome": "sampled", "freshness": "current"}]),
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
            json!([
                {"source": "notes", "outcome": "complete", "freshness": "current"},
                {"source": "memory", "outcome": "complete", "freshness": "stale"},
            ]),
            false,
        ),
        (
            json!([
                {"source": "notes", "outcome": "complete", "freshness": "stale"},
                {"source": "memory", "outcome": "complete", "freshness": "current"},
            ]),
            true,
        ),
    ] {
        let mut answers = vec![content(4, "port 4321")];
        if !stands {
            answers.push(found(&[first()]));
        }
        answers.push(json!({"results": [first()], "sources": sources}));
        answers.push(found(&[first()]));
        let (mut client, peer) = connect(answers);
        let _ = read(&mut client, "k-1", 4);
        if !stands {
            find(&mut client);
            assert_eq!(client.held(&first()), held("port 4321", None));
        }
        let asked = sources.as_array().unwrap().iter();
        let asked: Vec<&str> = asked
            .map(|report| report["source"].as_str().unwrap())
            .collect();
        find_in(&mut client, &asked);
        let expected = held("port 4321", None).filter(|_| stands);
        assert_eq!(client.held(&first()), expected, "{sources}");
        find(&mut client);
        assert_eq!(client.held(&first()), held("port 4321", None), "{sources}");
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

/// Fails a client that holds content answered at another revision than its Read asked for, which it discards, under
/// either revision.
#[test]
fn content_answered_at_another_revision_is_not_held() {
    let corrected = result("memory", "k-1", 5, None);
    let (mut client, peer) = connect(vec![
        content(5, "port 5555"),
        found(&[first()]),
        found(std::slice::from_ref(&corrected)),
    ]);
    let reply = client.read(ReadRequest {
        deadline_ms: 1,
        ..read_request("memory", "k-1", 4)
    });
    assert_eq!(reply, Reply::Unavailable);
    for result in [first(), corrected] {
        find(&mut client);
        assert_eq!(client.held(&result), None, "{result:?}");
    }
    drop(client);
    peer.join().unwrap();
}

/// Fails a client that gives held content behind its gateway's end: as soon as its reader has met the end, with no
/// request between; and one that keeps the text once it has met the end itself, which its `Debug` form's count of
/// held bytes shows: the record's 24 and its summary's 9, then none.
#[test]
fn no_content_stands_behind_the_gateways_end() {
    let (end, ended) = channel();
    let answers = vec![content(4, "port 4321"), found(&[first()])];
    let (mut client, _peer) = connect_until(answers, Some(ended));
    let _ = read(&mut client, "k-1", 4);
    find(&mut client);
    assert_eq!(client.held(&first()), held("port 4321", None));
    assert!(
        format!("{client:?}").contains("Held { bytes: 33, .. }"),
        "{client:?}"
    );
    end.send(()).unwrap();
    let until = Instant::now() + Duration::from_secs(10);
    while client.held(&first()).is_some() {
        assert!(Instant::now() < until, "content stands behind the end");
        thread::sleep(Duration::from_millis(1));
    }
    assert!(client.take_end());
    assert!(
        format!("{client:?}").contains("Held { bytes: 0, .. }"),
        "{client:?}"
    );
}

/// Fails a client that gives content beside a Find's first results alone, or holds fewer records than one Find
/// names: a Find of the largest limit names 32.
#[test]
fn every_result_of_a_find_of_the_largest_limit_has_its_content() {
    let keys: Vec<String> = (1..=32).map(|number| format!("k-{number}")).collect();
    let named: Vec<FindResult> = (keys.iter())
        .map(|key| result("memory", key, 1, None))
        .collect();
    let mut answers: Vec<Value> = keys.iter().map(|key| content(1, key)).collect();
    answers.push(found(&named));
    let (mut client, peer) = connect(answers);
    for key in &keys {
        let _ = read(&mut client, key, 1);
    }
    let reply = client.find(find_request(32));
    assert!(matches!(reply, Reply::Answer(_)), "{reply:?}");
    for (result, key) in named.iter().zip(&keys) {
        assert_eq!(client.held(result), held(key, None), "{key}");
    }
    drop(client);
    peer.join().unwrap();
}

/// Fails a client with no bound on what it holds, or another one than 8 MiB, one that counts the latest record alone,
/// one that counts a pair it reads again twice, one that counts characters in place of bytes, one that counts no author
/// or no applicability,
/// and one that makes room for a record by dropping what it holds.
#[test]
fn a_record_past_the_bound_is_not_held() {
    // A small record of 24 + 1 bytes and two names of 5, and fifteen of the longest summary, 24 + 512 KiB each, in letters
    // of two bytes, leave this much for the summary of the next.
    let longest = 512 * 1024;
    let room = 8 * 1024 * 1024 - 35 - 15 * (24 + longest) - 24;
    let wide = "é".repeat(longest / 2);
    let wide_keys: Vec<String> = (b'A'..=b'O')
        .map(|letter| format!("k-{}", char::from(letter)))
        .collect();
    for (summary_bytes, fills) in [(room, true), (room + 1, false)] {
        let filling = "t".repeat(summary_bytes);
        let mut reads = vec![("k-1", "a"), ("k-1", "a")];
        reads.extend(wide_keys.iter().map(|key| (&**key, &*wide)));
        reads.extend([("k-3", &*filling), ("k-4", "bb")]);
        let named: Vec<FindResult> = (reads[1..].iter())
            .map(|(key, _)| result("memory", key, 1, None))
            .collect();
        let mut answers: Vec<Value> = (reads.iter())
            .map(|(_, summary)| content(1, summary))
            .collect();
        for small in &mut answers[..2] {
            small["provenance"]["author"] = json!("alice");
            small["provenance"]["applies_to"] = json!("alice");
        }
        answers.push(found(&named));
        let (mut client, peer) = connect(answers);
        for &(key, summary) in &reads {
            let ReadOutcome::Content { content, .. } = read(&mut client, key, 1) else {
                panic!("{key} is read, held or not");
            };
            assert!(
                content.summary == summary,
                "{key} is read whole, held or not"
            );
        }
        find(&mut client);
        let given: Vec<_> = named.iter().map(|result| client.held(result)).collect();
        let [one, wides @ .., last, small] = &given[..] else {
            panic!("{} results", given.len());
        };
        assert_eq!(*one, held("a", None), "what is held stays");
        let held_wide = held(&wide, None);
        assert!(
            wides.iter().all(|given| *given == held_wide),
            "what is held stays"
        );
        // The filling record takes the bound to its last byte, so the small one behind it finds no room; one byte
        // more, and the filling one is not held and the small one is.
        let expected = held(&filling, None).filter(|_| fills);
        assert!(*last == expected, "a summary of {summary_bytes} bytes");
        assert_eq!(*small, held("bb", None).filter(|_| !fills));
        drop(client);
        peer.join().unwrap();
    }
}

/// The request id that the host writes into each `reach` and `end` here, which the client replaces by one of its own.
const HOST_S_ID: &str = "host-1";

/// Fails where a line carried the host's request id, or two carried one id.
fn assert_own_ids(sent: &[Request]) {
    let ids: HashSet<_> = sent.iter().map(Request::request_id).collect();
    assert!(
        !ids.contains(HOST_S_ID) && ids.len() == sent.len(),
        "{sent:?}"
    );
}

/// What `work` returns, which has to end by itself: a peer ends with the client's input to it, so one that this waits
/// for ahead of any other call of the client shows that the client has closed it. The bound fails a client that hangs.
fn finished<T>(work: JoinHandle<T>) -> T {
    let until = Instant::now() + Duration::from_secs(30);
    while !work.is_finished() {
        assert!(Instant::now() < until, "it does not end");
        thread::sleep(Duration::from_millis(1));
    }
    work.join().unwrap()
}

fn end_request(source: Option<&str>) -> EndRequest {
    EndRequest {
        request_id: HOST_S_ID.to_owned(),
        handle: "h-1".to_owned(),
        source: source.map(str::to_owned),
    }
}

/// A `reach` that maps the alias `team` to the workspace `ws-9`.
fn reach_request() -> ReachRequest {
    ReachRequest {
        request_id: HOST_S_ID.to_owned(),
        handle: "h-1".to_owned(),
        sources: vec![ReachSource {
            source: "team".to_owned(),
            workspace: "ws-9".to_owned(),
            directory: None,
            existing_project: false,
        }],
    }
}

/// The wait of a call that the peer answers with `answer`: a short one alone where no answer comes.
fn wait_for(answer: Option<&Value>) -> Duration {
    Duration::from_millis(if answer.is_some() { 5000 } else { 300 })
}

/// The body of the answer to an `end`.
fn end_body(reply: Reply<EndAnswer>) -> EndBody {
    match reply {
        Reply::Answer(answer) => answer.body,
        Reply::Unavailable => panic!("the `end` has an answer"),
    }
}

const ENDED: EndBody = EndBody::Answered {
    outcome: EndOutcome::Ended,
};

/// The gateway's refusal of an `end`, or the client's own.
const REFUSED: EndBody = EndBody::Refused {
    refusal: Refusal::MalformedRequest,
};

/// Fails a client that gives the content of a source behind the `end` it sent for it, all of it or the part that the
/// latest Find did not name; one that drops the content of the binding's other sources with it, or at a later `reach`,
/// or holds nothing more of them; one that goes on counting the dropped text against its bound; one that stores what a
/// provider still answers of the ended source, also behind a `reached`, or gives it once a later Find names its pair;
/// one that goes on refusing the source's content behind the next Bind; one that ends its gateway behind an `ended`;
/// and one that writes another line than the `end` it was asked for, or the host's request id.
#[test]
fn an_end_of_a_source_withdraws_that_source_s_content_for_the_binding_s_life() {
    let sources = ["memory", "team", "crew"];
    let own = result("memory", "k-1", 4, None);
    let granted = result("team", "k-2", 7, None);
    let unnamed = result("team", "k-3", 2, None);
    let other = result("crew", "k-2", 7, None);
    let later = result("crew", "k-4", 3, None);
    let pairs =
        |results: &[&FindResult]| results.iter().map(|&pair| pair.clone()).collect::<Vec<_>>();
    let every = pairs(&[&own, &granted, &unnamed, &other]);
    let (mut client, peer) = connect(vec![
        content(4, "port 4321"),
        content(7, "the team's port 8765"),
        content(2, "the team's port 8766"),
        content(7, "the crew's port 9000"),
        found_in(&sources, &every),
        found_in(&sources, &pairs(&[&own, &granted, &other])),
        json!({"outcome": "ended"}),
        // A provider that maps or serves an ended source breaks the contract, and the client holds none of it.
        json!({"outcome": "reached"}),
        content(7, "the team's port 8765"),
        content(3, "the crew's port 9001"),
        found_in(
            &sources,
            &pairs(&[&own, &granted, &unnamed, &other, &later]),
        ),
        bound(),
        content(7, "the team's port 8765"),
        found_in(&sources, &every),
    ]);
    for pair in &every {
        let _ = read_from(&mut client, &pair.source, &pair.key, pair.revision);
    }
    find_in(&mut client, &sources);
    assert!(every.iter().all(|pair| client.held(pair).is_some()));
    find_in(&mut client, &sources);
    let reply = client.end(end_request(Some("team")), Duration::from_secs(5));
    assert_eq!(end_body(reply), ENDED);
    let gives_the_others_alone = |client: &Client| {
        assert_eq!([client.held(&granted), client.held(&unnamed)], [None, None]);
        assert_eq!(client.held(&own), held("port 4321", None));
        assert_eq!(client.held(&other), held("the crew's port 9000", None));
    };
    // The own record's 24 bytes and its summary's 9, and the crew's 22 and 20: its source has two bytes less.
    let counts_the_others_alone = |client: &Client| {
        let counted = format!("{client:?}");
        assert!(counted.contains("Held { bytes: 75, .. }"), "{counted}");
    };
    gives_the_others_alone(&client);
    counts_the_others_alone(&client);
    let mapped = client.reach(reach_request(), Duration::from_secs(5));
    assert!(matches!(mapped, Reply::Answer(_)), "{mapped:?}");
    let served = read_from(&mut client, "team", "k-2", 7);
    assert!(matches!(served, ReadOutcome::Content { .. }), "{served:?}");
    counts_the_others_alone(&client);
    let _ = read_from(&mut client, "crew", "k-4", 3);
    find_in(&mut client, &sources);
    gives_the_others_alone(&client);
    assert_eq!(client.held(&later), held("the crew's port 9001", None));
    assert!(!client.take_end(), "an `ended` leaves the gateway serving");
    bind(&mut client);
    let _ = read_from(&mut client, "team", "k-2", 7);
    find_in(&mut client, &sources);
    assert_eq!(client.held(&granted), held("the team's port 8765", None));
    drop(client);
    let sent = peer.join().unwrap();
    assert_own_ids(&sent);
    assert!(matches!(&sent[7], Request::Reach(_)), "{sent:?}");
    let Request::End(end) = &sent[6] else {
        panic!("{sent:?}");
    };
    assert_eq!((&*end.handle, end.source.as_deref()), ("h-1", Some("team")));
}

/// Fails a client that gives the content of any source behind an `end` of the binding, and one that holds what a
/// provider answers behind it. Sent again, the `end` of the binding answers `denied`, and a client that takes that for
/// an `ended` and leaves its gateway serving fails.
#[test]
fn an_end_of_the_binding_withdraws_every_source_s_content() {
    let both = ["memory", "team"];
    let own = result("memory", "k-1", 4, None);
    let granted = result("team", "k-2", 7, None);
    let named = [own.clone(), granted.clone()];
    let (mut client, peer) = connect(vec![
        content(4, "port 4321"),
        content(7, "the team's port 8765"),
        found_in(&both, &named),
        json!({"outcome": "ended"}),
        content(4, "port 4321"),
        found_in(&both, &named),
        json!({"outcome": "denied"}),
    ]);
    let _ = read_from(&mut client, "memory", "k-1", 4);
    let _ = read_from(&mut client, "team", "k-2", 7);
    find_in(&mut client, &both);
    assert_eq!(client.held(&own), held("port 4321", None));
    assert_eq!(client.held(&granted), held("the team's port 8765", None));
    let reply = client.end(end_request(None), Duration::from_secs(5));
    assert_eq!(end_body(reply), ENDED);
    assert_eq!((client.held(&own), client.held(&granted)), (None, None));
    let _ = read_from(&mut client, "memory", "k-1", 4);
    find_in(&mut client, &both);
    assert_eq!((client.held(&own), client.held(&granted)), (None, None));
    let reply = client.end(end_request(None), Duration::from_secs(5));
    let outcome = EndOutcome::Denied;
    assert_eq!(end_body(reply), EndBody::Answered { outcome });
    let sent = finished(peer);
    assert!(client.take_end(), "the gateway is ended");
    for at in [3, 6] {
        let whole = matches!(&sent[at], Request::End(end) if end.source.is_none());
        assert!(whole, "{sent:?}");
    }
}

/// Fails a client that keeps out the source of its latest `end` alone, or the keys it held of a source at its `end`
/// alone, or lifts a source's bar where its `end` is sent again, at a later Find or at a Read of it that answers
/// `denied`, and then holds again what a provider still answers of it; one that takes a source for the ended one where
/// the name of either begins with the other's, when it drops or when a later Read answers; one that drops at an `end`
/// what the latest Find did not name of another source; and one that gives another source's content under another
/// label than before the `end`.
#[test]
fn each_ended_source_stays_withdrawn_and_a_source_named_alike_stays_held() {
    let sources = ["memory", "team", "team2", "memory2"];
    let every = [
        result("memory", "k-1", 4, Some(Label::Inferred)),
        result("team", "k-2", 7, None),
        result("team2", "k-2", 7, None),
        result("memory2", "k-2", 7, None),
        result("team2", "k-3", 2, None),
        result("memory", "k-5", 1, None),
        result("team", "k-4", 1, None),
    ];
    let [
        own,
        ended_first,
        longer,
        ended_second,
        read_later,
        own_later,
        unheld,
    ] = &every;
    let ended = || json!({"outcome": "ended"});
    let (mut client, peer) = connect(vec![
        content(4, "port 4321"),
        content(7, "the team's port 8765"),
        content(7, "the second team's port 8770"),
        content(7, "the second memory's port 9000"),
        found_in(&sources, &every[..4]),
        ended(),
        content(2, "the second team's port 8771"),
        ended(),
        ended(),
        content(1, "port 4322"),
        found_in(&sources, &every),
        json!({"outcome": "denied"}),
        // A provider that serves an ended source breaks the contract, and the client holds none of it.
        content(7, "the team's port 8765"),
        content(1, "the team's port 8767"),
        content(7, "the second memory's port 9000"),
        found_in(&sources, &every),
    ]);
    for pair in &every[..4] {
        let _ = read_from(&mut client, &pair.source, &pair.key, pair.revision);
    }
    find_in(&mut client, &sources);
    let end = |client: &mut Client, source| {
        let reply = client.end(end_request(Some(source)), Duration::from_secs(5));
        assert_eq!(end_body(reply), ENDED, "{source}");
    };
    let own_s = held("port 4321", Some(Label::Inferred));
    let longer_s = held("the second team's port 8770", None);
    end(&mut client, "team");
    assert_eq!(client.held(ended_first), None);
    assert_eq!(client.held(longer), longer_s);
    assert_eq!(client.held(own), own_s);
    let second_s = held("the second memory's port 9000", None);
    assert_eq!(client.held(ended_second), second_s);
    // Read behind the latest Find, so that Find has not named it when the next `end` comes.
    let _ = read_from(&mut client, "team2", "k-3", 2);
    end(&mut client, "memory2");
    // The second `end` of `team`, behind which `memory2` is no longer the latest name ended.
    end(&mut client, "team");
    let _ = read_from(&mut client, "memory", "k-5", 1);
    find_in(&mut client, &sources);
    let denied = read_from(&mut client, "team", "k-2", 7);
    assert_eq!(denied, ReadOutcome::Denied);
    let _ = read_from(&mut client, "team", "k-2", 7);
    let _ = read_from(&mut client, "team", "k-4", 1);
    let _ = read_from(&mut client, "memory2", "k-2", 7);
    find_in(&mut client, &sources);
    assert_eq!(
        [client.held(ended_first), client.held(unheld)],
        [None, None]
    );
    assert_eq!(client.held(ended_second), None);
    assert_eq!(client.held(longer), longer_s);
    let later_s = held("the second team's port 8771", None);
    assert_eq!(client.held(read_later), later_s);
    assert_eq!(client.held(own), own_s);
    assert_eq!(client.held(own_later), held("port 4322", None));
    drop(client);
    let sent = peer.join().unwrap();
    let ends = sent.iter().filter_map(|request| match request {
        Request::End(end) => end.source.as_deref(),
        _ => None,
    });
    assert_eq!(ends.collect::<Vec<_>>(), ["team", "memory2", "team"]);
}

/// Fails a client that leaves its gateway serving behind an `end` that was not answered `ended`, where the host cannot
/// tell that the source is ended: at a `denied`, at a refusal, at an outcome word the crate does not know, and with no
/// answer inside the wait. It fails as well one that gives the source's content behind any of them, and one that ends
/// the gateway at the one refusal word an `end` answers and serves on behind any other, which the crate decodes as
/// unrecognized.
#[test]
fn an_end_that_is_not_answered_ended_ends_the_gateway() {
    let answered = |outcome| EndBody::Answered { outcome };
    let unknown = EndBody::Refused {
        refusal: Refusal::Unrecognized,
    };
    for (answer, expected) in [
        (
            Some(json!({"outcome": "denied"})),
            Some(answered(EndOutcome::Denied)),
        ),
        (Some(json!({"refusal": "malformed_request"})), Some(REFUSED)),
        (Some(json!({"refusal": "daemon_busy"})), Some(unknown)),
        (
            Some(json!({"outcome": "later"})),
            Some(answered(EndOutcome::Unrecognized)),
        ),
        (None, None),
    ] {
        let granted = result("team", "k-2", 7, None);
        let mut answers = vec![
            content(7, "the team's port 8765"),
            found_in(&["team"], std::slice::from_ref(&granted)),
        ];
        let wait = wait_for(answer.as_ref());
        answers.extend(answer);
        let (mut client, peer) = connect(answers);
        let _ = read_from(&mut client, "team", "k-2", 7);
        find_in(&mut client, &["team"]);
        assert_eq!(client.held(&granted), held("the team's port 8765", None));
        let reply = client.end(end_request(Some("team")), wait);
        match &expected {
            Some(body) => assert_eq!(end_body(reply), *body),
            None => assert_eq!(reply, Reply::Unavailable),
        }
        assert_eq!(client.held(&granted), None, "{expected:?}");
        let sent = finished(peer);
        assert!(client.take_end(), "{expected:?}: the gateway is ended");
        let later = client.find(find_request_in(&["team"], 32));
        assert_eq!(later, Reply::Unavailable, "{expected:?}");
        // Where the wait ends with no answer, the writer may not have come to write the line.
        let unwritten = expected.is_none() && sent.len() == 2;
        let written = matches!(&sent[..], [_, _, Request::End(_)]);
        assert!(written || unwritten, "{sent:?}");
    }
}

/// Fails unless the client counts `bytes` bytes of held text against its bound.
fn assert_counts(client: &Client, bytes: usize) {
    let counted = format!("{client:?}");
    let expected = format!("Held {{ bytes: {bytes}, .. }}");
    assert!(counted.contains(&expected), "{bytes}: {counted}");
}

/// Fails a client that gives a key's content behind a Read of the key that answered `missing`, at any revision that it
/// holds, the one asked for among them or not, also once a later Find names that pair; one that drops with it the
/// content of another key, or of the same key in another source, also where one name begins with the other; one that
/// goes on counting the dropped text; and one that keeps the key out, or keeps the dropped text to compare with, once
/// a later Read answers its content, as for a record that was hidden and is shown again.
#[test]
fn a_missing_withdraws_what_is_held_of_the_key_in_its_source_at_every_revision() {
    let sources = ["memory", "mem", "memory2"];
    let at_four = result("memory", "k-1", 4, None);
    let at_eight = result("memory", "k-1", 8, None);
    let others = [
        (result("memory", "k-10", 4, None), "another key"),
        (result("memory", "k", 4, None), "a short key"),
        (result("mem", "k-1", 4, None), "a note"),
        (result("memory2", "k-1", 4, None), "a further note"),
    ];
    let named = |own: &FindResult| {
        let others = others.iter().map(|(result, _)| result.clone());
        found_in(
            &sources,
            &[own.clone()].into_iter().chain(others).collect::<Vec<_>>(),
        )
    };
    // Asked for a revision that the client does not hold, and for one of the two that it does.
    for asked in [6, 4] {
        let mut answers = vec![content(4, "port 4321"), content(8, "port 5555")];
        answers.extend(others.iter().map(|(_, summary)| content(4, summary)));
        answers.extend([
            named(&at_four),
            named(&at_eight),
            json!({"outcome": "missing"}),
            named(&at_four),
            named(&at_eight),
            content(8, "port 5556"),
            named(&at_eight),
        ]);
        let (mut client, peer) = connect(answers);
        for pair in [&at_four, &at_eight]
            .into_iter()
            .chain(others.iter().map(|(result, _)| result))
        {
            let _ = read_from(&mut client, &pair.source, &pair.key, pair.revision);
        }
        for (own, summary) in [(&at_four, "port 4321"), (&at_eight, "port 5555")] {
            find_in(&mut client, &sources);
            assert_eq!(client.held(own), held(summary, None));
        }
        let others_stand = |client: &Client| {
            for (result, summary) in &others {
                assert_eq!(client.held(result), held(summary, None), "{result:?}");
            }
        };
        let answer = read_from(&mut client, "memory", "k-1", asked);
        assert_eq!(answer, ReadOutcome::Missing);
        assert_eq!(client.held(&at_eight), None);
        others_stand(&client);
        // `k-10` counts 25 bytes beside its summary's 11, `k` 22 and 11, and the notes 21 and 6 and 25 and 14.
        assert_counts(&client, 135);
        for own in [&at_four, &at_eight] {
            find_in(&mut client, &sources);
            assert_eq!(client.held(own), None);
            others_stand(&client);
        }
        let _ = read_from(&mut client, "memory", "k-1", 8);
        find_in(&mut client, &sources);
        assert_eq!(client.held(&at_eight), held("port 5556", None));
        others_stand(&client);
        drop(client);
        peer.join().unwrap();
    }
}

/// Fails a client that still gives a record's content behind the `written` of its `retire` or a `missing` to a `write` of
/// its key, at any revision that it holds; one that drops another key's with it, or that key's of another source; and one
/// that drops it behind the `written` of its `correct` or `refer`, an `unavailable`, the client's own among them, or a
/// `denied`, which can be of the `write` alone. No conforming provider answers a Read of `host_references`, and the client
/// keeps its rule behind one that does.
#[test]
fn a_write_that_says_a_record_is_gone_withdraws_what_is_held_of_its_key() {
    let retire = WriteForm::Retire(RetireForm {
        key: "k-1".to_owned(),
        revision: 4,
        order: None,
    });
    let correct = WriteForm::Correct(CorrectForm {
        key: "k-1".to_owned(),
        revision: 4,
        content: held("port 5556", None).expect("a content").content,
    });
    let refer = WriteForm::Refer(ReferForm {
        key: "k-1".to_owned(),
        revision: 4,
        order: 1,
        fields: vec![],
    });
    let pair = |word: &str, revision| json!({"outcome": word, "key": "k-1", "revision": revision});
    let word = |word: &str| json!({"outcome": word});
    let references = "host_references";
    for (source, form, answer, is_gone) in [
        ("memory", &retire, pair("written", 4), true),
        ("memory", &retire, word("missing"), true),
        ("memory", &correct, word("missing"), true),
        (references, &refer, word("missing"), true),
        (references, &refer, pair("written", 4), false),
        ("memory", &correct, pair("written", 5), false),
        ("memory", &correct, pair("changed", 8), false),
        ("memory", &retire, word("denied"), false),
        ("memory", &retire, word("unavailable"), false),
        // Of another revision than the `retire`'s: the client discards it and answers `unavailable` itself.
        ("memory", &retire, pair("written", 9), false),
        (
            "memory",
            &retire,
            json!({"refusal": "write_id_reused"}),
            false,
        ),
    ] {
        let [at_four, at_eight] = [4, 8].map(|revision| result(source, "k-1", revision, None));
        let other = result(source, "k-10", 4, None);
        let elsewhere = result("team", "k-1", 4, None);
        let sources = [source, "team"];
        let (mut client, peer) = connect(vec![
            content(4, "port 4321"),
            content(8, "port 5555"),
            content(4, "another key"),
            content(4, "another source"),
            found_in(
                &sources,
                &[at_four.clone(), other.clone(), elsewhere.clone()],
            ),
            answer.clone(),
            found_in(&sources, std::slice::from_ref(&at_eight)),
        ]);
        for pair in [&at_four, &at_eight, &other, &elsewhere] {
            let _ = read_from(&mut client, &pair.source, &pair.key, pair.revision);
        }
        find_in(&mut client, &sources);
        assert_eq!(client.held(&at_four), held("port 4321", None));
        let is_unfit = answer["revision"] == 9;
        let reply = client.write(WriteRequest {
            request_id: String::new(),
            handle: "h-1".to_owned(),
            source: source.to_owned(),
            write_id: "a-lamp".to_owned(),
            deadline_ms: if is_unfit { 1 } else { 5000 },
            form: form.clone(),
        });
        assert_eq!(reply == Reply::Unavailable, is_unfit, "{answer}: {reply:?}");
        let stands = |summary| held(summary, None).filter(|_| !is_gone);
        assert_eq!(client.held(&at_four), stands("port 4321"), "{answer}");
        for (stays, summary) in [(&other, "another key"), (&elsewhere, "another source")] {
            assert_eq!(client.held(stays), held(summary, None), "{answer}");
        }
        find_in(&mut client, &sources);
        assert_eq!(client.held(&at_eight), stands("port 5555"), "{answer}");
        drop(client);
        peer.join().unwrap();
    }
}

/// Fails a client that gives the content of a source behind a `denied` for that source, in a Read's answer or in a
/// Find's report, whether the key read is held or not, also once a later Find names the pair; one that drops another
/// source's content with it, also where one name begins with the other or where the Find did not ask for the other;
/// one that goes on counting the dropped text; one that keeps the source out, or keeps the dropped text to compare
/// with, once a later Read answers its content; and one that drops one source alone where a Find reports two `denied`,
/// as it does for a handle that names no binding.
#[test]
fn a_denied_withdraws_what_is_held_of_the_source() {
    let sources = ["memory", "team", "team2", "tea"];
    let own = result("memory", "k-1", 4, None);
    let granted = result("team", "k-2", 7, None);
    let other_key = result("team", "k-1", 4, None);
    let alike = [
        (result("team2", "k-2", 7, None), "the second team's port"),
        (result("tea", "k-2", 7, None), "the tea's port"),
    ];
    let every: Vec<_> = [&own, &granted, &other_key]
        .into_iter()
        .chain(alike.iter().map(|(result, _)| result))
        .cloned()
        .collect();
    let all_but_one: Vec<_> = (every.iter().filter(|&pair| *pair != other_key))
        .cloned()
        .collect();
    // A Read of a key that the client does not hold, one of a key that it does, and a Find's report.
    for asked in [Some(("k-3", 1)), Some(("k-2", 7)), None] {
        let denied = if asked.is_none() {
            json!({"results": [own.clone()], "sources": [
                {"source": "memory", "outcome": "complete", "freshness": "current"},
                {"source": "team", "outcome": "denied"},
            ]})
        } else {
            json!({"outcome": "denied"})
        };
        let (mut client, peer) = connect(vec![
            content(4, "port 4321"),
            content(7, "the team's port 8765"),
            content(4, "the team's port 5555"),
            content(7, alike[0].1),
            content(7, alike[1].1),
            found_in(&sources, &every),
            // The latest Find ahead of the `denied` leaves out one record of the source.
            found_in(&sources, &all_but_one),
            denied,
            found_in(&sources, &every),
            content(7, "the team's port 8770"),
            found_in(&sources, &every),
            json!({"results": [], "sources": [
                {"source": "memory", "outcome": "denied"},
                {"source": "team", "outcome": "denied"},
            ]}),
            found_in(&sources, &every),
        ]);
        for pair in &every {
            let _ = read_from(&mut client, &pair.source, &pair.key, pair.revision);
        }
        let alike_stand = |client: &Client| {
            for (result, summary) in &alike {
                assert_eq!(client.held(result), held(summary, None), "{result:?}");
            }
        };
        find_in(&mut client, &sources);
        assert_eq!(client.held(&granted), held("the team's port 8765", None));
        assert_eq!(client.held(&other_key), held("the team's port 5555", None));
        alike_stand(&client);
        find_in(&mut client, &sources);
        let given = |client: &Client| [&own, &granted, &other_key].map(|pair| client.held(pair));
        if let Some((key, revision)) = asked {
            let answer = read_from(&mut client, "team", key, revision);
            assert_eq!(answer, ReadOutcome::Denied);
            alike_stand(&client);
        } else {
            find_in(&mut client, &["memory", "team"]);
        }
        let own_alone = [held("port 4321", None), None, None];
        assert_eq!(given(&client), own_alone, "{asked:?}");
        // The own record's 33 bytes, those of `team2`, 23 and its summary's 22, and those of `tea`, 21 and 14.
        assert_counts(&client, 113);
        find_in(&mut client, &sources);
        assert_eq!(given(&client), own_alone, "{asked:?}");
        alike_stand(&client);
        let _ = read_from(&mut client, "team", "k-2", 7);
        find_in(&mut client, &sources);
        let again = held("the team's port 8770", None);
        assert_eq!(given(&client), [held("port 4321", None), again, None]);
        alike_stand(&client);
        find_in(&mut client, &["memory", "team"]);
        assert_counts(&client, 80);
        find_in(&mut client, &sources);
        assert_eq!(given(&client), [None, None, None]);
        alike_stand(&client);
        drop(client);
        peer.join().unwrap();
    }
}

/// Fails a client that holds text again behind a `missing` or a `denied`, of a Read or in a Find's report, once a
/// contradiction has emptied its holder until the next Bind.
#[test]
fn a_withdrawal_opens_no_emptied_holder() {
    let denied = json!({"results": [], "sources": [
        {"source": "memory", "outcome": "complete", "freshness": "current"},
        {"source": "team", "outcome": "denied"},
    ]});
    for withdrawal in [
        json!({"outcome": "missing"}),
        json!({"outcome": "denied"}),
        denied,
    ] {
        let is_find = withdrawal.get("sources").is_some();
        let (mut client, peer) = connect(vec![
            content(4, "port 4321"),
            content(4, "port 5555"),
            withdrawal.clone(),
            content(4, "port 4321"),
            found(&[first()]),
            bound(),
            content(4, "port 4321"),
            found(&[first()]),
        ]);
        let _ = read(&mut client, "k-1", 4);
        let _ = read(&mut client, "k-1", 4);
        if is_find {
            find_in(&mut client, &["memory", "team"]);
        } else {
            let _ = read(&mut client, "k-1", 4);
        }
        let _ = read(&mut client, "k-1", 4);
        find(&mut client);
        assert_eq!(client.held(&first()), None, "{withdrawal}");
        bind(&mut client);
        let _ = read(&mut client, "k-1", 4);
        find(&mut client);
        assert_eq!(client.held(&first()), held("port 4321", None));
        drop(client);
        peer.join().unwrap();
    }
}

/// Fails a client that forgets a source it ended to make room for the name of a later one, and then holds again what a
/// provider still answers of it: past the sixteen sources that a Bind can list, the client holds nothing of any
/// source before the next Bind, also behind a further `end`. It fails as well one that counts a source ended twice as
/// two of the sixteen, or an `end` of `memory` or `host_records`, which it refuses, as one, and one that takes a name
/// for ended already where the name of a source ended before begins with it.
#[test]
fn more_ended_sources_than_a_bind_lists_leave_nothing_held() {
    let first_ended = result("team0", "k-2", 7, None);
    let own = result("memory", "k-1", 4, None);
    let both = ["memory", "team0"];
    let named = [own.clone(), first_ended.clone()];
    let mut answers = vec![content(4, "port 4321"), found_in(&both, &named)];
    answers.extend((0..21).map(|_| json!({"outcome": "ended"})));
    answers.extend([
        content(7, "the team's port 8765"),
        content(4, "port 4321"),
        found_in(&both, &named),
    ]);
    let (mut client, peer) = connect(answers);
    let _ = read_from(&mut client, "memory", "k-1", 4);
    find_in(&mut client, &both);
    for refused in ["memory", "host_records"] {
        let reply = client.end(end_request(Some(refused)), Duration::from_secs(5));
        assert_eq!(end_body(reply), REFUSED, "{refused}");
    }
    for alias in [0, 10].into_iter().chain(0..16).chain([0, 16, 17]) {
        // Sixteen ended sources, the first of them ended three times and `team10` ahead of `team1`, whose name it begins
        // with, leave the binding's own memory as it was held.
        let expected = held("port 4321", None).filter(|_| alias < 17);
        assert_eq!(client.held(&own), expected, "team{alias}");
        let reply = client.end(
            end_request(Some(&format!("team{alias}"))),
            Duration::from_secs(5),
        );
        assert_eq!(end_body(reply), ENDED);
    }
    let _ = read_from(&mut client, "team0", "k-2", 7);
    let _ = read_from(&mut client, "memory", "k-1", 4);
    find_in(&mut client, &both);
    assert_eq!((client.held(&first_ended), client.held(&own)), (None, None));
    drop(client);
    assert_own_ids(&peer.join().unwrap());
}

/// Fails a client that ends its gateway, or drops what it holds, behind a `reach` whose answer tells the host its
/// effect, a `reached`, a `denied` or a refusal, the gateway's `malformed_request` and a refusal word the crate does
/// not know among them, and one that goes on with a gateway whose `reach` was answered by an outcome
/// word the crate does not know, or by nothing inside the wait, where the host cannot tell which alias is mapped. The
/// client holds a record of the alias that the `reach` names as well, as behind an earlier `reach` of it, and a `reach`
/// that drops it fails.
#[test]
fn a_reach_ends_the_gateway_only_where_the_host_cannot_tell_its_effect() {
    let answered = |outcome| ReachBody::Answered { outcome };
    let refused = |refusal| ReachBody::Refused { refusal };
    let (busy, malformed) = (Refusal::DaemonBusy, Refusal::MalformedRequest);
    let both = ["memory", "team"];
    let named = [first(), result("team", "k-2", 7, None)];
    for (answer, expected, serves_on) in [
        (
            Some(json!({"outcome": "reached"})),
            Some(answered(ReachOutcome::Reached)),
            true,
        ),
        (
            Some(json!({"outcome": "denied"})),
            Some(answered(ReachOutcome::Denied)),
            true,
        ),
        (
            Some(json!({"refusal": "daemon_busy"})),
            Some(refused(busy)),
            true,
        ),
        (
            Some(json!({"refusal": "malformed_request"})),
            Some(refused(malformed)),
            true,
        ),
        // A refusal word that no `reach` answers, which decodes as unrecognized.
        (
            Some(json!({"refusal": "already_bound"})),
            Some(refused(Refusal::Unrecognized)),
            true,
        ),
        (
            Some(json!({"outcome": "later"})),
            Some(answered(ReachOutcome::Unrecognized)),
            false,
        ),
        (None, None, false),
    ] {
        let wait = wait_for(answer.as_ref());
        let mut answers = vec![
            content(4, "port 4321"),
            content(7, "the team's port 8765"),
            found_in(&both, &named),
        ];
        answers.extend(answer);
        if serves_on {
            answers.push(found_in(&both, &named));
        }
        let (mut client, peer) = connect(answers);
        let _ = read(&mut client, "k-1", 4);
        let _ = read_from(&mut client, "team", "k-2", 7);
        find_in(&mut client, &both);
        let content = held("port 4321", None);
        let alias_s = held("the team's port 8765", None);
        assert_eq!(client.held(&first()), content);
        assert_eq!(client.held(&named[1]), alias_s);
        let request = reach_request();
        let sources = request.sources.clone();
        let reply = client.reach(request, wait);
        match &expected {
            Some(body) => {
                assert!(
                    matches!(&reply, Reply::Answer(answer) if answer.body == *body),
                    "{reply:?}"
                );
            }
            None => assert_eq!(reply, Reply::Unavailable),
        }
        let content = content.filter(|_| serves_on);
        let alias_s = alias_s.filter(|_| serves_on);
        assert_eq!(client.held(&first()), content, "{expected:?}");
        assert_eq!(client.held(&named[1]), alias_s, "{expected:?}");
        let sent = if serves_on {
            assert!(!client.take_end(), "{expected:?}: the gateway serves on");
            find_in(&mut client, &both);
            assert_eq!(client.held(&first()), content, "{expected:?}");
            assert_eq!(client.held(&named[1]), alias_s, "{expected:?}");
            drop(client);
            peer.join().unwrap()
        } else {
            let sent = finished(peer);
            assert!(client.take_end(), "{expected:?}: the gateway is ended");
            sent
        };
        // Where the wait ends with no answer, the writer may not have come to write the line.
        let unwritten = expected.is_none() && sent.len() == 3;
        let written = matches!(sent.get(3), Some(Request::Reach(reach))
            if reach.handle == "h-1" && reach.sources == sources);
        assert!(written || unwritten, "{sent:?}");
    }
}

/// Fails a client that drops or bars what it holds of the binding's own memory, or ends its gateway, at an `end` of
/// `memory` or of `host_records`, which no `end` may name, cancelled ahead of the call or not, and one that writes the
/// line.
#[test]
fn an_end_of_a_source_that_no_end_may_name_is_refused_and_changes_nothing() {
    for source in ["memory", "host_records"] {
        let later = result("memory", "k-2", 7, None);
        let (mut client, peer) = connect(vec![
            content(4, "port 4321"),
            found(&[first()]),
            content(7, "port 8765"),
            found(&[first(), later.clone()]),
        ]);
        let _ = read(&mut client, "k-1", 4);
        find(&mut client);
        client.canceller().cancel();
        let reply = client.end(end_request(Some(source)), Duration::from_secs(5));
        assert_eq!(reply, Reply::Unavailable, "{source}");
        let reply = client.end(end_request(Some(source)), Duration::from_secs(5));
        assert_eq!(end_body(reply), REFUSED, "{source}");
        assert_eq!(client.held(&first()), held("port 4321", None), "{source}");
        assert!(!client.take_end(), "{source}: the gateway serves on");
        let _ = read(&mut client, "k-2", 7);
        find(&mut client);
        assert_eq!(client.held(&first()), held("port 4321", None), "{source}");
        assert_eq!(client.held(&later), held("port 8765", None), "{source}");
        drop(client);
        let sent = peer.join().unwrap();
        assert!(
            matches!(
                &sent[..],
                [
                    Request::Read(_),
                    Request::Find(_),
                    Request::Read(_),
                    Request::Find(_)
                ]
            ),
            "{source}: {sent:?}"
        );
    }
}

/// Fails a client that checks the version or the operations of the binding ahead of a `reach` or an `end`, here one
/// of version 1 whose Bind listed neither, and one that writes another line than the host asked for.
#[test]
fn a_reach_and_an_end_are_written_on_a_binding_that_lists_neither() {
    let denied = json!({"outcome": "denied"});
    let (mut client, peer) = connect(vec![bound(), denied.clone(), denied]);
    bind(&mut client);
    let wait = Duration::from_secs(5);
    let reply = client.reach(reach_request(), wait);
    let outcome = ReachOutcome::Denied;
    assert!(
        matches!(&reply, Reply::Answer(answer) if answer.body == ReachBody::Answered { outcome }),
        "{reply:?}"
    );
    let outcome = EndOutcome::Denied;
    let reply = client.end(end_request(Some("team")), wait);
    assert_eq!(end_body(reply), EndBody::Answered { outcome });
    let sent = finished(peer);
    let [Request::Bind(_), Request::Reach(reach), Request::End(end)] = &sent[..] else {
        panic!("{sent:?}");
    };
    assert_eq!(reach.sources, reach_request().sources);
    assert_eq!(end.source.as_deref(), Some("team"));
}

/// Fails a client that holds what a provider answers to a Read of `host_records`, which no Read serves, and so gives
/// it in place of the host's own record. The own memory's record, read and found beside it, is held.
#[test]
fn content_of_a_host_record_is_never_held() {
    let sources = ["memory", "host_records"];
    let host_s = result("host_records", "k-1", 4, None);
    let (mut client, peer) = connect(vec![
        content(4, "port 4321"),
        content(4, "port 5555"),
        found_in(&sources, &[first(), host_s.clone()]),
    ]);
    let _ = read(&mut client, "k-1", 4);
    let served = read_from(&mut client, "host_records", "k-1", 4);
    assert!(matches!(served, ReadOutcome::Content { .. }), "{served:?}");
    find_in(&mut client, &sources);
    assert_eq!(client.held(&host_s), None);
    assert_eq!(client.held(&first()), held("port 4321", None));
    drop(client);
    peer.join().unwrap();
}

/// Fails a client that treats each of its own refusals of an `end` as that of `memory`, and so leaves its gateway
/// serving where it refuses an `end` of an alias for a handle of no bytes: the alias is not ended.
#[test]
fn an_end_out_of_bounds_is_refused_unsent_and_ends_the_gateway() {
    let (mut client, peer) = connect(Vec::new());
    let request = EndRequest {
        handle: String::new(),
        ..end_request(Some("team"))
    };
    let reply = client.end(request, Duration::from_secs(5));
    assert_eq!(end_body(reply), REFUSED);
    assert_eq!(finished(peer), []);
    assert!(client.take_end(), "the gateway is ended");
}

/// Fails a client that ends its gateway where it refuses a `reach` itself, as it does for an `end`: the refusal maps
/// nothing, so the gateway serves on, what is held stands, and no line is written for it.
#[test]
fn a_reach_out_of_bounds_is_refused_unsent_and_leaves_the_gateway_serving() {
    let (mut client, peer) = connect(vec![
        content(4, "port 4321"),
        found(&[first()]),
        found(&[first()]),
    ]);
    let _ = read(&mut client, "k-1", 4);
    find(&mut client);
    let request = ReachRequest {
        handle: String::new(),
        ..reach_request()
    };
    let reply = client.reach(request, Duration::from_secs(5));
    let refused = ReachBody::Refused {
        refusal: Refusal::MalformedRequest,
    };
    assert!(
        matches!(&reply, Reply::Answer(answer) if answer.body == refused),
        "{reply:?}"
    );
    assert!(!client.take_end(), "the gateway serves on");
    assert_eq!(client.held(&first()), held("port 4321", None));
    find(&mut client);
    assert_eq!(client.held(&first()), held("port 4321", None));
    drop(client);
    let sent = peer.join().unwrap();
    assert!(
        matches!(
            &sent[..],
            [Request::Read(_), Request::Find(_), Request::Find(_)]
        ),
        "{sent:?}"
    );
}

/// A `reach` and an `end` of the alias `team`, each with whether its reply is `unavailable`.
const REACH_AND_END: [fn(&mut Client, Duration) -> bool; 2] = [
    |client, wait| client.reach(reach_request(), wait) == Reply::Unavailable,
    |client, wait| client.end(end_request(Some("team")), wait) == Reply::Unavailable,
];

/// Fails a client that leaves its gateway serving behind a `reach` or an `end` that the caller cancelled ahead of the
/// call, and one that writes the line.
#[test]
fn a_cancelled_reach_or_end_is_unsent_and_ends_the_gateway() {
    for (at, is_unavailable) in REACH_AND_END.iter().enumerate() {
        let (mut client, peer) = connect(Vec::new());
        client.canceller().cancel();
        assert!(is_unavailable(&mut client, Duration::from_secs(5)), "{at}");
        assert_eq!(finished(peer), [], "{at}");
        assert!(client.take_end(), "{at}: the gateway is ended");
    }
}

/// Fails a client that leaves its gateway serving behind a `reach` or an `end` whose line waits behind an earlier
/// unwritten one until its wait ends, as it does behind a Find or a Read, and one that writes the line later.
#[test]
fn a_reach_or_end_that_waits_behind_an_unwritten_line_is_unsent_and_ends_the_gateway() {
    // About 400 KiB, far past a pipe's buffer, to a peer that reads nothing yet.
    let candidate = |n| Candidate {
        source: "memory".to_owned(),
        key: format!("k-{n}"),
        revision: 1,
        fields: vec!["x".repeat(4000)],
    };
    let large = FindRequest {
        deadline_ms: 50,
        candidates: Some((0..100).map(candidate).collect()),
        ..find_request(32)
    };
    for (at, is_unavailable) in REACH_AND_END.iter().enumerate() {
        let (requests, to_peer) = pipe().unwrap();
        let (from_peer, _answers) = pipe().unwrap();
        let mut client = Client::new(BufReader::new(from_peer), to_peer).unwrap();
        assert_eq!(client.find(large.clone()), Reply::Unavailable, "{at}");
        assert!(!client.take_end(), "{at}: the gateway serves on");
        assert!(
            is_unavailable(&mut client, Duration::from_millis(50)),
            "{at}"
        );
        let lines = BufReader::new(requests).split(b'\n');
        let sent = finished(thread::spawn(|| lines.collect::<Result<Vec<_>, _>>()));
        assert!(client.take_end(), "{at}: the gateway is ended");
        // On a slow host the writer may not have come to write the Find either.
        let sent = sent.unwrap();
        let is_find = |line: &Vec<u8>| matches!(decode_request(line), Ok(Request::Find(_)));
        assert!(sent.len() <= 1 && sent.iter().all(is_find), "{at}");
    }
}

/// Fails a client that takes an answer to a `reach` or an `end` behind its wait, as it takes one to a Find or a Read
/// inside the grace of 250 ms.
#[test]
fn a_reach_or_end_answered_behind_its_wait_has_no_grace() {
    for (outcome, is_unavailable) in ["reached", "ended"].into_iter().zip(REACH_AND_END) {
        let (requests, to_peer) = pipe().unwrap();
        let (from_peer, mut answers) = pipe().unwrap();
        let mut client = Client::new(BufReader::new(from_peer), to_peer).unwrap();
        let peer = thread::spawn(move || {
            let mut lines = BufReader::new(requests).split(b'\n');
            // The wait may end ahead of the line, and the client may be gone ahead of the answer.
            if let Some(Ok(line)) = lines.next() {
                let request = decode_request(&line).expect("a valid request");
                thread::sleep(Duration::from_millis(200));
                let answer = json!({"request_id": request.request_id(), "outcome": outcome});
                let _ = answers.write_all(format!("{answer}\n").as_bytes());
            }
            lines.count()
        });
        assert!(
            is_unavailable(&mut client, Duration::from_millis(150)),
            "{outcome}"
        );
        assert_eq!(finished(peer), 0, "{outcome}: a later line");
        assert!(client.take_end(), "{outcome}: the gateway is ended");
    }
}

/// Fails a client that waits on in a `reach` or an `end` once the gateway's output has ended, or answers it otherwise
/// than `unavailable`, and one that does not report that end, or reports it twice.
#[test]
fn a_reach_or_end_pending_at_the_end_of_the_output_is_unavailable() {
    for (at, is_unavailable) in REACH_AND_END.into_iter().enumerate() {
        let (requests, to_peer) = pipe().unwrap();
        let (from_peer, answers) = pipe().unwrap();
        let mut client = Client::new(BufReader::new(from_peer), to_peer).unwrap();
        let peer = thread::spawn(move || {
            let mut lines = BufReader::new(requests).split(b'\n');
            lines.next().expect("a request").unwrap();
            drop(answers);
            lines.count()
        });
        // A wait with no bound, so that the end of the output alone ends the call.
        let call = thread::spawn(move || (is_unavailable(&mut client, Duration::MAX), client));
        let (unavailable, mut client) = finished(call);
        assert!(unavailable, "{at}");
        assert_eq!(finished(peer), 0, "{at}: a later line");
        let ends = [client.take_end(), client.take_end()];
        assert_eq!(ends, [true, false], "{at}");
    }
}

/// Fails a client that takes, for a pending `reach` or `end`, an answer under another request id, here the one the
/// host wrote into the request, or a refusal that holds none, as a gateway answers a line whose id it cannot read:
/// each is another line's, and the client waits on for its own, which is a `denied` here.
#[test]
fn a_reach_or_end_takes_the_answer_under_its_own_request_id_alone() {
    let calls: [fn(&mut Client) -> bool; 2] = [
        |client| {
            let reply = client.reach(reach_request(), Duration::from_secs(5));
            let outcome = ReachOutcome::Denied;
            matches!(reply, Reply::Answer(answer) if answer.body == ReachBody::Answered { outcome })
        },
        |client| {
            let reply = client.end(end_request(Some("team")), Duration::from_secs(5));
            let outcome = EndOutcome::Denied;
            matches!(reply, Reply::Answer(answer) if answer.body == EndBody::Answered { outcome })
        },
    ];
    for (taken, is_denied) in ["reached", "ended"].into_iter().zip(calls) {
        let (requests, to_peer) = pipe().unwrap();
        let (from_peer, mut answers) = pipe().unwrap();
        let mut client = Client::new(BufReader::new(from_peer), to_peer).unwrap();
        let peer = thread::spawn(move || {
            let mut lines = BufReader::new(requests).split(b'\n');
            let line = lines.next().expect("a request").unwrap();
            let request = decode_request(&line).expect("a valid request");
            let written = [
                json!({"request_id": HOST_S_ID, "outcome": taken}),
                json!({"refusal": "malformed_request"}),
                json!({"request_id": request.request_id(), "outcome": "denied"}),
            ];
            for answer in written {
                answers.write_all(format!("{answer}\n").as_bytes()).unwrap();
            }
            lines.count()
        });
        assert!(is_denied(&mut client), "{taken}");
        drop(client);
        assert_eq!(finished(peer), 0, "{taken}: a later line");
    }
}

/// Fails a client that passes over a cancel which comes while its `reach` or `end` waits for the answer, delivers the
/// answer that comes behind the cancel and leaves its gateway serving: the line is written, so the host cannot tell
/// its effect.
#[test]
fn a_reach_or_end_cancelled_while_it_waits_drops_its_answer_and_ends_the_gateway() {
    for (outcome, is_unavailable) in ["reached", "ended"].into_iter().zip(REACH_AND_END) {
        let (requests, to_peer) = pipe().unwrap();
        let (from_peer, mut answers) = pipe().unwrap();
        let mut client = Client::new(BufReader::new(from_peer), to_peer).unwrap();
        let canceller = client.canceller();
        let peer = thread::spawn(move || {
            let mut lines = BufReader::new(requests).split(b'\n');
            let line = lines.next().expect("a request").unwrap();
            let request = decode_request(&line).expect("a valid request");
            canceller.cancel();
            // The client may be gone ahead of the answer.
            let answer = json!({"request_id": request.request_id(), "outcome": outcome});
            let _ = answers.write_all(format!("{answer}\n").as_bytes());
            lines.count()
        });
        let unavailable = is_unavailable(&mut client, Duration::from_secs(5));
        assert!(unavailable, "{outcome}");
        assert_eq!(finished(peer), 0, "{outcome}: a later line");
        assert!(client.take_end(), "{outcome}: the gateway is ended");
    }
}
