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
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use portable_gateway::SeedStanding;
use serde_json::{Value, json};

use super::label::put;
use super::own::{note, state};
use super::resumed_task::{ended, is_of_the_log};
use super::{ALPHA_ROOT, Daemon, insert_decision};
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
    /// When a change that asks for it was made, in Unix milliseconds.
    turned_at: u64,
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

fn unix_ms() -> u64 {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    now.as_millis() as u64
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
    async fn ask(&self, service: &Service, person: &str) -> Value {
        self.daemon.await_live_connections(1).await;
        let mut command = Command::new(&self.program);
        command
            .args([&service.address.to_string(), person, "ws-alpha", QUERY])
            .args([env!("CARGO_BIN_EXE_eidnara-host"), "gateway"])
            .args(["--scan-bound", self.scan_bound])
            .env_clear()
            .env("XDG_DATA_HOME", self.daemon.fixture.root());
        let before = unix_ms();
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
        let run = Some(before)..=Some(unix_ms());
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
    let unavailable: Shown<'_> = (&[], &[], "unavailable");
    #[rustfmt::skip]
    let rows: [(&str, Change, Shown<'_>, usize); 11] = [
        ("no line at access", |held| held.closes_at = Some("access"), unavailable, 1),
        ("no line at records", |held| held.closes_at = Some("records"), unavailable, 2),
        ("no line at the second record", |held| held.change = Some(("record", |held| held.closes_at = Some("record"))), unavailable, 4),
        ("a record of another key", |held| held.raw = Some(("record", OTHER)), unavailable, 3),
        ("a part", |held| held.part = true, (&two, &crane, "partial"), 5),
        ("records that are no candidates", |held| {
            held.put(CRANE, 5, &"harbor ".repeat(586));
            held.put(BUOY, 1 << 53, "harbor quay buoy");
            held.put("", 1, "harbor");
            held.readers.insert("ada", vec![TIDE, BUOY, CRANE, "", TIDE]);
        }, (&two[1..], &[], "partial"), 3),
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
/// The row `gone` with this full list: a record that is gone held a memory's place, so the records are asked for anew and
/// the Find is sent again without it. Where all are gone behind the fetch, the memories fill the list. Where the service
/// lists each record again that it calls gone, one is gone at each of three Finds, the third list lacks a memory and the
/// word is `partial`. Rejects an example that leaves the place empty under `complete`, one that asks a fourth time, and one
/// that stops at the second.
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
    let gone = Service::start(Held::new());
    gone.held().change = Some(("records", |held| drop(held.records.remove(TIDE))));
    let whole = host.ask(&gone, "ada").await;
    assert_eq!(memories(&whole), 31);
    assert_eq!(whole["results"][1], content(BUOY));
    assert_eq!(whole["sources"][1]["outcome"], "complete");
    assert_eq!(gone.held().log.matches(';').count(), 7);
    // With two terms the third record stands in the list too.
    let empties: Change = |held| held.change = Some(("records", |held| held.records.clear()));
    let lists_on: Change = |held| held.raw = Some(("record", r#"{"given":null}"#));
    for (set, kept, outcome, asked) in [(empties, 32, "complete", 5), (lists_on, 31, "partial", 9)]
    {
        let mut held = Held::new();
        held.put(CRANE, 5, "harbor quay crane");
        set(&mut held);
        let service = Service::start(held);
        let answer = host.ask(&service, "ada").await;
        let shown = answer["results"].as_array().expect("results").len();
        assert_eq!((memories(&answer), shown), (kept, kept), "{outcome}");
        assert_eq!(answer["sources"][1]["outcome"], outcome);
        assert_eq!(service.held().log.matches(';').count(), asked, "{outcome}");
    }
}

/// Her access to two of three records ends behind the first list, and the third has another text.
fn narrows(held: &mut Held) {
    std::thread::sleep(Duration::from_millis(2));
    held.turned_at = unix_ms();
    held.readers.insert("ada", vec![BUOY]);
    held.put(BUOY, 3, "harbor buoy anew");
}

/// The first record goes behind the list, and `then` befalls the service behind the word that it is gone.
fn loses_one(held: &mut Held, then: Change) {
    held.records.remove(TIDE);
    held.change = Some(("record", then));
}

/// A scripted gateway ranks a record that is gone ahead of 31 memories, so the Find is sent again. The candidates of both
/// Finds are read from the gateway's own input: the second one holds what the service gives her then, without the record
/// that was gone, also where the service lists it again, and none where she is denied or the service gives no usable
/// answer. In the last row the gateway ranks the gone record again that it was not sent, and the third Find is the last one.
/// Rejects an example that sends what it holds of the first list or its time, one that sends the gone record again, one
/// that takes the second list without the first one's checks, and one that counts the gone records and not its Finds.
#[test]
fn a_find_sent_again_holds_what_the_service_gives_her_then_and_no_record_that_was_gone() {
    let serve = r#"while read -r l; do printf '%s\n' "$l" >> "$0"; [ $# -gt 0 ] || exit 0; printf '%s\n' "$1"; shift; done"#;
    let report = |source, outcome| json!({"source": source, "outcome": outcome});
    let searched =
        |source| json!({"source": source, "outcome": "complete", "freshness": "current"});
    let (memory, records) = (searched("memory"), searched("host_records"));
    let silent = report("host_records", "unavailable");
    let mut full = vec![json!({"source": "host_records", "key": TIDE, "revision": 3})];
    full.extend(
        (0..31).map(|at| json!({"source": "memory", "key": format!("m{at}"), "revision": 1})),
    );
    let candidate = |key: &str, revision, text: &str| json!({"source": "host_records", "key": key, "revision": revision, "fields": [text]});
    let (buoy, crane) = (
        candidate(BUOY, 2, "harbor quay buoy"),
        candidate(CRANE, 5, "harbor crane"),
    );
    type Row<'a> = (&'a str, Change, Value, Vec<&'a Value>, &'a str, usize);
    #[rustfmt::skip]
    let rows: [Row<'_>; 6] = [
        ("narrowed", |held| held.change = Some(("records", narrows)), json!([candidate(BUOY, 3, "harbor buoy anew")]), vec![&memory, &records], "complete", 5),
        ("listed again", |held| held.raw = Some(("record", r#"{"given":null}"#)), json!([buoy, crane]), vec![&memory, &records], "partial", 5),
        ("denied", |held| held.change = Some(("records", |held| loses_one(held, |held| held.readers.clear()))), Value::Null, vec![&memory], "denied", 4),
        ("silent", |held| held.change = Some(("records", |held| loses_one(held, |held| held.closes_at = Some("access")))), Value::Null, vec![&memory, &silent], "unavailable", 4),
        ("over", |held| held.change = Some(("records", |held| loses_one(held, |held| drop(held.readers.insert("ada", vec![BUOY; 1025]))))), Value::Null, vec![&memory, &silent], "unavailable", 5),
        ("ranked again", |held| held.change = Some(("records", |held| drop(held.records.remove(TIDE)))), json!([buoy, crane]), vec![&memory, &records], "partial", 9),
    ];
    let program = example_of(&PACKAGE, "live_question");
    let scratch = tempfile::tempdir().expect("a scratch directory");
    for (row, set, candidates, reports, outcome, asked) in rows {
        let mut held = Held::new();
        set(&mut held);
        let service = Service::start(held);
        let requests = scratch.path().join(row);
        let mut command = Command::new(&program);
        command.args([&service.address.to_string(), "ada", "ws-alpha", QUERY]);
        command.args(["sh", "-c", serve]).arg(&requests);
        let ranks_again = row == "ranked again";
        let ranked = json!({"results": full, "sources": [memory, records]});
        let mut answers = vec![
            json!({"version": 2, "handle": "h", "scope": {"workspace": "ws-alpha", "principal": "ada"}, "capabilities": [
                {"source": "memory", "operations": ["find", "read"]}, {"source": "host_records", "operations": ["find"], "candidates": true},
            ]}),
            ranked.clone(),
        ];
        if ranks_again {
            answers.extend([ranked.clone(), ranked]);
            // The example reads each memory of its last list.
            answers.extend(vec![json!({"outcome": "missing"}); 31]);
        } else {
            answers.push(json!({"results": [], "sources": reports}));
        }
        for (at, mut answer) in answers.into_iter().enumerate() {
            answer["request_id"] = json!(format!("c{}", at + 1));
            command.arg(answer.to_string());
        }
        let (code, printed, said) = ended(command);
        let phrases = if row == "over" {
            vec![OVER_BOUND]
        } else {
            vec![]
        };
        assert_eq!(
            (code, said),
            (0, phrases.iter().map(|said| said.to_string()).collect()),
            "{row}"
        );
        let sent = std::fs::read_to_string(&requests).expect("the gateway's input");
        let sent: Vec<Value> = sent
            .lines()
            .map(|line| serde_json::from_str(line).expect("JSON"))
            .collect();
        let finds = sent.iter().filter(|line| line["find"].is_object()).count();
        assert_eq!(finds, if ranks_again { 3 } else { 2 }, "{row}");
        let [first, second] = [1, 2].map(|at| &sent[at]["find"]["candidates"]);
        let first = first.as_array().expect("candidates").iter();
        let first: Vec<&Value> = first.map(|candidate| &candidate["key"]).collect();
        assert_eq!(first, [TIDE, BUOY, CRANE], "{row}");
        assert_eq!(*second, candidates, "{row}");

        let of_service = &printed[0]["sources"][1];
        assert_eq!(of_service["outcome"], outcome, "{row}");
        let fetched_at = of_service["fetched_at_ms"].as_u64();
        assert!(
            fetched_at.is_none_or(|at| at >= service.held().turned_at),
            "{row}"
        );
        assert_eq!(service.held().log.matches(';').count(), asked, "{row}");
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

/// What no other test here has the gateway answer, from a shell that gives each request line the next of its arguments: a
/// row's change of the service, whether the Bind lists candidates, the answers behind the Bind's, the line printed or the
/// phrase said, and the count of requests. The first answer's inner line feed comes in one write and its end in another, so
/// an example that takes a line for ended where a read ends goes on to `records`. In the fourth row an example that trusts
/// the gateway asks a service that gave no answer again, and prints its record.
#[test]
fn behind_a_scripted_gateway_each_answer_out_of_the_ordinary_has_its_end() {
    let serve = r#"while read -r l; do [ $# -gt 0 ] || exit 0; printf '%s\n' "$1"; shift; done"#;
    let ranked = |source, key| json!({"source": source, "key": key, "revision": 1});
    let found = |results: &[Value], sources| json!({"results": results, "sources": sources});
    let changed = |key| json!({"outcome": "changed", "key": key, "revision": 1});
    let memory = json!({"source": "memory", "outcome": "complete", "freshness": "current"});
    let with = |outcome| json!([memory, {"source": "host_records", "outcome": outcome}]);
    let denies: Change = |held| held.readers.clear();
    let mut off = with("denied");
    off[0]["reaches_no_memory"] = json!(true);
    // The contract gives the member to no source that takes candidates.
    let unvouched = json!([memory, {"source": "host_records", "outcome": "complete", "freshness": "current", "reaches_no_memory": true}]);
    #[rustfmt::skip]
    let (searched, partial, content, read) = (
        json!([memory, {"source": "host_records", "outcome": "complete", "freshness": "current"}]),
        json!([{"source": "memory", "outcome": "partial", "gap": "later", "freshness": "current"}]),
        json!({"outcome": "content", "revision": 1, "content": {"category": "FACT", "summary": "harbor", "rationale": ""},
            "provenance": {"source_kind": "assistant", "lineage": "l", "scope": "workspace"}}),
        json!({"source": "memory", "key": "m", "revision": 1, "told": "changed", "text": "harbor"}),
    );
    type End = Result<Value, &'static str>;
    type Row = (&'static str, Change, bool, Vec<Value>, End, usize);
    #[rustfmt::skip]
    let rows: [Row; 10] = [
        ("records that the gateway says it did not reach", |_| {}, true, vec![found(&[], unvouched)], Ok(found(&[], with("unavailable"))), 2),
        ("a line feed inside an answer", |held| held.raw = Some(("access", "{\"given\":\nnull}")), true, vec![found(&[], with("unavailable"))], Ok(found(&[], with("unavailable"))), 1),
        ("no candidates taken and none sent", denies, false, vec![found(&[], json!([memory]))], Ok(found(&[], with("denied"))), 1),
        ("no candidates taken and some to send", |_| {}, false, vec![], Err("the gateway takes no candidates"), 2),
        ("a record behind a Find with none", |held| held.closes_at = Some("records"), true, vec![found(&[ranked("host_records", BUOY)], searched)], Err("the Find was not served; see the gateway's log"), 2),
        ("records that were not searched", |_| {}, true, vec![found(&[], with("unavailable"))], Ok(found(&[], with("unavailable"))), 2),
        ("a memory that was not searched", denies, true, vec![found(&[], json!([off[0]]))], Ok(found(&[], off)), 1),
        ("a gap of a later build", denies, true, vec![found(&[], partial)], Ok(found(&[], json!([{"source": "memory", "outcome": "partial"}, {"source": "host_records", "outcome": "denied"}]))), 1),
        ("a memory gone and one changed", denies, true, vec![found(&[ranked("memory", "k"), ranked("memory", "l")], json!([memory])), json!({"outcome": "missing"}), changed("n"), changed("l"), changed("m"), content.clone()], Ok(found(&[read], with("denied"))), 1),
        ("a memory changed at every Read", denies, true, vec![found(&[ranked("memory", "k")], json!([memory])), changed("l"), changed("k"), changed("l"), changed("k"), content], Err("the Read was not served; see the gateway's log"), 1),
    ];
    let program = example_of(&PACKAGE, "live_question");
    for (row, set, takes, mut answers, expected, asked) in rows {
        let mut held = Held::new();
        set(&mut held);
        let service = Service::start(held);
        answers.insert(0, json!({"version": 2, "handle": "h", "scope": {"workspace": "ws-alpha", "principal": "ada"}, "capabilities": [
            {"source": "memory", "operations": ["find", "read"]}, {"source": "host_records", "operations": ["find"], "candidates": takes},
        ]}));
        let mut command = Command::new(&program);
        command.args([&service.address.to_string(), "ada", "ws-alpha", QUERY]);
        command.args(["sh", "-c", serve, "sh"]);
        for (at, mut answer) in answers.into_iter().enumerate() {
            answer["request_id"] = json!(format!("c{}", at + 1));
            command.arg(answer.to_string());
        }
        let expected = match expected {
            Ok(line) => {
                let is_off = line["sources"][0]["reaches_no_memory"] == true;
                let said = is_off.then(|| "live_question: the memory could not be searched".into());
                (0, vec![line], said.into_iter().collect())
            }
            Err(phrase) => (1, vec![], vec![format!("live_question: {phrase}")]),
        };
        assert_eq!(ended(command), expected, "{row}");
        assert_eq!(service.held().log.matches(';').count(), asked, "{row}");
    }
}
