//! Find through `eidnara-host gateway`, and commits through the test seeder, behind one moment of wrong bytes from the
//! store's device under the fixture daemon.
//!
//! The contract answers `unavailable` for a source that could not be searched and tells the caller to send the
//! request again. That holds while the store is at fault. Here the fault ends: the kernel's log holds zeros in
//! place of its pages for the length of one Find, as a device that answers wrong bytes once would give them, and
//! is then whole again, byte for byte. The Find inside that moment answers `unavailable`, which is right, with no
//! cause. A pooled connection keeps a page of wrong bytes it read until the store changes or the page leaves its
//! cache, so on a kernel that kept the connection every Find after it answers `unavailable` as well, on every gateway and for every workspace of
//! the daemon, while each Read answers `content`, until a commit changes the store or the daemon starts anew. The
//! kernel replaces a connection that met an error of the corrupt class before its next use, so the next Find is
//! `complete`.
//!
//! The writer keeps what it read as the readers do. A commit that meets the zeros is refused with an unknown
//! outcome; on a kernel that kept the writer every commit after it over the whole log is refused as well, while Find
//! and Read serve, and no commit succeeds to change the store. Behind the replacement later commits are written,
//! and the statement refused inside the fault, sent again byte for byte, is written once and then replays, as the
//! test seeder says of an unknown outcome.
//!
//! The first test fails on a kernel that keeps its readers, on the Finds that answer `unavailable` over a whole
//! log; the second on one that keeps its writer, on the commits that are refused over one. A use of the daemon's
//! own between the use inside the fault and the log's repair, on the connection that met the zeros, would replace
//! it inside the fault and hold its next replacement for the kernel's interval of a second; the tests make one use
//! there. Found by the outside seat `outside-attack-faults` (h21) of the portable memory interface campaign; its
//! probes and figures stand in its finding.

#![cfg(unix)]
#![forbid(unsafe_code)]

mod support;

use std::io::{BufRead as _, BufReader, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use daemon::kernel_route_fixtures::{commit_request, route_request};
use host_runtime::TargetKind;
use serde_json::{Value, json};
use support::direct_host::{FixtureProcess, Launch, request_json, wait_for_store};
use support::gateway_process::{put, seeding_command, test_seeder};
use support::kernel_daemon::insert_decision;

const BIN: &str = env!("CARGO_BIN_EXE_eidnara-host");

/// The longest the test waits for one answer, for the store to open and for the log to rest.
const WAIT: Duration = Duration::from_secs(60);

/// The records of the workspace, each with a text of 3,000 bytes, so that their pages pass what one Read by key
/// brings into the daemon's memory. They are few enough that the log stays under 1,000 pages: the commit that passes
/// them has SQLite write the log's pages into the store's file, and the daemon then reads no byte of the log.
const RECORDS: usize = 20;

const WORKSPACE: &str = "ws-wrong-bytes";

/// The bytes at the head of a SQLite log that hold no page: its header.
const LOG_HEADER_BYTES: usize = 32;

/// How long the test asks once the log is whole again.
const WATCH: Duration = Duration::from_secs(3);

/// One `eidnara-host gateway` process under the fixture daemon's data root, killed and reaped when the test ends.
struct Gateway {
    child: Child,
    input: ChildStdin,
    answers: mpsc::Receiver<String>,
}

impl Gateway {
    fn start(data_root: &Path) -> Self {
        let mut child = Command::new(BIN)
            .arg("gateway")
            .env_clear()
            .env("XDG_DATA_HOME", data_root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("eidnara-host gateway starts");
        let input = child.stdin.take().expect("standard input");
        let output = child.stdout.take().expect("standard output");
        let (sender, answers) = mpsc::channel();
        std::thread::spawn(move || {
            for line in BufReader::new(output).lines() {
                let Ok(line) = line else { break };
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        Self {
            child,
            input,
            answers,
        }
    }

    fn exchange(&mut self, request: &Value) -> Value {
        writeln!(self.input, "{request}").expect("a request line is written");
        self.input.flush().expect("the input is flushed");
        let line = self
            .answers
            .recv_timeout(WAIT)
            .expect("an answer line arrives");
        serde_json::from_str(&line).expect("an answer line is JSON")
    }

    /// The memory source's outcome word of a Find of every record, and how many results it names.
    fn find(&mut self, handle: &str) -> (String, usize) {
        let answer = self.find_answer(handle);
        let outcome = answer["sources"][0]["outcome"]
            .as_str()
            .unwrap_or_else(|| panic!("a Find's answer holds a report: {answer}"));
        let results = answer["results"].as_array().map_or(0, Vec::len);
        (outcome.to_owned(), results)
    }

    /// The answer of a Find of every record.
    fn find_answer(&mut self, handle: &str) -> Value {
        self.exchange(
            &json!({"find": {"request_id": "f", "handle": handle, "query": "tigers",
            "sources": ["memory"], "limit": 32, "deadline_ms": 5000}}),
        )
    }

    /// The outcome word of a Read of `key` at `revision`.
    fn read(&mut self, handle: &str, key: &str, revision: u64) -> String {
        let answer = self.exchange(
            &json!({"read": {"request_id": "r", "handle": handle, "source": "memory",
            "key": key, "revision": revision, "deadline_ms": 5000}}),
        );
        answer["outcome"]
            .as_str()
            .unwrap_or_else(|| panic!("a Read's answer holds an outcome: {answer}"))
            .to_owned()
    }
}

impl Drop for Gateway {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Sends one statement that puts `summary` under `name` through the test seeder: the memory's object id and
/// revision, or `None` where the seeder failed.
fn written_once(data_root: &Path, name: &str, summary: &str) -> Option<(String, u64)> {
    sent(data_root, name, summary).ok()
}

/// Sends one statement that puts `summary` under `name` through the test seeder: the memory's object id and
/// revision, or the seeder's words where it failed, which tell a refusal from an unknown outcome.
fn sent(data_root: &Path, name: &str, summary: &str) -> Result<(String, u64), String> {
    let output = seeding_command(data_root, &put(WORKSPACE, name, summary))
        .output()
        .expect("the test seeder runs");
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    let written: Value =
        serde_json::from_slice(&output.stdout).expect("the test seeder prints JSON");
    let id = written["object_id"].as_str().expect("an object id");
    let revision = written["revision"].as_u64().expect("a revision");
    Ok((id.to_owned(), revision))
}

/// Writes one memory through the test seeder and returns its object id and revision. A statement that the seeder does not
/// acknowledge, as while the daemon's store still opens, is sent again. The seeder is built ahead of the clock.
fn seeded(data_root: &Path, name: &str, summary: &str) -> (String, u64) {
    test_seeder();
    let deadline = Instant::now() + WAIT;
    loop {
        if let Some(written) = written_once(data_root, name, summary) {
            return written;
        }
        assert!(
            Instant::now() < deadline,
            "no send of a memory was acknowledged"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The log's bytes once two reads 200 ms apart are equal, so that the daemon is not writing to it.
fn resting(log: &Path) -> Vec<u8> {
    let deadline = Instant::now() + WAIT;
    let mut before = std::fs::read(log).expect("the kernel's log");
    loop {
        std::thread::sleep(Duration::from_millis(200));
        let now = std::fs::read(log).expect("the kernel's log");
        if now == before {
            return now;
        }
        assert!(Instant::now() < deadline, "the kernel's log never rested");
        before = now;
    }
}

/// Writes `bytes` over the log from `offset` on, in place: the file keeps its length and its identity.
fn overwrite(log: &Path, offset: usize, bytes: &[u8]) {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .open(log)
        .expect("the kernel's log opens for writing");
    let offset = u64::try_from(offset).expect("an offset");
    file.seek(SeekFrom::Start(offset)).expect("a seek");
    file.write_all(bytes).expect("the log's bytes are written");
    file.sync_all().expect("the log's bytes are synced");
}

/// A daemon that was killed and started again over [`RECORDS`] records, so that none of its log's pages stand in
/// its memory, with a bound gateway whose one Read by key has seen the store open.
struct Cold {
    gateway: Gateway,
    handle: String,
    /// The first record's key and revision.
    first: (String, u64),
    /// The kernel's log.
    log: PathBuf,
    _fixture: FixtureProcess,
    state: tempfile::TempDir,
    _config: tempfile::TempDir,
}

impl Cold {
    fn start() -> Self {
        let state = tempfile::tempdir().expect("state root");
        let config = tempfile::tempdir().expect("user configuration tier");
        let launch = || {
            Launch::at(state.path().to_path_buf())
                .config_home(config.path())
                .start()
        };
        let mut fixture = launch();
        let managed = state.path().join("eidnara");
        std::fs::write(managed.join("portable-seeding.marker"), b"")
            .expect("the marker is written");
        let filler = "z".repeat(3_000);
        let written: Vec<(String, u64)> = (0..RECORDS)
            .map(|number| {
                let summary = format!("tigers record {number} {filler}");
                seeded(state.path(), &format!("n{number}"), &summary)
            })
            .collect();
        let first = written[0].clone();

        // A killed daemon leaves its log as it is, and the next one starts with none of the log's pages in memory.
        fixture.kill();
        let fixture = launch();
        let mut gateway = Gateway::start(state.path());
        let bound = gateway.exchange(&json!({"bind": {"request_id": "b", "versions": [1],
            "workspace": WORKSPACE, "principal": "p-1", "host_session": "s-1", "sources": ["memory"],
            "operations": ["find", "read"]}}));
        let handle = bound["handle"]
            .as_str()
            .unwrap_or_else(|| panic!("Bind was refused: {bound}"))
            .to_owned();
        let deadline = Instant::now() + WAIT;
        while gateway.read(&handle, &first.0, first.1) != "content" {
            assert!(Instant::now() < deadline, "the store never opened");
            std::thread::sleep(Duration::from_millis(20));
        }
        Self {
            gateway,
            handle,
            first,
            log: managed.join("context/kernel/kernel.sqlite-wal"),
            _fixture: fixture,
            state,
            _config: config,
        }
    }

    /// Writes zeros over the log's pages and returns the log as it was.
    fn zeros(&self) -> Vec<u8> {
        zeros(&self.log)
    }

    /// Writes `whole` back over the log, which must have kept its length, and reads it back.
    fn whole_again(&self, whole: &[u8]) {
        whole_again(&self.log, whole);
    }
}

/// Writes zeros over the pages of the resting `log` and returns the log as it was.
fn zeros(log: &Path) -> Vec<u8> {
    let whole = resting(log);
    assert!(
        whole.len() > LOG_HEADER_BYTES,
        "the log holds the records' pages"
    );
    overwrite(
        log,
        LOG_HEADER_BYTES,
        &vec![0; whole.len() - LOG_HEADER_BYTES],
    );
    whole
}

/// Writes `whole` back over `log`, which must have kept its length, and reads it back.
fn whole_again(log: &Path, whole: &[u8]) {
    assert_eq!(
        std::fs::read(log).expect("the kernel's log").len(),
        whole.len(),
        "the daemon wrote to its log during the fault, so the test shows nothing"
    );
    overwrite(log, 0, whole);
    assert!(
        std::fs::read(log).expect("the kernel's log") == whole,
        "the log is whole again"
    );
}

/// The Find while the log holds zeros answers `unavailable`, with no cause. Once the log is whole again, each Find
/// answers `complete` with every record, as each Read answers `content`. A daemon whose scan keeps the zeros it read
/// answers every later Find `unavailable`.
#[test]
fn find_serves_again_once_the_log_is_whole_behind_one_moment_of_wrong_bytes() {
    let mut cold = Cold::start();
    let whole = cold.zeros();
    let inside = cold.gateway.find_answer(&cold.handle);
    assert_eq!(
        inside["sources"],
        json!([{"outcome": "unavailable", "source": "memory"}]),
        "the Find over a log of zeros read none of them, so the test shows nothing, or it answered more than \
         the unavailable word: {inside}"
    );
    cold.whole_again(&whole);

    let mut finds = Vec::new();
    let mut reads = Vec::new();
    let until = Instant::now() + WATCH;
    while Instant::now() < until {
        finds.push(cold.gateway.find(&cold.handle));
        reads.push(cold.gateway.read(&cold.handle, &cold.first.0, cold.first.1));
        std::thread::sleep(Duration::from_millis(250));
    }
    let served = ("complete".to_owned(), RECORDS);
    let unserved = finds.iter().filter(|find| **find != served).count();
    assert!(
        unserved == 0,
        "{unserved} of {} Finds over the whole log did not answer complete with {RECORDS} results, \
         the first {:?} and the last {:?}, while the Reads beside them answered {:?}",
        finds.len(),
        finds.first(),
        finds.last(),
        reads.last(),
    );
    assert!(
        reads.iter().all(|read| read == "content"),
        "a Read over the whole log answered other than its content: {reads:?}"
    );
}

/// The commit while the log holds zeros is refused with an unknown outcome, as an unavailable store refuses it. Once
/// the log is whole again, each commit is written, and the refused statement, sent again byte for byte, is written
/// once and then replays. A daemon whose writer keeps the zeros it read refuses every later commit, while Find and
/// Read serve.
#[test]
fn a_commit_is_written_again_once_the_log_is_whole_behind_one_moment_of_wrong_bytes() {
    const INSIDE: (&str, &str) = ("inside", "tigers written inside the fault");
    let mut cold = Cold::start();
    let whole = cold.zeros();
    let inside = sent(cold.state.path(), INSIDE.0, INSIDE.1);
    let refusal = inside
        .as_ref()
        .expect_err("the commit over a log of zeros read none of them, so the test shows nothing");
    assert!(
        refusal.contains("seeding outcome unknown (unavailable: store_unavailable)"),
        "the commit over a log of zeros was refused with other words: {refusal}"
    );
    cold.whole_again(&whole);

    let mut commits = 0;
    let mut refused = 0;
    let until = Instant::now() + WATCH;
    while Instant::now() < until {
        commits += 1;
        let name = format!("behind-{commits}");
        if written_once(cold.state.path(), &name, "tigers written behind the fault").is_none() {
            refused += 1;
        }
        std::thread::sleep(Duration::from_millis(250));
    }
    let find = cold.gateway.find(&cold.handle);
    let read = cold.gateway.read(&cold.handle, &cold.first.0, cold.first.1);
    assert!(
        refused == 0,
        "{refused} of {commits} commits over the whole log were refused, while Find answered {find:?} \
         and Read {read:?}"
    );

    let before = seed_commits(&cold.log);
    let again = sent(cold.state.path(), INSIDE.0, INSIDE.1).unwrap_or_else(|words| {
        panic!("the statement refused inside the fault was refused again: {words}")
    });
    let written = seed_commits(&cold.log);
    assert_eq!(
        written.len(),
        before.len() + 1,
        "the statement sent again behind the fault was not written as one commit"
    );
    let replayed = sent(cold.state.path(), INSIDE.0, INSIDE.1).unwrap_or_else(|words| {
        panic!("the statement written behind the fault did not replay: {words}")
    });
    assert_eq!(
        replayed, again,
        "the third send of the statement wrote another memory in place of replaying the second"
    );
    assert_eq!(
        seed_commits(&cold.log),
        written,
        "the third send of the statement wrote a commit in place of replaying the second"
    );
}

/// The sequences of the commits the test seeder caused, read from the kernel's store beside `log` on a read-only
/// connection of the test's own.
fn seed_commits(log: &Path) -> Vec<i64> {
    let store = rusqlite::Connection::open_with_flags(
        log.with_file_name("kernel.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .expect("the kernel's store opens");
    let mut commits = store
        .prepare(
            "SELECT commit_seq FROM commit_log WHERE cause = 'portable_seed' ORDER BY commit_seq",
        )
        .expect("the commit log is read");
    let sequences = commits.query_map([], |row| row.get(0));
    sequences
        .and_then(Iterator::collect)
        .expect("the commit log's rows")
}

/// The decisions the chain route's test commits before the cold start, and the two whose chains it asks.
const DECISIONS: i64 = 64;
const CHAIN_IDS: [&str; 2] = ["decision-object-3", "decision-object-7"];
const CHAIN_SESSION: &str = "s-chain";

/// The kernel's pooled readers (`READ_POOL_SIZE` in `crates/kernel/src/open.rs`): as many lookups behind the fault
/// reach the reader the lookup inside it marked.
const POOLED_READERS: usize = 2;

/// Behind a cold start and a log of zeros, `kernel.chain` answers `unavailable`. With the log whole again, the next
/// lookups, with no `kernel.read` and no commit before them, answer their chains on each pooled reader: the chain
/// route's bounded preview takes the readers through the hand-out that replaces the one that met the zeros. One
/// lookup inside the fault, so that no second use there replaces that reader within the interval of the replacement
/// that serves.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_chain_route_answers_its_chains_again_once_the_log_is_whole() {
    let state = tempfile::tempdir().expect("state root");
    let config = tempfile::tempdir().expect("user configuration tier");
    let project = state.path().join("project");
    std::fs::create_dir_all(&project).expect("the project directory");
    let launch = || {
        Launch::at(state.path().to_path_buf())
            .config_home(config.path())
            .start()
    };
    let lookup = || {
        let mut request = route_request("kernel.chain", CHAIN_SESSION, &project);
        request["ids"] = json!(CHAIN_IDS);
        request
    };

    let mut fixture = launch();
    let client = fixture.client().await;
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, CHAIN_SESSION)
        .await;
    wait_for_store(&client, route, CHAIN_SESSION).await;
    let operations = (0..DECISIONS).map(insert_decision).collect();
    let committed = request_json(
        &client,
        route,
        commit_request(&project, CHAIN_SESSION, "seed", operations, vec![]),
    )
    .await;
    assert_eq!(committed["state"]["kind"], "available", "{committed}");
    drop(client);
    // A killed daemon leaves its log as it is, and the next one starts with none of the log's pages in memory.
    fixture.kill();

    let fixture = launch();
    let client = fixture.client().await;
    let route = fixture
        .open_route(&client, "context", TargetKind::ToolProvider, CHAIN_SESSION)
        .await;
    wait_for_store(&client, route, CHAIN_SESSION).await;
    let log = state
        .path()
        .join("eidnara/context/kernel/kernel.sqlite-wal");
    let whole = zeros(&log);
    let inside = request_json(&client, route, lookup()).await;
    assert_eq!(
        inside,
        json!({"state": {"kind": "unavailable", "reason": "store_unavailable"}}),
        "the lookup over a log of zeros read none of them, so the test shows nothing, or it answered otherwise \
         than an unavailable store"
    );
    whole_again(&log, &whole);

    for reader in 0..POOLED_READERS {
        let behind = request_json(&client, route, lookup()).await;
        assert_eq!(
            behind["state"]["kind"], "available",
            "lookup {reader}: {behind}"
        );
        let chains = behind["chains"].as_array().map_or(&[][..], Vec::as_slice);
        let its_own = |(chain, id): (&Value, &str)| {
            chain["state"] == "resolved" && chain["first_id"] == id && chain["head_id"] == id
        };
        assert!(
            chains.len() == CHAIN_IDS.len() && chains.iter().zip(CHAIN_IDS).all(its_own),
            "lookup {reader} over the whole log did not answer each decision's own chain, in order: {behind}"
        );
    }
}
