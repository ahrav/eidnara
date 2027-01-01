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
use std::ffi::OsString;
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

/// A data root of the run's own with the daemon over it.
struct Rig {
    scratch: tempfile::TempDir,
    provider: BuildProvider,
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
        program(&at("launcher.sh"), &format!("#!/bin/sh\nexec '{bin}' \"$@\"\n"));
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
        Self { scratch, provider }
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
        (outcome.unwrap_or_else(|| panic!("{answer}")).to_owned(), took)
    }

    fn refer(&mut self, key: &str, revision: u64, order: u64, fields: &[String]) -> (String, Duration) {
        let form = json!({"key": key, "revision": revision, "order": order, "fields": fields});
        self.write(("refer", form))
    }

    fn retire(&mut self, key: &str, revision: u64) -> String {
        self.write(("retire", json!({"key": key, "revision": revision}))).0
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
        let keys = results.iter().map(|result| result["key"].as_str().expect("a key").to_owned());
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
    journal: Vec<String>,
    order: u64,
}

impl Host {
    fn with(count: usize) -> Self {
        let mut host = Self::default();
        for number in 1..=count {
            host.records.insert(key_of(number), (number, 1, fields_of(number, 1)));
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
        self.records.insert(key.clone(), (number, 1, fields_of(number, 1)));
        self.journal.push(key);
    }

    fn hand_in(&mut self, gateway: &mut Gateway, key: &str) -> Duration {
        self.order += 1;
        let (_, revision, fields) = &self.records[key];
        let (told, took) = gateway.refer(key, *revision, self.order, fields);
        assert_eq!(told, "written", "{key}");
        self.handed_in.insert(key.to_owned(), *revision);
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
    let status = Command::new("sh").arg("-c").arg(script).arg("sh").args(arguments).status();
    assert!(status.expect("`sh` runs").success(), "{script}");
}

/// The cases of a restart, one fresh data root each. Each row holds the case, the moment, whether the copy is level
/// with the host's records by the test's own Finds, the report of a Find without the host's level and with it, and what
/// differs. `H529_CASES` names the cases to run; unset, every one.
#[test]
#[ignore = "a measurement of outside seat h529"]
fn h529_cases_behind_a_restart() {
    let only = std::env::var("H529_CASES").ok();
    let runs = |name: &str| {
        (only.as_deref()).is_none_or(|only| only.split(',').any(|it| it == name))
    };
    println!("H529\tbin\t{}", bin().display());
    if runs("level") {
        let (mut rig, host) = levelled();
        rig.set(StoreState::Restarted);
        let mut gateway = Gateway::bound(&rig.data_root());
        row("level", "behind the daemon's restart, nothing changed", &host, &mut gateway);
        row("level", "the next Find on that gateway", &host, &mut gateway);
        let mut gateway = Gateway::bound(&rig.data_root());
        row("level", "on a new gateway, the daemon as it was", &host, &mut gateway);
    }
    if runs("away") {
        let (mut rig, mut host) = levelled();
        rig.set(StoreState::Unavailable);
        work_while_away(&mut host);
        rig.set(StoreState::Restarted);
        let mut gateway = Gateway::bound(&rig.data_root());
        row("away", "behind the restart, ahead of the host's replay", &host, &mut gateway);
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
        let moment = format!("behind a hand-in of every record, {} writes", host.records.len());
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
        let moment = format!("behind the restart and the replay of the host's journal, {sent} writes");
        row("lost-retire", &moment, &host, &mut gateway);
    }
    if runs("rolled-back") {
        let (mut rig, mut host) = levelled();
        rig.set(StoreState::Unavailable);
        let (stores, kept) = (rig.data_root().join("eidnara/context"), rig.scratch.path().join("kept"));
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
        shell("rm -rf \"$1\" && cp -a \"$2\" \"$1\"", &[&stores, &kept]);
        rig.set(StoreState::Restarted);
        let mut gateway = Gateway::bound(&rig.data_root());
        let sent = host.replay(&mut gateway);
        let moment = format!("behind the restore of the stores' earlier copy and the host's replay, {sent} writes");
        row("rolled-back", &moment, &host, &mut gateway);
    }
    if runs("emptied") {
        let (mut rig, mut host) = levelled();
        rig.set(StoreState::Unavailable);
        let stores = rig.data_root().join("eidnara/context");
        shell("rm -rf \"$1\"", &[&stores]);
        rig.set(StoreState::Restarted);
        let mut gateway = Gateway::bound(&rig.data_root());
        let sent = host.replay(&mut gateway);
        let moment = format!("behind a restart over emptied stores and the host's replay, {sent} writes");
        row("emptied", &moment, &host, &mut gateway);
    }
}
