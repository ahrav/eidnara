//! A host's question over the memory and over a service of its own, as the example `live_question` of the conformance crate
//! asks it: on the fixture daemon, with the built gateway, against a service that a test holds in its own process. No clock
//! orders anything here, since the service changes behind an answer that it wrote and takes no request meanwhile, and a
//! memory goes ahead of an answer of the service for which the host waits.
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

use portable_gateway::{SeedMemory, SeedStanding, SeedStatement, Written, seed_as};
use serde_json::{Value, json};

use super::label::put;
use super::own::{note, state};
use super::resumed_task::{ended, is_of_the_log};
use super::{ALPHA_ROOT, Daemon, bind_request, insert_decision};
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
    /// What happens once ahead of its answer to a `record`, for which the host waits with the Reads behind it unsent.
    ahead: Option<Box<dyn FnOnce() + Send>>,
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
        if let Some(ahead) = held.ahead.take_if(|_| ask == "record") {
            ahead();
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

    async fn ask(&self, service: &Service, person: &str) -> Value {
        self.counted(service, person).await.0
    }

    /// The line printed for `person` and what is `said` beside the log, less the fetch's time, which lies within the run,
    /// and the counts of the Finds and of the Reads that the gateway's log tells of.
    async fn counted(&self, service: &Service, person: &str) -> (Value, [usize; 2]) {
        self.daemon.await_live_connections(1).await;
        let mut command = Command::new(&self.program);
        command
            .args([&service.address.to_string(), person, "ws-alpha", QUERY])
            .args([env!("CARGO_BIN_EXE_eidnara-host"), "gateway"])
            .args(["--scan-bound", self.scan_bound])
            .env_clear()
            .env("XDG_DATA_HOME", self.daemon.fixture.root());
        let now = || SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        let before = now().as_millis() as u64;
        let (code, mut printed, mut said) = ended(command);
        assert_eq!((code, printed.len()), (0, 1), "{said:?}");
        assert!(!said.concat().contains("harbor"), "{said:?}");
        let answered = |words: [&str; 3]| {
            let told = |line: &&String| {
                words
                    .iter()
                    .any(|word| line.contains(&format!("\"{word}\"")))
            };
            said.iter().filter(told).count()
        };
        let finds = answered(["complete", "partial", "unavailable"]);
        let counts = [finds, answered(["content", "changed", "missing"])];
        said.retain(|line| !is_of_the_log(line));
        let mut line = printed.remove(0);
        line["said"] = json!(said);
        let report = line["sources"][1].as_object_mut().expect("two reports");
        let fetched = report.remove("fetched_at_ms").map(|at| at.as_u64());
        let searched = ["complete", "partial"].contains(&report["outcome"].as_str().unwrap());
        assert_eq!(fetched.is_some(), searched, "{line}");
        let run = Some(before)..=Some(now().as_millis() as u64);
        assert!(fetched.is_none_or(|at| run.contains(&at)), "{fetched:?}");
        (line, counts)
    }

    /// Writes `count` shared memories of the one term, older than each that a test writes behind them.
    async fn fill(&self, count: usize) -> Vec<Written> {
        let id = |at| format!("mem_{count:02x}{at:030x}");
        let memory = |at| insert_decision(&id(at), "harbor", json!({}));
        let (root, more) = (Path::new(ALPHA_ROOT), (0..count).map(memory).collect());
        self.daemon
            .commit(root, &format!("more-{count}"), more)
            .await;
        let written = |at| Written {
            object_id: id(at),
            revision: 1,
        };
        (0..count).map(written).collect()
    }

    /// Retires each of `memories`, or corrects it to the text `to`, in the name of ada.
    fn befalls(
        &self,
        memories: Vec<Written>,
        standing: SeedStanding,
        to: Option<&'static str>,
    ) -> Box<dyn FnOnce() + Send> {
        let config = self.daemon.config();
        Box::new(move || {
            let bind = bind_request("s", &[1], "ws-alpha", "ada");
            let mut runtime = tokio::runtime::Builder::new_current_thread();
            let runtime = runtime.enable_all().build().expect("a runtime");
            for memory in &memories {
                let writer = "ada";
                let statement = match to {
                    None => SeedStatement::Retire { memory, writer },
                    Some(text) => SeedStatement::Correct {
                        predecessor: memory,
                        memory: SeedMemory::tool("DECISION", text),
                        writer,
                    },
                };
                let written = runtime.block_on(seed_as(&config, &bind, &statement, standing));
                written.expect("the memory changes");
            }
        })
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

/// What both sources report of a list that holds each match or that fills its 32 places.
fn complete() -> Value {
    json!([{"source": "memory", "outcome": "complete", "freshness": "current"}, {"source": "host_records", "outcome": "complete"}])
}

/// Of forty memories, one that stands in a full list and goes ahead of its Read costs one Find more, and the line is that
/// of a new question: a shared one that is retired, a private one, and a shared one corrected to a text that holds no term
/// of the query. Rejects an example that prints 31 results under `complete`, and one that shows the new text in the place
/// of a match.
#[tokio::test]
async fn a_memory_that_goes_from_a_full_list_ahead_of_its_read_costs_one_find_more() {
    let host = Host::start().await;
    host.fill(37).await;
    #[rustfmt::skip]
    let rows = [
        ("shared", SeedStanding::Unnamed, None, 30),
        ("private", SeedStanding::Own, None, 30),
        ("corrected", SeedStanding::Unnamed, Some("a pier"), 31),
    ];
    for (row, standing, to, reads) in rows {
        // The newest of one term stands directly behind her two records.
        let newest = state(&host.daemon, "ada", &note(row, "harbor", "ada"), standing).await;
        let newest = newest.expect("a memory");
        let (service, key) = (Service::start(Held::new()), newest.object_id.clone());
        service.held().ahead = Some(host.befalls(vec![newest], standing, to));
        let (line, counts) = host.counted(&service, "ada").await;
        assert_eq!(line["results"].as_array().map(Vec::len), Some(32), "{row}");
        assert_eq!(line["sources"], complete(), "{row}");
        assert!(!line.to_string().contains(&key), "{row}");
        assert_eq!(counts, [2, reads + 30], "{row}");
        assert_eq!(service.held().log.matches(';').count(), 6, "{row}");
        assert_eq!(
            host.counted(&service, "ada").await,
            (line, [1, 30]),
            "{row}"
        );
    }
}

/// A list of ten is not full: nine of it go, and what is left is each match that there is, so the line is `complete` behind
/// the one Find. Nine of her ten records that go from a full list cost one Find more, since the whole list is read ahead of
/// it. Rejects an example that asks again behind a list that held each match, and one that asks again at the first that is
/// gone, which ends its third Find with seven records to go.
#[tokio::test]
async fn nine_of_ten_that_go_leave_a_short_list_complete_and_cost_a_full_one_a_single_find() {
    let host = Host::start().await;
    let mut eight = host.fill(7).await;
    let last = host.last[0]["key"].as_str().expect("a key").to_owned();
    eight.push(Written {
        object_id: last,
        revision: 1,
    });
    let mut held = Held::new();
    held.records.retain(|key, _| key == TIDE);
    held.change = Some(("records", |held| held.records.clear()));
    held.ahead = Some(host.befalls(eight, SeedStanding::Unnamed, None));
    let short = Service::start(held);
    let expected = json!({"said": [], "results": host.night, "sources": complete()});
    let (line, counts) = host.counted(&short, "ada").await;
    assert_eq!((line, counts), (expected, [1, 9]));
    assert_eq!(short.held().log.matches(';').count(), 3);

    host.fill(40).await;
    let mut held = Held::new();
    let nine = ["a", "b", "c", "d", "e", "f", "g", "h", "i"];
    for key in nine {
        held.put(key, 1, "harbor quay");
    }
    held.readers
        .insert("ada", [&nine[..], &[TIDE][..]].concat());
    held.change = Some(("records", |held| held.records.retain(|key, _| key == TIDE)));
    let full = Service::start(held);
    let (line, counts) = host.counted(&full, "ada").await;
    assert_eq!(line["results"].as_array().map(Vec::len), Some(32));
    assert_eq!(line["results"][1], content(TIDE));
    assert_eq!((&line["sources"], counts), (&complete(), [2, 22 + 31]));
    assert_eq!(full.held().log.matches(';').count(), 13);
}

/// Of 34 memories and her two best records the Find's one list holds 32, so the records take the places of two memories.
/// Her third record holds one term, as the memories at the cut do, falls behind it and moves no word of the report.
/// The row `gone` with this full list: a record that is gone held a memory's place, so the Find is sent again without
/// it, and where all are gone once more, without them all. A record whose new text holds no term is sent as it is now and
/// is no result, and one that grew past a candidate's bound is not sent, so the word is the host's `partial`. Rejects an
/// example that leaves the place empty under `complete`, one that asks again with the text that was ranked, and one that
/// hands the client what it refuses.
#[tokio::test]
async fn an_access_that_ends_leaves_no_gap_where_its_records_displaced_memories() {
    let host = Host::start().await;
    host.fill(32).await;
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
    assert_eq!(gone.held().log.matches(';').count(), 5);
    // With two terms the third record stands in the list too, and every record is gone behind the fetch.
    let mut held = Held::new();
    held.put(CRANE, 5, "harbor quay crane");
    held.change = Some(("records", |held| held.records.clear()));
    let emptied = Service::start(held);
    let whole = host.ask(&emptied, "ada").await;
    assert_eq!(memories(&whole), 32);
    assert_eq!(whole["sources"], complete());
    assert_eq!(emptied.held().log.matches(';').count(), 5);
    let mut later = complete();
    later[1]["outcome"] = json!("partial");
    let outgrown: Change = |held| held.put(TIDE, 4, &"harbor ".repeat(586));
    #[rustfmt::skip]
    let rows: [(Change, Value); 2] = [(|held| held.put(TIDE, 4, "a pier"), complete()), (outgrown, later)];
    for (change, sources) in rows {
        let moved = Service::start(Held::new());
        moved.held().change = Some(("records", change));
        let whole = host.ask(&moved, "ada").await;
        assert_eq!(memories(&whole), 31);
        assert_eq!(whole["results"][1], content(BUOY));
        assert_eq!(whole["sources"], sources);
        assert_eq!(moved.held().log.matches(';').count(), 5);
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

/// What the example's run for ada prints and says behind a shell that `serve`s an answer to her Bind, whose capability of
/// her records `takes` candidates, and then each of `answers`.
fn scripted(
    service: &Service,
    serve: &str,
    takes: bool,
    mut answers: Vec<Value>,
) -> (i32, Vec<Value>, Vec<String>) {
    answers.insert(0, json!({"version": 2, "handle": "h", "scope": {"workspace": "ws-alpha", "principal": "ada"}, "capabilities": [
        {"source": "memory", "operations": ["find", "read"]}, {"source": "host_records", "operations": ["find"], "candidates": takes},
    ]}));
    let mut command = Command::new(example_of(&PACKAGE, "live_question"));
    command.args([&service.address.to_string(), "ada", "ws-alpha", QUERY]);
    command.args(["sh", "-c", serve, "sh"]);
    for (at, mut answer) in answers.into_iter().enumerate() {
        answer["request_id"] = json!(format!("c{}", at + 1));
        command.arg(answer.to_string());
    }
    ended(command)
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
    let rows: [Row; 8] = [
        ("a line feed inside an answer", |held| held.raw = Some(("access", "{\"given\":\nnull}")), true, vec![found(&[], with("unavailable"))], Ok(found(&[], with("unavailable"))), 1),
        ("no candidates taken and none sent", denies, false, vec![found(&[], json!([memory]))], Ok(found(&[], with("denied"))), 1),
        ("no candidates taken and some to send", |_| {}, false, vec![], Err("the gateway takes no candidates"), 2),
        ("a record behind a Find with none", |held| held.closes_at = Some("records"), true, vec![found(&[ranked("host_records", BUOY)], searched)], Err("the Find was not served; see the gateway's log"), 2),
        ("records that were not searched", |_| {}, true, vec![found(&[], with("unavailable"))], Ok(found(&[], with("unavailable"))), 2),
        ("a gap of a later build", denies, true, vec![found(&[], partial)], Ok(found(&[], json!([{"source": "memory", "outcome": "partial"}, {"source": "host_records", "outcome": "denied"}]))), 1),
        ("a memory gone and one changed", denies, true, vec![found(&[ranked("memory", "k"), ranked("memory", "l")], json!([memory])), json!({"outcome": "missing"}), changed("n"), changed("l"), changed("m"), content.clone()], Ok(found(&[read], with("denied"))), 1),
        ("a memory changed at every Read", denies, true, vec![found(&[ranked("memory", "k")], json!([memory])), changed("l"), changed("k"), changed("l"), changed("k"), content], Err("the Read was not served; see the gateway's log"), 1),
    ];
    for (row, set, takes, answers, expected, asked) in rows {
        let mut held = Held::new();
        set(&mut held);
        let service = Service::start(held);
        let expected = match expected {
            Ok(line) => (0, vec![line], vec![]),
            Err(phrase) => (1, vec![], vec![format!("live_question: {phrase}")]),
        };
        assert_eq!(scripted(&service, serve, takes, answers), expected, "{row}");
        assert_eq!(service.held().log.matches(';').count(), asked, "{row}");
    }
}

/// What the second reading gives of the first memory of a list, or a record in its place that the service gives no answer of.
#[derive(Clone, Copy)]
enum Fate {
    Stays,
    Gone,
    Expired,
    Changed,
    Closed,
}

/// Lists that a scripted gateway gives in turn, each a length, a gap of the gateway's own and what becomes of its first
/// memory: the results shown and the words of each source. The gateway's shell says each request on standard error, where
/// the Finds are counted, one for each list, and gives no answer to one Find too many. Rejects an example that shows an
/// expired memory, which a Read answers; one that says `complete` of either source behind a third list with a hole; one
/// that takes the gateway's own gap back; and one that takes 31 results for the whole where the gateway left one of 32 out.
#[test]
fn a_list_that_was_cut_is_asked_for_three_times_at_most_and_then_says_its_hole() {
    use Fate::{Changed, Closed, Expired, Gone, Stays};
    let serve = r#"while read -r l; do [ $# -gt 0 ] || exit 0; printf '%s\n' "$l" >&2; printf '%s\n' "$1"; shift; done"#;
    let whole = ["complete"; 2];
    let hole = "partial second_reading";
    type List = (usize, Option<&'static str>, Fate);
    #[rustfmt::skip]
    let rows: [(&str, &[List], usize, [&str; 2]); 9] = [
        ("gone once", &[(32, None, Gone), (32, None, Stays)], 32, whole),
        ("expired once", &[(32, None, Expired), (32, None, Stays)], 32, whole),
        ("changed once", &[(32, None, Changed), (32, None, Stays)], 32, whole),
        ("gone each time", &[(32, None, Gone), (32, None, Expired), (32, None, Gone)], 31, [hole; 2]),
        ("changed each time", &[(32, None, Changed); 3], 32, [hole; 2]),
        ("gone behind the Find without records", &[(32, None, Closed), (32, None, Gone), (32, None, Stays)], 32, ["complete", "unavailable"]),
        ("a gap of the gateway's", &[(32, Some("scan_bound"), Gone); 3], 31, ["partial scan_bound", hole]),
        ("one left out of 32", &[(31, Some("read_interrupted"), Gone), (32, None, Stays)], 32, whole),
        ("expired from a list that held each match", &[(31, None, Expired)], 30, whole),
    ];
    for (row, lists, shown, words) in rows {
        let service = Service::start(Held::new());
        service.held().closes_at = Some("record");
        let mut answers = vec![];
        for &(length, gap, fate) in lists {
            let ranked = |at| {
                let closed = at == 0 && matches!(fate, Closed);
                let source = if closed { "host_records" } else { "memory" };
                json!({"source": source, "key": format!("m{at}"), "revision": 1})
            };
            let mut of_memory =
                json!({"source": "memory", "outcome": "complete", "freshness": "current"});
            if let Some(gap) = gap {
                of_memory["outcome"] = json!("partial");
                of_memory["gap"] = json!(gap);
            }
            answers.push(json!({"results": (0..length).map(ranked).collect::<Vec<_>>(), "sources": [
                of_memory, {"source": "host_records", "outcome": "complete", "freshness": "current"},
            ]}));
            let content = |category, summary| {
                json!({"outcome": "content", "revision": 1, "provenance": {"source_kind": "assistant", "lineage": "l", "scope": "workspace"},
                    "content": {"category": category, "summary": summary, "rationale": ""}})
            };
            let rejected =
                "Trigger: a tide\nRejected strategy: wait\nRejection reason: slow\nExpires at: 1";
            match fate {
                Closed => continue,
                Stays => answers.push(content("FACT", "harbor")),
                Gone => answers.push(json!({"outcome": "missing"})),
                Expired => answers.push(content("REJECTED_APPROACH", rejected)),
                Changed => answers.extend([
                    json!({"outcome": "changed", "key": "n", "revision": 1}),
                    content("FACT", "a pier"),
                ]),
            }
            answers.extend(vec![content("FACT", "harbor"); length - 1]);
        }
        let (code, printed, said) = scripted(&service, serve, true, answers);
        assert_eq!((code, printed.len()), (0, 1), "{row}");
        let finds = said.iter().filter(|line| line.starts_with("{\"find\":"));
        assert_eq!(finds.count(), lists.len(), "{row}");
        let results = printed[0]["results"].as_array().expect("results");
        assert_eq!(results.len(), shown, "{row}");
        let told = [0, 1].map(|at| {
            let report = &printed[0]["sources"][at];
            let told = [&report["outcome"], &report["gap"]].into_iter();
            told.filter_map(Value::as_str).collect::<Vec<_>>().join(" ")
        });
        assert_eq!(told, words, "{row}");
    }
}
