//! Outside seat h349 (explore, fields): measurements, not checks. Each test is ignored and prints lines that begin
//! `H349`; none asserts more than that a request was taken. They stand on a branch of the seat's own and land nowhere.
//!
//! The target is the access end of a `reference` source (`docs/host-wire-protocol.md`, Section 7.22, and the section on
//! references of `docs/portable-contract.md`): a host hands in one reference a record and a principal, and where a
//! principal's access ends it retires each, one a commit. The arms:
//!
//! - `ruled`: every reader's own reference of every record, and an access end by one `retire_reference` a record.
//! - `audience`: the records handed in once under a principal that names the audience, the reader's membership held by
//!   the host alone, and an access end with no write.
//! - `setwise`: as `ruled`, with the access end by `retire_references` of up to 256 keys a commit (the seat's prototype).
//! - `principal`: as `ruled`, with the access end by `retire_references` that names no key and takes every reference of
//!   the route's principal, 256 a commit, behind which the host hands in again what the reader may still read.
//! - `lazy`: as `ruled`, but the host retires only what a Find's results show dead and asks again, until the Find holds
//!   the reader's own record; `lazy_setwise` retires each Find's dead results in one commit.
//!
//! `H349_N` records, `H349_P` readers, `H349_ARM` the arm. One Find is read as the portable gateway scans: matching
//! pages with `top` 32, newest first, until 32 rows are held or the pages end.
//!
//! `H349_N=1000 H349_P=8 H349_ARM=ruled cargo test --release --locked -p daemon --all-features --test
//! workspace_lifecycle -- --ignored h349_access_end --nocapture`

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use host_runtime::RouteHandle;
use serde_json::{Value, json};

use super::delete::bind_as;
use super::scene::{KERNEL_STORE, count};
use super::support::kernel_daemon::{KernelDaemon, SESSION, commit_request, state_kind};

const DOMAIN: &str = "host-references";
/// The word that every record's fields hold, and the reader's own record too.
const COMMON: &str = "quarterly";
const LIMIT: usize = 32;

fn env(name: &str, default: usize) -> usize {
    std::env::var(name)
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn refer(key: &str, revision: i64, order: i64, fields: &[&str]) -> Value {
    json!({"op": "refer_reference", "key": key, "revision": revision, "order": order, "fields": fields})
}

fn retire(key: &str, revision: i64) -> Value {
    json!({"op": "retire_reference", "key": key, "revision": revision})
}

/// The bytes of every file under `root` once the Kernel store's log is folded into its file, the bytes of that file
/// alone, and the decision rows that it holds.
fn settled(daemon: &KernelDaemon) -> (u64, u64, i64) {
    let deadline = Instant::now() + Duration::from_secs(120);
    assert!(daemon.store().checkpoint_truncate(deadline).unwrap());
    let root = daemon.data_home();
    let store = std::fs::metadata(root.join(KERNEL_STORE)).unwrap().len();
    let rows = count(root, "SELECT COUNT(*) FROM decisions");
    (bytes_under(root), store, rows)
}

/// The bytes of every file under `root`.
fn bytes_under(root: &Path) -> u64 {
    let mut total = 0;
    let mut left = vec![root.to_owned()];
    while let Some(directory) = left.pop() {
        for entry in std::fs::read_dir(&directory).unwrap() {
            let entry = entry.unwrap();
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                left.push(entry.path());
            } else if kind.is_file() {
                total += entry.metadata().unwrap().len();
            }
        }
    }
    total
}

/// A route of one principal.
struct Host<'a> {
    daemon: &'a KernelDaemon,
    route: RouteHandle,
    sent: AtomicUsize,
}

/// What one Find held: the keys of its rows in rank order, the pages it read and the time it took.
struct Found {
    keys: Vec<String>,
    pages: usize,
    took: Duration,
}

impl Found {
    /// The rows of the team's records, which are dead once the reader's access has ended, and those of the reader's own.
    fn counts(&self) -> (usize, usize) {
        let team = self
            .keys
            .iter()
            .filter(|key| key.starts_with("doc/"))
            .count();
        (team, self.keys.len() - team)
    }
}

impl<'a> Host<'a> {
    async fn open(daemon: &'a KernelDaemon, channel: u16, principal: &str) -> Self {
        let root = daemon.project();
        Self {
            daemon,
            route: bind_as(daemon, channel, root, "test", SESSION, Some(principal)).await,
            sent: AtomicUsize::new(0),
        }
    }

    /// Sends `operation` alone in a commit under an operation key of its own, which holds no text of it.
    async fn send(&self, operation: Value) -> Value {
        let sent = self.sent.fetch_add(1, Ordering::Relaxed);
        let key = format!("{}-{sent}", self.route.channel);
        let request = commit_request(self.daemon.project(), &key, &key, vec![operation]);
        let answer = self.daemon.call_on(self.route, request).await;
        assert_eq!(state_kind(&answer), "available", "{answer}");
        answer
    }

    /// One Find of `words` at `LIMIT`, read as the gateway's scan reads: pages newest first, each with `top`, until
    /// `LIMIT` rows are held or the pages end.
    async fn find(&self, words: &str) -> Found {
        let started = Instant::now();
        let (mut keys, mut pages, mut before) = (Vec::new(), 0, Value::Null);
        loop {
            let request = json!({
                "method": "kernel.read", "session_id": SESSION, "project_root": self.daemon.project(),
                "surface": "explicit_search", "gated": false,
                "matching": words, "decisions_of": DOMAIN, "top": LIMIT, "before": before,
            });
            let page = self.daemon.call_on(self.route, request).await;
            assert_eq!(state_kind(&page), "available", "{page}");
            pages += 1;
            for row in page["rows"].as_array().unwrap() {
                let rationale = row["decision"]["payload"]["rationale"].as_str().unwrap();
                let kept: Value = serde_json::from_str(rationale).unwrap();
                keys.push(kept[0].as_str().unwrap().to_owned());
            }
            before = page["next"].clone();
            if keys.len() >= LIMIT || page["truncated"] != json!(true) || before.is_null() {
                break;
            }
        }
        keys.truncate(LIMIT);
        Found {
            keys,
            pages,
            took: started.elapsed(),
        }
    }

    /// The median of five Finds, with the counts of the last.
    async fn find_timed(&self, words: &str) -> (Found, Duration) {
        let mut times = Vec::new();
        let mut last = self.find(words).await;
        for _ in 0..4 {
            times.push(last.took);
            last = self.find(words).await;
        }
        times.push(last.took);
        times.sort();
        (last, times[2])
    }
}

fn line(arm: &str, n: usize, p: usize, what: &str, rest: String) {
    println!("H349 arm={arm} n={n} p={p} {what} {rest}");
}

fn found_line(arm: &str, n: usize, p: usize, what: &str, found: &Found, median: Duration) {
    let (team, own) = found.counts();
    let rest = format!(
        "rows={} team={team} own={own} pages={} median_ms={:.3}",
        found.keys.len(),
        found.pages,
        median.as_secs_f64() * 1e3
    );
    line(arm, n, p, what, rest);
}

/// The access end of reader 0 over `H349_N` records that `H349_P` readers may read.
#[tokio::test]
#[ignore = "a measurement of the outside seat h349"]
async fn h349_access_end() {
    let (n, p) = (env("H349_N", 100), env("H349_P", 1));
    let arm = std::env::var("H349_ARM").unwrap_or_else(|_| "ruled".to_owned());
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let mut readers = Vec::new();
    for reader in 0..p {
        let principal = format!("reader-{reader}");
        readers.push(Host::open(&daemon, 100 + reader as u16, &principal).await);
    }
    let team = Host::open(&daemon, 99, "team-alpha").await;
    // The reader's own record, handed in ahead of every other, so that it ranks behind them.
    let own = refer("own/1", 1, 1, &["own quarterly ledger"]);
    readers[0].send(own).await;
    let ((bytes, store, rows), tip) = (settled(&daemon), daemon.tip());
    let started = Instant::now();
    for record in 0..n {
        let key = format!("doc/{record}");
        let title = format!("title{record} {COMMON}");
        let fields = [title.as_str(), "team alpha"];
        if arm == "audience" {
            team.send(refer(&key, 1, 1, &fields)).await;
        } else {
            for reader in &readers {
                reader.send(refer(&key, 1, 1, &fields)).await;
            }
        }
    }
    let took = started.elapsed().as_secs_f64();
    let writes = daemon.tip() - tip;
    let after = settled(&daemon);
    if let Ok(keep) = std::env::var("H349_KEEP") {
        std::fs::copy(root.join(KERNEL_STORE), format!("{keep}.handed-in")).unwrap();
    }
    let grown = after.0 - bytes;
    let rest = format!(
        "writes={writes} seconds={took:.3} ms_per_write={:.3} bytes={grown} store_bytes={} rows={} bytes_per_write={}",
        took * 1e3 / writes as f64,
        after.1 - store,
        after.2 - rows,
        grown / writes as u64
    );
    line(&arm, n, p, "hand_in", rest);

    // The reader's Find while its access stands.
    let (found, median) = readers[0].find_timed(COMMON).await;
    found_line(&arm, n, p, "find_before reader=0 route=own", &found, median);
    if arm == "audience" {
        let (found, median) = team.find_timed(COMMON).await;
        found_line(
            &arm,
            n,
            p,
            "find_before reader=0 route=team",
            &found,
            median,
        );
    }

    // The access end of reader 0.
    let tip = daemon.tip();
    let mut spent = Duration::ZERO;
    if arm == "ruled" {
        for record in 0..n {
            if n >= 10 && record > 0 && record % (n / 10) == 0 {
                let found = readers[0].find(COMMON).await;
                let what = format!(
                    "find_during retired={record} seconds_in={:.3}",
                    spent.as_secs_f64()
                );
                found_line(&arm, n, p, &what, &found, found.took);
            }
            let started = Instant::now();
            readers[0].send(retire(&format!("doc/{record}"), 1)).await;
            spent += started.elapsed();
        }
    } else if arm == "lazy" || arm == "lazy_setwise" {
        // The host retires what a Find's results show dead and asks again, until the Find holds the reader's own record.
        let (mut finds, mut reading) = (0, Duration::ZERO);
        loop {
            let found = readers[0].find(COMMON).await;
            finds += 1;
            reading += found.took;
            if found.counts().1 > 0 || found.keys.is_empty() {
                break;
            }
            let started = Instant::now();
            if arm == "lazy" {
                for key in &found.keys {
                    readers[0].send(retire(key, 1)).await;
                }
            } else {
                let entries: Vec<Value> = (found.keys.iter())
                    .map(|key| json!({"key": key, "revision": 1}))
                    .collect();
                let operation = json!({"op": "retire_references", "entries": entries});
                readers[0].send(operation).await;
            }
            spent += started.elapsed();
        }
        let rest = format!(
            "finds={finds} find_seconds={:.3} retire_seconds={:.3} seconds_to_the_live_record={:.3}",
            reading.as_secs_f64(),
            spent.as_secs_f64(),
            (reading + spent).as_secs_f64()
        );
        line(&arm, n, p, "first_find_behind_the_access_end", rest);
    } else if arm == "principal" {
        // The host names no key: every reference of the reader's principal goes, 256 a commit, and the host hands in
        // again the one record that the reader may still read.
        loop {
            let started = Instant::now();
            let answer = readers[0].send(json!({"op": "retire_references"})).await;
            spent += started.elapsed();
            if answer["reference"]["retired"].as_u64().unwrap() < 256 {
                break;
            }
        }
        let started = Instant::now();
        let own = refer("own/1", 1, 2, &["own quarterly ledger"]);
        readers[0].send(own).await;
        spent += started.elapsed();
    } else if arm == "setwise" {
        let records: Vec<usize> = (0..n).collect();
        for (batch, records) in records.chunks(256).enumerate() {
            if batch > 0 {
                let found = readers[0].find(COMMON).await;
                let what = format!(
                    "find_during retired={} seconds_in={:.3}",
                    batch * 256,
                    spent.as_secs_f64()
                );
                found_line(&arm, n, p, &what, &found, found.took);
            }
            let entries: Vec<Value> = (records.iter())
                .map(|record| json!({"key": format!("doc/{record}"), "revision": 1}))
                .collect();
            let started = Instant::now();
            let operation = json!({"op": "retire_references", "entries": entries});
            readers[0].send(operation).await;
            spent += started.elapsed();
        }
    }
    let writes = daemon.tip() - tip;
    let rest = format!("writes={writes} seconds={:.3}", spent.as_secs_f64());
    line(&arm, n, p, "access_end", rest);

    // The reader's Find behind the access end, and a second reader's, whose access stands.
    let (found, median) = readers[0].find_timed(COMMON).await;
    found_line(&arm, n, p, "find_after reader=0 route=own", &found, median);
    if p > 1 && arm != "audience" {
        let (found, median) = readers[1].find_timed(COMMON).await;
        found_line(&arm, n, p, "find_after reader=1 route=own", &found, median);
    }
    if arm == "audience" {
        let (found, median) = team.find_timed(COMMON).await;
        found_line(&arm, n, p, "find_after member route=team", &found, median);
    }
    let (bytes, store, rows) = settled(&daemon);
    if let Ok(keep) = std::env::var("H349_KEEP") {
        std::fs::copy(root.join(KERNEL_STORE), keep).unwrap();
    }
    let live = count(
        root,
        "SELECT COUNT(*) FROM decisions d JOIN object_registry o ON o.object_id=d.object_id WHERE o.invalidated_commit_seq IS NULL",
    );
    let rest = format!(
        "bytes={bytes} store_bytes={store} rows={rows} live_rows={live} tip={}",
        daemon.tip()
    );
    line(&arm, n, p, "end", rest);
}

/// What stands under the data root behind an access end, in each arm: how many rows hold a word of the records' fields,
/// and which files hold a word of their keys, a word of their fields, and the body of a record, its digest and its
/// length, which the host keeps and never hands in.
#[tokio::test]
#[ignore = "a measurement of the outside seat h349"]
async fn h349_what_stands() {
    use super::support::data_files::holding;
    use sha2::Digest as _;

    const RECORDS: usize = 40;
    let body = "umbraldrift ".repeat(4_000);
    let digest = format!("{:x}", sha2::Sha256::digest(body.as_bytes()));
    let length = "271828183";
    let needles = [
        "kestrelvault",
        "quillbrook",
        "umbraldrift",
        digest.as_str(),
        length,
    ];
    for arm in ["ruled", "setwise", "principal", "audience"] {
        let daemon = KernelDaemon::start().await;
        let root = daemon.data_home();
        let readers = [
            Host::open(&daemon, 100, "reader-0").await,
            Host::open(&daemon, 101, "reader-1").await,
        ];
        let team = Host::open(&daemon, 99, "team-alpha").await;
        for record in 0..RECORDS {
            let key = format!("kestrelvault/{record}");
            let title = format!("title{record} quillbrook");
            let fields = [title.as_str(), "team alpha"];
            if arm == "audience" {
                team.send(refer(&key, 1, 1, &fields)).await;
            } else {
                for reader in &readers {
                    reader.send(refer(&key, 1, 1, &fields)).await;
                }
            }
        }
        let report = |phase: &str| {
            let _ = settled(&daemon);
            let sql = "SELECT COUNT(*) FROM decisions WHERE CAST(decision_payload AS TEXT) LIKE '%quillbrook%'";
            let rows = count(root, sql);
            let files: Vec<String> = (holding(root, &needles).iter().zip(needles))
                .map(|(files, needle)| {
                    format!("{}={}", &needle[..needle.len().min(12)], files.len())
                })
                .collect();
            println!(
                "H349 what_stands arm={arm} phase={phase} rows_with_field_word={rows} files_holding: {}",
                files.join(" ")
            );
        };
        report("handed_in");
        // Reader 0's access ends.
        let pairs = |records: std::ops::Range<usize>| -> Vec<Value> {
            records
                .map(|record| json!({"key": format!("kestrelvault/{record}"), "revision": 1}))
                .collect()
        };
        match arm {
            "ruled" => {
                for record in 0..RECORDS {
                    let key = format!("kestrelvault/{record}");
                    readers[0].send(retire(&key, 1)).await;
                }
            }
            "setwise" => {
                let operation = json!({"op": "retire_references", "entries": pairs(0..RECORDS)});
                let answer = readers[0].send(operation).await;
                println!("H349 what_stands arm={arm} answer={}", answer["reference"]);
            }
            "principal" => {
                let answer = readers[0].send(json!({"op": "retire_references"})).await;
                println!("H349 what_stands arm={arm} answer={}", answer["reference"]);
            }
            _ => {}
        }
        report("reader_0_ended");
        let found = readers[0].find("quillbrook").await;
        let other = if arm == "audience" {
            &team
        } else {
            &readers[1]
        };
        let stands = other.find("quillbrook").await;
        println!(
            "H349 what_stands arm={arm} reader_0_finds={} the_other_finds={}",
            found.keys.len(),
            stands.keys.len()
        );
        // The second reader's access ends too, and with it the last holder's.
        match arm {
            "ruled" => {
                for record in 0..RECORDS {
                    let key = format!("kestrelvault/{record}");
                    readers[1].send(retire(&key, 1)).await;
                }
            }
            "setwise" => {
                let operation = json!({"op": "retire_references", "entries": pairs(0..RECORDS)});
                readers[1].send(operation).await;
                // The same set sent again changes nothing, and one that names what never stood neither.
                let again = json!({"op": "retire_references", "entries": pairs(0..RECORDS + 3)});
                let answer = readers[1].send(again).await;
                println!("H349 what_stands arm={arm} again={}", answer["reference"]);
            }
            "principal" => {
                readers[1].send(json!({"op": "retire_references"})).await;
                let answer = readers[1].send(json!({"op": "retire_references"})).await;
                println!("H349 what_stands arm={arm} again={}", answer["reference"]);
            }
            _ => {
                let operation = json!({"op": "retire_references", "entries": pairs(0..RECORDS)});
                team.send(operation).await;
            }
        }
        report("every_holder_ended");
    }
}

/// Churn: `H349_N` records of one reader, each handed in `H349_H` times, as a host does that hands a record in again at
/// each new revision of it. Printed behind the rounds 1, 2, 4, 8 and so on: what a hand-in costs, what the store holds,
/// and what a Find of the reader costs.
#[tokio::test]
#[ignore = "a measurement of the outside seat h349"]
async fn h349_churn() {
    let (n, h) = (env("H349_N", 1_000), env("H349_H", 16));
    let daemon = KernelDaemon::start().await;
    let reader = Host::open(&daemon, 100, "reader-0").await;
    let (_, store, rows) = settled(&daemon);
    for round in 1..=h {
        let started = Instant::now();
        for record in 0..n {
            let title = format!("title{record} {COMMON} round{round}");
            let fields = [title.as_str(), "team alpha"];
            let order = round as i64;
            reader
                .send(refer(&format!("doc/{record}"), order, order, &fields))
                .await;
        }
        let took = started.elapsed().as_secs_f64();
        if round.is_power_of_two() || round == h {
            let (_, store_now, rows_now) = settled(&daemon);
            let (found, median) = reader.find_timed(COMMON).await;
            println!(
                "H349 churn n={n} round={round} ms_per_hand_in={:.3} store_bytes={} rows={} find_rows={} find_pages={} \
                 find_median_ms={:.3}",
                took * 1e3 / n as f64,
                store_now - store,
                rows_now - rows,
                found.keys.len(),
                found.pages,
                median.as_secs_f64() * 1e3
            );
        }
    }
}

/// What stands of one reference behind its retirement, beside the order and a digest of its key: its revision, in the
/// receipt of its hand-in. The revision's digits are searched under the data root ahead of the retirement and behind it.
#[tokio::test]
#[ignore = "a measurement of the outside seat h349"]
async fn h349_revision_behind_a_retire() {
    use super::support::data_files::holding;

    const REVISION: i64 = 777_123_456;
    let digits = REVISION.to_string();
    let daemon = KernelDaemon::start().await;
    let root = daemon.data_home();
    let reader = Host::open(&daemon, 100, "reader-0").await;
    let answer = reader
        .send(refer("ledger/41", REVISION, 5, &["owner brackenwell"]))
        .await;
    println!("H349 revision refer={}", answer["reference"]);
    let report = |phase: &str| {
        let _ = settled(&daemon);
        let files = holding(root, &[digits.as_str(), "ledger/41", "brackenwell"]);
        let sql = format!(
            "SELECT COUNT(*) FROM operation_receipts WHERE CAST(result_payload AS TEXT) LIKE '%{digits}%'"
        );
        let receipts = count(root, &sql);
        println!(
            "H349 revision phase={phase} files_holding: revision={:?} key={:?} field={:?} receipts_with_the_revision={receipts}",
            files[0], files[1], files[2]
        );
    };
    report("handed_in");
    let answer = reader.send(retire("ledger/41", REVISION)).await;
    println!("H349 revision retire={}", answer["reference"]);
    report("retired");
    let sql = format!(
        "SELECT CAST(result_payload AS TEXT) FROM operation_receipts WHERE CAST(result_payload AS TEXT) LIKE '%{digits}%'"
    );
    let kept: String = (super::scene::kernel(root).query_row(&sql, [], |row| row.get(0))).unwrap();
    println!("H349 revision receipt_behind_the_retire={kept}");
}
