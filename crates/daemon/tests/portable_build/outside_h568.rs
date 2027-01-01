//! Outside seat h568 (explore, fields), for the source's statement O4.2: the word "disposable" taken at its letter.
//! What the daemon's copy of a host's records, the references of `host_references`, holds behind reconciliations in
//! place that a copy made anew of the same records does not hold, and what making the copy anew costs and gives back.
//! This file measures, on real processes: `eidnara-host` as the daemon and as the gateway over a data root of each
//! run's own, and a made-up host. It is no test of the product and lands with no ticket; each run is ignored and prints
//! its rows behind `H568`. The rig and the gateway are those of outside seat h529's file, which this one follows.
//!
//! `CARGO_PROFILE_RELEASE_DEBUG_ASSERTIONS=true cargo test --release --locked -p daemon --all-features --test portable_build h568_ -- --ignored --nocapture --test-threads=1`
//!
//! `H568_BIN` names another `eidnara-host` to run as the daemon and the gateway; `H568_SIZES` the numbers of records;
//! `H568_HISTORIES` the histories of the copies, as `fresh`, `changed:<rounds>` and `deleted:<rounds>`.

use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use portable_conformance::{BuildProvider, Launch, Provider as _, StoreState};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::gateway_process::{GatewayProcess, handle_of, private_dir};

const WORKSPACE: &str = "ws-h568";
const PRINCIPAL: &str = "p-1";
const SOURCE: &str = "host_references";
/// A word that every record's fields hold, so that one Find names every reference that stands, up to its limit.
const EVERY: &str = "harbor";
/// The most results of one Find.
const LIMIT: usize = 32;

/// The program that runs as the daemon and as the gateway.
fn bin() -> PathBuf {
    std::env::var_os("H568_BIN").map_or_else(|| PathBuf::from(super::BIN), PathBuf::from)
}

/// A data root of the run's own with the daemon over it. The provider stands first, so that it ends ahead of the
/// directory: a provider whose data root is gone leaves its daemon up.
struct Rig {
    provider: BuildProvider,
    dir: PathBuf,
    /// The directory where it is the run's own and goes with the rig.
    _temp: Option<tempfile::TempDir>,
}

impl Rig {
    fn new() -> Self {
        let temp = private_dir();
        Self::over(temp.path().to_path_buf(), Some(temp))
    }

    /// A rig in a directory that stays behind it: made where it is not there, and taken up as it stands where it is.
    fn at(dir: &Path) -> Self {
        if !dir.exists() {
            (std::fs::DirBuilder::new().mode(0o700).recursive(true))
                .create(dir)
                .expect("the rig's directory");
        }
        Self::over(dir.to_path_buf(), None)
    }

    fn over(dir: PathBuf, temp: Option<tempfile::TempDir>) -> Self {
        let at = |name: &str| dir.join(name);
        if !at("launcher").exists() {
            Self::furnish(&dir);
        }
        let launch = Launch {
            launcher: at("launcher"),
            start_args: vec!["--payload-dir".into(), at("payload").into_os_string()],
            env: vec![
                ("EIDNARA_HOST_TEST_PHASE_CAP_MS".into(), "30000".into()),
                ("EIDNARA_HOST_TEST_ALLOW_SELF_EXEC".into(), "1".into()),
            ],
        };
        let mut provider = BuildProvider::new(launch, &at("data")).expect("the provider");
        provider.open(None).expect("the build starts");
        Self {
            provider,
            dir,
            _temp: temp,
        }
    }

    /// The development payload, the data root and the launcher of a new rig.
    fn furnish(dir: &Path) {
        let at = |name: &str| dir.join(name);
        std::fs::create_dir_all(at("payload/bin")).expect("the payload's directory");
        let program = |path: &Path, text: &str| {
            let mut options = std::fs::OpenOptions::new();
            let file = options.write(true).create_new(true).mode(0o700).open(path);
            std::io::Write::write_all(&mut file.expect("a new program"), text.as_bytes())
                .expect("the program's text");
        };
        program(&at("payload/bin/tool"), "#dev-binary-bytes");
        std::fs::write(at("payload/notices.txt"), b"dev notices").expect("the payload's notices");
        (std::fs::DirBuilder::new().mode(0o700))
            .create(at("data"))
            .expect("the data root");
        let bin = bin();
        let bin = bin.to_str().expect("a UTF-8 path");
        program(
            &at("launcher.sh"),
            &format!("#!/bin/sh\nexec '{bin}' \"$@\"\n"),
        );
        // Another process makes the program, as the suite's own launcher is made: one held open for writing starts not.
        let made = (Command::new("install").args(["-T", "-m", "700"]))
            .args([at("launcher.sh"), at("launcher")])
            .status();
        assert!(made.expect("`install` runs").success());
    }

    fn data_root(&self) -> PathBuf {
        std::fs::canonicalize(self.dir.join("data")).expect("the data root resolves")
    }

    /// The daemon stops and comes back over the same data root.
    fn restart(&mut self) {
        (self.provider.set_store(&StoreState::Restarted)).expect("the daemon's restart");
    }

    /// The daemon stops, until the next [`Self::restart`].
    fn down(&mut self) {
        (self.provider.set_store(&StoreState::Unavailable)).expect("the daemon's stop");
    }

    fn store_dir(&self) -> PathBuf {
        self.data_root().join("eidnara/context/kernel")
    }

    /// The bytes of the Kernel store's file. Read behind a restart, the file holds what the daemon wrote ahead of it:
    /// the log beside it is folded in when the daemon ends, and its own bytes come and go with the writes.
    fn store_bytes(&self) -> u64 {
        let file = self.store_dir().join("kernel.sqlite");
        std::fs::metadata(file).map_or(0, |metadata| metadata.len())
    }

    /// The rows of the store's table of decisions that are of the references' domain, all and live, and the commits
    /// of the store, read from a copy of the store's file and of its log that is taken while no request is at work.
    /// The log goes with the file: the newest commits stand in it until the daemon folds it in.
    fn rows(&self) -> (i64, i64, i64) {
        let copy = self.dir.join("kernel-copy.sqlite");
        let log = self.dir.join("kernel-copy.sqlite-wal");
        std::fs::copy(self.store_dir().join("kernel.sqlite"), &copy)
            .expect("a copy of the store's file");
        // The log is not there where the daemon has folded it in.
        std::fs::copy(self.store_dir().join("kernel.sqlite-wal"), &log).ok();
        // The copy is opened for writing, so that the engine can read the log's commits into it.
        let store = rusqlite::Connection::open(&copy).expect("the copy opens");
        let count = |sql: &str| -> i64 { store.query_row(sql, [], |row| row.get(0)).unwrap_or(-1) };
        let of_domain =
            "SELECT COUNT(*) FROM decisions d JOIN object_registry o ON o.object_id=d.object_id
             WHERE o.domain_id='host-references'";
        let rows = (
            count(of_domain),
            count(&format!("{of_domain} AND d.invalidated_commit_seq IS NULL")),
            count("SELECT COUNT(*) FROM commit_log"),
        );
        drop(store);
        for name in [
            "kernel-copy.sqlite",
            "kernel-copy.sqlite-wal",
            "kernel-copy.sqlite-shm",
        ] {
            // One that is not there is as good as gone.
            std::fs::remove_file(self.dir.join(name)).ok();
        }
        rows
    }
}

static SENT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// A bound gateway of the host for one reader.
struct Gateway {
    process: GatewayProcess,
    handle: String,
}

impl Gateway {
    fn bound(root: &Path) -> Self {
        Self::bound_as(root, WORKSPACE, PRINCIPAL)
    }

    fn bound_as(root: &Path, workspace: &str, principal: &str) -> Self {
        let request = json!({"bind": {"request_id": "b-1", "versions": [2], "workspace": workspace,
            "principal": principal, "host_session": "s-1", "sources": ["memory", SOURCE],
            "operations": ["find", "read", "write"]}});
        let mut command = Command::new(bin());
        command
            .arg("gateway")
            .env_clear()
            .env("XDG_DATA_HOME", root);
        let mut process = GatewayProcess::spawn(command);
        let handle = handle_of(&process.exchange(&request), "b-1");
        Self { process, handle }
    }

    /// The outcome of a `write` of `form`, and how long its answer took.
    fn write(&mut self, form: (&str, Value)) -> (String, Duration) {
        self.write_to(SOURCE, form)
    }

    /// A memory of `summary`, put through the gateway as the binding's principal, and the outcome.
    fn put(&mut self, summary: &str) -> String {
        let content = json!({"category": "FACT", "summary": summary, "rationale": ""});
        self.write_to("memory", ("put", json!({ "content": content })))
            .0
    }

    fn write_to(&mut self, source: &str, form: (&str, Value)) -> (String, Duration) {
        let number = SENT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let write_id = format!("h568-{}-{number}", std::process::id());
        let mut request = json!({"request_id": format!("w-{number}"), "handle": self.handle, "source": source,
            "write_id": write_id, "deadline_ms": 5000});
        request[form.0] = form.1;
        let begun = Instant::now();
        let answer = self.process.exchange(&json!({ "write": request }));
        let took = begun.elapsed();
        let outcome = answer["outcome"].as_str();
        (
            outcome.unwrap_or_else(|| panic!("{answer}")).to_owned(),
            took,
        )
    }

    fn refer(
        &mut self,
        key: &str,
        revision: u64,
        order: u64,
        fields: &[String],
    ) -> (String, Duration) {
        let form = json!({"key": key, "revision": revision, "order": order, "fields": fields});
        self.write(("refer", form))
    }

    fn retire(&mut self, key: &str, revision: u64, order: u64) -> (String, Duration) {
        self.write((
            "retire",
            json!({"key": key, "revision": revision, "order": order}),
        ))
    }

    /// The end of the pass `number`, sent again while the answer leaves it owed, as the prototype answers an end that
    /// had more to retire than one commit's part: the last answer, how many were sent, the time of them all and the
    /// longest of them.
    fn end_pass(&mut self, number: u64) -> (String, usize, Duration, Duration) {
        let (mut parts, mut whole, mut longest) = (0, Duration::ZERO, Duration::ZERO);
        loop {
            let (told, took) = self.retire("eidnara.pass/end", 0, number);
            parts += 1;
            whole += took;
            longest = longest.max(took);
            if told != "changed" {
                return (told, parts, whole, longest);
            }
        }
    }

    /// The keys that a Find of `query` over `sources` names, what the answer says of the sources word for word, and
    /// how long the answer took.
    fn find(&mut self, query: &str, sources: &[&str]) -> (Vec<String>, String, Duration) {
        let number = SENT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let request = json!({"find": {"request_id": format!("f-{number}"), "handle": self.handle,
            "query": query, "sources": sources, "limit": LIMIT, "deadline_ms": 5000}});
        let begun = Instant::now();
        let answer = self.process.exchange(&request);
        let took = begun.elapsed();
        let Some(results) = answer["results"].as_array() else {
            let mut told = answer.clone();
            told.as_object_mut().map(|told| told.remove("request_id"));
            return (Vec::new(), told.to_string(), took);
        };
        let keys = results
            .iter()
            .map(|result| result["key"].as_str().expect("a key").to_owned());
        (keys.collect(), answer["sources"].to_string(), took)
    }
}

fn key_of(number: usize) -> String {
    format!("rec-{number:06}")
}

/// The one field that the record `number` holds at the end of every history: the word that every record holds, a word
/// of the record's own and the word of the last version.
fn final_fields(number: usize) -> Vec<String> {
    vec![format!("{EVERY} gate{number:06} final")]
}

/// The field of the record at an earlier version of it.
fn version_fields(number: usize, version: usize) -> Vec<String> {
    vec![format!("{EVERY} gate{number:06} ver{version}")]
}

/// The key and the field of a record of an earlier generation, which the host deleted since.
fn gone(generation: usize, number: usize) -> (String, Vec<String>) {
    (
        format!("old{generation}-{number:06}"),
        vec![format!("{EVERY} tomb{generation}x{number:06}")],
    )
}

/// How a copy came to hold its references: handed in once; handed in and then changed in `rounds` rounds, each record
/// in each; or behind `rounds` generations of as many other records that were each handed in and then deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum History {
    Fresh,
    Changed(usize),
    Deleted(usize),
}

impl History {
    fn parse(word: &str) -> Self {
        let rounds = |text: &str| text.parse().expect("a number of rounds");
        match word.split_once(':') {
            None if word == "fresh" => Self::Fresh,
            Some(("changed", text)) => Self::Changed(rounds(text)),
            Some(("deleted", text)) => Self::Deleted(rounds(text)),
            _ => panic!("no history: {word}"),
        }
    }

    fn name(self) -> String {
        match self {
            Self::Fresh => "fresh".to_owned(),
            Self::Changed(rounds) => format!("changed:{rounds}"),
            Self::Deleted(rounds) => format!("deleted:{rounds}"),
        }
    }
}

/// The made-up host's side of a copy: its count of hand-ins, and of each record that stands its revision and the order
/// of its newest hand-in.
struct Host {
    order: u64,
    standing: Vec<(u64, u64)>,
    writes: u64,
}

impl Host {
    fn next(&mut self) -> u64 {
        self.order += 1;
        self.writes += 1;
        self.order
    }

    /// The host's side behind [`Self::build`], with nothing sent.
    fn behind(size: usize, history: History) -> Self {
        let (rounds, revision, writes) = match history {
            History::Fresh => (0, 1, size),
            History::Changed(rounds) => (rounds, rounds + 1, (rounds + 1) * size),
            History::Deleted(rounds) => (rounds, 1, (2 * rounds + 1) * size),
        };
        let base = rounds * size;
        Self {
            order: (base + size) as u64,
            standing: (1..=size)
                .map(|number| (revision as u64, (base + number) as u64))
                .collect(),
            writes: writes as u64,
        }
    }

    /// Brings a copy to the `size` records of the end by `history`, each write one request of the gateway.
    fn build(gateway: &mut Gateway, size: usize, history: History) -> Self {
        let mut host = Self {
            order: 0,
            standing: Vec::with_capacity(size),
            writes: 0,
        };
        let written =
            |told: (String, Duration), what: &str| assert_eq!(told.0, "written", "{what}");
        match history {
            History::Fresh => {}
            History::Changed(rounds) => {
                for version in 1..=rounds {
                    for number in 1..=size {
                        let order = host.next();
                        let fields = version_fields(number, version);
                        written(
                            gateway.refer(&key_of(number), version as u64, order, &fields),
                            "a version",
                        );
                    }
                }
            }
            History::Deleted(rounds) => {
                for generation in 1..=rounds {
                    let mut orders = Vec::with_capacity(size);
                    for number in 1..=size {
                        let (key, fields) = gone(generation, number);
                        orders.push(host.next());
                        written(
                            gateway.refer(&key, 1, host.order, &fields),
                            "a record that goes",
                        );
                    }
                    for (number, order) in (1..=size).zip(orders) {
                        host.writes += 1;
                        written(
                            gateway.retire(&gone(generation, number).0, 1, order),
                            "its retirement",
                        );
                    }
                }
            }
        }
        let revision = match history {
            History::Changed(rounds) => rounds as u64 + 1,
            _ => 1,
        };
        for number in 1..=size {
            let order = host.next();
            written(
                gateway.refer(&key_of(number), revision, order, &final_fields(number)),
                "the last hand-in",
            );
            host.standing.push((revision, order));
        }
        let told = Self::behind(size, history);
        assert_eq!(
            (host.order, &host.standing, host.writes),
            (told.order, &told.standing, told.writes)
        );
        host
    }
}

/// The median, the least and the most of `times`, in microseconds.
fn spread(mut times: Vec<Duration>) -> String {
    times.sort();
    let micros = |time: &Duration| time.as_micros();
    let (Some(least), Some(most)) = (times.first(), times.last()) else {
        return "-".to_owned();
    };
    format!(
        "{}\t{}\t{}",
        micros(&times[times.len() / 2]),
        micros(least),
        micros(most)
    )
}

/// A short name of a list of keys, so that two copies' answers to one Find can be held equal in a row.
fn named(keys: &[String]) -> String {
    let mut hasher = Sha256::new();
    for key in keys {
        hasher.update(key.as_bytes());
        hasher.update([0]);
    }
    let digest = hasher.finalize();
    format!(
        "{}:{}",
        keys.len(),
        digest
            .iter()
            .take(4)
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    )
}

/// The numbers of the records whose own words the Finds of a copy ask for, spread over the records.
fn sample(size: usize, count: usize) -> Vec<usize> {
    (0..count)
        .map(|step| 1 + step * (size - 1) / (count - 1).max(1))
        .collect()
}

/// What a copy holds and what its requests cost behind a restart of the daemon, printed as rows. The requests that
/// write come last, so that every Find reads the copy as its history left it.
fn measure(rig: &mut Rig, size: usize, history: History, host: &mut Host, built: Duration) {
    let name = history.name();
    rig.restart();
    // `H568_WITH_MEMORY`: the workspace also holds memory, one that another principal wrote and one of this one's;
    // the other principal holds a reference of its own, and so does a principal of another workspace, with a memory.
    if std::env::var_os("H568_WITH_MEMORY").is_some() {
        let mut other = Gateway::bound_as(&rig.data_root(), WORKSPACE, "p-2");
        let mut own = Gateway::bound(&rig.data_root());
        let mut far = Gateway::bound_as(&rig.data_root(), "ws-h568-far", "p-9");
        let one = |word: &str| vec![format!("quay {word}")];
        let puts = [
            other.put("a lantern that the second principal wrote"),
            own.put("a lantern that the first principal wrote"),
            far.put("a lantern of another workspace"),
            other.refer("p2-own", 1, 1, &one("second")).0,
            far.refer("far-own", 1, 1, &one("far")).0,
        ];
        let (found, report, _) = own.find("lantern", &["memory"]);
        let (theirs, _, _) = other.find("lantern", &["memory"]);
        println!(
            "H568\twith-memory\t{size}\t{name}\tputs={puts:?}\tp-1 finds {} of `lantern`\tp-2 finds {}\t{report}",
            found.len(),
            theirs.len(),
        );
        drop((other, own, far));
        rig.restart();
    }
    let (all, live, commits) = rig.rows();
    let bytes = rig.store_bytes();
    let mut gateway = Gateway::bound(&rig.data_root());
    let sources = [SOURCE];
    let (first_keys, first_report, first) = gateway.find("gate000001", &sources);
    println!(
        "H568\tcopy\t{size}\t{name}\twrites={}\tbuilt_ms={}\trows_all={all}\trows_live={live}\tcommits={commits}\tstore_bytes={bytes}\tfirst_find_us={}\tfirst={}\t{first_report}",
        host.writes,
        built.as_millis(),
        first.as_micros(),
        named(&first_keys),
    );
    // A word that no record holds.
    let (mut none, mut report) = (Vec::new(), String::new());
    for _ in 0..21 {
        let (found, told, took) = gateway.find("nosuchword", &sources);
        assert!(found.is_empty());
        none.push(took);
        report = told;
    }
    println!(
        "H568\tfind-none\t{size}\t{name}\t{}\t{report}",
        spread(none)
    );
    // The same word asked of memory alone, of which the store holds none.
    let (mut memory, mut report) = (Vec::new(), String::new());
    for _ in 0..21 {
        let (found, told, took) = gateway.find("gate000001", &["memory"]);
        assert!(found.is_empty());
        memory.push(took);
        report = told;
    }
    println!(
        "H568\tfind-memory\t{size}\t{name}\t{}\t{report}",
        spread(memory)
    );
    // The same Find by another principal of the workspace, for whom no reference stands.
    let mut other = Gateway::bound_as(&rig.data_root(), WORKSPACE, "p-2");
    let (mut memory, mut report) = (Vec::new(), String::new());
    for _ in 0..21 {
        let (found, told, took) = other.find("gate000001", &["memory"]);
        assert!(found.is_empty());
        memory.push(took);
        report = told;
    }
    println!(
        "H568\tfind-memory-p2\t{size}\t{name}\t{}\t{report}",
        spread(memory)
    );
    drop(other);
    // And by a principal of another workspace of the same data root.
    let mut far = Gateway::bound_as(&rig.data_root(), "ws-h568-far", "p-9");
    let (mut memory, mut report) = (Vec::new(), String::new());
    for _ in 0..21 {
        let (found, told, took) = far.find("gate000001", &["memory"]);
        assert!(found.is_empty());
        memory.push(took);
        report = told;
    }
    println!(
        "H568\tfind-memory-far\t{size}\t{name}\t{}\t{report}",
        spread(memory)
    );
    drop(far);
    if size == 0 {
        return;
    }
    // A record's own word names that record alone.
    let mut own = Vec::new();
    let mut report = String::new();
    let mut wrong = 0;
    for _ in 0..3 {
        for number in sample(size, 15) {
            let (keys, told, took) = gateway.find(&format!("gate{number:06}"), &sources);
            wrong += usize::from(keys != [key_of(number)]);
            own.push(took);
            report = told;
        }
    }
    println!(
        "H568\tfind-own\t{size}\t{name}\t{}\twrong={wrong}\t{report}",
        spread(own)
    );
    // The word that every record holds names the limit's first keys.
    let (mut every, mut keys, mut report) = (Vec::new(), Vec::new(), String::new());
    for _ in 0..7 {
        let (found, told, took) = gateway.find(EVERY, &sources);
        every.push(took);
        (keys, report) = (found, told);
    }
    println!(
        "H568\tfind-every\t{size}\t{name}\t{}\tkeys={}\t{report}",
        spread(every),
        named(&keys)
    );
    // A hand-in equal to the one that stands, a hand-in at a new order, and a retirement. `H568_NO_WRITES` leaves
    // them out, so that a copy that stays is read again as it stood.
    if std::env::var_os("H568_NO_WRITES").is_some() {
        return;
    }
    let picked = sample(size, 30);
    let mut equal = Vec::new();
    for &number in &picked {
        let (revision, order) = host.standing[number - 1];
        let (told, took) = gateway.refer(&key_of(number), revision, order, &final_fields(number));
        assert_eq!(told, "written");
        equal.push(took);
    }
    println!("H568\trefer-equal\t{size}\t{name}\t{}", spread(equal));
    let mut anew = Vec::new();
    for &number in &picked {
        let (revision, _) = host.standing[number - 1];
        let order = host.next();
        let (told, took) = gateway.refer(&key_of(number), revision, order, &final_fields(number));
        assert_eq!(told, "written");
        host.standing[number - 1] = (revision, order);
        anew.push(took);
    }
    println!("H568\trefer-new\t{size}\t{name}\t{}", spread(anew));
    let mut retired = Vec::new();
    for &number in &picked {
        let (revision, order) = host.standing[number - 1];
        let (told, took) = gateway.retire(&key_of(number), revision, order);
        assert_eq!(told, "written");
        retired.push(took);
    }
    println!("H568\tretire\t{size}\t{name}\t{}", spread(retired));
}

fn sizes() -> Vec<usize> {
    let text = std::env::var("H568_SIZES").unwrap_or_else(|_| "1000".to_owned());
    text.split(',')
        .map(|size| size.parse().expect("a size"))
        .collect()
}

/// Where a copy's rig stands for a run in two stages, under `H568_ROOTS`.
fn root_of(size: usize, history: History) -> Option<PathBuf> {
    let roots = std::env::var_os("H568_ROOTS")?;
    Some(PathBuf::from(roots).join(format!("{size}-{}", history.name().replace(':', "-"))))
}

/// A copy of each history over a data root of its own, measured behind a restart. With `H568_ROOTS` and
/// `H568_STAGE=build` the copy is made in a directory that stays and is not measured, so that several are made at
/// once; with `H568_STAGE=measure` each is taken up where it stands, measured with nothing beside it, and deleted
/// unless `H568_KEEP` is set.
#[test]
#[ignore = "a measurement of outside seat h568; it prints rows and holds nothing"]
fn h568_copies() {
    let histories = std::env::var("H568_HISTORIES")
        .unwrap_or_else(|_| "fresh,changed:1,changed:3,deleted:1,deleted:3,fresh".to_owned());
    let stage = std::env::var("H568_STAGE").unwrap_or_default();
    for size in sizes() {
        for history in histories.split(',').map(History::parse) {
            let root = root_of(size, history);
            if stage == "measure" {
                let root = root.expect("H568_ROOTS names the copies");
                let built: u64 = std::fs::read_to_string(root.join("built-ms.txt"))
                    .expect("the copy was made")
                    .trim()
                    .parse()
                    .expect("milliseconds");
                // The provider takes no data root that holds a store, so the copy's stores go under a new one's daemon
                // while it is down, as a store that is put back does.
                let mut rig = Rig::new();
                rig.down();
                let kept = root.join("data/eidnara/context");
                let stores = rig.data_root().join("eidnara/context");
                shell(
                    "rm -rf \"${1:?}\" && cp -a \"${2:?}\" \"$1\"",
                    &[&stores, &kept],
                );
                let mut host = Host::behind(size, history);
                measure(
                    &mut rig,
                    size,
                    history,
                    &mut host,
                    Duration::from_millis(built),
                );
                drop(rig);
                if std::env::var_os("H568_KEEP").is_none() {
                    println!("H568\tdeletes\t{}", root.display());
                    std::fs::remove_dir_all(&root).expect("the copy's directory goes");
                }
                continue;
            }
            let mut rig = root.as_deref().map_or_else(Rig::new, Rig::at);
            let begun = Instant::now();
            let mut gateway = Gateway::bound(&rig.data_root());
            let mut host = Host::build(&mut gateway, size, history);
            let built = begun.elapsed();
            drop(gateway);
            if stage == "build" {
                let root = root.expect("H568_ROOTS names the copies");
                std::fs::write(root.join("built-ms.txt"), built.as_millis().to_string())
                    .expect("the time");
                println!(
                    "H568\tbuilt\t{size}\t{}\twrites={}\tbuilt_ms={}",
                    history.name(),
                    host.writes,
                    built.as_millis()
                );
                continue;
            }
            measure(&mut rig, size, history, &mut host, built);
        }
    }
}

/// One pass of a host that hands every record in again as it stands, over a copy that holds each: what the pass
/// takes and what it leaves in the store, each read behind a restart of the daemon. With `H568_ROOTS` the copy is
/// the fresh one that stage `build` of [`h568_copies`] left there, taken up under a new daemon.
#[test]
#[ignore = "a measurement of outside seat h568; it prints rows and holds nothing"]
fn h568_equal_pass() {
    for size in sizes() {
        let mut rig = Rig::new();
        let host = if let Some(root) = root_of(size, History::Fresh) {
            rig.down();
            let kept = root.join("data/eidnara/context");
            let stores = rig.data_root().join("eidnara/context");
            shell(
                "rm -rf \"${1:?}\" && cp -a \"${2:?}\" \"$1\"",
                &[&stores, &kept],
            );
            Host::behind(size, History::Fresh)
        } else {
            let mut gateway = Gateway::bound(&rig.data_root());
            Host::build(&mut gateway, size, History::Fresh)
        };
        rig.restart();
        let before = (rig.rows(), rig.store_bytes());
        let mut gateway = Gateway::bound(&rig.data_root());
        let begun = Instant::now();
        let mut times = Vec::with_capacity(size);
        for number in 1..=size {
            let (revision, order) = host.standing[number - 1];
            let (told, took) =
                gateway.refer(&key_of(number), revision, order, &final_fields(number));
            assert_eq!(told, "written");
            times.push(took);
        }
        let pass = begun.elapsed();
        let (keys, report, _) = gateway.find(EVERY, &[SOURCE]);
        drop(gateway);
        rig.restart();
        let after = (rig.rows(), rig.store_bytes());
        println!(
            "H568\tequal-pass\t{size}\tpass_ms={}\teach_us\t{}\tcommits {} -> {}\trows_live {} -> {}\tstore_bytes {} -> {}\tbytes_each={}\tkeys={}\t{report}",
            pass.as_millis(),
            spread(times),
            before.0.2,
            after.0.2,
            before.0.1,
            after.0.1,
            before.1,
            after.1,
            (after.1.saturating_sub(before.1)) / size as u64,
            named(&keys),
        );
    }
}

/// What a copy holds and a Find of it takes at one moment of the disposal run, as a row. The daemon is restarted
/// ahead of the reading.
fn moment(rig: &mut Rig, size: usize, name: &str, workspace: &str) {
    rig.restart();
    let (all, live, commits) = rig.rows();
    let bytes = rig.store_bytes();
    let mut gateway = Gateway::bound_as(&rig.data_root(), workspace, PRINCIPAL);
    let (keys, report, _) = gateway.find(EVERY, &[SOURCE]);
    let mut own = Vec::new();
    let mut named_own = 0;
    for _ in 0..3 {
        for number in sample(size, 15) {
            let (found, _, took) = gateway.find(&format!("gate{number:06}"), &[SOURCE]);
            named_own += usize::from(found == [key_of(number)]);
            own.push(took);
        }
    }
    println!(
        "H568\tmoment\t{size}\t{name}\t{workspace}\trows_all={all}\trows_live={live}\tcommits={commits}\tstore_bytes={bytes}\tfind_own_us\t{}\town_named={named_own}/45\tevery={}\t{report}",
        spread(own),
        named(&keys),
    );
}

/// Hands every record of the end in under `workspace` at the orders from `first` on, and what the answers were.
fn hand_in_all(rig: &Rig, size: usize, workspace: &str, first: u64) -> (String, Duration) {
    let mut gateway = Gateway::bound_as(&rig.data_root(), workspace, PRINCIPAL);
    let mut told = std::collections::BTreeMap::new();
    let begun = Instant::now();
    for number in 1..=size {
        let order = first + number as u64 - 1;
        let (outcome, _) = gateway.refer(&key_of(number), 1, order, &final_fields(number));
        *told.entry(outcome).or_insert(0usize) += 1;
    }
    (format!("{told:?}"), begun.elapsed())
}

/// The ways of today's requests and commands to throw a copy away and make it anew: the operator's delete of the
/// workspace's memory with a hand-in of every record behind it, and a workspace of its own for the next generation.
#[test]
#[ignore = "a measurement of outside seat h568; it prints rows and holds nothing"]
fn h568_disposal() {
    for size in sizes() {
        let mut rig = Rig::new();
        let mut gateway = Gateway::bound(&rig.data_root());
        let host = Host::build(&mut gateway, size, History::Changed(1));
        drop(gateway);
        moment(&mut rig, size, "reconciled once in place", WORKSPACE);
        // The operator's delete, run again until it says `done`, as the README has it.
        let begun = Instant::now();
        let mut runs = Vec::new();
        for _ in 0..5 {
            let mut command = Command::new(bin());
            command
                .args([
                    "workspace",
                    "delete-memory",
                    "--workspace",
                    WORKSPACE,
                    "--operator",
                    "op-h568",
                ])
                .env_clear()
                .env("XDG_DATA_HOME", rig.data_root());
            let output = command.output().expect("the delete runs");
            let said = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            let is_done = said.contains("\"state\":\"done\"");
            runs.push(format!("exit {:?}: {said}", output.status.code()));
            if is_done {
                break;
            }
        }
        println!(
            "H568\tdelete-memory\t{size}\tms={}\t{}",
            begun.elapsed().as_millis(),
            runs.join(" | ")
        );
        moment(&mut rig, size, "behind the operator's delete", WORKSPACE);
        // A host that begins its count of orders anew, and then one that goes on above its last order.
        let (told, took) = hand_in_all(&rig, size, WORKSPACE, 1);
        println!(
            "H568\thand-in\t{size}\tat the orders from 1\tms={}\t{told}",
            took.as_millis()
        );
        moment(
            &mut rig,
            size,
            "behind a hand-in at the orders from 1",
            WORKSPACE,
        );
        let (told, took) = hand_in_all(&rig, size, WORKSPACE, host.order + 1);
        println!(
            "H568\thand-in\t{size}\tabove the last order\tms={}\t{told}",
            took.as_millis()
        );
        moment(&mut rig, size, "made anew in the same workspace", WORKSPACE);
        // The next generation in a workspace of its own, beside the first one's rows.
        let (told, took) = hand_in_all(&rig, size, "ws-h568-g2", 1);
        println!(
            "H568\thand-in\t{size}\ta workspace of its own\tms={}\t{told}",
            took.as_millis()
        );
        moment(
            &mut rig,
            size,
            "a generation in a workspace of its own",
            "ws-h568-g2",
        );
    }
}

/// The records of a case.
const RECORDS: usize = 12;

/// The made-up host of the cases. It keeps no list of the keys it handed in and no journal: of each record it holds
/// the revision, the fields, and its own count at the record's last change, which is the order of the record's
/// hand-in, so that a record that did not change is handed in as it stands.
#[derive(Clone, Default)]
struct Records {
    records: std::collections::BTreeMap<String, (u64, u64, Vec<String>)>,
    count: u64,
    requests: usize,
}

/// The one field of the record `number` of a case at `revision`.
fn case_fields(number: usize, revision: u64) -> Vec<String> {
    vec![format!("{EVERY} case{number:03}v{revision}")]
}

impl Records {
    fn with(count: usize) -> Self {
        let mut host = Self::default();
        (1..=count).for_each(|number| host.create(number));
        host
    }

    fn create(&mut self, number: usize) {
        self.count += 1;
        (self.records).insert(key_of(number), (1, self.count, case_fields(number, 1)));
    }

    fn change(&mut self, number: usize) {
        self.count += 1;
        let (revision, count, fields) = self.records.get_mut(&key_of(number)).expect("a record");
        *revision += 1;
        (*count, *fields) = (self.count, case_fields(number, *revision));
    }

    fn delete(&mut self, number: usize) {
        self.records.remove(&key_of(number)).expect("a record");
    }

    /// Hands every record in as it stands, by today's requests, and one again at a new count where the answer is not
    /// `written`. What the first answers were.
    fn hand_all_in(&mut self, gateway: &mut Gateway) -> String {
        let mut told = std::collections::BTreeMap::new();
        let keys: Vec<String> = self.records.keys().cloned().collect();
        for key in keys {
            let (revision, count, fields) = self.records[&key].clone();
            let (outcome, _) = gateway.refer(&key, revision, count, &fields);
            self.requests += 1;
            if outcome != "written" {
                self.count += 1;
                let (again, _) = gateway.refer(&key, revision, self.count, &fields);
                self.requests += 1;
                assert_eq!(again, "written", "{key} at a new count");
                self.records.get_mut(&key).expect("a record").1 = self.count;
            }
            *told.entry(outcome).or_insert(0usize) += 1;
        }
        format!("{told:?}")
    }

    /// The prototype's pass: its beginning, every record handed in, and its end, which retires what no hand-in named.
    /// A pass whose end finds no pass open is made again, three times at most. What the ends answered.
    fn pass(&mut self, gateway: &mut Gateway) -> String {
        let mut ends = Vec::new();
        for _ in 0..3 {
            self.count += 1;
            let number = self.count;
            self.requests += 2;
            let (begun, _) = gateway.retire("eidnara.pass/begin", 0, number);
            self.hand_all_in(gateway);
            let (ended, parts, _, _) = gateway.end_pass(number);
            self.requests += parts - 1;
            ends.push(format!("{begun}/{ended}"));
            if ended == "written" {
                break;
            }
        }
        ends.join(" ")
    }

    /// Whether the copy holds the host's records and no other, by Finds that every build takes: the word that every
    /// record holds names the host's keys and no other, and each record's own word names that record alone.
    fn differs_from(&self, gateway: &mut Gateway) -> String {
        assert!(self.records.len() <= LIMIT);
        let (named, _, _) = gateway.find(EVERY, &[SOURCE]);
        let mut differs = Vec::new();
        for key in &named {
            if !self.records.contains_key(key) {
                differs.push(format!("{key} stands and the host has no such record"));
            }
        }
        for (key, (_, _, fields)) in &self.records {
            let word = fields[0].split(' ').next_back().expect("a word");
            if !named.contains(key) {
                differs.push(format!("{key} does not stand"));
            } else if gateway.find(word, &[SOURCE]).0 != [key.clone()] {
                differs.push(format!("{key} stands with other fields"));
            }
        }
        differs.join("; ")
    }
}

fn shell(script: &str, arguments: &[&Path]) {
    let status = Command::new("sh")
        .arg("-c")
        .arg(script)
        .arg("sh")
        .args(arguments)
        .status();
    assert!(status.expect("`sh` runs").success(), "{script}");
}

/// One row of a case: the moment, whether the copy is level with the host's records, what differs, and what the
/// host's requests ahead of the moment were answered.
fn case_row(case: &str, moment: &str, host: &Records, gateway: &mut Gateway, said: &str) {
    let differs = host.differs_from(gateway);
    let truth = if differs.is_empty() {
        "level"
    } else {
        "differs"
    };
    println!(
        "H568\tcase\t{case}\t{moment}\t{truth}\t{differs}\t{said}\trequests={}",
        host.requests
    );
}

/// The three moments of a case behind its event: as the host finds the copy, behind a hand-in of every record by
/// today's requests, and behind a pass with its end.
fn moments(case: &str, rig: &Rig, host: &mut Records) {
    let mut gateway = Gateway::bound(&rig.data_root());
    host.requests = 0;
    case_row(case, "as the host finds the copy", host, &mut gateway, "");
    let said = host.hand_all_in(&mut gateway);
    case_row(
        case,
        "behind a hand-in of every record as it stands",
        host,
        &mut gateway,
        &said,
    );
    let said = host.pass(&mut gateway);
    case_row(
        case,
        "behind a pass with its end",
        host,
        &mut gateway,
        &said,
    );
}

/// A daemon that runs over a copy that is level with the twelve records of a host.
fn levelled() -> (Rig, Records) {
    let rig = Rig::new();
    let mut host = Records::with(RECORDS);
    let mut gateway = Gateway::bound(&rig.data_root());
    host.hand_all_in(&mut gateway);
    assert_eq!(host.differs_from(&mut gateway), "");
    (rig, host)
}

/// The cases of a restart, one fresh data root each, for a host that keeps no list and no journal. `H568_CASES` names
/// the cases to run; unset, every one.
#[test]
#[ignore = "a measurement of outside seat h568; it prints rows and holds nothing"]
fn h568_cases() {
    let only = std::env::var("H568_CASES").ok();
    let runs =
        |name: &str| (only.as_deref()).is_none_or(|only| only.split(',').any(|it| it == name));
    println!("H568\tbin\t{}", bin().display());
    if runs("level") {
        let (mut rig, mut host) = levelled();
        rig.restart();
        moments("level", &rig, &mut host);
    }
    if runs("away") {
        let (mut rig, mut host) = levelled();
        rig.down();
        host.change(1);
        host.delete(2);
        host.create(RECORDS + 1);
        rig.restart();
        moments("away", &rig, &mut host);
    }
    if runs("lost-retire") {
        let (mut rig, mut host) = levelled();
        // The host deletes a record and ends ahead of the `retire`.
        host.delete(3);
        rig.restart();
        moments("lost-retire", &rig, &mut host);
    }
    if runs("rolled-back") {
        let (mut rig, mut host) = levelled();
        rig.down();
        let (stores, kept) = (
            rig.data_root().join("eidnara/context"),
            rig.dir.join("kept"),
        );
        shell("cp -a \"$1\" \"$2\"", &[&stores, &kept]);
        rig.restart();
        let mut gateway = Gateway::bound(&rig.data_root());
        // The host works on with the integration up: a change and a new record handed in, a deleted one retired.
        host.change(1);
        host.create(RECORDS + 1);
        let (revision, count, _) = host.records[&key_of(2)].clone();
        host.delete(2);
        assert_eq!(gateway.retire(&key_of(2), revision, count).0, "written");
        host.hand_all_in(&mut gateway);
        assert_eq!(host.differs_from(&mut gateway), "");
        drop(gateway);
        rig.down();
        shell(
            "rm -rf \"${1:?}\" && cp -a \"${2:?}\" \"$1\"",
            &[&stores, &kept],
        );
        rig.restart();
        moments("rolled-back", &rig, &mut host);
    }
    if runs("emptied") {
        let (mut rig, mut host) = levelled();
        rig.down();
        let stores = rig.data_root().join("eidnara/context");
        shell("rm -rf \"${1:?}\"", &[&stores]);
        rig.restart();
        moments("emptied", &rig, &mut host);
    }
    if runs("deleted") {
        let (mut rig, mut host) = levelled();
        let mut command = Command::new(bin());
        command
            .args([
                "workspace",
                "delete-memory",
                "--workspace",
                WORKSPACE,
                "--operator",
                "op-h568",
            ])
            .env_clear()
            .env("XDG_DATA_HOME", rig.data_root());
        let ran = command.output().expect("the command runs");
        println!(
            "H568\tnote\tdeleted\t{}\t{}",
            ran.status,
            String::from_utf8_lossy(&ran.stdout).trim()
        );
        rig.restart();
        moments("deleted", &rig, &mut host);
    }
    if runs("second-writer") {
        let (rig, mut host) = levelled();
        // A second program of the host, under the same principal, hands in a record that this one does not hold.
        let mut second = Gateway::bound(&rig.data_root());
        assert_eq!(
            second.refer(&key_of(99), 1, 99, &case_fields(99, 1)).0,
            "written"
        );
        moments("second-writer", &rig, &mut host);
    }
    if runs("restart-inside-pass") {
        let (mut rig, mut host) = levelled();
        host.delete(3);
        let mut gateway = Gateway::bound(&rig.data_root());
        host.count += 1;
        let number = host.count;
        let (begun, _) = gateway.retire("eidnara.pass/begin", 0, number);
        host.hand_all_in(&mut gateway);
        drop(gateway);
        rig.restart();
        let mut gateway = Gateway::bound(&rig.data_root());
        let (ended, _) = gateway.retire("eidnara.pass/end", 0, number);
        let said = format!("{begun}/{ended}");
        let moment = "behind the end of a pass that began ahead of the daemon's restart";
        case_row("restart-inside-pass", moment, &host, &mut gateway, &said);
        let said = host.pass(&mut gateway);
        case_row(
            "restart-inside-pass",
            "behind a pass made again",
            &host,
            &mut gateway,
            &said,
        );
    }
}

/// What the end of a pass takes where it has references to retire: over a copy of `size` records the host makes
/// three passes, in which a hundredth, a tenth and a half of the records are gone since the pass ahead, and each row
/// holds the time of the hand-ins, the time and the answer of the end, and the references that then stand.
#[test]
#[ignore = "a measurement of outside seat h568; it prints rows and holds nothing"]
fn h568_pass_cost() {
    for size in sizes() {
        let mut rig = Rig::new();
        let mut gateway = Gateway::bound(&rig.data_root());
        let host = Host::build(&mut gateway, size, History::Fresh);
        drop(gateway);
        rig.restart();
        let mut gateway = Gateway::bound(&rig.data_root());
        let mut first = 1;
        let mut pass = host.order;
        for gone in [size / 100, size / 10, size / 2] {
            pass += 1;
            first += gone;
            let (begun, _) = gateway.retire("eidnara.pass/begin", 0, pass);
            let handing = Instant::now();
            for number in first..=size {
                let (revision, order) = host.standing[number - 1];
                let (told, _) =
                    gateway.refer(&key_of(number), revision, order, &final_fields(number));
                assert_eq!(told, "written");
            }
            let handed = handing.elapsed();
            let (ended, parts, took, longest) = gateway.end_pass(pass);
            let (_, live, commits) = rig.rows();
            println!(
                "H568\tpass-cost\t{size}\tnamed={}\tgone={gone}\thand_in_ms={}\tbegin={begun}\tend={ended}\tends={parts}\tend_ms={}\tlongest_ms={}\trows_live={live}\tcommits={commits}",
                size + 1 - first,
                handed.as_millis(),
                took.as_millis(),
                longest.as_millis(),
            );
        }
    }
}

/// The one field of the record `number` of the restart run at `revision`.
fn item_fields(number: usize, revision: u64) -> Vec<String> {
    vec![format!("{EVERY} item{number:06}v{revision}")]
}

/// Whether the copy holds the host's records of the restart run and no other: the live rows are as many as the
/// records, each named record is found by its own word, and each named key that the host deleted is not.
fn is_level(
    rig: &Rig,
    gateway: &mut Gateway,
    host: &Records,
    stand: &[usize],
    gone: &[usize],
) -> String {
    let (_, live, _) = rig.rows();
    let mut differs = Vec::new();
    if live != host.records.len() as i64 {
        differs.push(format!(
            "{live} references stand for {} records",
            host.records.len()
        ));
    }
    for &number in stand {
        let (revision, _, _) = host.records[&key_of(number)];
        let word = format!("item{number:06}v{revision}");
        if gateway.find(&word, &[SOURCE]).0 != [key_of(number)] {
            differs.push(format!("{} is not found by its word", key_of(number)));
        }
    }
    for &number in gone {
        if !gateway
            .find(&format!("item{number:06}v"), &[SOURCE])
            .0
            .is_empty()
        {
            differs.push(format!(
                "{} stands and the host has no such record",
                key_of(number)
            ));
        }
    }
    if differs.is_empty() {
        "level".to_owned()
    } else {
        format!("differs: {}", differs.join("; "))
    }
}

/// One restart of a host of `size` records, of which a hundredth changed, a hundredth were deleted and a hundredth
/// are new while the integration was down, and the three ways to bring the copy level behind it: `journal`, a host
/// that kept a journal of its changes and a list of its hand-ins and sends them; `again`, a host that kept neither
/// and hands every record in as it stands; `pass`, the same inside a pass with its end. `H568_WAY` names the way.
#[test]
#[ignore = "a measurement of outside seat h568; it prints rows and holds nothing"]
fn h568_restart() {
    let way = std::env::var("H568_WAY").unwrap_or_else(|_| "again".to_owned());
    for size in sizes() {
        let share = size / 100;
        let mut rig = Rig::new();
        let mut host = Records::default();
        let mut gateway = Gateway::bound(&rig.data_root());
        for number in 1..=size {
            host.count += 1;
            let fields = item_fields(number, 1);
            assert_eq!(
                gateway.refer(&key_of(number), 1, host.count, &fields).0,
                "written"
            );
            host.records.insert(key_of(number), (1, host.count, fields));
        }
        drop(gateway);
        rig.down();
        // While the integration is down: the records 1.. change, the next ones go, and new ones come.
        let (changed, gone, new): (Vec<usize>, Vec<usize>, Vec<usize>) = (
            (1..=share).collect(),
            (share + 1..=2 * share).collect(),
            (size + 1..=size + share).collect(),
        );
        let mut retires = Vec::new();
        for &number in &changed {
            host.count += 1;
            let entry = host.records.get_mut(&key_of(number)).expect("a record");
            *entry = (2, host.count, item_fields(number, 2));
        }
        for &number in &gone {
            let (revision, count, _) = host.records.remove(&key_of(number)).expect("a record");
            retires.push((key_of(number), revision, count));
        }
        for &number in &new {
            host.count += 1;
            host.records
                .insert(key_of(number), (1, host.count, item_fields(number, 1)));
        }
        rig.restart();
        let before = (rig.rows().2, rig.store_bytes());
        let mut gateway = Gateway::bound(&rig.data_root());
        host.requests = 0;
        let begun = Instant::now();
        let said = match way.as_str() {
            "journal" => {
                for &number in changed.iter().chain(&new) {
                    let (revision, count, fields) = host.records[&key_of(number)].clone();
                    assert_eq!(
                        gateway.refer(&key_of(number), revision, count, &fields).0,
                        "written"
                    );
                }
                for (key, revision, count) in &retires {
                    assert_eq!(gateway.retire(key, *revision, *count).0, "written");
                }
                host.requests = changed.len() + new.len() + retires.len();
                "the journal's changes and the list's retirements".to_owned()
            }
            "again" => host.hand_all_in(&mut gateway),
            "pass" => host.pass(&mut gateway),
            other => panic!("no way: {other}"),
        };
        let took = begun.elapsed();
        let told = is_level(
            &rig,
            &mut gateway,
            &host,
            &[1, share, size + 1, size],
            &[share + 1, 2 * share],
        );
        drop(gateway);
        rig.restart();
        let after = (rig.rows().2, rig.store_bytes());
        println!(
            "H568\trestart\t{size}\t{way}\trequests={}\tms={}\tcommits {} -> {}\tstore_bytes {} -> {}\t{told}\t{said}",
            host.requests,
            took.as_millis(),
            before.0,
            after.0,
            before.1,
            after.1,
        );
    }
}

/// What the prototype must not do, on real processes: a hand-in that is equal to the one that stands, and the two
/// ends of a pass, under a workspace that the operator archived, which refuses a write; and a pass of one principal
/// beside the references of another principal of the workspace, which it must leave. Each row holds what was answered.
#[test]
#[ignore = "a measurement of outside seat h568; it prints rows and holds nothing"]
fn h568_guards() {
    println!("H568\tbin\t{}", bin().display());
    let (rig, mut host) = levelled();
    let operator = |act: &str| {
        let mut command = Command::new(bin());
        command
            .args([
                "workspace",
                act,
                "--workspace",
                WORKSPACE,
                "--operator",
                "op-h568",
            ])
            .env_clear()
            .env("XDG_DATA_HOME", rig.data_root());
        let ran = command.output().expect("the command runs");
        let said = String::from_utf8_lossy(&ran.stdout).trim().to_owned();
        format!("{} {said}", ran.status)
    };
    // Another principal of the workspace holds two references of its own.
    let mut other = Gateway::bound_as(&rig.data_root(), WORKSPACE, "p-2");
    for number in [201, 202] {
        assert_eq!(
            other
                .refer(&key_of(number), 1, 1, &case_fields(number, 1))
                .0,
            "written"
        );
    }
    let theirs = |other: &mut Gateway| other.find(EVERY, &[SOURCE]).0.len();
    let mut gateway = Gateway::bound(&rig.data_root());
    host.delete(3);
    let said = host.pass(&mut gateway);
    println!(
        "H568\tguard\ta pass of p-1 beside two references of p-2\t{said}\tp-1: {}\tp-2 finds {} of 2",
        if host.differs_from(&mut gateway).is_empty() {
            "level"
        } else {
            "differs"
        },
        theirs(&mut other),
    );
    // The operator archives the workspace: every write is refused, an equal hand-in and a pass among them.
    println!("H568\tguard\tarchive\t{}", operator("archive"));
    let mut gateway = Gateway::bound(&rig.data_root());
    let (key, (revision, count, fields)) = host
        .records
        .iter()
        .next()
        .map(|(key, held)| (key.clone(), held.clone()))
        .expect("a record");
    let equal = gateway.refer(&key, revision, count, &fields).0;
    let begun = gateway.retire("eidnara.pass/begin", 0, host.count + 1).0;
    let ended = gateway.retire("eidnara.pass/end", 0, host.count + 1).0;
    println!(
        "H568\tguard\tunder the archive\tan equal hand-in: {equal}\tthe pass's beginning: {begun}\tits end: {ended}"
    );
    println!("H568\tguard\trestore\t{}", operator("restore"));
    let mut gateway = Gateway::bound(&rig.data_root());
    let equal = gateway.refer(&key, revision, count, &fields).0;
    println!(
        "H568\tguard\tbehind the restore\tan equal hand-in: {equal}\tp-1: {}\tp-2 finds {} of 2",
        if host.differs_from(&mut gateway).is_empty() {
            "level"
        } else {
            "differs"
        },
        theirs(&mut other),
    );
}

/// Where one commit no longer carries the end of a pass: over the stores of a fresh copy that stage `build` of
/// [`h568_copies`] left under `H568_ROOTS`, a pass names the upper half of the records, and its end has the lower
/// half to retire. The row holds what the end answered, how long it took, and the references that stand then and
/// behind a restart.
#[test]
#[ignore = "a measurement of outside seat h568; it prints rows and holds nothing"]
fn h568_pass_limit() {
    for size in sizes() {
        let root = root_of(size, History::Fresh).expect("H568_ROOTS names the copy");
        let mut rig = Rig::new();
        rig.down();
        let kept = root.join("data/eidnara/context");
        let stores = rig.data_root().join("eidnara/context");
        shell(
            "rm -rf \"${1:?}\" && cp -a \"${2:?}\" \"$1\"",
            &[&stores, &kept],
        );
        rig.restart();
        let host = Host::behind(size, History::Fresh);
        let mut gateway = Gateway::bound(&rig.data_root());
        let pass = host.order + 1;
        let (begun, _) = gateway.retire("eidnara.pass/begin", 0, pass);
        let handing = Instant::now();
        for number in size / 2 + 1..=size {
            let (revision, order) = host.standing[number - 1];
            let (told, _) = gateway.refer(&key_of(number), revision, order, &final_fields(number));
            assert_eq!(told, "written");
        }
        let handed = handing.elapsed();
        let (ended, parts, took, longest) = gateway.end_pass(pass);
        let (_, at_once, _) = rig.rows();
        // The end again, as a host sends it that was told `unavailable`.
        let (again, _) = gateway.retire("eidnara.pass/end", 0, pass);
        std::thread::sleep(Duration::from_secs(10));
        let (_, later, _) = rig.rows();
        drop(gateway);
        rig.restart();
        let (_, behind, _) = rig.rows();
        println!(
            "H568\tpass-limit\t{size}\tnamed={}\tgone={}\thand_in_ms={}\tbegin={begun}\tend={ended}\tends={parts}\tend_ms={}\tlongest_ms={}\trows_live at once={at_once}\tthe end again={again}\trows_live 10 s later={later}\tbehind a restart={behind}",
            size - size / 2,
            size / 2,
            handed.as_millis(),
            took.as_millis(),
            longest.as_millis(),
        );
    }
}

/// A host that keeps no list and makes its copy anew at each start, in a workspace of its own for that generation,
/// with one memory in it: five generations of the same records under one data root. Each row holds what the
/// generation's hand-in took and what a Find in its workspace takes, with the rows of the earlier generations
/// standing in the store beside it.
#[test]
#[ignore = "a measurement of outside seat h568; it prints rows and holds nothing"]
fn h568_generations() {
    for size in sizes() {
        let mut rig = Rig::new();
        for generation in 1..=5 {
            let workspace = format!("ws-h568-g{generation}");
            let mut gateway = Gateway::bound_as(&rig.data_root(), &workspace, PRINCIPAL);
            let put = gateway.put(&format!("a lantern of generation {generation}"));
            let begun = Instant::now();
            for number in 1..=size {
                let (told, _) =
                    gateway.refer(&key_of(number), 1, number as u64, &final_fields(number));
                assert_eq!(told, "written");
            }
            let handed = begun.elapsed();
            drop(gateway);
            rig.restart();
            let (all, live, _) = rig.rows();
            let bytes = rig.store_bytes();
            let mut gateway = Gateway::bound_as(&rig.data_root(), &workspace, PRINCIPAL);
            let (keys, report, _) = gateway.find(EVERY, &[SOURCE]);
            let (mut own, mut named_own) = (Vec::new(), 0);
            for _ in 0..3 {
                for number in sample(size, 15) {
                    let (found, _, took) = gateway.find(&format!("gate{number:06}"), &[SOURCE]);
                    named_own += usize::from(found == [key_of(number)]);
                    own.push(took);
                }
            }
            let mut memory = Vec::new();
            for _ in 0..21 {
                let (found, _, took) = gateway.find("gate000001", &["memory"]);
                assert!(found.is_empty());
                memory.push(took);
            }
            println!(
                "H568\tgeneration\t{size}\t{generation}\t{workspace}\tput={put}\thand_in_ms={}\trows_all={all}\trows_live={live}\tstore_bytes={bytes}\tfind_own_us\t{}\town_named={named_own}/45\tfind_memory_us\t{}\tevery={}\t{report}",
                handed.as_millis(),
                spread(own),
                spread(memory),
                named(&keys),
            );
        }
    }
}
