//! A host's question over the memory and over a service of its own, as the example `live_question` of the conformance crate
//! asks it: on the fixture daemon, with the built gateway, against a service that a test holds in its own process. No clock
//! orders anything here, since the service changes behind an answer that it wrote and takes no request meanwhile.
//!
//! The query has three terms. An answer's order is worked by hand from the gateway's rule: more terms first, then a memory
//! ahead of a record, then the newer memory and the lower key of two records. The texts and keys that a test looks for
//! hold the word `harbor` and no character that JSON escapes.

use std::collections::BTreeMap;
use std::io::{BufRead as _, BufReader, Write as _};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{SystemTime, UNIX_EPOCH};

use portable_gateway::SeedStanding;
use serde_json::{Value, json};

use super::label::put;
use super::own::{note, state};
use super::resumed_task::{ended, is_of_the_log};
use super::{ALPHA_ROOT, Daemon, MAX_REVISION, insert_decision};
use crate::support::cargo_build::example_of;
use crate::support::data_files::scan;

const PACKAGE: [&str; 2] = ["-p", "portable-conformance"];
const QUERY: &str = "harbor lantern quay";
const NIGHT: &str = "harbor lantern quay at night";
const NIGHT_KEY: &str = "mem_0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a0a";
const BENS: &str = "harbor lantern quay for ben";
const OVER_BOUND: &str = "live_question: the service's answer is over 1024 records or 8 MiB";
const OTHER: &str = r#"{"given":{"key":"harbor-tide","revision":2,"text":"harbor quay buoy"}}"#;
const TIDE: &str = "harbor-tide";
const TURNED: &str = "harbor tide has turned";
const BUOY: &str = "harbor-buoy";
const CRANE: &str = "harbor-crane";

type Change = fn(&mut Held);

/// The records shown of two terms and of one at the ranking, and the service's word: `over` is `unavailable`, its bound said.
type Shown<'a> = (&'a [Value], &'a [Value], &'a str);

/// What the service holds and what befalls it.
#[derive(Default)]
struct Held {
    records: BTreeMap<String, (u64, String)>,
    /// The keys that each person may read. One who has no entry is denied.
    readers: BTreeMap<&'static str, Vec<&'static str>>,
    part: bool,
    /// The request behind which it closes the connection with no line.
    closes_at: Option<&'static str>,
    /// A line that it gives in place of its answer to the request of this name.
    raw: Option<(&'static str, &'static str)>,
    /// A change that it makes once, behind its answer to the request of this name.
    change: Option<(&'static str, Change)>,
    log: String,
}

impl Held {
    fn new() -> Self {
        let mut held = Self::default();
        held.put(TIDE, 3, "harbor lantern tide");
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
        let [person, key] = ["person", "key"].map(|of| asked[of].as_str().unwrap_or("-"));
        held.log += &format!("{ask} {person} {key};");
        if held.closes_at == Some(ask) {
            continue;
        }
        let answer = match held.raw {
            Some((behind, raw)) if behind == ask => raw.to_owned(),
            _ => held.answer(ask, &asked).to_string(),
        };
        let _ = writeln!(stream.get_mut(), "{answer}");
        if let Some((_, change)) = held.change.take_if(|(behind, _)| *behind == ask) {
            change(&mut held);
        }
    }
}

struct Host {
    daemon: Daemon,
    program: PathBuf,
    night: [Value; 1],
    last: [Value; 1],
    of_ben: [Value; 1],
    scan_bound: &'static str,
}

impl Host {
    async fn start() -> Self {
        let daemon = Daemon::start().await;
        let last = put(&daemon, "ws-alpha", "last", "harbor").await.object_id;
        daemon.verified(&last, NIGHT_KEY, NIGHT);
        let own = note("own", BENS, "ben");
        let own = state(&daemon, "ben", &own, SeedStanding::Own).await;
        let memory = |key: &str, text| json!({"source": "memory", "key": key, "revision": 1, "told": "content", "text": text, "label": "inferred"});
        let mut night = memory(NIGHT_KEY, NIGHT);
        night.as_object_mut().expect("a memory").remove("label");
        Self {
            daemon,
            program: example_of(&PACKAGE, "live_question"),
            night: [night],
            last: [memory(&last, "harbor")],
            of_ben: [memory(&own.expect("ben's note").object_id, BENS)],
            scan_bound: "1000",
        }
    }

    /// The line printed for `person` and what is `said` beside the log, less the fetch's time, which lies within the run.
    /// The example runs in the data root, which is its temporary directory too, so the scan reads what it writes there.
    async fn ask(&self, service: &Service, person: &str) -> Value {
        self.daemon.await_live_connections(1).await;
        let root = self.daemon.fixture.root();
        let mut command = Command::new(&self.program);
        command
            .args([&service.address.to_string(), person, "ws-alpha", QUERY])
            .args([env!("CARGO_BIN_EXE_eidnara-host"), "gateway"])
            .args(["--scan-bound", self.scan_bound])
            .env_clear()
            .envs([("XDG_DATA_HOME", root), ("TMPDIR", root)])
            .current_dir(root);
        let now = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let before = now().as_millis() as u64;
        let (code, mut printed, mut said) = ended(command);
        assert_eq!((code, printed.len()), (0, 1), "{said:?}");
        assert!(!said.concat().contains("harbor"), "{said:?}");
        said.retain(|line| !is_of_the_log(line));
        let mut line = printed.remove(0);
        line["said"] = json!(said);
        let report = line["sources"][1].as_object_mut().expect("two reports");
        let fetched = report.remove("fetched_at_ms").map(|at| at.as_u64());
        let searched = ["complete", "partial"].contains(&report["outcome"].as_str().unwrap());
        assert_eq!(fetched.is_some(), searched, "{line}");
        let run = Some(before)..=Some(now().as_millis() as u64);
        assert!(fetched.is_none_or(|at| run.contains(&at)), "{fetched:?}");
        line
    }

    async fn check(&self, service: &Service, person: &str, (two, one, outcome): Shown<'_>) {
        let own = &self.of_ben[..usize::from(person == "ben")];
        let results = [own, &self.night, two, &self.last, one].concat();
        let over = outcome == "over";
        let outcome = if over { "unavailable" } else { outcome };
        let said = if over { vec![OVER_BOUND] } else { vec![] };
        let expected = json!({"said": said, "results": results, "sources": [
            {"source": "memory", "outcome": "complete", "freshness": "current"},
            {"source": "host_records", "outcome": outcome},
        ]});
        assert_eq!(self.ask(service, person).await, expected);
    }

    async fn check_rows<const N: usize>(&self, rows: [(&str, Change, Shown<'_>, usize); N]) {
        for (row, set, shown, asked) in rows {
            println!("{row}");
            let mut held = Held::new();
            set(&mut held);
            let service = Service::start(held);
            self.check(&service, "ada", shown).await;
            assert_eq!(service.held().log.matches(';').count(), asked);
        }
    }
}

fn content(key: &str) -> Value {
    let (revision, text) = &Held::new().records[key];
    shown(key, *revision, "content", text)
}

fn shown(key: &str, revision: u64, told: &str, text: &str) -> Value {
    json!({"source": "host_records", "key": key, "revision": revision, "told": told, "text": text})
}

/// A key or a text of `bytes` bytes, which holds one term of the query.
fn long(bytes: usize) -> &'static str {
    "harbor ".repeat(bytes / 7 + 1)[..bytes].to_owned().leak()
}

#[tokio::test]
async fn behind_a_change_of_the_service_no_old_text_is_shown_and_nothing_to_one_whose_access_ended()
{
    let host = Host::start().await;
    let service = Service::start(Held::new());
    let two = [BUOY, TIDE].map(content);
    let crane = [content(CRANE)];
    let of_ada = (&two[..], &crane[..], "complete");
    host.check(&service, "ada", of_ada).await;
    let of_ben = (&two[1..], &[][..], "complete");
    host.check(&service, "ben", of_ben).await;
    {
        let mut held = service.held();
        let asked = "access ben -;records ben -;record ben harbor-tide;";
        assert!(held.log.ends_with(asked), "{}", held.log);
        held.put(TIDE, 4, TURNED);
        held.records.remove(BUOY);
        held.readers.remove("ben");
        held.log.clear();
    }
    let one = [content(CRANE), shown(TIDE, 4, "content", TURNED)];
    host.check(&service, "ada", (&[], &one, "complete")).await;
    host.check(&service, "ben", (&[], &[], "denied")).await;
    let of_ada = "access ada -;records ada -;record ada harbor-crane;record ada harbor-tide;";
    assert_eq!(service.held().log, format!("{of_ada}access ben -;"));

    let root = host.daemon.fixture.root();
    assert_ne!(scan(root, NIGHT, &[]), [""; 0]);
    let records = Held::new().records.into_iter();
    let of_the_service = records.flat_map(|(key, (_, text))| [key, text]);
    for value in of_the_service.chain([TURNED.to_owned()]) {
        assert_eq!(scan(root, &value, &[]), [""; 0], "{value}");
    }
}

#[tokio::test]
async fn a_change_between_the_ranking_and_the_second_reading_shows_no_ranked_text() {
    let buoy = shown(BUOY, 3, "changed", "harbor quay buoy");
    let changed = [buoy, shown(TIDE, 2, "changed", TURNED)];
    let [buoy, crane] = [BUOY, CRANE].map(|key| [content(key)]);
    #[rustfmt::skip]
    let rows: [(&str, Change, Shown<'_>, usize); 5] = [
        ("changed", |held| held.change = Some(("records", |held| { held.put(BUOY, 3, "harbor quay buoy"); held.put(TIDE, 2, TURNED); })), (&changed, &crane, "complete"), 5),
        ("gone", |held| held.change = Some(("records", |held| drop(held.records.remove(TIDE)))), (&buoy, &crane, "complete"), 5),
        ("ended ahead of the fetch", |held| held.change = Some(("access", |held| held.readers.clear())), (&[], &[], "denied"), 2),
        ("ended behind the fetch", |held| held.change = Some(("records", |held| held.readers.clear())), (&[], &[], "denied"), 3),
        ("ended behind a second reading", |held| held.change = Some(("record", |held| held.readers.clear())), (&[], &[], "denied"), 4),
    ];
    Host::start().await.check_rows(rows).await;
}

#[tokio::test]
async fn no_answer_a_part_and_no_match_are_told_apart_beside_the_same_memories() {
    let two = [BUOY, TIDE].map(content);
    let crane = [content(CRANE)];
    let edge = [shown(long(512), MAX_REVISION, "content", long(4096))];
    let unavailable: Shown<'_> = (&[], &[], "unavailable");
    #[rustfmt::skip]
    let rows: [(&str, Change, Shown<'_>, usize); 12] = [
        ("no line at access", |held| held.closes_at = Some("access"), unavailable, 1),
        ("no line at records", |held| held.closes_at = Some("records"), unavailable, 2),
        ("no line at the second record", |held| held.change = Some(("record", |held| held.closes_at = Some("record"))), unavailable, 4),
        ("a record of another key", |held| held.raw = Some(("record", OTHER)), unavailable, 3),
        ("a part", |held| held.part = true, (&two, &crane, "partial"), 5),
        ("records that are no candidates", |held| {
            held.put(CRANE, 5, long(4097));
            held.put(BUOY, 1 << 53, "harbor quay buoy");
            for key in ["", long(513)] { held.put(key, 1, "harbor"); }
            held.readers.insert("ada", vec![TIDE, BUOY, CRANE, "", long(513), TIDE]);
        }, (&two[1..], &[], "partial"), 3),
        ("a record at each bound", |held| {
            held.put(long(512), MAX_REVISION, long(4096));
            held.readers.insert("ada", vec![long(512)]);
        }, (&[], &edge, "complete"), 3),
        ("a record too many", |held| drop(held.readers.insert("ada", vec![TIDE; 1025])), (&[], &[], "over"), 2),
        ("a line too long", |held| held.put(CRANE, 5, &"harbor ".repeat(1_200_000)), (&[], &[], "over"), 2),
        ("an answer to both bounds", |held| { held.put(CRANE, 5, &"harbor ".repeat(1_180_000)); held.readers.insert("ada", [vec![TIDE; 1023], vec![CRANE]].concat()); }, (&two[1..], &[], "partial"), 3),
        ("no match", |held| held.records.values_mut().for_each(|(_, text)| *text = "a pier".into()), (&[], &[], "complete"), 2),
        ("no record", |held| held.records.clear(), (&[], &[], "complete"), 2),
    ];
    let mut host = Host::start().await;
    host.check_rows(rows).await;
    host.scan_bound = "1";
    let answer = host.ask(&Service::start(Held::new()), "ada").await;
    let of_memory = json!({"source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"});
    assert_eq!(answer["sources"][0], of_memory);
}

/// Of 34 memories and her two best records the Find's one list holds 32, so the records take the places of two memories.
/// Her third record holds one term, as the memories at the cut do, falls behind it and moves no word of the report.
#[tokio::test]
async fn an_access_that_ends_leaves_no_gap_where_its_records_displaced_memories() {
    let host = Host::start().await;
    let memory = |at| insert_decision(&format!("mem_{at:032x}"), "harbor", json!({}));
    let (root, more) = (Path::new(ALPHA_ROOT), (0..32).map(memory).collect());
    host.daemon.commit(root, "more", more).await;
    let service = Service::start(Held::new());
    let memories = |answer: &Value| {
        let results = answer["results"].as_array().expect("results").iter();
        results.filter(|shown| shown["source"] == "memory").count()
    };
    let full = host.ask(&service, "ada").await;
    assert_eq!(memories(&full), 30);
    let shown = &full["results"];
    assert_eq!([&shown[1], &shown[2]], [&content(BUOY), &content(TIDE)]);
    assert!(!full.to_string().contains(CRANE), "{full}");
    assert_eq!(full["sources"][1]["outcome"], "complete");
    service.held().change = Some(("record", |held| held.readers.clear()));
    let ended = host.ask(&service, "ada").await;
    assert_eq!(memories(&ended), 32);
    assert_eq!(ended, host.ask(&service, "ada").await);
    let silent = Service::start(Held::new());
    silent.held().change = Some(("record", |held| held.closes_at = Some("record")));
    let ended = host.ask(&silent, "ada").await;
    assert_eq!(memories(&ended), 32);
    assert_eq!(ended["sources"][1]["outcome"], "unavailable");
}

/// Of 34 memories and her two best records the Find's one list holds 32, so the records take the places of two memories.
/// Where one of the two records is gone at the second reading, the line is the one of a service that never held that
/// record for her: a record that she may no longer read takes no place from a memory that she may read, and the count
/// of the line does not tell of it. An example that leaves the record out and puts nothing in its place prints 31.
#[tokio::test]
async fn a_record_that_is_gone_at_the_second_reading_leaves_no_gap_where_it_displaced_a_memory() {
    let host = Host::start().await;
    let memory = |at| insert_decision(&format!("mem_{at:032x}"), "harbor", json!({}));
    let (root, more) = (Path::new(ALPHA_ROOT), (0..32).map(memory).collect());
    host.daemon.commit(root, "more", more).await;
    let service = Service::start(Held::new());
    service.held().change = Some(("records", |held| drop(held.records.remove(TIDE))));
    let gone = host.ask(&service, "ada").await;
    let never = host.ask(&service, "ada").await;
    assert_eq!(never["results"].as_array().map(Vec::len), Some(32));
    assert_eq!(gone["results"].as_array().map(Vec::len), Some(32), "{gone}");
    assert_eq!(gone["results"], never["results"]);
    assert_eq!(gone["sources"], never["sources"]);
}

/// Ahead of four records stand 31 memories, so the list of 32 holds one record, the one of the lowest key. A service
/// that gives none of them at the second reading loses one to each of the four Finds, and the word of each source is
/// `partial`: the example cannot know what stood behind the cut. In the second row the records hold two terms and
/// one memory holds one, so it stands behind them all: it is the 32nd memory, and no line holds it.
#[tokio::test]
async fn a_record_that_the_fourth_find_still_loses_leaves_partial_for_each_source() {
    for (text, more, last) in [("harbor", 29, true), ("harbor quay", 30, false)] {
        let host = Host::start().await;
        let memory = |at| insert_decision(&format!("mem_{at:032x}"), text, json!({}));
        let (root, more) = (Path::new(ALPHA_ROOT), (0..more).map(memory).collect());
        host.daemon.commit(root, "more", more).await;
        let mut held = Held::new();
        let keys = ["harbor-a", "harbor-b", "harbor-c", "harbor-d"];
        keys.iter().for_each(|key| held.put(key, 1, text));
        held.readers.insert("ada", keys.to_vec());
        held.raw = Some(("record", r#"{"given":null}"#));
        let service = Service::start(held);
        let line = host.ask(&service, "ada").await;
        let shown = line["results"].as_array().expect("results");
        assert_eq!(shown.len(), 31, "{line}");
        assert_eq!(shown.contains(&host.last[0]), last, "{line}");
        let words = [0, 1].map(|of| line["sources"][of]["outcome"].as_str());
        assert_eq!(words, [Some("partial"); 2], "{line}");
        let asked = "access ada -;records ada -;record ada harbor-a;record ada harbor-b;record ada harbor-c;record ada harbor-d;";
        assert_eq!(service.held().log, asked);
    }
}

#[test]
fn a_usage_error_ends_with_2_and_a_gateway_that_does_not_start_with_1() {
    let program = example_of(&PACKAGE, "live_question");
    for (address, status) in [("harbor", 2), ("127.0.0.1:0", 1)] {
        let mut command = Command::new(&program);
        command.args([address, "ada", "ws-alpha", QUERY, "/dev/null/no-gateway"]);
        let (code, printed, said) = ended(command);
        assert_eq!((code, printed, said.len()), (status, vec![], 1));
        let did_not_start = said[0] == "live_question: the gateway did not start";
        assert_eq!(did_not_start, status == 1, "{said:?}");
    }
}

/// What no other test here has the gateway answer, from a shell that says each request line on standard error and gives it
/// the next of its arguments: a row's change of the service, whether the Bind lists candidates, the answers behind the
/// Bind's, the line printed or the phrase said, the count of the service's requests, and the gateway's requests behind the
/// Bind. The first answer's inner line feed comes in one write and its end in another, so an example that takes a line for
/// ended where a read ends goes on to `records`. In the fourth row an example that trusts the gateway asks a service that
/// gave no answer again, and prints its record.
#[test]
fn behind_a_scripted_gateway_each_answer_out_of_the_ordinary_has_its_end() {
    let serve = r#"while read -r l; do printf '%s\n' "$l" >&2; [ $# -gt 0 ] || exit 0; printf '%s\n' "$1"; shift; done"#;
    let ranked = |source, key| json!({"source": source, "key": key, "revision": 1});
    let found = |results: &[Value], sources| json!({"results": results, "sources": sources});
    let changed = |key, at: u64| json!({"outcome": "changed", "key": key, "revision": at});
    let memory = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    let with = |outcome| json!([memory, {"source": "host_records", "outcome": outcome}]);
    let denies: Change = |held| held.readers.clear();
    let find = |sources: &[&str]| json!({"find": {"request_id": "c2", "handle": "h", "query": QUERY, "sources": sources, "limit": 32, "deadline_ms": 5000}});
    let read = |id: u8, key, at: u64| json!({"read": {"request_id": format!("c{id}"), "handle": "h", "source": "memory", "key": key, "revision": at, "deadline_ms": 5000}});
    let candidate = |key: &&str| {
        let (revision, text) = &Held::new().records[*key];
        json!({"source": "host_records", "key": key, "revision": revision, "fields": [text]})
    };
    let (alone, both) = (find(&["memory"]), find(&["memory", "host_records"]));
    let mut sent = both.clone();
    sent["find"]["candidates"] = Held::new().readers["ada"].iter().map(candidate).collect();
    let unread = "the Read was not served; see the gateway's log";
    #[rustfmt::skip]
    let (searched, cut, partial, content, followed, labelled, bind) = (
        json!([memory, {"source": "host_records", "outcome": "complete", "freshness": "current"}]),
        json!([memory, {"source": "host_records", "outcome": "partial", "gap": "deadline", "freshness": "current"}]),
        json!([{"source": "memory", "outcome": "partial", "gap": "later", "freshness": "current"}]),
        json!({"outcome": "content", "revision": 4, "content": {"category": "FACT", "summary": "harbor", "rationale": ""},
            "provenance": {"source_kind": "assistant", "lineage": "l", "scope": "workspace", "label": "outdated"}}),
        json!({"source": "memory", "key": "m", "revision": 4, "told": "changed", "text": "harbor", "label": "outdated"}),
        json!({"source": "memory", "key": "l", "revision": 1, "label": "inferred"}),
        json!({"bind": {"request_id": "c1", "versions": [2], "workspace": "ws-quay", "principal": "ada", "host_session": "live-question",
            "sources": ["memory", "host_records"], "operations": ["find", "read"]}}),
    );
    let one = found(&[ranked("memory", "k")], json!([memory]));
    let two = found(&[ranked("memory", "k"), labelled], json!([memory]));
    // A list that the gateway cut at its scan bound, and the Find that follows it without the record that is gone.
    let bound = json!([{"source": "memory", "outcome": "partial", "gap": "scan_bound", "freshness": "current"}, searched[1]]);
    let mut fewer = sent.clone();
    fewer["find"]["candidates"] = [BUOY, CRANE].iter().map(candidate).collect();
    let at_one = |mut of: Value| {
        of["revision"] = json!(1);
        of
    };
    // A list of 32 memories whose first is gone at the second reading: its answers, and the requests of such lists, each
    // from the id of its Find.
    let keys: Vec<String> = (0..32).map(|at| format!("k{at}")).collect();
    let full: Vec<_> = keys
        .iter()
        .map(|key| json!({"source": "memory", "key": key, "revision": 4}))
        .collect();
    let round = |sources: &Value| {
        let gone = vec![found(&full, sources.clone()), json!({"outcome": "missing"})];
        [gone, vec![content.clone(); 31]].concat()
    };
    let sends = |find: &Value, firsts: &[u8]| {
        let round = |first: &u8| {
            let mut find = find.clone();
            find["find"]["request_id"] = json!(format!("c{first}"));
            let reads =
                (0..32).map(|key| read(first + 1 + key, keys[usize::from(key)].as_str(), 4));
            [vec![find], reads.collect()].concat()
        };
        firsts.iter().flat_map(round).collect::<Vec<_>>()
    };
    let left: Vec<_> = keys[1..].iter().map(|key| json!({"source": "memory", "key": key, "revision": 4, "told": "content", "text": "harbor", "label": "outdated"})).collect();
    type End = Result<Value, &'static str>;
    type Row = (&'static str, Change, bool, [Vec<Value>; 2], End, usize);
    #[rustfmt::skip]
    let rows: [Row; 17] = [
        ("a line feed inside an answer", |held| held.raw = Some(("access", "{\"given\":\nnull}")), true, [vec![found(&[], with("unavailable"))], vec![both.clone()]], Ok(found(&[], with("unavailable"))), 1),
        ("no candidates taken and none sent", denies, false, [vec![found(&[], json!([memory]))], vec![alone.clone()]], Ok(found(&[], with("denied"))), 1),
        ("no candidates taken and some to send", |_| {}, false, [vec![], vec![]], Err("the gateway takes no candidates"), 2),
        ("a record behind a Find with none", |held| held.closes_at = Some("records"), true, [vec![found(&[ranked("host_records", BUOY)], searched.clone())], vec![both.clone()]], Err("the Find was not served; see the gateway's log"), 2),
        ("records that were not searched", |_| {}, true, [vec![found(&[], with("unavailable"))], vec![sent.clone()]], Ok(found(&[], with("unavailable"))), 2),
        ("records that were searched in part", |_| {}, true, [vec![found(&[], cut.clone())], vec![sent.clone()]], Ok(found(&[], cut.clone())), 2),
        ("a list of 31 beside a partial report whose record is gone", |held| held.change = Some(("records", |held| drop(held.records.remove(TIDE)))), true, [[vec![found(&[&full[..30], &[ranked("host_records", TIDE)][..]].concat(), bound)], vec![content.clone(); 30], vec![found(&[], cut.clone())]].concat(), [&sends(&sent, &[2])[..31], &sends(&fewer, &[33])[..1]].concat()], Ok(found(&[], cut)), 3),
        ("a gap of a later build", denies, true, [vec![found(&[], partial)], vec![alone.clone()]], Ok(found(&[], json!([{"source": "memory", "outcome": "partial"}, {"source": "host_records", "outcome": "denied"}]))), 1),
        ("a Find with no answer", denies, true, [vec![], vec![alone.clone()]], Err("the Find was not served; see the gateway's log"), 1),
        ("a Read with no answer", denies, true, [vec![one.clone()], vec![alone.clone(), read(3, "k", 1)]], Err(unread), 1),
        ("a Read that is not served", denies, true, [vec![one.clone(), json!({"outcome": "unavailable"})], vec![alone.clone(), read(3, "k", 1)]], Err(unread), 1),
        ("a memory gone and one changed", denies, true, [vec![two, json!({"outcome": "missing"}), changed("n", 2), changed("l", 3), changed("m", 4), content.clone()], vec![alone.clone(), read(3, "k", 1), read(4, "l", 1), read(5, "n", 2), read(6, "l", 3), read(7, "m", 4)]], Ok(found(std::slice::from_ref(&followed), with("denied"))), 1),
        ("a memory changed by its key alone, and back to a pair", denies, true, [vec![found(&[ranked("memory", "l")], json!([memory])), changed("n", 1), changed("l", 1), changed("m", 1), at_one(content.clone())], vec![alone.clone(), read(3, "l", 1), read(4, "n", 1), read(5, "l", 1), read(6, "m", 1)]], Ok(found(&[at_one(followed)], with("denied"))), 1),
        ("a memory gone at each of four Finds", |_| {}, true, [vec![round(&searched); 4].concat(), sends(&sent, &[2, 35, 68, 101])], Ok(found(&left, json!([{"source": "memory", "outcome": "partial"}, {"source": "host_records", "outcome": "partial", "fetched_at_ms": true}]))), 2),
        ("an access that ends behind the second Find", |held| held.closes_at = Some("record"), true, [[round(&searched), vec![found(&[ranked("host_records", BUOY)], searched.clone())], vec![round(&with("unavailable")); 2].concat()].concat(), [sends(&sent, &[2, 35])[..34].to_vec(), sends(&both, &[36, 69])].concat()], Ok(found(&left, json!([{"source": "memory", "outcome": "partial"}, {"source": "host_records", "outcome": "unavailable"}]))), 3),
        ("an access that ends behind the fourth Find", |held| held.closes_at = Some("record"), true, [[vec![round(&searched); 3].concat(), vec![found(&[ranked("host_records", BUOY)], searched)]].concat(), sends(&sent, &[2, 35, 68, 101])[..100].to_vec()], Err("the service closed behind the fourth Find"), 3),
        ("a memory changed at every Read", denies, true, [vec![one, changed("l", 2), changed("k", 3), changed("l", 4), changed("k", 5), content], vec![alone, read(3, "k", 1), read(4, "l", 2), read(5, "k", 3), read(6, "l", 4)]], Err(unread), 1),
    ];
    let program = example_of(&PACKAGE, "live_question");
    for (row, set, takes, [mut answers, sent], expected, asked) in rows {
        let mut held = Held::new();
        set(&mut held);
        let service = Service::start(held);
        answers.insert(0, json!({"version": 2, "handle": "h", "scope": {"workspace": "ws-quay", "principal": "ada"}, "capabilities": [
            {"source": "memory", "operations": ["find", "read"]}, {"source": "host_records", "operations": ["find"], "candidates": takes},
        ]}));
        let mut command = Command::new(&program);
        command.args([&service.address.to_string(), "ada", "ws-quay", QUERY]);
        command.args(["sh", "-c", serve, "sh"]);
        for (at, mut answer) in answers.into_iter().enumerate() {
            answer["request_id"] = json!(format!("c{}", at + 1));
            command.arg(answer.to_string());
        }
        let expected = match expected {
            Ok(line) => (0, vec![line], vec![]),
            Err(phrase) => (1, vec![], vec![format!("live_question: {phrase}")]),
        };
        let (code, mut printed, said) = ended(command);
        // The host's own word holds the time of its fetch, which the tests of a real gateway hold within the run. Here
        // a row holds in its place whether it is a time.
        for line in &mut printed {
            if let Some(at) = line["sources"][1].get_mut("fetched_at_ms") {
                *at = json!(at.is_u64());
            }
        }
        let (requests, said): (Vec<_>, _) =
            said.into_iter().partition(|line| line.starts_with('{'));
        assert_eq!((code, printed, said), expected, "{row}");
        let request = |line: &String| serde_json::from_str::<Value>(line).expect("JSON");
        let requests: Vec<_> = requests.iter().map(request).collect();
        assert_eq!(requests, [vec![bind.clone()], sent].concat(), "{row}");
        assert_eq!(service.held().log.matches(';').count(), asked, "{row}");
    }
}
