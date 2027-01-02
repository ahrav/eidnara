//! Outside seat h716 (explore, fields), for the source's statement O4.2: a host of the portable contract across its
//! own loss, on real processes of this checkout's `eidnara-host`. The host is made up and no model is called. Each run is
//! ignored and prints its rows behind the word `H716`; nothing of this file is meant to land.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use portable_conformance::{BuildProvider, Provider as _, StoreState};
use serde_json::{Value, json};

use super::Build;
use super::gateway_process::{GatewayProcess, handle_of};

const WORKSPACE: &str = "ws-h716";
const SOURCE: &str = "host_references";
const PRINCIPAL: &str = "reader-1";
/// The word that every reference's fields hold.
const ALL: &str = "harbor";
/// The words of fields that the host's records hold no longer.
const OLD: [&str; 3] = ["oldquay", "salaryband", "oldbusy"];

/// The program that these runs start as daemon and as gateway: the one that `H716_HOST_BIN` names, else this build's.
fn host_bin() -> PathBuf {
    std::env::var_os("H716_HOST_BIN").map_or_else(|| PathBuf::from(super::BIN), PathBuf::from)
}

/// A row of a run, behind the name of its arm, which `H716_ARM` gives.
fn row(cells: &[&str]) {
    let arm = std::env::var("H716_ARM").unwrap_or_else(|_| "build".to_owned());
    println!("H716\t{arm}\t{}", cells.join("\t"));
}

fn words(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_owned()).collect()
}

/// The answer's word, with the pair that it names.
fn told(answer: &Value) -> String {
    let word = answer["outcome"].as_str().or(answer["refusal"].as_str());
    let word = word.unwrap_or("no-word");
    match (answer["key"].as_str(), answer["revision"].as_u64()) {
        (Some(key), Some(revision)) => format!("{word}({key},{revision})"),
        _ => word.to_owned(),
    }
}

/// A bound gateway of the host.
struct Gate {
    process: GatewayProcess,
    handle: String,
    sent: u64,
    writes: u64,
}

impl Gate {
    fn bound(root: &Path, principal: &str, session: &str, operations: &[&str]) -> Self {
        Self::bound_in(root, WORKSPACE, principal, session, operations)
    }

    fn bound_in(
        root: &Path,
        workspace: &str,
        principal: &str,
        session: &str,
        operations: &[&str],
    ) -> Self {
        let request = json!({"bind": {"request_id": "b-1", "versions": [2], "workspace": workspace,
            "principal": principal, "host_session": session, "sources": ["memory", SOURCE],
            "operations": operations}});
        let mut command = Command::new(host_bin());
        command
            .arg("gateway")
            .env_clear()
            .env("XDG_DATA_HOME", root);
        let mut process = GatewayProcess::spawn(command);
        let handle = handle_of(&process.exchange(&request), "b-1");
        Self {
            process,
            handle,
            sent: 0,
            writes: 0,
        }
    }

    fn of_references(root: &Path) -> Self {
        Self::bound(root, PRINCIPAL, "s-1", &["find", "read", "write"])
    }

    fn write(&mut self, form: &str, body: Value) -> Value {
        self.sent += 1;
        self.writes += 1;
        let mut request = json!({"request_id": format!("w-{}", self.sent), "handle": self.handle, "source": SOURCE,
            "write_id": format!("h716-{}", self.sent), "deadline_ms": 5000});
        request[form] = body;
        self.process.exchange(&json!({ "write": request }))
    }

    fn refer(&mut self, key: &str, revision: u64, order: u64, fields: &[String]) -> Value {
        let form = json!({"key": key, "revision": revision, "order": order, "fields": fields});
        self.write("refer", form)
    }

    fn retire(&mut self, key: &str, revision: u64, order: u64) -> Value {
        self.write(
            "retire",
            json!({"key": key, "revision": revision, "order": order}),
        )
    }

    /// The pairs that a Find of `query` names among the references, and its report of the source.
    fn find(&mut self, query: &str) -> (Vec<(String, u64)>, String) {
        self.sent += 1;
        let request = json!({"find": {"request_id": format!("f-{}", self.sent), "handle": self.handle,
            "query": query, "sources": [SOURCE], "limit": 32, "deadline_ms": 5000}});
        let answer = self.process.exchange(&request);
        let results = answer["results"].as_array().cloned().unwrap_or_default();
        let pair = |result: &Value| {
            let key = result["key"].as_str().expect("a key").to_owned();
            (key, result["revision"].as_u64().expect("a revision"))
        };
        (
            results.iter().map(pair).collect(),
            answer["sources"].to_string(),
        )
    }

    fn end(self) {
        let (status, left, _) = self.process.finish();
        assert_eq!((status, left), (0, Vec::<String>::new()));
    }
}

/// A record as its owner keeps it now.
#[derive(Clone)]
struct Rec {
    revision: u64,
    fields: Vec<String>,
    /// Whether the reader may read it.
    open: bool,
}

type Records = BTreeMap<String, Rec>;
/// The revision and the order of each key's newest hand-in, as the host wrote them down.
type List = BTreeMap<String, (u64, u64)>;

/// A data root with this build's daemon over it.
struct World {
    /// Ahead of the build, so that the daemon stops before its directory goes.
    provider: BuildProvider,
    build: Build,
}

impl World {
    fn new() -> Self {
        let build = Build::new();
        let mut launch = build.launch();
        if std::env::var_os("H716_HOST_BIN").is_some() {
            launch.launcher = host_bin();
        }
        let link = build.scratch.path().join("link");
        let mut provider = BuildProvider::new(launch, &link).expect("the provider");
        provider.open(None).expect("the build starts");
        Self { provider, build }
    }

    fn root(&self) -> PathBuf {
        self.build.data_root()
    }

    fn set(&mut self, state: StoreState) {
        self.provider.set_store(&state).expect("the daemon's state");
    }

    /// The bytes of the files of the Kernel's store.
    fn store_bytes(&self) -> u64 {
        let directory = self.root().join("eidnara/context/kernel");
        let entries = std::fs::read_dir(directory).expect("the store's directory");
        let size = |entry: std::io::Result<std::fs::DirEntry>| {
            let metadata = entry.expect("an entry").metadata().expect("its metadata");
            if metadata.is_file() {
                metadata.len()
            } else {
                0
            }
        };
        entries.map(size).sum()
    }
}

/// Where a host takes its next `order` from.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Count {
    /// A count that outlived the list: it goes on above every order sent.
    Kept(u64),
    /// A count that fell back with the list and begins again.
    Anew(u64),
    /// The microseconds of the host's clock, never below the one before.
    Clock(u64),
}

impl Count {
    fn name(self) -> &'static str {
        match self {
            Self::Kept(_) => "kept",
            Self::Anew(_) => "anew",
            Self::Clock(_) => "clock",
        }
    }

    fn next(&mut self) -> u64 {
        match self {
            Self::Kept(last) | Self::Anew(last) => {
                *last += 1;
                *last
            }
            Self::Clock(last) => {
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .expect("a clock");
                let micros = u64::try_from(now.as_micros()).expect("a time below 2^64");
                *last = micros.max(*last + 1);
                *last
            }
        }
    }
}

/// The highest order that the history sends.
const LAST_OF_HISTORY: u64 = 50_000;

fn counts() -> [Count; 3] {
    [
        Count::Kept(LAST_OF_HISTORY),
        Count::Anew(0),
        Count::Clock(0),
    ]
}

/// What the host handed in while it still had its list, and what its records are now: the records, and the list as the
/// host wrote it down ahead of its loss.
fn history(world: &World) -> (Records, List) {
    let mut gate = Gate::of_references(&world.root());
    let before: [(&str, u64, &[&str]); 7] = [
        ("k-level", 1001, &[ALL, "levelword"]),
        ("k-fields", 1002, &[ALL, "oldquay", "salaryband"]),
        ("k-rev", 1003, &[ALL, "revword"]),
        ("k-deleted", 1004, &[ALL, "deadword"]),
        ("k-closed", 1005, &[ALL, "closedword"]),
        ("k-regranted", 1006, &[ALL, "grantword"]),
        ("k-busy", LAST_OF_HISTORY, &[ALL, "oldbusy"]),
    ];
    let mut list = List::new();
    for (key, order, fields) in before {
        let answer = gate.refer(key, 1, order, &words(fields));
        assert_eq!(told(&answer), format!("written({key},1)"));
        list.insert(key.to_owned(), (1, order));
    }
    let answer = gate.retire("k-regranted", 1, 1006);
    assert_eq!(told(&answer), "written(k-regranted,1)");
    list.remove("k-regranted");
    gate.end();
    let now: [(&str, u64, &[&str], bool); 7] = [
        ("k-level", 1, &[ALL, "levelword"], true),
        ("k-fields", 1, &[ALL, "newquay"], true),
        ("k-rev", 2, &[ALL, "revword"], true),
        ("k-closed", 1, &[ALL, "closedword"], false),
        ("k-regranted", 1, &[ALL, "grantword"], true),
        ("k-new", 1, &[ALL, "newword"], true),
        ("k-busy", 1, &[ALL, "newbusy"], true),
    ];
    let records = now.into_iter().map(|(key, revision, fields, open)| {
        let fields = words(fields);
        (
            key.to_owned(),
            Rec {
                revision,
                fields,
                open,
            },
        )
    });
    (records.collect(), list)
}

/// How the references that stand differ from the host's records: the old fields that a Find still finds, the keys that
/// stand though the record is gone or closed to the reader, the open records that no Find names, and the open records
/// whose own word names them not. The first member is the count of all four.
fn level(gate: &mut Gate, records: &Records) -> (usize, String) {
    let (standing, report) = gate.find(ALL);
    let mut old = Vec::new();
    for word in OLD {
        let (named, _) = gate.find(word);
        if !named.is_empty() {
            old.push(format!("{word}:{}", named[0].0));
        }
    }
    let is_open = |key: &str| records.get(key).is_some_and(|record| record.open);
    let keys = standing.iter().map(|(key, _)| key.as_str());
    let dead: Vec<&str> = keys.filter(|key| !is_open(key)).collect();
    let stands = |key: &str| standing.iter().any(|(standing, _)| standing == key);
    let open = records.iter().filter(|(_, record)| record.open);
    let out: Vec<&str> = (open.clone())
        .filter(|(key, _)| !stands(key))
        .map(|(key, _)| key.as_str())
        .collect();
    let mut unfound = Vec::new();
    for (key, record) in open {
        let (named, _) = gate.find(&record.fields[1]);
        if stands(key) && !named.iter().any(|(named, _)| named == key) {
            unfound.push(key.as_str());
        }
    }
    let differs = old.len() + dead.len() + out.len() + unfound.len();
    let pairs: Vec<String> = standing
        .iter()
        .map(|(key, revision)| format!("{key}@{revision}"))
        .collect();
    let text = format!(
        "differs={differs}\told_fields={}\tdead={}\tout={}\town_word_finds_not={}\tstands={}\treport={report}",
        old.join(","),
        dead.join(","),
        out.join(","),
        unfound.join(","),
        pairs.join(","),
    );
    (differs, text)
}

/// A send of the host: the key, the order and what was answered.
type Sent = Vec<(String, u64, String)>;

/// One pass of a host with no list: every record that the reader may read, handed in at the host's next orders. The
/// host writes down each hand-in that is answered `written`.
fn pass(gate: &mut Gate, records: &Records, count: &mut Count, list: &mut List) -> Sent {
    let mut sent = Sent::new();
    for (key, record) in records.iter().filter(|(_, record)| record.open) {
        let order = count.next();
        let answer = told(&gate.refer(key, record.revision, order, &record.fields));
        if answer.starts_with("written") {
            list.insert(key.clone(), (record.revision, order));
        }
        sent.push((key.clone(), order, answer));
    }
    sent
}

/// The README's way for a host that kept no list: it retires each reference that a Find names and whose record its own
/// fetch shows to be deleted or out of the reader's reach, at the order of its newest hand-in where its list holds one
/// and at its next order where it holds none.
fn retire_what_a_find_names(
    gate: &mut Gate,
    records: &Records,
    count: &mut Count,
    list: &mut List,
) -> Sent {
    let (named, _) = gate.find(ALL);
    let mut sent = Sent::new();
    for (key, revision) in named {
        if records.get(&key).is_some_and(|record| record.open) {
            continue;
        }
        let order = list
            .get(&key)
            .map_or_else(|| count.next(), |(_, order)| *order);
        let answer = told(&gate.retire(&key, revision, order));
        if answer.starts_with("written") {
            list.remove(&key);
        }
        sent.push((key, order, answer));
    }
    sent
}

/// The contract's way out for a count that fell back, by a host that knows no order it sent: the same form again at a
/// doubled order until it is `written`. The sends and the order that was written.
fn climb(
    gate: &mut Gate,
    key: &str,
    record: Option<&Rec>,
    revision: u64,
    mut order: u64,
) -> (u64, u64) {
    for sends in 1..=60 {
        order = (order * 2).max(2);
        let answer = match record {
            Some(record) => gate.refer(key, record.revision, order, &record.fields),
            None => gate.retire(key, revision, order),
        };
        if told(&answer).starts_with("written") {
            return (sends, order);
        }
    }
    panic!("{key} was not written below 2^60");
}

/// The sends, the milliseconds and the store's bytes since `from`.
fn cost(world: &World, gate: &Gate, from: (u64, Instant, u64)) -> String {
    let (writes, start, bytes) = from;
    let ms = start.elapsed().as_secs_f64() * 1000.0;
    let grown = world.store_bytes().saturating_sub(bytes);
    format!(
        "writes={}\tms={ms:.1}\tstore_bytes=+{grown}",
        gate.writes - writes
    )
}

fn mark(world: &World, gate: &Gate) -> (u64, Instant, u64) {
    (gate.writes, Instant::now(), world.store_bytes())
}

fn rows(host: &str, count: &str, step: &str, sent: &Sent) {
    for (key, order, answer) in sent {
        row(&[host, count, step, key, &order.to_string(), answer]);
    }
}

/// The steps that every host of these runs takes behind its pass: the README's retire of what a Find names, and the
/// climb of each send that was not `written`.
fn behind_the_pass(
    world: &World,
    gate: &mut Gate,
    host: &str,
    count: &mut Count,
    (records, list): (&Records, &mut List),
    passed: &Sent,
) {
    let name = count.name();
    let from = mark(world, gate);
    let retired = retire_what_a_find_names(gate, records, count, list);
    rows(host, name, "retire-named", &retired);
    let (differs, text) = level(gate, records);
    row(&[
        host,
        name,
        "behind-retire-named",
        &cost(world, gate, from),
        &text,
    ]);
    if differs == 0 {
        return;
    }
    let from = mark(world, gate);
    for (key, order, answer) in passed.iter().filter(|sent| !sent.2.starts_with("written")) {
        let record = &records[key];
        let (sends, order) = climb(gate, key, Some(record), record.revision, *order);
        list.insert(key.clone(), (record.revision, order));
        let sends = format!("sends={sends}");
        row(&[
            host,
            name,
            "climb-refer",
            key,
            &order.to_string(),
            &sends,
            answer,
        ]);
    }
    for (key, order, answer) in retired.iter().filter(|sent| !sent.2.starts_with("written")) {
        let (sends, order) = climb(gate, key, None, 1, *order);
        let sends = format!("sends={sends}");
        row(&[
            host,
            name,
            "climb-retire",
            key,
            &order.to_string(),
            &sends,
            answer,
        ]);
    }
    let (_, text) = level(gate, records);
    row(&[host, name, "behind-climb", &cost(world, gate, from), &text]);
}

/// Host A: it restarts with no list. Its records are its own; of what it handed in it knows nothing, and its count is
/// kept, begun anew or read from its clock.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_a_host_that_restarts_with_no_list() {
    for mut count in counts() {
        let world = World::new();
        let (records, _) = history(&world);
        let mut gate = Gate::of_references(&world.root());
        let name = count.name();
        row(&["A", name, "before", &level(&mut gate, &records).1]);
        let from = mark(&world, &gate);
        let mut list = List::new();
        let passed = pass(&mut gate, &records, &mut count, &mut list);
        rows("A", name, "pass", &passed);
        let (_, text) = level(&mut gate, &records);
        row(&["A", name, "behind-pass", &cost(&world, &gate, from), &text]);
        behind_the_pass(
            &world,
            &mut gate,
            "A",
            &mut count,
            (&records, &mut list),
            &passed,
        );
        gate.end();
    }
}

/// Host B: it lost half of its list and does not know it. It keeps its references level as the contract has it, from its
/// list and its own access: it retires each listed key whose record is gone or closed, at the listed order, and hands in
/// each open record, which for the lost half it takes to be new.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_b_host_that_lost_half_of_its_list() {
    for mut count in counts() {
        let world = World::new();
        let (records, whole) = history(&world);
        let kept = ["k-busy", "k-closed", "k-fields"];
        let mut list: List = (whole.into_iter())
            .filter(|(key, _)| kept.contains(&key.as_str()))
            .collect();
        let mut gate = Gate::of_references(&world.root());
        let name = count.name();
        let from = mark(&world, &gate);
        let mut by_list = Sent::new();
        for (key, (revision, order)) in list.clone() {
            if !records.get(&key).is_some_and(|record| record.open) {
                let answer = told(&gate.retire(&key, revision, order));
                by_list.push((key.clone(), order, answer));
                list.remove(&key);
            }
        }
        rows("B", name, "retire-by-list", &by_list);
        let passed = pass(&mut gate, &records, &mut count, &mut list);
        rows("B", name, "pass", &passed);
        let (_, text) = level(&mut gate, &records);
        row(&["B", name, "behind-pass", &cost(&world, &gate, from), &text]);
        behind_the_pass(
            &world,
            &mut gate,
            "B",
            &mut count,
            (&records, &mut list),
            &passed,
        );
        gate.end();
    }
}

/// Host C: it hands the same records in under two names. It changed the form of its keys, handed every record in under
/// its new key and kept nothing of the old ones; its fetch of an old key finds no record.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_c_host_that_hands_the_same_record_in_under_two_names() {
    for mut count in counts() {
        let world = World::new();
        let (old, _) = history(&world);
        let records: Records = (old.into_iter())
            .map(|(key, record)| (format!("v2/{key}"), record))
            .collect();
        let mut gate = Gate::of_references(&world.root());
        let name = count.name();
        let from = mark(&world, &gate);
        let mut list = List::new();
        let passed = pass(&mut gate, &records, &mut count, &mut list);
        rows("C", name, "pass", &passed);
        let (_, text) = level(&mut gate, &records);
        row(&["C", name, "behind-pass", &cost(&world, &gate, from), &text]);
        // What a reader's Find of four results is made of while both names stand.
        let request = json!({"find": {"request_id": "f-cut", "handle": gate.handle, "query": ALL,
            "sources": [SOURCE], "limit": 4, "deadline_ms": 5000}});
        let answer = gate.process.exchange(&request);
        let named: Vec<&str> = (answer["results"].as_array().expect("results").iter())
            .map(|result| result["key"].as_str().expect("a key"))
            .collect();
        row(&[
            "C",
            name,
            "find-limit-4",
            &named.join(","),
            &answer["sources"].to_string(),
        ]);
        behind_the_pass(
            &world,
            &mut gate,
            "C",
            &mut count,
            (&records, &mut list),
            &passed,
        );
        gate.end();
    }
}

/// Host D: it never hears an answer. A send takes effect at the store, or does not, and the host reads no answer to it.
/// It sends again what it wrote down ahead of the send, or, where the order went with the answer, at a count that begins
/// anew or at its clock's.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_d_host_that_never_hears_an_answer() {
    let mut world = World::new();
    let (records, list) = history(&world);
    let root = world.root();
    let mut gate = Gate::of_references(&root);
    let mut clock = Count::Clock(0);
    let new = &records["k-new"];
    let said = |step: &str, key: &str, order: u64, answer: &Value| {
        row(&["D", step, key, &order.to_string(), &told(answer)]);
    };
    // A hand-in that took effect and whose answer the host does not hear.
    said(
        "refer-unheard",
        "k-new",
        50_001,
        &gate.refer("k-new", 1, 50_001, &new.fields),
    );
    said(
        "refer-again-equal",
        "k-new",
        50_001,
        &gate.refer("k-new", 1, 50_001, &new.fields),
    );
    said(
        "refer-again-below",
        "k-new",
        1,
        &gate.refer("k-new", 1, 1, &new.fields),
    );
    let above = clock.next();
    said(
        "refer-again-above",
        "k-new",
        above,
        &gate.refer("k-new", 1, above, &new.fields),
    );
    // A `retire` that took effect and whose answer the host does not hear.
    let (revision, order) = list["k-deleted"];
    said(
        "retire-unheard",
        "k-deleted",
        order,
        &gate.retire("k-deleted", revision, order),
    );
    said(
        "retire-again-equal",
        "k-deleted",
        order,
        &gate.retire("k-deleted", revision, order),
    );
    said(
        "retire-again-below",
        "k-deleted",
        1,
        &gate.retire("k-deleted", revision, 1),
    );
    // A `retire` that never reached the store, sent again by a host that cannot tell the two cases apart.
    let (revision, order) = list["k-closed"];
    said(
        "retire-lost-again-below",
        "k-closed",
        1,
        &gate.retire("k-closed", revision, 1),
    );
    said(
        "retire-lost-again-equal",
        "k-closed",
        order,
        &gate.retire("k-closed", revision, order),
    );
    // A hand-in of a later field while the daemon is away, and again once it is back, at the same order and below it.
    world.set(StoreState::Unavailable);
    let fields = &records["k-fields"].fields;
    said(
        "refer-daemon-away",
        "k-fields",
        50_002,
        &gate.refer("k-fields", 1, 50_002, fields),
    );
    drop(gate);
    world.set(StoreState::Restarted);
    let mut gate = Gate::of_references(&root);
    said(
        "refer-daemon-back-below",
        "k-fields",
        2,
        &gate.refer("k-fields", 1, 2, fields),
    );
    said(
        "refer-daemon-back-equal",
        "k-fields",
        50_002,
        &gate.refer("k-fields", 1, 50_002, fields),
    );
    let (_, text) = level(&mut gate, &records);
    row(&["D", "at-the-end", &text]);
    gate.end();
}

/// The key of the prototype's floor. On a build without the prototype it is a key as any other.
const FLOOR: &str = "eidnara.floor";

/// Hands the floor in at `order` until it is answered with another pair than the one that says "in part": the answer
/// and the sends.
fn floor(gate: &mut Gate, order: u64) -> (String, u64) {
    let in_part = format!("changed({FLOOR},1)");
    for sends in 1..=64 {
        let answer = told(&gate.refer(FLOOR, 0, order, &[]));
        if answer != in_part {
            return (answer, sends);
        }
    }
    (in_part, 64)
}

/// The prototype's pass, for the hosts A, B and C with nothing kept: every record that the reader may read, handed in at
/// the clock's orders from `X` on, and then the floor at `X`. Behind it a late send of the earlier incarnation, a restart
/// of the daemon, and a second pass of a host that lost everything again.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_p_pass_that_ends_with_a_floor() {
    for host in ["A", "B", "C"] {
        let mut world = World::new();
        let (mut records, whole) = history(&world);
        if host == "C" {
            let renamed = records.into_iter();
            records = renamed
                .map(|(key, record)| (format!("v2/{key}"), record))
                .collect();
        }
        let root = world.root();
        let mut gate = Gate::of_references(&root);
        let mut count = Count::Clock(0);
        let from = mark(&world, &gate);
        if host == "B" {
            // The half of the list that is left names one record that is closed to the reader.
            let (revision, order) = whole["k-closed"];
            let answer = told(&gate.retire("k-closed", revision, order));
            row(&[
                host,
                "floor",
                "retire-by-list",
                "k-closed",
                &order.to_string(),
                &answer,
            ]);
        }
        let first = count.next();
        let passed = pass(&mut gate, &records, &mut count, &mut List::new());
        rows(host, "floor", "pass", &passed);
        let (_, text) = level(&mut gate, &records);
        row(&[
            host,
            "floor",
            "behind-pass",
            &cost(&world, &gate, from),
            &text,
        ]);
        let (answer, sends) = floor(&mut gate, first);
        row(&[
            host,
            "floor",
            "floor",
            &first.to_string(),
            &answer,
            &format!("sends={sends}"),
        ]);
        // Where the words of the ended and of the overwritten hand-ins still stand under the data root, beside a word of a
        // reference that stands, which the scan must find.
        let places = |word: &str| super::data_files::scan(&root, word, &[]).len();
        let gone = ["deadword", "closedword", "salaryband", "oldquay", "oldbusy"];
        let found: Vec<String> = (gone.iter().chain(&["levelword"]))
            .map(|word| format!("{word}={}", places(word)))
            .collect();
        row(&[host, "floor", "places-of-words", &found.join(",")]);
        let (_, text) = level(&mut gate, &records);
        row(&[
            host,
            "floor",
            "behind-floor",
            &cost(&world, &gate, from),
            &text,
        ]);
        // Late sends of the incarnation that is gone: a hand-in of the deleted record above its last order, one of a key
        // that never stood, and the floor's own answer once more.
        let late = [("k-deleted", 1010), ("k-never", 1011), ("k-level", 1012)];
        for (key, order) in late {
            let answer = told(&gate.refer(key, 1, order, &words(&[ALL, "lateword"])));
            row(&[
                host,
                "floor",
                "late-refer",
                key,
                &order.to_string(),
                &answer,
            ]);
        }
        let (answer, _) = floor(&mut gate, first);
        row(&[host, "floor", "floor-again", &first.to_string(), &answer]);
        let (answer, _) = floor(&mut gate, first - 1);
        row(&[
            host,
            "floor",
            "floor-below",
            &(first - 1).to_string(),
            &answer,
        ]);
        let (_, text) = level(&mut gate, &records);
        row(&[host, "floor", "behind-late-sends", &text]);
        gate.end();
        world.set(StoreState::Restarted);
        let mut gate = Gate::of_references(&root);
        let answer = told(&gate.refer("k-deleted", 1, 1013, &words(&[ALL, "lateword"])));
        row(&[
            host,
            "floor",
            "late-refer-behind-restart",
            "k-deleted",
            "1013",
            &answer,
        ]);
        let (_, text) = level(&mut gate, &records);
        row(&[host, "floor", "behind-restart", &text]);
        // The host loses everything again, and one more record is deleted meanwhile.
        let gone = if host == "C" { "v2/k-rev" } else { "k-rev" };
        records.remove(gone);
        let from = mark(&world, &gate);
        let mut count = Count::Clock(0);
        let second = count.next();
        let passed = pass(&mut gate, &records, &mut count, &mut List::new());
        let written = passed
            .iter()
            .filter(|sent| sent.2.starts_with("written"))
            .count();
        let (answer, sends) = floor(&mut gate, second);
        let of_pass = format!("written={written}/{}", passed.len());
        row(&[
            host,
            "floor",
            "second-pass",
            &of_pass,
            &answer,
            &format!("sends={sends}"),
        ]);
        let (_, text) = level(&mut gate, &records);
        row(&[
            host,
            "floor",
            "behind-second-pass",
            &cost(&world, &gate, from),
            &text,
        ]);
        gate.end();
    }
}

fn number(name: &str, default: u64) -> u64 {
    let given = std::env::var(name).ok();
    given.map_or(default, |it| it.parse().expect("a number"))
}

/// How many of the `dead` deleted records a Find of the record's own word still names, of each `H716_DEAD_STEP`th one.
fn standing_dead(gate: &mut Gate, dead: u64) -> u64 {
    let step = usize::try_from(number("H716_DEAD_STEP", 1)).expect("a step");
    let mut standing = 0;
    for at in (0..dead).step_by(step) {
        let (named, _) = gate.find(&format!("dead{at}x"));
        standing += u64::from(!named.is_empty());
    }
    standing
}

/// A pass over `H716_N` records by a host that kept nothing, with `H716_DEAD` more whose records were deleted since:
/// the first hand-ins, the pass at the clock's orders, the floor, and then the README's way over three Finds of a
/// reader, each with the count of the dead references that still stand and the cost. On a build without the prototype
/// the floor is a key as any other and ends nothing.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_m_pass_over_many_records() {
    let (live, dead) = (number("H716_N", 2000), number("H716_DEAD", 200));
    // Where the keys of the deleted records stand among the others: `d` ahead of them, `z` behind them.
    let of_dead = std::env::var("H716_DEAD_KEYS").unwrap_or_else(|_| "d".to_owned());
    let world = World::new();
    let mut gate = Gate::of_references(&world.root());
    let size = format!("n={live}\tdead={dead}\tkeys={of_dead}");
    let from = mark(&world, &gate);
    for at in 0..live + dead {
        let (key, word) = if at < live {
            (format!("r-{at:06}"), format!("w{at}x"))
        } else {
            (
                format!("{of_dead}-{:06}", at - live),
                format!("dead{}x", at - live),
            )
        };
        let answer = gate.refer(&key, 1, at + 1, &[ALL.to_owned(), word]);
        assert_eq!(told(&answer), format!("written({key},1)"));
    }
    row(&["M", &size, "first-hand-in", &cost(&world, &gate, from)]);
    // Every live record again at the order that it was handed in at, as a host sends it whose order is the record's own
    // stamp and not a count of its sends: equal in every member to the reference that stands.
    let from = mark(&world, &gate);
    let mut equal = 0;
    for at in 0..live {
        let fields = [ALL.to_owned(), format!("w{at}x")];
        let answer = gate.refer(&format!("r-{at:06}"), 1, at + 1, &fields);
        equal += u64::from(told(&answer).starts_with("written"));
    }
    let of_equal = format!("written={equal}/{live}");
    row(&[
        "M",
        &size,
        "pass-at-the-records-own-orders",
        &of_equal,
        &cost(&world, &gate, from),
    ]);
    let mut count = Count::Clock(0);
    let first = count.next();
    let from = mark(&world, &gate);
    let mut written = 0;
    for at in 0..live {
        let fields = [ALL.to_owned(), format!("w{at}x")];
        let answer = gate.refer(&format!("r-{at:06}"), 1, count.next(), &fields);
        written += u64::from(told(&answer).starts_with("written"));
    }
    let of_pass = format!("written={written}/{live}");
    row(&["M", &size, "pass", &of_pass, &cost(&world, &gate, from)]);
    let standing = standing_dead(&mut gate, dead);
    row(&["M", &size, "dead-behind-pass", &standing.to_string()]);
    let from = mark(&world, &gate);
    let (answer, sends) = floor(&mut gate, first);
    let sends = format!("sends={sends}");
    row(&[
        "M",
        &size,
        "floor",
        &answer,
        &sends,
        &cost(&world, &gate, from),
    ]);
    let standing = standing_dead(&mut gate, dead);
    row(&["M", &size, "dead-behind-floor", &standing.to_string()]);
    let from = mark(&world, &gate);
    for round in 1..=3 {
        let (named, _) = gate.find(ALL);
        let is_dead = |it: &&(String, u64)| !it.0.starts_with("r-");
        let gone: Vec<&(String, u64)> = named.iter().filter(is_dead).collect();
        for (key, revision) in &gone {
            let answer = told(&gate.retire(key, *revision, count.next()));
            assert!(answer.starts_with("written"), "{answer}");
        }
        let of_round = format!(
            "round={round}\tnamed={}\tdead_named={}",
            named.len(),
            gone.len()
        );
        row(&["M", &size, "readers-find", &of_round]);
    }
    let standing = standing_dead(&mut gate, dead);
    let of_finds = cost(&world, &gate, from);
    row(&[
        "M",
        &size,
        "dead-behind-three-finds",
        &standing.to_string(),
        &of_finds,
    ]);
    gate.end();
}

impl Gate {
    fn of_capture(root: &Path, session: &str) -> Self {
        Self::bound(
            root,
            PRINCIPAL,
            session,
            &["find", "read", "capture", "infer"],
        )
    }

    fn capture(&mut self, form: &str, body: Value) -> Value {
        self.sent += 1;
        let mut request = json!({"request_id": format!("c-{}", self.sent), "handle": self.handle,
            "deadline_ms": 5000});
        request[form] = body;
        self.process.exchange(&json!({ "capture": request }))
    }

    fn offer(&mut self, parts: &[(&str, &str, &str)]) -> String {
        let part = |(id, by, text): &(&str, &str, &str)| json!({"id": id, "by": by, "text": text});
        let parts: Vec<Value> = parts.iter().map(part).collect();
        told(&self.capture("offer", json!({ "parts": parts })))
    }

    /// Asks for work until `idle`, with a model of this file's own in the model's place, which states each message of
    /// the user whole: the pieces, the messages in them, and each answer to a `result`.
    fn work_until_idle(&mut self) -> String {
        let (mut pieces, mut messages, mut results) = (0, 0, Vec::new());
        for _ in 0..16 {
            let work = self.capture("work", json!({}));
            if work["outcome"] != "work" {
                let results = results.join(",");
                return format!(
                    "pieces={pieces}\tmessages={messages}\tresults={results}\tthen={}",
                    told(&work)
                );
            }
            pieces += 1;
            let prompt = work["prompt"].as_str().expect("a prompt");
            let prompt: Value = serde_json::from_str(prompt).expect("a prompt of JSON");
            let asked = prompt["messages"]
                .as_array()
                .expect("the messages to extract from");
            messages += asked.len();
            let decision = |message: &Value| {
                let text = &message["text"];
                let memory = json!({"category": "CONFIG_VALUES", "content": text, "quote": text, "speaker": "user"});
                let memories = if message["role"] == "user" {
                    vec![memory]
                } else {
                    Vec::new()
                };
                json!({"message_id": message["id"], "memories": memories})
            };
            let decisions: Vec<Value> = asked.iter().map(decision).collect();
            let output = json!({"version": 1, "decisions": decisions}).to_string();
            let result = json!({"work_id": work["work_id"], "output": output});
            results.push(told(&self.capture("result", result.clone())));
            // The same `result` once more, as a host sends it that did not hear the answer.
            results.push(told(&self.capture("result", result)));
        }
        format!("pieces={pieces}\tmessages={messages}\tno idle in 16 asks")
    }

    /// The count of the records of `memory` that a Find of each word names.
    fn kept(&mut self, words: &[&str]) -> String {
        let mut counts = Vec::new();
        for word in words {
            self.sent += 1;
            let request = json!({"find": {"request_id": format!("f-{}", self.sent), "handle": self.handle,
                "query": word, "sources": ["memory"], "limit": 32, "deadline_ms": 5000}});
            let answer = self.process.exchange(&request);
            let results = answer["results"].as_array().cloned().unwrap_or_default();
            let pair = |result: &Value| {
                let key = result["key"].as_str().unwrap_or("no-key");
                format!(
                    "{}@{}",
                    &key[key.len().saturating_sub(6)..],
                    result["revision"]
                )
            };
            let pairs: Vec<String> = results.iter().map(pair).collect();
            counts.push(format!("{word}={}[{}]", results.len(), pairs.join(" ")));
        }
        counts.join(",")
    }
}

/// The statement's second clause: what `capture` keeps of the parts that a host hands in, across the same four losses.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_k_capture_keeps_what_a_host_handed_in() {
    let mut world = World::new();
    let root = world.root();
    let said = [
        (
            "turn-1",
            "user",
            "Always deploy the harbor service from the release branch.",
        ),
        (
            "turn-2",
            "user",
            "The ledger export runs at midnight in the Lisbon zone.",
        ),
        (
            "turn-3",
            "assistant",
            "Understood, the release branch it is.",
        ),
    ];
    let words = ["harbor", "ledger", "lantern"];
    let mut gate = Gate::of_capture(&root, "s-1");
    let step = |name: &str, gate: &mut Gate, offered: String| {
        let work = gate.work_until_idle();
        row(&[
            "K",
            name,
            &format!("offer={offered}"),
            &work,
            &format!("kept={}", gate.kept(&words)),
        ]);
    };
    let offered = gate.offer(&said);
    step("first-offer", &mut gate, offered);
    // A host that restarts with no list of what it offered hands every part in again, under the same session name.
    let offered = gate.offer(&said);
    step("all-again-same-session", &mut gate, offered);
    // One that lost half of its list hands one part in again.
    let offered = gate.offer(&said[..1]);
    step("half-again-same-session", &mut gate, offered);
    gate.end();
    world.set(StoreState::Restarted);
    let mut gate = Gate::of_capture(&root, "s-1");
    let offered = gate.offer(&said);
    step("all-again-behind-a-restart", &mut gate, offered);
    // The same words under new ids, as a host numbers them that lost its count of the turns.
    let renumbered = [
        ("turn-101", said[0].1, said[0].2),
        ("turn-102", said[1].1, said[1].2),
    ];
    let offered = gate.offer(&renumbered);
    step("same-text-new-ids", &mut gate, offered);
    gate.end();
    // The same parts under a new session name, as a host hands them in that lost the name of its session.
    let mut gate = Gate::of_capture(&root, "s-2");
    let offered = gate.offer(&said);
    step("all-again-new-session", &mut gate, offered);
    let offered = gate.offer(&[("turn-9", "user", "Keep the lantern room locked after six.")]);
    step("a-new-part", &mut gate, offered);
    gate.end();
}

/// A host whose count fell back and that takes "above every order that it can have sent" at its letter: the top of the
/// range.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_x_host_that_goes_to_the_top_of_the_range() {
    let world = World::new();
    let (_, _) = history(&world);
    let mut gate = Gate::of_references(&world.root());
    let top = (1_u64 << 53) - 1;
    let said = |step: &str, key: &str, order: u64, answer: &Value| {
        row(&["X", step, key, &order.to_string(), &told(answer)]);
    };
    let (old, new) = (words(&[ALL, "topword"]), words(&[ALL, "topnew"]));
    said(
        "refer-at-the-top",
        "k-busy",
        top,
        &gate.refer("k-busy", 1, top, &old),
    );
    said(
        "refer-again-equal",
        "k-busy",
        top,
        &gate.refer("k-busy", 1, top, &old),
    );
    said(
        "refer-later-fields",
        "k-busy",
        top,
        &gate.refer("k-busy", 1, top, &new),
    );
    said(
        "refer-above-the-top",
        "k-busy",
        top + 1,
        &gate.refer("k-busy", 1, top + 1, &new),
    );
    said(
        "retire-at-the-top",
        "k-busy",
        top,
        &gate.retire("k-busy", 1, top),
    );
    said(
        "refer-behind-the-retire",
        "k-busy",
        top,
        &gate.refer("k-busy", 1, top, &new),
    );
    said(
        "refer-under-a-new-key",
        "k-busy-2",
        1,
        &gate.refer("k-busy-2", 1, 1, &new),
    );
    // A `retire` at the top takes out what stands at any order and moves no order.
    said(
        "retire-at-the-top",
        "k-level",
        top,
        &gate.retire("k-level", 1, top),
    );
    said(
        "refer-behind-it",
        "k-level",
        1002,
        &gate.refer("k-level", 1, 1002, &old),
    );
    // The same `retire`, sent again or landing late, takes the later hand-in out.
    said(
        "retire-at-the-top-again",
        "k-level",
        top,
        &gate.retire("k-level", 1, top),
    );
    let (named, _) = gate.find("topword");
    let named: Vec<&str> = named.iter().map(|(key, _)| key.as_str()).collect();
    row(&["X", "find-topword", &named.join(",")]);
    gate.end();
}

/// Two programs of one host that take their orders from two clocks, the second two seconds behind the first.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_e_two_programs_with_two_clocks() {
    let world = World::new();
    let (records, _) = history(&world);
    let mut gate = Gate::of_references(&world.root());
    let behind = |by: u64| {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("a clock");
        u64::try_from(now.as_micros()).expect("a time below 2^64") - by
    };
    let said = |step: &str, order: u64, answer: &Value| {
        row(&["E", step, "k-fields", &order.to_string(), &told(answer)]);
    };
    let first = behind(0);
    said(
        "first-program",
        first,
        &gate.refer("k-fields", 1, first, &records["k-fields"].fields),
    );
    let later = words(&[ALL, "laterquay"]);
    for wait_ms in [0_u64, 1000, 1100] {
        std::thread::sleep(std::time::Duration::from_millis(wait_ms));
        let order = behind(2_000_000);
        let step = format!(
            "second-program-two-seconds-behind-{}ms-later",
            first.abs_diff(order + 2_000_000) / 1000
        );
        said(&step, order, &gate.refer("k-fields", 1, order, &later));
    }
    let (named, _) = gate.find("laterquay");
    row(&["E", "find-laterquay", &format!("{}", named.len())]);
    gate.end();
}

/// A host that dies with a piece of work in its hands: what the next host of the same session name is given, and when.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_l_lease_lost_with_its_host() {
    let world = World::new();
    let root = world.root();
    let said = [(
        "turn-1",
        "user",
        "Always deploy the harbor service from the release branch.",
    )];
    let mut gate = Gate::of_capture(&root, "s-1");
    let offered = gate.offer(&said);
    let work = gate.capture("work", json!({}));
    row(&[
        "L",
        "first-host",
        &format!("offer={offered}"),
        &told(&work),
        &format!("lease_ms={}", work["lease_ms"]),
    ]);
    drop(gate);
    let mut gate = Gate::of_capture(&root, "s-1");
    let start = Instant::now();
    let offered = gate.offer(&said);
    row(&[
        "L",
        "second-host",
        &format!("offer={offered}"),
        &format!("kept={}", gate.kept(&["harbor"])),
    ]);
    for _ in 0..40 {
        let work = gate.capture("work", json!({}));
        let seconds = format!("seconds={:.0}", start.elapsed().as_secs_f64());
        row(&["L", "second-host-asks", &seconds, &told(&work)]);
        if work["outcome"] == "work" {
            // Back into the queue by the answer that a host gives which has no model at hand, and then for good.
            let back = json!({"work_id": work["work_id"], "outcome": "cancelled"});
            row(&[
                "L",
                "hands-back-cancelled",
                &told(&gate.capture("result", back)),
            ]);
            break;
        }
        std::thread::sleep(std::time::Duration::from_secs(10));
    }
    std::thread::sleep(std::time::Duration::from_secs(3));
    let work = gate.work_until_idle();
    row(&[
        "L",
        "second-host-works",
        &work,
        &format!("kept={}", gate.kept(&["harbor"])),
    ]);
    gate.end();
}

const CAPTURE: [&str; 4] = ["find", "read", "capture", "infer"];

/// Hands in parts of 32 under the gateway until an `offer` is answered with another word than `accepted`, 40 offers at
/// most, and asks for no work: the parts that were accepted, and that word.
fn fill(gate: &mut Gate, name: &str) -> (usize, String) {
    for offers in 0..40 {
        let ids: Vec<String> = (0..32).map(|at| format!("{name}-{offers}-{at}")).collect();
        let texts: Vec<String> = (ids.iter())
            .map(|id| format!("The quay crew of {id} ties the orphan boat at dusk."))
            .collect();
        let parts: Vec<(&str, &str, &str)> = (ids.iter().zip(&texts))
            .map(|(id, text)| (id.as_str(), "user", text.as_str()))
            .collect();
        let answer = gate.offer(&parts);
        if answer != "accepted" {
            return (offers * 32, answer);
        }
    }
    (40 * 32, "accepted".to_owned())
}

/// A host that lost the name of its session with parts that wait: what the parts of the lost name cost the host's next
/// session, another reader of the workspace, and, at the daemon's bound, a reader of another workspace.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_q_parts_that_wait_under_a_lost_session_name() {
    let world = World::new();
    let root = world.root();
    let one = [(
        "turn-1",
        "user",
        "Always deploy the harbor service from the release branch.",
    )];
    let mut lost = Gate::of_capture(&root, "s-lost");
    let (parts, answer) = fill(&mut lost, "lost");
    row(&[
        "Q",
        "lost-session-fills",
        &format!("accepted_parts={parts}"),
        &format!("then={answer}"),
    ]);
    drop(lost);
    let mut next = Gate::of_capture(&root, "s-next");
    let offered = next.offer(&one);
    let work = told(&next.capture("work", json!({})));
    row(&[
        "Q",
        "next-session-same-reader",
        &format!("offer={offered}"),
        &format!("work={work}"),
    ]);
    let offered = next.offer(&one);
    row(&[
        "Q",
        "next-session-offers-again",
        &format!("offer={offered}"),
    ]);
    let mut other = Gate::bound(&root, "reader-2", "s-1", &CAPTURE);
    let offered = other.offer(&one);
    let work = other.work_until_idle();
    row(&[
        "Q",
        "another-reader-same-workspace",
        &format!("offer={offered}"),
        &work,
    ]);
    // Seven more readers of the workspace lose their session names the same way.
    let mut all = parts;
    for reader in 3..=9 {
        let mut gate = Gate::bound(&root, &format!("reader-{reader}"), "s-lost", &CAPTURE);
        let (parts, answer) = fill(&mut gate, &format!("lost{reader}"));
        all += parts;
        let reader = format!("reader-{reader}");
        row(&[
            "Q",
            "another-lost-session",
            &reader,
            &format!("accepted_parts={parts}"),
            &format!("then={answer}"),
            &format!("all={all}"),
        ]);
    }
    let mut far = Gate::bound_in(&root, "ws-h716-far", "reader-far", "s-1", &CAPTURE);
    let offered = far.offer(&one);
    let work = far.work_until_idle();
    row(&[
        "Q",
        "a-reader-of-another-workspace",
        &format!("offer={offered}"),
        &work,
        &format!("kept={}", far.kept(&["harbor"])),
    ]);
}

/// Behind one lost session name with a full queue: a restart of the daemon, and what gives the reader room again.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_r_room_again_behind_a_lost_session_name() {
    let mut world = World::new();
    let root = world.root();
    let one = [(
        "turn-1",
        "user",
        "Always deploy the harbor service from the release branch.",
    )];
    let mut lost = Gate::of_capture(&root, "s-lost");
    let (parts, answer) = fill(&mut lost, "lost");
    row(&[
        "R",
        "lost-session-fills",
        &format!("accepted_parts={parts}"),
        &format!("then={answer}"),
    ]);
    drop(lost);
    world.set(StoreState::Restarted);
    let mut next = Gate::of_capture(&root, "s-next");
    row(&[
        "R",
        "next-session-behind-a-restart",
        &format!("offer={}", next.offer(&one)),
    ]);
    // What the reader's own memory still takes meanwhile: an explicit write.
    let mut writer = Gate::bound(&root, PRINCIPAL, "s-next", &["find", "read", "write"]);
    let put = json!({"request_id": "w-put", "handle": writer.handle, "source": "memory", "write_id": "h716-put-1",
        "deadline_ms": 5000, "put": {"content": {"category": "DECISION", "summary": "harbor release branch",
        "rationale": ""}}});
    let answer = writer.process.exchange(&json!({ "write": put }));
    row(&[
        "R",
        "explicit-write-meanwhile",
        answer["outcome"].as_str().unwrap_or("no-word"),
    ]);
    // A host that still knows the lost name hands one piece back as `cancelled`, as one does that has no model at hand.
    let mut back = Gate::of_capture(&root, "s-lost");
    let work = back.capture("work", json!({}));
    let cancelled = json!({"work_id": work["work_id"], "outcome": "cancelled"});
    let result = told(&back.capture("result", cancelled));
    row(&[
        "R",
        "lost-name-cancels-a-piece",
        &told(&work),
        &result,
        &format!("offer-next={}", next.offer(&one)),
    ]);
    // It hands one piece back as `refused`.
    std::thread::sleep(std::time::Duration::from_secs(3));
    let work = back.capture("work", json!({}));
    let refused = json!({"work_id": work["work_id"], "outcome": "refused"});
    let result = told(&back.capture("result", refused));
    row(&[
        "R",
        "lost-name-refuses-a-piece",
        &told(&work),
        &result,
        &format!("offer-next={}", next.offer(&one)),
    ]);
    // It reads one piece with a model, which here states nothing.
    std::thread::sleep(std::time::Duration::from_secs(3));
    let work = back.capture("work", json!({}));
    let prompt: Value =
        serde_json::from_str(work["prompt"].as_str().unwrap_or("{}")).expect("a prompt");
    let asked = prompt["messages"].as_array().cloned().unwrap_or_default();
    let decisions: Vec<Value> = (asked.iter())
        .map(|message| json!({"message_id": message["id"], "memories": []}))
        .collect();
    let output = json!({"version": 1, "decisions": decisions}).to_string();
    let result = told(&back.capture(
        "result",
        json!({"work_id": work["work_id"], "output": output}),
    ));
    let read = format!("messages={}", asked.len());
    row(&[
        "R",
        "lost-name-reads-a-piece",
        &told(&work),
        &read,
        &result,
        &format!("offer-next={}", next.offer(&one)),
    ]);
    row(&[
        "R",
        "next-session-works",
        &next.work_until_idle(),
        &format!("kept={}", next.kept(&["harbor"])),
    ]);
}

/// The prototype's rule, on real processes of this build: a host that kept nothing hands in every record that the reader
/// may read, at its clock's orders, and then the floor at the first of them. Behind it the references are level with the
/// host's records, with no Find and no `retire`; a late hand-in of the earlier incarnation takes no effect, for a key that
/// the floor ended, for one that never stood and behind a restart of the daemon; the floor sent again is acknowledged; and
/// a `retire` of the floor's key takes the floor back. The expected words are the contract's for a key that stands
/// retired (`missing`) and for a reference that stands above (`changed`), worked from the rule by hand.
///
/// Rejects a floor that ends a reference handed in at or above it, one that leaves a reference below it, one that a
/// restart forgets, and one that answers `missing` for a key whose reference stands.
#[test]
fn a_floor_ends_what_a_pass_did_not_hand_in_and_refuses_the_earlier_incarnation() {
    if std::env::var_os("H716_HOST_BIN").is_some() {
        return;
    }
    let mut world = World::new();
    let (records, _) = history(&world);
    let root = world.root();
    let mut gate = Gate::of_references(&root);
    let mut count = Count::Clock(0);
    let first = count.next();
    let passed = pass(&mut gate, &records, &mut count, &mut List::new());
    assert!(
        passed.iter().all(|sent| sent.2.starts_with("written")),
        "{passed:?}"
    );
    assert_eq!(
        level(&mut gate, &records).0,
        2,
        "the deleted and the closed record stand"
    );
    assert_eq!(floor(&mut gate, first), (format!("written({FLOOR},0)"), 1));
    assert_eq!(level(&mut gate, &records).0, 0);
    let late = words(&[ALL, "lateword"]);
    assert_eq!(told(&gate.refer("k-deleted", 1, 1010, &late)), "missing");
    assert_eq!(told(&gate.refer("k-never", 1, 1011, &late)), "missing");
    assert_eq!(
        told(&gate.refer("k-level", 1, 1012, &late)),
        "changed(k-level,1)"
    );
    assert_eq!(floor(&mut gate, first), (format!("written({FLOOR},0)"), 1));
    assert_eq!(floor(&mut gate, first - 1).0, format!("changed({FLOOR},0)"));
    gate.end();
    world.set(StoreState::Restarted);
    let mut gate = Gate::of_references(&root);
    assert_eq!(told(&gate.refer("k-deleted", 1, 1013, &late)), "missing");
    assert_eq!(level(&mut gate, &records).0, 0);
    // At the floor and above it a hand-in takes effect, and the floor's own `retire` takes the floor back.
    assert_eq!(
        told(&gate.refer("k-never", 1, first, &late)),
        "written(k-never,1)"
    );
    assert_eq!(
        told(&gate.retire(FLOOR, 0, first)),
        format!("written({FLOOR},0)")
    );
    assert_eq!(
        told(&gate.refer("k-deleted", 1, 1014, &late)),
        "written(k-deleted,1)"
    );
    gate.end();
}

/// The store's own loss, which the README's paragraph on a host's references speaks of: the operator deletes the
/// workspace's memory under a daemon that runs, and the host is not told. The host then hands in every record that the
/// reader may read: at the orders of its list, at a count that begins anew, and at its clock's orders with the floor.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_s_store_that_lost_the_references() {
    for numbering in ["listed", "anew", "clock"] {
        let world = World::new();
        let (records, _) = history(&world);
        let root = world.root();
        // The host brings its references level while it has its list and its count, which goes on at 50001.
        let mut gate = Gate::of_references(&root);
        let mut count = Count::Kept(LAST_OF_HISTORY);
        let mut list = List::new();
        let passed = pass(&mut gate, &records, &mut count, &mut list);
        assert!(
            passed.iter().all(|sent| sent.2.starts_with("written")),
            "{passed:?}"
        );
        let retired = retire_what_a_find_names(&mut gate, &records, &mut count, &mut list);
        assert!(
            retired.iter().all(|sent| sent.2.starts_with("written")),
            "{retired:?}"
        );
        row(&[
            "S",
            numbering,
            "level-before",
            &level(&mut gate, &records).1,
        ]);
        gate.end();
        let mut delete = Command::new(host_bin());
        delete
            .args([
                "workspace",
                "delete-memory",
                "--workspace",
                WORKSPACE,
                "--operator",
                "o-1",
            ])
            .env_clear()
            .env("XDG_DATA_HOME", &root);
        let (status, line, said) = super::gateway_process::ended(delete);
        row(&[
            "S",
            numbering,
            "operator-deletes",
            &status.to_string(),
            line.trim(),
            said.trim(),
        ]);
        let mut gate = Gate::of_references(&root);
        row(&[
            "S",
            numbering,
            "behind-the-delete",
            &level(&mut gate, &records).1,
        ]);
        let from = mark(&world, &gate);
        let mut count = match numbering {
            "anew" => Count::Anew(0),
            _ => Count::Clock(0),
        };
        let first = count.next();
        let mut sent = Sent::new();
        for (key, record) in records.iter().filter(|(_, record)| record.open) {
            let order = match (numbering, list.get(key)) {
                ("listed", Some((_, order))) => *order,
                _ => count.next(),
            };
            let answer = told(&gate.refer(key, record.revision, order, &record.fields));
            sent.push((key.clone(), order, answer));
        }
        rows("S", numbering, "every-record-again", &sent);
        if numbering == "clock" {
            let (answer, sends) = floor(&mut gate, first);
            row(&[
                "S",
                numbering,
                "floor",
                &first.to_string(),
                &answer,
                &format!("sends={sends}"),
            ]);
        }
        let (_, text) = level(&mut gate, &records);
        row(&[
            "S",
            numbering,
            "behind-every-record-again",
            &cost(&world, &gate, from),
            &text,
        ]);
        gate.end();
    }
}

/// A floor that goes in parts, with a restart of the daemon between two of them, behind a pass that two gateways of the
/// host share: `H716_N` live records (100) and `H716_DEAD` deleted ones (12,000), of which a part of 10,000 is ended by
/// the first send.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_f_floor_in_parts_across_a_restart() {
    let (live, dead) = (number("H716_N", 100), number("H716_DEAD", 12_000));
    let mut world = World::new();
    let root = world.root();
    let mut gate = Gate::of_references(&root);
    let size = format!("n={live}\tdead={dead}");
    for at in 0..live + dead {
        let (key, word) = if at < live {
            (format!("r-{at:06}"), format!("w{at}x"))
        } else {
            (format!("d-{:06}", at - live), format!("dead{}x", at - live))
        };
        let answer = gate.refer(&key, 1, at + 1, &[ALL.to_owned(), word]);
        assert_eq!(told(&answer), format!("written({key},1)"));
    }
    // The suite's own end of a gateway refuses a log of more than a mebibyte, which this many lines pass.
    drop(gate);
    // The pass, its first half through one gateway and its second through another.
    let mut count = Count::Clock(0);
    let first = count.next();
    let mut written = 0;
    for half in [0..live / 2, live / 2..live] {
        let mut gate = Gate::of_references(&root);
        for at in half {
            let fields = [ALL.to_owned(), format!("w{at}x")];
            let answer = gate.refer(&format!("r-{at:06}"), 1, count.next(), &fields);
            written += u64::from(told(&answer).starts_with("written"));
        }
        gate.end();
    }
    row(&[
        "F",
        &size,
        "pass-through-two-gateways",
        &format!("written={written}/{live}"),
    ]);
    let mut gate = Gate::of_references(&root);
    let from = mark(&world, &gate);
    let answer = told(&gate.refer(FLOOR, 0, first, &[]));
    let sampled = number("H716_DEAD_STEP", 1);
    let standing = standing_dead(&mut gate, dead);
    let of_dead = format!("dead={standing} of each {sampled}th");
    row(&[
        "F",
        &size,
        "floor-first-send",
        &answer,
        &cost(&world, &gate, from),
        &of_dead,
    ]);
    let (live_named, _) = gate.find("w7x");
    row(&[
        "F",
        &size,
        "a-live-record-between-the-parts",
        &format!("named={}", live_named.len()),
    ]);
    drop(gate);
    world.set(StoreState::Restarted);
    let mut gate = Gate::of_references(&root);
    let from = mark(&world, &gate);
    let (answer, sends) = floor(&mut gate, first);
    let standing = standing_dead(&mut gate, dead);
    let of_dead = format!("dead={standing} of each {sampled}th");
    let sends = format!("sends={sends}");
    row(&[
        "F",
        &size,
        "floor-behind-a-restart",
        &answer,
        &sends,
        &cost(&world, &gate, from),
        &of_dead,
    ]);
    let late = told(&gate.refer("d-000001", 1, 5, &[ALL.to_owned(), "lateword".to_owned()]));
    let (live_named, _) = gate.find("w7x");
    row(&[
        "F",
        &size,
        "behind-the-floor",
        &format!("late-refer={late}"),
        &format!("live-named={}", live_named.len()),
    ]);
}
/// A host whose gateway ends while its model reads a piece: the `result` that it hands back on a new gateway of the same
/// session name, at once and a second time, and what it is given to read then.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_g_result_behind_a_gateway_that_ended() {
    let world = World::new();
    let root = world.root();
    let said = [(
        "turn-1",
        "user",
        "Always deploy the harbor service from the release branch.",
    )];
    let mut gate = Gate::of_capture(&root, "s-1");
    let offered = gate.offer(&said);
    let work = gate.capture("work", json!({}));
    row(&[
        "G",
        "first-gateway",
        &format!("offer={offered}"),
        &told(&work),
        &format!("lease_ms={}", work["lease_ms"]),
    ]);
    let prompt: Value =
        serde_json::from_str(work["prompt"].as_str().unwrap_or("{}")).expect("a prompt");
    let asked = prompt["messages"].as_array().cloned().unwrap_or_default();
    let decision = |message: &Value| {
        let text = &message["text"];
        let memory =
            json!({"category": "CONFIG_VALUES", "content": text, "quote": text, "speaker": "user"});
        json!({"message_id": message["id"], "memories": [memory]})
    };
    let decisions: Vec<Value> = asked.iter().map(decision).collect();
    let output = json!({"version": 1, "decisions": decisions}).to_string();
    let result = json!({"work_id": work["work_id"], "output": output});
    gate.end();
    let mut gate = Gate::of_capture(&root, "s-1");
    let first = told(&gate.capture("result", result.clone()));
    let second = told(&gate.capture("result", result));
    row(&[
        "G",
        "second-gateway-hands-the-result-back",
        &first,
        &second,
        &format!("kept={}", gate.kept(&["harbor"])),
    ]);
    std::thread::sleep(std::time::Duration::from_secs(12));
    let work = gate.work_until_idle();
    row(&[
        "G",
        "second-gateway-asks-for-work",
        &work,
        &format!("kept={}", gate.kept(&["harbor"])),
    ]);
    gate.end();
}
/// A host whose gateway is ended by force while its model reads a piece, and that asks for work again on a new gateway of
/// the same session name, as the contract's action for a `work` has it: when the piece is given out again, and what the
/// first reading's `result` is answered under its own lease and under the new one.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_h_work_asked_again_behind_a_gateway_ended_by_force() {
    let world = World::new();
    let root = world.root();
    let said = [(
        "turn-1",
        "user",
        "Always deploy the harbor service from the release branch.",
    )];
    let mut gate = Gate::of_capture(&root, "s-1");
    let offered = gate.offer(&said);
    let first = gate.capture("work", json!({}));
    row(&[
        "H",
        "first-gateway",
        &format!("offer={offered}"),
        &told(&first),
        &format!("lease_ms={}", first["lease_ms"]),
    ]);
    drop(gate);
    let mut gate = Gate::of_capture(&root, "s-1");
    let start = Instant::now();
    let mut second = Value::Null;
    for _ in 0..120 {
        let work = gate.capture("work", json!({}));
        if work["outcome"] == "work" {
            let seconds = format!("seconds={:.1}", start.elapsed().as_secs_f64());
            let same = format!("same_prompt={}", work["prompt"] == first["prompt"]);
            row(&[
                "H",
                "second-gateway-is-given-the-piece-again",
                &seconds,
                &same,
            ]);
            second = work;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    let prompt: Value =
        serde_json::from_str(first["prompt"].as_str().unwrap_or("{}")).expect("a prompt");
    let asked = prompt["messages"].as_array().cloned().unwrap_or_default();
    let decision = |message: &Value| {
        let text = &message["text"];
        let memory =
            json!({"category": "CONFIG_VALUES", "content": text, "quote": text, "speaker": "user"});
        json!({"message_id": message["id"], "memories": [memory]})
    };
    let decisions: Vec<Value> = asked.iter().map(decision).collect();
    let output = json!({"version": 1, "decisions": decisions}).to_string();
    let under_first = json!({"work_id": first["work_id"], "output": output});
    let under_second = json!({"work_id": second["work_id"], "output": output});
    let first = told(&gate.capture("result", under_first));
    let second = told(&gate.capture("result", under_second));
    let answers = format!("under-the-first-lease={first}\tunder-the-second-lease={second}");
    row(&[
        "H",
        "the-first-reading-handed-back",
        &answers,
        &format!("kept={}", gate.kept(&["harbor"])),
    ]);
    gate.end();
}
/// A host that kept nothing and takes each order from the record itself: the stamp of the state that it hands in (its
/// fields and its grant), as `make` reads a file's time. An unchanged record has the order that it was handed in at, a
/// changed or newly granted one a later stamp, and a `retire` the clock's. Two passes, as behind two restarts.
#[test]
#[ignore = "a run of outside seat h716: it prints its rows and holds no expectation of the product"]
fn h716_n_orders_from_the_records_own_stamps() {
    let world = World::new();
    let (records, _) = history(&world);
    let stamps: BTreeMap<&str, u64> = [
        ("k-level", 1001),
        ("k-rev", 1003),
        ("k-busy", 60_001),
        ("k-fields", 60_002),
        ("k-new", 60_004),
        ("k-regranted", 60_005),
    ]
    .into();
    let mut gate = Gate::of_references(&world.root());
    for pass in ["first-pass", "second-pass"] {
        let from = mark(&world, &gate);
        let mut sent = Sent::new();
        for (key, record) in records.iter().filter(|(_, record)| record.open) {
            let order = stamps[key.as_str()];
            let answer = told(&gate.refer(key, record.revision, order, &record.fields));
            sent.push((key.clone(), order, answer));
        }
        rows("N", "record", pass, &sent);
        let of_pass = cost(&world, &gate, from);
        let (_, text) = level(&mut gate, &records);
        row(&["N", "record", &format!("behind-{pass}"), &of_pass, &text]);
        if pass == "first-pass" {
            let mut clock = Count::Clock(0);
            let retired =
                retire_what_a_find_names(&mut gate, &records, &mut clock, &mut List::new());
            rows("N", "record", "retire-named", &retired);
            let (_, text) = level(&mut gate, &records);
            row(&["N", "record", "behind-retire-named", &text]);
        }
    }
    gate.end();
}
/// The prototype's second rule, on real processes of this build: a hand-in whose fields are those that stand owes no
/// truncation of the store's log, and the words still leave the data root with the hand-in that changes them or the
/// `retire` that ends them. The word of a reference that stands is found, which shows that the scan sees.
///
/// Rejects a build that owes no truncation behind a changed field or behind a `retire` of a reference that was handed
/// in again with equal fields, which would leave the earlier words in the log.
#[test]
fn the_words_of_a_reference_handed_in_again_with_equal_fields_leave_with_its_change_or_its_retire()
{
    if std::env::var_os("H716_HOST_BIN").is_some() {
        return;
    }
    let world = World::new();
    let root = world.root();
    let mut gate = Gate::of_references(&root);
    let places = |word: &str| super::data_files::scan(&root, word, &[]).len();
    let (kept, ended, changed) = ("marlstone", "quillwort", "fenberry");
    for (key, word) in [("k-kept", kept), ("k-ended", ended), ("k-changed", changed)] {
        for order in [1, 2] {
            let answer = told(&gate.refer(key, 1, order, &words(&[ALL, word])));
            assert_eq!(answer, format!("written({key},1)"), "at order {order}");
        }
    }
    assert!([kept, ended, changed].iter().all(|word| places(word) > 0));
    assert_eq!(told(&gate.retire("k-ended", 1, 2)), "written(k-ended,1)");
    let later = words(&[ALL, "brackenmoor"]);
    assert_eq!(
        told(&gate.refer("k-changed", 1, 3, &later)),
        "written(k-changed,1)"
    );
    assert_eq!((places(ended), places(changed)), (0, 0));
    assert!(places(kept) > 0 && places("brackenmoor") > 0);
    gate.end();
}
