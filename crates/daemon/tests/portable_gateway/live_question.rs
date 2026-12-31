//! A host's question over the memory and over a service of its own, as the example `live_question` of the conformance crate
//! asks it: on the fixture daemon, with the built gateway, against a service that a test holds in its own process. No clock
//! orders anything here, since the service changes behind an answer that it wrote and takes no request meanwhile.
//!
//! The query has three terms. An answer's order is worked by hand from the gateway's rule for one list: more terms first,
//! then a memory ahead of a record, then the lower key of two records. Each memory's text and each record's key and text
//! holds the word `harbor`, apart from the texts that match nothing, and none holds a character that JSON escapes.

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::process::Command;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};

use super::Daemon;
use super::label::put;
use super::resumed_task::{ended, is_of_the_log};
use crate::support::cargo_build::example_of;
use crate::support::data_files::scan;

const QUERY: &str = "harbor lantern quay";
const LAST: &str = "harbor";
const NIGHT: &str = "harbor lantern quay at night";
const NIGHT_KEY: &str = "mem_0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a";
const TIDE: &str = "harbor-tide";
const TIDE_TEXT: &str = "harbor lantern tide";
const TURNED: &str = "harbor tide has turned";
const BUOY: &str = "harbor-buoy";
const CRANE: &str = "harbor-crane";

/// What the service holds and what befalls it.
#[derive(Default)]
struct Held {
    /// The revision and the text of each record, by its key.
    records: BTreeMap<String, (u64, String)>,
    /// The keys that each person may read. One who has no entry is denied.
    readers: BTreeMap<&'static str, Vec<&'static str>>,
    /// Whether it says that its answer to `records` is only a part.
    part: bool,
    /// The request behind which it closes the connection with no line.
    closes_at: Option<&'static str>,
    /// A change that it makes once, behind its answer to the request of this name.
    change: Option<(&'static str, fn(&mut Held))>,
    /// Each request, as it came.
    log: Vec<Value>,
}

impl Held {
    fn new() -> Self {
        let mut held = Self::default();
        held.put(TIDE, 3, TIDE_TEXT);
        held.put(BUOY, 2, "harbor quay buoy");
        held.put(CRANE, 5, "harbor crane");
        held.readers.insert("ada", vec![TIDE, BUOY, CRANE]);
        held.readers.insert("ben", vec![TIDE]);
        held
    }

    fn put(&mut self, key: &str, revision: u64, text: &str) {
        (self.records).insert(key.to_owned(), (revision, text.to_owned()));
    }

    fn answer(&self, ask: &str, asked: &Value) -> Value {
        let text = |member: &str| asked[member].as_str().unwrap_or_default();
        let Some(keys) = self.readers.get(text("person")) else {
            return json!("denied");
        };
        let record = |key: &&str| {
            let (revision, text) = self.records.get(*key)?;
            Some(json!({"key": key, "revision": revision, "text": text}))
        };
        let records = || keys.iter().filter_map(record).collect::<Vec<_>>();
        json!({"given": match ask {
            "access" => Value::Null,
            "records" => json!({"records": records(), "all": !self.part}),
            "record" => keys.iter().find(|key| **key == text("key")).and_then(record).into(),
            _ => panic!("no request of the service: {asked}"),
        }})
    }
}

struct Service {
    address: SocketAddr,
    held: Arc<Mutex<Held>>,
}

impl Service {
    fn start(held: Held) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").expect("a loopback listener");
        let address = listener.local_addr().expect("its address");
        let held = Arc::new(Mutex::new(held));
        let shared = Arc::clone(&held);
        std::thread::spawn(move || serve(&listener, &shared));
        Self { address, held }
    }

    fn held(&self) -> MutexGuard<'_, Held> {
        self.held.lock().expect("the service stands")
    }
}

/// A connection that asks nothing ends the service.
impl Drop for Service {
    fn drop(&mut self) {
        let _ = TcpStream::connect(self.address);
    }
}

fn serve(listener: &TcpListener, held: &Mutex<Held>) {
    for stream in listener.incoming() {
        let mut stream = BufReader::new(stream.expect("a connection"));
        let mut line = String::new();
        stream.read_line(&mut line).expect("a request");
        if line.is_empty() {
            return;
        }
        let asked: Value = serde_json::from_str(&line).expect("a request is JSON");
        let ask = asked["ask"].as_str().expect("a request names what it asks");
        let mut held = held.lock().expect("the test stands");
        held.log.push(asked.clone());
        if held.closes_at == Some(ask) {
            continue;
        }
        let answer = held.answer(ask, &asked);
        writeln!(stream.get_mut(), "{answer}").expect("the answer is written");
        if let Some((_, change)) = held.change.take_if(|(behind, _)| *behind == ask) {
            change(&mut held);
        }
    }
}

struct Host {
    daemon: Daemon,
    program: PathBuf,
    last_key: String,
}

impl Host {
    async fn start() -> Self {
        let daemon = Daemon::start().await;
        let last = put(&daemon, "ws-alpha", "last", LAST).await;
        daemon.verified(&last.object_id, NIGHT_KEY, NIGHT);
        Self {
            daemon,
            program: example(),
            last_key: last.object_id,
        }
    }

    /// The line that the example prints for `person`, without the time of the fetch, which is held to the run's own.
    async fn ask(&self, service: &Service, person: &str) -> Value {
        self.daemon.await_live_connections(1).await;
        let mut command = Command::new(&self.program);
        command
            .args([&service.address.to_string(), person, "ws-alpha", QUERY])
            .args([env!("CARGO_BIN_EXE_eidnara-host"), "gateway"])
            .env_clear()
            .env("XDG_DATA_HOME", self.daemon.fixture.root());
        let now = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let before = now().as_millis() as u64;
        let (code, mut printed, said) = ended(command);
        assert_eq!((code, printed.len()), (0, 1), "{said:?}");
        assert!(said.iter().all(|line| is_of_the_log(line)), "{said:?}");
        assert!(!said.concat().contains("harbor"), "{said:?}");
        let mut line = printed.remove(0);
        let report = line["sources"][1].as_object_mut().expect("two reports");
        let fetched = report.remove("fetched_at_ms").map(|at| at.as_u64());
        let searched = ["complete", "partial"].contains(&report["outcome"].as_str().unwrap());
        assert_eq!(fetched.is_some(), searched, "{line}");
        let run = Some(before)..=Some(now().as_millis() as u64);
        assert!(fetched.is_none_or(|at| run.contains(&at)), "{fetched:?}");
        line
    }

    /// The line of an answer in which these records stand by their count of terms at the ranking, beside the memory of
    /// three terms and the one of one term.
    fn answer(&self, of_two_terms: &[Value], of_one_term: &[Value], outcome: &str) -> Value {
        let memory = |key: &str, text| json!({"source": "memory", "key": key, "revision": 1, "told": "content", "text": text});
        let mut last = memory(&self.last_key, LAST);
        last["label"] = json!("inferred");
        let first = [memory(NIGHT_KEY, NIGHT)];
        let results = [&first, of_two_terms, &[last], of_one_term].concat();
        json!({"results": results, "sources": [
            {"source": "memory", "outcome": "complete", "freshness": "current"},
            {"source": "host_records", "outcome": outcome},
        ]})
    }
}

fn example() -> PathBuf {
    example_of(&["-p", "portable-conformance"], "live_question")
}

fn tide() -> Value {
    shown(TIDE, 3, "content", TIDE_TEXT)
}

fn buoy() -> Value {
    shown(BUOY, 2, "content", "harbor quay buoy")
}

fn crane() -> Value {
    shown(CRANE, 5, "content", "harbor crane")
}

fn shown(key: &str, revision: u64, told: &str, text: &str) -> Value {
    json!({"source": "host_records", "key": key, "revision": revision, "told": told, "text": text})
}

#[tokio::test]
async fn behind_a_change_of_the_service_no_old_text_is_shown_and_nothing_to_one_whose_access_ended()
{
    let host = Host::start().await;
    let service = Service::start(Held::new());
    let answer = host.ask(&service, "ada").await;
    assert_eq!(
        answer,
        host.answer(&[buoy(), tide()], &[crane()], "complete")
    );
    let answer = host.ask(&service, "ben").await;
    assert_eq!(answer, host.answer(&[tide()], &[], "complete"));

    let mut held = service.held();
    held.put(TIDE, 4, TURNED);
    held.records.remove(BUOY);
    held.readers.remove("ben");
    held.log.clear();
    drop(held);
    let answer = host.ask(&service, "ada").await;
    let turned = shown(TIDE, 4, "content", TURNED);
    assert_eq!(answer, host.answer(&[], &[crane(), turned], "complete"));
    let asked = |ask, person, key: Option<&str>| json!({"ask": ask, "person": person, "key": key});
    let log = std::mem::take(&mut service.held().log);
    let fetches = [
        ("records", None),
        ("record", Some(CRANE)),
        ("record", Some(TIDE)),
    ];
    assert_eq!(log[0], asked("access", "ada", None));
    assert_eq!(log[1..], fetches.map(|(ask, key)| asked(ask, "ada", key)));
    let answer = host.ask(&service, "ben").await;
    assert_eq!(answer, host.answer(&[], &[], "denied"));
    assert_eq!(service.held().log, [asked("access", "ben", None)]);

    let root = host.daemon.fixture.root();
    assert_ne!(scan(root, NIGHT, &[]), [""; 0]);
    for of_the_service in [
        TIDE,
        BUOY,
        CRANE,
        TIDE_TEXT,
        TURNED,
        "harbor quay buoy",
        "harbor crane",
    ] {
        assert_eq!(scan(root, of_the_service, &[]), [""; 0], "{of_the_service}");
    }
}

/// The last row's access ends behind the second reading of the first record, which is taken back with the others. A
/// ranked text that is printed as it was fetched fails at the first row, and a second reading under the first access at
/// the third.
#[tokio::test]
async fn a_change_between_the_ranking_and_the_second_reading_shows_no_ranked_text() {
    let turned = shown(TIDE, 4, "changed", TURNED);
    #[rustfmt::skip]
    let rows: [(&str, fn(&mut Held), &[Value], &[Value], &str); 4] = [
        ("records", |held| held.put(TIDE, 4, TURNED), &[buoy(), turned], &[crane()], "complete"),
        ("records", |held| drop(held.records.remove(TIDE)), &[buoy()], &[crane()], "complete"),
        ("records", |held| held.readers.clear(), &[], &[], "denied"),
        ("record", |held| held.readers.clear(), &[], &[], "denied"),
    ];
    let host = Host::start().await;
    for (row, (behind, change, of_two_terms, of_one_term, outcome)) in rows.into_iter().enumerate()
    {
        let mut held = Held::new();
        held.change = Some((behind, change));
        let service = Service::start(held);
        let answer = host.ask(&service, "ada").await;
        let expected = host.answer(of_two_terms, of_one_term, outcome);
        assert_eq!(answer, expected, "row {row}");
        assert!(service.held().change.is_none(), "row {row} changed nothing");
    }
}

#[tokio::test]
async fn no_answer_a_part_and_no_match_are_told_apart_beside_the_same_memories() {
    let two = [buoy(), tide()];
    #[rustfmt::skip]
    let rows: [(&str, fn(&mut Held), &[Value], &[Value], &str); 6] = [
        ("no line at access", |held| held.closes_at = Some("access"), &[], &[], "unavailable"),
        ("no line at records", |held| held.closes_at = Some("records"), &[], &[], "unavailable"),
        ("no line at record", |held| held.closes_at = Some("record"), &[], &[], "unavailable"),
        ("a part", |held| held.part = true, &two, &[crane()], "partial"),
        ("a record too long for a candidate", |held| held.put(CRANE, 5, &"harbor ".repeat(586)), &two, &[], "partial"),
        ("no match", |held| held.records.values_mut().for_each(|(_, text)| *text = "a pier".into()), &[], &[], "complete"),
    ];
    let host = Host::start().await;
    for (row, set, of_two_terms, of_one_term, outcome) in rows {
        let mut held = Held::new();
        set(&mut held);
        let answer = host.ask(&Service::start(held), "ada").await;
        let expected = host.answer(of_two_terms, of_one_term, outcome);
        assert_eq!(answer, expected, "{row}");
    }
}

#[test]
fn a_service_address_that_is_none_is_a_usage_error() {
    let mut command = Command::new(example());
    command.args(["harbor", "ada", "ws-alpha", QUERY, "no-gateway"]);
    let (code, printed, _) = ended(command);
    assert_eq!((code, printed), (2, vec![]));
}
