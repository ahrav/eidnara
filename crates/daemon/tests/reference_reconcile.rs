//! Seat h472 of the outside seats (explore, fields): how the daemon's copy of a host's records, the rows of the domain
//! `host-references` (`docs/host-wire-protocol.md`, Section 7.22), is brought level with the host's records behind a
//! restart. This file measures; it is no test of the product and lands with no ticket. It drives the daemon's own
//! handler over a real Kernel store, by the requests that a gateway sends, and restarts that handler over its data
//! directory between the steps.
//!
//! `H472_SIZES=1000,10000 cargo test --release -p daemon --all-features --locked --test reference_reconcile -- --nocapture --test-threads=1`

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::time::Instant;

use daemon::kernel_route_fixtures::{read_request, route_identity};
use host_runtime::{BindOutcome, CompositeComponent, RouteHandle};
use serde_json::{Value, json};
use support::kernel_daemon::{KernelDaemon, SESSION, commit_request};

const REFERENCES: &str = "host-references";
/// A word that every record's fields hold, so that one matching read serves every standing reference of a record.
const EVERY: &str = "hrec";
/// The key and the word of the mark that the strategy `Marked` keeps in the copy itself.
const MARK_KEY: &str = "sync/mark";
const MARK_WORD: &str = "syncmark";
/// The most results that one Find of the contract returns.
const FIND_LIMIT: usize = 32;

static OPERATION: AtomicU64 = AtomicU64::new(0);

/// What was sent to the daemon: commits, reads, and the bytes of the requests and of their answers as JSON.
#[derive(Clone, Copy, Default, Debug)]
struct Sent {
    commits: u64,
    reads: u64,
    /// The searches, each of one page or more, the bytes of their pages and the microseconds the daemon took for them.
    searches: u64,
    read_bytes: u64,
    read_micros: u64,
    /// The bytes of what a listing of the contract would hold of the rows read: the key, the revision and the order.
    entry_bytes: u64,
    bytes: u64,
}

/// A standing reference as a page serves it.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Standing {
    revision: i64,
    order: i64,
    fields: Vec<String>,
}

struct Copy<'a> {
    daemon: &'a KernelDaemon,
    route: RouteHandle,
    sent: Sent,
}

impl<'a> Copy<'a> {
    async fn bind(daemon: &'a KernelDaemon, channel: u16) -> Copy<'a> {
        let route = RouteHandle { channel, epoch: 1 };
        let mut identity = route_identity(daemon.project(), "test", SESSION);
        identity.principal = Some("alice".to_owned());
        let bound = daemon.handler().bind(route, identity).await;
        assert!(matches!(bound, BindOutcome::Accept));
        let sent = Sent::default();
        Copy {
            daemon,
            route,
            sent,
        }
    }

    async fn commit(&mut self, operation: Value) -> Value {
        self.commit_many(vec![operation]).await.remove(0)
    }

    /// One commit of `operations`, each of them on a reference, and what stands behind each. More than one in a
    /// commit is the prototype's: the default branch refuses it.
    async fn commit_many(&mut self, operations: Vec<Value>) -> Vec<Value> {
        let number = OPERATION.fetch_add(1, SeqCst);
        let key = format!("h472-{}-{number}", std::process::id());
        let lone = operations.len() == 1;
        let request = commit_request(self.daemon.project(), &key, &key, operations);
        self.sent.commits += 1;
        self.sent.bytes += serde_json::to_vec(&request).unwrap().len() as u64;
        let answer = self.daemon.bytes_on(self.route, request).await;
        self.sent.bytes += answer.len() as u64;
        let mut answer: Value = serde_json::from_slice(&answer).unwrap();
        assert_eq!(answer["state"]["kind"], "available", "{answer}");
        if lone {
            return vec![answer["reference"].take()];
        }
        match answer["references"].take() {
            Value::Array(told) => told,
            other => panic!("no answer for each operation: {other}"),
        }
    }

    /// Hands a reference in. Where the key stands retired at an order that this one does not pass, it is handed in
    /// once more above that order, which the daemon's answer names and the contract's `missing` does not.
    async fn refer(&mut self, key: &str, revision: i64, order: i64, fields: &[String]) -> i64 {
        let refer = |order: i64| json!({"op": "refer_reference", "key": key, "revision": revision, "order": order, "fields": fields});
        let told = self.commit(refer(order)).await;
        if told["outcome"] == "retired" {
            let above = told["order"].as_i64().unwrap() + 1;
            let told = self.commit(refer(above)).await;
            assert_eq!(told["outcome"], "done", "{key}: {told}");
            return above;
        }
        assert_eq!(told["outcome"], "done", "{key}: {told}");
        order
    }

    /// Retires the reference of a key, at the revision that stands where the host's own is another one.
    async fn retire(&mut self, key: &str, revision: i64) {
        let retire =
            |revision: i64| json!({"op": "retire_reference", "key": key, "revision": revision});
        let told = self.commit(retire(revision)).await;
        if told["outcome"] == "stands" {
            let told = self
                .commit(retire(told["revision"].as_i64().unwrap()))
                .await;
            assert_eq!(told["outcome"], "done", "{key}: {told}");
        }
    }

    /// Every standing reference of the route's principal that holds a term of `query`, read page by page at one
    /// snapshot: what a Find of the source has to read, and what a listing of the source would serve.
    async fn matching(&mut self, query: &str) -> BTreeMap<String, Standing> {
        self.read(Some(query)).await
    }

    /// Every standing reference of the route's principal, by the prototype's page of `decisions_of` with no
    /// `matching`, which the default branch refuses.
    async fn listing(&mut self) -> BTreeMap<String, Standing> {
        self.read(None).await
    }

    async fn read(&mut self, query: Option<&str>) -> BTreeMap<String, Standing> {
        let tip = Some(self.daemon.tip());
        let mut request = read_request(self.daemon.project(), SESSION, "explicit_search", tip);
        if let Some(query) = query {
            request["matching"] = json!(query);
        }
        request["decisions_of"] = json!(REFERENCES);
        let mut found = BTreeMap::new();
        self.sent.searches += 1;
        loop {
            self.sent.reads += 1;
            self.sent.bytes += serde_json::to_vec(&request).unwrap().len() as u64;
            let asked = Instant::now();
            let answer = self.daemon.bytes_on(self.route, request.clone()).await;
            self.sent.read_micros += asked.elapsed().as_micros() as u64;
            self.sent.read_bytes += answer.len() as u64;
            self.sent.bytes += answer.len() as u64;
            let page: Value = serde_json::from_slice(&answer).unwrap();
            assert_eq!(page["state"]["kind"], "available", "{page}");
            for row in page["rows"].as_array().unwrap() {
                let payload = &row["decision"]["payload"];
                let key = payload["summary"].as_str().unwrap().to_owned();
                let (revision, fields): (i64, Vec<String>) =
                    serde_json::from_str(payload["rationale"].as_str().unwrap()).unwrap();
                let order = row["object"]["source_revision"].as_i64().unwrap();
                let entry = json!({"key": key, "revision": revision, "order": order});
                self.sent.entry_bytes += serde_json::to_vec(&entry).unwrap().len() as u64;
                let standing = Standing {
                    revision,
                    order,
                    fields,
                };
                found.insert(key, standing);
            }
            if page["truncated"] == false {
                return found;
            }
            request["before"] = page["next"].clone();
        }
    }
}

/// The bytes of the Kernel store's file and of its log, and the stored revisions of references, all and live.
fn store_state(daemon: &KernelDaemon) -> (u64, i64, i64) {
    let file = daemon.store().db_path_for_test().to_path_buf();
    let size = |path: &Path| std::fs::metadata(path).map_or(0, |held| held.len());
    let flags = rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY;
    let store = rusqlite::Connection::open_with_flags(&file, flags).unwrap();
    let count = |more: &str| -> i64 {
        let sql = format!(
            "SELECT COUNT(*) FROM decisions d JOIN object_registry o ON o.object_id=d.object_id
             WHERE o.domain_id='host-references'{more}"
        );
        store.query_row(&sql, [], |row| row.get(0)).unwrap()
    };
    let bytes = size(&file) + size(&daemon.kernel_log());
    (
        bytes,
        count(""),
        count(" AND d.invalidated_commit_seq IS NULL"),
    )
}

/// A record of the made-up host: its revision, the host's count at its last change, and the words a Find may match.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Record {
    revision: i64,
    changed: i64,
    words: String,
}

/// One change of the host's records, with the revision that the record had ahead of it.
#[derive(Clone, Debug)]
struct Change {
    seq: i64,
    key: String,
    before: Option<i64>,
}

#[derive(Clone)]
struct Host {
    records: BTreeMap<String, Record>,
    /// The host's count of its changes, kept with its records: it never falls back.
    seq: i64,
    made: usize,
    /// What the integration keeps for itself, and a restart of it can lose: every change behind `journal_from`, the
    /// revision it handed in of each key, the count up to which it holds the copy level, and its name and
    /// generation of the copy that it wrote.
    journal: Vec<Change>,
    journal_from: i64,
    handed: BTreeMap<String, i64>,
    level: i64,
    lineage: Option<String>,
    generation: u32,
}

fn words(number: usize, revision: i64) -> String {
    format!("item{number:06} ledger harbor quill r{revision}")
}

impl Host {
    fn new(records: usize) -> Host {
        let mut host = Host {
            records: BTreeMap::new(),
            seq: 0,
            made: 0,
            journal: Vec::new(),
            journal_from: 0,
            handed: BTreeMap::new(),
            level: 0,
            lineage: None,
            generation: 0,
        };
        (0..records).for_each(|_| host.make());
        host
    }

    fn note(&mut self, key: &str, before: Option<i64>) -> i64 {
        self.seq += 1;
        let (seq, key) = (self.seq, key.to_owned());
        self.journal.push(Change { seq, key, before });
        self.seq
    }

    fn make(&mut self) {
        let key = format!("rec/{:06}", self.made);
        let changed = self.note(&key, None);
        let words = words(self.made, 1);
        let record = Record {
            revision: 1,
            changed,
            words,
        };
        self.records.insert(key, record);
        self.made += 1;
    }

    /// Changes one record in `share`, deletes as many others and makes as many new ones.
    fn change(&mut self, share: usize) -> usize {
        let keys: Vec<String> = self.records.keys().cloned().collect();
        let count = (keys.len() / share).max(1);
        let stride = keys.len() / count;
        assert!(stride >= 2, "a changed and a deleted record in each stride");
        for step in 0..count {
            let key = &keys[step * stride];
            let before = self.records[key].revision;
            let changed = self.note(key, Some(before));
            let number: usize = key[4..].parse().unwrap();
            let words = words(number, before + 1);
            let record = Record {
                revision: before + 1,
                changed,
                words,
            };
            self.records.insert(key.clone(), record);
            let key = &keys[step * stride + 1];
            let before = self.records.remove(key).unwrap().revision;
            self.note(key, Some(before));
            self.make();
        }
        count
    }

    /// The integration loses what it kept for itself; the host's records and its count stand.
    fn forget(&mut self) {
        self.journal.clear();
        self.journal_from = self.seq;
        self.handed.clear();
        self.level = 0;
        self.lineage = None;
        self.generation = 0;
    }

    fn fields(&self, key: &str, generation: Option<u32>) -> Vec<String> {
        let mut fields = vec![EVERY.to_owned(), self.records[key].words.clone()];
        fields.extend(generation.map(generation_word));
        fields
    }

    /// The last change of each key behind `level`, where the journal reaches back that far.
    fn changes_behind(&self, level: i64) -> Option<BTreeMap<String, Change>> {
        (level >= self.journal_from).then(|| {
            let behind = self.journal.iter().filter(|change| change.seq > level);
            behind
                .map(|change| (change.key.clone(), change.clone()))
                .collect()
        })
    }
}

fn generation_word(generation: u32) -> String {
    format!("gen{generation:04}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Strategy {
    /// As the contract leaves it to a host: the integration replays its own journal against its own list of hand-ins.
    Replay,
    /// The integration keeps no list: at each start it hands every record in again, under a new order.
    Again,
    /// As `Again`, with each record's own count of its last change as its order, so an unchanged record is equal.
    AgainEqual,
    /// Inside today's requests: a mark, a lineage and a generation kept in the copy itself; the journal behind the
    /// mark where it reaches, else every record under a new generation and a sweep of the earlier ones by search.
    Marked,
    /// With a listing of what stands: the host compares the copy with its records and sends the differences.
    Compared,
}

/// What the copy's mark says: the host's count at which the copy was level, the lineage and the generation.
fn read_mark(mark: &Standing) -> (i64, String, u32) {
    let lineage = mark.fields[1].clone();
    let generation = mark.fields[2]["epoch".len()..].parse().unwrap();
    (mark.revision, lineage, generation)
}

async fn write_mark(host: &mut Host, copy: &mut Copy<'_>) {
    host.seq += 1;
    let lineage = host.lineage.clone().unwrap();
    let fields = [
        MARK_WORD.to_owned(),
        lineage,
        format!("epoch{:04}", host.generation),
    ];
    copy.refer(MARK_KEY, host.seq, host.seq, &fields).await;
    host.level = host.seq;
}

/// Sends the last change of each key: a hand-in under the order of the change, or a retirement.
async fn replay(
    host: &mut Host,
    copy: &mut Copy<'_>,
    changes: BTreeMap<String, Change>,
    generation: Option<u32>,
) {
    for (key, change) in changes {
        if let Some(revision) = host.records.get(&key).map(|record| record.revision) {
            let fields = host.fields(&key, generation);
            copy.refer(&key, revision, change.seq, &fields).await;
            host.handed.insert(key, revision);
        } else if let Some(revision) = host.handed.remove(&key).or(change.before) {
            copy.retire(&key, revision).await;
        }
    }
}

/// Hands every record in: under a new order each, or under the count of its own last change.
async fn hand_all_in(host: &mut Host, copy: &mut Copy<'_>, generation: Option<u32>, equal: bool) {
    let keys: Vec<String> = host.records.keys().cloned().collect();
    let mut references = Vec::with_capacity(keys.len());
    for key in keys {
        let (revision, mut order) = (host.records[&key].revision, host.records[&key].changed);
        if !equal {
            host.seq += 1;
            order = host.seq;
        }
        let fields = host.fields(&key, generation);
        host.handed.insert(key.clone(), revision);
        references.push((key, revision, order, fields));
    }
    refer_all(copy, &references).await;
}

/// How many operations on references one commit holds: 1 on the default branch, and `H472_BATCH` on the prototype.
fn batch() -> usize {
    std::env::var("H472_BATCH").map_or(1, |batch| batch.parse().unwrap())
}

/// Hands the references in, one a commit, or a batch of them a commit.
async fn refer_all(copy: &mut Copy<'_>, references: &[(String, i64, i64, Vec<String>)]) {
    if batch() == 1 {
        for (key, revision, order, fields) in references {
            copy.refer(key, *revision, *order, fields).await;
        }
        return;
    }
    for chunk in references.chunks(batch()) {
        let refer = |(key, revision, order, fields): &(String, i64, i64, Vec<String>)| json!({"op": "refer_reference", "key": key, "revision": revision, "order": order, "fields": fields});
        let told = copy.commit_many(chunk.iter().map(refer).collect()).await;
        assert_eq!(told.len(), chunk.len());
        assert!(
            told.iter().all(|told| told["outcome"] == "done"),
            "{told:?}"
        );
    }
}

/// Retires the references, one a commit, or a batch of them a commit.
async fn retire_all(copy: &mut Copy<'_>, references: &[(&String, i64)]) {
    if batch() == 1 {
        for (key, revision) in references {
            copy.retire(key, *revision).await;
        }
        return;
    }
    for chunk in references.chunks(batch()) {
        let retire = |(key, revision): &(&String, i64)| json!({"op": "retire_reference", "key": key, "revision": revision});
        let told = copy.commit_many(chunk.iter().map(retire).collect()).await;
        assert!(
            told.iter().all(|told| told["outcome"] == "done"),
            "{told:?}"
        );
    }
}

/// Every record under a new generation, then the references of the generations from `swept_from` on that still
/// stand, found by a search for the generation's word and retired, at most a Find's limit behind each search.
async fn full_sync(host: &mut Host, copy: &mut Copy<'_>, swept_from: u32) {
    host.generation += 1;
    if host.lineage.is_none() {
        let number = u64::from(std::process::id()) * 7919 + OPERATION.load(SeqCst);
        host.lineage = Some(format!("lineage{:08}", number % 100_000_000));
    }
    hand_all_in(host, copy, Some(host.generation), false).await;
    for generation in swept_from..host.generation {
        loop {
            let dead = copy.matching(&generation_word(generation)).await;
            if dead.is_empty() {
                break;
            }
            let dead: Vec<(&String, i64)> = (dead.iter().take(FIND_LIMIT))
                .map(|(key, standing)| (key, standing.revision))
                .collect();
            retire_all(copy, &dead).await;
        }
    }
    write_mark(host, copy).await;
}

async fn marked(host: &mut Host, copy: &mut Copy<'_>) -> &'static str {
    let Some(mark) = copy.matching(MARK_WORD).await.remove(MARK_KEY) else {
        full_sync(host, copy, host.generation.max(1)).await;
        return "no mark in the copy: every record handed in";
    };
    let (level, lineage, generation) = read_mark(&mark);
    let own = host.lineage.as_deref() == Some(lineage.as_str())
        && generation == host.generation
        && level <= host.level;
    match own.then(|| host.changes_behind(level)).flatten() {
        Some(changes) if changes.is_empty() => "the mark is level: nothing sent",
        Some(changes) => {
            replay(host, copy, changes, Some(host.generation)).await;
            write_mark(host, copy).await;
            "the journal behind the copy's mark"
        }
        None => {
            (host.lineage, host.generation) = (Some(lineage), generation);
            full_sync(host, copy, generation).await;
            "a new generation, the earlier one swept"
        }
    }
}

/// Reads what stands and sends the differences: no list and no journal of the integration's own is read.
async fn compared(host: &mut Host, copy: &mut Copy<'_>) {
    // `H472_LIST` asks for the prototype's page; else the listing is a search for the word that every record holds.
    let standing = match std::env::var("H472_LIST") {
        Ok(_) => copy.listing().await,
        Err(_) => copy.matching(EVERY).await,
    };
    let keys: Vec<String> = host.records.keys().cloned().collect();
    let mut references = Vec::new();
    for key in keys {
        let (revision, fields) = (host.records[&key].revision, host.fields(&key, None));
        let held = standing.get(&key);
        if held.is_some_and(|held| held.revision == revision && held.fields == fields) {
            continue;
        }
        host.seq = (host.seq + 1).max(held.map_or(0, |held| held.order + 1));
        references.push((key, revision, host.seq, fields));
    }
    refer_all(copy, &references).await;
    let is_dead = |(key, _): &(&String, &Standing)| !host.records.contains_key(*key);
    let dead: Vec<(&String, i64)> = (standing.iter().filter(is_dead))
        .map(|(key, held)| (key, held.revision))
        .collect();
    retire_all(copy, &dead).await;
}

async fn reconcile(strategy: Strategy, host: &mut Host, copy: &mut Copy<'_>) -> &'static str {
    match strategy {
        Strategy::Replay => {
            let changes = host.changes_behind(host.level).unwrap_or_default();
            replay(host, copy, changes, None).await;
            host.level = host.seq;
            "its own journal against its own list"
        }
        Strategy::Again => {
            hand_all_in(host, copy, None, false).await;
            "every record under a new order"
        }
        Strategy::AgainEqual => {
            hand_all_in(host, copy, None, true).await;
            "every record under its own change count"
        }
        Strategy::Marked => marked(host, copy).await,
        Strategy::Compared => {
            compared(host, copy).await;
            "a listing of the copy, compared"
        }
    }
}

/// One start of the daemon over `data`, one reconciliation by `strategy` and a comparison of what then stands with
/// the host's records, printed as a row.
async fn start_and_reconcile(
    data: tempfile::TempDir,
    strategy: Strategy,
    case: &str,
    host: &mut Host,
) -> tempfile::TempDir {
    let daemon = KernelDaemon::start_in(data, None).await;
    let before = store_state(&daemon);
    let mut copy = Copy::bind(&daemon, 8).await;
    let started = Instant::now();
    let did = reconcile(strategy, host, &mut copy).await;
    let seconds = started.elapsed().as_secs_f64();
    let after = store_state(&daemon);
    let sent = copy.sent;
    let mut reader = Copy::bind(&daemon, 9).await;
    let started_scan = Instant::now();
    let standing = reader.matching(EVERY).await;
    let scan = started_scan.elapsed().as_secs_f64();
    let is_dead = |key: &&String| !host.records.contains_key(*key);
    let dead: Vec<&String> = standing.keys().filter(is_dead).collect();
    let is_outdated = |(key, held): &(&String, &Standing)| {
        let record = host.records.get(*key);
        record.is_some_and(|record| {
            record.revision != held.revision || record.words != held.fields[1]
        })
    };
    let outdated = standing.iter().filter(is_outdated).count();
    let is_missing = |key: &&String| !standing.contains_key(*key);
    let missing = host.records.keys().filter(is_missing).count();
    // What a search for a deleted record's own word is still served.
    let mut served = None;
    if let Some(key) = dead.first() {
        let found = reader.matching(&format!("item{}", &key[4..])).await;
        served = Some(format!(
            "a search for item{} is served {found:?}",
            &key[4..]
        ));
    }
    let (dead, live_rows) = (dead.len(), after.2);
    let file = daemon.store().db_path_for_test().to_path_buf();
    let log = daemon.kernel_log();
    let data = daemon.shutdown_keeping_data().await;
    // `H472_KEEP` names a directory that keeps a copy of the data directory behind each row, for a look at its tables.
    if let Ok(keep) = std::env::var("H472_KEEP") {
        let name = format!("{}-{strategy:?}-{case}", host.records.len());
        copy_tree(data.path(), &Path::new(&keep).join(name));
    }
    let size = |path: &Path| std::fs::metadata(path).map_or(0, |held| held.len());
    // Behind the shutdown: the store's file with what is left of its log.
    let closed = size(&file) + size(&log);
    println!(
        "ROW records={} strategy={strategy:?} case={case} batch={} commits={} searches={} reads={} read_bytes={} entry_bytes={} read_seconds={:.3} bytes={} seconds={seconds:.3} \
         open_bytes={:+} closed_bytes={:+} stored_rows={:+} live_rows={live_rows} dead={dead} outdated={outdated} \
         missing={missing} audit_seconds={scan:.3} did=\"{did}\"",
        host.records.len(),
        batch(),
        sent.commits,
        sent.searches,
        sent.reads,
        sent.read_bytes,
        sent.entry_bytes,
        sent.read_micros as f64 / 1e6,
        sent.bytes,
        after.0 as i64 - before.0 as i64,
        closed as i64 - before.0 as i64,
        after.1 - before.1,
    );
    if let Some(served) = served {
        println!("DEAD strategy={strategy:?} case={case} {served}");
    }
    data
}

fn copy_tree(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    std::fs::set_permissions(to, std::fs::metadata(from).unwrap().permissions()).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let kind = entry.file_type().unwrap();
        if kind.is_dir() {
            copy_tree(&entry.path(), &to.join(entry.file_name()));
        } else if kind.is_file() {
            std::fs::copy(entry.path(), to.join(entry.file_name())).unwrap();
        }
    }
}

fn empty(directory: &Path) {
    for entry in std::fs::read_dir(directory).unwrap() {
        let entry = entry.unwrap();
        if entry.file_type().unwrap().is_dir() {
            std::fs::remove_dir_all(entry.path()).unwrap();
        } else {
            std::fs::remove_file(entry.path()).unwrap();
        }
    }
}

/// Puts the copy that was kept back in the place of the data directory, as a restore from a backup does.
fn restore(kept: &Path, data: &Path) {
    empty(data);
    copy_tree(kept, data);
}

/// The cases of a restart, each from the copy as it stood behind the first hand-in of every record:
/// `away`, the host changed, deleted and made records while the integration was off, and the integration kept what
/// it holds for itself; `lost-list`, the same, and the integration lost that; `rolled-back`, the integration levelled
/// the copy behind `away`, and the data directory was then put back from the copy kept ahead of it; `copy-lost`, the
/// data directory was emptied behind `away`.
const CASES: [&str; 4] = ["away", "lost-list", "rolled-back", "copy-lost"];

/// `H472_SIZES` holds the numbers of records, and `H472_ONLY` the cells to run as `Strategy:case`; unset, every cell.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_copy_behind_a_restart() {
    let sizes = std::env::var("H472_SIZES").unwrap_or_else(|_| "1000".to_owned());
    let only = std::env::var("H472_ONLY").ok();
    let wanted = |strategy: Strategy, case: &str| {
        let cell = format!("{strategy:?}:{case}");
        only.as_ref()
            .is_none_or(|only| only.split(',').any(|one| one == cell))
    };
    let strategies = [
        Strategy::Replay,
        Strategy::Again,
        Strategy::AgainEqual,
        Strategy::Marked,
        Strategy::Compared,
    ];
    for records in sizes.split(',').map(|size| size.parse::<usize>().unwrap()) {
        let kept = tempfile::tempdir().unwrap();
        let (plain, with_mark) = (kept.path().join("plain"), kept.path().join("marked"));
        let mut data = tempfile::tempdir().unwrap();
        let (mut plain_host, mut marked_host) = (Host::new(records), Host::new(records));
        // The first hand-in of the plain copy is left out where every wanted cell is `Marked`'s.
        let others = strategies
            .iter()
            .filter(|strategy| **strategy != Strategy::Marked);
        let mut others = others.flat_map(|strategy| CASES.map(|case| (*strategy, case)));
        if others.any(|(strategy, case)| wanted(strategy, case)) {
            data = start_and_reconcile(data, Strategy::Replay, "first", &mut plain_host).await;
            copy_tree(data.path(), &plain);
            empty(data.path());
        }
        // The marked copy's first hand-in is made but where cells are named and none of them is `Marked`'s.
        if only.is_none() || CASES.iter().any(|case| wanted(Strategy::Marked, case)) {
            data = start_and_reconcile(data, Strategy::Marked, "first", &mut marked_host).await;
            copy_tree(data.path(), &with_mark);
        }
        for strategy in strategies {
            let (kept, first) = match strategy {
                Strategy::Marked => (&with_mark, &marked_host),
                _ => (&plain, &plain_host),
            };
            let mut levelled: Option<Host> = None;
            for case in CASES {
                if !wanted(strategy, case) {
                    continue;
                }
                let mut host = first.clone();
                if case == "away" || case == "lost-list" {
                    host.change(100);
                    if case == "lost-list" {
                        host.forget();
                    }
                    restore(kept, data.path());
                } else {
                    if levelled.is_none() {
                        host.change(100);
                        restore(kept, data.path());
                        data = start_and_reconcile(data, strategy, "away", &mut host).await;
                        levelled = Some(host);
                    }
                    host = levelled.clone().unwrap();
                    if case == "rolled-back" {
                        restore(kept, data.path());
                    } else {
                        empty(data.path());
                    }
                }
                data = start_and_reconcile(data, strategy, case, &mut host).await;
                if case == "away" {
                    levelled = Some(host);
                }
            }
        }
    }
}

/// The prototype that takes several operations on references in one commit still refuses one beside an operation of
/// another kind, in either order, and a preview of two; it writes nothing for them. On the default branch's code the
/// commit of two references that opens this test is refused too, so the test is the prototype's own.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_reference_beside_another_kind_of_operation_is_refused() {
    let daemon = KernelDaemon::start().await;
    let mut copy = Copy::bind(&daemon, 8).await;
    let refer = |key: &str| json!({"op": "refer_reference", "key": key, "revision": 1, "order": 1, "fields": []});
    let told = copy.commit_many(vec![refer("one"), refer("two")]).await;
    assert!(
        told.iter().all(|told| told["outcome"] == "done"),
        "{told:?}"
    );
    let tip = daemon.tip();
    let other = json!({"op": "retire_decision", "object_id": "none"});
    for (name, operations) in [
        ("behind", vec![refer("three"), other.clone()]),
        ("ahead", vec![other, refer("three")]),
    ] {
        let request = commit_request(daemon.project(), name, name, operations);
        let answer = daemon.call_on(copy.route, request).await;
        let state = json!({"state": {"kind": "invalid", "reason": "invalid_input"}});
        assert_eq!(answer, state, "{name}");
    }
    let mut preview = commit_request(
        daemon.project(),
        "preview",
        "preview",
        vec![refer("three"), refer("four")],
    );
    preview["preview"] = json!(true);
    let answer = daemon.call_on(copy.route, preview).await;
    assert_eq!(answer["state"]["kind"], "invalid", "{answer}");
    assert_eq!(daemon.tip(), tip);
}
