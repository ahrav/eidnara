//! Outside seat h497 (explore, fields; for the source's statement O3.2): what the change of a host's pointer costs on
//! the rows of `docs/host-wire-protocol.md`, Section 7.22, and what a purge that a debt drives would cost in its place.
//!
//! Every test here is ignored: each is a measurement on the real handler and the real Kernel store that prints a table,
//! and asserts only what the table stands on. None of this file lands; it stands on the branch
//! `eid-outside/eid-1/outside-h497-fields` alone.
//!
//! `cargo test --release --locked -p daemon --all-features --test workspace_lifecycle outside_h497 -- --ignored
//! --nocapture --test-threads=1`
//!
//! `H497_ARM` chooses the rule: `landed` (the tip's: one truncating checkpoint inside each overwriting request),
//! `none` (the checkpoint refused by the test hook, so that the commit alone is timed) and `debt` (the prototype: the
//! request leaves a debt and one checkpoint pays a burst). `H497_N` is the number of keys, 1,000 unless set.

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::SeqCst};
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::read_request;
use host_runtime::RouteHandle;
use kernel::ArtifactStorageStep;
use serde_json::{Value, json};

use super::delete::bind_as;
use super::scene::{KERNEL_LOG, KERNEL_STORE, kernel};
use super::support::kernel_daemon::{
    KernelDaemon, SESSION, commit_request, insert_decision, state_kind,
};

fn refer(key: &str, revision: i64, order: i64, fields: &[String]) -> Value {
    json!({"op": "refer_reference", "key": key, "revision": revision, "order": order, "fields": fields})
}

fn retire(key: &str, revision: i64) -> Value {
    json!({"op": "retire_reference", "key": key, "revision": revision})
}

/// The answer's member `reference` to `operation` under the operation key `sent`, and how long the call took.
async fn timed(
    daemon: &KernelDaemon,
    route: RouteHandle,
    sent: &str,
    operation: Value,
) -> (Value, Duration) {
    let request = commit_request(daemon.project(), sent, sent, vec![operation]);
    let started = Instant::now();
    let mut answer = daemon.call_on(route, request).await;
    let took = started.elapsed();
    assert_eq!(state_kind(&answer), "available", "{sent}: {answer}");
    (answer["reference"].take(), took)
}

async fn alice(daemon: &KernelDaemon) -> RouteHandle {
    bind_as(daemon, 8, daemon.project(), "test", SESSION, Some("alice")).await
}

fn arm() -> String {
    std::env::var("H497_ARM").unwrap_or_else(|_| "landed".to_owned())
}

fn keys() -> usize {
    let set = std::env::var("H497_N").ok().and_then(|n| n.parse().ok());
    set.unwrap_or(1_000)
}

/// What the checkpoints of a run come to: how many began, and the nanoseconds from each one's begin to the end of the
/// request that ran it, which the caller adds.
#[derive(Default)]
struct Checkpoints {
    began: AtomicUsize,
    last_began_ns: AtomicU64,
}

/// Sets the run's rule on `daemon` and counts the truncating checkpoints from here on.
fn set_arm(daemon: &KernelDaemon, origin: Instant) -> Arc<Checkpoints> {
    let checkpoints = Arc::new(Checkpoints::default());
    let counted = Arc::clone(&checkpoints);
    let refused = (arm() == "none").then_some(rustix::io::Errno::IO.raw_os_error());
    let step = ArtifactStorageStep::LogTruncate;
    daemon.store().on_storage_step_for_test(step, move || {
        counted.began.fetch_add(1, SeqCst);
        let at = u64::try_from(origin.elapsed().as_nanos()).unwrap();
        counted.last_began_ns.store(at, SeqCst);
        refused
    });
    if arm() == "debt" {
        prototype(daemon);
    }
    checkpoints
}

/// Turns the prototype's rule on for `daemon`'s store, with a period of `H497_PERIOD_MS`, 20 ms unless set, and a
/// wait for a reader of `H497_READER_WAIT_MS`, 25 ms unless set.
fn prototype(daemon: &KernelDaemon) {
    let set = |name: &str, unset: u64| {
        let set = std::env::var(name).ok().and_then(|n| n.parse().ok());
        Duration::from_millis(set.unwrap_or(unset))
    };
    let (period, reader_wait) = (set("H497_PERIOD_MS", 20), set("H497_READER_WAIT_MS", 25));
    daemon.store().defer_purges(period, reader_wait);
}

/// Waits until the store owes no purge, and answers how long each of `answered`, the calls that owed the debts from
/// `owed_ahead` on, stood unpaid behind its answer, in microseconds and in order of size. Empty under another rule.
async fn unpaid(daemon: &KernelDaemon, owed_ahead: u64, answered: &[Instant]) -> Vec<f64> {
    if arm() != "debt" {
        return Vec::new();
    }
    let store = daemon.store();
    let waited = Instant::now();
    while store.purge_debt().paid < store.purge_debt().owed {
        assert!(
            waited.elapsed() < Duration::from_secs(60),
            "{:?}",
            store.purge_debt()
        );
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
    let passed = store.purge_debt().passed;
    let stood = |(index, at): (usize, &Instant)| {
        let debt = owed_ahead + 1 + index as u64;
        let paid = passed.iter().find(|(up_to, _)| *up_to >= debt).unwrap().1;
        micros(paid.saturating_duration_since(*at))
    };
    let mut stood: Vec<f64> = answered.iter().enumerate().map(stood).collect();
    stood.sort_by(f64::total_cmp);
    stood
}

/// The bytes of the store's file and of its log.
fn sizes(root: &Path) -> (u64, u64) {
    let of = |name: &str| std::fs::metadata(root.join(name)).map_or(0, |file| file.len());
    (of(KERNEL_STORE), of(KERNEL_LOG))
}

fn micros(took: Duration) -> f64 {
    took.as_secs_f64() * 1e6
}

/// One row of a table: the calls of `name`, their median, 95th percentile and largest in microseconds, their sum in
/// seconds, and what the row's own columns add.
fn row(name: &str, took: &mut [Duration], more: &str) {
    took.sort();
    let at = |share: f64| micros(took[((took.len() - 1) as f64 * share).round() as usize]);
    let sum: Duration = took.iter().sum();
    println!(
        "h497\t{}\t{name}\t{}\t{:.0}\t{:.0}\t{:.0}\t{:.3}\t{more}",
        arm(),
        took.len(),
        at(0.5),
        at(0.95),
        at(1.0),
        sum.as_secs_f64(),
    );
}

/// The fields of the record `index` at `revision`: a title and a place, 56 bytes together at a revision of one digit.
fn fields(index: usize, revision: i64) -> Vec<String> {
    vec![
        format!("quarterly ledger {index:06} draft {revision}"),
        format!("finance/ledgers/{index:06}/r{revision}"),
    ]
}

/// Part 1: a first hand-in, a hand-in over an earlier one, a hand-in sent again as it stands, and a retirement, each of
/// `H497_N` keys in turn through one route, as a host that waits for each answer sends them.
#[tokio::test]
#[ignore = "a measurement of outside seat h497"]
async fn h497_the_operations_in_turn() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home().to_owned(), alice(&daemon).await);
    let origin = Instant::now();
    let checkpoints = set_arm(&daemon, origin);
    let count = keys();
    println!(
        "h497\tarm\tphase\tcalls\tmedian_us\tp95_us\tmax_us\tsum_s\tcheckpoints\tin_checkpoint_s\t{}",
        "store_bytes\tlog_bytes\tunpaid_median_us\tunpaid_p95_us\tunpaid_max_us\tpayer_runs\tof_them_in_a_request\theld_back"
    );
    let phases: [(&str, i64, bool); 5] = [
        ("first", 1, false),
        ("over", 2, false),
        ("again", 2, false),
        ("over2", 3, false),
        ("retire", 3, true),
    ];
    for (phase, revision, is_retire) in phases {
        let began = checkpoints.began.load(SeqCst);
        let owed_ahead = daemon.store().purge_debt().owed;
        let payer_ahead = daemon.store().purge_debt();
        let (mut took, mut in_checkpoint) = (Vec::with_capacity(count), 0u64);
        let mut answered = Vec::new();
        for index in 0..count {
            let key = format!("ledger-{index:06}");
            let operation = if is_retire {
                retire(&key, revision)
            } else {
                refer(&key, revision, revision, &fields(index, revision))
            };
            let before = checkpoints.began.load(SeqCst);
            let (answer, call) =
                timed(&daemon, alice, &format!("{phase}-{index}"), operation).await;
            assert_eq!(answer["outcome"], "done", "{phase} {index}: {answer}");
            if checkpoints.began.load(SeqCst) > before && arm() != "debt" {
                let ended = u64::try_from(origin.elapsed().as_nanos()).unwrap();
                in_checkpoint += ended - checkpoints.last_began_ns.load(SeqCst);
            }
            took.push(call);
            if phase != "first" && phase != "again" {
                answered.push(Instant::now());
            }
        }
        let stood = unpaid(&daemon, owed_ahead, &answered).await;
        let at = |share: f64| match stood.len() {
            0 => 0.0,
            calls => stood[((calls - 1) as f64 * share).round() as usize],
        };
        let (store, log) = sizes(&root);
        let payer = daemon.store().purge_debt();
        let more = format!(
            "{}\t{:.3}\t{store}\t{log}\t{:.0}\t{:.0}\t{:.0}\t{}\t{}\t{}",
            checkpoints.began.load(SeqCst) - began,
            in_checkpoint as f64 / 1e9,
            at(0.5),
            at(0.95),
            at(1.0),
            payer.runs - payer_ahead.runs,
            payer.runs_in_a_request - payer_ahead.runs_in_a_request,
            payer.held_back - payer_ahead.held_back,
        );
        row(phase, &mut took, &more);
    }
}

/// A number for each of some tables or indexes of the store, by name.
type Named = Vec<(String, i64)>;

/// The rows of each table of the store, its pages in use (the file's pages less the free ones), and the bytes of the
/// pages of each table and index as `dbstat` gives them, where the engine was built with it.
fn census(root: &Path) -> (Named, i64, Named) {
    let store = kernel(root);
    let names: Vec<String> = {
        let sql = "SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name";
        let mut tables = store.prepare(sql).unwrap();
        let names = tables.query_map([], |row| row.get(0)).unwrap();
        names.map(Result::unwrap).collect()
    };
    let rows = |name: &String| {
        let sql = format!("SELECT COUNT(*) FROM \"{name}\"");
        let count = store.query_row(&sql, [], |row| row.get::<_, i64>(0));
        count.ok().map(|count| (name.clone(), count))
    };
    let number = |pragma: &str| -> i64 {
        let sql = format!("PRAGMA {pragma}");
        store.query_row(&sql, [], |row| row.get(0)).unwrap()
    };
    let used = (number("page_count") - number("freelist_count")) * number("page_size");
    let pages = || -> rusqlite::Result<Named> {
        let mut trees =
            store.prepare("SELECT name, SUM(pgsize) FROM dbstat GROUP BY name ORDER BY name")?;
        let trees = trees.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?;
        trees.collect()
    };
    (
        names.iter().filter_map(rows).collect(),
        used,
        pages().unwrap_or_default(),
    )
}

/// Part 1, what stays: the rows and the bytes in use that each kind of operation adds to the store's file, read behind
/// a checkpoint that this test runs itself between the phases, outside every timed call.
#[tokio::test]
#[ignore = "a measurement of outside seat h497"]
async fn h497_what_an_operation_leaves() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home().to_owned(), alice(&daemon).await);
    let count = keys();
    let settle = || {
        let soon = Instant::now() + Duration::from_secs(20);
        assert_eq!(daemon.store().checkpoint_truncate(soon), Ok(true));
        census(&root)
    };
    let mut before = settle();
    println!(
        "h497\tleaves\tphase\tcalls\tbytes_in_use_per_call\trows_per_call_by_table\t{}",
        "page_bytes_per_call_by_table_and_index"
    );
    let phases: [(&str, i64, bool); 5] = [
        ("first", 1, false),
        ("over", 2, false),
        ("again", 2, false),
        ("over2", 3, false),
        ("retire", 3, true),
    ];
    for (phase, revision, is_retire) in phases {
        for index in 0..count {
            let key = format!("ledger-{index:06}");
            let operation = if is_retire {
                retire(&key, revision)
            } else {
                refer(&key, revision, revision, &fields(index, revision))
            };
            let (answer, _) = timed(&daemon, alice, &format!("{phase}-{index}"), operation).await;
            assert_eq!(answer["outcome"], "done", "{phase} {index}: {answer}");
        }
        let after = settle();
        let tables: Vec<String> = (after.0.iter().zip(&before.0))
            .filter(|(now, then)| now.1 != then.1)
            .map(|(now, then)| format!("{}={:.2}", now.0, (now.1 - then.1) as f64 / count as f64))
            .collect();
        let bytes = (after.1 - before.1) as f64 / count as f64;
        let grown = |now: &(String, i64)| {
            let then = before
                .2
                .iter()
                .find(|then| then.0 == now.0)
                .map_or(0, |then| then.1);
            (now.1 != then)
                .then(|| format!("{}={:.0}", now.0, (now.1 - then) as f64 / count as f64))
        };
        let trees: Vec<String> = after.2.iter().filter_map(grown).collect();
        println!(
            "h497\tleaves\t{phase}\t{count}\t{bytes:.0}\t{}\t{}",
            tables.join(" "),
            trees.join(" ")
        );
        before = after;
    }
}

/// Part 1, a key's history: one key handed in `H497_CHAIN` times, each above the last, with the time of a call at each
/// length of the history. Under `none` the commit alone is timed, so that a growth is the search's and the rows'.
#[tokio::test]
#[ignore = "a measurement of outside seat h497"]
async fn h497_a_keys_history() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let _checkpoints = set_arm(&daemon, Instant::now());
    let set = std::env::var("H497_CHAIN")
        .ok()
        .and_then(|n| n.parse().ok());
    let length: usize = set.unwrap_or(10_000);
    let mut took = Vec::with_capacity(length);
    for revision in 1..=length {
        let number = i64::try_from(revision).unwrap();
        let operation = refer("ledger-one", number, number, &fields(0, number));
        let (answer, call) = timed(&daemon, alice, &format!("chain-{revision}"), operation).await;
        assert_eq!(answer["outcome"], "done", "{revision}: {answer}");
        took.push(call);
    }
    println!("h497\tarm\tstored_revisions\tcalls\tmedian_us\tp95_us\tmax_us\tsum_s");
    let mut from = 0;
    while from < length {
        let to = (from * 10).clamp(10, length);
        let name = format!("history {}..{to}", from + 1);
        row(&name, &mut took[from..to].to_vec(), "");
        from = to;
    }
}

/// Part 1, other writes in the log: a hand-in over an earlier one, behind `ahead` commits of another caller's memories
/// that stand in the log when its checkpoint runs. Thirty calls at each number.
#[tokio::test]
#[ignore = "a measurement of outside seat h497"]
async fn h497_other_writes_ahead_in_the_log() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let _checkpoints = set_arm(&daemon, Instant::now());
    let first = refer("ledger-one", 1, 1, &fields(0, 1));
    timed(&daemon, alice, "first", first).await;
    println!("h497\tarm\tphase\tcalls\tmedian_us\tp95_us\tmax_us\tsum_s\tlog_bytes_ahead");
    let (mut memory, mut revision) = (0i64, 1i64);
    for ahead in [0usize, 8, 64, 512] {
        let (mut took, mut log) = (Vec::new(), 0);
        for _ in 0..30 {
            for _ in 0..ahead {
                memory += 1;
                let written = daemon
                    .commit(&format!("memory-{memory}"), vec![insert_decision(memory)])
                    .await;
                assert_eq!(state_kind(&written), "available", "{written}");
            }
            log = sizes(daemon.data_home()).1;
            revision += 1;
            let operation = refer("ledger-one", revision, revision, &fields(0, revision));
            let (answer, call) =
                timed(&daemon, alice, &format!("over-{revision}"), operation).await;
            assert_eq!(answer["outcome"], "done", "{answer}");
            took.push(call);
        }
        row(
            &format!("over behind {ahead} commits"),
            &mut took,
            &log.to_string(),
        );
    }
}

/// Part 1, the store's other writer: a second caller writes memories of its own, one behind the other, while the
/// host's route hands in over `H497_N` earlier references. The table holds the second caller's calls.
#[tokio::test]
#[ignore = "a measurement of outside seat h497"]
async fn h497_a_second_writer_meanwhile() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let _checkpoints = set_arm(&daemon, Instant::now());
    let count = keys();
    for index in 0..count {
        let operation = refer(&format!("ledger-{index:06}"), 1, 1, &fields(index, 1));
        timed(&daemon, alice, &format!("first-{index}"), operation).await;
    }
    println!("h497\tarm\tphase\tcalls\tmedian_us\tp95_us\tmax_us\tsum_s");
    for (phase, with_host) in [
        ("memories alone", false),
        ("memories beside hand-ins over", true),
    ] {
        let ended = std::sync::atomic::AtomicBool::new(false);
        let host = async {
            let mut took = Vec::new();
            for index in 0..count {
                if with_host {
                    let operation = refer(&format!("ledger-{index:06}"), 2, 2, &fields(index, 2));
                    let (_, call) =
                        timed(&daemon, alice, &format!("over-{index}"), operation).await;
                    took.push(call);
                } else {
                    tokio::time::sleep(Duration::from_millis(4)).await;
                }
            }
            ended.store(true, SeqCst);
            took
        };
        let other = async {
            let (mut took, mut memory) = (Vec::new(), 0i64);
            while !ended.load(SeqCst) {
                memory += 1;
                let key = format!("{phase}-{memory}");
                let index = memory + if with_host { 1_000_000 } else { 0 };
                let started = Instant::now();
                let written = daemon.commit(&key, vec![insert_decision(index)]).await;
                took.push(started.elapsed());
                assert_eq!(state_kind(&written), "available", "{written}");
            }
            took
        };
        let (mut host, mut other) = tokio::join!(host, other);
        row(phase, &mut other, "");
        if with_host {
            row("the hand-ins over, beside them", &mut host, "");
        }
    }
}

/// The files under `root` that hold each of `words`, as the suite's own scan finds a value.
fn places(root: &Path, words: &[&str]) -> String {
    let found = super::support::data_files::holding(root, words);
    let of = |(word, files): (&&str, &Vec<String>)| {
        let files: Vec<&str> = (files.iter())
            .map(|file| file.rsplit('/').next().unwrap())
            .collect();
        format!("{word}:[{}]", files.join(","))
    };
    words
        .iter()
        .zip(&found)
        .map(of)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Part 2: a reader that stands on an earlier snapshot while the host hands in over one reference and retires another,
/// and a second caller writes a memory. Then the reader goes, and for `H497_WAIT_S` seconds nothing is written.
#[tokio::test]
#[ignore = "a measurement of outside seat h497"]
async fn h497_a_reader_holds_the_log() {
    let daemon = KernelDaemon::start().await;
    let (root, store) = (daemon.data_home().to_owned(), daemon.store());
    let alice = alice(&daemon).await;
    let _checkpoints = set_arm(&daemon, Instant::now());
    let words = ["lanternquay", "cobaltmooring", "ambertiller"];
    for (index, word) in words.iter().enumerate() {
        let operation = refer(
            &format!("ledger-{index}"),
            1,
            1,
            &[format!("the {word} chart")],
        );
        timed(&daemon, alice, &format!("first-{index}"), operation).await;
    }
    // An earlier checkpoint moves the hand-ins into the store's file, as one behind any other overwrite would have.
    let soon = Instant::now() + Duration::from_secs(20);
    assert_eq!(store.checkpoint_truncate(soon), Ok(true));
    println!("h497\tarm\tevent\tcall_us\tanswer\twhere_the_earlier_words_stand");
    let said = |event: &str, call: Duration, answer: &Value| {
        println!(
            "h497\t{}\t{event}\t{:.0}\t{answer}\t{}",
            arm(),
            micros(call),
            places(&root, &words)
        );
    };
    said("ahead of the reader", Duration::ZERO, &json!(null));
    let reader = kernel(&root);
    reader.execute_batch("BEGIN").unwrap();
    let held = reader.query_row("SELECT COUNT(*) FROM decisions", [], |row| {
        row.get::<_, i64>(0)
    });
    assert_eq!(held, Ok(3));
    let held_since = Instant::now();
    let over = refer("ledger-0", 2, 2, &["the russethalyard chart".to_owned()]);
    let memory = async {
        tokio::time::sleep(Duration::from_millis(100)).await;
        let started = Instant::now();
        let written = daemon
            .commit("memory-beside", vec![insert_decision(1)])
            .await;
        (written["state"]["kind"].clone(), started.elapsed())
    };
    let ((answer, call), (state, waited)) =
        tokio::join!(timed(&daemon, alice, "over", over), memory);
    said("hand-in over ledger-0, reader held", call, &answer);
    said("a memory sent 100 ms behind it", waited, &state);
    let (answer, call) = timed(&daemon, alice, "retire", retire("ledger-1", 1)).await;
    said("retirement of ledger-1, reader held", call, &answer);
    // With `H497_HOLD_S` set the reader stands that long in all, and the payer's runs meanwhile are told.
    if let Some(hold) = std::env::var("H497_HOLD_S")
        .ok()
        .and_then(|n| n.parse().ok())
    {
        let until = held_since + Duration::from_secs(hold);
        tokio::time::sleep(until.saturating_duration_since(Instant::now())).await;
        let debt = store.purge_debt();
        let told = json!({"runs": debt.runs, "held_back": debt.held_back, "owed": debt.owed, "paid": debt.paid});
        said(
            &format!("the reader has stood {hold} s"),
            Duration::ZERO,
            &told,
        );
    }
    drop(reader);
    let gone = Instant::now();
    let wait = std::env::var("H497_WAIT_S")
        .ok()
        .and_then(|n| n.parse().ok());
    let wait: u64 = wait.unwrap_or(30);
    for at in [0, 1, 2, 5, wait] {
        let until = gone + Duration::from_secs(at);
        tokio::time::sleep(until.saturating_duration_since(Instant::now())).await;
        said(
            &format!("{at} s behind the reader's end, nothing written"),
            Duration::ZERO,
            &json!(null),
        );
    }
    let (answer, call) = timed(&daemon, alice, "memory-later", insert_decision(2)).await;
    said("a memory written then", call, &answer);
    // With `H497_MEMORIES` set, other callers' memories follow until no file holds the two earlier words of the
    // overwritten and the retired reference, or until that many are written: what other writing does to them.
    let further = std::env::var("H497_MEMORIES")
        .ok()
        .and_then(|n| n.parse().ok());
    let (mut written, mut stood) = (0usize, places(&root, &words[..2]));
    while written < further.unwrap_or(0) && stood.contains("kernel") {
        for _ in 0..10 {
            written += 1;
            let memory = insert_decision(10 + i64::try_from(written).unwrap());
            let sent = format!("memory-further-{written}");
            assert_eq!(
                state_kind(&daemon.commit(&sent, vec![memory]).await),
                "available"
            );
        }
        let stands = places(&root, &words[..2]);
        if stands != stood {
            println!(
                "h497\t{}\t{written} further memories written\t0\tnull\t{stands}",
                arm()
            );
            stood = stands;
        }
    }
    if further.is_some() {
        said(
            &format!("{written} further memories written in all"),
            Duration::ZERO,
            &json!(null),
        );
    }
    let over = refer("ledger-2", 2, 2, &["the mapleoar chart".to_owned()]);
    let (answer, call) = timed(&daemon, alice, "over-later", over).await;
    said("hand-in over ledger-2, no reader", call, &answer);
    if arm() == "debt" {
        let waited = Instant::now();
        while store.purge_debt().paid < store.purge_debt().owed {
            assert!(
                waited.elapsed() < Duration::from_secs(60),
                "{:?}",
                store.purge_debt()
            );
            tokio::time::sleep(Duration::from_millis(1)).await;
        }
        said(
            "once the payer has paid, behind that answer",
            waited.elapsed(),
            &json!(null),
        );
    }
    let debt = store.purge_debt();
    println!(
        "h497\t{}\tthe payer's checkpoints\t{}\theld back {}\towed {} paid {}",
        arm(),
        debt.runs,
        debt.held_back,
        debt.owed,
        debt.paid
    );
}

/// Waits until the store owes no purge, ten seconds at most.
async fn paid(daemon: &KernelDaemon) {
    let (store, waited) = (daemon.store(), Instant::now());
    while store.purge_debt().paid < store.purge_debt().owed {
        assert!(
            waited.elapsed() < Duration::from_secs(10),
            "{:?}",
            store.purge_debt()
        );
        tokio::time::sleep(Duration::from_millis(1)).await;
    }
}

/// Whether a file under `root` holds `word`.
fn stands(root: &Path, word: &str) -> bool {
    !super::support::data_files::holding(root, &[word])[0].is_empty()
}

/// The prototype's rule: a hand-in over an earlier one answers with no checkpoint of its own, and the earlier field is
/// in no file once the debt is paid, with nothing further written. Rejects a debt that nobody pays, and a payer that
/// takes the standing field too.
#[tokio::test]
async fn a_deferred_purge_takes_the_earlier_field_with_no_further_write() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home().to_owned(), alice(&daemon).await);
    daemon
        .store()
        .defer_purges(Duration::from_millis(20), Duration::from_millis(25));
    let first = refer("ledger-0", 1, 1, &["the lanternquay chart".to_owned()]);
    assert_eq!(
        timed(&daemon, alice, "first", first).await.0["outcome"],
        "done"
    );
    assert!(stands(&root, "lanternquay"));
    let over = refer("ledger-0", 2, 2, &["the russethalyard chart".to_owned()]);
    assert_eq!(
        timed(&daemon, alice, "over", over).await.0["outcome"],
        "done"
    );
    paid(&daemon).await;
    assert!(!stands(&root, "lanternquay"));
    assert!(stands(&root, "russethalyard"));
    let debt = daemon.store().purge_debt();
    // One debt of the rule's start and one of the hand-in over the first.
    assert_eq!((debt.owed, debt.paid), (2, 2), "{debt:?}");
}

/// The prototype's rule behind a reader that stands on an earlier snapshot: the retirement answers without the reader's
/// leave, the field stands while the reader does, and it is in no file once the reader has gone, with nothing written.
/// Rejects a request that waits for the reader as the landed one does, and a payer that gives up behind a held-back
/// run.
#[tokio::test]
async fn a_deferred_purge_is_run_again_behind_a_reader() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home().to_owned(), alice(&daemon).await);
    daemon
        .store()
        .defer_purges(Duration::from_millis(20), Duration::from_millis(25));
    let first = refer("ledger-0", 1, 1, &["the cobaltmooring chart".to_owned()]);
    assert_eq!(
        timed(&daemon, alice, "first", first).await.0["outcome"],
        "done"
    );
    // The debt of the rule's start moves the hand-in into the store's file.
    paid(&daemon).await;
    let reader = kernel(&root);
    reader.execute_batch("BEGIN").unwrap();
    let held = reader.query_row("SELECT COUNT(*) FROM decisions", [], |row| {
        row.get::<_, i64>(0)
    });
    assert_eq!(held, Ok(1));
    let (answer, call) = timed(&daemon, alice, "retire", retire("ledger-0", 1)).await;
    assert_eq!(answer["outcome"], "done");
    assert!(
        call < Duration::from_secs(2),
        "the retirement waited {call:?}"
    );
    tokio::time::sleep(Duration::from_millis(300)).await;
    assert!(daemon.store().purge_debt().held_back >= 1);
    assert!(stands(&root, "cobaltmooring"));
    drop(reader);
    paid(&daemon).await;
    assert!(!stands(&root, "cobaltmooring"));
}

/// Part 3, single changes: hand-ins over earlier ones, each `H497_GAP_MS` (60 ms unless set) behind the answer to the
/// last, so that none is part of a burst. At most 200 keys.
#[tokio::test]
#[ignore = "a measurement of outside seat h497"]
async fn h497_changes_far_apart() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let checkpoints = set_arm(&daemon, Instant::now());
    let count = keys().min(200);
    let gap = std::env::var("H497_GAP_MS")
        .ok()
        .and_then(|n| n.parse().ok());
    let gap = Duration::from_millis(gap.unwrap_or(60));
    for index in 0..count {
        let operation = refer(&format!("ledger-{index:06}"), 1, 1, &fields(index, 1));
        timed(&daemon, alice, &format!("first-{index}"), operation).await;
    }
    if arm() == "debt" {
        paid(&daemon).await;
    }
    let (began, payer_ahead) = (checkpoints.began.load(SeqCst), daemon.store().purge_debt());
    let (mut took, mut answered) = (Vec::new(), Vec::new());
    for index in 0..count {
        tokio::time::sleep(gap).await;
        let operation = refer(&format!("ledger-{index:06}"), 2, 2, &fields(index, 2));
        let (answer, call) = timed(&daemon, alice, &format!("over-{index}"), operation).await;
        assert_eq!(answer["outcome"], "done", "{answer}");
        took.push(call);
        answered.push(Instant::now());
    }
    let stood = unpaid(&daemon, payer_ahead.owed, &answered).await;
    let at = |share: f64| match stood.len() {
        0 => 0.0,
        calls => stood[((calls - 1) as f64 * share).round() as usize],
    };
    let payer = daemon.store().purge_debt();
    println!(
        "h497\tarm\tphase\tcalls\tmedian_us\tp95_us\tmax_us\tsum_s\tcheckpoints\t{}",
        "unpaid_median_us\tunpaid_max_us\tpayer_runs\tof_them_in_a_request"
    );
    let more = format!(
        "{}\t{:.0}\t{:.0}\t{}\t{}",
        checkpoints.began.load(SeqCst) - began,
        at(0.5),
        at(1.0),
        payer.runs - payer_ahead.runs,
        payer.runs_in_a_request - payer_ahead.runs_in_a_request,
    );
    row(
        &format!("over, {} ms apart", gap.as_millis()),
        &mut took,
        &more,
    );
}

/// Beside the bet, what a reader of the store's file finds of a key behind its retirement: one key handed in at the
/// revisions 41, 42 and 43 and retired, and then every receipt of those four commits with the time of its commit,
/// and the rows of the domain, as a read-only connection reads them.
#[tokio::test]
#[ignore = "a measurement of outside seat h497"]
async fn h497_what_a_retired_key_leaves_to_read() {
    let daemon = KernelDaemon::start().await;
    let (root, alice) = (daemon.data_home().to_owned(), alice(&daemon).await);
    for (order, revision) in [(1, 41), (2, 42), (3, 43)] {
        let fields = [format!("the lanternquay chart, draft {order}")];
        let operation = refer("ledger-0", revision, order, &fields);
        timed(&daemon, alice, &format!("hand-in-{order}"), operation).await;
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    let (answer, _) = timed(&daemon, alice, "retirement", retire("ledger-0", 43)).await;
    assert_eq!(answer["outcome"], "done");
    let store = kernel(&root);
    let sql = "SELECT c.operation_key, c.recorded_at, CAST(r.result_payload AS TEXT)
               FROM commit_log c LEFT JOIN operation_receipts r ON r.commit_seq=c.commit_seq
               ORDER BY c.commit_seq DESC LIMIT 4";
    let mut receipts = store.prepare(sql).unwrap();
    let receipts = receipts.query_map([], |row| {
        Ok((
            row.get::<_, String>(0)?,
            row.get::<_, i64>(1)?,
            row.get::<_, Option<String>>(2)?.unwrap_or_default(),
        ))
    });
    println!("h497\tleft\toperation_key\trecorded_at_ms\treceipt");
    for receipt in receipts.unwrap() {
        let (key, at, payload) = receipt.unwrap();
        println!("h497\tleft\t{key}\t{at}\t{payload}");
    }
    let sql = "SELECT o.object_id, o.source_revision, d.invalidated_commit_seq IS NULL, CAST(d.decision_payload AS TEXT)
               FROM decisions d JOIN object_registry o ON o.object_id=d.object_id
               WHERE o.domain_id='host-references' ORDER BY o.source_revision";
    let mut rows = store.prepare(sql).unwrap();
    let rows = rows.query_map([], |row| {
        let id: String = row.get(0)?;
        Ok((
            id,
            row.get::<_, i64>(1)?,
            row.get::<_, bool>(2)?,
            row.get::<_, String>(3)?,
        ))
    });
    println!("h497\tleft\tobject_id\torder\tlive\tpayload");
    for row in rows.unwrap() {
        let (id, order, live, payload) = row.unwrap();
        println!("h497\tleft\t{id}\t{order}\t{live}\t{payload}");
    }
    println!(
        "h497\tleft\twhere the word stands\t{}",
        places(&root, &["lanternquay"])
    );
}

/// Part 2 with a reader of the product's own: matching pages of `kernel.read` over the domain, one behind the other
/// on a second route of the principal, while the host hands in over `H497_OVER` (500 unless set) of its `H497_N`
/// references. The pages ask for `H497_QUERY`, `000123` unless set, which one reference holds.
#[tokio::test]
#[ignore = "a measurement of outside seat h497"]
async fn h497_pages_meanwhile() {
    let daemon = KernelDaemon::start().await;
    let alice = alice(&daemon).await;
    let reader = bind_as(&daemon, 9, daemon.project(), "test", SESSION, Some("alice")).await;
    let _checkpoints = set_arm(&daemon, Instant::now());
    let count = keys();
    let over = std::env::var("H497_OVER").ok().and_then(|n| n.parse().ok());
    let over: usize = over.unwrap_or(500).min(count);
    let query = std::env::var("H497_QUERY").unwrap_or_else(|_| "000123".to_owned());
    for index in 0..count {
        let operation = refer(&format!("ledger-{index:06}"), 1, 1, &fields(index, 1));
        timed(&daemon, alice, &format!("first-{index}"), operation).await;
    }
    if arm() == "debt" {
        paid(&daemon).await;
    }
    println!(
        "h497\tarm\tphase\tcalls\tmedian_us\tp95_us\tmax_us\tsum_s\tthe_payer_or_the_last_pages_rows"
    );
    for (phase, revision, with_pages) in [("alone", 2, false), ("beside pages", 3, true)] {
        let ended = std::sync::atomic::AtomicBool::new(false);
        let owed_ahead = daemon.store().purge_debt().owed;
        let host = async {
            let (mut took, mut answered) = (Vec::new(), Vec::new());
            for index in 0..over {
                let operation = refer(
                    &format!("ledger-{index:06}"),
                    revision,
                    revision,
                    &fields(index, revision),
                );
                let (answer, call) =
                    timed(&daemon, alice, &format!("{phase}-{index}"), operation).await;
                assert_eq!(answer["outcome"], "done", "{answer}");
                took.push(call);
                answered.push(Instant::now());
            }
            ended.store(true, SeqCst);
            (took, answered)
        };
        let pages = async {
            let (mut took, mut rows) = (Vec::new(), 0);
            while with_pages && !ended.load(SeqCst) {
                let mut request = read_request(daemon.project(), SESSION, "explicit_search", None);
                request["matching"] = json!(query);
                request["decisions_of"] = json!("host-references");
                let started = Instant::now();
                let answer = daemon.call_on(reader, request).await;
                took.push(started.elapsed());
                assert_eq!(state_kind(&answer), "available", "{answer}");
                rows = answer["rows"].as_array().map_or(0, Vec::len);
            }
            (took, rows)
        };
        let ((mut host, answered), (mut pages, rows)) = tokio::join!(host, pages);
        // What the payer had come to when the host's last call was answered, ahead of any wait for it.
        let debt = daemon.store().purge_debt();
        let payer = format!(
            "owed {} paid {} runs {} in a request {} held back {}",
            debt.owed, debt.paid, debt.runs, debt.runs_in_a_request, debt.held_back
        );
        row(&format!("hand-ins over, {phase}"), &mut host, &payer);
        if with_pages {
            row("the pages beside them", &mut pages, &rows.to_string());
        }
        // Under the debt: how long each change stood unpaid behind its answer, once every debt is paid.
        let stood = unpaid(&daemon, owed_ahead, &answered).await;
        if let (Some(largest), Some(median)) = (stood.last(), stood.get(stood.len() / 2)) {
            let at_95 = stood[(stood.len() - 1) * 95 / 100];
            println!(
                "h497\t{}\tunpaid behind the answers, {phase}\t{}\t{median:.0}\t{at_95:.0}\t{largest:.0}",
                arm(),
                stood.len()
            );
        }
    }
}
