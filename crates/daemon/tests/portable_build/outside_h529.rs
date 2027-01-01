//! Outside seat h529 (explore, fields), for the source's statement O4.2: what tells a host whether the daemon's copy of
//! its records, the references of `host_references`, is level with them behind a restart. This file measures, on real
//! processes: `eidnara-host` as the daemon and as the gateway over a data root of each run's own, and a made-up host.
//! It is no test of the product and lands with no ticket; each run is ignored and prints its rows behind `H529`.
//!
//! `cargo test --release --locked -p daemon --all-features --test portable_build h529_ -- --ignored --nocapture --test-threads=1`
//!
//! `H529_BIN` names another `eidnara-host` to run as the daemon and the gateway, such as a build of the default branch
//! whose gateway refuses the member `level`; `H529_SIZES` the numbers of references of the cost run.

use std::collections::BTreeMap;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use portable_conformance::{BuildProvider, Launch, Provider as _, StoreState};
use serde_json::{Value, json};
use sha2::{Digest as _, Sha256};

use super::gateway_process::{GatewayProcess, handle_of, private_dir};

const WORKSPACE: &str = "ws-h529";
const SOURCE: &str = "host_references";
/// A word that every record's fields hold, so that one Find names every reference that stands, up to its limit.
const EVERY: &str = "harbor";
/// The most results of one Find.
const LIMIT: usize = 32;

/// The program that runs as the daemon and as the gateway.
fn bin() -> PathBuf {
    std::env::var_os("H529_BIN").map_or_else(|| PathBuf::from(super::BIN), PathBuf::from)
}

/// A data root of the run's own with the daemon over it. The provider stands first, so that it ends ahead of the
/// directory: a provider whose data root is gone leaves its daemon up.
struct Rig {
    provider: BuildProvider,
    scratch: tempfile::TempDir,
}

impl Rig {
    fn new() -> Self {
        let scratch = private_dir();
        let at = |name: &str| scratch.path().join(name);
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
        Self { provider, scratch }
    }

    fn data_root(&self) -> PathBuf {
        std::fs::canonicalize(self.scratch.path().join("data")).expect("the data root resolves")
    }

    fn set(&mut self, state: StoreState) {
        self.provider.set_store(&state).expect("the daemon's state");
    }

    /// The bytes of the files under the Kernel store's directory.
    fn store_bytes(&self) -> u64 {
        let store = self.data_root().join("eidnara/context/kernel");
        let entries = std::fs::read_dir(store).into_iter().flatten().flatten();
        entries
            .filter_map(|entry| entry.metadata().ok())
            .map(|metadata| metadata.len())
            .sum()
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
        let request = json!({"bind": {"request_id": "b-1", "versions": [2], "workspace": WORKSPACE,
            "principal": "p-1", "host_session": "s-1", "sources": ["memory", SOURCE],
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
        let number = SENT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let write_id = format!("h529-{}-{number}", std::process::id());
        let mut request = json!({"request_id": format!("w-{number}"), "handle": self.handle, "source": SOURCE,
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

    fn retire(&mut self, key: &str, revision: u64) -> String {
        self.write(("retire", json!({"key": key, "revision": revision})))
            .0
    }

    /// The keys that a Find of `query` names, what the answer says of the source word for word, and how long the answer
    /// took. `level` is the member by which the host states the level of its own records; a gateway that refuses the
    /// line names no key, and its whole answer stands in the report's place.
    fn find(&mut self, query: &str, level: Option<&str>) -> (Vec<String>, String, Duration) {
        let number = SENT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut request = json!({"find": {"request_id": format!("f-{number}"), "handle": self.handle,
            "query": query, "sources": [SOURCE], "limit": LIMIT, "deadline_ms": 5000}});
        if let Some(level) = level {
            request["find"]["level"] = json!(level);
        }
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

/// The one field of the record `number` at `revision`: the word that every record holds and a word of its own.
fn fields_of(number: usize, revision: u64) -> Vec<String> {
    vec![format!("{EVERY} gate{number:06}v{revision}")]
}

/// The made-up host: its records by their keys, each with its number, its revision and its fields; its list of the keys
/// it handed in with the revision of each; the keys whose last change it has not sent; and its count of hand-ins.
#[derive(Clone, Default)]
struct Host {
    records: BTreeMap<String, (usize, u64, Vec<String>)>,
    handed_in: BTreeMap<String, u64>,
    /// The order of each key's last hand-in.
    orders: BTreeMap<String, u64>,
    journal: Vec<String>,
    order: u64,
}

impl Host {
    fn with(count: usize) -> Self {
        let mut host = Self::default();
        for number in 1..=count {
            host.records
                .insert(key_of(number), (number, 1, fields_of(number, 1)));
        }
        host
    }

    /// The level of the host's own records, by the definition and with no code of the daemon's: the exclusive or, over
    /// the records, of the SHA-256 of the key and then each field, each behind its length in bytes as a little-endian u64.
    fn level(&self) -> String {
        let mut whole = [0u8; 32];
        for (key, (_, _, fields)) in &self.records {
            let mut hasher = Sha256::new();
            for part in std::iter::once(key).chain(fields) {
                hasher.update((part.len() as u64).to_le_bytes());
                hasher.update(part.as_bytes());
            }
            for (held, byte) in whole.iter_mut().zip(hasher.finalize()) {
                *held ^= byte;
            }
        }
        whole.iter().map(|byte| format!("{byte:02x}")).collect()
    }

    fn change(&mut self, key: &str) {
        let (number, revision, fields) = self.records.get_mut(key).expect("a record");
        *revision += 1;
        *fields = fields_of(*number, *revision);
        self.journal.push(key.to_owned());
    }

    fn delete(&mut self, key: &str) {
        self.records.remove(key).expect("a record");
        self.journal.push(key.to_owned());
    }

    fn create(&mut self, number: usize) {
        let key = key_of(number);
        self.records
            .insert(key.clone(), (number, 1, fields_of(number, 1)));
        self.journal.push(key);
    }

    fn hand_in(&mut self, gateway: &mut Gateway, key: &str) -> Duration {
        self.order += 1;
        let (_, revision, fields) = &self.records[key];
        let (told, took) = gateway.refer(key, *revision, self.order, fields);
        assert_eq!(told, "written", "{key}");
        self.handed_in.insert(key.to_owned(), *revision);
        self.orders.insert(key.to_owned(), self.order);
        took
    }

    /// Hands every record in, and how long the answers took together.
    fn hand_all_in(&mut self, gateway: &mut Gateway) -> Duration {
        let keys: Vec<String> = self.records.keys().cloned().collect();
        keys.iter().map(|key| self.hand_in(gateway, key)).sum()
    }

    /// Sends the last change of each key of the journal, as the contract leaves it to a host: a hand-in where the record
    /// stands, and a `retire` of the pair that the list holds where it does not. The writes that it sent.
    fn replay(&mut self, gateway: &mut Gateway) -> usize {
        let mut keys = std::mem::take(&mut self.journal);
        keys.sort();
        keys.dedup();
        let mut sent = 0;
        for key in &keys {
            if self.records.contains_key(key) {
                self.hand_in(gateway, key);
                sent += 1;
            } else if let Some(revision) = self.handed_in.remove(key) {
                assert_eq!(gateway.retire(key, revision), "written", "{key}");
                sent += 1;
            }
        }
        sent
    }

    /// Whether the copy holds the host's records and no other: the Find of the word that every record holds names the
    /// host's keys and no other, and the word of each record's own names that record. For hosts of at most a Find's
    /// limit of records, and by requests that every build takes. The second member is what differs.
    fn is_level_with(&self, gateway: &mut Gateway) -> (bool, String) {
        assert!(self.records.len() <= LIMIT);
        let (mut named, _, _) = gateway.find(EVERY, None);
        named.sort();
        let own: Vec<&String> = self.records.keys().collect();
        let mut differs = Vec::new();
        for key in &named {
            if !self.records.contains_key(key) {
                differs.push(format!("{key} stands and the host has no such record"));
            }
        }
        for key in own {
            let (_, _, fields) = &self.records[key];
            let word = fields[0].split(' ').next_back().expect("a word");
            if !named.contains(key) {
                differs.push(format!("{key} does not stand"));
            } else if gateway.find(word, None).0 != [key.clone()] {
                differs.push(format!("{key} stands with other fields"));
            }
        }
        (differs.is_empty(), differs.join("; "))
    }
}

/// One row of a case: the moment, whether the copy is level with the host's records, and what a Find of the word that
/// every record holds says of the source without the host's level and with it.
fn row(case: &str, moment: &str, host: &Host, gateway: &mut Gateway) {
    let (is_level, differs) = host.is_level_with(gateway);
    let (_, plain, _) = gateway.find(EVERY, None);
    let (_, stated, _) = gateway.find(EVERY, Some(&host.level()));
    let truth = if is_level { "level" } else { "differs" };
    println!("H529\tcase\t{case}\t{moment}\t{truth}\t{plain}\t{stated}\t{differs}");
}

/// The records of a case.
const RECORDS: usize = 12;

/// A daemon that runs over a copy that is level with the twelve records of a host.
fn levelled() -> (Rig, Host) {
    let rig = Rig::new();
    let mut host = Host::with(RECORDS);
    let mut gateway = Gateway::bound(&rig.data_root());
    host.hand_all_in(&mut gateway);
    assert!(host.is_level_with(&mut gateway).0);
    (rig, host)
}

/// What the host does to its records while the daemon is down: it changes one, deletes one and makes one.
fn work_while_away(host: &mut Host) {
    host.change(&key_of(1));
    host.delete(&key_of(2));
    host.create(RECORDS + 1);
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

/// The prototype's rule on real processes. A Find that states the host's level reports `current` where the copy holds
/// the host's records and no other, behind a restart of the daemon too, and `stale` where the copy holds a reference of
/// a record that the host has deleted, until the host retires it. A Find that states no level reports `stale`
/// throughout, and so does one that states the level of no record.
///
/// Rejects `current` for every Find that states a level, `current` for one that states none, a level that a restart
/// loses, and one that a `retire` does not move.
#[test]
fn a_find_that_states_the_hosts_level_reports_current_where_the_copy_holds_its_records() {
    let told = |gateway: &mut Gateway, level: Option<&str>| {
        let (_, report, _) = gateway.find(EVERY, level);
        serde_json::from_str::<Value>(&report).expect("a report")
    };
    let report = |freshness: &str| json!([{"source": SOURCE, "outcome": "complete", "freshness": freshness}]);
    let (mut rig, mut host) = levelled();
    let mut gateway = Gateway::bound(&rig.data_root());
    assert_eq!(told(&mut gateway, Some(&host.level())), report("current"));
    assert_eq!(told(&mut gateway, None), report("stale"));
    drop(gateway);
    rig.set(StoreState::Restarted);
    let mut gateway = Gateway::bound(&rig.data_root());
    assert_eq!(told(&mut gateway, Some(&host.level())), report("current"));
    host.delete(&key_of(3));
    assert_eq!(told(&mut gateway, Some(&host.level())), report("stale"));
    assert_eq!(host.replay(&mut gateway), 1);
    assert_eq!(told(&mut gateway, Some(&host.level())), report("current"));
    assert_eq!(told(&mut gateway, None), report("stale"));
    assert_eq!(
        told(&mut gateway, Some(&Host::default().level())),
        report("stale")
    );
}

/// The cases of a restart, one fresh data root each. Each row holds the case, the moment, whether the copy is level
/// with the host's records by the test's own Finds, the report of a Find without the host's level and with it, and what
/// differs. `H529_CASES` names the cases to run; unset, every one.
#[test]
#[ignore = "a measurement of outside seat h529"]
fn h529_cases_behind_a_restart() {
    let only = std::env::var("H529_CASES").ok();
    let runs =
        |name: &str| (only.as_deref()).is_none_or(|only| only.split(',').any(|it| it == name));
    println!("H529\tbin\t{}", bin().display());
    if runs("level") {
        let (mut rig, host) = levelled();
        rig.set(StoreState::Restarted);
        let mut gateway = Gateway::bound(&rig.data_root());
        row(
            "level",
            "behind the daemon's restart, nothing changed",
            &host,
            &mut gateway,
        );
        row(
            "level",
            "the next Find on that gateway",
            &host,
            &mut gateway,
        );
        let mut gateway = Gateway::bound(&rig.data_root());
        row(
            "level",
            "on a new gateway, the daemon as it was",
            &host,
            &mut gateway,
        );
    }
    if runs("away") {
        let (mut rig, mut host) = levelled();
        rig.set(StoreState::Unavailable);
        work_while_away(&mut host);
        rig.set(StoreState::Restarted);
        let mut gateway = Gateway::bound(&rig.data_root());
        row(
            "away",
            "behind the restart, ahead of the host's replay",
            &host,
            &mut gateway,
        );
        let sent = host.replay(&mut gateway);
        let moment = format!("behind the replay of the host's journal, {sent} writes");
        row("away", &moment, &host, &mut gateway);
    }
    if runs("lost-list") {
        let (mut rig, mut host) = levelled();
        rig.set(StoreState::Unavailable);
        work_while_away(&mut host);
        // The host lost its journal and its list of the keys it handed in, and kept its count.
        host.journal.clear();
        host.handed_in.clear();
        rig.set(StoreState::Restarted);
        let mut gateway = Gateway::bound(&rig.data_root());
        row("lost-list", "behind the restart", &host, &mut gateway);
        host.hand_all_in(&mut gateway);
        let moment = format!(
            "behind a hand-in of every record, {} writes",
            host.records.len()
        );
        row("lost-list", &moment, &host, &mut gateway);
    }
    if runs("lost-retire") {
        let (mut rig, mut host) = levelled();
        // The host deletes a record, takes its key from its list and ends ahead of the `retire`.
        host.delete(&key_of(3));
        host.handed_in.remove(&key_of(3));
        host.journal.clear();
        rig.set(StoreState::Restarted);
        let mut gateway = Gateway::bound(&rig.data_root());
        let sent = host.replay(&mut gateway);
        let moment =
            format!("behind the restart and the replay of the host's journal, {sent} writes");
        row("lost-retire", &moment, &host, &mut gateway);
    }
    if runs("rolled-back") {
        let (mut rig, mut host) = levelled();
        rig.set(StoreState::Unavailable);
        let (stores, kept) = (
            rig.data_root().join("eidnara/context"),
            rig.scratch.path().join("kept"),
        );
        shell("cp -a \"$1\" \"$2\"", &[&stores, &kept]);
        rig.set(StoreState::Restarted);
        let mut gateway = Gateway::bound(&rig.data_root());
        host.change(&key_of(1));
        host.create(RECORDS + 1);
        let sent = host.replay(&mut gateway);
        let moment = format!("ahead of the restore, behind {sent} writes of the host");
        row("rolled-back", &moment, &host, &mut gateway);
        drop(gateway);
        rig.set(StoreState::Unavailable);
        shell(
            "rm -rf \"${1:?}\" && cp -a \"${2:?}\" \"$1\"",
            &[&stores, &kept],
        );
        rig.set(StoreState::Restarted);
        let mut gateway = Gateway::bound(&rig.data_root());
        let sent = host.replay(&mut gateway);
        let moment = format!(
            "behind the restore of the stores' earlier copy and the host's replay, {sent} writes"
        );
        row("rolled-back", &moment, &host, &mut gateway);
    }
    if runs("emptied") {
        let (mut rig, mut host) = levelled();
        rig.set(StoreState::Unavailable);
        let stores = rig.data_root().join("eidnara/context");
        shell("rm -rf \"${1:?}\"", &[&stores]);
        rig.set(StoreState::Restarted);
        let mut gateway = Gateway::bound(&rig.data_root());
        let sent = host.replay(&mut gateway);
        let moment =
            format!("behind a restart over emptied stores and the host's replay, {sent} writes");
        row("emptied", &moment, &host, &mut gateway);
    }
    if runs("deleted") {
        let (rig, mut host) = levelled();
        let mut gateway = Gateway::bound(&rig.data_root());
        row(
            "deleted",
            "ahead of the operator's delete",
            &host,
            &mut gateway,
        );
        let mut command = Command::new(bin());
        command
            .args(["workspace", "delete-memory", "--workspace", WORKSPACE])
            .args(["--operator", "op-h529"])
            .env_clear()
            .env("XDG_DATA_HOME", rig.data_root());
        let ran = command.output().expect("the command runs");
        let said = String::from_utf8_lossy(&ran.stderr).replace('\n', " ");
        println!("H529\tnote\tdeleted\t{}\t{}", ran.status, said.trim());
        let sent = host.replay(&mut gateway);
        let moment = format!(
            "behind `workspace delete-memory` under the running daemon and the host's replay, {sent} writes"
        );
        row("deleted", &moment, &host, &mut gateway);
        // The lead's fact of 12:53 UTC: the delete keeps each reference's order, so a hand-in at that order says so.
        let (key, (_, revision, fields)) = (key_of(1), &host.records[&key_of(1)]);
        let (told, _) = gateway.refer(&key, *revision, host.orders[&key], fields);
        println!("H529\tnote\tdeleted\ta hand-in of {key} again at its old order\t{told}");
        let (told, _) = gateway.refer(&key, *revision, host.order + 1, fields);
        println!("H529\tnote\tdeleted\tthe same at a new order\t{told}");
    }
    if runs("second-writer") {
        let (rig, host) = levelled();
        let mut gateway = Gateway::bound(&rig.data_root());
        // A second program of the host, under the same principal, hands in a record that this one does not hold.
        let mut second = Gateway::bound(&rig.data_root());
        let (told, _) = second.refer(&key_of(99), 1, 99, &fields_of(99, 1));
        assert_eq!(told, "written");
        row(
            "second-writer",
            "behind a hand-in by another program of the host",
            &host,
            &mut gateway,
        );
        let (_, told, _) = gateway.find(EVERY, Some(&host.level()[..63]));
        println!("H529\tnote\tsecond-writer\ta Find whose `level` holds 63 digits\t{told}");
    }
}

fn millis(time: Duration) -> f64 {
    time.as_secs_f64() * 1000.0
}

/// The median and the 99th of a hundred of `times`, in milliseconds.
fn spread(mut times: Vec<Duration>) -> (f64, f64) {
    times.sort();
    let at = |share: usize| millis(times[(times.len() - 1) * share / 100]);
    (at(50), at(99))
}

/// `count` Finds of `query`, the report of the last and the spread of their times.
fn finds(
    gateway: &mut Gateway,
    query: &str,
    level: Option<&str>,
    count: usize,
) -> (String, f64, f64) {
    let mut times = Vec::new();
    let mut report = String::new();
    for _ in 0..count {
        let (_, told, took) = gateway.find(query, level);
        (report, _) = (told, times.push(took));
    }
    let (median, high) = spread(times);
    (report, median, high)
}

/// What the copy costs at each size of `H529_SIZES` (1,000 where unset), one fresh data root each: the first hand-in of
/// every record; a Find of one record's own word without the host's level and with it, behind a daemon's restart and
/// again; a hand-in of further records while the daemon keeps a level; and the two ways the documents leave a host to
/// bring a copy level that it cannot read, each record handed in again as it stands and each under a new order, on a
/// thousand records at most. `H529_NO_LEVEL` leaves the member out, for a build whose gateway refuses it.
#[test]
#[ignore = "a measurement of outside seat h529"]
fn h529_costs() {
    let sizes = std::env::var("H529_SIZES").unwrap_or_else(|_| "1000".to_owned());
    let stating = std::env::var_os("H529_NO_LEVEL").is_none();
    println!("H529\tbin\t{}", bin().display());
    for size in sizes.split(',') {
        let size: usize = size.parse().expect("a number of references");
        let cost = |what: &str, told: String| println!("H529\tcost\t{size}\t{what}\t{told}");
        let mut rig = Rig::new();
        let mut host = Host::with(size);
        let mut gateway = Gateway::bound(&rig.data_root());
        let keys: Vec<String> = host.records.keys().cloned().collect();
        let begun = Instant::now();
        let times: Vec<Duration> = (keys.iter())
            .map(|key| host.hand_in(&mut gateway, key))
            .collect();
        let (wall, bytes) = (begun.elapsed().as_secs_f64(), rig.store_bytes());
        let (median, high) = spread(times);
        let each = bytes / size as u64;
        cost(
            "first hand-in of every record",
            format!(
                "{size} writes\t{wall:.1} s\tmedian {median:.2} ms\tp99 {high:.2} ms\tstore {bytes} bytes\t{each} a reference"
            ),
        );
        let rare = format!("gate{:06}v1", size / 2);
        let (report, median, high) = finds(&mut gateway, &rare, None, 9);
        cost(
            "Find of one record's word, no level",
            format!("9 Finds\tmedian {median:.2} ms\tmax {high:.2} ms\t{report}"),
        );
        drop(gateway);
        rig.set(StoreState::Restarted);
        let mut gateway = Gateway::bound(&rig.data_root());
        let (report, median, high) = finds(&mut gateway, &rare, None, 9);
        cost(
            "the same behind a daemon's restart",
            format!("9 Finds\tmedian {median:.2} ms\tmax {high:.2} ms\t{report}"),
        );
        let begun = Instant::now();
        let level = host.level();
        let worked = millis(begun.elapsed());
        cost(
            "the host works the level of its records",
            format!("{} records\t{worked:.2} ms", host.records.len()),
        );
        let (_, report, took) = gateway.find(&rare, Some(&level));
        cost(
            "the first Find that states the level",
            format!("1 Find\t{:.2} ms\t\t{report}", millis(took)),
        );
        if stating {
            let (report, median, high) = finds(&mut gateway, &rare, Some(&level), 9);
            cost(
                "the later Finds that state it",
                format!("9 Finds\tmedian {median:.2} ms\tmax {high:.2} ms\t{report}"),
            );
        }
        let (report, median, high) = finds(&mut gateway, &rare, None, 9);
        cost(
            "Find of one record's word, no level, again",
            format!("9 Finds\tmedian {median:.2} ms\tmax {high:.2} ms\t{report}"),
        );
        let further: Vec<Duration> = (size + 1..=size + 200)
            .map(|number| {
                host.create(number);
                host.hand_in(&mut gateway, &key_of(number))
            })
            .collect();
        host.journal.clear();
        let (median, high) = spread(further);
        cost(
            "first hand-in of 200 further records",
            format!("200 writes\tmedian {median:.2} ms\tp99 {high:.2} ms"),
        );
        let (_, report, took) = gateway.find(&rare, None);
        cost(
            "the first Find behind them, no level",
            format!("1 Find\t{:.2} ms\t\t{report}", millis(took)),
        );
        if stating {
            let (_, report, took) = gateway.find(&rare, Some(&host.level()));
            cost(
                "a Find that states the level behind them",
                format!("1 Find\t{:.2} ms\t\t{report}", millis(took)),
            );
        }
        let some = &keys[..size.min(1000)];
        let before = rig.store_bytes();
        let mut times = Vec::new();
        for key in some {
            let ((_, revision, fields), order) = (&host.records[key], host.orders[key]);
            let (told, took) = gateway.refer(key, *revision, order, fields);
            assert_eq!(told, "written", "{key}");
            times.push(took);
        }
        let grown = (rig.store_bytes() as i64 - before as i64) / some.len() as i64;
        let (median, high) = spread(times);
        cost(
            "each handed in again as it stands",
            format!(
                "{} writes\tmedian {median:.2} ms\tp99 {high:.2} ms\tstore {grown} bytes a write",
                some.len()
            ),
        );
        let before = rig.store_bytes();
        let times: Vec<Duration> = some
            .iter()
            .map(|key| host.hand_in(&mut gateway, key))
            .collect();
        let grown = (rig.store_bytes() as i64 - before as i64) / some.len() as i64;
        let (median, high) = spread(times);
        cost(
            "each handed in again under a new order",
            format!(
                "{} writes\tmedian {median:.2} ms\tp99 {high:.2} ms\tstore {grown} bytes a write",
                some.len()
            ),
        );
        let (named, report, took) = gateway.find(EVERY, None);
        cost(
            "one Find of the word that every record holds",
            format!(
                "1 Find\t{:.2} ms\t{} keys named\t{report}",
                millis(took),
                named.len()
            ),
        );
        if stating {
            let (_, report, _) = gateway.find(&rare, Some(&host.level()));
            cost(
                "a Find that states the level at the end",
                format!("1 Find\t\t\t{report}"),
            );
        }
    }
}

/// The next number of a small generator, so that a run is the same run again.
fn next(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

/// Two programs of one host write at once, each on keys of its own, while a third asks: 1,500 operations each of a
/// first hand-in, a hand-in over an earlier one with other fields, an equal hand-in and a `retire`, chosen by a fixed
/// generator. The level that the daemon kept and moved through all of them is then held to the level of what the two
/// programs know to stand, and once more behind a restart, where the daemon reads the rows. A level that a move lost,
/// doubled or applied out of its turn reads `stale` in the first row and `current` in the second.
#[test]
#[ignore = "a measurement of outside seat h529"]
fn h529_the_kept_level_under_two_writers() {
    let mut rig = Rig::new();
    let root = rig.data_root();
    let mut asker = Gateway::bound(&root);
    // An ask ahead of the first write, so that the daemon keeps a level from here on.
    let none = Host::default();
    let (_, report, _) = asker.find(EVERY, Some(&none.level()));
    println!("H529\twriters\tahead of the first write\t{report}");
    let done = std::sync::atomic::AtomicBool::new(false);
    let (hosts, asks) = std::thread::scope(|scope| {
        let writers: Vec<_> = [0usize, 1]
            .into_iter()
            .map(|writer| {
                let root = &root;
                scope.spawn(move || {
                    let mut gateway = Gateway::bound(root);
                    let (mut host, mut state) =
                        (Host::default(), 0x9e37_79b9_7f4a_7c15 + writer as u64);
                    let mut counts = [0usize; 4];
                    for _ in 0..1500 {
                        let number = writer * 1000 + 1 + (next(&mut state) % 300) as usize;
                        let key = key_of(number);
                        let choice = (next(&mut state) % 4) as usize;
                        match (host.records.contains_key(&key), choice) {
                            (false, _) => {
                                host.create(number);
                                host.hand_in(&mut gateway, &key);
                                counts[0] += 1;
                            }
                            (true, 0 | 1) => {
                                host.change(&key);
                                host.hand_in(&mut gateway, &key);
                                counts[1] += 1;
                            }
                            (true, 2) => {
                                let ((_, revision, fields), order) =
                                    (&host.records[&key], host.orders[&key]);
                                let (told, _) = gateway.refer(&key, *revision, order, fields);
                                assert_eq!(told, "written", "{key}");
                                counts[2] += 1;
                            }
                            (true, _) => {
                                let revision =
                                    host.handed_in.remove(&key).expect("a key that stands");
                                assert_eq!(gateway.retire(&key, revision), "written", "{key}");
                                host.records.remove(&key);
                                counts[3] += 1;
                            }
                        }
                    }
                    (host, counts)
                })
            })
            .collect();
        let asks = scope.spawn(|| {
            let mut asks = 0usize;
            while !done.load(std::sync::atomic::Ordering::Relaxed) {
                asker.find("gate000001v1", Some(&none.level()));
                asks += 1;
            }
            asks
        });
        let hosts: Vec<_> = writers
            .into_iter()
            .map(|writer| writer.join().expect("a writer"))
            .collect();
        done.store(true, std::sync::atomic::Ordering::Relaxed);
        (hosts, asks.join().expect("the asker"))
    });
    let mut whole = Host::default();
    for (host, counts) in &hosts {
        println!(
            "H529\twriters\ta writer\t{} first hand-ins, {} over an earlier one, {} equal, {} retirements; {} records stand",
            counts[0],
            counts[1],
            counts[2],
            counts[3],
            host.records.len()
        );
        whole.records.extend(host.records.clone());
    }
    let level = whole.level();
    let mut gateway = Gateway::bound(&root);
    let (_, report, _) = gateway.find(EVERY, Some(&level));
    println!(
        "H529\twriters\tbehind 3,000 operations and {asks} asks meanwhile, {} records stand, the level kept and moved\t{report}",
        whole.records.len()
    );
    drop(gateway);
    rig.set(StoreState::Restarted);
    let mut gateway = Gateway::bound(&root);
    let (_, report, _) = gateway.find(EVERY, Some(&level));
    println!("H529\twriters\tbehind a restart, the level read from the rows\t{report}");
    let (_, report, _) = gateway.find(EVERY, Some(&none.level()));
    println!("H529\twriters\tthe control, a Find that states the level of no record\t{report}");
}
