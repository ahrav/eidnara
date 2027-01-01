//! Outside seat h521 (use, ergonomics; the source's statement O4.1). No ticket's test: it states what the seat's
//! finding "a Find refused for one of its candidates names neither the entry nor its member" asks of the fault.
//!
//! A host restricts its records to the set a person may read and sends the set as a Find's `candidates`. One record
//! of the set is wrong in one ordinary way. The fault that a provider logs for the refused line names the list, the
//! place of the entry at fault, counted from 0, and, where the rule leaves no doubt, the entry's member: on a line of
//! 5 entries and on one of 400 entries, which is over the 64 KiB behind which no line is read a second time.
//!
//! At the default branch's tip `04aa09b269` each row fails: the fault names `candidates` or no member, and no place.

use portable_contract::request_fault;
use serde_json::{Value, json};

/// Entry `place` of a host's set; `pad` bytes of a second field make a line long.
fn entry(place: usize, pad: usize) -> Value {
    json!({
        "source": "host_records",
        "key": format!("doc-{place:04}"),
        "revision": place + 1,
        "fields": [format!("record {place} on lantern oil"), "n".repeat(pad)],
    })
}

/// A Find of `host_records` that carries `candidates`.
fn find(candidates: &Value) -> String {
    json!({"find": {
        "request_id": "r", "handle": "h", "query": "lantern oil", "sources": ["host_records"],
        "limit": 5, "deadline_ms": 5000, "candidates": candidates,
    }})
    .to_string()
}

/// The mistakes: a name, the change to the entry at `place` of the set, the rule on a short and on a long line, and
/// the entry's member where the fault names one.
type Mistake = (
    &'static str,
    fn(&mut Vec<Value>, usize),
    &'static str,
    &'static str,
    Option<&'static str>,
);

fn mistakes() -> Vec<Mistake> {
    vec![
        row(
            "a key twice",
            |set, at| set[at]["key"] = set[at - 1]["key"].clone(),
            "out_of_range",
            "out_of_range",
            Some("key"),
        ),
        row(
            "a source the Find does not ask",
            |set, at| set[at]["source"] = json!("memory"),
            "out_of_range",
            "out_of_range",
            Some("source"),
        ),
        row(
            "17 fields",
            |set, at| set[at]["fields"] = json!(vec!["f"; 17]),
            "out_of_range",
            "out_of_range",
            Some("fields"),
        ),
        row(
            "4,097 bytes of fields",
            |set, at| set[at]["fields"] = json!(["x".repeat(4097)]),
            "out_of_range",
            "out_of_range",
            Some("fields"),
        ),
        row(
            "a revision of 2^53",
            |set, at| set[at]["revision"] = json!(9_007_199_254_740_992_u64),
            "out_of_range",
            "out_of_range",
            Some("revision"),
        ),
        row(
            "a revision that is a string",
            |set, at| set[at]["revision"] = json!("7"),
            "wrong_type",
            "wrong_type",
            None,
        ),
        // An integer that its type cannot hold reads `out_of_range` on a short line and `wrong_type` on a long one,
        // as the crate states of `request_fault`; the place is told on both.
        row(
            "a revision of -1",
            |set, at| set[at]["revision"] = json!(-1),
            "out_of_range",
            "wrong_type",
            None,
        ),
        row(
            "a revision of 1.5",
            |set, at| set[at]["revision"] = json!(1.5),
            "wrong_type",
            "wrong_type",
            None,
        ),
        row(
            "an empty key",
            |set, at| set[at]["key"] = json!(""),
            "out_of_range",
            "out_of_range",
            Some("key"),
        ),
        row(
            "a key of 513 bytes",
            |set, at| set[at]["key"] = json!("k".repeat(513)),
            "out_of_range",
            "out_of_range",
            Some("key"),
        ),
        row(
            "a key that is a number",
            |set, at| set[at]["key"] = json!(17),
            "wrong_type",
            "wrong_type",
            None,
        ),
        row(
            "no fields",
            |set, at| drop(set[at].as_object_mut().unwrap().remove("fields")),
            "missing_member",
            "missing_member",
            Some("fields"),
        ),
        row(
            "no revision",
            |set, at| drop(set[at].as_object_mut().unwrap().remove("revision")),
            "missing_member",
            "missing_member",
            Some("revision"),
        ),
        row(
            "a member the table does not list",
            |set, at| set[at]["title"] = json!("a title"),
            "unknown_member",
            "unknown_member",
            None,
        ),
        row(
            "fields that are one string",
            |set, at| set[at]["fields"] = json!("lantern oil"),
            "wrong_type",
            "wrong_type",
            None,
        ),
        row(
            "a field that is null",
            |set, at| set[at]["fields"] = json!(["lantern", null]),
            "wrong_type",
            "wrong_type",
            None,
        ),
        row(
            "an entry written as a list of its values",
            |set, at| set[at] = json!(["host_records", "doc-x", 1, ["lantern"]]),
            "wrong_type",
            "wrong_type",
            None,
        ),
        row(
            "an entry that is a bare key",
            |set, at| set[at] = json!("doc-x"),
            "wrong_type",
            "wrong_type",
            None,
        ),
    ]
}

/// The fault of `line` as a log writes it.
fn logged(line: &str) -> Value {
    serde_json::to_value(request_fault(line.as_bytes())).unwrap()
}

/// The fault names the list, the place of the entry and, where the row gives one, the entry's member.
fn expected(what: &str, place: usize, of: Option<&str>) -> Value {
    let mut fault = json!({"what": what, "member": "candidates", "entry": place});
    if let Some(of) = of {
        fault["of"] = json!(of);
    }
    fault
}

#[test]
fn the_fault_of_a_set_names_the_place_of_the_entry_at_fault_on_a_short_and_on_a_long_line() {
    for (count, pad, at) in [(5, 0, 2), (400, 200, 317)] {
        for (name, change, short, long, of) in mistakes() {
            let mut set: Vec<Value> = (0..count).map(|place| entry(place, pad)).collect();
            change(&mut set, at);
            let line = find(&json!(set));
            let what = if line.len() <= 64 * 1024 { short } else { long };
            assert_eq!(
                logged(&line),
                expected(what, at, of),
                "{name}, {count} entries, {} bytes",
                line.len()
            );
        }
    }
}

fn row(
    name: &'static str,
    change: fn(&mut Vec<Value>, usize),
    short: &'static str,
    long: &'static str,
    of: Option<&'static str>,
) -> Mistake {
    (name, change, short, long, of)
}

/// What the place cannot say stays as it was: a member that an entry holds twice is named, a set that is no list names
/// the list alone, the first entry past the bound is the 1,025th, and a fault outside the set names no entry, also on
/// a line that carries a set of 400.
#[test]
fn the_fault_keeps_to_the_set_and_to_its_bound() {
    for (count, pad, at) in [(5, 0, 2), (400, 200, 317)] {
        let set: Vec<Value> = (0..count).map(|place| entry(place, pad)).collect();
        let good = find(&json!(set));
        assert_eq!(logged(&good), Value::Null, "a good set of {count}");
        let key = format!(r#""key":"doc-{at:04}""#);
        let twice = good.replace(&key, &format!("{key},{key}"));
        assert_eq!(
            logged(&twice),
            expected("repeated_member", at, Some("key")),
            "{count} entries"
        );
        let keyed: serde_json::Map<String, Value> = (set.iter())
            .map(|entry| (entry["key"].as_str().unwrap().to_owned(), entry.clone()))
            .collect();
        assert_eq!(
            logged(&find(&json!(keyed))),
            json!({"what": "wrong_type", "member": "candidates"}),
            "a set keyed by key, {count} entries"
        );
    }
    let smallest = |count: usize| -> Vec<Value> {
        (0..count).map(|place| json!({"source": "host_records", "key": place.to_string(), "revision": 0, "fields": []})).collect()
    };
    assert_eq!(logged(&find(&json!(smallest(1024)))), Value::Null);
    for pad in [0, 40] {
        let set = smallest(1025);
        let line = find(&json!(set)) + &" ".repeat(pad * 1024);
        assert_eq!(
            logged(&line),
            expected("out_of_range", 1024, None),
            "{} bytes",
            line.len()
        );
    }
    let long: Vec<Value> = (0..400).map(|place| entry(place, 200)).collect();
    let outside = find(&json!(long)).replace(r#""limit":5"#, r#""limit":"5""#);
    assert!(outside.len() > 64 * 1024);
    assert_eq!(logged(&outside), json!({"what": "wrong_type"}));
}

/// The reference client refuses a Find whose set holds a key twice itself: the peer's pipe holds no byte of it, so no
/// gateway logs a fault, and the client's caller reads the fault from the client. A Find in range that follows is
/// written, and the fault is gone. A client that kept no fault, or kept it past the next request, fails here.
#[test]
fn the_client_tells_its_caller_the_fault_of_a_find_that_it_refused_itself() {
    use portable_contract::{Candidate, Client, FindBody, FindRequest, Refusal, Reply};
    use std::io::{BufRead, BufReader, Write, pipe};

    let (from_peer, mut answers) = pipe().unwrap();
    let (requests, to_peer) = pipe().unwrap();
    let mut client = Client::new(BufReader::new(from_peer), to_peer).unwrap();
    assert_eq!(client.fault(), None);
    let candidate = |key: &str| Candidate {
        source: "host_records".to_owned(),
        key: key.to_owned(),
        revision: 1,
        fields: vec!["lantern oil".to_owned()],
    };
    let find = |candidates: Vec<Candidate>| FindRequest {
        request_id: String::new(),
        handle: "h".to_owned(),
        query: "lantern oil".to_owned(),
        sources: vec!["host_records".to_owned()],
        limit: 5,
        deadline_ms: 500,
        candidates: Some(candidates),
    };
    let twice = find(vec![candidate("a"), candidate("b"), candidate("a")]);
    let Reply::Answer(answer) = client.find(twice) else {
        panic!("the client answers a request that it refuses");
    };
    assert!(matches!(
        answer.body,
        FindBody::Refused {
            refusal: Refusal::MalformedRequest
        }
    ));
    let fault = serde_json::to_value(client.fault()).unwrap();
    assert_eq!(fault, expected("out_of_range", 2, Some("key")));

    // The peer reads the next Find as the first line of its pipe, and answers it.
    let peer = std::thread::spawn(move || {
        let mut line = String::new();
        BufReader::new(requests).read_line(&mut line).unwrap();
        let request: Value = serde_json::from_str(&line).unwrap();
        let id = request["find"]["request_id"].as_str().unwrap().to_owned();
        let sets = request["find"]["candidates"].as_array().unwrap().len();
        let answer = json!({"request_id": id, "results": [], "sources": [
            {"source": "host_records", "outcome": "complete", "freshness": "current"}]});
        writeln!(answers, "{answer}").unwrap();
        sets
    });
    let good = find(vec![candidate("a"), candidate("b")]);
    assert!(matches!(client.find(good), Reply::Answer(_)));
    assert_eq!(client.fault(), None);
    assert_eq!(
        peer.join().unwrap(),
        2,
        "the first line the peer read is the Find of two entries"
    );
}
